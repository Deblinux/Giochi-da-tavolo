use crate::i18n::{t, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, Ui};
use gomoku_core::{Color, Game, Limits, Outcome, Thinker, SIZE};
use std::time::Duration;

#[derive(Default)]
pub struct Gomoku {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(1, 500, 60), (2, 1200, 6), (3, 3000, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl BoardGame for Gomoku {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::FullBoard).into(),
        })
    }
    fn notice(&self, _lang: Lang) -> Option<String> { None }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Gomoku::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(sq) = result { self.game.play(sq / SIZE, sq % SIZE); }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cell = (ui.available_width() / (SIZE as f32 + 1.0))
            .min(ui.available_height() / (SIZE as f32 + 1.0))
            .max(10.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(SIZE as f32 + 1.0, SIZE as f32 + 1.0) * cell, Sense::click());
        let painter = ui.painter_at(area);
        let board = Rect::from_min_size(
            area.min + vec2(cell * 0.5, cell * 0.5),
            vec2((SIZE - 1) as f32, (SIZE - 1) as f32) * cell,
        );
        painter.rect_filled(area, 4.0, view.theme.light);
        let grid = Stroke::new(1.0_f32, view.theme.dark);
        for i in 0..SIZE {
            let d = i as f32 * cell;
            painter.line_segment([pos2(board.left() + d, board.top()), pos2(board.left() + d, board.bottom())], grid);
            painter.line_segment([pos2(board.left(), board.top() + d), pos2(board.right(), board.top() + d)], grid);
        }
        for (r, c) in [(3, 3), (3, 11), (11, 3), (11, 11), (7, 7)] {
            painter.circle_filled(pos2(board.left() + c as f32 * cell, board.bottom() - r as f32 * cell), cell * 0.10, view.theme.dark);
        }
        let position = *self.game.position();
        let last = self.game.last_move();
        for row in 0..SIZE {
            for col in 0..SIZE {
                if let Some(c) = position.disc_at(row, col) {
                    let center = pos2(board.left() + col as f32 * cell, board.bottom() - row as f32 * cell);
                    let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                    painter.circle_filled(center, cell * 0.42, fill);
                    painter.circle_stroke(center, cell * 0.42, Stroke::new((cell * 0.06).max(1.0), line));
                    if last == Some((row, col)) {
                        painter.circle_stroke(center, cell * 0.22, Stroke::new((cell * 0.06).max(1.0), Color32::from_rgb(230, 90, 0)));
                    }
                }
            }
        }
        let font = FontId::proportional((cell * 0.38).max(8.0));
        for col in 0..SIZE {
            painter.text(pos2(board.left() + col as f32 * cell, area.bottom() - cell * 0.25),
                Align2::CENTER_CENTER, ((b'A' + col as u8) as char).to_string(), font.clone(), ui.visuals().text_color());
        }
        for row in 0..SIZE {
            painter.text(pos2(area.left() + cell * 0.22, board.bottom() - row as f32 * cell),
                Align2::CENTER_CENTER, (row + 1).to_string(), font.clone(), ui.visuals().text_color());
        }
        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        if let Some(p) = clicked.filter(|_| view.interactive) {
            let col = ((p.x - board.left()) / cell).round();
            let row = ((board.bottom() - p.y) / cell).round();
            if (0.0..SIZE as f32).contains(&col) && (0.0..SIZE as f32).contains(&row) {
                self.game.play(row as usize, col as usize);
            }
        }
    }
}
