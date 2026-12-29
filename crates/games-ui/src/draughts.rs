use crate::i18n::{t, wins, Key, Lang};
use crate::game::{board_base, square_rect, BoardGame, BoardStyle, Perf, Side, View};
use crate::pieces;
use chess_core::Kind;
use draughts_core::{Color, Game, Limits, Move, Outcome, Thinker};
use eframe::egui::{self, Color32, Stroke, Ui};
use std::time::Duration;

#[derive(Default)]
pub struct Draughts {
    game: Game,
    /// caselle già cliccate della mossa in costruzione
    path: Vec<u8>,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(1, 500, 120), (5, 1500, 15), (40, 6000, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl Draughts {
    fn play(&mut self, m: &Move) {
        if self.game.play(m) {
            self.path.clear();
            self.thinker = None;
        }
    }

    fn click(&mut self, sq: u8) {
        let moves = self.game.position().legal_moves();
        if !self.path.is_empty() {
            let mut next = self.path.clone();
            next.push(sq);
            let along: Vec<&Move> = moves.iter().filter(|m| m.path.starts_with(&next)).collect();
            if !along.is_empty() {
                match along.iter().find(|m| m.path.len() == next.len()) {
                    Some(m) => self.play(m),
                    None => self.path = next,
                }
                return;
            }
            // clic diretto sulla destinazione, se la mossa è una sola
            let ends: Vec<&Move> = moves.iter().filter(|m| m.path.starts_with(&self.path) && m.to() == sq).collect();
            if let [only] = ends.as_slice() { return self.play(only); }
        }
        let movable = moves.iter().any(|m| m.from() == sq);
        self.path = if movable && self.path.first() != Some(&sq) { vec![sq] } else { Vec::new() };
    }
}

impl BoardGame for Draughts {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Repetition => t(lang, Key::Repetition).into(),
            Outcome::FortyMoves => t(lang, Key::FortyRule).into(),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        let capture = self.game.position().legal_moves().first().is_some_and(|m| !m.captures.is_empty());
        capture.then(|| t(lang, Key::ForcedCapture).to_string())
    }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.path.clear(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Draughts::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(&self.game, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(m) = result { self.play(&m); }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let (painter, area, clicked) = board_base(ui, view, BoardStyle { dark_parity: Some(1), top_down: false });
        let position = *self.game.position();
        let size = area.width() / 8.0;
        let moves = position.legal_moves();
        let forced = moves.first().is_some_and(|m| !m.captures.is_empty());
        let targets: Vec<u8> = moves.iter()
            .filter(|m| !self.path.is_empty() && m.path.starts_with(&self.path))
            .filter_map(|m| m.path.get(self.path.len()).copied())
            .collect();
        for sq in 0..64u8 {
            let r = square_rect(area, sq, view.flipped);
            if self.game.last_move().is_some_and(|m| m.path.contains(&sq)) {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(255, 220, 40, 100));
            }
            if self.path.contains(&sq) {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(30, 144, 255, 130));
            }
            if let Some(p) = position.piece_at(sq).filter(|_| !view.blindfold) {
                let (fill, line) = if p.color == Color::White { view.theme.white } else { view.theme.black };
                let c = r.center();
                painter.circle_filled(c, size * 0.40, line);
                painter.circle_filled(c, size * 0.36, fill);
                painter.circle_stroke(c, size * 0.27, Stroke::new(size * 0.03, line));
                if p.king {
                    pieces::draw(&painter, r.shrink(size * 0.24), Kind::Queen, fill, line);
                }
                // con la presa obbligatoria si segnano i pezzi che possono muovere
                if forced && view.interactive && moves.iter().any(|m| m.from() == sq) {
                    painter.circle_stroke(c, size * 0.45, Stroke::new(size * 0.05, Color32::from_rgb(230, 90, 0)));
                }
            }
            if targets.contains(&sq) && !view.blindfold {
                painter.circle_filled(r.center(), size * 0.15, Color32::from_rgba_unmultiplied(255, 255, 255, 170));
            }
        }
        if let Some(sq) = clicked { self.click(sq); }
    }
}
