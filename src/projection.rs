//! Iterative projections between what was measured and what is known about the signal.

use num_complex::Complex;

use crate::magnitudes::Magnitudes;
use crate::operator::{Operator, check_lengths, zeros};
use crate::scalar::Scalar;

/// Projects signals onto the set of those with the measured magnitudes: `Aᴴ` of `Ax` with
/// its magnitudes replaced. This is the nearest such signal if `A` is an isometry onto the
/// measurement space.
struct ModulusProjection<'a, T: Scalar, O> {
    /// The measurement operator.
    operator: &'a O,
    /// The magnitudes to impose.
    measured: &'a Magnitudes<T>,
    /// Holds `Ax`.
    wave: Vec<Complex<T>>,
    /// Holds the projected signal.
    projected: Vec<Complex<T>>,
}

impl<'a, T: Scalar, O: Operator<T>> ModulusProjection<'a, T, O> {
    /// Creates the projection for signals with `len` samples.
    ///
    /// # Panics
    ///
    /// Panics if the lengths do not match the operator.
    fn new(operator: &'a O, measured: &'a Magnitudes<T>, len: usize) -> Self {
        check_lengths(operator, measured.amplitudes().len(), len);

        Self {
            operator,
            measured,
            wave: zeros(operator.out_len()),
            projected: zeros(operator.in_len()),
        }
    }

    /// Returns the projection of `signal`.
    fn project(&mut self, signal: &[Complex<T>]) -> &[Complex<T>] {
        self.operator.forward(signal, &mut self.wave);
        impose(&mut self.wave, self.measured);
        self.operator.adjoint(&self.wave, &mut self.projected);

        &self.projected
    }
}

/// Replaces the magnitudes of `wave` and keeps its phases.
fn impose<T: Scalar>(wave: &mut [Complex<T>], magnitudes: &Magnitudes<T>) {
    for (value, &amplitude) in wave.iter_mut().zip(magnitudes.amplitudes()) {
        let norm = value.norm();

        *value = if norm > T::zero() {
            value.unscale(norm).scale(amplitude)
        } else {
            // Every phase is equally near to zero.
            Complex::new(amplitude, T::zero())
        };
    }
}

/// Runs the Gerchberg-Saxton algorithm: recovers the phases of a signal from its magnitudes
/// `source` and the magnitudes `target` after the operator.
///
/// Each iteration imposes `target` on `Ax` and then `source` on `x`. The error never
/// increases if the operator is an isometry. `estimate` holds the start and receives the
/// result. With a start without any phase information, such as one that is real and
/// symmetric, the algorithm can get stuck; use random phases.
///
/// # Panics
///
/// Panics if a length does not match the operator.
pub fn gerchberg_saxton<T: Scalar>(
    operator: &impl Operator<T>,
    source: &Magnitudes<T>,
    target: &Magnitudes<T>,
    estimate: &mut [Complex<T>],
    iterations: usize,
) {
    check_lengths(
        operator,
        target.amplitudes().len(),
        source.amplitudes().len(),
    );

    let mut projection = ModulusProjection::new(operator, target, estimate.len());

    for _ in 0..iterations {
        estimate.copy_from_slice(projection.project(estimate));
        impose(estimate, source);
    }
}

/// Runs the error reduction algorithm: imposes the measured magnitudes, then sets the signal
/// to zero outside its `support`.
///
/// The error never increases if the operator is an isometry, but the algorithm stops at the
/// nearest local minimum. Combine it with [`hybrid_input_output`]. `estimate` holds the start
/// and receives the result.
///
/// This is equation 16 of [Marchesini (2007)](https://doi.org/10.1063/1.2403783), after
/// [Fienup (1982)](https://doi.org/10.1364/AO.21.002758).
///
/// # Panics
///
/// Panics if a length does not match the operator.
pub fn error_reduction<T: Scalar>(
    operator: &impl Operator<T>,
    measured: &Magnitudes<T>,
    support: &[bool],
    estimate: &mut [Complex<T>],
    iterations: usize,
) {
    iterate(operator, measured, support, estimate, iterations, |_, _| {
        Complex::new(T::zero(), T::zero())
    });
}

/// Runs the hybrid input-output algorithm (HIO) with the feedback `beta`.
///
/// Inside the `support` it imposes the measured magnitudes like [`error_reduction`]. Outside
/// it pushes the signal towards zero with `x − beta · P(x)`, where `P` imposes the
/// magnitudes. This overshoots on purpose, and so escapes local minima.
///
/// `beta` is usually between 0.5 and 1. The estimate does not settle and is not zero outside
/// the support, so finish with [`error_reduction`]. `estimate` holds the start and receives
/// the result; calls can be chained.
///
/// This is equation 19 of [Marchesini (2007)](https://doi.org/10.1063/1.2403783), after
/// [Fienup (1982)](https://doi.org/10.1364/AO.21.002758).
///
/// # Panics
///
/// Panics if a length does not match the operator.
pub fn hybrid_input_output<T: Scalar>(
    operator: &impl Operator<T>,
    measured: &Magnitudes<T>,
    support: &[bool],
    estimate: &mut [Complex<T>],
    beta: T,
    iterations: usize,
) {
    iterate(
        operator,
        measured,
        support,
        estimate,
        iterations,
        |x, projected| x - projected.scale(beta),
    );
}

/// Imposes the magnitudes inside the support, and sets samples outside it to
/// `outside(current, projected)`.
fn iterate<T: Scalar>(
    operator: &impl Operator<T>,
    measured: &Magnitudes<T>,
    support: &[bool],
    estimate: &mut [Complex<T>],
    iterations: usize,
    outside: impl Fn(Complex<T>, Complex<T>) -> Complex<T>,
) {
    check_lengths(operator, measured.amplitudes().len(), support.len());

    let mut projection = ModulusProjection::new(operator, measured, estimate.len());

    for _ in 0..iterations {
        let projected = projection.project(estimate);

        for ((value, &projected), &inside) in estimate.iter_mut().zip(projected).zip(support) {
            *value = if inside {
                projected
            } else {
                outside(*value, projected)
            };
        }
    }
}
