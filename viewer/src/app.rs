//! The window: controls on the left, pictures and progress on the right.

use std::f32::consts::TAU;

use eframe::egui::{
    self, Align2, Color32, ColorImage, FontId, Frame, Rect, RichText, Sense, Slider, Stroke,
    TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2,
};

use crate::chart;
use crate::colour::{complex, glow, hue};
use crate::object::{Object, SIZE};
use crate::reconstruction::{Algorithm, Reconstruction};
use crate::theme;

/// Iterations after which a search that found nothing pauses.
const PATIENCE: usize = 20_000;

/// The share of the image that the pictures of the object show. The rest is empty.
const CROP: f32 = 44.0 / SIZE as f32;

/// The window and everything it shows.
pub struct Viewer {
    /// What was photographed.
    object: Object,
    /// Selects the random phases at the start.
    seed: u64,
    /// How to search.
    algorithm: Algorithm,
    /// Feedback of hybrid input-output.
    beta: f64,
    /// Iterations per frame.
    speed: usize,
    /// Whether the search runs.
    running: bool,
    /// The search, unless the object cannot be photographed.
    reconstruction: Option<Reconstruction>,
    /// What the camera recorded.
    camera_texture: TextureHandle,
    /// The current estimate.
    estimate_texture: TextureHandle,
    /// The true object.
    truth_texture: TextureHandle,
}

impl Viewer {
    /// Creates the window contents, applies the theme and starts the first search.
    #[must_use]
    pub fn new(ctx: &egui::Context) -> Self {
        theme::apply(ctx);

        let texture =
            |name: &str| ctx.load_texture(name, ColorImage::example(), TextureOptions::LINEAR);
        let mut viewer = Self {
            object: Object::Spiral,
            seed: 0,
            algorithm: Algorithm::Hybrid,
            beta: 0.9,
            speed: 1,
            running: true,
            reconstruction: None,
            camera_texture: texture("camera"),
            estimate_texture: texture("estimate"),
            truth_texture: texture("truth"),
        };
        viewer.restart();

        viewer
    }

    /// Starts the search again from random phases.
    fn restart(&mut self) {
        self.reconstruction = Reconstruction::new(self.object, self.seed).ok();
        self.running = true;

        if let Some(reconstruction) = &self.reconstruction {
            self.camera_texture.set(
                camera_picture(reconstruction.amplitudes()),
                TextureOptions::LINEAR,
            );
            self.truth_texture
                .set(picture(reconstruction.truth()), TextureOptions::NEAREST);
            self.estimate_texture
                .set(picture(&reconstruction.aligned()), TextureOptions::NEAREST);
        }
    }

    /// Runs the iterations for one frame.
    fn advance(&mut self, ctx: &egui::Context) {
        let Some(reconstruction) = self.reconstruction.as_mut().filter(|_| self.running) else {
            return;
        };

        reconstruction.run(self.algorithm, self.beta, self.speed);
        self.estimate_texture
            .set(picture(&reconstruction.aligned()), TextureOptions::NEAREST);
        self.running = !reconstruction.is_solved() && reconstruction.latest().iteration < PATIENCE;
        ctx.request_repaint();
    }

    /// Shows all controls.
    fn controls(&mut self, ui: &mut Ui) {
        ui.label(
            RichText::new("phase-retrieval")
                .size(22.0)
                .color(theme::STRONG),
        );
        ui.label(
            RichText::new(
                "A camera records how bright light is, but not its phase. These algorithms find the phase again.",
            )
            .color(theme::MUTED),
        );

        self.object_controls(ui);
        self.algorithm_controls(ui);
        self.run_controls(ui);

        heading(ui, "Colours of the pictures");
        ui.label(
            RichText::new("Hue shows the phase, brightness the amplitude.").color(theme::MUTED),
        );
        phase_scale(ui);
    }

    /// Shows the controls for the object and the start.
    fn object_controls(&mut self, ui: &mut Ui) {
        heading(ui, "Object");
        let before = self.object;
        ui.horizontal(|ui| {
            for object in Object::ALL {
                ui.selectable_value(&mut self.object, object, object.name());
            }
        });

        if self.object != before {
            self.seed = 0;
            self.restart();
        }
    }

    /// Shows the controls for the algorithm.
    fn algorithm_controls(&mut self, ui: &mut Ui) {
        heading(ui, "Algorithm");
        let before = self.algorithm;
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.algorithm,
                Algorithm::Hybrid,
                "Hybrid input-output",
            );
            ui.selectable_value(
                &mut self.algorithm,
                Algorithm::ErrorReduction,
                "Error reduction",
            );
        });

        let hint = match self.algorithm {
            Algorithm::Hybrid => {
                "Pushes light out of the empty area around the object, and so escapes dead ends. Every 21st iteration is error reduction."
            }
            Algorithm::ErrorReduction => {
                "Never gets worse, but usually gets stuck long before the goal."
            }
        };
        ui.label(RichText::new(hint).color(theme::MUTED));

        ui.add_enabled_ui(self.algorithm == Algorithm::Hybrid, |ui| {
            labelled(
                ui,
                "Feedback β",
                Slider::new(&mut self.beta, 0.5..=1.0).fixed_decimals(2),
            );
        });

        if self.algorithm != before {
            self.restart();
        }
    }

    /// Shows the controls for the search.
    fn run_controls(&mut self, ui: &mut Ui) {
        heading(ui, "Search");
        labelled(
            ui,
            "Iterations per frame",
            Slider::new(&mut self.speed, 1..=40),
        );

        let solved = self
            .reconstruction
            .as_ref()
            .is_some_and(Reconstruction::is_solved);
        ui.horizontal(|ui| {
            let name = if self.running { "Pause" } else { "Continue" };
            if ui.add_enabled(!solved, egui::Button::new(name)).clicked() {
                self.running = !self.running;
            }
            if ui
                .button("Again")
                .on_hover_text("Starts from the same random phases")
                .clicked()
            {
                self.restart();
            }
            if ui
                .button("New start")
                .on_hover_text("Starts from other random phases")
                .clicked()
            {
                self.seed += 1;
                self.restart();
            }
        });
    }

    /// Shows the three pictures and the progress.
    fn results(&self, ui: &mut Ui) {
        const GAP: f32 = 18.0;

        let Some(reconstruction) = &self.reconstruction else {
            ui.label("The camera recorded something impossible.");
            return;
        };
        let space = ui.available_size();
        let side = ((space.x - 2.0 * GAP) / 3.0)
            .min(space.y - 280.0)
            .max(120.0);
        let pictures = [
            (
                "What the camera records",
                "brightness only",
                &self.camera_texture,
                1.0,
            ),
            ("What the algorithm finds", "", &self.estimate_texture, CROP),
            ("The truth", "for comparison", &self.truth_texture, CROP),
        ];

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (title, text, texture, share) in pictures {
                ui.vertical(|ui| {
                    ui.set_width(side);
                    caption(ui, title, text);
                    let (response, painter) =
                        ui.allocate_painter(Vec2::splat(side), Sense::hover());
                    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(share, share));
                    painter.image(texture.id(), response.rect, uv, Color32::WHITE);
                });
            }
        });

        ui.add_space(14.0);
        self.status(ui, reconstruction);
        chart::show(ui, ui.available_size(), reconstruction.history());
    }

    /// Shows the numbers above the chart. They are its legend as well.
    fn status(&self, ui: &mut Ui, reconstruction: &Reconstruction) {
        let progress = reconstruction.latest();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let state = if reconstruction.is_solved() {
                "Phase found"
            } else if self.running {
                "Searching"
            } else {
                "Paused"
            };
            ui.label(RichText::new(state).size(15.0).color(theme::STRONG));
            ui.label(
                RichText::new(format!("{} iterations", progress.iteration)).color(theme::MUTED),
            );
            ui.add_space(20.0);
            key(
                ui,
                chart::RESIDUAL,
                "Difference from the recording",
                progress.residual,
            );
            ui.add_space(14.0);
            key(
                ui,
                chart::ERROR,
                "Difference from the truth",
                progress.error,
            );
        });
    }
}

impl eframe::App for Viewer {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("controls")
            .exact_size(320.0)
            .resizable(false)
            .frame(Frame::new().fill(theme::PANEL).inner_margin(16.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
            });

        self.advance(ui.ctx());

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::SPACE).inner_margin(20.0))
            .show(ui, |ui| self.results(ui));
    }
}

/// Returns a picture of a wave.
fn picture(wave: &[num_complex::Complex<f64>]) -> ColorImage {
    ColorImage::new(
        [SIZE, SIZE],
        wave.iter().map(|&value| complex(value)).collect(),
    )
}

/// Returns a picture of the light on the camera with the origin in the centre.
fn camera_picture(amplitudes: &[f64]) -> ColorImage {
    let brightest = amplitudes.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
    let centred = |index: usize| (index + SIZE / 2) % SIZE;
    let pixel = |index: usize| {
        let amplitude = amplitudes[centred(index / SIZE) * SIZE + centred(index % SIZE)];
        glow((amplitude / brightest).powi(2) as f32)
    };

    ColorImage::new([SIZE, SIZE], (0..SIZE * SIZE).map(pixel).collect())
}

/// Shows the heading of a group of controls.
fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(14.0);
    ui.label(RichText::new(text).size(15.0).color(theme::STRONG));
}

/// Shows a slider below its name.
fn labelled(ui: &mut Ui, name: &str, slider: Slider<'_>) {
    let label = ui.label(RichText::new(name).color(theme::MUTED));
    ui.add(slider).labelled_by(label.id);
}

/// Shows the title of a picture with a short explanation.
fn caption(ui: &mut Ui, title: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(RichText::new(title).size(15.0).color(theme::STRONG));
        ui.label(RichText::new(text).color(theme::MUTED));
    });
}

/// Shows the name and the current value of a line in the chart.
fn key(ui: &mut Ui, colour: Color32, name: &str, value: f64) {
    let (response, painter) = ui.allocate_painter(vec2(18.0, 10.0), Sense::hover());
    let rect = response.rect;
    painter.hline(rect.x_range(), rect.center().y, Stroke::new(3.0, colour));
    ui.label(RichText::new(name).color(theme::MUTED));
    ui.label(RichText::new(format!("{value:.1e}")).color(theme::STRONG));
}

/// Shows which colour stands for which phase.
fn phase_scale(ui: &mut Ui) {
    const PARTS: u16 = 96;

    let (response, painter) = ui.allocate_painter(vec2(ui.available_width(), 28.0), Sense::hover());
    let rect = response.rect;
    let mut mesh = egui::Mesh::default();

    for part in 0..=PARTS {
        let share = f32::from(part) / f32::from(PARTS);
        let x = rect.left() + rect.width() * share;
        let colour = hue((share - 0.5) * TAU);
        mesh.colored_vertex(pos2(x, rect.top()), colour);
        mesh.colored_vertex(pos2(x, rect.top() + 9.0), colour);
    }
    for part in 1..=u32::from(PARTS) {
        let corner = 2 * part;
        mesh.add_triangle(corner - 2, corner - 1, corner);
        mesh.add_triangle(corner - 1, corner, corner + 1);
    }
    painter.add(egui::Shape::mesh(mesh));

    let labels = [
        (rect.left(), Align2::LEFT_BOTTOM, "−π"),
        (rect.center().x, Align2::CENTER_BOTTOM, "0"),
        (rect.right(), Align2::RIGHT_BOTTOM, "π"),
    ];
    for (x, align, label) in labels {
        let anchor = pos2(x, rect.bottom());
        painter.text(
            anchor,
            align,
            label,
            FontId::proportional(11.0),
            theme::MUTED,
        );
    }
}
