//! Error measures that ignore what magnitudes cannot determine.

use num_complex::Complex;

use crate::fft::Fft2;
use crate::magnitudes::Magnitudes;
use crate::operator::{Operator, check_lengths, zeros};
use crate::scalar::Scalar;

/// Returns how badly `estimate` explains the measurement, `‖|Ax| − b‖ / ‖b‖` for measured
/// amplitudes `b`. This needs no knowledge of the true signal.
///
/// The result is NaN or infinite if all measured amplitudes are zero.
///
/// # Panics
///
/// Panics if a length does not match the operator.
pub fn residual<T: Scalar>(
    operator: &impl Operator<T>,
    measured: &Magnitudes<T>,
    estimate: &[Complex<T>],
) -> T {
    check_lengths(operator, measured.amplitudes().len(), estimate.len());

    let mut wave = zeros(operator.out_len());
    operator.forward(estimate, &mut wave);

    let amplitudes = measured.amplitudes();
    let error: T = wave
        .iter()
        .zip(amplitudes)
        .map(|(value, &amplitude)| (value.norm() - amplitude).powi(2))
        .sum();
    let total: T = amplitudes.iter().map(|&a| a * a).sum();

    (error / total).sqrt()
}

/// Returns the relative error of `estimate` after the best change of its global phase,
/// `min over φ of ‖z − exp(iφ) x‖ / ‖x‖`.
///
/// The result is NaN or infinite if `truth` is zero.
///
/// # Panics
///
/// Panics if the lengths differ.
#[must_use]
pub fn distance<T: Scalar>(estimate: &[Complex<T>], truth: &[Complex<T>]) -> T {
    assert_eq!(estimate.len(), truth.len(), "the signals differ in length");

    let overlap: Complex<T> = truth.iter().zip(estimate).map(|(x, z)| x.conj() * z).sum();
    let norm = overlap.norm();
    let phase = if norm > T::zero() {
        overlap.unscale(norm)
    } else {
        Complex::new(T::one(), T::zero())
    };

    let error: T = estimate
        .iter()
        .zip(truth)
        .map(|(&z, &x)| (z - phase * x).norm_sqr())
        .sum();
    let total: T = truth.iter().map(Complex::norm_sqr).sum();

    (error / total).sqrt()
}

/// Returns the relative error of an image with rows of `nx` samples, after the best
/// combination of all changes that leave Fourier magnitudes the same: global phase, circular
/// shift by whole samples, and mirroring with conjugation.
///
/// # Panics
///
/// Panics if the lengths differ or are not a multiple of `nx`.
#[must_use]
pub fn distance_up_to_symmetry<T: Scalar>(
    estimate: &[Complex<T>],
    truth: &[Complex<T>],
    nx: usize,
) -> T {
    assert_eq!(estimate.len(), truth.len(), "the signals differ in length");
    assert!(
        nx > 0 && !truth.is_empty() && truth.len() % nx == 0,
        "the image has incomplete rows"
    );

    let twin = twin(truth, nx);
    let direct = distance(estimate, &best_shift(estimate, truth, nx));
    let mirrored = distance(estimate, &best_shift(estimate, &twin, nx));

    direct.min(mirrored)
}

/// Returns the twin image `conj(x(−r))`, which has the same Fourier magnitudes as `image`.
fn twin<T: Scalar>(image: &[Complex<T>], nx: usize) -> Vec<Complex<T>> {
    let ny = image.len() / nx;
    let opposite = |i: usize, n: usize| (n - i) % n;

    (0..image.len())
        .map(|i| image[opposite(i / nx, ny) * nx + opposite(i % nx, nx)].conj())
        .collect()
}

/// Returns `image` with the circular shift that correlates best with `reference`.
fn best_shift<T: Scalar>(
    reference: &[Complex<T>],
    image: &[Complex<T>],
    nx: usize,
) -> Vec<Complex<T>> {
    let correlation = correlate(reference, image, nx);
    let peak = (0..correlation.len())
        .max_by(|&a, &b| {
            let [a, b] = [a, b].map(|i| correlation[i].norm_sqr());
            a.partial_cmp(&b).unwrap_or(core::cmp::Ordering::Equal)
        })
        .unwrap_or(0);

    let mut shifted = image.to_vec();
    shifted.rotate_right(peak / nx * nx);

    for row in shifted.chunks_exact_mut(nx) {
        row.rotate_right(peak % nx);
    }

    shifted
}

/// Returns the circular cross-correlation of two images, up to a constant factor. The
/// position of a value is the shift of `image`.
fn correlate<T: Scalar>(
    reference: &[Complex<T>],
    image: &[Complex<T>],
    nx: usize,
) -> Vec<Complex<T>> {
    let fft = Fft2::new(nx, image.len() / nx);
    let mut scratch = zeros(fft.scratch_len());
    let mut product = reference.to_vec();
    let mut spectrum = image.to_vec();
    fft.forward(&mut product, &mut scratch);
    fft.forward(&mut spectrum, &mut scratch);

    for (value, other) in product.iter_mut().zip(&spectrum) {
        *value = *value * other.conj();
    }

    fft.inverse(&mut product, &mut scratch);

    product
}
