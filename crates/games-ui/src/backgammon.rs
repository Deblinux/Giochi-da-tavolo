use crate::i18n::{t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use backgammon_core::{Color, Game, Limits, Outcome, Step, Thinker, POINTS};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, Stroke, Ui};
use std::time::Duration;

#[derive(Default)]
pub struct Backgammon {
    game: Game,
    selected_from: Option<Option<usize>>,
    thinker: Option<Thinker>,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (ms, noise) = [(200, 40), (500, 10), (1200, 0)][level.min(2)];
    Limits {
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
        noise,
    }
}

impl Backgammon {
    fn clear(&mut self) {
        self.selected_from = None;
        self.thinker = None;
    }

    fn play_step(&mut self, st: Step) {
        if self.game.play_step(st) {
            self.clear();
        }
    }
}

impl BoardGame for Backgammon {
    fn turn(&self) -> Side { side(self.game.position().turn) }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|Outcome::Win(c)| wins(lang, side(c)))
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        let pos = self.game.position();
        if self.thinker.is_none() && pos.legal_steps().is_empty() && pos.outcome().is_none() {
            Some(t(lang, Key::NoDiceMove).into())
        } else {
            self.selected_from.map(|_| t(lang, Key::ChooseArrival).into())
        }
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn alternating(&self) -> bool { false }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.clear(); self.game.goto(ply); }
    fn reset(&mut self) { *self = Backgammon::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.clear(); }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.selected_from = None;
        let root = *self.game.position();
        self.thinker = Some(Thinker::start(&root, limits(level, perf), move || {
            ctx.request_repaint();
        }));
    }

    fn poll(&mut self) {
        let Some(res) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        match res {
            Some(st) => self.play_step(st),
            None => {
                if self.game.pass_turn() {
                    self.selected_from = None;
                }
            }
        }
    }

fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let pos = *self.game.position();
        let dice_str = pos
            .active_dice()
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(" · ");
        ui.label(tf(view.lang, Key::Dice, &[&dice_str]));
        ui.label(tf(view.lang, Key::BarOff, &[&pos.bar_white, &pos.bar_black, &pos.off_white, &pos.off_black]));

        let can_pass = view.interactive && pos.outcome().is_none() && pos.legal_steps().is_empty();
        if ui.add_enabled(can_pass, egui::Button::new(t(view.lang, Key::PassTurn))).clicked() {
            if self.game.pass_turn() {
                self.clear();
            }
        }
        if let Some(from) = self.selected_from {
            let off_step = pos.legal_steps().into_iter().find(|s| s.from == from && s.to.is_none());
            if let Some(st) = off_step {
                if ui.add_enabled(view.interactive, egui::Button::new(t(view.lang, Key::BearOff))).clicked() {
                    self.play_step(st);
                }
            }
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let pos = *self.game.position();
        let w = ui.available_width().max(380.0).floor();
        let h = ui.available_height().max(240.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let painter = ui.painter_at(area);

        painter.rect_filled(area, 8.0, view.theme.dark);
        painter.rect_stroke(area, 8.0, Stroke::new(2.0_f32, view.theme.light), egui::StrokeKind::Inside);

        let bar_w = (w * 0.08).max(36.0);
        let col_w = (w - bar_w) / 12.0;
        let half_h = h * 0.5;

        let bar_rect = Rect::from_min_size(pos2(area.left() + col_w * 6.0, area.top()), vec2(bar_w, h));
        painter.rect_filled(bar_rect, 0.0, Color32::from_black_alpha(70));

        let legal = pos.legal_steps();
        let mut point_rects: [(usize, Rect); POINTS] = [(0, Rect::ZERO); POINTS];

        for col in 0..12 {
            let x = area.left() + col as f32 * col_w + if col >= 6 { bar_w } else { 0.0 };
            let top_pt = if !view.flipped { 12 + col } else { 11 - col };
            let bot_pt = if !view.flipped { 11 - col } else { 12 + col };

            let top_r = Rect::from_min_size(pos2(x, area.top()), vec2(col_w, half_h));
            let bot_r = Rect::from_min_size(pos2(x, area.top() + half_h), vec2(col_w, half_h));
            point_rects[top_pt] = (top_pt, top_r);
            point_rects[bot_pt] = (bot_pt, bot_r);

            for (pt, r, is_top) in [(top_pt, top_r, true), (bot_pt, bot_r, false)] {
                let is_target = self.selected_from.is_some_and(|f| legal.iter().any(|s| s.from == f && s.to == Some(pt)));
                let fill = if is_target {
                    Color32::from_rgba_unmultiplied(255, 220, 40, 85)
                } else if (pt % 2) == 0 {
                    Color32::from_rgba_unmultiplied(view.theme.light.r(), view.theme.light.g(), view.theme.light.b(), 40)
                } else {
                    Color32::from_rgba_unmultiplied(view.theme.light.r(), view.theme.light.g(), view.theme.light.b(), 15)
                };
                painter.rect_filled(r.shrink(1.0), 2.0, fill);

                let v = pos.points[pt];
                if v != 0 {
                    let count = v.unsigned_abs().min(5) as usize;
                    let (p_fill, p_stroke) = if v > 0 { view.theme.white } else { view.theme.black };
                    let rad = (col_w * 0.36).min(half_h / 6.2).max(8.0);
                    for i in 0..count {
                        let y = if is_top {
                            r.top() + rad + 4.0 + i as f32 * (rad * 1.9)
                        } else {
                            r.bottom() - rad - 4.0 - i as f32 * (rad * 1.9)
                        };
                        painter.circle_filled(pos2(r.center().x, y), rad, p_fill);
                        painter.circle_stroke(pos2(r.center().x, y), rad, Stroke::new(1.5_f32, p_stroke));
                    }
                    if v.unsigned_abs() > 5 {
                        painter.text(r.center(), egui::Align2::CENTER_CENTER, v.abs().to_string(), egui::FontId::proportional(14.0), Color32::from_rgb(230, 90, 0));
                    }
                }
            }
        }

        if response.clicked() && view.interactive {
            if let Some(p) = response.interact_pointer_pos() {
                if bar_rect.contains(p) && pos.bar(pos.turn) > 0 {
                    self.selected_from = Some(None);
                    return;
                }
                if let Some((pt, _)) = point_rects.iter().find(|(_, r)| r.contains(p)) {
                    if let Some(from) = self.selected_from {
                        if let Some(st) = legal.iter().find(|s| s.from == from && s.to == Some(*pt)).copied() {
                            self.play_step(st);
                            return;
                        }
                    }
                    let owns = if pos.turn == Color::White { pos.points[*pt] > 0 } else { pos.points[*pt] < 0 };
                    if owns {
                        self.selected_from = Some(Some(*pt));
                    }
                }
            }
        }
    }
}
