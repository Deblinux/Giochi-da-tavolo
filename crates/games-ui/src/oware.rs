use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, Stroke, Ui};
use oware_core::{Color, Game, Limits, Outcome, Thinker};
use std::time::Duration;

#[derive(Default)]
pub struct Oware {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::South { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (depth, ms) = [(3, 200), (5, 500), (7, 1200)][level.min(2)];
    Limits {
        depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
    }
}

impl BoardGame for Oware {
    fn turn(&self) -> Side { side(self.game.position().turn) }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::Draw).into(),
        })
    }

    fn notice(&self, _lang: Lang) -> Option<String> {
        None
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn alternating(&self) -> bool { false }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.thinker = None; self.game.goto(ply); }
    fn reset(&mut self) { *self = Oware::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        let root = *self.game.position();
        self.thinker = Some(Thinker::start(&root, limits(level, perf), move || {
            ctx.request_repaint();
        }));
    }

    fn poll(&mut self) {
        let Some(res) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        if let Some(pit) = res {
            let _ = self.game.play_move(pit);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = self.game.position();
        ui.label(tf(view.lang, Key::OwareScore, &[&pos.score_south, &pos.score_north]));
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let pos = *self.game.position();
        let legal = pos.legal_moves();
        let w = ui.available_width().max(380.0).floor();
        let h = ui.available_height().max(200.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let painter = ui.painter_at(area);

        painter.rect_filled(area, 10.0, view.theme.dark);
        painter.rect_stroke(area, 10.0, Stroke::new(2.0_f32, view.theme.light), egui::StrokeKind::Inside);

        let pad = 16.0;
        let col_w = (w - pad * 2.0) / 6.0;
        let row_h = (h - pad * 3.0) * 0.5;
        let mut rects = [(0usize, Rect::ZERO); 12];

        for col in 0..6 {
            let x = area.left() + pad + col as f32 * col_w;
            let top_pit = if !view.flipped { 11 - col } else { col };
            let bot_pit = if !view.flipped { col } else { 11 - col };

            let top_r = Rect::from_min_size(pos2(x + 4.0, area.top() + pad), vec2(col_w - 8.0, row_h));
            let bot_r = Rect::from_min_size(pos2(x + 4.0, area.top() + pad * 2.0 + row_h), vec2(col_w - 8.0, row_h));
            rects[top_pit] = (top_pit, top_r);
            rects[bot_pit] = (bot_pit, bot_r);

            for (pit, r) in [(top_pit, top_r), (bot_pit, bot_r)] {
                let is_legal = legal.contains(&pit);
                let fill = if is_legal && view.interactive {
                    Color32::from_rgba_unmultiplied(view.theme.light.r(), view.theme.light.g(), view.theme.light.b(), 85)
                } else {
                    Color32::from_black_alpha(65)
                };
                painter.rect_filled(r, 12.0, fill);
                painter.rect_stroke(r, 12.0, Stroke::new(1.5_f32, view.theme.light), egui::StrokeKind::Inside);
                painter.text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    pos.pits[pit].to_string(),
                    egui::FontId::proportional(24.0),
                    Color32::WHITE,
                );
            }
        }

        if response.clicked() && view.interactive {
            if let Some(p) = response.interact_pointer_pos() {
                if let Some((pit, _)) = rects.iter().find(|(_, r)| r.contains(p)) {
                    if legal.contains(pit) {
                        let _ = self.game.play_move(*pit);
                    }
                }
            }
        }
    }
}
