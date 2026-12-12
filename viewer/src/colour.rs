//! Colours for intensities and phases.

use std::f32::consts::{PI, TAU};

use eframe::egui::Color32;
use num_complex::Complex;

/// Encodes a linear value between 0 and 1 for the screen.
fn encode(linear: f32) -> u8 {
    let linear = linear.clamp(0.0, 1.0);
    let value = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };

    (value * 255.0).round() as u8
}

/// Returns the colour for an intensity between 0 and 1: from black through amber to white. Faint
/// values are lifted, because the intensities on a camera span many powers of ten.
pub fn glow(intensity: f32) -> Color32 {
    const LIFT: f32 = 1e5;

    let brightness = (LIFT * intensity).asinh() / LIFT.asinh();
    let [red, green, blue] = [0.7, 1.5, 3.2].map(|power| encode(brightness.powf(power + 0.8)));

    Color32::from_rgb(red, green, blue)
}

/// Returns the colour for a complex value: the hue stands for the phase, the brightness for the
/// amplitude between 0 and 1.
pub fn complex(value: Complex<f64>) -> Color32 {
    let brightness = value.norm().min(1.0) as f32;
    let dim = |part: u8| (f32::from(part) * brightness).round() as u8;
    let colour = hue(value.arg() as f32);

    Color32::from_rgb(dim(colour.r()), dim(colour.g()), dim(colour.b()))
}

/// Returns the colour for a phase. All colours of the circle are equally light (`OKLCH`), so no
/// phase stands out.
pub fn hue(phase: f32) -> Color32 {
    /// Weights of the lightness and of both chroma axes in each cone response.
    const CONES: [[f32; 3]; 3] = [
        [1.0, 0.396_337_78, 0.215_803_76],
        [1.0, -0.105_561_346, -0.063_854_17],
        [1.0, -0.089_484_18, -1.291_485_5],
    ];
    /// Weights of the cone responses in red, green and blue.
    const SCREEN: [[f32; 3]; 3] = [
        [4.076_741_7, -3.307_711_6, 0.230_969_94],
        [-1.268_438, 2.609_757_4, -0.341_319_38],
        [-0.004_196_086_3, -0.703_418_6, 1.707_614_7],
    ];

    let dot = |weights: [f32; 3], values: [f32; 3]| -> f32 {
        weights
            .iter()
            .zip(values)
            .map(|(weight, value)| weight * value)
            .sum()
    };
    let angle = (phase + PI).rem_euclid(TAU);
    let colour = [0.76, 0.125 * angle.cos(), 0.125 * angle.sin()];
    let cones = CONES.map(|weights| dot(weights, colour).powi(3));
    let [red, green, blue] = SCREEN.map(|weights| encode(dot(weights, cones)));

    Color32::from_rgb(red, green, blue)
}
