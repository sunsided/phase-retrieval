//! A line chart of the progress with a logarithmic scale.

use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2,
};

use crate::reconstruction::Progress;
use crate::theme;

/// Colour of the difference from the measurement.
pub const RESIDUAL: Color32 = Color32::from_rgb(201, 146, 74);

/// Colour of the difference from the truth.
pub const ERROR: Color32 = Color32::from_rgb(79, 143, 224);

/// Powers of ten at the bottom of the chart.
const BOTTOM: f32 = -11.0;

/// Space left of the chart for labels.
const LEFT: f32 = 42.0;

/// Space below the chart for labels.
const AXIS: f32 = 20.0;

/// Fewest iterations that the chart spans.
const SHORTEST: usize = 600;

/// Returns the position of `value` as a share of the height, from 0 at the bottom to 1.
fn height(value: f64) -> f32 {
    (1.0 - value.max(1e-30).log10() as f32 / BOTTOM).clamp(0.0, 1.0)
}

/// Picks the value that a line shows.
type Value = fn(&Progress) -> f64;

/// The lines of the chart: colours and values.
const SERIES: [(Color32, Value); 2] = [
    (RESIDUAL, |progress| progress.residual),
    (ERROR, |progress| progress.error),
];

/// Where values are on the screen.
struct Axes {
    /// The area of the lines.
    area: Rect,
    /// The iteration at the right end.
    last: f32,
}

impl Axes {
    /// Returns the position of a value.
    fn position(&self, iteration: usize, value: f64) -> Pos2 {
        pos2(
            self.area.left() + self.area.width() * iteration as f32 / self.last,
            self.area.bottom() - self.area.height() * height(value),
        )
    }

    /// Returns the progress that is closest to a horizontal position.
    fn nearest<'a>(&self, x: f32, history: &'a [Progress]) -> Option<&'a Progress> {
        let iteration = (x - self.area.left()) / self.area.width() * self.last;
        let distance = |progress: &&Progress| (progress.iteration as f32 - iteration).abs();

        history
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    /// Draws grid lines and labels.
    fn draw(&self, painter: &Painter) {
        let label = FontId::proportional(11.0);
        let (area, bottom) = (self.area, self.area.bottom());

        for (value, name) in [(1.0, "1"), (1e-3, "0.001"), (1e-6, "1e-6"), (1e-9, "1e-9")] {
            let y = self.position(0, value).y;
            painter.hline(area.x_range(), y, Stroke::new(1.0, theme::GRID));
            let anchor = pos2(area.left() - 8.0, y);
            painter.text(
                anchor,
                Align2::RIGHT_CENTER,
                name,
                label.clone(),
                theme::MUTED,
            );
        }

        painter.hline(area.x_range(), bottom, Stroke::new(1.0, theme::MUTED));
        let start = pos2(area.left(), bottom + 4.0);
        let end = pos2(area.right(), bottom + 4.0);
        let name = format!("{:.0} iterations", self.last);
        painter.text(start, Align2::LEFT_TOP, "0", label.clone(), theme::MUTED);
        painter.text(end, Align2::RIGHT_TOP, name, label, theme::MUTED);
    }
}

/// Draws the history of a reconstruction. Hovering shows single values.
pub fn show(ui: &mut Ui, size: Vec2, history: &[Progress]) {
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let outer = response.rect;
    let area = Rect::from_min_max(outer.min + vec2(LEFT, 8.0), outer.max - vec2(8.0, AXIS));
    let last = history
        .last()
        .map_or(0, |progress| progress.iteration)
        .max(SHORTEST);
    let axes = Axes {
        area,
        last: last as f32,
    };
    axes.draw(&painter);

    for (colour, value) in SERIES {
        let points = history
            .iter()
            .map(|p| axes.position(p.iteration, value(p)))
            .collect();
        painter.add(Shape::line(points, Stroke::new(2.0, colour)));
    }

    let mouse = response.hover_pos();
    let Some(progress) = mouse.and_then(|mouse| axes.nearest(mouse.x, history)) else {
        return;
    };

    let x = axes.position(progress.iteration, 1.0).x;
    painter.vline(x, area.y_range(), Stroke::new(1.0, theme::MUTED));
    for (colour, value) in SERIES {
        let point = axes.position(progress.iteration, value(progress));
        painter.circle(point, 4.0, colour, Stroke::new(2.0, theme::SPACE));
    }

    response.on_hover_text_at_pointer(format!(
        "Iteration {}\nDifference from the recording: {:.1e}\nDifference from the truth: {:.1e}",
        progress.iteration, progress.residual, progress.error
    ));
}
