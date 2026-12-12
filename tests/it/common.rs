//! Random signals and simulated measurements.

use core::f64::consts::TAU;

use num_complex::Complex;
use phase_retrieval::{Magnitudes, Operator};

/// A complex sample in double precision.
pub type C64 = Complex<f64>;

/// A fixed pseudorandom sequence (`SplitMix64`).
pub struct Random(pub u64);

impl Random {
    /// Returns the next 64 random bits.
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);

        z ^ (z >> 31)
    }

    /// Returns a number in `(0, 1]`.
    pub fn uniform(&mut self) -> f64 {
        let high = u32::try_from(self.bits() >> 32).expect("32 bits remain");

        (f64::from(high) + 1.0) / 2f64.powi(32)
    }

    /// Returns a complex Gaussian number with a mean squared magnitude of 1 (Box-Muller).
    pub fn gaussian(&mut self) -> C64 {
        C64::from_polar((-self.uniform().ln()).sqrt(), TAU * self.uniform())
    }

    /// Returns `len` complex Gaussian numbers.
    pub fn signal(&mut self, len: usize) -> Vec<C64> {
        (0..len).map(|_| self.gaussian()).collect()
    }
}

/// Returns `len` zeros.
pub fn zeros(len: usize) -> Vec<C64> {
    vec![C64::ZERO; len]
}

/// Returns `Ax`.
pub fn forward(operator: &impl Operator<f64>, x: &[C64]) -> Vec<C64> {
    let mut y = zeros(operator.out_len());
    operator.forward(x, &mut y);

    y
}

/// Returns the magnitudes that a detector behind `operator` sees.
pub fn measure(operator: &impl Operator<f64>, x: &[C64]) -> Magnitudes<f64> {
    let intensities: Vec<f64> = forward(operator, x).iter().map(C64::norm_sqr).collect();

    Magnitudes::from_intensities(&intensities).expect("intensities are valid")
}

/// Asserts `⟨Ax, y⟩ = ⟨x, Aᴴy⟩` for random vectors.
pub fn assert_adjoint(operator: &impl Operator<f64>) {
    let mut random = Random(99);
    let x = random.signal(operator.in_len());
    let y = random.signal(operator.out_len());
    let ax = forward(operator, &x);
    let mut ahy = zeros(operator.in_len());
    operator.adjoint(&y, &mut ahy);

    let dot = |a: &[C64], b: &[C64]| a.iter().zip(b).map(|(a, b)| a.conj() * b).sum::<C64>();
    let norms = (dot(&ax, &ax).re * dot(&y, &y).re).sqrt();
    assert!((dot(&ax, &y) - dot(&x, &ahy)).norm() / norms < 1e-12);
}
