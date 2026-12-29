use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Sense, Stroke, Ui};
use pente_core::{Color, Game, Limits, Outcome, Thinker, SIZE};
use std::time::Duration;

#[derive(Default)]
pub struct Pente {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let ms = [200, 500, 1200][level.min(2)];
    Limits {
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
    }
}

impl BoardGame for Pente {
    fn turn(&self) -> Side { side(self.game.position().turn) }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::Draw).into(),
        })
    }

    fn notice(&self, _lang: Lang) -> Option<String> { None }
    fn history(&self) -> &[String] { self.game.history() }
    fn alternating(&self) -> bool { false }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.thinker = None; self.game.goto(ply); }
    fn reset(&mut self) { *self = Pente::default(); }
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
        if let Some(idx) = res {
            let _ = self.game.play_move(idx);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = self.game.position();
        ui.label(tf(view.lang, Key::PentePairs, &[&pos.captures_black, &pos.captures_white]));
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let pos = *self.game.position();
        let side_len = ui.available_width().min(ui.available_height()).max(260.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(side_len, side_len), Sense::click());
        let painter = ui.painter_at(area);

        painter.rect_filled(area, 6.0, view.theme.dark);
        let pad = side_len / (SIZE as f32 + 1.0);
        let step = (side_len - pad * 2.0) / (SIZE - 1) as f32;

        for i in 0..SIZE {
            let p = pad + i as f32 * step;
            painter.line_segment([pos2(area.left() + pad, area.top() + p), pos2(area.right() - pad, area.top() + p)], Stroke::new(1.0_f32, view.theme.light));
            painter.line_segment([pos2(area.left() + p, area.top() + pad), pos2(area.left() + p, area.bottom() - pad)], Stroke::new(1.0_f32, view.theme.light));
        }

        let rad = (step * 0.42).max(4.0);
        for r in 0..SIZE {
            for c in 0..SIZE {
                let idx = r * SIZE + c;
                if let Some(col) = pos.board[idx] {
                    let center = pos2(area.left() + pad + c as f32 * step, area.top() + pad + r as f32 * step);
                    let (fill, st) = if col == Color::White { view.theme.white } else { view.theme.black };
                    painter.circle_filled(center, rad, fill);
                    painter.circle_stroke(center, rad, Stroke::new(1.2_f32, st));
                }
            }
        }

        if response.clicked() && view.interactive {
            if let Some(p) = response.interact_pointer_pos() {
                let col = ((p.x - area.left() - pad) / step + 0.5).floor() as isize;
                let row = ((p.y - area.top() - pad) / step + 0.5).floor() as isize;
                if col >= 0 && row >= 0 && col < SIZE as isize && row < SIZE as isize {
                    let _ = self.game.play_move(row as usize * SIZE + col as usize);
                }
            }
        }
    }
}
