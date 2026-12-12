//! Recovers complex-valued signals from measurements that contain only magnitudes.
//!
//! A detector records the intensity `|Ax|²` of a wave and loses its phase. Given the linear
//! operator `A` and some knowledge about `x`, the algorithms here find `x` again.
//!
//! # Choosing an algorithm
//!
//! | Function | Needs | Operator |
//! |---|---|---|
//! | [`gerchberg_saxton`] | magnitudes of `x` and of `Ax` | isometry |
//! | [`error_reduction`] | magnitudes of `Ax`, the support of `x` | isometry |
//! | [`hybrid_input_output`] | magnitudes of `Ax`, the support of `x` | isometry |
//!
//! [`error_reduction`] never gets worse, but stops at the nearest local minimum.
//! [`hybrid_input_output`] escapes local minima, but does not settle. Alternate them: 20
//! iterations of the second and one of the first is a schedule that
//! [Marchesini (2007)](https://doi.org/10.1063/1.2403783) uses.
//!
//! An *isometry* preserves norms: `AᴴA = I`. The unitary [`Fourier2`] is one, and so is
//! lossless wave propagation. The algorithms do not check it.
//!
//! # Ambiguities
//!
//! Magnitudes never determine the global phase. Fourier magnitudes also stay the same when
//! the signal is shifted, or mirrored and conjugated. Use [`distance`] and
//! [`distance_up_to_symmetry`] to compare results with a known signal.
//!
//! # Example
//!
//! An object of known shape, recovered from the intensity of its Fourier transform:
//!
//! ```
//! use num_complex::Complex;
//! use phase_retrieval::{
//!     Fourier2, Magnitudes, Operator, error_reduction, hybrid_input_output, residual,
//! };
//!
//! // Three bright pixels inside a known L-shaped support.
//! let support: Vec<bool> = (0..64).map(|i| i % 8 < 3 && i / 8 < 3 && i != 18).collect();
//! let mut object = vec![Complex::new(0.0, 0.0); 64];
//! object[0] = Complex::new(1.0, 0.0);
//! object[2] = Complex::new(0.5, 0.5);
//! object[16] = Complex::new(0.0, 2.0);
//!
//! let camera = Fourier2::new(8, 8);
//! let mut wave = object.clone();
//! camera.forward(&object, &mut wave);
//! let intensities: Vec<f64> = wave.iter().map(|v| v.norm_sqr()).collect();
//! let measured = Magnitudes::from_intensities(&intensities)?;
//!
//! // Any start without symmetry works; a random one is the usual choice.
//! let mut estimate: Vec<_> = (0..64).map(|i| Complex::cis(f64::from(i * i))).collect();
//! for _ in 0..50 {
//!     hybrid_input_output(&camera, &measured, &support, &mut estimate, 0.9, 20);
//!     error_reduction(&camera, &measured, &support, &mut estimate, 1);
//! }
//!
//! assert!(residual(&camera, &measured, &estimate) < 1e-3);
//! # Ok::<(), phase_retrieval::InvalidMeasurement>(())
//! ```

#![forbid(unsafe_code)]

mod fft;
mod magnitudes;
mod metric;
mod operator;
mod projection;
mod scalar;

pub use magnitudes::{InvalidMeasurement, Magnitudes};
pub use metric::{distance, distance_up_to_symmetry, residual};
pub use operator::{FnOperator, Fourier2, Operator};
pub use projection::{error_reduction, gerchberg_saxton, hybrid_input_output};
pub use scalar::Scalar;

/// Compiles the example in the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
