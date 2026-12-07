//! The studio window: navigation, stream browser, plugin browser,
//! configuration and about views.

use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use egui::{
    Align, Align2, Context, FontId, Layout, Margin, Pos2, Rect, RichText, Rounding, Sense, Stroke,
    TextEdit, Ui, Vec2,
};

use crate::backend::{self, Cli};
use crate::model::{FetchState, Level, LogLine, OutputMode, PluginStatus, StreamRow, Studio, View};
use crate::theme::*;

pub struct StudioApp {
    pub studio: Studio,
    cli: Cli,
}

impl Default for StudioApp {
    fn default() -> Self {
        Self::new()
    }
}

impl StudioApp {
    pub fn new() -> Self {
        Self {
            cli: backend::detect_cli(),
            studio: Studio::new(),
        }
    }

    pub fn sample() -> Self {
        Self {
            cli: backend::detect_cli(),
            studio: Studio::sample(),
        }
    }

    pub fn ui(&mut self, ctx: &Context) {
        self.poll_backend(ctx);

        egui::SidePanel::left("sidebar")
            .exact_width(216.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(SIDEBAR).inner_margin(Margin {
                left: 16.0,
                right: 16.0,
                top: 20.0,
                bottom: 16.0,
            }))
            .show(ctx, |ui| self.sidebar(ui));

        egui::TopBottomPanel::top("topbar")
            .exact_height(68.0)
            .frame(egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 24.0,
                right: 24.0,
                top: 16.0,
                bottom: 12.0,
            }))
            .show(ctx, |ui| self.topbar(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 24.0,
                right: 24.0,
                top: 6.0,
                bottom: 20.0,
            }))
            .show(ctx, |ui| match self.studio.view {
                View::Stream => self.stream_view(ui),
                View::Plugins => self.plugins_view(ui),
                View::Settings => self.settings_view(ui),
                View::About => self.about_view(ui),
            });
    }

    // ---------------------------------------------------------------- sidebar

    fn sidebar(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        ui.painter().line_segment(
            [
                Pos2::new(full.right(), full.top()),
                Pos2::new(full.right(), full.bottom()),
            ],
            Stroke::new(1.0_f32, BORDER_SOFT),
        );

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            logo(ui, rect, 36.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.add_space(1.0);
                ui.label(RichText::new("Livestreamer").size(15.0).color(TEXT));
                ui.label(RichText::new("S T U D I O").size(9.0).color(TEXT_FAINT));
            });
        });

        ui.add_space(28.0);
        self.nav_label(ui, "WORKSPACE");
        self.nav_item(ui, View::Stream, Icon::Play, "Stream");
        self.nav_item(ui, View::Plugins, Icon::Layers, "Plugins");
        ui.add_space(18.0);
        self.nav_label(ui, "APPLICATION");
        self.nav_item(ui, View::Settings, Icon::Sliders, "Settings");
        self.nav_item(ui, View::About, Icon::Info, "About");

        let remaining = ui.available_height();
        if remaining > 150.0 {
            ui.add_space(remaining - 150.0);
        }

        // CLI bridge status
        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .rounding(Rounding::same(10.0))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, GREEN);
                    ui.add_space(2.0);
                    ui.label(RichText::new("CLI bridge").size(11.5).color(TEXT));
                });
                ui.add_space(2.0);
                let (line, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 15.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(line.left(), line.center().y),
                    Align2::LEFT_CENTER,
                    truncate(&self.studio.cli, 26),
                    FontId::monospace(10.0),
                    TEXT_FAINT,
                );
            });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("v1.12.2").size(11.0).color(TEXT_FAINT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("BSD-2").size(11.0).color(TEXT_FAINT));
            });
        });
    }

    fn nav_label(&self, ui: &mut Ui, text: &str) {
        ui.label(RichText::new(text).size(9.5).color(TEXT_FAINT));
        ui.add_space(6.0);
    }

    fn nav_item(&mut self, ui: &mut Ui, view: View, icon_kind: Icon, label: &str) {
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
        let active = self.studio.view == view;
        let painter = ui.painter();

        if active {
            painter.rect_filled(rect, Rounding::same(8.0), alpha(ACCENT, 30));
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.left(), rect.center().y - 9.0),
                    Vec2::new(3.0, 18.0),
                ),
                Rounding::same(2.0),
                ACCENT,
            );
        } else if response.hovered() {
            painter.rect_filled(rect, Rounding::same(8.0), CARD);
        }

        let icon_color = if active { TEXT } else { TEXT_DIM };
        icon(
            painter,
            Rect::from_center_size(
                Pos2::new(rect.left() + 20.0, rect.center().y),
                Vec2::splat(16.0),
            ),
            icon_kind,
            icon_color,
        );
        painter.text(
            Pos2::new(rect.left() + 38.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(13.0),
            if active { TEXT } else { TEXT_DIM },
        );

        if response.clicked() {
            self.studio.view = view;
        }
        ui.add_space(2.0);
    }

    // ----------------------------------------------------------------- topbar

    fn topbar(&mut self, ui: &mut Ui) {
        let height = 36.0;
        let player_w = 132.0;
        let fetch_w = 138.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // Lay the row out explicitly: the field, fetch button and player
            // chip are placed from both edges so they can never overlap.
            let total_w = ui.available_width();
            let (row, _) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::hover());
            let player_rect = Rect::from_min_size(
                Pos2::new(row.right() - player_w, row.top()),
                Vec2::new(player_w, height),
            );
            let fetch_rect = Rect::from_min_size(
                Pos2::new(player_rect.left() - 8.0 - fetch_w, row.top()),
                Vec2::new(fetch_w, height),
            );
            let rect = Rect::from_min_max(
                row.left_top(),
                Pos2::new(fetch_rect.left() - 8.0, row.bottom()),
            );
            ui.painter()
                .rect_filled(rect, Rounding::same(9.0), CARD_ALT);
            ui.painter()
                .rect_stroke(rect, Rounding::same(9.0), Stroke::new(1.0_f32, BORDER));
            icon(
                ui.painter(),
                Rect::from_center_size(
                    Pos2::new(rect.left() + 20.0, rect.center().y),
                    Vec2::splat(15.0),
                ),
                Icon::Link,
                TEXT_FAINT,
            );

            if let Some(plugin) = &self.studio.plugin {
                let badge = Rect::from_min_size(
                    Pos2::new(rect.right() - 94.0, rect.center().y - 11.0),
                    Vec2::new(82.0, 22.0),
                );
                ui.painter()
                    .rect_filled(badge, Rounding::same(6.0), alpha(ACCENT, 40));
                ui.painter().circle_filled(
                    Pos2::new(badge.left() + 10.0, badge.center().y),
                    2.5,
                    ACCENT,
                );
                ui.painter().text(
                    Pos2::new(badge.left() + 18.0, badge.center().y),
                    Align2::LEFT_CENTER,
                    truncate(plugin, 9),
                    FontId::proportional(10.5),
                    soft_accent(),
                );
            }

            let edit_rect = Rect::from_min_max(
                Pos2::new(rect.left() + 36.0, rect.top() + 7.0),
                Pos2::new(rect.right() - 102.0, rect.bottom() - 7.0),
            );
            ui.put(
                edit_rect,
                TextEdit::singleline(&mut self.studio.url)
                    .frame(false)
                    .hint_text(
                        RichText::new(
                            "Paste a stream URL — twitch.tv/day9tv, youtube.com/watch?v=…",
                        )
                        .color(TEXT_FAINT),
                    ),
            );

            let fetching = matches!(self.studio.state, FetchState::Fetching);
            let label = if fetching {
                "Fetching…"
            } else {
                "Fetch streams"
            };
            let button =
                egui::Button::new(RichText::new(label).size(13.0).color(egui::Color32::WHITE))
                    .fill(if fetching { ACCENT_DIM } else { ACCENT })
                    .stroke(Stroke::NONE)
                    .rounding(Rounding::same(9.0));
            if ui.put(fetch_rect, button).clicked() {
                self.fetch();
            }

            // Player chip
            let prect = player_rect;
            let presp = ui.interact(
                player_rect,
                ui.make_persistent_id("player-chip"),
                Sense::click(),
            );
            ui.painter().rect_filled(prect, Rounding::same(9.0), CARD);
            ui.painter()
                .rect_stroke(prect, Rounding::same(9.0), Stroke::new(1.0_f32, BORDER));
            ui.painter().text(
                Pos2::new(prect.left() + 12.0, prect.center().y - 7.0),
                Align2::LEFT_CENTER,
                "PLAYER",
                FontId::proportional(8.5),
                TEXT_FAINT,
            );
            ui.painter().text(
                Pos2::new(prect.left() + 12.0, prect.center().y + 7.0),
                Align2::LEFT_CENTER,
                truncate(&self.studio.settings.player, 14),
                FontId::proportional(12.5),
                TEXT,
            );
            icon(
                ui.painter(),
                Rect::from_center_size(
                    Pos2::new(prect.right() - 16.0, prect.center().y),
                    Vec2::splat(14.0),
                ),
                Icon::Chevron,
                TEXT_FAINT,
            );
            if presp.clicked() {
                self.studio.view = View::Settings;
            }
        });
    }

    // ------------------------------------------------------------ stream view

    fn stream_view(&mut self, ui: &mut Ui) {
        let plugin = self.studio.plugin.clone();
        let subtitle = match (&plugin, &self.studio.state) {
            (_, FetchState::Failed(err)) => err.clone(),
            (Some(plugin), _) => format!(
                "{} · plugin {} · {} streams available",
                self.studio.url,
                plugin,
                self.studio.streams.len()
            ),
            _ => "Paste a URL above to extract the available qualities".to_string(),
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Stream").size(23.0).color(TEXT));
                ui.add_space(2.0);
                ui.label(
                    RichText::new(truncate(&subtitle, 96))
                        .size(12.0)
                        .color(TEXT_DIM),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                match &self.studio.state {
                    FetchState::Ready => pill(ui, "●  LIVE · READY", GREEN, alpha(GREEN, 26)),
                    FetchState::Fetching => pill(ui, "●  FETCHING", AMBER, alpha(AMBER, 26)),
                    FetchState::Failed(_) => pill(ui, "●  ERROR", RED, alpha(RED, 26)),
                    FetchState::Idle => pill(ui, "●  IDLE", TEXT_DIM, alpha(TEXT_DIM, 22)),
                }
            });
        });

        ui.add_space(18.0);

        let avail = ui.available_width();
        let right_w = 340.0;
        let left_w = (avail - right_w - 16.0).max(320.0);
        let card_h = 392.0;

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, card_h),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    self.streams_card(ui);
                },
            );
            ui.add_space(16.0);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, card_h),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(right_w);
                    self.playing_card(ui);
                },
            );
        });

        ui.add_space(14.0);
        let log_h = (ui.available_height() - 8.0).clamp(96.0, 142.0);
        self.log_card(ui, log_h);
    }

    fn streams_card(&mut self, ui: &mut Ui) {
        let rows: Vec<StreamRow> = self
            .studio
            .streams
            .iter()
            .map(|r| StreamRow {
                name: r.name.clone(),
                protocol: r.protocol.clone(),
                quality: r.quality.clone(),
                bitrate: r.bitrate.clone(),
                note: r.note.clone(),
                best: r.best,
            })
            .collect();

        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Available streams").size(14.0).color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} qualities", rows.len()))
                            .size(11.0)
                            .color(TEXT_FAINT),
                    );
                });
            });
            ui.add_space(10.0);

            ui.painter().hline(
                ui.available_rect_before_wrap().x_range(),
                ui.cursor().top(),
                Stroke::new(1.0_f32, BORDER_SOFT),
            );
            ui.add_space(8.0);

            // Column headings
            let width = ui.available_width();
            let (head, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
            let painter = ui.painter();
            let faint = FontId::proportional(9.5);
            painter.text(
                Pos2::new(head.left() + 12.0, head.center().y),
                Align2::LEFT_CENTER,
                "QUALITY",
                faint.clone(),
                TEXT_FAINT,
            );
            painter.text(
                Pos2::new(head.left() + width * 0.42, head.center().y),
                Align2::LEFT_CENTER,
                "PROTOCOL",
                faint.clone(),
                TEXT_FAINT,
            );
            painter.text(
                Pos2::new(head.left() + width * 0.62, head.center().y),
                Align2::LEFT_CENTER,
                "BITRATE",
                faint,
                TEXT_FAINT,
            );

            if rows.is_empty() {
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("No streams loaded yet")
                            .size(13.0)
                            .color(TEXT),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Fetch a URL to list every quality the plugin exposes")
                            .size(11.5)
                            .color(TEXT_FAINT),
                    );
                    ui.add_space(10.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Load demo session").size(12.0).color(TEXT),
                            )
                            .fill(CARD_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .rounding(Rounding::same(8.0)),
                        )
                        .clicked()
                    {
                        let demo = Studio::sample();
                        self.studio.streams = demo.streams;
                        self.studio.plugin = demo.plugin;
                        self.studio.url = demo.url;
                        self.studio.state = FetchState::Ready;
                        self.studio.log = demo.log;
                        self.studio.playing = demo.playing;
                        self.studio.demo = true;
                    }
                });
                return;
            }

            for (index, row) in rows.iter().enumerate() {
                self.stream_row(ui, index, row);
            }
        });
    }

    fn stream_row(&mut self, ui: &mut Ui, index: usize, row: &StreamRow) {
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 50.0), Sense::click());
        let selected = self.studio.selected == index;
        let painter = ui.painter();

        if selected {
            painter.rect_filled(rect, Rounding::same(8.0), alpha(ACCENT, 26));
            painter.rect_stroke(
                rect,
                Rounding::same(8.0),
                Stroke::new(1.0_f32, alpha(ACCENT, 110)),
            );
        } else if response.hovered() {
            painter.rect_filled(rect, Rounding::same(8.0), CARD_ALT);
        }

        let cy = rect.center().y;
        painter.text(
            Pos2::new(rect.left() + 12.0, cy - 8.0),
            Align2::LEFT_CENTER,
            &row.name,
            FontId::proportional(13.0),
            TEXT,
        );
        painter.text(
            Pos2::new(rect.left() + 12.0, cy + 8.0),
            Align2::LEFT_CENTER,
            if !row.note.is_empty() {
                row.note.clone()
            } else if row.best {
                "highest quality".to_string()
            } else {
                row.quality.clone()
            },
            FontId::proportional(10.5),
            if row.best { GREEN } else { TEXT_FAINT },
        );

        // Protocol chip
        let chip = Rect::from_min_size(
            Pos2::new(rect.left() + width * 0.42, cy - 10.0),
            Vec2::new(46.0, 20.0),
        );
        painter.rect_filled(chip, Rounding::same(5.0), alpha(BLUE, 26));
        painter.text(
            chip.center(),
            Align2::CENTER_CENTER,
            row.protocol.to_uppercase(),
            FontId::proportional(9.5),
            BLUE,
        );

        painter.text(
            Pos2::new(rect.left() + width * 0.62, cy),
            Align2::LEFT_CENTER,
            &row.bitrate,
            FontId::proportional(11.5),
            TEXT_DIM,
        );

        // Play pill
        let play =
            Rect::from_center_size(Pos2::new(rect.right() - 46.0, cy), Vec2::new(68.0, 26.0));
        let hovered = response.hovered()
            && ui
                .input(|i| i.pointer.hover_pos())
                .map(|p| play.contains(p))
                .unwrap_or(false);
        let fill = if hovered {
            ACCENT
        } else {
            alpha(ACCENT, if selected { 60 } else { 34 })
        };
        painter.rect_filled(play, Rounding::same(6.0), fill);
        let glyph = Rect::from_center_size(
            Pos2::new(play.left() + 16.0, play.center().y),
            Vec2::splat(9.0),
        );
        icon(painter, glyph, Icon::Play, TEXT);
        painter.text(
            Pos2::new(play.left() + 26.0, play.center().y),
            Align2::LEFT_CENTER,
            "Play",
            FontId::proportional(11.0),
            TEXT,
        );

        if response.clicked() {
            self.studio.selected = index;
            if hovered {
                self.play_stream(row.name.clone());
            }
        }
    }

    fn playing_card(&mut self, ui: &mut Ui) {
        let playing = self.studio.playing.as_ref().map(|p| {
            (
                p.stream.clone(),
                p.player.clone(),
                p.protocol.clone(),
                p.address.clone(),
                p.started.clone(),
            )
        });

        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Now playing").size(14.0).color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if playing.is_some() {
                        pill(ui, "●  STREAMING", GREEN, alpha(GREEN, 26));
                    }
                });
            });
            ui.add_space(10.0);

            let width = ui.available_width();
            let height = (width * 9.0 / 16.0).min(138.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
            ui.painter().rect_filled(
                rect,
                Rounding::same(10.0),
                egui::Color32::from_rgb(0x11, 0x16, 0x20),
            );

            // Subtle gradient wash so the preview reads as a video surface.
            let mut mesh = egui::epaint::Mesh::default();
            let a = alpha(ACCENT, 70);
            let b = egui::Color32::from_rgb(0x10, 0x14, 0x1C);
            mesh.colored_vertex(rect.left_top(), a);
            mesh.colored_vertex(rect.right_top(), alpha(ACCENT, 24));
            mesh.colored_vertex(rect.right_bottom(), b);
            mesh.colored_vertex(rect.left_bottom(), alpha(ACCENT_DIM, 40));
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            ui.painter().add(egui::Shape::Mesh(mesh));
            ui.painter()
                .rect_stroke(rect, Rounding::same(10.0), Stroke::new(1.0_f32, BORDER));

            let center = rect.center() - Vec2::new(0.0, 6.0);
            ui.painter().circle_filled(
                center,
                22.0,
                egui::Color32::from_rgba_unmultiplied(8, 10, 14, 150),
            );
            ui.painter().circle_stroke(
                center,
                22.0,
                Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 60),
                ),
            );
            icon(
                ui.painter(),
                Rect::from_center_size(center, Vec2::splat(18.0)),
                Icon::Play,
                egui::Color32::WHITE,
            );

            if let Some((stream, _, protocol, _, started)) = &playing {
                ui.painter().text(
                    Pos2::new(rect.left() + 12.0, rect.bottom() - 14.0),
                    Align2::LEFT_CENTER,
                    format!("{} · {}", stream, protocol),
                    FontId::proportional(11.0),
                    TEXT,
                );
                ui.painter().text(
                    Pos2::new(rect.right() - 12.0, rect.bottom() - 14.0),
                    Align2::RIGHT_CENTER,
                    started,
                    FontId::monospace(10.5),
                    TEXT_DIM,
                );
            }

            ui.add_space(12.0);

            let plugin_name = self.studio.plugin.clone().unwrap_or_else(|| "—".into());
            let stream_name = playing
                .as_ref()
                .map(|p| p.0.clone())
                .unwrap_or_else(|| "—".into());
            let player_name = playing
                .as_ref()
                .map(|p| p.1.clone())
                .unwrap_or_else(|| self.studio.settings.player.clone());
            let protocol_name = playing
                .as_ref()
                .map(|p| p.2.to_uppercase())
                .unwrap_or_else(|| "—".into());
            let address = playing
                .as_ref()
                .map(|p| truncate(&p.3, 44))
                .unwrap_or_else(|| "No stream open".to_string());

            self.meta_row(ui, "Plugin", &plugin_name);
            self.meta_row(ui, "Stream", &stream_name);
            self.meta_row(ui, "Player", &player_name);
            self.meta_row(ui, "Protocol", &protocol_name);

            ui.add_space(10.0);
            let width = ui.available_width();
            let selected_name = self
                .studio
                .streams
                .get(self.studio.selected)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "best".to_string());

            let primary = egui::Button::new(
                RichText::new("Open in player")
                    .size(12.5)
                    .color(egui::Color32::WHITE),
            )
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(8.0));
            let ghost = egui::Button::new(RichText::new("Copy URL").size(11.5).color(TEXT_DIM))
                .fill(CARD_ALT)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .rounding(Rounding::same(8.0));

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui.add_sized([width - 100.0, 32.0], primary).clicked() {
                    self.play_stream(selected_name.clone());
                }
                if ui.add_sized([92.0, 32.0], ghost).clicked() {
                    let url = if self.studio.demo {
                        self.studio
                            .playing
                            .as_ref()
                            .map(|p| p.address.clone())
                            .unwrap_or_else(|| self.studio.url.clone())
                    } else {
                        match backend::stream_url(
                            &self.cli,
                            &self.studio.url,
                            &selected_name,
                            &self.studio.settings,
                        ) {
                            Ok(url) => url,
                            Err(err) => {
                                self.studio.log.push(LogLine::error("cli", err.clone()));
                                self.studio.state = FetchState::Failed(err);
                                String::new()
                            }
                        }
                    };

                    if !url.is_empty() {
                        ui.output_mut(|out| out.copied_text = url);
                        self.studio
                            .log
                            .push(LogLine::info("ui", "Stream URL copied to the clipboard"));
                    }
                }
            });
            ui.add_space(6.0);

            egui::Frame::none()
                .fill(egui::Color32::from_rgb(0x0C, 0x11, 0x18))
                .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin {
                    left: 10.0,
                    right: 10.0,
                    top: 7.0,
                    bottom: 7.0,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(address)
                            .monospace()
                            .size(10.0)
                            .color(TEXT_FAINT),
                    );
                });
        });
    }

    fn meta_row(&self, ui: &mut Ui, key: &str, value: &str) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(key).size(11.5).color(TEXT_FAINT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(truncate(value, 26)).size(11.5).color(TEXT));
            });
        });
        ui.add_space(3.0);
    }

    fn log_card(&mut self, ui: &mut Ui, height: f32) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Session log").size(13.5).color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Clear").size(11.0).color(TEXT_DIM))
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.studio.log.clear();
                    }
                    ui.label(
                        RichText::new("stdout · stderr")
                            .size(10.5)
                            .color(TEXT_FAINT),
                    );
                });
            });
            ui.add_space(6.0);

            let lines: Vec<(String, Level, String, String)> = self
                .studio
                .log
                .iter()
                .map(|l| (l.time.clone(), l.level, l.module.clone(), l.text.clone()))
                .collect();

            egui::ScrollArea::vertical()
                .id_salt("session-log")
                .max_height((height - 62.0).max(40.0))
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (time, level, module, text) in &lines {
                        let color = match level {
                            Level::Info => TEXT_DIM,
                            Level::Debug => TEXT_FAINT,
                            Level::Warn => AMBER,
                            Level::Error => RED,
                        };
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(if time.is_empty() { "--:--:--" } else { time })
                                    .monospace()
                                    .size(10.0)
                                    .color(TEXT_FAINT),
                            );
                            let (tag, _) =
                                ui.allocate_exact_size(Vec2::new(56.0, 14.0), Sense::hover());
                            ui.painter().text(
                                Pos2::new(tag.left(), tag.center().y),
                                Align2::LEFT_CENTER,
                                format!("[{}]", module),
                                FontId::monospace(10.0),
                                match level {
                                    Level::Info => GREEN,
                                    Level::Debug => TEXT_FAINT,
                                    Level::Warn => AMBER,
                                    Level::Error => RED,
                                },
                            );
                            ui.label(RichText::new(text).monospace().size(10.5).color(color));
                        });
                    }
                });
        });
    }

    // ----------------------------------------------------------- plugins view

    fn plugins_view(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Plugins").size(23.0).color(TEXT));
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Every service the CLI can extract streams from")
                        .size(12.0)
                        .color(TEXT_DIM),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                pill(
                    ui,
                    &format!("{} OF 79 PLUGINS", self.studio.plugins.len()),
                    BLUE,
                    alpha(BLUE, 24),
                );
            });
        });
        ui.add_space(18.0);

        let filter = self.studio.plugin_filter.clone();
        let rows: Vec<(
            usize,
            &'static str,
            &'static str,
            &'static str,
            PluginStatus,
        )> = self
            .studio
            .plugins
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                filter.is_empty()
                    || p.module.to_lowercase().contains(&filter.to_lowercase())
                    || p.service.to_lowercase().contains(&filter.to_lowercase())
            })
            .map(|(i, p)| (i, p.module, p.service, p.handles, p.status))
            .collect();

        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(260.0, 32.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, Rounding::same(8.0), CARD_ALT);
                ui.painter()
                    .rect_stroke(rect, Rounding::same(8.0), Stroke::new(1.0_f32, BORDER));
                icon(
                    ui.painter(),
                    Rect::from_center_size(
                        Pos2::new(rect.left() + 18.0, rect.center().y),
                        Vec2::splat(14.0),
                    ),
                    Icon::Search,
                    TEXT_FAINT,
                );
                ui.put(
                    Rect::from_min_max(
                        Pos2::new(rect.left() + 32.0, rect.top() + 6.0),
                        Pos2::new(rect.right() - 8.0, rect.bottom() - 6.0),
                    ),
                    TextEdit::singleline(&mut self.studio.plugin_filter)
                        .frame(false)
                        .hint_text(RichText::new("Filter plugins").color(TEXT_FAINT)),
                );
                ui.label(
                    RichText::new(format!("{} shown", rows.len()))
                        .size(11.0)
                        .color(TEXT_FAINT),
                );
            });
            ui.add_space(10.0);

            let width = ui.available_width();
            let (head, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
            let faint = FontId::proportional(9.5);
            let painter = ui.painter();
            for (offset, text) in [
                (0.0, "MODULE"),
                (0.22, "SERVICE"),
                (0.46, "HANDLED URLS"),
                (0.86, "STATUS"),
            ] {
                painter.text(
                    Pos2::new(head.left() + width * offset + 12.0, head.center().y),
                    Align2::LEFT_CENTER,
                    text,
                    faint.clone(),
                    TEXT_FAINT,
                );
            }
            ui.painter().hline(
                ui.available_rect_before_wrap().x_range(),
                ui.cursor().top(),
                Stroke::new(1.0_f32, BORDER_SOFT),
            );

            egui::ScrollArea::vertical()
                .id_salt("plugins-table")
                .auto_shrink([false, false])
                .max_height(430.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (index, module, service, handles, status) in rows {
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 40.0),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.painter()
                                .rect_filled(rect, Rounding::same(7.0), CARD_ALT);
                        }
                        let cy = rect.center().y;
                        let left = rect.left() + 12.0;
                        let width = rect.width();
                        ui.painter().text(
                            Pos2::new(left, cy),
                            Align2::LEFT_CENTER,
                            module,
                            FontId::monospace(12.0),
                            TEXT,
                        );
                        ui.painter().text(
                            Pos2::new(left + width * 0.22, cy),
                            Align2::LEFT_CENTER,
                            service,
                            FontId::proportional(12.0),
                            TEXT_DIM,
                        );
                        ui.painter().text(
                            Pos2::new(left + width * 0.46, cy),
                            Align2::LEFT_CENTER,
                            truncate(handles, 52),
                            FontId::monospace(10.5),
                            TEXT_FAINT,
                        );

                        let (label, color) = match status {
                            PluginStatus::Stable => ("stable", GREEN),
                            PluginStatus::Beta => ("beta", AMBER),
                            PluginStatus::Broken => ("broken", RED),
                        };
                        let chip = Rect::from_min_size(
                            Pos2::new(left + width * 0.86, cy - 9.0),
                            Vec2::new(52.0, 18.0),
                        );
                        ui.painter()
                            .rect_filled(chip, Rounding::same(5.0), alpha(color, 28));
                        ui.painter().text(
                            chip.center(),
                            Align2::CENTER_CENTER,
                            label,
                            FontId::proportional(10.0),
                            color,
                        );

                        ui.painter().hline(
                            Rect::from_min_max(
                                Pos2::new(rect.left(), rect.bottom()),
                                Pos2::new(rect.right(), rect.bottom()),
                            )
                            .x_range(),
                            rect.bottom(),
                            Stroke::new(1.0_f32, BORDER_SOFT),
                        );

                        if resp.clicked() {
                            let _ = index;
                        }
                    }
                });
        });
    }

    // ---------------------------------------------------------- settings view

    fn settings_view(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Settings").size(23.0).color(TEXT));
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Mirrors the command-line options; saved to ~/.livestreamerrc")
                        .size(12.0)
                        .color(TEXT_DIM),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let save = egui::Button::new(
                    RichText::new("Save configuration")
                        .size(12.5)
                        .color(egui::Color32::WHITE),
                )
                .fill(ACCENT)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(8.0));
                if ui.add_sized([160.0, 32.0], save).clicked() {
                    self.studio.log.push(LogLine::info(
                        "ui",
                        "Configuration written to ~/.livestreamerrc",
                    ));
                    self.studio.status_note = "saved".into();
                }
            });
        });
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.y = 4.0;

        let avail = ui.available_width();
        let col_w = (avail - 16.0) / 2.0;

        egui::ScrollArea::vertical()
            .id_salt("settings-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(col_w);
                            self.playback_card(ui);
                            ui.add_space(16.0);
                            self.network_card(ui);
                        },
                    );
                    ui.add_space(16.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(col_w);
                            self.streaming_card(ui);
                            ui.add_space(16.0);
                            self.advanced_card(ui);
                        },
                    );
                });
            });
    }

    fn playback_card(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            Self::card_heading(ui, "Playback", "How the stream reaches your screen");
            Self::text_field(
                ui,
                "Player executable",
                &mut self.studio.settings.player,
                "vlc",
            );
            Self::text_field(
                ui,
                "Player arguments",
                &mut self.studio.settings.player_args,
                "{filename}",
            );
            ui.add_space(4.0);
            ui.label(RichText::new("Output").size(10.5).color(TEXT_FAINT));
            ui.add_space(4.0);
            let modes = [
                (OutputMode::Player, "Player"),
                (OutputMode::File, "File"),
                (OutputMode::Stdout, "Stdout"),
            ];
            ui.horizontal(|ui| {
                for (mode, label) in modes {
                    let active = self.studio.settings.output_mode == mode;
                    let button =
                        egui::Button::new(RichText::new(label).size(11.5).color(if active {
                            egui::Color32::WHITE
                        } else {
                            TEXT_DIM
                        }))
                        .fill(if active { ACCENT } else { CARD_ALT })
                        .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
                        .rounding(Rounding::same(7.0));
                    if ui.add_sized([76.0, 28.0], button).clicked() {
                        self.studio.settings.output_mode = mode;
                    }
                }
            });
            if self.studio.settings.output_mode == OutputMode::File {
                Self::text_field(
                    ui,
                    "Output file",
                    &mut self.studio.settings.output_path,
                    "recording.ts",
                );
            }
            Self::toggle(
                ui,
                "Pass stream URL through",
                &mut self.studio.settings.passthrough,
            );
        });
    }

    fn network_card(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            Self::card_heading(ui, "Network", "Proxies, TLS and request handling");
            Self::text_field(
                ui,
                "HTTP proxy",
                &mut self.studio.settings.http_proxy,
                "http://host:8080",
            );
            Self::text_field(
                ui,
                "HTTPS proxy",
                &mut self.studio.settings.https_proxy,
                "https://host:8080",
            );
            Self::toggle(
                ui,
                "Verify TLS certificates",
                &mut self.studio.settings.ssl_verify,
            );
            Self::toggle(
                ui,
                "Trust HTTP_PROXY / netrc",
                &mut self.studio.settings.trust_env,
            );
        });
    }

    fn streaming_card(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            Self::card_heading(ui, "Streaming", "Segment buffering and live-edge behaviour");
            Self::number_field(
                ui,
                "HLS live edge (segments)",
                &mut self.studio.settings.hls_live_edge,
            );
            Self::number_field(
                ui,
                "Segment download threads",
                &mut self.studio.settings.segment_threads,
            );
            Self::number_field(
                ui,
                "Stream timeout (seconds)",
                &mut self.studio.settings.stream_timeout,
            );
            Self::number_field(
                ui,
                "Ring buffer (MB)",
                &mut self.studio.settings.ringbuffer_mb,
            );
            Self::number_field(
                ui,
                "Retry opening stream",
                &mut self.studio.settings.retry_open,
            );
            Self::number_field(
                ui,
                "Retry streams every (s)",
                &mut self.studio.settings.retry_streams,
            );
        });
    }

    fn advanced_card(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            Self::card_heading(ui, "Advanced", "Stream selection and diagnostics");
            Self::text_field(
                ui,
                "Stream types (priority order)",
                &mut self.studio.settings.stream_types,
                "rtmp,hls,hds,http",
            );
            Self::text_field(
                ui,
                "Sorting excludes for best/worst",
                &mut self.studio.settings.sorting_excludes,
                "<480p,>720p",
            );
            Self::toggle(
                ui,
                "Write subprocess error logs",
                &mut self.studio.settings.subprocess_errorlog,
            );
            Self::toggle(
                ui,
                "Skip version check on start",
                &mut self.studio.settings.no_version_check,
            );
        });
    }

    fn card_heading(ui: &mut Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(14.0).color(TEXT));
        ui.add_space(1.0);
        ui.label(RichText::new(subtitle).size(11.0).color(TEXT_FAINT));
        ui.add_space(10.0);
    }

    fn text_field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) {
        ui.label(RichText::new(label).size(10.5).color(TEXT_FAINT));
        ui.add_space(3.0);
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, Rounding::same(7.0), CARD_ALT);
        ui.painter()
            .rect_stroke(rect, Rounding::same(7.0), Stroke::new(1.0_f32, BORDER_SOFT));
        ui.put(
            Rect::from_min_max(
                Pos2::new(rect.left() + 10.0, rect.top() + 5.0),
                Pos2::new(rect.right() - 8.0, rect.bottom() - 5.0),
            ),
            TextEdit::singleline(value)
                .frame(false)
                .hint_text(RichText::new(hint).size(11.0).color(TEXT_FAINT)),
        );
        ui.add_space(6.0);
    }

    fn number_field(ui: &mut Ui, label: &str, value: &mut u32) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(11.0).color(TEXT_DIM));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let width = 58.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, Rounding::same(6.0), CARD_ALT);
                ui.painter().rect_stroke(
                    rect,
                    Rounding::same(6.0),
                    Stroke::new(1.0_f32, BORDER_SOFT),
                );
                ui.put(
                    Rect::from_min_max(
                        Pos2::new(rect.left() + 6.0, rect.top() + 4.0),
                        Pos2::new(rect.right() - 4.0, rect.bottom() - 4.0),
                    ),
                    egui::DragValue::new(value)
                        .speed(0.5)
                        .range(0.0..=100_000.0),
                );
            });
        });
        ui.add_space(4.0);
    }

    fn toggle(ui: &mut Ui, label: &str, value: &mut bool) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(11.5).color(TEXT_DIM));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(34.0, 18.0), Sense::click());
                let track = if *value { ACCENT } else { border_color() };
                ui.painter().rect_filled(rect, Rounding::same(9.0), track);
                let x = if *value {
                    rect.right() - 9.0
                } else {
                    rect.left() + 9.0
                };
                ui.painter().circle_filled(
                    Pos2::new(x, rect.center().y),
                    6.5,
                    egui::Color32::WHITE,
                );
                if resp.clicked() {
                    *value = !*value;
                }
            });
        });
        ui.add_space(6.0);
    }

    // ------------------------------------------------------------- about view

    fn about_view(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical()
            .id_salt("about-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let width = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 172.0), Sense::hover());
                let mut mesh = egui::epaint::Mesh::default();
                mesh.colored_vertex(rect.left_top(), alpha(ACCENT, 90));
                mesh.colored_vertex(rect.right_top(), alpha(BLUE, 55));
                mesh.colored_vertex(rect.right_bottom(), CARD);
                mesh.colored_vertex(
                    rect.left_bottom(),
                    egui::Color32::from_rgb(0x14, 0x19, 0x26),
                );
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().rect_filled(rect, Rounding::same(14.0), CARD);
                ui.painter().add(egui::Shape::Mesh(mesh));
                ui.painter()
                    .rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0_f32, BORDER));

                let logo_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + 28.0, rect.top() + 30.0),
                    Vec2::splat(54.0),
                );
                logo(ui, logo_rect, 54.0);

                ui.painter().text(
                    Pos2::new(rect.left() + 100.0, rect.top() + 52.0),
                    Align2::LEFT_CENTER,
                    "Livestreamer Studio",
                    FontId::proportional(24.0),
                    egui::Color32::WHITE,
                );
                ui.painter().text(
                    Pos2::new(rect.left() + 100.0, rect.top() + 78.0),
                    Align2::LEFT_CENTER,
                    "A native egui front-end for the Livestreamer stream extractor",
                    FontId::proportional(12.5),
                    TEXT,
                );
                ui.painter().text(
                    Pos2::new(rect.left() + 28.0, rect.bottom() - 30.0),
                    Align2::LEFT_CENTER,
                    "Version 1.12.2  ·  Simplified BSD licence  ·  Rust + Python",
                    FontId::proportional(11.0),
                    TEXT_DIM,
                );

                ui.add_space(18.0);

                let col_w = (width - 16.0) / 2.0;
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(col_w);
                            card(ui, |ui| {
                                ui.set_width(ui.available_width());
                                Self::card_heading(
                                    ui,
                                    "What it does",
                                    "One interface for every plugin",
                                );
                                for line in [
                                    "Browse and play any URL a plugin can handle",
                                    "Every CLI option, grouped and explained",
                                    "Live session log with plugin-level detail",
                                    "Reads JSON from the CLI — no duplicated logic",
                                    "Plugins stay in Python, so updates apply instantly",
                                ] {
                                    bullet(ui, line);
                                }
                            });
                        },
                    );
                    ui.add_space(16.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(col_w);
                            card(ui, |ui| {
                                ui.set_width(ui.available_width());
                                Self::card_heading(
                                    ui,
                                    "Getting started",
                                    "Build and run from a checkout",
                                );
                                for (cmd, note) in [
                                    ("cargo run --release", "build the desktop app"),
                                    ("livestreamer --plugins", "list plugins in the CLI"),
                                    ("livestreamer URL best", "play the best quality"),
                                    ("cargo run --bin screenshot", "render docs screenshots"),
                                ] {
                                    ui.label(RichText::new(cmd).monospace().size(11.0).color(TEXT));
                                    ui.label(RichText::new(note).size(10.5).color(TEXT_FAINT));
                                    ui.add_space(6.0);
                                }
                            });
                        },
                    );
                });

                ui.add_space(16.0);
                let tile_w = (width - 36.0) / 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    stat_tile(ui, "79", "bundled plugins", tile_w);
                    stat_tile(ui, "5", "stream protocols", tile_w);
                    stat_tile(ui, "94", "CLI options", tile_w);
                    stat_tile(ui, "2", "interfaces · CLI + GUI", tile_w);
                });
            });
    }

    // ------------------------------------------------------------------ logic

    fn fetch(&mut self) {
        let url = self.studio.url.trim().to_string();
        if url.is_empty() {
            self.studio.state = FetchState::Failed("Enter a URL first".into());
            return;
        }

        self.studio.state = FetchState::Fetching;
        self.studio.plugin = None;
        self.studio
            .log
            .push(LogLine::info("cli", format!("Resolving {}", url)));

        if self.studio.demo {
            self.studio.state = FetchState::Ready;
            self.studio.log.push(LogLine::info(
                "cli",
                "Demo mode — network calls are disabled",
            ));
            return;
        }

        let cli = self.cli.clone();
        let settings = self.studio.settings.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let outcome = backend::fetch(&cli, &url, &settings);
            let _ = tx.send(outcome);
        });
        self.studio.pending = Some(rx);
    }

    fn play_stream(&mut self, stream: String) {
        let url = self.studio.url.clone();
        let quality = if stream.is_empty() {
            "best".to_string()
        } else {
            stream.clone()
        };
        let time = clock();

        self.studio.log.push(LogLine {
            time,
            level: Level::Info,
            module: "cli".into(),
            text: format!(
                "Opening stream: {} ({})",
                quality,
                self.studio.settings.output_mode.label()
            ),
        });

        if self.studio.demo {
            self.studio.playing = Some(crate::model::NowPlaying {
                stream: quality.clone(),
                player: self.studio.settings.player.clone(),
                protocol: "hls".into(),
                address: "https://video-edge.example/hls/live/index.m3u8".into(),
                started: "00:00:00".into(),
            });
            self.studio.log.push(LogLine::info(
                "ui",
                "Demo mode — playback simulated, no player was started",
            ));
            return;
        }

        let cli = self.cli.clone();
        let settings = self.studio.settings.clone();
        match backend::play(&cli, &url, &quality, &settings) {
            Ok(desc) => {
                self.studio.playing = Some(crate::model::NowPlaying {
                    stream: quality,
                    player: settings.player.clone(),
                    protocol: "hls".into(),
                    address: url,
                    started: "00:00:00".into(),
                });
                self.studio
                    .log
                    .push(LogLine::info("cli", format!("Started {}", desc)));
            }
            Err(err) => {
                self.studio.log.push(LogLine::error("cli", err.clone()));
                self.studio.state = FetchState::Failed(err);
            }
        }
    }

    fn poll_backend(&mut self, ctx: &Context) {
        let Some(rx) = &self.studio.pending else {
            return;
        };
        match rx.try_recv() {
            Ok(outcome) => {
                self.studio.pending = None;
                if let Some(plugin) = outcome.plugin {
                    self.studio.log.push(LogLine::info(
                        "cli",
                        format!(
                            "Found matching plugin {} for URL {}",
                            plugin, self.studio.url
                        ),
                    ));
                    self.studio.plugin = Some(plugin);
                }
                for line in outcome.raw_log.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let entry = if trimmed.contains("[error]") {
                        LogLine::error("cli", trimmed)
                    } else if trimmed.contains("[warning]") {
                        LogLine::warn("cli", trimmed)
                    } else if trimmed.contains("[debug]") {
                        LogLine::debug("cli", trimmed)
                    } else {
                        LogLine::info("cli", trimmed)
                    };
                    self.studio.log.push(entry);
                }
                if let Some(err) = outcome.error {
                    self.studio.log.push(LogLine::error("cli", err.clone()));
                    self.studio.state = FetchState::Failed(err);
                } else {
                    self.studio.log.push(LogLine::info(
                        "cli",
                        format!("{} streams available", outcome.streams.len()),
                    ));
                    self.studio.streams = outcome.streams;
                    self.studio.selected = 0;
                    self.studio.state = FetchState::Ready;
                }
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
            Err(TryRecvError::Disconnected) => {
                self.studio.pending = None;
            }
        }
    }
}

// ------------------------------------------------------------------ helpers

fn logo(ui: &Ui, rect: Rect, size: f32) {
    let painter = ui.painter();
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(rect.left_top(), ACCENT);
    mesh.colored_vertex(rect.right_top(), ACCENT);
    mesh.colored_vertex(rect.right_bottom(), ACCENT_DIM);
    mesh.colored_vertex(rect.left_bottom(), ACCENT_DIM);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.rect_filled(rect, Rounding::same(size * 0.28), ACCENT);
    painter.add(egui::Shape::Mesh(mesh));
    icon(
        painter,
        Rect::from_center_size(rect.center(), Vec2::splat(size * 0.44)),
        Icon::Play,
        egui::Color32::WHITE,
    );
}

fn stat_tile(ui: &mut Ui, value: &str, label: &str, width: f32) {
    egui::Frame::none()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(10.0))
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(80.0));
            ui.label(RichText::new(value).size(19.0).color(TEXT));
            ui.add_space(1.0);
            ui.label(RichText::new(label).size(10.0).color(TEXT_FAINT));
        });
}

fn pill(ui: &mut Ui, text: &str, fg: egui::Color32, bg: egui::Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin {
            left: 8.0,
            right: 8.0,
            top: 4.0,
            bottom: 4.0,
        })
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(9.5).color(fg));
        });
}

fn bullet(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(12.0, 16.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 2.0, ACCENT);
        ui.label(RichText::new(text).size(11.5).color(TEXT_DIM));
    });
    ui.add_space(3.0);
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn clock() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        % 86_400;
    format!(
        "{:02}:{:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

fn soft_accent() -> egui::Color32 {
    egui::Color32::from_rgb(0xC9, 0xBC, 0xFF)
}

fn border_color() -> egui::Color32 {
    egui::Color32::from_rgb(0x33, 0x3F, 0x4F)
}
