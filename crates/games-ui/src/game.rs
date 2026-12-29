//! Contratto tra la shell e i giochi. Per aggiungerne uno: implementare
//! `BoardGame` e aggiungere una voce a `GAMES`.
use crate::i18n::{side_name, t, Key, Lang};
use crate::i18n_games::GameId;
use crate::theme::Theme;
use eframe::egui::{self, Ui};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side { White, Black }

impl Side {
    pub fn name(self, lang: Lang) -> &'static str { side_name(lang, self) }
}

pub const LEVELS: [Key; 3] = [Key::Easy, Key::Medium, Key::Hard];

pub fn level_name(lang: Lang, level: usize) -> &'static str { t(lang, LEVELS[level.min(2)]) }

/// Scelta del motore per gli scacchi (conservata dalla shell tra una partita e l'altra).
#[derive(Clone, PartialEq, Default, Debug)]
pub struct EngineSettings {
    pub stockfish: bool,
    /// vuoto = ricerca automatica
    pub path: String,
}

/// Risorse concesse ai motori.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Perf {
    pub threads: usize,
    pub seconds: f32,
    /// migliaia di nodi, 0 = liberi
    pub kilo_nodes: u64,
    /// profilo --pc-datato: i valori sopra diventano tetti e gli extra sono spenti
    pub old_pc: bool,
}

impl Perf {
    pub fn new(old_pc: bool) -> Perf {
        if old_pc {
            Perf { threads: 1, seconds: 2.0, kilo_nodes: 300, old_pc }
        } else {
            Perf { threads: 1, seconds: 6.0, kilo_nodes: 0, old_pc }
        }
    }
}

/// Opzioni di visualizzazione passate al disegno della scacchiera.
pub struct View<'a> {
    pub lang: Lang,
    pub theme: &'a Theme,
    pub flipped: bool,
    pub blindfold: bool,
    /// vero se il giocatore può muovere ora
    pub interactive: bool,
    /// lato del giocatore contro il computer; `None` in due giocatori
    pub viewer: Option<Side>,
}

pub trait BoardGame {
    fn turn(&self) -> Side;
    /// Esito, se la partita è finita.
    fn outcome(&self, lang: Lang) -> Option<String>;
    /// Avviso breve (scacco, presa obbligatoria...).
    fn notice(&self, lang: Lang) -> Option<String>;
    fn history(&self) -> &[String];
    fn start_side(&self) -> Side { Side::White }
    /// Chi apre per regolamento (decide le colonne dello storico).
    fn first_mover(&self) -> Side { Side::White }
    /// Riceve la scelta del motore (chiamata a ogni fotogramma, deve costare poco).
    fn configure(&mut self, _engine: &EngineSettings) {}
    /// Selettore del motore, per i giochi che ne hanno più di uno.
    fn engine_ui(&mut self, _ui: &mut Ui, _engine: &mut EngineSettings, _lang: Lang) {}
    /// falso se un lato può fare più semimosse di fila (storico senza intestazioni).
    fn alternating(&self) -> bool { true }
    fn first_number(&self) -> usize { 1 }
    fn cursor(&self) -> usize;
    /// Va alla semimossa indicata, annullando ricerche e selezioni.
    fn goto(&mut self, ply: usize);
    fn reset(&mut self);
    fn thinking(&self) -> bool;
    fn cancel(&mut self);
    fn start_ai(&mut self, ctx: &egui::Context, level: usize, perf: Perf);
    /// Raccoglie il risultato del motore, se pronto.
    fn poll(&mut self);
    fn board_ui(&mut self, ui: &mut Ui, view: &View);
    /// Controlli specifici nel pannello PARTITA.
    fn extra_ui(&mut self, _ui: &mut Ui, _view: &View, _perf: Perf) {}
    /// Finestre a comparsa. Restituisce il lato da assegnare al giocatore dopo un'importazione.
    fn windows(&mut self, _ctx: &egui::Context, _view: &View) -> Option<Side> { None }
}

/// Comandi della shell che il gioco supporta.
#[derive(Clone, Copy)]
pub struct Caps {
    pub blindfold: bool,
    pub flip: bool,
    pub threads: bool,
}

pub struct Entry {
    pub caps: Caps,
    /// testi nelle cinque lingue
    pub id: GameId,
    /// nome stabile, indipendente dalla lingua (icone e test)
    pub name: &'static str,
    pub create: fn() -> Box<dyn BoardGame>,
}

pub const GAMES: [Entry; 20] = [
    Entry {
        id: GameId::Chess,
        name: "Scacchi",
        caps: Caps { blindfold: true, flip: true, threads: true },
        create: || Box::<crate::chess::Chess>::default(),
    },
    Entry {
        id: GameId::Draughts,
        name: "Dama",
        caps: Caps { blindfold: true, flip: true, threads: false },
        create: || Box::<crate::draughts::Draughts>::default(),
    },
    Entry {
        id: GameId::Reversi,
        name: "Reversi",
        caps: Caps { blindfold: false, flip: true, threads: false },
        create: || Box::<crate::reversi::Reversi>::default(),
    },
    Entry {
        id: GameId::Connect4,
        name: "Forza 4",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::connect4::Connect4>::default(),
    },
    Entry {
        id: GameId::Gomoku,
        name: "Gomoku",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::gomoku::Gomoku>::default(),
    },
    Entry {
        id: GameId::Dots,
        name: "Puntini",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::dots::Dots>::default(),
    },
    Entry {
        id: GameId::Tablut,
        name: "Tablut",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::tablut::Tablut>::default(),
    },
    Entry {
        id: GameId::Quarto,
        name: "Quarto",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::quarto::Quarto>::default(),
    },
    Entry {
        id: GameId::Morris,
        name: "Mulino",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::morris::Morris>::default(),
    },
    Entry {
        id: GameId::Halma,
        name: "Halma",
        caps: Caps { blindfold: false, flip: true, threads: false },
        create: || Box::<crate::halma::Halma>::default(),
    },
    Entry {
        id: GameId::Pentago,
        name: "Pentago",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::pentago::Pentago>::default(),
    },
    Entry {
        id: GameId::Mancala,
        name: "Mancala",
        caps: Caps { blindfold: true, flip: true, threads: false },
        create: || Box::<crate::mancala::Mancala>::default(),
    },
    Entry {
        id: GameId::Backgammon,
        name: "Backgammon",
        caps: Caps { blindfold: false, flip: true, threads: false },
        create: || Box::<crate::backgammon::Backgammon>::default(),
    },
    Entry {
        id: GameId::Oware,
        name: "Oware",
        caps: Caps { blindfold: false, flip: true, threads: true },
        create: || Box::<crate::oware::Oware>::default(),
    },
    Entry {
        id: GameId::Pente,
        name: "Pente",
        caps: Caps { blindfold: false, flip: false, threads: true },
        create: || Box::<crate::pente::Pente>::default(),
    },
    Entry {
        id: GameId::Abalone,
        name: "Abalone",
        caps: Caps { blindfold: false, flip: false, threads: true },
        create: || Box::<crate::abalone::Abalone>::default(),
    },
    Entry {
        id: GameId::Go,
        name: "Go",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::go::Go>::default(),
    },
    Entry {
        id: GameId::Hex,
        name: "Hex",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::hex::Hex>::default(),
    },
    Entry {
        id: GameId::BlokusDuo,
        name: "Blokus Duo",
        caps: Caps { blindfold: false, flip: false, threads: false },
        create: || Box::<crate::blokus_duo::BlokusDuo>::default(),
    },
    Entry {
        id: GameId::Stratego,
        name: "Stratego",
        caps: Caps { blindfold: false, flip: true, threads: false },
        create: || Box::<crate::stratego::Stratego>::default(),
    },
];

/// Rettangolo della casella `sq` (0 = a1) in una scacchiera 8×8.
pub fn square_rect(board: egui::Rect, sq: u8, flipped: bool) -> egui::Rect {
    let size = board.width() / 8.0;
    let (mut file, mut row) = ((sq % 8) as f32, (7 - sq / 8) as f32);
    if flipped {
        file = 7.0 - file;
        row = 7.0 - row;
    }
    egui::Rect::from_min_size(board.min + egui::vec2(file, row) * size, egui::Vec2::splat(size))
}

pub struct BoardStyle {
    /// Parità di (colonna + riga) delle case scure; `None` = tavoliere in tinta unita.
    pub dark_parity: Option<u8>,
    /// Numera le righe con 1 in alto.
    pub top_down: bool,
}

/// Disegna caselle e coordinate; restituisce area e casella (a schermo) cliccata.
pub fn board_base(ui: &mut Ui, view: &View, style: BoardStyle) -> (egui::Painter, egui::Rect, Option<u8>) {
    use egui::{vec2, Align2, FontId, Sense};
    let side = ui.available_width().min(ui.available_height()).max(160.0).floor();
    let (area, response) = ui.allocate_exact_size(egui::Vec2::splat(side), Sense::click());
    let painter = ui.painter_at(area);
    for sq in 0..64u8 {
        let r = square_rect(area, sq, view.flipped);
        let dark = style.dark_parity.is_none_or(|p| (sq / 8 + sq % 8) % 2 == p);
        painter.rect_filled(r, 0.0, if dark { view.theme.dark } else { view.theme.light });
        if style.dark_parity.is_none() {
            let grid = egui::Stroke::new(1.0_f32, egui::Color32::from_black_alpha(150));
            painter.rect_stroke(r, 0.0, grid, egui::StrokeKind::Inside);
        }
        let ink = if dark { view.theme.light } else { view.theme.dark };
        let font = FontId::proportional((r.width() * 0.17).max(9.0));
        let (left, bottom) = if view.flipped { (7, 7) } else { (0, 0) };
        if sq % 8 == left {
            painter.text(r.left_top() + vec2(2.0, 1.0), Align2::LEFT_TOP, if style.top_down { 8 - sq / 8 } else { sq / 8 + 1 }.to_string(), font.clone(), ink);
        }
        if sq / 8 == bottom {
            let file = ((b'a' + sq % 8) as char).to_string();
            painter.text(r.right_bottom() - vec2(2.0, 1.0), Align2::RIGHT_BOTTOM, file, font, ink);
        }
    }
    let clicked = response.clicked().then(|| response.interact_pointer_pos()).flatten()
        .and_then(|p| (0..64u8).find(|&sq| square_rect(area, sq, view.flipped).contains(p)))
        .filter(|_| view.interactive);
    (painter, area, clicked)
}
