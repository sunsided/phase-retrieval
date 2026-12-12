//! Lensless imaging: a detector records light that travelled through free space, simulated
//! with the `wave-optics` crate.

use phase_retrieval::{
    FnOperator, Operator, distance, error_reduction, hybrid_input_output, residual,
};
use wave_optics::{Grid, Propagator};

use crate::common::{C64, Random, assert_adjoint, measure};

/// Side length of the grid.
const SIZE: usize = 64;

/// Wraps the light path from the object to the detector.
fn light_path() -> impl Operator<f64> {
    let grid = Grid::square(SIZE, 5e-6).expect("valid");
    let path = Propagator::fresnel_transfer(&grid, 633e-9, 1.5e-3).expect("valid");
    let back = path.clone();

    FnOperator::new(
        grid.len(),
        grid.len(),
        move |x: &[C64], y: &mut [C64]| {
            y.copy_from_slice(x);
            path.apply(y);
        },
        move |y: &[C64], x: &mut [C64]| {
            x.copy_from_slice(y);
            back.apply_adjoint(x);
        },
    )
}

/// The adjoint survives the connection of the two crates.
#[test]
fn light_path_has_an_exact_adjoint() {
    assert_adjoint(&light_path());
}

/// A complex object in a known window is recovered from one intensity image. Propagation over
/// a known distance removes the ambiguities of the Fourier case: only the global phase stays
/// unknown.
#[test]
fn recovers_an_object_from_its_diffraction_pattern() {
    let mut random = Random(8);
    let window = 24..40;
    let support: Vec<bool> = (0..SIZE * SIZE)
        .map(|i| window.contains(&(i % SIZE)) && window.contains(&(i / SIZE)))
        .collect();
    let truth: Vec<C64> = support
        .iter()
        .map(|&inside| if inside { random.gaussian() } else { C64::ZERO })
        .collect();
    let path = light_path();
    let measured = measure(&path, &truth);
    let mut estimate = random.signal(SIZE * SIZE);

    for _ in 0..200 {
        hybrid_input_output(&path, &measured, &support, &mut estimate, 0.9, 20);
        error_reduction(&path, &measured, &support, &mut estimate, 1);
    }

    let error = distance(&estimate, &truth);
    assert!(
        error < 1e-6,
        "error {error:e}, residual {:e}",
        residual(&path, &measured, &estimate)
    );
}
