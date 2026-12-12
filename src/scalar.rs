//! The float types of signals.

use core::iter::Sum;

use num_traits::Float;
use rustfft::FftNum;

/// Float types that a signal can have: `f32` and `f64`.
pub trait Scalar: Float + FftNum + Sum {
    /// Rounds `value` to this type.
    #[must_use]
    fn round_from(value: f64) -> Self;
}

impl Scalar for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounding to the signal precision is the purpose"
    )]
    fn round_from(value: f64) -> Self {
        value as Self
    }
}

impl Scalar for f64 {
    fn round_from(value: f64) -> Self {
        value
    }
}

/// Converts a sample count or index to `f64`. Exact below 2⁵³, more than memory can hold.
#[expect(
    clippy::cast_precision_loss,
    reason = "a signal never has 2^53 samples"
)]
pub(crate) fn real(count: usize) -> f64 {
    count as f64
}
