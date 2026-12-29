use crate::i18n::{t, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use connect4_core::{Color, Game, Limits, Outcome, Thinker, COLS, ROWS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, Ui};
use std::time::Duration;

#[derive(Default)]
pub struct Connect4 {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(2, 500, 40), (6, 1500, 4), (42, 6000, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl BoardGame for Connect4 {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::FullGrid).into(),
        })
    }
    fn notice(&self, _lang: Lang) -> Option<String> { None }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Connect4::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(&self.game, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(col) = result { self.game.play(col); }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cell = (ui.available_width() / COLS as f32).min(ui.available_height() / (ROWS as f32 + 0.5)).max(20.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(COLS as f32, ROWS as f32 + 0.5) * cell, Sense::click());
        let painter = ui.painter_at(area);
        let board = Rect::from_min_size(area.min, vec2(COLS as f32, ROWS as f32) * cell);
        painter.rect_filled(board, 6.0, view.theme.dark);
        let position = *self.game.position();
        let last = self.game.last_column();
        for col in 0..COLS {
            let x = board.left() + (col as f32 + 0.5) * cell;
            for row in 0..ROWS {
                let center = pos2(x, board.bottom() - (row as f32 + 0.5) * cell);
                match position.disc_at(col, row) {
                    Some(c) => {
                        let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                        painter.circle_filled(center, cell * 0.38, fill);
                        painter.circle_stroke(center, cell * 0.38, Stroke::new(cell * 0.05, line));
                        if last == Some(col) && row + 1 == position.height(col) {
                            painter.circle_stroke(center, cell * 0.22, Stroke::new(cell * 0.06, Color32::from_rgb(230, 90, 0)));
                        }
                    }
                    None => { painter.circle_stroke(center, cell * 0.34, Stroke::new(cell * 0.05, Color32::from_black_alpha(90))); }
                }
            }
            painter.text(pos2(x, board.bottom() + cell * 0.25), Align2::CENTER_CENTER, col + 1,
                FontId::proportional(cell * 0.28), ui.visuals().text_color());
        }
        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        if let Some(p) = clicked.filter(|_| view.interactive) {
            self.game.play(((p.x - area.left()) / cell) as usize);
        }
    }
}
