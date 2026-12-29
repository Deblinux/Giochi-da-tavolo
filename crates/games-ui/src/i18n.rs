//! Traduzioni dell'interfaccia (IT, EN, FR, DE, ES), senza dipendenze.
//! Ogni chiave ha cinque testi: se ne manca uno il programma non compila.
//! I segnaposto `{0}`, `{1}`... possono cambiare posto da una lingua all'altra.
use crate::game::Side;
use std::fmt::Display;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    It,
    En,
    Fr,
    De,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::It, Lang::En, Lang::Fr, Lang::De, Lang::Es];

    /// Nome della lingua nella lingua stessa.
    pub fn name(self) -> &'static str {
        match self {
            Lang::It => "Italiano",
            Lang::En => "English",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::It => "it",
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Es => "es",
        }
    }

    /// `de_DE.UTF-8` → tedesco; locale sconosciuto o vuoto → italiano.
    pub fn from_locale(locale: &str) -> Lang {
        let code = locale.get(..2).unwrap_or("").to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == code).unwrap_or_default()
    }

    /// Lingua del sistema secondo le variabili d'ambiente standard.
    pub fn from_env() -> Lang {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()))
            .map_or_else(Lang::default, |v| Lang::from_locale(&v))
    }
}

macro_rules! keys {
    ($($key:ident: $it:literal, $en:literal, $fr:literal, $de:literal, $es:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Key { $($key),* }

        impl Key {
            #[cfg(test)]
            pub const ALL: &'static [Key] = &[$(Key::$key),*];

            fn row(self) -> [&'static str; 5] {
                match self { $(Key::$key => [$it, $en, $fr, $de, $es]),* }
            }
        }
    };
}

keys! {
    // shell
    AppTitle: "Giochi da tavolo", "Board games", "Jeux de société", "Brettspiele", "Juegos de mesa";
    Subtitle: "Suite locale in Rust", "Local suite in Rust", "Suite locale en Rust", "Lokale Sammlung in Rust", "Colección local en Rust";
    Language: "Lingua", "Language", "Langue", "Sprache", "Idioma";
    Light: "Chiaro", "Light", "Clair", "Hell", "Claro";
    Dark: "Scuro", "Dark", "Sombre", "Dunkel", "Oscuro";
    Dashboard: "Dashboard", "Dashboard", "Accueil", "Übersicht", "Inicio";
    About: "About", "About", "À propos", "Über", "Acerca de";
    GamesHeader: "GIOCHI DA TAVOLO", "BOARD GAMES", "JEUX DE SOCIÉTÉ", "BRETTSPIELE", "JUEGOS DE MESA";
    Info: "INFO", "INFO", "INFOS", "INFO", "INFO";
    LocalOnly: "100% locale, nessuna rete.", "100% local, no network.", "100 % local, sans réseau.", "100 % lokal, kein Netzwerk.", "100 % local, sin red.";
    EcoOld: "Modalità eco: PC datato", "Eco mode: old PC", "Mode éco : PC ancien", "Sparmodus: alter PC", "Modo eco: PC antiguo";
    EcoEvent: "Modalità eco: ridisegno su evento", "Eco mode: redraw on events", "Mode éco : affichage à la demande", "Sparmodus: Neuzeichnen bei Bedarf", "Modo eco: redibujo por eventos";
    Status: "STATO", "STATUS", "ÉTAT", "STATUS", "ESTADO";
    Thinking: "Il computer sta pensando…", "The computer is thinking…", "L’ordinateur réfléchit…", "Der Computer denkt nach…", "El ordenador está pensando…";
    OnePlayer: "1 giocatore", "1 player", "1 joueur", "1 Spieler", "1 jugador";
    TwoPlayers: "2 giocatori", "2 players", "2 joueurs", "2 Spieler", "2 jugadores";
    White: "Bianco", "White", "Blanc", "Weiß", "Blancas";
    Black: "Nero", "Black", "Noir", "Schwarz", "Negras";
    ToMoveWhite: "Muove il Bianco", "White to move", "Aux Blancs de jouer", "Weiß ist am Zug", "Juegan las blancas";
    ToMoveBlack: "Muove il Nero", "Black to move", "Aux Noirs de jouer", "Schwarz ist am Zug", "Juegan las negras";
    WinsWhite: "Vince il Bianco", "White wins", "Les Blancs gagnent", "Weiß gewinnt", "Ganan las blancas";
    WinsBlack: "Vince il Nero", "Black wins", "Les Noirs gagnent", "Schwarz gewinnt", "Ganan las negras";
    Draw: "Patta", "Draw", "Partie nulle", "Unentschieden", "Tablas";
    Easy: "Facile", "Easy", "Facile", "Leicht", "Fácil";
    Medium: "Medio", "Medium", "Moyen", "Mittel", "Medio";
    Hard: "Difficile", "Hard", "Difficile", "Schwer", "Difícil";
    NewGame: "Nuova partita", "New game", "Nouvelle partie", "Neues Spiel", "Nueva partida";
    Undo: "Annulla", "Undo", "Annuler", "Zurück", "Deshacer";
    Redo: "Ripeti", "Redo", "Rétablir", "Wiederholen", "Rehacer";
    Flip: "Capovolgi", "Flip board", "Retourner", "Brett drehen", "Girar tablero";
    Blindfold: "Alla cieca", "Blindfold", "À l’aveugle", "Blind", "A ciegas";
    AiPerf: "Prestazioni IA", "AI performance", "Performances de l’IA", "KI-Leistung", "Rendimiento de la IA";
    OneThread: "thread: 1 (fisso)", "threads: 1 (fixed)", "threads : 1 (fixe)", "Threads: 1 (fest)", "hilos: 1 (fijo)";
    Threads: "thread", "threads", "threads", "Threads", "hilos";
    Seconds: "s max", "max s", "s max.", "max. s", "s máx.";
    Nodes: "mila nodi (0 = liberi)", "thousand nodes (0 = unlimited)", "milliers de nœuds (0 = illimité)", "Tsd. Knoten (0 = unbegrenzt)", "miles de nodos (0 = sin límite)";
    Match: "PARTITA", "GAME", "PARTIE", "PARTIE", "PARTIDA";
    Plies: "Semimosse: {0} di {1}", "Plies: {0} of {1}", "Demi-coups : {0} sur {1}", "Halbzüge: {0} von {1}", "Jugadas: {0} de {1}";
    ForceAi: "Fai muovere il computer", "Let the computer move", "Faire jouer l’ordinateur", "Computer ziehen lassen", "Que mueva el ordenador";
    HowTo: "Come si gioca", "How to play", "Règles du jeu", "Spielregeln", "Cómo se juega";
    Theme: "Tema", "Theme", "Thème", "Design", "Tema";
    ThemeClassic: "Classico", "Classic", "Classique", "Klassisch", "Clásico";
    ThemeWood: "Legno", "Wood", "Bois", "Holz", "Madera";
    ThemeContrast: "Alto contrasto", "High contrast", "Contraste élevé", "Hoher Kontrast", "Alto contraste";
    History: "Storico", "History", "Historique", "Verlauf", "Historial";
    // dashboard e About
    Resume: "Riprendi: {0}", "Resume: {0}", "Reprendre : {0}", "Weiter: {0}", "Continuar: {0}";
    ProfileOld: "Profilo: --pc-datato", "Profile: --pc-datato", "Profil : --pc-datato", "Profil: --pc-datato", "Perfil: --pc-datato";
    ProfileStd: "Profilo: standard", "Profile: standard", "Profil : standard", "Profil: Standard", "Perfil: estándar";
    Budget: "Limiti IA: {0} s · {1}k nodi", "AI limits: {0} s · {1}k nodes", "Limites IA : {0} s · {1}k nœuds", "KI-Limits: {0} s · {1}k Knoten", "Límites IA: {0} s · {1}k nodos";
    GamesCount: "Giochi: {0}", "Games: {0}", "Jeux : {0}", "Spiele: {0}", "Juegos: {0}";
    Search: "Cerca un gioco...", "Search a game...", "Chercher un jeu...", "Spiel suchen...", "Buscar un juego...";
    LastPlayed: "ultimo", "last", "récent", "zuletzt", "último";
    Play: "Gioca", "Play", "Jouer", "Spielen", "Jugar";
    Back: "← Indietro", "← Back", "← Retour", "← Zurück", "← Volver";
    Credits: "Creato da Andrea Linux tramite intelligenza artificiale", "Created by Andrea Linux using artificial intelligence", "Créé par Andrea Linux à l’aide de l’intelligence artificielle", "Erstellt von Andrea Linux mithilfe künstlicher Intelligenz", "Creado por Andrea Linux mediante inteligencia artificial";
    Website: "Sito:", "Website:", "Site :", "Webseite:", "Sitio web:";
    CopyLink: "Copia indirizzo", "Copy address", "Copier l’adresse", "Adresse kopieren", "Copiar dirección";
    Package: "Pacchetto: {0}", "Package: {0}", "Paquet : {0}", "Paket: {0}", "Paquete: {0}";
    ActiveGames: "Giochi attivi: {0}", "Available games: {0}", "Jeux disponibles : {0}", "Verfügbare Spiele: {0}", "Juegos disponibles: {0}";
    Target: "Debian locale · X11 + OpenGL 2.1 · zero dipendenze/API esterne", "Local Debian · X11 + OpenGL 2.1 · no external dependencies/APIs", "Debian en local · X11 + OpenGL 2.1 · aucune dépendance ni API externe", "Lokales Debian · X11 + OpenGL 2.1 · keine externen Abhängigkeiten/APIs", "Debian local · X11 + OpenGL 2.1 · sin dependencias ni API externas";
    UciOn: "Motore UCI: abilitato ({0})", "UCI engine: enabled ({0})", "Moteur UCI : activé ({0})", "UCI-Engine: aktiviert ({0})", "Motor UCI: activado ({0})";
    UciOff: "Motore UCI: disattivato (solo motori locali)", "UCI engine: disabled (local engines only)", "Moteur UCI : désactivé (moteurs locaux seuls)", "UCI-Engine: deaktiviert (nur lokale Engines)", "Motor UCI: desactivado (solo motores locales)";
    LastGame: "Ultimo gioco: {0}", "Last game: {0}", "Dernier jeu : {0}", "Letztes Spiel: {0}", "Último juego: {0}";
    NoGame: "nessuno", "none", "aucun", "keines", "ninguno";
    CopyDiag: "Copia diagnostica", "Copy diagnostics", "Copier le diagnostic", "Diagnose kopieren", "Copiar diagnóstico";
    // parole dello storico
    HistPass: "passa", "pass", "passe", "passt", "pasa";
    HistSwap: "scambio", "swap", "échange", "Tausch", "cambio";
    HistSetup: "schieramento", "setup", "déploiement", "Aufstellung", "despliegue";
    HistWins: "vince", "wins", "gagne", "siegt", "gana";
    HistLoses: "perde", "loses", "perd", "verliert", "pierde";
    HistTie: "pari", "tie", "égalité", "gleich", "empate";
    PrefixWhite: "B", "W", "B", "W", "B";
    PrefixBlack: "N", "B", "N", "S", "N";
    // scacchi
    Imported: "Importazione riuscita", "Import successful", "Importation réussie", "Import erfolgreich", "Importación correcta";
    Check: "Scacco!", "Check!", "Échec !", "Schach!", "¡Jaque!";
    MateWhite: "Scacco matto: vince il Bianco", "Checkmate: White wins", "Échec et mat : les Blancs gagnent", "Schachmatt: Weiß gewinnt", "Jaque mate: ganan las blancas";
    MateBlack: "Scacco matto: vince il Nero", "Checkmate: Black wins", "Échec et mat : les Noirs gagnent", "Schachmatt: Schwarz gewinnt", "Jaque mate: ganan las negras";
    Stalemate: "Patta per stallo", "Draw by stalemate", "Nulle par pat", "Remis durch Patt", "Tablas por ahogado";
    Repetition: "Patta per triplice ripetizione", "Draw by threefold repetition", "Nulle par triple répétition", "Remis durch dreifache Stellungswiederholung", "Tablas por triple repetición";
    FiftyRule: "Patta per la regola delle 50 mosse", "Draw by the fifty-move rule", "Nulle par la règle des 50 coups", "Remis nach der 50-Züge-Regel", "Tablas por la regla de los 50 movimientos";
    Material: "Patta per materiale insufficiente", "Draw by insufficient material", "Nulle par matériel insuffisant", "Remis wegen ungenügenden Materials", "Tablas por material insuficiente";
    Engine: "Motore:", "Engine:", "Moteur :", "Engine:", "Motor:";
    EngineLocal: "Locale (Rust)", "Local (Rust)", "Local (Rust)", "Lokal (Rust)", "Local (Rust)";
    SfFailed: "Stockfish non funziona ({0}): uso il motore locale", "Stockfish is not working ({0}): using the local engine", "Stockfish ne fonctionne pas ({0}) : moteur local utilisé", "Stockfish funktioniert nicht ({0}): lokale Engine wird benutzt", "Stockfish no funciona ({0}): se usa el motor local";
    SfMissing: "Stockfish non trovato: uso il motore locale", "Stockfish not found: using the local engine", "Stockfish introuvable : moteur local utilisé", "Stockfish nicht gefunden: lokale Engine wird benutzt", "Stockfish no encontrado: se usa el motor local";
    SfReady: "Stockfish pronto: {0}", "Stockfish ready: {0}", "Stockfish prêt : {0}", "Stockfish bereit: {0}", "Stockfish listo: {0}";
    PathHint: "percorso (automatico)", "path (automatic)", "chemin (automatique)", "Pfad (automatisch)", "ruta (automática)";
    Recheck: "Ricontrolla", "Check again", "Revérifier", "Erneut prüfen", "Comprobar";
    BadMove: "Mossa non valida (usa K Q R B N)", "Invalid move (use K Q R B N)", "Coup non valide (utilisez K Q R B N)", "Ungültiger Zug (K Q R B N benutzen)", "Jugada no válida (usa K Q R B N)";
    BestMove: "Mossa migliore", "Best move", "Meilleur coup", "Bester Zug", "Mejor jugada";
    MateIn: "matto in {0}", "mate in {0}", "mat en {0}", "Matt in {0}", "mate en {0}";
    Evaluation: "Valutazione {0}\nLinea: {1}", "Evaluation {0}\nLine: {1}", "Évaluation {0}\nVariante : {1}", "Bewertung {0}\nVariante: {1}", "Evaluación {0}\nLínea: {1}";
    Promotion: "Promozione", "Promotion", "Promotion", "Umwandlung", "Coronación";
    Cancel: "Annulla", "Cancel", "Annuler", "Abbrechen", "Cancelar";
    ExportFen: "Esporta FEN", "Export FEN", "Exporter FEN", "FEN exportieren", "Exportar FEN";
    ExportPgn: "Esporta PGN", "Export PGN", "Exporter PGN", "PGN exportieren", "Exportar PGN";
    ImportFen: "Importa FEN", "Import FEN", "Importer FEN", "FEN importieren", "Importar FEN";
    ImportPgn: "Importa PGN", "Import PGN", "Importer PGN", "PGN importieren", "Importar PGN";
    Copy: "Copia", "Copy", "Copier", "Kopieren", "Copiar";
    File: "File:", "File:", "Fichier :", "Datei:", "Archivo:";
    Save: "Salva", "Save", "Enregistrer", "Speichern", "Guardar";
    Open: "Apri", "Open", "Ouvrir", "Öffnen", "Abrir";
    Saved: "Salvato in {0}", "Saved to {0}", "Enregistré dans {0}", "Gespeichert in {0}", "Guardado en {0}";
    FileError: "Errore del file: {0}", "File error: {0}", "Erreur de fichier : {0}", "Dateifehler: {0}", "Error de archivo: {0}";
    FenError: "FEN non valida ({0})", "Invalid FEN ({0})", "FEN non valide ({0})", "Ungültige FEN ({0})", "FEN no válida ({0})";
    PgnError: "PGN: mossa non valida {0}", "PGN: invalid move {0}", "PGN : coup non valide {0}", "PGN: ungültiger Zug {0}", "PGN: jugada no válida {0}";
    UciError: "errore del motore: {0}", "engine error: {0}", "erreur du moteur : {0}", "Engine-Fehler: {0}", "error del motor: {0}";
    // altri giochi
    ForcedCapture: "Presa obbligatoria", "Capture is mandatory", "Prise obligatoire", "Schlagzwang", "Captura obligatoria";
    FortyRule: "Patta per la regola delle 40 mosse", "Draw by the forty-move rule", "Nulle par la règle des 40 coups", "Remis nach der 40-Züge-Regel", "Tablas por la regla de los 40 movimientos";
    DrawAt: "Pareggio {0}-{0}", "Draw {0}-{0}", "Égalité {0}-{0}", "Unentschieden {0}:{0}", "Empate {0}-{0}";
    CountBlackWhite: "Nero {0} · Bianco {1}", "Black {0} · White {1}", "Noirs {0} · Blancs {1}", "Schwarz {0} · Weiß {1}", "Negras {0} · Blancas {1}";
    PassesWhite: "Il Bianco non ha mosse e passa", "White has no move and passes", "Les Blancs ne peuvent pas jouer et passent", "Weiß kann nicht ziehen und setzt aus", "Las blancas no pueden mover y pasan";
    PassesBlack: "Il Nero non ha mosse e passa", "Black has no move and passes", "Les Noirs ne peuvent pas jouer et passent", "Schwarz kann nicht ziehen und setzt aus", "Las negras no pueden mover y pasan";
    FullGrid: "Patta: griglia piena", "Draw: the grid is full", "Nulle : grille pleine", "Remis: Raster voll", "Tablas: rejilla llena";
    FullBoard: "Patta: tavoliere pieno", "Draw: the board is full", "Nulle : plateau plein", "Remis: Brett voll", "Tablas: tablero lleno";
    EvenScore: "Patta: punteggio pari", "Draw: equal score", "Nulle : scores égaux", "Remis: Punktgleichheit", "Empate a puntos";
    Score: "Punteggio: Bianco {0} – Nero {1}", "Score: White {0} – Black {1}", "Score : Blancs {0} – Noirs {1}", "Punkte: Weiß {0} – Schwarz {1}", "Puntos: Blancas {0} – Negras {1}";
    KingEscaped: "Vince il Bianco: il re è fuggito", "White wins: the king escaped", "Les Blancs gagnent : le roi s’est échappé", "Weiß gewinnt: Der König ist entkommen", "Ganan las blancas: el rey escapó";
    KingTaken: "Vince il Nero: re catturato", "Black wins: the king is captured", "Les Noirs gagnent : roi capturé", "Schwarz gewinnt: König geschlagen", "Ganan las negras: rey capturado";
    Quiet100: "Patta: 100 semimosse senza catture", "Draw: 100 plies without capture", "Nulle : 100 demi-coups sans prise", "Remis: 100 Halbzüge ohne Schlagen", "Tablas: 100 jugadas sin capturas";
    ChooseTarget: "Scegli la destinazione", "Choose the destination", "Choisissez la destination", "Wähle das Zielfeld", "Elige el destino";
    TablutCount: "Bianchi {0} (Re) – Neri {1}", "White {0} (King) – Black {1}", "Blancs {0} (Roi) – Noirs {1}", "Weiß {0} (König) – Schwarz {1}", "Blancas {0} (Rey) – Negras {1}";
    NoQuarto: "Patta: nessuna quadriglia", "Draw: no four in a row", "Nulle : aucun alignement", "Remis: keine Viererreihe", "Tablas: ningún cuarteto";
    PlacePiece: "Posa il pezzo ricevuto", "Place the piece you received", "Posez la pièce reçue", "Setze die erhaltene Figur", "Coloca la pieza recibida";
    GivePiece: "Scegli il pezzo da dare", "Choose the piece to give", "Choisissez la pièce à donner", "Wähle die Figur für den Gegner", "Elige la pieza para el rival";
    PlacedPieces: "Pezzi posati: {0}", "Pieces placed: {0}", "Pièces posées : {0}", "Gesetzte Figuren: {0}", "Piezas colocadas: {0}";
    InHandTraits: "In mano: {0}, {1}, {2}, {3}", "In hand: {0}, {1}, {2}, {3}", "En main : {0}, {1}, {2}, {3}", "In der Hand: {0}, {1}, {2}, {3}", "En la mano: {0}, {1}, {2}, {3}";
    InHand: "In mano", "In hand", "En main", "In der Hand", "En la mano";
    TraitLight: "chiaro", "light", "claire", "hell", "clara";
    TraitDark: "scuro", "dark", "foncée", "dunkel", "oscura";
    TraitRound: "tondo", "round", "ronde", "rund", "redonda";
    TraitSquare: "quadrato", "square", "carrée", "eckig", "cuadrada";
    TraitBig: "grande", "large", "grande", "groß", "grande";
    TraitSmall: "piccolo", "small", "petite", "klein", "pequeña";
    TraitSolid: "senza punto", "without dot", "sans point", "ohne Punkt", "sin punto";
    TraitDot: "con punto", "with dot", "avec point", "mit Punkt", "con punto";
    FiftyNoMill: "Patta: 50 mosse senza mulini", "Draw: 50 moves without a mill", "Nulle : 50 coups sans moulin", "Remis: 50 Züge ohne Mühle", "Tablas: 50 jugadas sin molino";
    Mill: "Mulino! Togli una pedina avversaria", "Mill! Remove an opposing piece", "Moulin ! Retirez un pion adverse", "Mühle! Entferne einen gegnerischen Stein", "¡Molino! Retira una ficha rival";
    MorrisHand: "In mano: Bianco {0} · Nero {1}", "In hand: White {0} · Black {1}", "En main : Blancs {0} · Noirs {1}", "In der Hand: Weiß {0} · Schwarz {1}", "En la mano: Blancas {0} · Negras {1}";
    Flying: "Volo: salta in qualsiasi punto libero", "Flying: jump to any free point", "Vol : sautez sur tout point libre", "Springen: auf jeden freien Punkt", "Vuelo: salta a cualquier punto libre";
    MorrisBoard: "Pedine: Bianco {0} · Nero {1}", "Pieces: White {0} · Black {1}", "Pions : Blancs {0} · Noirs {1}", "Steine: Weiß {0} · Schwarz {1}", "Fichas: Blancas {0} · Negras {1}";
    Quiet200: "Patta: 200 semimosse tranquille", "Draw: 200 quiet plies", "Nulle : 200 demi-coups sans progrès", "Remis: 200 ruhige Halbzüge", "Tablas: 200 jugadas sin avance";
    StepOrJump: "Scegli destinazione o salto", "Choose a step or a jump", "Choisissez un pas ou un saut", "Wähle Schritt oder Sprung", "Elige un paso o un salto";
    InGoal: "Nel triangolo obiettivo: Bianco {0}/10 · Nero {1}/10", "In the goal triangle: White {0}/10 · Black {1}/10", "Dans le triangle visé : Blancs {0}/10 · Noirs {1}/10", "Im Zieldreieck: Weiß {0}/10 · Schwarz {1}/10", "En el triángulo meta: Blancas {0}/10 · Negras {1}/10";
    QuadSelected: "Quadrante {0} selezionato: ruota", "Quadrant {0} selected: rotate", "Quadrant {0} choisi : tournez", "Quadrant {0} gewählt: drehen", "Cuadrante {0} elegido: gira";
    ChooseFree: "Scegli una casella libera", "Choose a free square", "Choisissez une case libre", "Wähle ein freies Feld", "Elige una casilla libre";
    Rotate: "Ruota {0}", "Rotate {0}", "Tourner {0}", "Drehen {0}", "Girar {0}";
    EvenStores: "Patta: parità nei magazzini", "Draw: the stores are level", "Nulle : greniers à égalité", "Remis: Gleichstand in den Speichern", "Empate en los almacenes";
    ExtraTurn: "Turno extra: ultimo seme nel magazzino", "Extra turn: last seed in your store", "Tour bonus : dernière graine au grenier", "Extrazug: letzte Bohne im Speicher", "Turno extra: última semilla en el almacén";
    Stores: "Magazzini: Bianco {0} · Nero {1}", "Stores: White {0} · Black {1}", "Greniers : Blancs {0} · Noirs {1}", "Speicher: Weiß {0} · Schwarz {1}", "Almacenes: Blancas {0} · Negras {1}";
    OwareScore: "Sud (Bianco): {0} · Nord (Nero): {1}", "South (White): {0} · North (Black): {1}", "Sud (Blancs) : {0} · Nord (Noirs) : {1}", "Süd (Weiß): {0} · Nord (Schwarz): {1}", "Sur (blancas): {0} · Norte (negras): {1}";
    PentePairs: "Coppie catturate — N: {0} / B: {1}", "Captured pairs — B: {0} / W: {1}", "Paires capturées — N : {0} / B : {1}", "Geschlagene Paare — S: {0} / W: {1}", "Parejas capturadas — N: {0} / B: {1}";
    AbaloneSelected: "Selezionata ({0},{1}): scegli una direzione", "Selected ({0},{1}): choose a direction", "Choisie ({0},{1}) : choisissez une direction", "Gewählt ({0},{1}): Richtung wählen", "Elegida ({0},{1}): escoge una dirección";
    PushedOut: "Spinte fuori — N: {0} / B: {1}", "Pushed off — B: {0} / W: {1}", "Billes éjectées — N : {0} / B : {1}", "Hinausgeschoben — S: {0} / W: {1}", "Expulsadas — N: {0} / B: {1}";
    // Backgammon
    NoDiceMove: "Nessuna mossa con i dadi attuali: premi Passa turno", "No move with these dice: press Pass turn", "Aucun coup avec ces dés : passez le tour", "Kein Zug mit diesen Würfeln: Zug aussetzen", "Sin jugada con estos dados: pasa el turno";
    ChooseArrival: "Scegli punto di arrivo o uscita", "Choose a target point or bear off", "Choisissez la flèche d’arrivée ou la sortie", "Wähle Zielpunkt oder Auswürfeln", "Elige la casilla de llegada o la salida";
    Dice: "Dadi: {0}", "Dice: {0}", "Dés : {0}", "Würfel: {0}", "Dados: {0}";
    BarOff: "Barra: B {0} / N {1} · Fuori: B {2} / N {3}", "Bar: W {0} / B {1} · Off: W {2} / B {3}", "Barre : B {0} / N {1} · Sortis : B {2} / N {3}", "Bar: W {0} / S {1} · Raus: W {2} / S {3}", "Barra: B {0} / N {1} · Fuera: B {2} / N {3}";
    PassTurn: "Passa turno", "Pass turn", "Passer le tour", "Zug aussetzen", "Pasar turno";
    BearOff: "Porta fuori", "Bear off", "Sortir le pion", "Auswürfeln", "Sacar ficha";
    // Go
    GoResult: "{0}: Nero {1}, Bianco {2}", "{0}: Black {1}, White {2}", "{0} : Noirs {1}, Blancs {2}", "{0}: Schwarz {1}, Weiß {2}", "{0}: Negras {1}, Blancas {2}";
    PassedWhite: "Il Bianco ha passato", "White passed", "Les Blancs ont passé", "Weiß hat gepasst", "Las blancas han pasado";
    PassedBlack: "Il Nero ha passato", "Black passed", "Les Noirs ont passé", "Schwarz hat gepasst", "Las negras han pasado";
    GoArea: "Area: Nero {0} · Bianco {1} + {2}", "Area: Black {0} · White {1} + {2}", "Aire : Noirs {0} · Blancs {1} + {2}", "Gebiet: Schwarz {0} · Weiß {1} + {2}", "Área: Negras {0} · Blancas {1} + {2}";
    GoCaptures: "Catture: Nero {0} · Bianco {1}", "Captures: Black {0} · White {1}", "Prises : Noirs {0} · Blancs {1}", "Gefangene: Schwarz {0} · Weiß {1}", "Capturas: Negras {0} · Blancas {1}";
    Pass: "Passa", "Pass", "Passer", "Passen", "Pasar";
    // Hex
    CanSwap: "Il Bianco può usare lo scambio", "White may use the swap rule", "Les Blancs peuvent échanger", "Weiß darf tauschen", "Las blancas pueden cambiar";
    HexSides: "Nero: alto ↔ basso · Bianco: sinistra ↔ destra", "Black: top ↔ bottom · White: left ↔ right", "Noirs : haut ↔ bas · Blancs : gauche ↔ droite", "Schwarz: oben ↔ unten · Weiß: links ↔ rechts", "Negras: arriba ↔ abajo · Blancas: izquierda ↔ derecha";
    Swap: "Scambio", "Swap", "Échanger", "Tauschen", "Cambiar";
    // Blokus Duo
    NoMoreWhite: "Il Bianco non può più posare pezzi", "White cannot place any more pieces", "Les Blancs ne peuvent plus poser", "Weiß kann nichts mehr legen", "Las blancas ya no pueden colocar";
    NoMoreBlack: "Il Nero non può più posare pezzi", "Black cannot place any more pieces", "Les Noirs ne peuvent plus poser", "Schwarz kann nichts mehr legen", "Las negras ya no pueden colocar";
    SquaresLeft: "Caselle rimaste: Bianco {0} · Nero {1}", "Squares left: White {0} · Black {1}", "Cases restantes : Blancs {0} · Noirs {1}", "Restfelder: Weiß {0} · Schwarz {1}", "Casillas restantes: Blancas {0} · Negras {1}";
    RotateKey: "Ruota (R)", "Rotate (R)", "Tourner (R)", "Drehen (R)", "Girar (R)";
    MirrorKey: "Specchia (F)", "Mirror (F)", "Retourner (F)", "Spiegeln (F)", "Voltear (F)";
    // Stratego
    DeploysWhite: "Il Bianco schiera i pezzi", "White is setting up", "Les Blancs se déploient", "Weiß stellt auf", "Las blancas despliegan";
    DeploysBlack: "Il Nero schiera i pezzi", "Black is setting up", "Les Noirs se déploient", "Schwarz stellt auf", "Las negras despliegan";
    Combat: "Combattimento: {0}", "Battle: {0}", "Combat : {0}", "Kampf: {0}", "Combate: {0}";
    ShowWhite: "Sono il Bianco: mostra i miei pezzi", "I am White: show my pieces", "Je suis les Blancs : voir mes pièces", "Ich bin Weiß: meine Figuren zeigen", "Soy las blancas: ver mis piezas";
    ShowBlack: "Sono il Nero: mostra i miei pezzi", "I am Black: show my pieces", "Je suis les Noirs : voir mes pièces", "Ich bin Schwarz: meine Figuren zeigen", "Soy las negras: ver mis piezas";
    SwapTwo: "Clic su due pezzi per scambiarli.", "Click two pieces to swap them.", "Cliquez sur deux pièces pour les échanger.", "Zwei Figuren anklicken, um sie zu tauschen.", "Haz clic en dos piezas para intercambiarlas.";
    PresetFort: "Fortezza", "Fortress", "Forteresse", "Festung", "Fortaleza";
    PresetAssault: "Assalto", "Assault", "Assaut", "Angriff", "Asalto";
    PresetBalanced: "Equilibrato", "Balanced", "Équilibré", "Ausgewogen", "Equilibrado";
    ConfirmSetup: "Conferma schieramento", "Confirm setup", "Valider le déploiement", "Aufstellung bestätigen", "Confirmar despliegue";
}

/// Testo di `key`; un eventuale testo vuoto ricade sull'inglese e poi sull'italiano.
pub fn t(lang: Lang, key: Key) -> &'static str {
    let row = key.row();
    [row[lang as usize], row[Lang::En as usize]].into_iter().find(|s| !s.is_empty()).unwrap_or(row[0])
}

/// Come `t`, con i segnaposto sostituiti (in un solo passaggio).
pub fn tf(lang: Lang, key: Key, args: &[&dyn Display]) -> String {
    let mut parts = t(lang, key).split('{');
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        match part.split_once('}').and_then(|(n, rest)| Some((args.get(n.parse::<usize>().ok()?)?, rest))) {
            Some((arg, rest)) => out += &format!("{arg}{rest}"),
            None => {
                out.push('{');
                out += part;
            }
        }
    }
    out
}

fn by_side(side: Side, white: Key, black: Key) -> Key {
    if side == Side::White { white } else { black }
}

pub fn side_name(lang: Lang, side: Side) -> &'static str { t(lang, by_side(side, Key::White, Key::Black)) }
pub fn to_move(lang: Lang, side: Side) -> &'static str { t(lang, by_side(side, Key::ToMoveWhite, Key::ToMoveBlack)) }
pub fn wins(lang: Lang, side: Side) -> String { t(lang, by_side(side, Key::WinsWhite, Key::WinsBlack)).into() }

/// Voce dello storico: traduce le parole scritte dai motori di gioco. Con `colors`
/// traduce anche la sigla iniziale del colore ("B"/"N").
pub fn history_entry(lang: Lang, entry: &str, colors: bool) -> String {
    // Mancala scrive sigla e numero attaccati (B3, N2)
    for (letter, key) in [('B', Key::PrefixWhite), ('N', Key::PrefixBlack)] {
        if let Some(n) = entry.strip_prefix(letter).filter(|n| colors && n.parse::<u8>().is_ok()) {
            return format!("{}{n}", t(lang, key));
        }
    }
    let words: Vec<&str> = entry
        .split(' ')
        .enumerate()
        .map(|(i, word)| {
            let key = match word {
                "B" if colors && i == 0 => Key::PrefixWhite,
                "N" if colors && i == 0 => Key::PrefixBlack,
                "passa" => Key::HistPass,
                "scambio" => Key::HistSwap,
                "schieramento" => Key::HistSetup,
                "vince" => Key::HistWins,
                "perde" => Key::HistLoses,
                "pari" => Key::HistTie,
                _ => return word,
            };
            t(lang, key)
        })
        .collect();
    words.join(" ")
}

/// Traduce i messaggi d'errore (in italiano) degli scacchi e del motore UCI.
pub fn chess_error(lang: Lang, message: &str) -> String {
    if lang == Lang::It {
        return message.into();
    }
    // il dettaglio di una FEN errata resta nella forma originale solo se è un dato
    if let Some(detail) = message.strip_prefix("FEN: ") {
        let quoted = detail.split_once('\'').map_or("FEN", |(_, rest)| rest.trim_end_matches('\''));
        tf(lang, Key::FenError, &[&quoted])
    } else if let Some(token) = message.strip_prefix("PGN: mossa non valida ") {
        tf(lang, Key::PgnError, &[&token])
    } else {
        // dettaglio tecnico: l'eventuale parte dopo i due punti viene dal sistema
        let detail = message.split_once(": ").map_or("UCI", |(_, d)| d);
        tf(lang, Key::UciError, &[&detail])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ogni_chiave_ha_cinque_testi_con_gli_stessi_segnaposto() {
        for &key in Key::ALL {
            let holes = |s: &str| (0..4).map(|i| s.contains(&format!("{{{i}}}"))).collect::<Vec<_>>();
            for lang in Lang::ALL {
                let text = key.row()[lang as usize];
                assert!(!text.is_empty(), "{key:?} {lang:?}");
                assert_eq!(holes(text), holes(key.row()[0]), "{key:?} {lang:?}");
            }
        }
    }

    #[test]
    fn locale_segnaposto_e_storico() {
        assert_eq!(Lang::from_locale("de_DE.UTF-8"), Lang::De);
        assert_eq!(Lang::from_locale("C"), Lang::It);
        assert_eq!(Lang::from_locale(""), Lang::It);
        assert_eq!(tf(Lang::En, Key::Plies, &[&1, &2]), "Plies: 1 of 2");
        assert_eq!(history_entry(Lang::En, "B passa", true), "W pass");
        assert_eq!(history_entry(Lang::De, "N 5->3 (2)", true), "S 5->3 (2)");
        assert_eq!(history_entry(Lang::En, "Bc4", false), "Bc4");
    }
}
