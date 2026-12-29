use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui};
use morris_core::{Color, Game, Limits, Move, Outcome, Thinker, LINES, POINTS};
use std::time::Duration;

#[derive(Default)]
pub struct Morris {
    game: Game,
    selected: Option<u8>,
    /// mulino chiuso: manca la scelta della pedina da togliere
    pending: Option<(Option<u8>, u8)>,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(1, 500, 60), (4, 1500, 5), (30, 6000, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl Morris {
    fn play(&mut self, m: Move) {
        if self.game.play(m) { self.clear(); }
    }

    fn clear(&mut self) {
        self.selected = None;
        self.pending = None;
        self.thinker = None;
    }

    fn click(&mut self, p: u8) {
        let moves = self.game.position().legal_moves();
        if let Some((from, to)) = self.pending {
            match moves.iter().find(|m| (m.from, m.to, m.remove) == (from, to, Some(p))) {
                Some(&m) => self.play(m),
                None => self.clear(),
            }
            return;
        }
        let from = self.selected;
        match moves.iter().find(|m| m.from == from && m.to == p) {
            Some(&m) if m.remove.is_none() => self.play(m),
            Some(_) => self.pending = Some((from, p)),
            None => self.selected = moves.iter().any(|m| m.from == Some(p)).then_some(p),
        }
    }
}

impl BoardGame for Morris {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Repetition => t(lang, Key::Repetition).into(),
            Outcome::FiftyMoves => t(lang, Key::FiftyNoMill).into(),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        let p = self.game.position();
        Some(if self.pending.is_some() {
            t(lang, Key::Mill).into()
        } else if p.in_hand(Color::White) + p.in_hand(Color::Black) > 0 {
            tf(lang, Key::MorrisHand, &[&p.in_hand(Color::White), &p.in_hand(Color::Black)])
        } else if p.flying(p.side_to_move()) {
            t(lang, Key::Flying).into()
        } else {
            tf(lang, Key::MorrisBoard, &[&p.on_board(Color::White), &p.on_board(Color::Black)])
        })
    }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.clear(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Morris::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.clear(); }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(&self.game, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(m) = result { self.play(m); }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let size = ui.available_width().min(ui.available_height()).max(160.0).floor();
        let (area, response) = ui.allocate_exact_size(egui::Vec2::splat(size), Sense::click());
        let painter = ui.painter_at(area);
        let cell = size / 7.5;
        let origin = area.min + vec2(cell * 0.5, 0.0);
        let at = |p: u8| -> Pos2 {
            let (f, r) = POINTS[p as usize];
            origin + vec2(f as f32 + 0.5, 6.5 - r as f32) * cell
        };
        painter.rect_filled(area, 8.0, view.theme.light);
        let ink = view.theme.dark;
        for [a, _, c] in LINES {
            painter.line_segment([at(a), at(c)], Stroke::new(cell * 0.06, ink));
        }
        for i in 0..7 {
            let t = i as f32 + 0.5;
            let font = FontId::proportional(cell * 0.25);
            painter.text(origin + vec2(t * cell, 7.2 * cell), Align2::CENTER_CENTER, (b'a' + i as u8) as char, font.clone(), ink);
            painter.text(pos2(area.left() + cell * 0.25, area.top() + (7.0 - t) * cell), Align2::CENTER_CENTER, i + 1, font, ink);
        }
        let position = *self.game.position();
        let moves = position.legal_moves();
        let last = self.game.last_move();
        let mark = Color32::from_rgb(230, 90, 0);
        for p in 0..24u8 {
            let center = at(p);
            let mut piece = position.piece_at(p);
            // anteprima della mossa che chiude il mulino
            if let Some((from, to)) = self.pending {
                if from == Some(p) { piece = None; }
                if to == p { piece = Some(position.side_to_move()); }
            }
            if last.is_some_and(|m| m.to == p || m.from == Some(p)) {
                painter.circle_filled(center, cell * 0.42, Color32::from_rgba_unmultiplied(255, 220, 40, 120));
            }
            match piece {
                Some(c) => {
                    let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                    painter.circle_filled(center, cell * 0.33, line);
                    painter.circle_filled(center, cell * 0.28, fill);
                }
                None => { painter.circle_filled(center, cell * 0.09, ink); }
            }
            if self.selected == Some(p) {
                painter.circle_stroke(center, cell * 0.40, Stroke::new(cell * 0.07, Color32::from_rgb(30, 144, 255)));
            }
            let target = view.interactive && match self.pending {
                Some((from, to)) => moves.iter().any(|m| m.from == from && m.to == to && m.remove == Some(p)),
                None => self.selected.is_some_and(|s| moves.iter().any(|m| m.from == Some(s) && m.to == p)),
            };
            if target {
                painter.circle_stroke(center, cell * 0.40, Stroke::new(cell * 0.07, mark));
            }
        }
        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten().filter(|_| view.interactive);
        if let Some(pos) = clicked {
            let hit = |p: &u8| Rect::from_center_size(at(*p), egui::Vec2::splat(cell * 0.9)).contains(pos);
            if let Some(p) = (0..24u8).find(hit) { self.click(p); }
        }
    }
}
