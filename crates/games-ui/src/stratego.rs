use crate::i18n::{history_entry, t, tf, wins, Key, Lang};
use crate::game::{BoardGame, Perf, Side, View};
use eframe::egui::{self, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
use std::time::Duration;
use stratego_core::{
    home_square, is_lake, preset, Color, Game, Limits, Move, Setup, Step, Thinker, PRESETS, SIZE,
};

pub struct Stratego {
    game: Game,
    thinker: Option<Thinker>,
    /// pezzo scelto: casella in partita, posto nello schieramento prima
    selected: Option<usize>,
    draft: Setup,
    /// in due giocatori: semimossa per cui chi muove ha scoperto i suoi pezzi
    unveiled: Option<usize>,
}

impl Default for Stratego {
    fn default() -> Self {
        Stratego { game: Game::default(), thinker: None, selected: None, draft: preset(0), unveiled: None }
    }
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn limits(level: usize, perf: Perf) -> Limits {
    let (depth, samples, ms) = [(1, 3, 300), (2, 8, 1200), (3, 12, 4000)][level.min(2)];
    Limits {
        depth,
        samples,
        time: Duration::from_millis(ms).min(Duration::from_secs_f32(perf.seconds)),
        max_nodes: perf.kilo_nodes * 1000,
    }
}

impl Stratego {
    /// Il colore di cui si possono mostrare i pezzi nascosti.
    fn shown(&self, view: &View) -> Option<Side> {
        view.viewer.or_else(|| (self.unveiled == Some(self.game.cursor())).then(|| self.turn()))
    }
}

impl BoardGame for Stratego {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }

    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.position().winner().map(|w| match w {
            Some(c) => wins(lang, side(c)),
            None => t(lang, Key::Draw).into(),
        })
    }

    fn notice(&self, lang: Lang) -> Option<String> {
        if self.game.position().deploying() {
            let key = if self.turn() == Side::White { Key::DeploysWhite } else { Key::DeploysBlack };
            return Some(t(lang, key).into());
        }
        let last = self.game.cursor().checked_sub(1).map(|i| &self.game.history()[i])?;
        last.contains('x').then(|| tf(lang, Key::Combat, &[&history_entry(lang, last, false)]))
    }

    fn history(&self) -> &[String] { self.game.history() }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) {
        self.cancel();
        self.selected = None;
        self.unveiled = None;
        self.game.goto(ply);
    }
    fn reset(&mut self) { *self = Stratego::default(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        let ctx = ctx.clone();
        self.selected = None;
        self.thinker = Some(Thinker::start(self.game.position(), limits(level, perf), move || ctx.request_repaint()));
    }

    fn poll(&mut self) {
        let Some(result) = self.thinker.as_mut().and_then(Thinker::take) else { return };
        self.thinker = None;
        if let Some(m) = result {
            self.game.play(m);
        }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, _perf: Perf) {
        if self.game.position().winner().is_some() {
            return;
        }
        let show = if self.turn() == Side::White { Key::ShowWhite } else { Key::ShowBlack };
        if view.viewer.is_none() && self.shown(view).is_none() && ui.button(t(view.lang, show)).clicked() {
            self.unveiled = Some(self.game.cursor());
        }
        let ready = view.interactive && self.shown(view) == Some(self.turn());
        if self.game.position().deploying() && ready {
            ui.label(t(view.lang, Key::SwapTwo));
            ui.horizontal_wrapped(|ui| {
                let names = [Key::PresetFort, Key::PresetAssault, Key::PresetBalanced];
                for (i, name) in names.into_iter().enumerate().take(PRESETS.len()) {
                    if ui.button(t(view.lang, name)).clicked() {
                        self.draft = preset(i);
                        self.selected = None;
                    }
                }
            });
            if ui.button(t(view.lang, Key::ConfirmSetup)).clicked() && self.game.play(Move::Deploy(self.draft)) {
                self.draft = preset(0);
                self.selected = None;
            }
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let cell = (ui.available_width().min(ui.available_height()).max(300.0) / SIZE as f32).floor();
        let (area, response) = ui.allocate_exact_size(egui::Vec2::splat(cell * SIZE as f32), Sense::click());
        let painter = ui.painter_at(area);
        let pos = *self.game.position();
        let over = pos.winner().is_some();
        let shown = self.shown(view);
        let me = pos.side_to_move();
        // prima della conferma i pezzi di chi schiera esistono solo nella bozza
        let drafting = pos.deploying() && shown == Some(side(me));
        let square = |sq: usize| {
            let (mut x, mut y) = (sq % SIZE, sq / SIZE);
            if view.flipped {
                (x, y) = (SIZE - 1 - x, SIZE - 1 - y);
            }
            Rect::from_min_size(area.min + vec2(x as f32, y as f32) * cell, egui::Vec2::splat(cell))
        };
        let targets = match self.selected {
            Some(from) if !pos.deploying() && view.interactive => pos.targets(from),
            _ => Vec::new(),
        };
        let orange = Color32::from_rgb(230, 90, 0);
        let last = self.game.last_step();
        for sq in 0..SIZE * SIZE {
            let r = square(sq);
            let fill = if is_lake(sq) {
                Color32::from_rgb(60, 120, 180)
            } else if last.is_some_and(|s| s.from == sq || s.to == sq) {
                view.theme.dark.gamma_multiply(0.6_f32)
            } else {
                view.theme.light
            };
            painter.rect_filled(r, 0.0, fill);
            painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, view.theme.dark), StrokeKind::Inside);

            let slot = drafting.then(|| (0..40).find(|&i| home_square(me, i) == sq)).flatten();
            let piece = match slot {
                Some(i) => Some((me, Some(self.draft[i]), false)),
                None => pos.piece(sq).map(|p| {
                    let known = over || p.revealed || shown == Some(side(p.color));
                    (p.color, known.then_some(p.rank), p.revealed)
                }),
            };
            if let Some((color, rank, revealed)) = piece {
                let (body, ink) = if color == Color::White { view.theme.white } else { view.theme.black };
                let token = r.shrink(cell * 0.08);
                painter.rect_filled(token, cell * 0.18, body);
                painter.rect_stroke(token, cell * 0.18, Stroke::new(1.5_f32, ink), StrokeKind::Inside);
                if let Some(rank) = rank {
                    let font = FontId::proportional(cell * 0.42);
                    painter.text(token.center(), Align2::CENTER_CENTER, rank.label(), font, ink);
                }
                // punto: il grado è noto all'avversario
                if revealed {
                    painter.circle_filled(token.right_top() + vec2(-cell * 0.13, cell * 0.13), cell * 0.07, orange);
                }
            }
            if self.selected == slot.or(Some(sq).filter(|_| !pos.deploying())) && self.selected.is_some() {
                painter.rect_stroke(r, 0.0, Stroke::new(3.0_f32, orange), StrokeKind::Inside);
            }
            if targets.contains(&sq) {
                painter.circle_filled(r.center(), cell * 0.13, orange);
            }
        }

        let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        let Some(click) = clicked.filter(|_| view.interactive && shown == Some(side(me))) else { return };
        let Some(sq) = (0..SIZE * SIZE).find(|&sq| square(sq).contains(click)) else { return };
        if pos.deploying() {
            let Some(slot) = (0..40).find(|&i| home_square(me, i) == sq) else { return };
            match self.selected.take() {
                Some(first) => self.draft.swap(first, slot),
                None => self.selected = Some(slot),
            }
        } else if let Some(from) = self.selected.filter(|_| targets.contains(&sq)) {
            if self.game.play(Move::Step(Step { from, to: sq })) {
                self.selected = None;
            }
        } else {
            self.selected = (!pos.targets(sq).is_empty()).then_some(sq);
        }
    }
}
