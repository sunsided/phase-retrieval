//! Measured magnitudes.

use core::fmt;

use crate::scalar::Scalar;

/// Magnitudes `|Ax|`, one per output of the measurement operator.
///
/// The constructors say what the numbers are. Mixing up intensities and amplitudes does not
/// fail, but gives wrong results.
#[derive(Debug, Clone, PartialEq)]
pub struct Magnitudes<T> {
    /// The amplitudes. Never negative, always finite.
    amplitudes: Vec<T>,
}

impl<T: Scalar> Magnitudes<T> {
    /// Takes amplitudes `|Ax|`.
    ///
    /// # Errors
    ///
    /// [`InvalidMeasurement`] if a value is negative or not finite.
    pub fn from_amplitudes(amplitudes: &[T]) -> Result<Self, InvalidMeasurement> {
        Self::build(amplitudes, |value| value)
    }

    /// Takes intensities `|Ax|²`, which is what detectors record.
    ///
    /// # Errors
    ///
    /// [`InvalidMeasurement`] if a value is negative or not finite. Clamp negative values
    /// that come from subtracting a background.
    pub fn from_intensities(intensities: &[T]) -> Result<Self, InvalidMeasurement> {
        Self::build(intensities, T::sqrt)
    }

    /// Checks `values` and converts them to amplitudes.
    fn build(values: &[T], convert: impl Fn(T) -> T) -> Result<Self, InvalidMeasurement> {
        let valid = |value: &T| value.is_finite() && *value >= T::zero();

        match values.iter().position(|value| !valid(value)) {
            Some(index) => Err(InvalidMeasurement { index }),
            None => Ok(Self {
                amplitudes: values.iter().map(|&value| convert(value)).collect(),
            }),
        }
    }

    /// Returns the amplitudes.
    #[must_use]
    pub fn amplitudes(&self) -> &[T] {
        &self.amplitudes
    }
}

/// A measurement is negative or not finite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidMeasurement {
    /// The position of the first invalid value.
    pub index: usize,
}

impl fmt::Display for InvalidMeasurement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "measurement {} is negative or not finite", self.index)
    }
}

impl core::error::Error for InvalidMeasurement {}
