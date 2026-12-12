//! Sees an object although the camera recorded only the intensity of its Fourier transform,
//! as in X-ray diffraction imaging.
//!
//! Run with `cargo run --release --example recover_object`.

use num_complex::Complex;
use phase_retrieval::{
    Fourier2, InvalidMeasurement, Magnitudes, Operator, distance_up_to_symmetry, error_reduction,
    hybrid_input_output, residual,
};

#[path = "shared/terminal.rs"]
mod terminal;

/// The object: some shapes on a triangular plate.
const OBJECT: [&str; 14] = [
    "############################",
    "#.........................#",
    "#..####..#...#...####....#",
    "#..#..#..##..#...#......#",
    "#..####..#.#.#...###...#",
    "#..#.....#..##...#....#",
    "#..#.....#...#...#...#",
    "#...................#",
    "#..##..##..##......#",
    "#..##..##..##.....#",
    "#................#",
    "#......##.......#",
    "#......##......#",
    "################",
];

/// Side length of the image.
const SIZE: usize = 64;

/// Returns the object, and the outline that is known about it.
fn scene() -> (Vec<Complex<f64>>, Vec<bool>) {
    let mut object = vec![Complex::ZERO; SIZE * SIZE];
    let mut outline = vec![false; SIZE * SIZE];

    for (y, row) in OBJECT.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            outline[y * SIZE + x] = true;
            object[y * SIZE + x] = Complex::new(if pixel == b'#' { 1.0 } else { 0.1 }, 0.0);
        }
    }

    (object, outline)
}

/// Prints the corner of `image` that holds the object.
fn show(title: &str, image: &[Complex<f64>]) {
    println!("{title}");

    for row in image.chunks_exact(SIZE).take(OBJECT.len()) {
        println!(
            "  {}",
            terminal::line(row[..26].iter().map(Complex::norm_sqr), 1.0)
        );
    }

    println!();
}

fn main() -> Result<(), InvalidMeasurement> {
    let (object, outline) = scene();

    // Simulate the camera: it sees intensities, all phases are lost.
    let camera = Fourier2::new(SIZE, SIZE);
    let mut wave = object.clone();
    camera.forward(&object, &mut wave);
    let intensities: Vec<f64> = wave.iter().map(Complex::norm_sqr).collect();
    let measured = Magnitudes::from_intensities(&intensities)?;

    // Start from arbitrary phases.
    let mut estimate: Vec<_> = (0..SIZE * SIZE)
        .map(|i| Complex::cis(f64::from(u32::try_from(i * i % 65_537).unwrap_or(0))))
        .collect();
    show("Start:", &estimate);

    for round in 0..=300 {
        hybrid_input_output(&camera, &measured, &outline, &mut estimate, 0.9, 20);
        error_reduction(&camera, &measured, &outline, &mut estimate, 1);

        if round % 60 == 0 {
            println!(
                "round {round:3}: residual {:.1e}",
                residual(&camera, &measured, &estimate)
            );
        }
    }

    println!();
    show("Recovered:", &estimate);
    let error = distance_up_to_symmetry(&estimate, &object, SIZE);
    println!("Relative error: {error:.1e}");
    assert!(error < 1e-9, "the algorithm got stuck");

    Ok(())
}
