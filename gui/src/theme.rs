//! Palette, typography and small drawing helpers shared by every view.

use egui::{
    Color32, Context, FontFamily, FontId, Painter, Pos2, Rect, Rounding, Stroke, TextStyle, Vec2,
};

pub const BG: Color32 = Color32::from_rgb(0x0B, 0x0F, 0x14);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x0E, 0x13, 0x1A);
pub const CARD: Color32 = Color32::from_rgb(0x13, 0x1A, 0x23);
pub const CARD_ALT: Color32 = Color32::from_rgb(0x17, 0x1F, 0x2A);
pub const BORDER: Color32 = Color32::from_rgb(0x22, 0x2C, 0x39);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(0x1B, 0x24, 0x30);
pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF7);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9A, 0xA8, 0xBB);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x6B, 0x79, 0x8C);
pub const ACCENT: Color32 = Color32::from_rgb(0x7C, 0x5C, 0xFF);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x54, 0x3F, 0xB8);
pub const GREEN: Color32 = Color32::from_rgb(0x38, 0xD3, 0x9F);
pub const AMBER: Color32 = Color32::from_rgb(0xF0, 0xB4, 0x29);
pub const RED: Color32 = Color32::from_rgb(0xF4, 0x62, 0x6D);
pub const BLUE: Color32 = Color32::from_rgb(0x4E, 0xA1, 0xFF);

/// A translucent version of a colour, used for tinted backgrounds.
pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn border_stroke() -> Stroke {
    Stroke::new(1.0_f32, BORDER)
}

/// Install the dark, neutral studio theme.
pub fn install(ctx: &Context) {
    let mut style = (*ctx.style()).clone();

    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(21.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(13.5, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        ),
    ]
    .into();

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;

    let visuals = &mut style.visuals;
    visuals.dark_mode = true;
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = Color32::from_rgb(0x0A, 0x0E, 0x13);
    visuals.faint_bg_color = CARD_ALT;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = alpha(ACCENT, 70);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.widgets.noninteractive.bg_stroke = border_stroke();
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DIM);
    visuals.widgets.inactive.bg_fill = CARD_ALT;
    visuals.widgets.inactive.weak_bg_fill = CARD_ALT;
    visuals.widgets.inactive.bg_stroke = border_stroke();
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x1F, 0x28, 0x35);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x1F, 0x28, 0x35);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x33, 0x40, 0x52));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x26, 0x31, 0x40);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x26, 0x31, 0x40);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_DIM);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.open.bg_fill = CARD_ALT;
    visuals.widgets.open.bg_stroke = border_stroke();
    visuals.window_rounding = Rounding::same(12.0);
    visuals.menu_rounding = Rounding::same(10.0);

    ctx.set_style(style);
}

/// Simple geometric icons drawn directly on the painter, so the UI never
/// depends on an icon font being present.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Layers,
    Sliders,
    Info,
    Search,
    Link,
    Folder,
    Sun,
    Moon,
    Chevron,
}

pub fn icon(painter: &Painter, rect: Rect, kind: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new(1.6_f32, color);
    match kind {
        Icon::Play => {
            let r = s * 0.32;
            let pts = vec![
                Pos2::new(c.x - r * 0.7, c.y - r),
                Pos2::new(c.x - r * 0.7, c.y + r),
                Pos2::new(c.x + r, c.y),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Layers => {
            let w = s * 0.30;
            for i in 0..3 {
                let y = c.y - w * 0.9 + i as f32 * w * 0.85;
                let pts = vec![
                    Pos2::new(c.x - w, y),
                    Pos2::new(c.x, y - w * 0.55),
                    Pos2::new(c.x + w, y),
                    Pos2::new(c.x, y + w * 0.55),
                ];
                painter.add(egui::Shape::closed_line(pts, stroke));
            }
        }
        Icon::Sliders => {
            let w = s * 0.34;
            for (i, x) in [c.x - w, c.x, c.x + w].iter().enumerate() {
                painter.line_segment(
                    [Pos2::new(*x, c.y - s * 0.26), Pos2::new(*x, c.y + s * 0.26)],
                    stroke,
                );
                let knob_y = c.y + [-s * 0.12, s * 0.10, -s * 0.04][i];
                painter.circle_filled(Pos2::new(*x, knob_y), s * 0.09, color);
            }
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.33, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - s * 0.15), s * 0.045, color);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - s * 0.03),
                    Pos2::new(c.x, c.y + s * 0.16),
                ],
                stroke,
            );
        }
        Icon::Search => {
            painter.circle_stroke(Pos2::new(c.x - s * 0.05, c.y - s * 0.05), s * 0.22, stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x + s * 0.10, c.y + s * 0.10),
                    Pos2::new(c.x + s * 0.28, c.y + s * 0.28),
                ],
                stroke,
            );
        }
        Icon::Link => {
            let r = s * 0.20;
            painter.circle_stroke(Pos2::new(c.x - s * 0.14, c.y), r, stroke);
            painter.circle_stroke(Pos2::new(c.x + s * 0.14, c.y), r, stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.05, c.y - s * 0.06),
                    Pos2::new(c.x + s * 0.05, c.y + s * 0.06),
                ],
                stroke,
            );
        }
        Icon::Folder => {
            let w = s * 0.30;
            let rect = Rect::from_center_size(c, Vec2::new(w * 2.0, w * 1.4));
            painter.rect_stroke(rect, 2.0, stroke);
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.left() + w * 0.55, rect.top()),
                ],
                stroke,
            );
        }
        Icon::Sun => {
            painter.circle_stroke(c, s * 0.18, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let p0 = c + Vec2::new(a.cos(), a.sin()) * (s * 0.25);
                let p1 = c + Vec2::new(a.cos(), a.sin()) * (s * 0.34);
                painter.line_segment([p0, p1], stroke);
            }
        }
        Icon::Moon => {
            painter.circle_stroke(c, s * 0.26, stroke);
            painter.circle_filled(Pos2::new(c.x + s * 0.14, c.y - s * 0.12), s * 0.22, CARD);
        }
        Icon::Chevron => {
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.10, c.y - s * 0.05),
                    Pos2::new(c.x, c.y + s * 0.07),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y + s * 0.07),
                    Pos2::new(c.x + s * 0.10, c.y - s * 0.05),
                ],
                stroke,
            );
        }
    }
}

/// A rounded card container.
pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(CARD)
        .stroke(border_stroke())
        .rounding(Rounding::same(12.0))
        .inner_margin(16.0)
        .show(ui, add);
}
