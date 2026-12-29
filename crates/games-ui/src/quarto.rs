use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, Ui};
use quarto_core::{Color, Game, Limits, Move, Outcome, Thinker, PIECES, SIZE};
use std::time::Duration;

#[derive(Default)]
pub struct Quarto {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(1, 400, 40), (2, 900, 4), (3, 2000, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

fn paint_piece(p: &eframe::egui::Painter, center: eframe::egui::Pos2, size: f32, piece: u8, view: &View) {
    let fill = if piece >> 0 & 1 == 0 { view.theme.white.0 } else { view.theme.black.0 };
    let ink = if piece >> 0 & 1 == 0 { view.theme.white.1 } else { view.theme.black.1 };
    let r = size * if piece >> 2 & 1 == 0 { 0.42 } else { 0.25 };
    let stroke = Stroke::new((size * 0.06).max(1.0), ink);
    if piece >> 1 & 1 == 0 {
        painter_circle(p, center, r, fill, stroke);
    } else {
        let rect = Rect::from_center_size(center, vec2(r * 2.0, r * 2.0));
        p.rect_filled(rect, r * 0.3, fill);
        p.rect_stroke(rect, r * 0.3, stroke, eframe::egui::StrokeKind::Outside);
    }
    if piece >> 3 & 1 != 0 {
        p.circle_filled(center, (size * 0.11).max(2.0), if piece >> 0 & 1 == 0 { view.theme.black.0 } else { view.theme.white.0 });
    }
}

fn painter_circle(p: &eframe::egui::Painter, center: eframe::egui::Pos2, r: f32, fill: Color32, stroke: Stroke) {
    p.circle_filled(center, r, fill);
    p.circle_stroke(center, r, stroke);
}

impl BoardGame for Quarto {
    fn turn(&self) -> Side { side(self.game.position().turn()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::NoQuarto).into(),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        let p = self.game.position();
        Some(t(lang, if p.pending().is_some() { Key::PlacePiece } else { Key::GivePiece }).into())
    }
    fn alternating(&self) -> bool { false }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Quarto::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(m) = result { self.game.play(m); }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        ui.label(tf(view.lang, Key::PlacedPieces, &[&self.game.position().placed()]));
        if let Some(p) = self.game.position().pending() {
            let a = |bit: u8, no, yes| if p >> bit & 1 == 0 { no } else { yes };
            let trait_name = |bit, no, yes| t(view.lang, a(bit, no, yes));
            ui.label(tf(view.lang, Key::InHandTraits, &[
                &trait_name(0, Key::TraitLight, Key::TraitDark),
                &trait_name(1, Key::TraitRound, Key::TraitSquare),
                &trait_name(2, Key::TraitBig, Key::TraitSmall),
                &trait_name(3, Key::TraitSolid, Key::TraitDot),
            ]));
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        // area 6×6.6 celle: griglia 4×4 al centro, sotto il vassoio 8×2 staccato
        let cell = (ui.available_width() / 6.0).min(ui.available_height() / 6.6).max(30.0).floor();
        let tray_cell = cell * 0.75;
        let (area, response) = ui.allocate_exact_size(vec2(cell * 6.0, cell * 6.6), Sense::click());
        let painter = ui.painter_at(area);
        let (back, mark) = (Color32::from_gray(150), Color32::from_rgb(230, 90, 0));
        painter.rect_filled(area, 4.0, back);

        let board = Rect::from_min_size(area.min + vec2(cell, cell * 0.4), vec2(cell, cell) * SIZE as f32);
        let square = |sq: usize| Rect::from_min_size(
            board.min + vec2((sq % SIZE) as f32, (sq / SIZE) as f32) * cell, vec2(cell, cell));
        let tray_top = board.bottom() + cell * 0.6;
        let slot = |p: usize| Rect::from_min_size(
            pos2(area.left() + (p % 8) as f32 * tray_cell, tray_top + (p / 8) as f32 * tray_cell),
            vec2(tray_cell, tray_cell));
        let position = *self.game.position();
        let winning = position.winning_line();
        let last = self.game.last_move();
        for sq in 0..SIZE * SIZE {
            let rect = square(sq);
            painter.rect_stroke(rect, 0.0, Stroke::new(1.5_f32, Color32::from_black_alpha(160)), egui::StrokeKind::Inside);
            if let Some(piece) = position.piece_at(sq) {
                if last == Some(Move::Place(sq)) || winning.is_some_and(|l| l.contains(&sq)) {
                    painter.rect_stroke(rect, 0.0, Stroke::new((cell * 0.08).max(2.0), mark), egui::StrokeKind::Inside);
                }
                paint_piece(&painter, rect.center(), cell, piece, view);
            }
        }
        if let Some(p) = position.pending() {
            let center = pos2(board.right() + cell * 0.5, board.top() + cell * 0.6);
            painter.text(center - vec2(0.0, cell * 0.65), Align2::CENTER_CENTER, t(view.lang, Key::InHand),
                FontId::proportional((cell * 0.22).max(9.0)), Color32::BLACK);
            paint_piece(&painter, center, cell, p, view);
        }
        for p in 0..PIECES {
            let rect = slot(p).shrink(2.0);
            painter.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, Color32::from_black_alpha(70)), egui::StrokeKind::Inside);
            if position.available() >> p & 1 != 0 {
                paint_piece(&painter, rect.center(), tray_cell, p as u8, view);
            }
        }

        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten().filter(|_| view.interactive);
        if let Some(at) = clicked {
            if position.pending().is_some() {
                if let Some(sq) = (0..SIZE * SIZE).find(|&sq| square(sq).contains(at)) { self.game.play(Move::Place(sq)); }
            } else if let Some(p) = (0..PIECES).find(|&p| slot(p).contains(at)) {
                self.game.play(Move::Give(p as u8));
            }
        }
    }
}
