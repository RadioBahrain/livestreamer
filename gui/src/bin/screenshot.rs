//! Render the interface to PNG files without a display server.
//!
//! ```
//! cargo run --manifest-path gui/Cargo.toml --bin screenshot -- docs/_static
//! ```

use std::path::PathBuf;

use egui::{Context, Vec2};
use livestreamer_studio::{
    app::StudioApp,
    model::{PluginRow, View},
    render, theme,
};

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("docs/_static"));
    std::fs::create_dir_all(&out_dir).expect("create output directory");

    let size = Vec2::new(1280.0, 820.0);
    let ppp = 1.25;

    let shots = [
        (View::Stream, "gui-stream.png"),
        (View::Plugins, "gui-plugins.png"),
        (View::Settings, "gui-settings.png"),
        (View::About, "gui-about.png"),
    ];

    for (view, filename) in shots {
        let mut app = StudioApp::sample();
        app.studio.view = view;
        app.studio.plugins = livestreamer_studio::model::plugin_rows()
            .into_iter()
            .map(|p: PluginRow| p)
            .collect();

        let ctx = Context::default();
        theme::install(&ctx);

        let pixmap = render::render_ui(&ctx, size, ppp, |ctx| {
            app.ui(ctx);
        });

        let path = out_dir.join(filename);
        pixmap.save_png(&path).expect("write png");
        println!("wrote {} ({}x{})", path.display(), pixmap.width(), pixmap.height());
    }
}
