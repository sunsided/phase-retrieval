//! Renders the window without a display.

use eframe::egui::Event;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use phase_retrieval_viewer::Viewer;

/// Clicks on the named controls, runs the search for `frames` frames and saves a picture in
/// `docs/`.
fn picture(name: &str, clicks: &[&str], frames: usize) {
    let mut harness = Harness::builder()
        .with_size([1440.0, 860.0])
        .wgpu()
        .build_eframe(|cc| Viewer::new(&cc.egui_ctx));
    harness.run_steps(2);

    for &label in clicks {
        harness.get_by_label(label).click();
        harness.run_steps(2);
    }

    harness.event(Event::PointerGone);
    harness.run_steps(frames);

    let image = harness.render().expect("needs a graphics adapter");
    let path = format!("{}/../docs/{name}.png", env!("CARGO_MANIFEST_DIR"));
    image.save(path).expect("docs/ is writable");
}

/// Writes the pictures for the README. Run with `task viewer:pictures`.
#[test]
#[ignore = "needs a graphics adapter and writes to docs/"]
fn writes_the_pictures() {
    picture("searching", &[], 70);
    picture("found", &["Text"], 2000);
}
