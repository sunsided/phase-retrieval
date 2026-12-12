//! Makes a transparent object visible. Glass or a living cell changes only the phase of the
//! light, so a camera sees nothing. A second picture a few millimetres further away reveals it
//! with the Gerchberg-Saxton algorithm.
//!
//! Also shows how to connect another library, here `wave-optics`, as the operator.
//!
//! Run with `cargo run --release --example two_planes`.

use std::error::Error;

use num_complex::Complex;
use phase_retrieval::{FnOperator, Magnitudes, Operator, distance, gerchberg_saxton, residual};
use wave_optics::{Grid, Propagator};

#[path = "shared/terminal.rs"]
mod terminal;

/// Side length of both pictures.
const SIZE: usize = 64;

/// Returns the phase delay behind the object: two bumps and a dent.
fn delay(x: f64, y: f64) -> f64 {
    let bump = |cx: f64, cy: f64, radius: f64| {
        (-((x - cx).powi(2) + (y - cy).powi(2)) / (radius * radius)).exp()
    };

    bump(-60e-6, -40e-6, 50e-6) + 0.8 * bump(60e-6, 20e-6, 40e-6) - 0.7 * bump(-20e-6, 80e-6, 40e-6)
}

/// Prints the centre of a picture with intensities between 0 and 1.
fn show(title: &str, picture: &[f64]) {
    println!("{title}");

    for row in picture.chunks_exact(SIZE).skip(14).take(36).step_by(2) {
        println!("  {}", terminal::line(row[12..52].iter().copied(), 1.0));
    }

    println!();
}

/// Turns phases into a picture. No measurement determines the overall phase, so the picture
/// shows the phase relative to the average of the beam.
fn phases(field: &[Complex<f64>]) -> Vec<f64> {
    let average: Complex<f64> = field.iter().map(|value| value * value.norm()).sum();
    let brightness = |value: &Complex<f64>| f64::midpoint((value / average).arg(), 1.0);

    // Squared, because the terminal shows the square root.
    field
        .iter()
        .map(|value| brightness(value).powi(2))
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let grid = Grid::square(SIZE, 10e-6)?;
    let path = Propagator::<f64>::fresnel_transfer(&grid, 633e-9, 5e-3)?;

    // The operator takes the light from the first camera to the second, its adjoint back.
    let between = FnOperator::new(
        grid.len(),
        grid.len(),
        |x: &[Complex<f64>], y: &mut [Complex<f64>]| {
            y.copy_from_slice(x);
            path.apply(y);
        },
        |y: &[Complex<f64>], x: &mut [Complex<f64>]| {
            x.copy_from_slice(y);
            path.apply_adjoint(x);
        },
    );

    // A soft laser beam behind the object.
    let truth: Vec<Complex<f64>> = grid.sample(|x, y| {
        Complex::from_polar((-(x * x + y * y) / 150e-6_f64.powi(2)).exp(), delay(x, y))
    });
    let mut further = truth.clone();
    between.forward(&truth, &mut further);

    // Both cameras record intensities.
    let record =
        |field: &[Complex<f64>]| -> Vec<f64> { field.iter().map(Complex::norm_sqr).collect() };
    let (picture_1, picture_2) = (record(&truth), record(&further));
    let first = Magnitudes::from_intensities(&picture_1)?;
    let second = Magnitudes::from_intensities(&picture_2)?;

    show("Camera 1 sees only the beam:", &picture_1);

    // Start without any phase.
    let mut estimate: Vec<_> = first
        .amplitudes()
        .iter()
        .map(|&amplitude| Complex::new(amplitude, 0.0))
        .collect();
    let mut total = 0;

    println!("iterations  residual  error");

    for iterations in [0, 10, 90, 900, 4000] {
        gerchberg_saxton(&between, &first, &second, &mut estimate, iterations);
        total += iterations;
        println!(
            "{total:10}  {:.1e}   {:.1e}",
            residual(&between, &second, &estimate),
            distance(&estimate, &truth)
        );
    }

    println!();
    show("Recovered phase:", &phases(&estimate));
    show("True phase:", &phases(&truth));
    assert!(
        distance(&estimate, &truth) < 0.02,
        "the algorithm got stuck"
    );

    Ok(())
}
