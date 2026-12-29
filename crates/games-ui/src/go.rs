use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, Ui};
use go_core::{Color, Game, Limits, Move, Thinker, KOMI, N, SIZE};
use std::time::Duration;

#[derive(Default)]
pub struct Go {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (playouts, ms) = [(400, 500), (5_000, 1500), (60_000, 5000)][level.min(2)];
    Limits {
        playouts,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
    }
}

impl BoardGame for Go {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn start_side(&self) -> Side { Side::Black }
    fn first_mover(&self) -> Side { Side::Black }

    fn outcome(&self, lang: Lang) -> Option<String> {
        let pos = self.game.position();
        pos.is_over().then(|| {
            let [black, white] = pos.area();
            let total = format!("{:.1}", f32::from(white) + KOMI);
            tf(lang, Key::GoResult, &[&wins(lang, side(pos.leader())), &black, &total])
        })
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        let pos = self.game.position();
        let passed = if side(pos.side_to_move().opposite()) == Side::White { Key::PassedWhite } else { Key::PassedBlack };
        (pos.passes() == 1).then(|| t(lang, passed).into())
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Go::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(&self.game, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        if let Some(mv) = result {
            self.game.play(mv);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = *self.game.position();
        let [black, white] = pos.area();
        ui.label(tf(view.lang, Key::GoArea, &[&black, &white, &KOMI]));
        ui.label(tf(view.lang, Key::GoCaptures, &[&pos.captures(Color::Black), &pos.captures(Color::White)]));
        if ui.add_enabled(view.interactive, egui::Button::new(t(view.lang, Key::Pass))).clicked() {
            self.game.play(Move::Pass);
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cells = SIZE as f32;
        let cell = (ui.available_width().min(ui.available_height()) / (cells + 1.0)).max(20.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(cells + 1.0, cells + 1.0) * cell, Sense::click());
        let painter = ui.painter_at(area);
        let board = Rect::from_min_size(area.min + vec2(cell, cell), vec2(cells - 1.0, cells - 1.0) * cell);
        let point = |p: usize| pos2(board.left() + (p % SIZE) as f32 * cell, board.bottom() - (p / SIZE) as f32 * cell);

        painter.rect_filled(area, 4.0, view.theme.light);
        let grid = Stroke::new(1.0_f32, view.theme.dark);
        for i in 0..SIZE {
            let d = i as f32 * cell;
            painter.line_segment([pos2(board.left() + d, board.top()), pos2(board.left() + d, board.bottom())], grid);
            painter.line_segment([pos2(board.left(), board.top() + d), pos2(board.right(), board.top() + d)], grid);
        }
        for p in [20, 24, 40, 56, 60] {
            painter.circle_filled(point(p), cell * 0.09, view.theme.dark);
        }
        let font = FontId::proportional((cell * 0.3).max(8.0));
        for (i, letter) in "ABCDEFGHJ".chars().enumerate() {
            let x = board.left() + i as f32 * cell;
            painter.text(pos2(x, area.bottom() - cell * 0.22), Align2::CENTER_CENTER, letter, font.clone(), view.theme.dark);
            let y = board.bottom() - i as f32 * cell;
            painter.text(pos2(area.left() + cell * 0.25, y), Align2::CENTER_CENTER, i + 1, font.clone(), view.theme.dark);
        }
        let pos = *self.game.position();
        for p in 0..N {
            if let Some(c) = pos.stone(p) {
                let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                painter.circle_filled(point(p), cell * 0.45, fill);
                painter.circle_stroke(point(p), cell * 0.45, Stroke::new(1.2_f32, line));
                if pos.last_move() == Some(Move::Play(p)) {
                    painter.circle_stroke(point(p), cell * 0.22, Stroke::new(2.0_f32, Color32::from_rgb(230, 90, 0)));
                }
            }
        }
        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        if let Some(click) = clicked.filter(|_| view.interactive) {
            if let Some(p) = (0..N).find(|&p| point(p).distance(click) <= cell * 0.5) {
                self.game.play(Move::Play(p));
            }
        }
    }
}
