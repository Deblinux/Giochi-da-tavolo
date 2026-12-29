use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, Stroke, Ui};
use pentago_core::{quadrant_of, Color, Game, Limits, Move, Outcome, Thinker, N, QUADRANTS};
use std::time::Duration;

#[derive(Default)]
pub struct Pentago {
    game: Game,
    selected_sq: Option<usize>,
    selected_quad: usize,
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

impl Pentago {
    fn clear(&mut self) {
        self.selected_sq = None;
        self.thinker = None;
    }

    fn play(&mut self, m: Move) {
        if self.game.play(m) { self.clear(); }
    }

    fn rotate(&mut self, dir: i8) {
        let Some(sq) = self.selected_sq else { return };
        self.play(Move { sq, quad: self.selected_quad, dir });
    }
}

impl BoardGame for Pentago {
    fn turn(&self) -> Side { side(self.game.position().turn()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::FullBoard).into(),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        match self.selected_sq {
            Some(_) => Some(tf(lang, Key::QuadSelected, &[&(self.selected_quad + 1)])),
            None => Some(t(lang, Key::ChooseFree).into()),
        }
    }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.clear(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Pentago::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.clear(); }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.selected_sq = None;
        let root = *self.game.position();
        self.thinker = Some(Thinker::start(&root, limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(m) = result { self.play(m); }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        ui.horizontal(|ui| {
            for q in 0..QUADRANTS {
                ui.selectable_value(&mut self.selected_quad, q, format!("Q{}", q + 1));
            }
        });
        let can_rot = view.interactive && self.selected_sq.is_some();
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(can_rot, egui::Button::new(tf(view.lang, Key::Rotate, &[&"↺"]))).clicked() { self.rotate(-1); }
            if ui.add_enabled(can_rot, egui::Button::new(tf(view.lang, Key::Rotate, &[&"↻"]))).clicked() { self.rotate(1); }
        });
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cell = (ui.available_width().min(ui.available_height()) / (N as f32 + 0.6)).max(24.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(cell * N as f32, cell * N as f32), Sense::click());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 6.0, view.theme.light);

        let pos = *self.game.position();
        let win = pos.winning_line();
        let sq_rect = |sq: usize| Rect::from_min_size(
            pos2(area.left() + (sq % N) as f32 * cell, area.top() + (sq / N) as f32 * cell),
            vec2(cell, cell),
        );

        for sq in 0..(N * N) {
            let r = sq_rect(sq);
            let quad = quadrant_of(sq);
            if quad == self.selected_quad {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(view.theme.dark.r(), view.theme.dark.g(), view.theme.dark.b(), 35));
            }
            painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, Color32::from_black_alpha(130)), egui::StrokeKind::Inside);
            if self.selected_sq == Some(sq) {
                painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(30, 144, 255, 130));
            }
            if let Some(c) = pos.piece_at(sq) {
                let (fill, line) = if c == Color::White { view.theme.white } else { view.theme.black };
                painter.circle_filled(r.center(), cell * 0.37, fill);
                painter.circle_stroke(r.center(), cell * 0.37, Stroke::new(cell * 0.06, line));
            }
            if win.is_some_and(|l| l.contains(&sq)) {
                painter.circle_stroke(r.center(), cell * 0.44, Stroke::new(cell * 0.08, Color32::from_rgb(230, 90, 0)));
            }
        }

        let half = cell * 3.0;
        for q in 0..QUADRANTS {
            let r = Rect::from_min_size(
                pos2(area.left() + (q % 2) as f32 * half, area.top() + (q / 2) as f32 * half),
                vec2(half, half),
            );
            let stroke = if q == self.selected_quad {
                Stroke::new(3.0_f32, Color32::from_rgb(230, 90, 0))
            } else {
                Stroke::new(2.5_f32, view.theme.dark)
            };
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
        }

        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten().filter(|_| view.interactive);
        if let Some(p) = clicked {
            if let Some(sq) = (0..(N * N)).find(|&sq| sq_rect(sq).contains(p)) {
                if pos.piece_at(sq).is_none() {
                    self.selected_sq = Some(sq);
                    self.selected_quad = quadrant_of(sq);
                }
            }
        }
    }
}
