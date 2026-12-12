//! Linear measurement operators.

use num_complex::Complex;

use crate::fft::Fft2;
use crate::scalar::Scalar;

/// A linear map `A` between complex vectors, with its adjoint `Aᴴ`.
///
/// `adjoint` must be the exact adjoint: `⟨Ax, y⟩ = ⟨x, Aᴴy⟩` with
/// `⟨a, b⟩ = Σ conj(a) b`. A wrong adjoint makes the algorithms stall or diverge, so test it
/// with random vectors.
pub trait Operator<T: Scalar> {
    /// Returns the length of the signal `x`.
    fn in_len(&self) -> usize;

    /// Returns the length of the measurement `Ax`.
    fn out_len(&self) -> usize;

    /// Writes `Ax` to `y`.
    fn forward(&self, x: &[Complex<T>], y: &mut [Complex<T>]);

    /// Writes `Aᴴy` to `x`.
    fn adjoint(&self, y: &[Complex<T>], x: &mut [Complex<T>]);
}

/// An operator made of two closures, to connect any other library.
#[derive(Debug, Clone)]
pub struct FnOperator<F, A> {
    /// The length of the signal.
    in_len: usize,
    /// The length of the measurement.
    out_len: usize,
    /// Writes `Ax` to its second argument.
    forward: F,
    /// Writes `Aᴴy` to its second argument.
    adjoint: A,
}

impl<F, A> FnOperator<F, A> {
    /// Wraps `forward(x, y)`, which writes `Ax` to `y`, and `adjoint(y, x)`, which writes
    /// `Aᴴy` to `x`. The signal has `in_len` samples and the measurement `out_len`.
    pub fn new<T: Scalar>(in_len: usize, out_len: usize, forward: F, adjoint: A) -> Self
    where
        F: Fn(&[Complex<T>], &mut [Complex<T>]),
        A: Fn(&[Complex<T>], &mut [Complex<T>]),
    {
        Self {
            in_len,
            out_len,
            forward,
            adjoint,
        }
    }
}

impl<T, F, A> Operator<T> for FnOperator<F, A>
where
    T: Scalar,
    F: Fn(&[Complex<T>], &mut [Complex<T>]),
    A: Fn(&[Complex<T>], &mut [Complex<T>]),
{
    fn in_len(&self) -> usize {
        self.in_len
    }

    fn out_len(&self) -> usize {
        self.out_len
    }

    fn forward(&self, x: &[Complex<T>], y: &mut [Complex<T>]) {
        (self.forward)(x, y);
    }

    fn adjoint(&self, y: &[Complex<T>], x: &mut [Complex<T>]) {
        (self.adjoint)(y, x);
    }
}

/// The unitary two-dimensional Fourier transform, the model of far-field diffraction.
///
/// Images are stored row by row. Frequencies are in FFT order: zero frequency first, not in
/// the centre. Scaling by `1/√N` in both directions makes the operator an isometry.
#[derive(Clone)]
pub struct Fourier2<T: Scalar> {
    /// The planned transform.
    fft: Fft2<T>,
    /// The number of samples.
    len: usize,
}

impl<T: Scalar> Fourier2<T> {
    /// Plans the transform of images with `ny` rows of `nx` samples.
    ///
    /// # Panics
    ///
    /// Panics if `nx` or `ny` is zero.
    #[must_use]
    pub fn new(nx: usize, ny: usize) -> Self {
        assert!(nx > 0 && ny > 0, "the image must not be empty");

        Self {
            fft: Fft2::new(nx, ny),
            len: nx * ny,
        }
    }
}

impl<T: Scalar> Operator<T> for Fourier2<T> {
    fn in_len(&self) -> usize {
        self.len
    }

    fn out_len(&self) -> usize {
        self.len
    }

    fn forward(&self, x: &[Complex<T>], y: &mut [Complex<T>]) {
        y.copy_from_slice(x);
        self.fft.forward(y, &mut zeros(self.fft.scratch_len()));
    }

    fn adjoint(&self, y: &[Complex<T>], x: &mut [Complex<T>]) {
        x.copy_from_slice(y);
        self.fft.inverse(x, &mut zeros(self.fft.scratch_len()));
    }
}

/// Allocates `len` zeros.
pub(crate) fn zeros<T: Scalar>(len: usize) -> Vec<Complex<T>> {
    vec![Complex::new(T::zero(), T::zero()); len]
}

/// Panics if the measurement or the signal does not fit the operator.
pub(crate) fn check_lengths<T: Scalar>(
    operator: &impl Operator<T>,
    measured: usize,
    signal: usize,
) {
    assert_eq!(
        measured,
        operator.out_len(),
        "the measurement does not match the operator"
    );
    assert_eq!(
        signal,
        operator.in_len(),
        "the signal does not match the operator"
    );
}
