use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, Stroke, Ui};
use mancala_core::{
    Color, Game, Limits, Move, Outcome, Thinker, BLACK_STORE, PITS, SLOTS, WHITE_STORE,
};
use std::time::Duration;

#[derive(Default)]
pub struct Mancala {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(3, 300, 60), (5, 900, 12), (7, 2200, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl Mancala {
    fn clear(&mut self) {
        self.thinker = None;
    }

    fn play(&mut self, m: Move) {
        if self.game.play(m) {
            self.clear();
        }
    }
}

impl BoardGame for Mancala {
    fn turn(&self) -> Side {
        side(self.game.position().turn())
    }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::EvenStores).into(),
        })
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        self.game
            .last_was_extra_turn()
            .then(|| t(lang, Key::ExtraTurn).to_string())
    }

    fn history(&self) -> &[String] {
        self.game.history()
    }

    fn alternating(&self) -> bool {
        false
    }

    fn cursor(&self) -> usize {
        self.game.cursor()
    }

    fn goto(&mut self, ply: usize) {
        self.clear();
        self.game.goto(ply);
    }

    fn reset(&mut self) {
        *self = Mancala::default();
    }

    fn thinking(&self) -> bool {
        self.thinker.is_some()
    }

    fn cancel(&mut self) {
        self.clear();
    }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        let root = *self.game.position();
        self.thinker = Some(Thinker::start(&root, limits(level, perf), move || {
            ctx.request_repaint();
        }));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_mut().and_then(Thinker::take) else {
            return;
        };
        self.thinker = None;
        if let Some(m) = result {
            self.play(m);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = self.game.position();
        ui.label(tf(view.lang, Key::Stores, &[&pos.store(Color::White), &pos.store(Color::Black)]));
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let pos = *self.game.position();
        let avail_w = ui.available_width().max(320.0);
        let avail_h = ui.available_height().max(180.0);
        let col_w = (avail_w / (PITS as f32 + 2.4)).floor().max(42.0);
        let row_h = (avail_h / 2.6).floor().max(56.0);
        let store_w = (col_w * 1.05).floor();
        let total_w = store_w * 2.0 + col_w * PITS as f32;
        let total_h = row_h * 2.0;

        let (area, response) = ui.allocate_exact_size(vec2(total_w, total_h), Sense::click());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 12.0, view.theme.dark);
        painter.rect_stroke(
            area,
            12.0,
            Stroke::new(2.0_f32, view.theme.light),
            egui::StrokeKind::Inside,
        );

        let draw_slot = |slot: usize, rect: Rect, is_store: bool, label: &str| {
            let seeds = pos.seeds_at(slot);
            let playable = !is_store && view.interactive && pos.is_legal(Move { pit: slot });
            let is_last = pos.last_move().is_some_and(|m| m.pit == slot);

            let fill = if is_last {
                Color32::from_rgba_unmultiplied(255, 220, 40, 90)
            } else {
                view.theme.light
            };
            let radius = if is_store {
                18.0
            } else {
                (rect.width().min(rect.height()) * 0.46).max(12.0)
            };
            painter.rect_filled(rect, radius, fill);

            let stroke = if playable {
                Stroke::new(2.5_f32, Color32::from_rgb(230, 90, 0))
            } else {
                Stroke::new(1.5_f32, Color32::from_black_alpha(120))
            };
            painter.rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);

            let text = if view.blindfold && seeds > 0 {
                "?".to_string()
            } else {
                seeds.to_string()
            };
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                text,
                egui::FontId::proportional((rect.height() * 0.34).clamp(14.0, 28.0)),
                view.theme.dark,
            );
            painter.text(
                pos2(rect.center().x, rect.bottom() - 8.0),
                egui::Align2::CENTER_BOTTOM,
                label,
                egui::FontId::proportional(11.0),
                Color32::from_black_alpha(160),
            );
        };

        let left_store = Rect::from_min_size(
            area.min + vec2(6.0, 6.0),
            vec2(store_w - 12.0, total_h - 12.0),
        );
        let right_store = Rect::from_min_size(
            pos2(area.right() - store_w + 6.0, area.top() + 6.0),
            vec2(store_w - 12.0, total_h - 12.0),
        );

        let (top_store_slot, bot_store_slot) = if view.flipped {
            (WHITE_STORE, BLACK_STORE)
        } else {
            (BLACK_STORE, WHITE_STORE)
        };
        draw_slot(
            top_store_slot,
            left_store,
            true,
            t(view.lang, if view.flipped { Key::PrefixWhite } else { Key::PrefixBlack }),
        );
        draw_slot(
            bot_store_slot,
            right_store,
            true,
            t(view.lang, if view.flipped { Key::PrefixBlack } else { Key::PrefixWhite }),
        );

        let mut pit_rects: [(usize, Rect); PITS * 2] = [(0, Rect::ZERO); PITS * 2];
        let mut idx = 0usize;

        for col in 0..PITS {
            let x = area.left() + store_w + col as f32 * col_w;
            let top_rect = Rect::from_min_size(
                pos2(x + 4.0, area.top() + 6.0),
                vec2(col_w - 8.0, row_h - 10.0),
            );
            let bot_rect = Rect::from_min_size(
                pos2(x + 4.0, area.top() + row_h + 4.0),
                vec2(col_w - 8.0, row_h - 10.0),
            );

            let (top_pit, bot_pit) = if !view.flipped {
                (BLACK_STORE - 1 - col, col)
            } else {
                (PITS - 1 - col, PITS + 1 + col)
            };

            let top_lbl = if top_pit < WHITE_STORE {
                format!("{}{}", t(view.lang, Key::PrefixWhite), top_pit + 1)
            } else {
                format!("{}{}", t(view.lang, Key::PrefixBlack), top_pit - PITS)
            };
            let bot_lbl = if bot_pit < WHITE_STORE {
                format!("{}{}", t(view.lang, Key::PrefixWhite), bot_pit + 1)
            } else {
                format!("{}{}", t(view.lang, Key::PrefixBlack), bot_pit - PITS)
            };

            draw_slot(top_pit, top_rect, false, &top_lbl);
            draw_slot(bot_pit, bot_rect, false, &bot_lbl);

            pit_rects[idx] = (top_pit, top_rect);
            pit_rects[idx + 1] = (bot_pit, bot_rect);
            idx += 2;
        }

        if response.clicked() && view.interactive {
            if let Some(pos_click) = response.interact_pointer_pos() {
                if let Some((pit, _)) = pit_rects.iter().find(|(_, r)| r.contains(pos_click)) {
                    let m = Move { pit: *pit };
                    if pos.is_legal(m) {
                        self.play(m);
                    }
                }
            }
        }
        let _ = SLOTS;
    }
}
