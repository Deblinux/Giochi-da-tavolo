use crate::i18n::{tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Color32, Sense, Stroke, Ui};
use abalone_core::{Color, Coord, Game, Limits, Move, Outcome, Thinker, RADIUS};
use std::time::Duration;

#[derive(Default)]
pub struct Abalone {
    game: Game,
    selected: Option<Coord>,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let ms = [200, 500, 1200][level.min(2)];
    Limits {
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
    }
}

impl Abalone {
    fn clear(&mut self) {
        self.selected = None;
        self.thinker = None;
    }
}

impl BoardGame for Abalone {
    fn turn(&self) -> Side { side(self.game.position().turn) }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|Outcome::Win(c)| wins(lang, side(c)))
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        self.selected.map(|c| tf(lang, Key::AbaloneSelected, &[&c.q, &c.r]))
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn alternating(&self) -> bool { false }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.clear(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Abalone::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.clear(); }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.selected = None;
        let root = *self.game.position();
        self.thinker = Some(Thinker::start(&root, limits(level, perf), move || {
            ctx.request_repaint();
        }));
    }

    fn poll(&mut self) {
        let Some(res) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        if let Some(mv) = res {
            if self.game.play_move(mv) {
                self.selected = None;
            }
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = *self.game.position();
        ui.label(tf(view.lang, Key::PushedOut, &[&pos.pushed_black, &pos.pushed_white]));
        if let Some(from) = self.selected {
            let dirs_ok: [bool; 6] = std::array::from_fn(|dir| {
                view.interactive && pos.apply_move(Move { from, dir }).is_some()
            });
            let mut chosen = None;
            ui.horizontal_wrapped(|ui| {
                for (dir, &ok) in dirs_ok.iter().enumerate() {
                    if ui.add_enabled(ok, egui::Button::new(format!("D{dir}"))).clicked() {
                        chosen = Some(Move { from, dir });
                    }
                }
            });
            if let Some(mv) = chosen {
                if self.game.play_move(mv) {
                    self.selected = None;
                }
            }
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let pos = *self.game.position();
        let side_len = ui.available_width().min(ui.available_height()).max(260.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(side_len, side_len), Sense::click());
        let painter = ui.painter_at(area);

        painter.rect_filled(area, 8.0, view.theme.dark);
        let center = area.center();
        let spacing = side_len / (RADIUS as f32 * 2.6 + 2.0);
        let rad = (spacing * 0.42).max(6.0);
        let mut drawn = Vec::new();

        for r in -RADIUS..=RADIUS {
            for q in -RADIUS..=RADIUS {
                let c = Coord { q, r };
                if !c.is_valid() { continue; }
                let x = center.x + spacing * (q as f32 + r as f32 * 0.5);
                let y = center.y + spacing * (r as f32 * 0.866);
                let p = pos2(x, y);
                drawn.push((c, p));

                painter.circle_filled(p, rad, Color32::from_black_alpha(55));
                if let Some(col) = pos.get(c) {
                    let (fill, st) = if col == Color::White { view.theme.white } else { view.theme.black };
                    painter.circle_filled(p, rad * 0.88, fill);
                    painter.circle_stroke(p, rad * 0.88, Stroke::new(1.5_f32, st));
                }
                if self.selected == Some(c) {
                    painter.circle_stroke(p, rad, Stroke::new(2.5_f32, Color32::from_rgb(230, 90, 0)));
                }
            }
        }

        if response.clicked() && view.interactive {
            if let Some(click_p) = response.interact_pointer_pos() {
                if let Some((c, _)) = drawn.into_iter().find(|(_, p)| p.distance(click_p) <= rad) {
                    if pos.get(c) == Some(pos.turn) {
                        self.selected = Some(c);
                    }
                }
            }
        }
    }
}
