//! Livestreamer Studio — native desktop front-end for the livestreamer CLI.

use egui::ViewportBuilder;
use livestreamer_studio::{app::StudioApp, theme};

/// Local wrapper: `eframe::App` can only be implemented for a type defined
/// in this crate.
struct Gui {
    app: StudioApp,
}

impl eframe::App for Gui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.ui(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let c = theme::BG;
        [
            c.r() as f32 / 255.0,
            c.g() as f32 / 255.0,
            c.b() as f32 / 255.0,
            1.0,
        ]
    }
}

fn main() -> eframe::Result<()> {
    let demo = std::env::args().any(|arg| arg == "--demo");

    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([1040.0, 700.0])
            .with_title("Livestreamer Studio"),
        ..Default::default()
    };

    eframe::run_native(
        "Livestreamer Studio",
        options,
        Box::new(move |cc| {
            theme::install(&cc.egui_ctx);
            let app = if demo {
                StudioApp::sample()
            } else {
                StudioApp::new()
            };
            Ok(Box::new(Gui { app }))
        }),
    )
}
