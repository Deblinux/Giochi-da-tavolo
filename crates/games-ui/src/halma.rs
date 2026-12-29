use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{board_base, square_rect, BoardGame, BoardStyle, Perf, Side, View};
use eframe::egui::{self, Color32, Stroke, Ui};
use halma_core::{Color, Game, Limits, Move, Outcome, Thinker, BOTTOM, N, SQUARES, TOP};
use std::time::Duration;

#[derive(Default)]
pub struct Halma {
    game: Game,
    selected: Option<usize>,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(1, 400, 60), (2, 1200, 8), (3, 3000, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl Halma {
    fn clear(&mut self) {
        self.selected = None;
        self.thinker = None;
    }

    fn play(&mut self, m: Move) {
        if self.game.play(m) { self.clear(); }
    }

    fn click(&mut self, sq: usize) {
        let pos = *self.game.position();
        if let Some(from) = self.selected {
            if pos.destinations(from).contains(&sq) {
                self.play(Move { from, to: sq });
                return;
            }
        }
        let own = pos.piece_at(sq).is_some_and(|c| c == pos.turn());
        self.selected = (own && self.selected != Some(sq)).then_some(sq);
    }
}

impl BoardGame for Halma {
    fn turn(&self) -> Side { side(self.game.position().turn()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::Quiet200).into(),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        self.selected.map(|_| t(lang, Key::StepOrJump).to_string())
    }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.clear(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Halma::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.clear(); }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.selected = None;
        let root = *self.game.position();
        self.thinker = Some(Thinker::start(&root, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(m) = result { self.play(m); }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let (b_in_goal, w_in_goal) = self.game.position().scores();
        ui.label(tf(view.lang, Key::InGoal, &[&w_in_goal, &b_in_goal]));
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let (painter, area, clicked) = board_base(ui, view, BoardStyle { dark_parity: Some(1), top_down: true });
        let pos = *self.game.position();
        let size = area.width() / N as f32;
        let last = pos.last_move();
        let dests = self.selected.map(|from| pos.destinations(from)).unwrap_or_default();

        for sq in 0..SQUARES {
            let r = square_rect(area, sq as u8, view.flipped);
            if TOP.contains(&sq) || BOTTOM.contains(&sq) {
                let tint = if TOP.contains(&sq) { view.theme.white.0 } else { view.theme.black.0 };
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(tint.r(), tint.g(), tint.b(), 45));
            }
            if last.is_some_and(|m| m.from == sq || m.to == sq) {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(255, 220, 40, 100));
            }
            if self.selected == Some(sq) {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(30, 144, 255, 130));
            }
            if let Some(c) = pos.piece_at(sq).filter(|_| !view.blindfold) {
                let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                painter.circle_filled(r.center(), size * 0.36, fill);
                painter.circle_stroke(r.center(), size * 0.36, Stroke::new(size * 0.06, line));
            }
            if dests.contains(&sq) && !view.blindfold {
                painter.circle_stroke(r.center(), size * 0.18, Stroke::new(size * 0.06, Color32::from_rgb(230, 90, 0)));
            }
        }
        if let Some(sq) = clicked { self.click(sq as usize); }
    }
}
