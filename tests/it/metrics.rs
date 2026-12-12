//! Error measures and input checks.

use phase_retrieval::{InvalidMeasurement, Magnitudes, distance, distance_up_to_symmetry};

use crate::common::{C64, Random};

/// The global phase does not count as an error, everything else does.
#[test]
fn distance_ignores_the_global_phase() {
    let truth = Random(1).signal(50);
    let turned: Vec<C64> = truth.iter().map(|value| value * C64::cis(2.0)).collect();
    assert!(distance(&turned, &truth) < 1e-14);

    let larger: Vec<C64> = turned.iter().map(|value| value * 1.25).collect();
    assert!((distance(&larger, &truth) - 0.25).abs() < 1e-12);
}

/// Shifts and the twin image do not count for Fourier magnitudes, but do for [`distance`].
#[test]
fn symmetry_covers_shifts_and_twins() {
    let (nx, ny) = (7, 4);
    let truth = Random(2).signal(nx * ny);
    let shifted_twin: Vec<C64> = (0..nx * ny)
        .map(|i| {
            let (x, y) = (i % nx, i / nx);
            truth[(2 * ny - y - 1) % ny * nx + (2 * nx - x - 3) % nx].conj() * C64::cis(1.0)
        })
        .collect();

    assert!(distance(&shifted_twin, &truth) > 0.5);
    assert!(distance_up_to_symmetry(&shifted_twin, &truth, nx) < 1e-14);
    assert!(distance_up_to_symmetry(&Random(3).signal(nx * ny), &truth, nx) > 0.5);
}

/// Intensities are converted, and invalid values are reported with their position.
#[test]
fn magnitudes_are_checked() {
    let magnitudes = Magnitudes::from_intensities(&[0.0, 4.0]).expect("valid");
    assert_eq!(magnitudes.amplitudes(), [0.0, 2.0]);

    assert_eq!(
        Magnitudes::from_amplitudes(&[1.0, -1.0]),
        Err(InvalidMeasurement { index: 1 })
    );
    assert_eq!(
        Magnitudes::from_intensities(&[f64::NAN]),
        Err(InvalidMeasurement { index: 0 })
    );
}
