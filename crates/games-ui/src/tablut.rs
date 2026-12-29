use crate::i18n::{t, tf, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, Ui};
use std::time::Duration;
use tablut_core::{Color, Game, Limits, Move, N, Outcome, Thinker};

#[derive(Default)]
pub struct Tablut {
    game: Game,
    thinker: Option<Thinker>,
    selected: Option<usize>,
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

impl BoardGame for Tablut {
    fn turn(&self) -> Side { side(self.game.position().turn()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| match o {
            Outcome::Win(Color::White) => t(lang, Key::KingEscaped).into(),
            Outcome::Win(Color::Black) => t(lang, Key::KingTaken).into(),
            Outcome::Draw => t(lang, Key::Quiet100).into(),
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        if self.selected.is_some() { Some(t(lang, Key::ChooseTarget).into()) } else { None }
    }
    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.cancel(); self.selected = None; self.game.goto(ply); }
    fn reset(&mut self) { *self = Tablut::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.selected = None;
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_ref().and_then(Thinker::poll) else { return };
        self.thinker = None;
        if let Some(m) = result { self.game.play(m); }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        let (w, b) = self.game.position().scores();
        ui.label(tf(view.lang, Key::TablutCount, &[&w, &b]));
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cell = (ui.available_width().min(ui.available_height()) / (N as f32 + 1.0)).max(20.0).floor();
        let (area, response) = ui.allocate_exact_size(vec2(cell * (N as f32 + 1.0), cell * (N as f32 + 1.0)), Sense::click());
        let painter = ui.painter_at(area);
        let board = Rect::from_min_size(area.min + vec2(cell * 0.5, cell * 0.5), vec2(cell * N as f32, cell * N as f32));
        painter.rect_filled(area, 4.0, view.theme.light);

        let position = *self.game.position();
        for r in 0..N {
            for c in 0..N {
                let rect = Rect::from_min_size(pos2(board.left() + c as f32 * cell, board.top() + r as f32 * cell), vec2(cell, cell));
                let edge = r == 0 || r == N - 1 || c == 0 || c == N - 1;
                let fill = if r == 4 && c == 4 {
                    Color32::from_rgb(210, 175, 95)
                } else if edge {
                    Color32::from_rgba_unmultiplied(view.theme.dark.r(), view.theme.dark.g(), view.theme.dark.b(), 70)
                } else {
                    view.theme.light
                };
                painter.rect_filled(rect, 0.0, fill);
                painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, Color32::from_black_alpha(120)), egui::StrokeKind::Inside);
            }
        }
        if let Some(sq) = self.selected {
            let (r, c) = (sq / N, sq % N);
            painter.rect_stroke(Rect::from_min_size(pos2(board.left() + c as f32 * cell, board.top() + r as f32 * cell), vec2(cell, cell)),
                0.0, Stroke::new((cell * 0.09).max(2.0), Color32::from_rgb(230, 90, 0)), egui::StrokeKind::Inside);
            for m in position.legal_moves().into_iter().filter(|m| m.from == sq) {
                let (tr, tc) = (m.to / N, m.to % N);
                let p = pos2(board.left() + (tc as f32 + 0.5) * cell, board.top() + (tr as f32 + 0.5) * cell);
                painter.circle_filled(p, cell * 0.14, Color32::from_rgb(230, 90, 0));
            }
        }
        for r in 0..N {
            for c in 0..N {
                let p = pos2(board.left() + (c as f32 + 0.5) * cell, board.top() + (r as f32 + 0.5) * cell);
                match position.code_at(r, c) {
                    1 => {
                        painter.circle_filled(p, cell * 0.36, view.theme.white.0);
                        painter.circle_stroke(p, cell * 0.36, Stroke::new((cell * 0.06).max(1.0), view.theme.white.1));
                    }
                    2 => {
                        painter.circle_filled(p, cell * 0.36, view.theme.black.0);
                        painter.circle_stroke(p, cell * 0.36, Stroke::new((cell * 0.06).max(1.0), view.theme.black.1));
                    }
                    3 => {
                        painter.circle_filled(p, cell * 0.40, Color32::from_rgb(240, 195, 40));
                        painter.circle_stroke(p, cell * 0.40, Stroke::new((cell * 0.07).max(1.5), Color32::from_rgb(90, 60, 0)));
                        painter.text(p, Align2::CENTER_CENTER, "R", FontId::proportional(cell * 0.42), Color32::from_rgb(90, 60, 0));
                    }
                    _ => {}
                }
            }
        }

        let font = FontId::proportional((cell * 0.30).max(9.0));
        for c in 0..N {
            painter.text(pos2(board.left() + (c as f32 + 0.5) * cell, area.bottom() - cell * 0.25),
                Align2::CENTER_CENTER, ((b'a' + c as u8) as char).to_string(), font.clone(), ui.visuals().text_color());
        }
        for r in 0..N {
            painter.text(pos2(area.left() + cell * 0.25, board.top() + (r as f32 + 0.5) * cell),
                Align2::CENTER_CENTER, (r + 1).to_string(), font.clone(), ui.visuals().text_color());
        }

        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten().filter(|_| view.interactive);
        if let Some(p) = clicked.filter(|p| board.contains(*p)) {
            let c = ((p.x - board.left()) / cell).floor() as usize;
            let r = ((p.y - board.top()) / cell).floor() as usize;
            let sq = r * N + c;
            if let Some(from) = self.selected {
                if position.is_legal(Move { from, to: sq }) {
                    self.game.play(Move { from, to: sq });
                    self.selected = None;
                } else {
                    self.selected = None;
                }
            } else if position.legal_moves().iter().any(|m| m.from == sq) {
                self.selected = Some(sq);
            }
        }
    }
}
