use crate::i18n::{chess_error, t, tf, Key, Lang};
use crate::game::{board_base, square_rect, BoardGame, BoardStyle, EngineSettings, Perf, Side, View};
use crate::pieces;
use chess_ai::{find_stockfish, Budget, Level, SearchResult, Thinker, UciSettings, MATE};
use chess_core::{Color, Game, Kind, Move, Outcome};
use eframe::egui::{self, Align2, Color32, Sense, Stroke, Ui, Vec2};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Purpose { Play, Analyse }

#[derive(Default)]
pub struct Chess {
    game: Game,
    selected: Option<u8>,
    promotion: Option<(u8, u8)>,
    hint: Option<SearchResult>,
    thinker: Option<(Thinker, Purpose)>,
    typed: String,
    show_io: bool,
    io_text: String,
    io_path: String,
    message: Message,
    imported: Option<Side>,
    /// il motore è andato in errore: non va riavviato in ciclo
    failed: bool,
    engine: EngineSettings,
    /// binario trovato, se la ricerca è stata fatta
    stockfish: Option<PathBuf>,
    /// errore di Stockfish: si continua con il motore locale
    uci_error: Option<String>,
    /// la ricerca in corso è di Stockfish
    running_uci: bool,
}

fn side(c: Color) -> Side {
    if c == Color::White { Side::White } else { Side::Black }
}

fn budget(p: Perf) -> Budget {
    Budget {
        threads: if p.old_pc { 1 } else { p.threads },
        max_time: Duration::from_secs_f32(p.seconds),
        max_nodes: p.kilo_nodes * 1000,
        tt_bits: if p.old_pc { 15 } else { 18 },
    }
}

impl Chess {
    fn changed(&mut self) {
        self.thinker = None;
        self.selected = None;
        self.promotion = None;
        self.hint = None;
        self.failed = false;
        self.message = Message::None;
    }

    fn play(&mut self, m: Move) {
        if self.game.play(m) { self.changed(); }
    }

    /// Stockfish è scelto, presente e non ha dato errori.
    fn uci_path(&self) -> Option<PathBuf> {
        self.stockfish.clone().filter(|_| self.engine.stockfish && self.uci_error.is_none())
    }

    fn think(&mut self, ctx: &egui::Context, level: usize, perf: Perf, purpose: Purpose) {
        let ctx = ctx.clone();
        let level = Level::ALL[level.min(Level::ALL.len() - 1)];
        let limits = budget(perf).apply(level);
        let wake = move || ctx.request_repaint();
        let path = self.uci_path();
        self.running_uci = path.is_some();
        let thinker = match path {
            Some(path) => Thinker::start_uci(&self.game, path, UciSettings::for_level(level, limits, perf.old_pc), wake),
            None => Thinker::start(&self.game, limits, wake),
        };
        self.thinker = Some((thinker, purpose));
    }

    fn detect(&mut self) {
        self.stockfish = find_stockfish(&self.engine.path);
        self.uci_error = None;
    }

    fn click(&mut self, sq: u8) {
        if self.promotion.is_some() { return; }
        let position = *self.game.position();
        if let Some(from) = self.selected {
            let found: Vec<Move> = position.legal_moves().into_iter().filter(|m| m.from == from && m.to == sq).collect();
            match found.len() {
                0 => {}
                1 => return self.play(found[0]),
                _ => return self.promotion = Some((from, sq)),
            }
        }
        let own = position.piece_at(sq).is_some_and(|p| p.color == position.side_to_move());
        self.selected = (own && self.selected != Some(sq)).then_some(sq);
    }

    fn load(&mut self, result: Result<Game, String>) {
        match result {
            Ok(game) => {
                self.game = game;
                self.changed();
                self.imported = Some(side(self.game.position().side_to_move()));
                self.message = Message::Imported;
            }
            Err(e) => self.message = Message::Error(e),
        }
    }
}

/// Avviso dell'ultima operazione, tradotto solo al momento di mostrarlo.
#[derive(Default)]
enum Message {
    #[default]
    None,
    Imported,
    BadMove,
    Saved(String),
    File(String),
    Error(String),
}

impl Message {
    fn text(&self, lang: Lang) -> Option<String> {
        Some(match self {
            Message::None => return None,
            Message::Imported => t(lang, Key::Imported).into(),
            Message::BadMove => t(lang, Key::BadMove).into(),
            Message::Saved(path) => tf(lang, Key::Saved, &[path]),
            Message::File(e) => tf(lang, Key::FileError, &[e]),
            Message::Error(e) => chess_error(lang, e),
        })
    }
}

impl BoardGame for Chess {
    fn turn(&self) -> Side { side(self.game.position().side_to_move()) }
    fn outcome(&self, lang: Lang) -> Option<String> {
        self.game.outcome().map(|o| {
            let key = match o {
                Outcome::Checkmate { winner: Color::White } => Key::MateWhite,
                Outcome::Checkmate { winner: Color::Black } => Key::MateBlack,
                Outcome::Stalemate => Key::Stalemate,
                Outcome::Repetition => Key::Repetition,
                Outcome::FiftyMoves => Key::FiftyRule,
                Outcome::InsufficientMaterial => Key::Material,
            };
            t(lang, key).into()
        })
    }
    fn notice(&self, lang: Lang) -> Option<String> {
        if let Some(text) = self.message.text(lang) { return Some(text); }
        self.game.position().in_check().then(|| t(lang, Key::Check).to_string())
    }
    fn history(&self) -> &[String] { self.game.san_history() }
    fn start_side(&self) -> Side { side(self.game.start_position().side_to_move()) }
    fn first_number(&self) -> usize { self.game.start_position().fullmove_number() as usize }
    fn cursor(&self) -> usize { self.game.cursor() }
    fn goto(&mut self, ply: usize) { self.game.goto(ply); self.changed(); }
    fn reset(&mut self) { self.game = Game::new(); self.changed(); }
    fn thinking(&self) -> bool { self.thinker.is_some() }
    fn cancel(&mut self) { self.thinker = None; }

    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf) {
        if !self.failed { self.think(ctx, level, perf, Purpose::Play); }
    }

    fn poll(&mut self) {
        let Some((thinker, purpose)) = &self.thinker else { return };
        let purpose = *purpose;
        let Some(result) = thinker.poll() else { return };
        self.thinker = None;
        match (result, purpose) {
            (Ok(r), Purpose::Play) => { if let Some(m) = r.best { self.play(m); } }
            (Ok(r), Purpose::Analyse) => self.hint = Some(r),
            // Stockfish guasto: al prossimo giro muove il motore locale
            (Err(e), _) if self.running_uci => self.uci_error = Some(e),
            (Err(e), _) => {
                self.failed = true;
                self.message = Message::Error(e);
            }
        }
    }

    fn configure(&mut self, engine: &EngineSettings) {
        if self.engine != *engine {
            self.engine = engine.clone();
            self.thinker = None;
            self.hint = None;
            if engine.stockfish { self.detect(); }
        }
    }

    fn engine_ui(&mut self, ui: &mut Ui, engine: &mut EngineSettings, lang: Lang) {
        ui.label(t(lang, Key::Engine));
        ui.radio_value(&mut engine.stockfish, false, t(lang, Key::EngineLocal));
        ui.radio_value(&mut engine.stockfish, true, "Stockfish (UCI)");
        if !engine.stockfish { return; }
        let warning = Color32::from_rgb(200, 100, 0);
        match (&self.stockfish, &self.uci_error) {
            (_, Some(e)) => ui.colored_label(warning, tf(lang, Key::SfFailed, &[&chess_error(lang, e)])),
            (None, _) => ui.colored_label(warning, t(lang, Key::SfMissing)),
            (Some(p), None) => ui.colored_label(Color32::from_rgb(30, 140, 60), tf(lang, Key::SfReady, &[&p.display()])),
        };
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut engine.path).hint_text(t(lang, Key::PathHint)).desired_width(140.0));
            if ui.button(t(lang, Key::Recheck)).clicked() {
                self.configure(engine);
                self.detect();
                self.thinker = None;
            }
        });
    }

    fn board_ui(&mut self, ui: &mut Ui, view: &View) {
        let (painter, area, clicked) = board_base(ui, view, BoardStyle { dark_parity: Some(0), top_down: false });
        let position = *self.game.position();
        let size = area.width() / 8.0;
        let last = self.game.last_move();
        let checked = (position.in_check() && !view.blindfold).then(|| position.king_square(position.side_to_move()));
        let targets: Vec<u8> = match self.selected {
            Some(from) if !view.blindfold => position.legal_moves().iter().filter(|m| m.from == from).map(|m| m.to).collect(),
            _ => Vec::new(),
        };
        for sq in 0..64u8 {
            let r = square_rect(area, sq, view.flipped);
            let tint = if checked == Some(sq) {
                Some(Color32::from_rgba_unmultiplied(230, 30, 30, 170))
            } else if self.selected == Some(sq) {
                Some(Color32::from_rgba_unmultiplied(30, 144, 255, 130))
            } else if last.is_some_and(|m| m.from == sq || m.to == sq) {
                Some(Color32::from_rgba_unmultiplied(255, 220, 40, 100))
            } else {
                None
            };
            if let Some(c) = tint { painter.rect_filled(r, 0.0, c); }
            if let Some(p) = position.piece_at(sq).filter(|_| !view.blindfold) {
                let (fill, line) = if p.color == Color::White { view.theme.white } else { view.theme.black };
                pieces::draw(&painter, r, p.kind, fill, line);
            }
            if targets.contains(&sq) {
                let mark = Color32::from_rgba_unmultiplied(20, 20, 20, 110);
                if position.piece_at(sq).is_some() {
                    painter.circle_stroke(r.center(), size * 0.45, Stroke::new(size * 0.07, mark));
                } else {
                    painter.circle_filled(r.center(), size * 0.15, mark);
                }
            }
        }
        if let Some(m) = self.hint.as_ref().and_then(|h| h.best) {
            let from = square_rect(area, m.from, view.flipped).center();
            let to = square_rect(area, m.to, view.flipped).center();
            painter.arrow(from, to - from, Stroke::new(size * 0.09, Color32::from_rgb(230, 90, 0)));
        }
        if let Some(sq) = clicked { self.click(sq); }
    }

    fn extra_ui(&mut self, ui: &mut Ui, view: &View, perf: Perf) {
        let lang = view.lang;
        ui.horizontal_wrapped(|ui| {
            let edit = ui.add(egui::TextEdit::singleline(&mut self.typed).hint_text("Nf3, e2e4").desired_width(130.0));
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button(t(lang, Key::Play)).clicked() || enter) && view.interactive {
                match self.game.position().parse_move(self.typed.trim()) {
                    Some(m) => { self.play(m); self.typed.clear(); }
                    None => self.message = Message::BadMove,
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            // l'analisi è un extra: spenta sui PC datati
            if !perf.old_pc {
                let free = view.interactive && self.thinker.is_none();
                if ui.add_enabled(free, egui::Button::new(t(lang, Key::BestMove))).clicked() {
                    self.hint = None;
                    self.think(ui.ctx(), 1, perf, Purpose::Analyse);
                }
            }
            if ui.button("FEN / PGN").clicked() { self.show_io = !self.show_io; }
        });
        if let Some(h) = &self.hint {
            let white = if self.turn() == Side::White { h.score } else { -h.score };
            let eval = if white.abs() > MATE - 1000 {
                tf(lang, Key::MateIn, &[&((MATE - white.abs() + 1) / 2)])
            } else {
                format!("{:+.2}", white as f32 / 100.0)
            };
            let mut p = *self.game.position();
            let line: Vec<String> = h.pv.iter().map(|&m| { let s = p.san(m); p = p.make_move(m); s }).collect();
            ui.label(tf(lang, Key::Evaluation, &[&eval, &line.join(" ")]));
        }
    }

    fn windows(&mut self, ctx: &egui::Context, view: &View) -> Option<Side> {
        let lang = view.lang;
        if let Some((from, to)) = self.promotion {
            let color = self.game.position().side_to_move();
            let (fill, line) = if color == Color::White { view.theme.white } else { view.theme.black };
            let mut choice = None;
            let mut cancel = false;
            egui::Window::new(t(lang, Key::Promotion)).id(egui::Id::new("promozione")).collapsible(false).resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        for kind in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::click());
                            ui.painter().rect_filled(r, 6.0, if resp.hovered() { view.theme.dark } else { view.theme.light });
                            pieces::draw(ui.painter(), r, kind, fill, line);
                            if resp.clicked() { choice = Some(kind); }
                        }
                    });
                    cancel = ui.button(t(lang, Key::Cancel)).clicked();
                });
            if let Some(kind) = choice {
                self.play(Move { from, to, promotion: Some(kind) });
            } else if cancel {
                self.promotion = None;
            }
        }
        let mut open = self.show_io;
        if open {
            egui::Window::new("FEN / PGN").open(&mut open).default_width(440.0).show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(t(lang, Key::ExportFen)).clicked() { self.io_text = self.game.position().to_fen(); }
                    if ui.button(t(lang, Key::ExportPgn)).clicked() { self.io_text = self.game.to_pgn(); }
                    if ui.button(t(lang, Key::ImportFen)).clicked() { self.load(Game::from_fen(self.io_text.trim())); }
                    if ui.button(t(lang, Key::ImportPgn)).clicked() { self.load(Game::from_pgn(&self.io_text)); }
                    if ui.button(t(lang, Key::Copy)).clicked() { ui.ctx().copy_text(self.io_text.clone()); }
                });
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut self.io_text).desired_rows(9).desired_width(f32::INFINITY));
                });
                ui.horizontal(|ui| {
                    ui.label(t(lang, Key::File));
                    ui.add(egui::TextEdit::singleline(&mut self.io_path).hint_text("partita.pgn"));
                    let path = if self.io_path.is_empty() { "partita.pgn".to_string() } else { self.io_path.clone() };
                    if ui.button(t(lang, Key::Save)).clicked() {
                        self.message = match std::fs::write(&path, &self.io_text) {
                            Ok(()) => Message::Saved(path.clone()),
                            Err(e) => Message::File(e.to_string()),
                        };
                    }
                    if ui.button(t(lang, Key::Open)).clicked() {
                        match std::fs::read_to_string(&path) {
                            Ok(t) => self.io_text = t,
                            Err(e) => self.message = Message::File(e.to_string()),
                        }
                    }
                });
                ui.label(self.message.text(lang).unwrap_or_default());
            });
        }
        self.show_io = open;
        self.imported.take()
    }
}
