//! Interactive window into the `phase-retrieval` crate.

use eframe::egui;
use phase_retrieval_viewer::Viewer;

/// Opens the window.
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 640.0])
            .with_title("phase-retrieval"),
        ..Default::default()
    };

    eframe::run_native(
        "phase-retrieval",
        options,
        Box::new(|cc| Ok(Box::new(Viewer::new(&cc.egui_ctx)))),
    )
}
