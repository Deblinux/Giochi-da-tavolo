use crate::game::{EngineSettings, Perf, GAMES};
use crate::i18n::{t, tf, Key, Lang};
use crate::i18n_games::meta;
use crate::style::ACCENT;
use eframe::egui::{self, vec2, Color32, Frame, Painter, Rect, RichText, ScrollArea, Sense, Stroke, Ui};

pub const SITE_URL: &str = "https://www.andrealinux.it";
const SITE_NAME: &str = "www.andrealinux.it";

/// Apre il sito nel browser predefinito, solo su richiesta: nessuna rete da parte del programma.
fn open_site() {
    if let Ok(mut child) = std::process::Command::new("xdg-open").arg(SITE_URL).spawn() {
        // raccoglie il processo quando termina, senza bloccare il disegno
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Game,
    About,
}

fn stroke(width: f32, color: Color32) -> Stroke {
    Stroke::new(width, color)
}

fn draw_search_lens(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let col = ui.visuals().text_color();
    let center = rect.center() + vec2(-1.5_f32, -1.5_f32);
    painter.circle_stroke(center, 5.5_f32, stroke(1.8_f32, col));
    painter.line_segment(
        [center + vec2(4.0_f32, 4.0_f32), rect.max - vec2(1.5_f32, 1.5_f32)],
        stroke(2.0_f32, col),
    );
}

fn draw_game_icon(painter: Painter, rect: Rect, key: &str, accent: Color32, fg: Color32) {
    painter.rect_filled(rect, 6.0_f32, accent.gamma_multiply(0.18_f32));
    painter.rect_stroke(
        rect,
        6.0_f32,
        stroke(1.0_f32, accent.gamma_multiply(0.55_f32)),
        egui::StrokeKind::Inside,
    );

    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.28_f32;
    let s = stroke(1.6_f32, fg);

    match key {
        "Scacchi" => {
            painter.circle_filled(c + vec2(0.0_f32, -r * 0.45_f32), r * 0.45_f32, fg);
            painter.rect_filled(
                Rect::from_center_size(c + vec2(0.0_f32, r * 0.45_f32), vec2(r * 1.1_f32, r * 0.85_f32)),
                2.0_f32,
                fg,
            );
        }
        "Dama" => {
            painter.circle_stroke(c, r * 0.9_f32, s);
            painter.circle_filled(c, r * 0.45_f32, accent);
        }
        "Reversi" => {
            painter.circle_filled(c + vec2(-r * 0.45_f32, 0.0_f32), r * 0.65_f32, fg);
            painter.circle_stroke(c + vec2(r * 0.45_f32, 0.0_f32), r * 0.65_f32, s);
        }
        "Forza 4" => {
            for dx in [-0.7_f32, 0.0_f32, 0.7_f32] {
                for dy in [-0.5_f32, 0.5_f32] {
                    let p = c + vec2(dx * r, dy * r);
                    let col = if (dx + dy) > 0.0_f32 { accent } else { fg };
                    painter.circle_filled(p, r * 0.26_f32, col);
                }
            }
        }
        "Gomoku" => {
            painter.line_segment([c + vec2(-r, 0.0_f32), c + vec2(r, 0.0_f32)], s);
            painter.line_segment([c + vec2(0.0_f32, -r), c + vec2(0.0_f32, r)], s);
            painter.circle_filled(c, r * 0.42_f32, accent);
        }
        "Puntini" => {
            let a = c + vec2(-r * 0.8_f32, -r * 0.5_f32);
            let b = c + vec2(r * 0.8_f32, r * 0.5_f32);
            painter.line_segment([a, b], stroke(2.0_f32, accent));
            painter.circle_filled(a, 2.8_f32, fg);
            painter.circle_filled(b, 2.8_f32, fg);
        }
        "Tablut" => {
            painter.rect_stroke(
                Rect::from_center_size(c, vec2(r * 1.6_f32, r * 1.6_f32)),
                2.0_f32,
                s,
                egui::StrokeKind::Inside,
            );
            painter.circle_filled(c, r * 0.48_f32, accent);
        }
        "Quarto" => {
            painter.rect_filled(
                Rect::from_center_size(c + vec2(-r * 0.5_f32, 0.0_f32), vec2(r * 0.65_f32, r * 1.3_f32)),
                2.0_f32,
                fg,
            );
            painter.circle_stroke(c + vec2(r * 0.5_f32, 0.0_f32), r * 0.45_f32, stroke(1.8_f32, accent));
        }
        "Mulino" => {
            painter.rect_stroke(
                Rect::from_center_size(c, vec2(r * 1.7_f32, r * 1.7_f32)),
                1.0_f32,
                s,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_center_size(c, vec2(r * 0.85_f32, r * 0.85_f32)),
                1.0_f32,
                stroke(1.4_f32, accent),
                egui::StrokeKind::Inside,
            );
        }
        "Halma" => {
            painter.circle_filled(c + vec2(-r * 0.6_f32, r * 0.55_f32), r * 0.35_f32, fg);
            painter.circle_filled(c, r * 0.35_f32, accent);
            painter.circle_filled(c + vec2(r * 0.6_f32, -r * 0.55_f32), r * 0.35_f32, fg);
        }
        "Pentago" => {
            let q = r * 0.85_f32;
            painter.rect_stroke(
                Rect::from_min_size(c - vec2(q, q), vec2(q * 0.9_f32, q * 0.9_f32)),
                2.0_f32,
                s,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_size(c + vec2(q * 0.1_f32, -q), vec2(q * 0.9_f32, q * 0.9_f32)),
                2.0_f32,
                stroke(1.6_f32, accent),
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_size(c + vec2(-q, q * 0.1_f32), vec2(q * 0.9_f32, q * 0.9_f32)),
                2.0_f32,
                stroke(1.6_f32, accent),
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_size(c + vec2(q * 0.1_f32, q * 0.1_f32), vec2(q * 0.9_f32, q * 0.9_f32)),
                2.0_f32,
                s,
                egui::StrokeKind::Inside,
            );
        }
        "Mancala" | "Oware" => {
            for i in -1_i32..=1_i32 {
                painter.circle_stroke(c + vec2(i as f32 * r * 0.68_f32, 0.0_f32), r * 0.28_f32, s);
            }
            painter.circle_filled(c, r * 0.16_f32, accent);
        }
        "Backgammon" => {
            painter.rect_stroke(
                Rect::from_center_size(c, vec2(r * 1.8_f32, r * 1.3_f32)),
                2.0_f32,
                s,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [c + vec2(0.0_f32, -r * 0.65_f32), c + vec2(0.0_f32, r * 0.65_f32)],
                stroke(1.8_f32, accent),
            );
        }
        "Pente" => {
            for i in -2_i32..=2_i32 {
                let p = c + vec2(i as f32 * r * 0.36_f32, -i as f32 * r * 0.25_f32);
                painter.circle_filled(p, 2.6_f32, if i == 0 { accent } else { fg });
            }
        }
        "Go" => {
            for d in [-0.6_f32, 0.6_f32] {
                painter.line_segment([c + vec2(-r, d * r), c + vec2(r, d * r)], s);
                painter.line_segment([c + vec2(d * r, -r), c + vec2(d * r, r)], s);
            }
            painter.circle_filled(c + vec2(-r * 0.6_f32, -r * 0.6_f32), r * 0.38_f32, accent);
            painter.circle_filled(c + vec2(r * 0.6_f32, r * 0.6_f32), r * 0.38_f32, fg);
        }
        "Hex" => {
            let points: Vec<_> = (0..7)
                .map(|i| c + egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_3) * r)
                .collect();
            painter.add(egui::Shape::line(points, s));
            painter.circle_filled(c, r * 0.42_f32, accent);
        }
        "Blokus Duo" => {
            let u = r * 0.6_f32;
            for (x, y, color) in [(-1.5_f32, -1.0_f32, fg), (-1.5, 0.0, fg), (-0.5, 0.0, fg), (0.5, -1.0, accent), (0.5, 0.0, accent), (-0.5, 1.0, accent)] {
                painter.rect_filled(Rect::from_min_size(c + vec2(x * u, (y - 0.5_f32) * u), vec2(u, u)).shrink(0.6_f32), 1.0_f32, color);
            }
        }
        "Stratego" => {
            painter.line_segment([c + vec2(-r * 0.5_f32, -r), c + vec2(-r * 0.5_f32, r)], s);
            painter.add(egui::Shape::convex_polygon(
                vec![c + vec2(-r * 0.5_f32, -r), c + vec2(r * 0.8_f32, -r * 0.5_f32), c + vec2(-r * 0.5_f32, 0.0_f32)],
                accent,
                stroke(0.0_f32, accent),
            ));
        }
        // Abalone e nomi non ancora disegnati
        _ => {
            for (dx, dy) in [(0.0_f32, -0.55_f32), (-0.5_f32, 0.35_f32), (0.5_f32, 0.35_f32)] {
                painter.circle_filled(c + vec2(dx * r, dy * r), r * 0.34_f32, fg);
            }
            painter.circle_filled(c, r * 0.34_f32, accent);
        }
    }
}

pub fn home_ui(
    ui: &mut Ui,
    lang: Lang,
    filter: &mut String,
    active: usize,
    last_game: Option<usize>,
    perf: Perf,
    on_play: &mut dyn FnMut(usize),
    on_about: &mut dyn FnMut(),
) {
    ui.horizontal_wrapped(|ui| {
        ui.heading(t(lang, Key::Dashboard));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t(lang, Key::About)).clicked() {
                on_about();
            }
            let resume_idx = last_game.unwrap_or(active).min(GAMES.len().saturating_sub(1));
            if ui.button(tf(lang, Key::Resume, &[&meta(GAMES[resume_idx].id, lang).title])).clicked() {
                on_play(resume_idx);
            }
        });
    });

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(if perf.old_pc {
            RichText::new(t(lang, Key::ProfileOld)).color(Color32::from_rgb(220, 160, 40))
        } else {
            RichText::new(t(lang, Key::ProfileStd))
        });
        ui.separator();
        ui.label(tf(lang, Key::Budget, &[&format!("{:.1}", perf.seconds), &perf.kilo_nodes]));
        ui.separator();
        ui.label(tf(lang, Key::GamesCount, &[&GAMES.len()]));
    });

    ui.add_space(8.0);
    let dark = ui.visuals().dark_mode;
    let search_bg = if dark { Color32::from_gray(38) } else { Color32::from_gray(246) };
    let search_stroke = if dark { Color32::from_gray(95) } else { Color32::from_gray(175) };
    Frame::new()
        .fill(search_bg)
        .stroke(stroke(1.0_f32, search_stroke))
        .corner_radius(6.0_f32)
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                draw_search_lens(ui);
                ui.add(
                    egui::TextEdit::singleline(filter)
                        .frame(false)
                        .hint_text(t(lang, Key::Search))
                        .desired_width(260.0),
                );
                if !filter.is_empty() && ui.small_button("×").clicked() {
                    filter.clear();
                }
            });
        });

    ui.add_space(10.0);
    let q = filter.trim().to_lowercase();
    let matches: Vec<(usize, &str, &str, bool)> = GAMES
        .iter()
        .enumerate()
        .map(|(i, g)| (i, g, meta(g.id, lang)))
        .filter(|(_, g, m)| {
            q.is_empty() || [m.title, m.name, g.name].iter().any(|s| s.to_lowercase().contains(&q))
        })
        .map(|(i, g, m)| (i, m.title, m.hint, g.caps.threads))
        .collect();

    let card_bg = if dark { Color32::from_gray(32) } else { Color32::from_gray(250) };
    let card_border = if dark { Color32::from_gray(75) } else { Color32::from_gray(205) };
    let desc_color = if dark { Color32::from_gray(198) } else { Color32::from_gray(70) };
    let fg = ui.visuals().text_color();

    ScrollArea::vertical().show(ui, |ui| {
        let cols = (ui.available_width() / 245.0).floor().max(1.0) as usize;
        for chunk in matches.chunks(cols) {
            ui.columns(cols, |columns| {
                for (col_i, (idx, title, hint, threads)) in chunk.iter().enumerate() {
                    let is_last = last_game == Some(*idx);
                    let border = if is_last { ACCENT } else { card_border };
                    let width = if is_last { 1.5_f32 } else { 1.0_f32 };
                    let resp = Frame::new()
                        .fill(card_bg)
                        .stroke(stroke(width, border))
                        .corner_radius(8.0_f32)
                        .inner_margin(10.0)
                        .show(&mut columns[col_i], |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (icon_rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                                draw_game_icon(ui.painter_at(icon_rect), icon_rect, GAMES[*idx].name, ACCENT, fg);
                                ui.vertical(|ui| {
                                    ui.strong(*title);
                                    ui.horizontal(|ui| {
                                        if *threads {
                                            ui.label(RichText::new(if lang == Lang::En { "AI" } else if lang == Lang::De { "KI" } else { "IA" }).size(11.0).color(ACCENT));
                                        }
                                        if is_last {
                                            ui.label(RichText::new(t(lang, Key::LastPlayed)).size(11.0).color(desc_color));
                                        }
                                    });
                                });
                            });
                            ui.add_space(6.0);
                            ui.label(RichText::new(*hint).size(12.5).color(desc_color));
                            ui.add_space(8.0);
                            if ui.button(t(lang, Key::Play)).clicked() {
                                on_play(*idx);
                            }
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        on_play(*idx);
                    }
                }
            });
            ui.add_space(8.0);
        }
    });
}

pub fn about_ui(
    ui: &mut Ui,
    lang: Lang,
    perf: Perf,
    engine: &EngineSettings,
    last_game: Option<usize>,
    on_back: &mut dyn FnMut(),
) {
    ui.horizontal_wrapped(|ui| {
        if ui.button(t(lang, Key::Back)).clicked() {
            on_back();
        }
        ui.heading(t(lang, Key::About));
    });
    ui.separator();

    ScrollArea::vertical().id_salt("about").show(ui, |ui| {
        ui.label(RichText::new(t(lang, Key::AppTitle)).strong().size(22.0));
        ui.label(t(lang, Key::Credits));
        ui.horizontal_wrapped(|ui| {
            ui.label(t(lang, Key::Website));
            if ui.link(SITE_NAME).on_hover_text(SITE_URL).clicked() {
                open_site();
            }
            if ui.small_button(t(lang, Key::CopyLink)).clicked() {
                ui.ctx().copy_text(SITE_URL.into());
            }
        });
        ui.separator();

        ui.label(tf(lang, Key::Package, &[&format!("games-ui v{}", env!("CARGO_PKG_VERSION"))]));
        ui.label(tf(lang, Key::ActiveGames, &[&GAMES.len()]));
        ui.label(t(lang, Key::Target));
        ui.label(t(lang, if perf.old_pc { Key::ProfileOld } else { Key::ProfileStd }));
        ui.label(if engine.stockfish {
            tf(lang, Key::UciOn, &[&engine.path])
        } else {
            t(lang, Key::UciOff).into()
        });
        let last = last_game.map_or(t(lang, Key::NoGame), |i| meta(GAMES[i].id, lang).title);
        ui.label(tf(lang, Key::LastGame, &[&last]));

        ui.add_space(10.0);
        let diag = format!(
            "games-ui={} games={} old_pc={} seconds={} kilo_nodes={} threads={} uci={} lang={}",
            env!("CARGO_PKG_VERSION"),
            GAMES.len(),
            perf.old_pc,
            perf.seconds,
            perf.kilo_nodes,
            perf.threads,
            engine.stockfish,
            lang.code(),
        );
        if ui.button(t(lang, Key::CopyDiag)).clicked() {
            ui.ctx().copy_text(diag.clone());
        }
        ui.monospace(diag);
    });
}
