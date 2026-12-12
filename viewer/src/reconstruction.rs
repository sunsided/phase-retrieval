//! Runs the algorithms step by step.

use num_complex::Complex;
use phase_retrieval::{
    Fourier2, InvalidMeasurement, Magnitudes, Operator, distance_up_to_symmetry, error_reduction,
    hybrid_input_output, residual,
};

use crate::object::{Object, SIZE, outline};

/// Iterations of hybrid input-output before each iteration of error reduction.
const CYCLE: usize = 20;

/// The residual at which the phases count as found.
const SOLVED: f64 = 1e-10;

/// How to search for the phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// Hybrid input-output with an occasional iteration of error reduction.
    Hybrid,
    /// Only error reduction.
    ErrorReduction,
}

/// How good the estimate was at some point.
#[derive(Clone, Copy, Debug)]
pub struct Progress {
    /// Number of iterations so far.
    pub iteration: usize,
    /// Difference from the measurement.
    pub residual: f64,
    /// Difference from the true object.
    pub error: f64,
}

/// A search for lost phases.
pub struct Reconstruction {
    /// The true object. The algorithm never sees it.
    truth: Vec<Complex<f64>>,
    /// The Fourier transform that the light performs on its way to the camera.
    camera: Fourier2<f64>,
    /// What the camera recorded.
    measured: Magnitudes<f64>,
    /// Where the object can be.
    outline: Vec<bool>,
    /// The current guess.
    estimate: Vec<Complex<f64>>,
    /// The progress so far, never empty.
    history: Vec<Progress>,
}

impl Reconstruction {
    /// Photographs `object` and starts from random phases that depend on `seed`.
    ///
    /// # Errors
    ///
    /// Fails if the camera recorded something impossible.
    pub fn new(object: Object, seed: u64) -> Result<Self, InvalidMeasurement> {
        let truth = object.wave();
        let camera = Fourier2::new(SIZE, SIZE);
        let mut light = truth.clone();
        camera.forward(&truth, &mut light);

        let intensities: Vec<f64> = light.iter().map(Complex::norm_sqr).collect();
        let outline = outline();
        let mut random = Random(seed);
        let guess = |&inside: &bool| {
            let value = Complex::from_polar(random.next(), std::f64::consts::TAU * random.next());
            if inside { value } else { Complex::ZERO }
        };

        let mut reconstruction = Self {
            measured: Magnitudes::from_intensities(&intensities)?,
            estimate: outline.iter().map(guess).collect(),
            truth,
            camera,
            outline,
            history: Vec::new(),
        };
        reconstruction.record(0);

        Ok(reconstruction)
    }

    /// Runs `count` iterations with the given feedback of hybrid input-output.
    pub fn run(&mut self, algorithm: Algorithm, beta: f64, count: usize) {
        let start = self.latest().iteration;

        for iteration in start..start + count {
            let (camera, measured, outline) = (&self.camera, &self.measured, &self.outline);
            let estimate = &mut self.estimate;

            if algorithm == Algorithm::Hybrid && iteration % (CYCLE + 1) < CYCLE {
                hybrid_input_output(camera, measured, outline, estimate, beta, 1);
            } else {
                error_reduction(camera, measured, outline, estimate, 1);
            }
        }

        self.record(start + count);
    }

    /// Adds the current state to the history.
    fn record(&mut self, iteration: usize) {
        // Outside the outline, hybrid input-output keeps feedback that is not part of the image.
        let image = self.image();

        self.history.push(Progress {
            iteration,
            residual: residual(&self.camera, &self.measured, &image),
            error: distance_up_to_symmetry(&image, &self.truth, SIZE),
        });
    }

    /// Returns the part of the estimate inside the outline.
    fn image(&self) -> Vec<Complex<f64>> {
        let inside = |(&value, &inside): (&Complex<f64>, &bool)| {
            if inside { value } else { Complex::ZERO }
        };

        self.estimate
            .iter()
            .zip(&self.outline)
            .map(inside)
            .collect()
    }

    /// Returns the current image. No measurement determines the phase of the whole image, so it
    /// is turned to match the truth.
    pub fn aligned(&self) -> Vec<Complex<f64>> {
        let image = self.image();
        let overlap: Complex<f64> = image
            .iter()
            .zip(&self.truth)
            .map(|(a, b)| a.conj() * b)
            .sum();
        let turn = Complex::cis(overlap.arg());

        image.into_iter().map(|value| value * turn).collect()
    }

    /// Returns the true object.
    pub fn truth(&self) -> &[Complex<f64>] {
        &self.truth
    }

    /// Returns what the camera recorded, as amplitudes with the origin at sample 0.
    pub fn amplitudes(&self) -> &[f64] {
        self.measured.amplitudes()
    }

    /// Returns the progress so far.
    pub fn history(&self) -> &[Progress] {
        &self.history
    }

    /// Returns the current progress.
    pub fn latest(&self) -> Progress {
        self.history.last().copied().unwrap_or(Progress {
            iteration: 0,
            residual: 1.0,
            error: 1.0,
        })
    }

    /// Returns whether the estimate explains the measurement.
    pub fn is_solved(&self) -> bool {
        self.latest().residual < SOLVED
    }
}

/// A small random number generator (`SplitMix64`).
struct Random(u64);

impl Random {
    /// Returns a number between 0 and 1.
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^= bits >> 31;

        (bits >> 11) as f64 / (1_u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every object is found from the first starting points that the window offers.
    #[test]
    fn finds_every_object() {
        for object in Object::ALL {
            for seed in 0..3 {
                let mut reconstruction = Reconstruction::new(object, seed).expect("valid");

                while !reconstruction.is_solved() && reconstruction.latest().iteration < 6000 {
                    reconstruction.run(Algorithm::Hybrid, 0.9, 60);
                }

                let error = reconstruction.latest().error;
                assert!(error < 1e-8, "{object:?} from start {seed}: {error:.1e}");
            }
        }
    }

    /// Error reduction alone gets stuck, as the window says.
    #[test]
    fn error_reduction_gets_stuck() {
        let mut reconstruction = Reconstruction::new(Object::Spiral, 0).expect("valid");
        reconstruction.run(Algorithm::ErrorReduction, 0.9, 3000);

        assert!(reconstruction.latest().error > 0.1);
    }
}
