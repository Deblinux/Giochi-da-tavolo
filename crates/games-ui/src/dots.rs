use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, Stroke, Ui};
use dots_core::{Color, Game, Limits, Outcome, Position, Thinker, BOXES, DOTS, EDGES, H_EDGES};
use std::time::Duration;

#[derive(Default)]
pub struct Dots {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (max_depth, ms, noise) = [(1, 500, 40), (2, 1000, 4), (3, 2500, 0)][level.min(2)];
    Limits {
        max_depth,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

fn endpoints(edge: usize, at: impl Fn(usize, usize) -> egui::Pos2) -> (egui::Pos2, egui::Pos2) {
    if edge < H_EDGES {
        let (r, c) = (edge / BOXES, edge % BOXES);
        (at(r, c), at(r, c + 1))
    } else {
        let e = edge - H_EDGES;
        let (r, c) = (e / DOTS, e % DOTS);
        (at(r, c), at(r + 1, c))
    }
}

impl BoardGame for Dots {
    fn turn(&self) -> Side { side(self.game.position().turn()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(c) => wins(lang, side(c)),
            Outcome::Draw => t(lang, Key::EvenScore).into(),
        })
    }
    fn notice(&self, _lang: Lang) -> Option<String> { None }
    fn alternating(&self) -> bool { false }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Dots::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(edge) = result { self.game.play(edge); }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let (w, b) = self.game.position().scores();
        ui.label(tf(view.lang, Key::Score, &[&w, &b]));
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cell = (ui.available_width() / (DOTS as f32 + 1.0))
            .min(ui.available_height() / (DOTS as f32 + 1.0))
            .max(20.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(DOTS as f32 + 1.0, DOTS as f32 + 1.0) * cell, Sense::click());
        let painter = ui.painter_at(area);
        let origin = pos2(area.left() + cell * 0.5, area.top() + cell * 0.5);
        let at = |r: usize, c: usize| pos2(origin.x + c as f32 * cell, origin.y + r as f32 * cell);
        painter.rect_filled(area, 4.0, view.theme.light);

        let position: Position = *self.game.position();
        for r in 0..BOXES {
            for c in 0..BOXES {
                if let Some(owner) = position.box_owner(r, c) {
                    let tint = if owner == Color::White { view.theme.white.0 } else { view.theme.black.0 };
                    painter.rect_filled(Rect::from_min_size(at(r, c), vec2(cell, cell)), 0.0,
                        Color32::from_rgba_unmultiplied(tint.r(), tint.g(), tint.b(), 90));
                }
            }
        }
        let last = self.game.last_edge();
        for edge in 0..EDGES {
            let (a, b) = endpoints(edge, at);
            if position.edge_owner(edge).is_some() {
                let stroke = if last == Some(edge) {
                    Stroke::new(cell * 0.10, Color32::from_rgb(230, 90, 0))
                } else {
                    Stroke::new(cell * 0.09, view.theme.dark)
                };
                painter.line_segment([a, b], stroke);
            } else {
                painter.line_segment([a, b], Stroke::new(1.0_f32, Color32::from_black_alpha(60)));
            }
        }
        for r in 0..DOTS {
            for c in 0..DOTS {
                painter.circle_filled(at(r, c), cell * 0.08, view.theme.dark);
            }
        }

        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        if let Some(p) = clicked.filter(|_| view.interactive) {
            let mut best = None;
            for edge in 0..EDGES {
                if position.edge_owner(edge).is_some() { continue; }
                let (a, b) = endpoints(edge, at);
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                let d2 = (p.x - a.x - t * dx).powi(2) + (p.y - a.y - t * dy).powi(2);
                if d2 <= (cell * 0.28).powi(2) && best.is_none_or(|(_, d)| d2 < d) {
                    best = Some((edge, d2));
                }
            }
            if let Some((edge, _)) = best { self.game.play(edge); }
        }
    }
}
