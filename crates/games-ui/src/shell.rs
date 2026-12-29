//! Finestra unica: sidebar, card dei controlli, scacchiera e pannello PARTITA.
use crate::game::{level_name, BoardGame, EngineSettings, Perf, Side, View, GAMES, LEVELS};
use crate::home_about::{self, Page};
use crate::i18n::{history_entry, t, tf, to_move, Key as Text, Lang};
use crate::i18n_games::{meta, GameId};
use crate::prefs::Prefs;
use crate::style::{self, card_frame, ACCENT};
use crate::theme::THEMES;
use chess_ai::{clamp_threads, MAX_THREADS};
use eframe::egui::{self, vec2, Color32, Key, RichText, Sense, Ui};
use std::path::PathBuf;

const AUTO_COLLAPSE: f32 = 960.0;
const PANEL_WIDTH: f32 = 260.0;

/// Una card che occupa esattamente `rect`.
fn card_in(ui: &mut Ui, rect: egui::Rect, content: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let frame = card_frame(&child);
    let inner = rect.size() - frame.total_margin().sum();
    frame.show(&mut child, |ui| {
        ui.set_min_size(inner);
        ui.set_max_size(inner);
        content(ui);
    });
}

/// Partita lasciata in sospeso, con il modo in cui la si stava giocando.
struct Parked {
    game: Box<dyn BoardGame>,
    vs_ai: bool,
    human: Side,
    flipped: bool,
}

pub struct Shell {
    /// gioco attivo: l'unico il cui motore può calcolare
    game: Box<dyn BoardGame>,
    /// partite degli altri giochi, per posizione in `GAMES`
    parked: [Option<Parked>; GAMES.len()],
    active: usize,
    vs_ai: bool,
    human: Side,
    level: usize,
    flipped: bool,
    blindfold: bool,
    theme: usize,
    dark: bool,
    perf: Perf,
    engine: EngineSettings,
    /// scelta manuale della sidebar, valida finché la larghezza non cambia fascia
    sidebar: Option<bool>,
    narrow: bool,
    page: Page,
    prev_page: Page,
    filter: String,
    last_game: Option<usize>,
    pub lang: Lang,
    prefs: Prefs,
    /// `None` = non salvare (nei test o senza cartella utente)
    prefs_path: Option<PathBuf>,
    /// larghezza in eccesso dei pannelli laterali, misurata per i test
    #[cfg(test)]
    overflow: f32,
}

impl Shell {
    pub fn new(old_pc: bool) -> Self {
        Shell {
            game: (GAMES[0].create)(), parked: std::array::from_fn(|_| None), active: 0, vs_ai: true, human: Side::White, level: 1,
            flipped: false, blindfold: false, theme: 0, dark: false, perf: Perf::new(old_pc),
            engine: EngineSettings::default(),
            sidebar: None, narrow: false,
            page: Page::Home, prev_page: Page::Game,
            filter: String::new(), last_game: None, lang: Lang::default(),
            prefs: Prefs::default(), prefs_path: None,
            #[cfg(test)]
            overflow: 0.0,
        }
    }

    /// Carica le preferenze: ciò che è nel file prevale sulla lingua di sistema.
    pub fn load_prefs(&mut self, path: Option<PathBuf>, system_lang: Lang) {
        self.prefs = path.as_deref().map(Prefs::load).unwrap_or_default();
        self.prefs_path = path;
        self.lang = self.prefs.lang.unwrap_or(system_lang);
        self.dark = self.prefs.dark.unwrap_or(false);
    }

    pub fn dark(&self) -> bool { self.dark }

    fn save_prefs(&self) {
        if let Some(path) = &self.prefs_path {
            // cartella non scrivibile: la scelta vale comunque fino alla chiusura
            let _ = self.prefs.save(path);
        }
    }

    /// Ferma il motore e dimentica selezioni e pezzi scoperti, lasciando intatta la partita.
    fn suspend(&mut self) {
        self.game.cancel();
        let cursor = self.game.cursor();
        self.game.goto(cursor);
    }

    fn open_page(&mut self, next: Page) {
        if self.page == next { return; }
        if self.page == Page::Game && next != Page::Game {
            self.suspend();
        }
        if next == Page::About {
            self.prev_page = self.page;
        }
        self.page = next;
    }

    fn switch(&mut self, index: usize) {
        if index != self.active {
            self.suspend();
            let (game, vs_ai, human, flipped) = match self.parked[index].take() {
                Some(p) => (p.game, p.vs_ai, p.human, p.flipped),
                None => ((GAMES[index].create)(), self.vs_ai, self.human, self.vs_ai && self.human == Side::Black),
            };
            let old = Parked {
                game: std::mem::replace(&mut self.game, game),
                vs_ai: self.vs_ai,
                human: self.human,
                flipped: self.flipped,
            };
            self.parked[self.active] = Some(old);
            (self.vs_ai, self.human, self.flipped) = (vs_ai, human, flipped);
            self.active = index;
        }
        self.last_game = Some(self.active);
        self.page = Page::Game;
    }

    pub fn set_lang(&mut self, ctx: &egui::Context, lang: Lang) {
        self.lang = lang;
        self.prefs.lang = Some(lang);
        self.save_prefs();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(t(lang, Text::AppTitle).into()));
        ctx.request_repaint();
    }

    fn set_dark(&mut self, ctx: &egui::Context, dark: bool) {
        self.dark = dark;
        self.prefs.dark = Some(dark);
        self.save_prefs();
        style::apply(ctx, dark);
        ctx.request_repaint();
    }

    fn measure(&mut self, _ui: &Ui, _width: f32) {
        #[cfg(test)]
        {
            self.overflow = self.overflow.max(_ui.min_rect().width() - _width);
        }
    }

    fn outcome(&self) -> Option<String> { self.game.outcome(self.lang) }

    fn ai_turn(&self) -> bool { self.vs_ai && self.game.turn() != self.human }

    fn view(&self) -> View<'static> {
        View {
            lang: self.lang,
            theme: &THEMES[self.theme],
            flipped: self.flipped && GAMES[self.active].caps.flip,
            blindfold: self.blindfold && GAMES[self.active].caps.blindfold,
            interactive: !self.ai_turn() && self.outcome().is_none(),
            viewer: self.vs_ai.then_some(self.human),
        }
    }

    /// Indietro/avanti di un turno (contro l'IA si torna al turno umano).
    fn step(&mut self, forward: bool) {
        loop {
            let before = self.game.cursor();
            let target = if forward { before + 1 } else { before.saturating_sub(1) };
            self.game.goto(target);
            if self.game.cursor() == before || !self.ai_turn() { break; }
        }
    }

    fn drive(&mut self, ctx: &egui::Context) {
        self.game.configure(&self.engine);
        self.game.poll();
        // rivedendo la partita l'IA aspetta, per non cancellare il seguito
        if self.ai_turn() && !self.game.thinking() && self.game.cursor() == self.game.history().len()
            && self.outcome().is_none()
        {
            self.game.start_ai(ctx, self.level, self.perf);
        }
    }

    fn status(&self) -> String {
        if let Some(o) = self.outcome() { return o; }
        if self.game.thinking() { return t(self.lang, Text::Thinking).into(); }
        self.game.notice(self.lang).unwrap_or_else(|| to_move(self.lang, self.game.turn()).into())
    }

    fn sidebar_ui(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        ui.horizontal(|ui| {
            // logo: mini scacchiera
            let (r, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
            ui.painter().rect_filled(r, 8.0, ACCENT);
            for (x, y) in [(0.0, 0.0), (1.0, 1.0)] {
                let cell = egui::Rect::from_min_size(r.min + vec2(7.0 + x * 11.0, 7.0 + y * 11.0), vec2(11.0, 11.0));
                ui.painter().rect_filled(cell, 0.0, Color32::WHITE);
            }
            ui.vertical(|ui| {
                ui.label(RichText::new(t(lang, Text::AppTitle)).strong().size(16.0));
                ui.label(RichText::new(t(lang, Text::Subtitle)).small());
            });
        });
        ui.separator();
        let mut chosen = lang;
        ui.label(t(lang, Text::Language));
        egui::ComboBox::from_id_salt("lingua").width(ui.available_width() - 8.0).selected_text(chosen.name()).show_ui(ui, |ui| {
            for l in Lang::ALL { ui.selectable_value(&mut chosen, l, l.name()); }
        });
        if chosen != lang { self.set_lang(ui.ctx(), chosen); }
        ui.horizontal_wrapped(|ui| {
            let mut dark = self.dark;
            ui.selectable_value(&mut dark, false, t(lang, Text::Light));
            ui.selectable_value(&mut dark, true, t(lang, Text::Dark));
            if dark != self.dark { self.set_dark(ui.ctx(), dark); }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(self.page == Page::Home, t(lang, Text::Dashboard)).clicked() {
                self.open_page(Page::Home);
            }
            if ui.selectable_label(self.page == Page::About, t(lang, Text::About)).clicked() {
                self.open_page(Page::About);
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(t(lang, Text::GamesHeader)).small().strong());
        for (i, entry) in GAMES.iter().enumerate() {
            let selected = self.page == Page::Game && self.active == i;
            let button = egui::SelectableLabel::new(selected, RichText::new(meta(entry.id, lang).name).size(15.0));
            if ui.add_sized([ui.available_width(), 32.0], button).clicked() { self.switch(i); }
        }
        ui.add_space(8.0);
        card_frame(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(lang, Text::Info)).small().strong());
            ui.label(t(lang, Text::LocalOnly));
            ui.label(t(lang, if self.perf.old_pc { Text::EcoOld } else { Text::EcoEvent }));
        });
        card_frame(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(lang, Text::Status)).small().strong());
            ui.label(self.status());
        });
    }

    fn controls_ui(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let before = (self.vs_ai, self.human, self.level);
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.vs_ai, true, t(lang, Text::OnePlayer));
            ui.selectable_value(&mut self.vs_ai, false, t(lang, Text::TwoPlayers));
            if self.vs_ai {
                ui.separator();
                ui.selectable_value(&mut self.human, Side::White, t(lang, Text::White));
                ui.selectable_value(&mut self.human, Side::Black, t(lang, Text::Black));
                egui::ComboBox::from_id_salt("livello").selected_text(level_name(lang, self.level)).show_ui(ui, |ui| {
                    for i in 0..LEVELS.len() { ui.selectable_value(&mut self.level, i, level_name(lang, i)); }
                });
            }
            ui.separator();
            if ui.button(t(lang, Text::NewGame)).clicked() {
                self.game.reset();
                self.flipped = self.vs_ai && self.human == Side::Black;
            }
            if ui.button(t(lang, Text::Undo)).clicked() { self.step(false); }
            if ui.button(t(lang, Text::Redo)).clicked() { self.step(true); }
            if GAMES[self.active].caps.flip {
                ui.checkbox(&mut self.flipped, t(lang, Text::Flip));
            }
            if GAMES[self.active].caps.blindfold {
                ui.checkbox(&mut self.blindfold, t(lang, Text::Blindfold));
            }
        });
        if before != (self.vs_ai, self.human, self.level) {
            if before.1 != self.human { self.flipped = self.human == Side::Black; }
            self.game.cancel();
        }
    }

    fn performance_ui(&mut self, ui: &mut Ui) {
        let old = self.perf;
        let threads_used = GAMES[self.active].caps.threads;
        let lang = self.lang;
        egui::CollapsingHeader::new(t(lang, Text::AiPerf)).id_salt("prestazioni").default_open(cfg!(test)).show(ui, |ui| {
            let eco = self.perf.old_pc;
            let ceiling = Perf::new(eco);
            let p = &mut self.perf;
            // i controlli che il gioco attivo non usa non compaiono
            if threads_used {
                if eco {
                    ui.label(t(lang, Text::OneThread));
                } else {
                    ui.label(t(lang, Text::Threads));
                    ui.add(egui::Slider::new(&mut p.threads, 1..=clamp_threads(MAX_THREADS)));
                }
            }
            ui.label(t(lang, Text::Seconds));
            ui.add(egui::Slider::new(&mut p.seconds, 0.2..=ceiling.seconds));
            let range = if eco { 10..=ceiling.kilo_nodes } else { 0..=100_000 };
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::DragValue::new(&mut p.kilo_nodes).range(range).speed(10));
                ui.label(t(lang, Text::Nodes));
            });
        });
        if old != self.perf { self.game.cancel(); }
    }

    fn match_ui(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let lang = self.lang;
        ui.label(RichText::new(t(lang, Text::Match)).small().strong());
        let outcome = self.outcome();
        let over = outcome.is_some();
        let headline = outcome.unwrap_or_else(|| to_move(lang, self.game.turn()).into());
        ui.label(RichText::new(headline).strong().size(16.0));
        if let Some(n) = self.game.notice(lang) { ui.label(n); }
        if self.game.thinking() { ui.label(t(lang, Text::Thinking)); }
        let (cursor, len) = (self.game.cursor(), self.game.history().len());
        ui.label(tf(lang, Text::Plies, &[&cursor, &len]));
        if self.ai_turn() && cursor < len && !over && !self.game.thinking()
            && ui.button(t(lang, Text::ForceAi)).clicked()
        {
            self.game.start_ai(ui.ctx(), self.level, self.perf);
        }
        ui.separator();
        egui::CollapsingHeader::new(t(lang, Text::HowTo)).id_salt(("regole", self.active)).default_open(cfg!(test)).show(ui, |ui| {
            ui.label(meta(GAMES[self.active].id, lang).rules);
        });
        self.game.engine_ui(ui, &mut self.engine, lang);
        self.performance_ui(ui);
        egui::ComboBox::from_label(t(lang, Text::Theme)).selected_text(t(lang, THEMES[self.theme].name)).show_ui(ui, |ui| {
            for (i, theme) in THEMES.iter().enumerate() { ui.selectable_value(&mut self.theme, i, t(lang, theme.name)); }
        });
        let view = self.view();
        self.game.extra_ui(ui, &view, self.perf);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(t(lang, Text::History));
            for (label, target) in [("|<", 0), ("<", cursor.saturating_sub(1)), (">", cursor + 1), (">|", len)] {
                if ui.button(label).clicked() { self.game.goto(target); }
            }
        });
        let colors = matches!(
            GAMES[self.active].id,
            GameId::Mancala | GameId::Backgammon | GameId::Abalone | GameId::Pente | GameId::BlokusDuo
        );
        let offset = usize::from(self.game.start_side() != self.game.first_mover());
        let first = self.game.first_number();
        let mut jump = None;
        egui::ScrollArea::vertical().id_salt("storico").max_height(ui.available_height().max(120.0))
            .auto_shrink(false).stick_to_bottom(true)
            .show(ui, |ui| {
                let history = self.game.history();
                egui::Grid::new("mosse").num_columns(3).striped(true).show(ui, |ui| {
                    let first_mover = self.game.first_mover();
                    let other = if first_mover == Side::White { Side::Black } else { Side::White };
                    ui.label("");
                    if self.game.alternating() {
                        ui.small(first_mover.name(lang));
                        ui.small(other.name(lang));
                    }
                    ui.end_row();
                    for row in 0..(history.len() + offset).div_ceil(2) {
                        ui.label(format!("{}.", first + row));
                        for col in 0..2 {
                            match (row * 2 + col).checked_sub(offset).filter(|&i| i < history.len()) {
                                Some(i) => {
                                    let mut text = history_entry(lang, &history[i], colors);
                                    // le voci lunghe vanno su due righe per restare nel pannello
                                    if text.chars().count() > 12 {
                                        if let Some(at) = text.rfind(' ') { text.replace_range(at..=at, "\n"); }
                                    }
                                    if ui.selectable_label(cursor == i + 1, text).clicked() { jump = Some(i + 1); }
                                }
                                None => { ui.label(""); }
                            }
                        }
                        ui.end_row();
                    }
                });
            });
        if let Some(ply) = jump { self.game.goto(ply); }
        self.measure(ui, width);
    }

    /// Un fotogramma completo (separato da `update` per i test senza finestra).
    pub fn ui(&mut self, ctx: &egui::Context) {
        if self.page == Page::Game {
            self.drive(ctx);
            if !ctx.wants_keyboard_input() {
                let (left, right) = ctx.input(|i| (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight)));
                let cursor = self.game.cursor();
                if left { self.game.goto(cursor.saturating_sub(1)); }
                if right { self.game.goto(cursor + 1); }
            }
        }
        let narrow = ctx.screen_rect().width() < AUTO_COLLAPSE;
        if narrow != self.narrow {
            self.narrow = narrow;
            self.sidebar = None;
        }
        let show_sidebar = self.sidebar.unwrap_or(!narrow);
        if show_sidebar {
            let frame = egui::Frame::new().fill(ctx.style().visuals.window_fill).inner_margin(10);
            egui::SidePanel::left("sidebar").exact_width(230.0).resizable(false).frame(frame).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let width = ui.available_width();
                    self.sidebar_ui(ui);
                    self.measure(ui, width);
                });
            });
        }
        let outer = egui::Frame::new().fill(ctx.style().visuals.panel_fill).inner_margin(8);
        egui::CentralPanel::default().frame(outer).show(ctx, |ui| {
            match self.page {
                Page::Home => {
                    let mut open_idx = None;
                    let mut go_about = false;
                    card_frame(ui).show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        home_about::home_ui(
                            ui,
                            self.lang,
                            &mut self.filter,
                            self.active,
                            self.last_game,
                            self.perf,
                            &mut |idx| open_idx = Some(idx),
                            &mut || go_about = true,
                        );
                    });
                    if let Some(idx) = open_idx { self.switch(idx); }
                    if go_about { self.open_page(Page::About); }
                }
                Page::About => {
                    let mut back = false;
                    card_frame(ui).show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        home_about::about_ui(
                            ui,
                            self.lang,
                            self.perf,
                            &self.engine,
                            self.last_game,
                            &mut || back = true,
                        );
                    });
                    if back {
                        let target = if self.prev_page == Page::About { Page::Home } else { self.prev_page };
                        self.open_page(target);
                    }
                }
                Page::Game => {
                    let gap = egui::Margin { bottom: 8, ..Default::default() };
                    egui::TopBottomPanel::top("testata").frame(egui::Frame::new().outer_margin(gap)).show_separator_line(false)
                        .show_inside(ui, |ui| {
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if ui.button(if show_sidebar { "« Menu" } else { "» Menu" }).clicked() {
                                        self.sidebar = Some(!show_sidebar);
                                    }
                                    ui.label(RichText::new(meta(GAMES[self.active].id, self.lang).title).strong().size(18.0));
                                    ui.add(egui::Label::new(meta(GAMES[self.active].id, self.lang).hint).truncate());
                                });
                            });
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                self.controls_ui(ui);
                            });
                        });
                    // due colonne a misura esatta: scacchiera a sinistra, PARTITA a destra
                    let body = ui.available_rect_before_wrap();
                    let split = body.right() - PANEL_WIDTH;
                    let left = egui::Rect::from_min_max(body.min, egui::pos2(split - 8.0, body.bottom()));
                    let right = egui::Rect::from_min_max(egui::pos2(split, body.top()), body.max);
                    card_in(ui, left, |ui| {
                        let view = self.view();
                        // scacchiera centrata anche in verticale
                        let free = ui.available_height() - ui.available_width().min(ui.available_height());
                        ui.add_space((free / 2.0).floor());
                        ui.vertical_centered(|ui| self.game.board_ui(ui, &view));
                    });
                    card_in(ui, right, |ui| {
                        egui::ScrollArea::vertical().id_salt("pannello").auto_shrink(false).show(ui, |ui| self.match_ui(ui));
                    });
                }
            }
        });
        if self.page == Page::Game {
            let view = self.view();
            if let Some(side) = self.game.windows(ctx, &view) {
                self.human = side;
                self.flipped = self.vs_ai && side == Side::Black;
            }
        }
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.game.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn frame(shell: &mut Shell, ctx: &egui::Context, w: f32, h: f32) {
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(w, h)));
        let _ = ctx.run(egui::RawInput { screen_rect, ..Default::default() }, |ctx| shell.ui(ctx));
    }

    #[test]
    fn tutti_i_giochi_si_disegnano_alle_risoluzioni_previste() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        for i in 0..GAMES.len() {
            shell.switch(i);
            for (w, h) in [(780.0, 540.0), (1024.0, 700.0), (1280.0, 720.0)] {
                frame(&mut shell, &ctx, w, h);
            }
        }
    }

    #[test]
    fn cambio_gioco_ferma_il_motore() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(false);
        shell.switch(0); // l'app parte dalla Dashboard: il motore gira solo nella pagina di gioco
        shell.level = 2;
        // Scacchi -> Dama -> Reversi -> Forza 4 -> Gomoku -> ...
        for next in (1..GAMES.len()).chain([0, 8, 1]) {
            // il computer prende il lato che ha il tratto
            shell.human = if shell.game.turn() == Side::White { Side::Black } else { Side::White };
            frame(&mut shell, &ctx, 1024.0, 700.0);
            assert!(shell.game.thinking(), "{}", GAMES[shell.active].name);
            let start = Instant::now();
            shell.switch(next);
            assert!(start.elapsed() < Duration::from_secs(1));
            assert!(!shell.game.thinking());
        }
    }

    /// Attende che il computer abbia giocato la prima mossa.
    fn first_move(shell: &mut Shell, ctx: &egui::Context) {
        let start = Instant::now();
        while shell.game.history().is_empty() && start.elapsed() < Duration::from_secs(20) {
            frame(shell, ctx, 1024.0, 700.0);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(shell.game.history().len(), 1);
    }

    #[test]
    fn senza_stockfish_muove_il_motore_locale() {
        for path in ["/percorso/inesistente", "/bin/true"] {
            let ctx = egui::Context::default();
            let mut shell = Shell::new(true);
            shell.switch(0);
            shell.engine = EngineSettings { stockfish: true, path: path.into() };
            shell.human = Side::Black;
            first_move(&mut shell, &ctx);
        }
    }

    #[test]
    fn cambio_gioco_chiude_il_processo_uci() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("shell-uci-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (engine, pid) = (dir.join("engine"), dir.join("pid"));
        // risponde al protocollo ma non invia mai "bestmove"
        std::fs::write(&engine, format!(
            "#!/bin/sh\necho $$ > {}\nwhile read -r l; do case \"$l\" in uci) echo uciok;; isready) echo readyok;; quit) exit;; esac; done\n",
            pid.display())).unwrap();
        std::fs::set_permissions(&engine, std::fs::Permissions::from_mode(0o755)).unwrap();
        for next in 1..GAMES.len() {
            let _ = std::fs::remove_file(&pid);
            let ctx = egui::Context::default();
            let mut shell = Shell::new(false);
            shell.switch(0);
            shell.engine = EngineSettings { stockfish: true, path: engine.display().to_string() };
            shell.human = Side::Black;
            frame(&mut shell, &ctx, 1024.0, 700.0);
            let start = Instant::now();
            while std::fs::read_to_string(&pid).unwrap_or_default().trim().is_empty() {
                assert!(start.elapsed() < Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(5));
            }
            let child = format!("/proc/{}", std::fs::read_to_string(&pid).unwrap().trim());
            shell.switch(next);
            assert!(!std::path::Path::new(&child).exists(), "processo ancora presente");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tornando_indietro_lo_storico_resta_intero() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        shell.level = 0;
        for i in 0..GAMES.len() {
            shell.switch(i);
            let start = Instant::now();
            while shell.game.history().len() < 2 && start.elapsed() < Duration::from_secs(20) {
                shell.human = if shell.game.turn() == Side::White { Side::Black } else { Side::White };
                frame(&mut shell, &ctx, 1024.0, 700.0);
                std::thread::sleep(Duration::from_millis(2));
            }
            shell.game.cancel();
            let len = shell.game.history().len();
            assert!(len >= 2, "{}", GAMES[i].name);
            shell.game.goto(0);
            assert_eq!((shell.game.cursor(), shell.game.history().len()), (0, len), "{}", GAMES[i].name);
            shell.game.goto(len);
            assert_eq!(shell.game.cursor(), len, "{}", GAMES[i].name);
        }
    }

    #[test]
    fn partite_avviate_si_disegnano_a_tutte_le_risoluzioni() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        shell.level = 0;
        for name in ["Blokus Duo", "Stratego"] {
            let index = GAMES.iter().position(|g| g.name == name).unwrap();
            shell.switch(index);
            shell.vs_ai = true;
            let start = Instant::now();
            while shell.game.history().len() < 4 && start.elapsed() < Duration::from_secs(20) {
                shell.human = if shell.game.turn() == Side::White { Side::Black } else { Side::White };
                frame(&mut shell, &ctx, 1024.0, 700.0);
                std::thread::sleep(Duration::from_millis(2));
            }
            shell.game.cancel();
            assert!(shell.game.history().len() >= 4, "{name}");
            // due giocatori (pezzi coperti), poi contro il computer a tavoliere capovolto
            for (vs_ai, flipped) in [(false, false), (true, true)] {
                shell.vs_ai = vs_ai;
                shell.flipped = flipped;
                for (w, h) in [(780.0, 540.0), (1024.0, 700.0), (1280.0, 720.0), (1920.0, 1080.0)] {
                    frame(&mut shell, &ctx, w, h);
                }
                shell.game.cancel();
            }
        }
    }

    #[test]
    fn il_lato_visibile_segue_la_modalita() {
        let mut shell = Shell::new(true);
        shell.human = Side::Black;
        assert_eq!(shell.view().viewer, Some(Side::Black));
        shell.vs_ai = false;
        assert_eq!(shell.view().viewer, None);
    }

    #[test]
    fn il_cambio_lingua_aggiorna_testi_e_chiede_il_ridisegno() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        for (lang, expected) in Lang::ALL.into_iter().zip([
            "Muove il Bianco", "White to move", "Aux Blancs de jouer", "Weiß ist am Zug", "Juegan las blancas",
        ]) {
            shell.set_lang(&ctx, lang);
            assert!(ctx.has_requested_repaint());
            assert_eq!(shell.status(), expected);
            assert_eq!(shell.view().lang, lang);
        }
    }

    #[test]
    fn ogni_gioco_in_ogni_lingua_sta_nei_pannelli() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        shell.level = 0;
        for index in 0..GAMES.len() {
            shell.switch(index);
            shell.vs_ai = true;
            // qualche mossa, per avere uno storico da impaginare
            let start = Instant::now();
            while shell.game.history().len() < 4 && start.elapsed() < Duration::from_secs(20) {
                shell.human = if shell.game.turn() == Side::White { Side::Black } else { Side::White };
                frame(&mut shell, &ctx, 1024.0, 700.0);
                std::thread::sleep(Duration::from_millis(2));
            }
            shell.game.cancel();
            for lang in Lang::ALL {
                shell.set_lang(&ctx, lang);
                for vs_ai in [true, false] {
                    shell.vs_ai = vs_ai;
                    for (w, h, sidebar) in [(780.0, 540.0, true), (1280.0, 720.0, true)] {
                        // il primo fotogramma assesta la disposizione, il secondo si misura
                        shell.sidebar = Some(sidebar);
                        frame(&mut shell, &ctx, w, h);
                        shell.game.cancel();
                        shell.sidebar = Some(sidebar);
                        shell.overflow = 0.0;
                        frame(&mut shell, &ctx, w, h);
                        shell.game.cancel();
                        assert!(shell.overflow <= 0.5, "{} {lang:?} vs_ai={vs_ai} {w}: +{}", GAMES[index].name, shell.overflow);
                    }
                }
            }
        }
    }

    #[test]
    fn dashboard_e_about_in_tutte_le_lingue() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        for lang in Lang::ALL {
            shell.set_lang(&ctx, lang);
            for page in [Page::Home, Page::About] {
                shell.open_page(page);
                for (w, h) in [(780.0, 540.0), (1920.0, 1080.0)] {
                    shell.sidebar = Some(true);
                    shell.overflow = 0.0;
                    frame(&mut shell, &ctx, w, h);
                    assert!(shell.overflow <= 0.5, "{page:?} {lang:?}: +{}", shell.overflow);
                }
            }
        }
    }

    /// Fa giocare al computer almeno `plies` semimosse nel gioco attivo.
    fn play_plies(shell: &mut Shell, ctx: &egui::Context, plies: usize) {
        let start = Instant::now();
        while shell.game.history().len() < plies && start.elapsed() < Duration::from_secs(20) {
            shell.human = if shell.game.turn() == Side::White { Side::Black } else { Side::White };
            frame(shell, ctx, 1024.0, 700.0);
            std::thread::sleep(Duration::from_millis(2));
        }
        shell.game.cancel();
        assert!(shell.game.history().len() >= plies, "{}", GAMES[shell.active].name);
    }

    #[test]
    fn cambiando_gioco_le_partite_restano() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        shell.level = 0;
        let mut saved = Vec::new();
        for i in 0..GAMES.len() {
            shell.switch(i);
            play_plies(&mut shell, &ctx, 2);
            shell.game.goto(1); // anche il punto di rilettura va conservato
            saved.push((shell.game.history().to_vec(), shell.human));
        }
        for (i, (history, human)) in saved.iter().enumerate() {
            shell.switch(i);
            let name = GAMES[i].name;
            assert_eq!((shell.game.history(), shell.game.cursor()), (history.as_slice(), 1), "{name}");
            assert_eq!(shell.human, *human, "{name}");
            assert!(!shell.game.thinking(), "{name}");
        }
        // "Nuova partita" azzera solo il gioco attivo
        shell.game.reset();
        assert!(shell.game.history().is_empty());
        shell.switch(0);
        assert_eq!(shell.game.history(), saved[0].0.as_slice());
    }

    #[test]
    fn ogni_gioco_ricorda_lato_e_modalita() {
        let mut shell = Shell::new(true);
        shell.switch(0);
        (shell.vs_ai, shell.human, shell.flipped) = (true, Side::White, false);
        shell.switch(1);
        (shell.vs_ai, shell.human, shell.flipped) = (false, Side::Black, true);
        shell.switch(0);
        assert_eq!((shell.vs_ai, shell.human, shell.flipped), (true, Side::White, false));
        shell.switch(1);
        assert_eq!((shell.vs_ai, shell.human, shell.flipped), (false, Side::Black, true));
    }

    #[test]
    fn tema_e_lingua_si_salvano_e_il_file_prevale_sul_sistema() {
        let dir = std::env::temp_dir().join(format!("shell-prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("config.txt");
        let ctx = egui::Context::default();

        let mut shell = Shell::new(true);
        shell.load_prefs(Some(path.clone()), Lang::Fr);
        assert_eq!((shell.lang, shell.dark()), (Lang::Fr, false));
        assert!(!path.exists(), "l'avvio non scrive nulla");
        // scegliere il tema non fissa la lingua di sistema
        shell.set_dark(&ctx, true);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "theme=dark\n");
        shell.set_lang(&ctx, Lang::En);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "theme=dark\nlang=en\n");

        let mut again = Shell::new(true);
        again.load_prefs(Some(path.clone()), Lang::De);
        assert_eq!((again.lang, again.dark()), (Lang::En, true));

        // percorso non scrivibile: la scelta vale comunque
        let mut blocked = Shell::new(true);
        blocked.load_prefs(Some(path.join("config.txt")), Lang::Es);
        blocked.set_lang(&ctx, Lang::De);
        assert_eq!(blocked.lang, Lang::De);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn contro_il_computer_annulla_torna_al_turno_umano() {
        let ctx = egui::Context::default();
        let mut shell = Shell::new(true);
        shell.switch(1);
        // due mosse automatiche: il computer gioca un lato dopo l'altro
        for human in [Side::Black, Side::White] {
            shell.human = human;
            let target = shell.game.history().len() + 1;
            let start = Instant::now();
            while shell.game.history().len() < target && start.elapsed() < Duration::from_secs(10) {
                frame(&mut shell, &ctx, 1024.0, 700.0);
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        assert_eq!(shell.game.history().len(), 2);
        shell.step(false);
        assert_eq!(shell.game.cursor(), 0);
    }
}
