use crate::i18n::{t, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, vec2, Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Ui, Vec2};
use hex_core::{Color, Game, Limits, Move, Thinker, N, SIZE};
use std::time::Duration;

#[derive(Default)]
pub struct Hex {
    game: Game,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (playouts, ms) = [(300, 500), (8_000, 1500), (100_000, 5000)][level.min(2)];
    Limits {
        playouts,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        tactics: level > 0,
    }
}

/// Vertici dell'esagono a punta in alto, di larghezza `w`.
fn hexagon(center: Pos2, w: f32) -> Vec<Pos2> {
    let radius = w / 3.0_f32.sqrt();
    [(0.0_f32, -1.0_f32), (0.866, -0.5), (0.866, 0.5), (0.0, 1.0), (-0.866, 0.5), (-0.866, -0.5)]
        .into_iter()
        .map(|(x, y)| center + Vec2::new(x, y) * radius)
        .collect()
}

impl BoardGame for Hex {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn start_side(&self) -> Side { Side::Black }
    fn first_mover(&self) -> Side { Side::Black }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.position().winner().map(|c| wins(lang, side(c)))
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        self.game.position().can_swap().then(|| t(lang, Key::CanSwap).into())
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Hex::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        if let Some(mv) = result {
            self.game.play(mv);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        ui.label(t(view.lang, Key::HexSides));
        if self.game.position().can_swap()
            && ui.add_enabled(view.interactive, egui::Button::new(t(view.lang, Key::Swap))).clicked()
        {
            self.game.play(Move::Swap);
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        // il rombo è largo 16 celle e alto circa 9,8, più un margine
        let w = (ui.available_width() / 17.9).min(ui.available_height() / 11.3).max(12.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(17.9 * w, 11.3 * w), Sense::click());
        let painter = ui.painter_at(area);
        let origin = area.min + vec2(1.6, 1.25) * w;
        let center = |row: f32, col: f32| origin + vec2((col + row * 0.5) * w, row * w * 0.866);
        let pos = *self.game.position();
        painter.rect_filled(area, 8.0, view.theme.dark);

        // bordi: esagoni fantasma del colore di chi deve raggiungerli
        let last = SIZE as f32;
        for i in 0..SIZE {
            let i = i as f32;
            for (p, color) in [
                (center(-0.6, i + 0.3), view.theme.black.0),
                (center(last - 0.4, i - 0.3), view.theme.black.0),
                (center(i, -0.8), view.theme.white.0),
                (center(i, last - 0.2), view.theme.white.0),
            ] {
                painter.circle_filled(p, w * 0.22, color);
            }
        }
        for p in 0..N {
            let c = center((p / SIZE) as f32, (p % SIZE) as f32);
            painter.add(Shape::convex_polygon(hexagon(c, w), view.theme.light, Stroke::new(1.0_f32, view.theme.dark)));
            if let Some(color) = pos.stone(p) {
                let (fill, line) = if color == Color::White { view.theme.white } else { view.theme.black };
                painter.circle_filled(c, w * 0.38, fill);
                painter.circle_stroke(c, w * 0.38, Stroke::new(1.2_f32, line));
                if pos.last_move() == Some(p) {
                    painter.circle_stroke(c, w * 0.18, Stroke::new(2.0_f32, Color32::from_rgb(230, 90, 0)));
                }
            }
        }
        let font = FontId::proportional((w * 0.34).max(8.0));
        for i in 0..SIZE {
            let letter = (b'A' + i as u8) as char;
            painter.text(center(-1.1, i as f32 + 0.55), Align2::CENTER_CENTER, letter, font.clone(), view.theme.light);
            painter.text(center(i as f32, -1.3), Align2::CENTER_CENTER, i + 1, font.clone(), view.theme.light);
        }
        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        if let Some(click) = clicked.filter(|_| view.interactive) {
            let near = (0..N).find(|&p| center((p / SIZE) as f32, (p % SIZE) as f32).distance(click) <= w * 0.5);
            if let Some(p) = near {
                self.game.play(Move::Play(p));
            }
        }
    }
}
