use crate::i18n::{side_name, t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use blokus_duo_core::{orientations, Color, Game, Limits, Move, Thinker, PIECES, SIZE, STARTS};
use eframe::egui::{self, vec2, Color32, PointerButton, Rect, Sense, Stroke, StrokeKind, Ui};
use std::time::Duration;

#[derive(Default)]
pub struct BlokusDuo {
    game: Game,
    thinker: Option<Thinker>,
    piece: Option<usize>,
    orient: usize,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let ms = [200, 1200, 3500][level.min(2)];
    Limits {
        level: level.min(2) as u8 + 1,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
    }
}

/// Cella del pezzo più vicina al baricentro: è quella che segue il puntatore.
fn handle(cells: &[(u8, u8)]) -> (usize, usize) {
    let n = cells.len() as i32;
    let (sx, sy) = cells.iter().fold((0, 0), |(x, y), c| (x + i32::from(c.0), y + i32::from(c.1)));
    let distance = |c: &&(u8, u8)| (i32::from(c.0) * n - sx).pow(2) + (i32::from(c.1) * n - sy).pow(2);
    cells.iter().min_by_key(distance).map_or((0, 0), |c| (c.0 as usize, c.1 as usize))
}

impl BlokusDuo {
    fn select(&mut self, piece: usize) {
        self.piece = Some(piece);
        self.orient = 0;
    }

    fn turn_piece(&mut self, mirror: bool) {
        if let Some(p) = self.piece {
            let o = &orientations(p)[self.orient];
            self.orient = if mirror { o.mirrored } else { o.rotated };
        }
    }

    fn play(&mut self, m: Move) {
        if self.game.play(m) {
            self.piece = None;
        }
    }
}

impl BoardGame for BlokusDuo {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }

    fn outcome(&self, lang: Lang) -> Option<String> {
        let pos = self.game.position();
        pos.is_over().then(|| {
            let (w, b) = (pos.score(Color::White), pos.score(Color::Black));
            let head = match w.cmp(&b) {
                std::cmp::Ordering::Greater => wins(lang, Side::White),
                std::cmp::Ordering::Less => wins(lang, Side::Black),
                std::cmp::Ordering::Equal => t(lang, Key::Draw).into(),
            };
            format!("{head}: {} {w}, {} {b}", side_name(lang, Side::White), side_name(lang, Side::Black))
        })
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        let pos = self.game.position();
        let other = pos.side_to_move().opposite();
        let key = if side(other) == Side::White { Key::NoMoreWhite } else { Key::NoMoreBlack };
        (!pos.is_over() && !pos.can_move(other)).then(|| t(lang, key).into())
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn alternating(&self) -> bool { false }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) {
        self.cancel();
        self.piece = None;
        self.game.goto(ply);
    }
    fn reset(&mut self) { *self = BlokusDuo::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.piece = None;
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        if let Some(m) = result {
            self.play(m);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = *self.game.position();
        let me = pos.side_to_move();
        ui.label(tf(view.lang, Key::SquaresLeft, &[&pos.squares_left(Color::White), &pos.squares_left(Color::Black)]));
        ui.horizontal_wrapped(|ui| {
            let chosen = self.piece.is_some() && view.interactive;
            if ui.add_enabled(chosen, egui::Button::new(t(view.lang, Key::RotateKey))).clicked() {
                self.turn_piece(false);
            }
            if ui.add_enabled(chosen, egui::Button::new(t(view.lang, Key::MirrorKey))).clicked() {
                self.turn_piece(true);
            }
        });
        let (fill, _) = if me == Color::White { view.theme.white } else { view.theme.black };
        ui.horizontal_wrapped(|ui| {
            for p in (0..PIECES).filter(|&p| pos.has_piece(me, p)) {
                let sense = if view.interactive { Sense::click() } else { Sense::hover() };
                let (r, response) = ui.allocate_exact_size(vec2(42.0, 42.0), sense);
                let selected = self.piece == Some(p);
                let painter = ui.painter_at(r);
                painter.rect_filled(r, 5.0, view.theme.light);
                if selected {
                    painter.rect_stroke(r, 5.0, Stroke::new(2.5_f32, Color32::from_rgb(230, 90, 0)), StrokeKind::Inside);
                }
                let cells = &orientations(p)[if selected { self.orient } else { 0 }].cells;
                let width = cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
                let height = cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
                let unit = 7.0_f32;
                let origin = r.center() - vec2(f32::from(width), f32::from(height)) * unit * 0.5;
                for &(x, y) in cells {
                    let min = origin + vec2(f32::from(x), f32::from(y)) * unit;
                    let cell = Rect::from_min_size(min, egui::Vec2::splat(unit)).shrink(0.5);
                    painter.rect_filled(cell, 1.0, fill);
                    painter.rect_stroke(cell, 1.0, Stroke::new(1.0_f32, view.theme.dark), StrokeKind::Inside);
                }
                if response.clicked() {
                    self.select(p);
                }
            }
        });
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let side_len = ui.available_width().min(ui.available_height()).max(280.0);
        let cell = (side_len / SIZE as f32).floor();
        let (area, response) = ui.allocate_exact_size(egui::Vec2::splat(cell * SIZE as f32), Sense::click());
        if view.interactive {
            if !ui.ctx().wants_keyboard_input() {
                let (rotate, mirror) = ui.input(|i| (i.key_pressed(egui::Key::R), i.key_pressed(egui::Key::F)));
                if rotate {
                    self.turn_piece(false);
                }
                if mirror {
                    self.turn_piece(true);
                }
            }
            if response.clicked_by(PointerButton::Secondary) {
                self.turn_piece(false);
            }
        }
        let painter = ui.painter_at(area);
        let square = |x: usize, y: usize| {
            Rect::from_min_size(area.min + vec2(x as f32, y as f32) * cell, egui::Vec2::splat(cell))
        };
        let pos = *self.game.position();
        let me = pos.side_to_move();
        let grid = Stroke::new(1.0_f32, view.theme.dark);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let r = square(x, y);
                painter.rect_filled(r, 0.0, view.theme.light);
                painter.rect_stroke(r, 0.0, grid, StrokeKind::Inside);
                if let Some(c) = pos.cell(x, y) {
                    let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                    painter.rect_filled(r.shrink(1.5), 3.0, fill);
                    painter.rect_stroke(r.shrink(1.5), 3.0, Stroke::new(1.5_f32, line), StrokeKind::Inside);
                } else if view.interactive && pos.is_anchor(me, x, y) {
                    painter.circle_filled(r.center(), cell * 0.12, Color32::from_rgb(230, 90, 0));
                } else if STARTS.contains(&(x, y)) {
                    painter.circle_stroke(r.center(), cell * 0.2, grid);
                }
            }
        }
        let (Some(piece), Some(pointer)) = (self.piece.filter(|_| view.interactive), response.hover_pos()) else {
            return;
        };
        let cells = &orientations(piece)[self.orient].cells;
        let (hx, hy) = handle(cells);
        let at = ((pointer - area.min) / cell).floor();
        let (Some(x), Some(y)) = ((at.x as usize).checked_sub(hx), (at.y as usize).checked_sub(hy)) else { return };
        let m = Move { piece, orient: self.orient, x, y };
        let legal = pos.is_legal(m);
        let color = if legal {
            Color32::from_rgba_unmultiplied(40, 170, 80, 150)
        } else {
            Color32::from_rgba_unmultiplied(210, 50, 50, 120)
        };
        for (x, y) in m.cells().filter(|&(x, y)| x < SIZE && y < SIZE) {
            painter.rect_filled(square(x, y).shrink(2.0), 3.0, color);
        }
        if legal && response.clicked() {
            self.play(m);
        }
    }
}
