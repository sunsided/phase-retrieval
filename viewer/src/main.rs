//! Interactive window into the `phase-retrieval` crate, on the desktop and in the browser.

#[cfg(target_arch = "wasm32")]
mod web;

/// Opens the window.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    use eframe::egui::ViewportBuilder;
    use phase_retrieval_viewer::Viewer;

    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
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

/// Starts the viewer on the page.
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}
