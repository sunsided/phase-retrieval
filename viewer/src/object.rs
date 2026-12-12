//! The objects to recover.

use num_complex::Complex;

/// Side length of the image in pixels.
pub const SIZE: usize = 128;

/// Side length of the triangle that contains the object. The algorithm needs empty space around
/// the object: with a side of 58 pixels, most searches get stuck.
pub const SIDE: usize = 40;

/// An object in the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Object {
    /// A spiral whose phase turns once around its centre.
    Spiral,
    /// Dark text on a plate that bends the wave.
    Text,
    /// Light and dark tiles with slowly changing phase.
    Tiles,
}

impl Object {
    /// All objects in the order of the menu.
    pub const ALL: [Self; 3] = [Self::Spiral, Self::Text, Self::Tiles];

    /// Returns the name for the menu.
    pub fn name(self) -> &'static str {
        match self {
            Self::Spiral => "Spiral",
            Self::Text => "Text",
            Self::Tiles => "Tiles",
        }
    }

    /// Returns the wave behind the object.
    pub fn wave(self) -> Vec<Complex<f64>> {
        let pixel = |index: usize| {
            let (x, y) = (index % SIZE, index / SIZE);
            if is_inside(x, y) {
                self.value(x, y)
            } else {
                Complex::ZERO
            }
        };

        (0..SIZE * SIZE).map(pixel).collect()
    }

    /// Returns the wave at a pixel inside the triangle.
    fn value(self, x: usize, y: usize) -> Complex<f64> {
        let (u, v) = (x as f64, y as f64);

        match self {
            Self::Spiral => {
                let (u, v) = (u - 13.0, v - 13.0);
                let (radius, angle) = (u.hypot(v), v.atan2(u));
                let arms = 0.5 + 0.5 * (2.0 * angle - 0.45 * radius).cos();

                Complex::from_polar(
                    0.25 + 0.75 * arms * (-radius * radius / 300.0).exp(),
                    angle + 0.1 * radius,
                )
            }
            Self::Text => {
                let amplitude = if is_ink(x, y) { 0.2 } else { 1.0 };
                Complex::from_polar(amplitude, 0.004 * (u * u + v * v))
            }
            Self::Tiles => {
                let amplitude = if (x / 6 + y / 6).is_multiple_of(2) {
                    1.0
                } else {
                    0.35
                };
                Complex::from_polar(amplitude, 0.08 * u)
            }
        }
    }
}

/// Returns the outline that the algorithm knows.
pub fn outline() -> Vec<bool> {
    (0..SIZE * SIZE)
        .map(|index| is_inside(index % SIZE, index / SIZE))
        .collect()
}

/// Returns whether a pixel is inside the triangle.
fn is_inside(x: usize, y: usize) -> bool {
    x + y < SIDE
}

/// Returns whether a pixel belongs to a letter.
fn is_ink(x: usize, y: usize) -> bool {
    /// The text, one character per pixel.
    const TEXT: [&[u8]; 17] = [
        b"####  #   #  ###   #### #####",
        b"#   # #   # #   # #     #",
        b"#   # #   # #   # #     #",
        b"####  ##### #####  ###  ####",
        b"#     #   # #   #     # #",
        b"#     #   # #   #     # #",
        b"#     #   # #   # ####  #####",
        b"",
        b"",
        b"",
        b"#   # #####  ####",
        b"#   # #     #",
        b" # #  #     #",
        b"  #   ####   ###",
        b"  #   #         #",
        b"  #   #         #",
        b"  #   ##### ####",
    ];

    let row = y.checked_sub(2).and_then(|row| TEXT.get(row));
    let pixel = x.checked_sub(2).and_then(|column| row?.get(column));

    pixel == Some(&b'#')
}
