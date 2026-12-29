use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{board_base, square_rect, BoardGame, BoardStyle, Perf, Side, View};
use eframe::egui::{self, Color32, Stroke, Ui};
use reversi_core::{Color, Game, Limits, Outcome, Thinker};
use std::time::Duration;

#[derive(Default)]
pub struct Reversi {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise, endgame) = [(1, 500, 60, 0), (4, 1500, 8, 6), (20, 6000, 0, 12)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
        endgame_empties: if perf.old_pc { endgame.min(8) } else { endgame },
    }
}

impl BoardGame for Reversi {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn first_mover(&self) -> Side { Side::Black }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win { winner, black, white } => {
                format!("{} {}-{}", wins(lang, side(winner)), black.max(white), black.min(white))
            }
            Outcome::Draw(n) => tf(lang, Key::DrawAt, &[&n]),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        let p = self.game.position();
        let mut s = tf(lang, Key::CountBlackWhite, &[&p.count(Color::Black), &p.count(Color::White)]);
        if self.game.last_was_pass() {
            let skipped = if side(p.side_to_move().other()) == Side::White { Key::PassesWhite } else { Key::PassesBlack };
            s = format!("{s}\n{}", t(lang, skipped));
        }
        Some(s)
    }
    fn history(&self) -> &[String] { self.game.history() }
    fn start_side(&self) -> Side { side(self.game.start_position().side_to_move()) }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Reversi::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(&self.game, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(sq) = result { self.game.play(sq); }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        // tavoliere in tinta unita con la riga 1 in alto, come nella notazione Othello
        let style = BoardStyle { dark_parity: None, top_down: true };
        let (painter, area, clicked) = board_base(ui, view, style);
        let position = *self.game.position();
        let size = area.width() / 8.0;
        let legal = if view.interactive { position.legal_mask() } else { 0 };
        for sq in 0..64u8 {
            // ^56 scambia le righe tra indice Othello e disposizione a schermo
            let r = square_rect(area, sq ^ 56, view.flipped);
            if self.game.last_square() == Some(sq) {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(255, 220, 40, 110));
            }
            if let Some(color) = position.disc_at(sq) {
                let (fill, line) = if color == Color::White { view.theme.white } else { view.theme.black };
                painter.circle_filled(r.center(), size * 0.41, line);
                painter.circle_filled(r.center(), size * 0.37, fill);
            } else if legal >> sq & 1 != 0 {
                painter.circle_stroke(r.center(), size * 0.13, Stroke::new(size * 0.04, view.theme.light));
            }
        }
        if let Some(sq) = clicked {
            self.game.play(sq ^ 56);
        }
    }
}
