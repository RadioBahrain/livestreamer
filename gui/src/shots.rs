//! The four documentation screenshots, rendered and encoded reproducibly.
//!
//! `src/bin/screenshot.rs` writes these files and the integration test in
//! `tests/screenshots.rs` compares them against what is committed, so the
//! documented command always reproduces the docs byte for byte.

use std::io;
use std::path::Path;

use egui::{Context, Vec2};
use tiny_skia::Pixmap;

use crate::app::StudioApp;
use crate::model::{plugin_rows, View};
use crate::{palette, render, theme};

/// Window size in points.
pub const SIZE: Vec2 = Vec2::new(1280.0, 820.0);
/// Pixels per point, i.e. the screenshot scale factor.
pub const PIXELS_PER_POINT: f32 = 1.25;

/// Every screenshot, in the order the renderer writes them.
pub const SCREENS: [(View, &str); 4] = [
    (View::Stream, "gui-stream.png"),
    (View::Plugins, "gui-plugins.png"),
    (View::Settings, "gui-settings.png"),
    (View::About, "gui-about.png"),
];

/// Render one view with the recorded demo session.
pub fn render_screen(view: View) -> Pixmap {
    let mut app = StudioApp::sample();
    app.studio.view = view;
    app.studio.plugins = plugin_rows();

    let ctx = Context::default();
    theme::install(&ctx);

    render::render_ui(&ctx, SIZE, PIXELS_PER_POINT, |ctx| {
        app.ui(ctx);
    })
}

/// Render and encode one view exactly as it is committed.
pub fn png_bytes(view: View) -> Vec<u8> {
    palette::quantize(&render_screen(view)).encode()
}

/// Write every screenshot into `dir`, creating it if needed.
pub fn write_all(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for (view, filename) in SCREENS {
        let path = dir.join(filename);
        let bytes = palette::save(&render_screen(view), &path)?;
        println!("wrote {} ({bytes} bytes)", path.display());
    }
    Ok(())
}

/// Compare the committed screenshots in `dir` with freshly rendered ones.
///
/// Returns a description of every file that differs, or `Ok(())` when the
/// committed images are exactly what the renderer produces.
pub fn check(dir: &Path) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();

    for (view, filename) in SCREENS {
        let path = dir.join(filename);
        match std::fs::read(&path) {
            Ok(committed) => {
                let rendered = png_bytes(view);
                if committed != rendered {
                    problems.push(format!(
                        "{filename}: committed image is {} bytes, renderer produces {}",
                        committed.len(),
                        rendered.len()
                    ));
                }
            }
            Err(error) => problems.push(format!("{}: {error}", path.display())),
        }
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_is_deterministic() {
        // Two renders of the smallest view must produce identical bytes.
        let first = png_bytes(View::About);
        let second = png_bytes(View::About);
        assert_eq!(first, second);
        assert_eq!(&first[1..4], b"PNG");
    }
}
