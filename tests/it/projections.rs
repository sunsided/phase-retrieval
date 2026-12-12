//! Gerchberg-Saxton, error reduction and hybrid input-output.

use phase_retrieval::{
    Fourier2, Magnitudes, distance, distance_up_to_symmetry, error_reduction, gerchberg_saxton,
    hybrid_input_output, residual,
};

use crate::common::{C64, Random, assert_adjoint, measure};

/// Side length of the test images.
const SIZE: usize = 32;

/// A triangle in one corner. It has no mirror symmetry through its centre, which would make
/// the object and its twin compete, and covers less than a quarter of the image.
fn triangle() -> Vec<bool> {
    let side = SIZE / 2 - 2;

    (0..SIZE * SIZE)
        .map(|i| i % SIZE + i / SIZE < side)
        .collect()
}

/// A random complex object inside `support`.
fn object(support: &[bool], random: &mut Random) -> Vec<C64> {
    let inside = |&inside: &bool| if inside { random.gaussian() } else { C64::ZERO };

    support.iter().map(inside).collect()
}

/// The Fourier operator has an exact adjoint for sizes that differ and are odd.
#[test]
fn fourier_adjoint_is_exact() {
    assert_adjoint(&Fourier2::new(15, 8));
}

/// The residual never grows under error reduction.
#[test]
fn error_reduction_never_gets_worse() {
    let mut random = Random(1);
    let support = triangle();
    let camera = Fourier2::new(SIZE, SIZE);
    let measured = measure(&camera, &object(&support, &mut random));
    let mut estimate = object(&support, &mut random);
    let mut last = residual(&camera, &measured, &estimate);
    let first = last;

    for _ in 0..200 {
        error_reduction(&camera, &measured, &support, &mut estimate, 1);
        let now = residual(&camera, &measured, &estimate);
        assert!(now <= last * (1.0 + 1e-12), "{last} grew to {now}");
        last = now;
    }

    assert!(last < 0.5 * first);
}

/// HIO alternated with error reduction finds complex objects from Fourier magnitudes and the
/// support alone.
#[test]
fn hybrid_input_output_recovers_objects() {
    for seed in 0..5 {
        let mut random = Random(seed);
        let support = triangle();
        let camera = Fourier2::new(SIZE, SIZE);
        let truth = object(&support, &mut random);
        let measured = measure(&camera, &truth);
        let mut estimate = random.signal(SIZE * SIZE);

        for _ in 0..200 {
            hybrid_input_output(&camera, &measured, &support, &mut estimate, 0.9, 20);
            error_reduction(&camera, &measured, &support, &mut estimate, 1);
        }

        let error = distance_up_to_symmetry(&estimate, &truth, SIZE);
        assert!(error < 1e-6, "seed {seed}: error {error:e}");
    }
}

/// Gerchberg-Saxton never gets worse, keeps the source magnitudes, and holds the solution.
#[test]
fn gerchberg_saxton_matches_both_planes() {
    let mut random = Random(3);
    let camera = Fourier2::new(SIZE, SIZE);
    let truth = random.signal(SIZE * SIZE);
    let target = measure(&camera, &truth);
    let amplitudes: Vec<f64> = truth.iter().map(|value| value.norm()).collect();
    let source = Magnitudes::from_amplitudes(&amplitudes).expect("valid");

    let mut exact = truth.clone();
    gerchberg_saxton(&camera, &source, &target, &mut exact, 10);
    assert!(distance(&exact, &truth) < 1e-12);

    let mut estimate = random.signal(SIZE * SIZE);
    gerchberg_saxton(&camera, &source, &target, &mut estimate, 1);
    let first = residual(&camera, &target, &estimate);
    let mut last = first;

    for _ in 0..200 {
        gerchberg_saxton(&camera, &source, &target, &mut estimate, 1);
        let now = residual(&camera, &target, &estimate);
        assert!(now <= last * (1.0 + 1e-12), "{last} grew to {now}");
        last = now;
    }

    assert!(last < 0.5 * first, "{first} only fell to {last}");
    let kept = estimate
        .iter()
        .zip(&amplitudes)
        .all(|(v, a)| (v.norm() - a).abs() < 1e-12);
    assert!(kept, "the source magnitudes must hold exactly");
}

/// A dark wave has no phase to keep. The algorithms must not produce NaN.
#[test]
fn zero_start_stays_finite() {
    let support = triangle();
    let camera = Fourier2::new(SIZE, SIZE);
    let measured = measure(&camera, &object(&support, &mut Random(4)));
    let mut estimate = vec![C64::ZERO; SIZE * SIZE];
    error_reduction(&camera, &measured, &support, &mut estimate, 3);

    assert!(estimate.iter().all(|value| value.is_finite()));
}
