//! Testi dei giochi, legati a un identificativo stabile: aggiungendo un gioco
//! il compilatore obbliga a scriverli in tutte le lingue.
use crate::i18n::Lang;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameId {
    Chess,
    Draughts,
    Reversi,
    Connect4,
    Gomoku,
    Dots,
    Tablut,
    Quarto,
    Morris,
    Halma,
    Pentago,
    Mancala,
    Backgammon,
    Oware,
    Pente,
    Abalone,
    Go,
    Hex,
    BlokusDuo,
    Stratego,
}

pub struct Meta {
    /// nome breve per la sidebar
    pub name: &'static str,
    pub title: &'static str,
    pub hint: &'static str,
    pub rules: &'static str,
}

const fn m(name: &'static str, title: &'static str, hint: &'static str, rules: &'static str) -> Meta {
    Meta { name, title, hint, rules }
}

pub fn meta(id: GameId, lang: Lang) -> Meta {
    match id {
        GameId::Chess => match lang {
            Lang::It => m("Scacchi", "Scacchi", "Clic sul pezzo e poi sulla casella. Le frecce della tastiera rivedono le mosse.", "Dai scacco matto al re avversario. Valgono arrocco, presa en passant e promozione. Patta per stallo, ripetizione, 50 mosse o materiale insufficiente."),
            Lang::En => m("Chess", "Chess", "Click a piece, then a square. Arrow keys replay the moves.", "Checkmate the opposing king. Castling, en passant and promotion apply. Draw by stalemate, repetition, the 50-move rule or insufficient material."),
            Lang::Fr => m("Échecs", "Échecs", "Cliquez sur la pièce puis sur la case. Les flèches revoient les coups.", "Matez le roi adverse. Roque, prise en passant et promotion s’appliquent. Nulle par pat, répétition, 50 coups ou matériel insuffisant."),
            Lang::De => m("Schach", "Schach", "Figur anklicken, dann das Feld. Pfeiltasten blättern durch die Züge.", "Setze den gegnerischen König matt. Rochade, en passant und Umwandlung gelten. Remis durch Patt, Wiederholung, 50-Züge-Regel oder ungenügendes Material."),
            Lang::Es => m("Ajedrez", "Ajedrez", "Haz clic en la pieza y luego en la casilla. Las flechas repasan las jugadas.", "Da mate al rey rival. Valen el enroque, la captura al paso y la coronación. Tablas por ahogado, repetición, 50 movimientos o material insuficiente."),
        },
        GameId::Draughts => match lang {
            Lang::It => m("Dama", "Dama italiana", "Presa obbligatoria. La pedina muove in avanti e non prende la dama.", "Muovi in diagonale sulle case scure. La presa è obbligatoria; arrivando in fondo la pedina diventa dama. Perde chi non può muovere."),
            Lang::En => m("Draughts", "Italian draughts", "Capture is mandatory. A man moves forward and cannot take a king.", "Move diagonally on the dark squares. Capturing is mandatory; a man reaching the far row becomes a king. A player who cannot move loses."),
            Lang::Fr => m("Dames", "Dames italiennes", "Prise obligatoire. Le pion avance et ne prend pas la dame.", "Déplacez-vous en diagonale sur les cases foncées. La prise est obligatoire ; au dernier rang le pion devient dame. Qui ne peut plus jouer perd."),
            Lang::De => m("Dame", "Italienische Dame", "Schlagzwang. Steine ziehen vorwärts und schlagen keine Dame.", "Ziehe diagonal auf den dunklen Feldern. Es besteht Schlagzwang; auf der letzten Reihe wird der Stein zur Dame. Wer nicht ziehen kann, verliert."),
            Lang::Es => m("Damas", "Damas italianas", "Captura obligatoria. El peón avanza y no captura a la dama.", "Mueve en diagonal por las casillas oscuras. Capturar es obligatorio; al llegar al fondo el peón se corona. Pierde quien no puede mover."),
        },
        GameId::Reversi => match lang {
            Lang::It => m("Reversi", "Reversi / Othello", "Chiudi le pedine avversarie tra due tue. Inizia il Nero.", "Chiudi le pedine avversarie tra due tue per ribaltarle. Chi non può muovere passa. Vince chi ha più pedine alla fine."),
            Lang::En => m("Reversi", "Reversi / Othello", "Trap opposing discs between two of yours. Black starts.", "Trap opposing discs between two of yours to flip them. A player with no move passes. The most discs at the end wins."),
            Lang::Fr => m("Reversi", "Reversi / Othello", "Encadrez les pions adverses entre deux des vôtres. Les Noirs commencent.", "Encadrez les pions adverses entre deux des vôtres pour les retourner. Sans coup possible, on passe. Le plus de pions à la fin l’emporte."),
            Lang::De => m("Reversi", "Reversi / Othello", "Schließe gegnerische Steine zwischen zwei eigenen ein. Schwarz beginnt.", "Schließe gegnerische Steine zwischen zwei eigenen ein, um sie umzudrehen. Wer nicht ziehen kann, setzt aus. Am Ende gewinnt, wer mehr Steine hat."),
            Lang::Es => m("Reversi", "Reversi / Othello", "Encierra fichas rivales entre dos tuyas. Empiezan las negras.", "Encierra fichas rivales entre dos tuyas para voltearlas. Quien no puede mover pasa. Gana quien tenga más fichas al final."),
        },
        GameId::Connect4 => match lang {
            Lang::It => m("Forza 4", "Forza 4", "Clic su una colonna per far cadere la pedina.", "A turno fate cadere una pedina in una colonna. Vince chi ne allinea quattro in orizzontale, verticale o diagonale. Griglia piena senza quattro: patta."),
            Lang::En => m("Connect Four", "Connect Four", "Click a column to drop your disc.", "Take turns dropping a disc into a column. Line up four horizontally, vertically or diagonally to win. A full grid without four is a draw."),
            Lang::Fr => m("Puissance 4", "Puissance 4", "Cliquez sur une colonne pour lâcher le jeton.", "À tour de rôle, lâchez un jeton dans une colonne. Alignez-en quatre pour gagner. Grille pleine sans alignement : nulle."),
            Lang::De => m("Vier gewinnt", "Vier gewinnt", "Spalte anklicken, um den Stein einzuwerfen.", "Werft abwechselnd einen Stein in eine Spalte. Wer vier in eine Reihe bringt (waagerecht, senkrecht, diagonal), gewinnt. Volles Raster: Remis."),
            Lang::Es => m("4 en raya", "Cuatro en raya", "Haz clic en una columna para soltar la ficha.", "Por turnos, soltad una ficha en una columna. Gana quien alinee cuatro en horizontal, vertical o diagonal. Rejilla llena sin cuatro: tablas."),
        },
        GameId::Gomoku => match lang {
            Lang::It => m("Gomoku", "Gomoku", "Clic su un incrocio per posare una pedina.", "Tavoliere 15×15, inizia il Bianco. A turno si posa una pedina su un incrocio libero; vince chi ne allinea cinque. Tavoliere pieno: patta."),
            Lang::En => m("Gomoku", "Gomoku", "Click an intersection to place a stone.", "15×15 board, White starts. Take turns placing a stone on a free intersection; five in a row wins. A full board is a draw."),
            Lang::Fr => m("Gomoku", "Gomoku", "Cliquez sur une intersection pour poser un pion.", "Plateau 15×15, les Blancs commencent. Posez à tour de rôle sur une intersection libre ; cinq alignés gagnent. Plateau plein : nulle."),
            Lang::De => m("Gomoku", "Gomoku", "Kreuzungspunkt anklicken, um einen Stein zu setzen.", "15×15-Brett, Weiß beginnt. Setzt abwechselnd auf freie Kreuzungen; fünf in einer Reihe gewinnen. Volles Brett: Remis."),
            Lang::Es => m("Gomoku", "Gomoku", "Haz clic en un cruce para colocar una ficha.", "Tablero 15×15, empiezan las blancas. Colocad por turnos en un cruce libre; gana quien alinee cinco. Tablero lleno: tablas."),
        },
        GameId::Dots => match lang {
            Lang::It => m("Puntini", "Puntini", "Clic su un lato tra due punti per tracciarlo.", "Griglia 5×5 di punti. A turno si traccia un lato tra due punti vicini; chi chiude un riquadro ottiene un punto e ritira. Vince chi ha più riquadri."),
            Lang::En => m("Dots and Boxes", "Dots and Boxes", "Click between two dots to draw a line.", "5×5 dot grid. Take turns drawing a line between neighbouring dots; completing a box scores a point and earns another turn. Most boxes wins."),
            Lang::Fr => m("La pipopipette", "Points et carrés", "Cliquez entre deux points pour tracer un trait.", "Grille de 5×5 points. Tracez à tour de rôle un trait entre deux points voisins ; fermer un carré rapporte un point et fait rejouer. Le plus de carrés gagne."),
            Lang::De => m("Käsekästchen", "Käsekästchen", "Zwischen zwei Punkte klicken, um eine Linie zu ziehen.", "5×5 Punkte. Zieht abwechselnd eine Linie zwischen Nachbarpunkten; wer ein Kästchen schließt, erhält einen Punkt und ist erneut dran. Die meisten Kästchen gewinnen."),
            Lang::Es => m("Timbiriche", "Puntos y cajas", "Haz clic entre dos puntos para trazar la línea.", "Rejilla de 5×5 puntos. Por turnos se traza una línea entre puntos vecinos; cerrar una caja da un punto y turno extra. Gana quien tenga más cajas."),
        },
        GameId::Tablut => match lang {
            Lang::It => m("Tablut", "Tablut", "Clic sul tuo pezzo e poi sulla casella libera.", "Tavoliere 9×9: 8 Bianchi e il Re al centro contro 16 Neri. Si muove in linea retta. Si cattura stringendo un pezzo tra due nemici o contro il bordo. Il Bianco vince portando il Re al bordo; il Nero catturandolo."),
            Lang::En => m("Tablut", "Tablut", "Click your piece, then a free square.", "9×9 board: 8 White pieces and the King in the centre against 16 Black. Pieces move in straight lines. Capture by trapping a piece between two enemies or against the edge. White wins by bringing the King to the edge; Black by capturing him."),
            Lang::Fr => m("Tablut", "Tablut", "Cliquez sur votre pièce puis sur une case libre.", "Plateau 9×9 : 8 Blancs et le Roi au centre contre 16 Noirs. Déplacement en ligne droite. On capture en serrant une pièce entre deux ennemis ou contre le bord. Les Blancs gagnent si le Roi atteint le bord ; les Noirs s’ils le prennent."),
            Lang::De => m("Tablut", "Tablut", "Eigene Figur anklicken, dann ein freies Feld.", "9×9-Brett: 8 Weiße und der König in der Mitte gegen 16 Schwarze. Gezogen wird geradlinig. Geschlagen wird durch Einklemmen zwischen zwei Gegnern oder am Rand. Weiß gewinnt, wenn der König den Rand erreicht; Schwarz, wenn er geschlagen wird."),
            Lang::Es => m("Tablut", "Tablut", "Haz clic en tu pieza y luego en una casilla libre.", "Tablero 9×9: 8 blancas y el Rey en el centro contra 16 negras. Se mueve en línea recta. Se captura encerrando una pieza entre dos enemigas o contra el borde. Ganan las blancas si el Rey llega al borde; las negras si lo capturan."),
        },
        GameId::Quarto => match lang {
            Lang::It => m("Quarto", "Quarto", "Scegli un pezzo dal vassoio, poi posalo sulla griglia.", "Griglia 4×4 e 16 pezzi con 4 attributi. A turno si posa il pezzo ricevuto e si sceglie quello da dare all’avversario. Vince chi allinea 4 pezzi con un attributo in comune."),
            Lang::En => m("Quarto", "Quarto", "Choose a piece from the tray, then place it on the grid.", "4×4 grid and 16 pieces with 4 attributes. Place the piece you were given, then choose one for your opponent. Line up 4 pieces sharing an attribute to win."),
            Lang::Fr => m("Quarto", "Quarto", "Choisissez une pièce dans la réserve, puis posez-la sur la grille.", "Grille 4×4 et 16 pièces à 4 caractéristiques. Posez la pièce reçue puis choisissez celle de l’adversaire. Alignez 4 pièces ayant un point commun."),
            Lang::De => m("Quarto", "Quarto", "Figur aus dem Vorrat wählen, dann auf das Raster setzen.", "4×4-Raster und 16 Figuren mit 4 Merkmalen. Setze die erhaltene Figur und wähle die nächste für den Gegner. Vier in Reihe mit gemeinsamem Merkmal gewinnen."),
            Lang::Es => m("Quarto", "Quarto", "Elige una pieza de la bandeja y colócala en la rejilla.", "Rejilla 4×4 y 16 piezas con 4 atributos. Coloca la pieza recibida y elige la del rival. Gana quien alinee 4 piezas con un atributo común."),
        },
        GameId::Morris => match lang {
            Lang::It => m("Mulino", "Mulino", "Tre in fila per togliere una pedina avversaria.", "Piazzate 9 pedine a testa, poi muovete lungo le linee; con 3 pedine si salta ovunque. Ogni tris toglie una pedina avversaria. Perde chi resta con 2 pedine o non può muovere."),
            Lang::En => m("Morris", "Nine Men’s Morris", "Three in a row removes an opposing piece.", "Place 9 pieces each, then slide along the lines; with 3 pieces you may jump anywhere. Each mill removes an opposing piece. Down to 2 pieces, or unable to move, you lose."),
            Lang::Fr => m("Moulin", "Jeu du moulin", "Trois alignés permettent de retirer un pion adverse.", "Posez 9 pions chacun puis déplacez-les le long des lignes ; à 3 pions on saute partout. Chaque moulin retire un pion adverse. On perd à 2 pions ou bloqué."),
            Lang::De => m("Mühle", "Mühle", "Drei in einer Reihe: einen gegnerischen Stein entfernen.", "Setzt je 9 Steine, dann zieht entlang der Linien; mit 3 Steinen darf man springen. Jede Mühle entfernt einen gegnerischen Stein. Wer nur 2 hat oder nicht ziehen kann, verliert."),
            Lang::Es => m("Molino", "Juego del molino", "Tres en línea permiten retirar una ficha rival.", "Colocad 9 fichas cada uno y moved por las líneas; con 3 fichas se salta a cualquier punto. Cada molino retira una ficha rival. Pierde quien quede con 2 o no pueda mover."),
        },
        GameId::Halma => match lang {
            Lang::It => m("Halma", "Halma", "Clic sul pezzo e poi sulla casella o sul salto a catena.", "Tavoliere 8×8 con 10 pedine per lato negli angoli opposti. Un passo adiacente o una catena di salti. Vince chi riempie per primo il triangolo obiettivo (200 semimosse tranquille: patta)."),
            Lang::En => m("Halma", "Halma", "Click a piece, then a square or a chain of jumps.", "8×8 board with 10 pieces each in opposite corners. Step to an adjacent square or chain jumps. Fill the goal triangle first to win (200 quiet plies: draw)."),
            Lang::Fr => m("Halma", "Halma", "Cliquez sur un pion puis sur la case ou le saut en chaîne.", "Plateau 8×8, 10 pions chacun dans des coins opposés. Un pas ou une chaîne de sauts. Remplissez le premier le triangle visé (200 demi-coups sans progrès : nulle)."),
            Lang::De => m("Halma", "Halma", "Stein anklicken, dann Feld oder Sprungkette wählen.", "8×8-Brett mit je 10 Steinen in gegenüberliegenden Ecken. Ein Schritt oder eine Sprungkette. Wer zuerst das Zieldreieck füllt, gewinnt (200 ruhige Halbzüge: Remis)."),
            Lang::Es => m("Halma", "Halma", "Haz clic en una ficha y luego en la casilla o el salto en cadena.", "Tablero 8×8 con 10 fichas por bando en esquinas opuestas. Un paso o una cadena de saltos. Gana quien llene antes el triángulo meta (200 jugadas sin avance: tablas)."),
        },
        GameId::Pentago => match lang {
            Lang::It => m("Pentago", "Pentago", "Posa la pedina, scegli il quadrante (Q1–Q4) e ruotalo.", "Tavoliere 6×6 diviso in 4 quadranti 3×3. A turno posi una pedina e ruoti un quadrante di 90°. Vince chi allinea 5 pedine."),
            Lang::En => m("Pentago", "Pentago", "Place a marble, pick a quadrant (Q1–Q4) and rotate it.", "6×6 board split into four 3×3 quadrants. On each turn place a marble and rotate a quadrant by 90°. Five in a row wins."),
            Lang::Fr => m("Pentago", "Pentago", "Posez une bille, choisissez un quadrant (Q1–Q4) et tournez-le.", "Plateau 6×6 en quatre quadrants 3×3. À chaque tour, posez une bille et tournez un quadrant de 90°. Cinq alignées gagnent."),
            Lang::De => m("Pentago", "Pentago", "Kugel setzen, Quadrant (Q1–Q4) wählen und drehen.", "6×6-Brett aus vier 3×3-Quadranten. Pro Zug eine Kugel setzen und einen Quadranten um 90° drehen. Fünf in einer Reihe gewinnen."),
            Lang::Es => m("Pentago", "Pentago", "Coloca una canica, elige un cuadrante (Q1–Q4) y gíralo.", "Tablero 6×6 en cuatro cuadrantes 3×3. En cada turno colocas una canica y giras un cuadrante 90°. Gana quien alinee cinco."),
        },
        GameId::Mancala => match lang {
            Lang::It => m("Mancala", "Mancala (Kalah)", "Clic su una tua buca per seminare in senso antiorario.", "6 buche per lato con 4 semi. Semini in senso antiorario saltando il magazzino avversario; ultimo seme nel tuo magazzino: turno extra; in una tua buca vuota: catturi i semi opposti."),
            Lang::En => m("Mancala", "Mancala (Kalah)", "Click one of your pits to sow counter-clockwise.", "6 pits per side with 4 seeds. Sow counter-clockwise, skipping the opposing store; last seed in your store: extra turn; in an empty pit of yours: capture the opposite seeds."),
            Lang::Fr => m("Mancala", "Mancala (Kalah)", "Cliquez sur l’un de vos trous pour semer à l’opposé des aiguilles.", "6 trous par camp avec 4 graines. Semez dans le sens antihoraire en sautant le grenier adverse ; dernière graine dans le vôtre : rejouez ; dans un trou vide à vous : capturez les graines en face."),
            Lang::De => m("Mancala", "Mancala (Kalah)", "Eigene Mulde anklicken, um gegen den Uhrzeigersinn zu säen.", "6 Mulden je Seite mit 4 Bohnen. Gegen den Uhrzeigersinn säen, den gegnerischen Speicher auslassen; letzte Bohne im eigenen Speicher: Extrazug; in eigener leerer Mulde: Gegenüber schlagen."),
            Lang::Es => m("Mancala", "Mancala (Kalah)", "Haz clic en un hoyo tuyo para sembrar en sentido antihorario.", "6 hoyos por bando con 4 semillas. Siembra en sentido antihorario saltando el almacén rival; última semilla en el tuyo: turno extra; en un hoyo tuyo vacío: capturas las de enfrente."),
        },
        GameId::Backgammon => match lang {
            Lang::It => m("Backgammon", "Backgammon", "Clic su un tuo punto (o sulla barra) e poi sulla destinazione.", "24 punti, 15 pedine per lato, barra e uscita. Muovi secondo i dadi (doppio = 4 mosse); puoi battere pedine isolate e portare fuori quando tutte sono in casa."),
            Lang::En => m("Backgammon", "Backgammon", "Click one of your points (or the bar), then the target.", "24 points, 15 checkers each, bar and bearing off. Move by the dice (doubles = 4 moves); hit lone checkers and bear off once all of yours are home."),
            Lang::Fr => m("Backgammon", "Backgammon", "Cliquez sur une de vos flèches (ou la barre) puis sur l’arrivée.", "24 flèches, 15 pions chacun, barre et sortie. Avancez selon les dés (double = 4 coups) ; frappez les pions isolés et sortez quand tous sont dans votre jan intérieur."),
            Lang::De => m("Backgammon", "Backgammon", "Eigenen Punkt (oder die Bar) anklicken, dann das Ziel.", "24 Punkte, je 15 Steine, Bar und Auswürfeln. Zieht nach den Würfeln (Pasch = 4 Züge); einzelne Steine schlagen und auswürfeln, wenn alle im Heimfeld sind."),
            Lang::Es => m("Backgammon", "Backgammon", "Haz clic en una casilla tuya (o la barra) y luego en el destino.", "24 casillas, 15 fichas por bando, barra y salida. Mueve según los dados (dobles = 4 movimientos); come fichas solas y sácalas cuando todas estén en casa."),
        },
        GameId::Oware => match lang {
            Lang::It => m("Oware", "Oware", "Clic su una tua buca per seminare in senso antiorario.", "2 file da 6 buche, 4 semi per buca. Se l’ultimo seme cade nel campo avversario lasciando 2 o 3 semi, catturi a catena (senza svuotare l’avversario). Vince chi arriva a 25 semi."),
            Lang::En => m("Oware", "Oware", "Click one of your pits to sow counter-clockwise.", "2 rows of 6 pits with 4 seeds each. If the last seed lands on the opposing side making 2 or 3, capture backwards in a chain (never emptying the opponent). 25 seeds win."),
            Lang::Fr => m("Awalé", "Awalé", "Cliquez sur l’un de vos trous pour semer.", "2 rangées de 6 trous, 4 graines chacun. Si la dernière graine tombe chez l’adversaire et fait 2 ou 3, capturez en chaîne (sans l’affamer). 25 graines gagnent."),
            Lang::De => m("Oware", "Oware", "Eigene Mulde anklicken, um zu säen.", "2 Reihen mit je 6 Mulden und 4 Bohnen. Landet die letzte Bohne drüben und ergibt 2 oder 3, wird in Kette geschlagen (der Gegner wird nie leergeräumt). 25 Bohnen gewinnen."),
            Lang::Es => m("Oware", "Oware", "Haz clic en un hoyo tuyo para sembrar.", "2 filas de 6 hoyos con 4 semillas. Si la última cae en campo rival dejando 2 o 3, capturas en cadena (sin dejar al rival sin nada). Gana quien llegue a 25."),
        },
        GameId::Pente => match lang {
            Lang::It => m("Pente", "Pente", "Clic su un incrocio libero: cinque in fila o cattura di coppie.", "Griglia 19×19. Vince chi allinea 5 pedine o cattura 5 coppie (chiudendo due pedine avversarie tra due proprie)."),
            Lang::En => m("Pente", "Pente", "Click a free intersection: make five or capture pairs.", "19×19 grid. Win with five in a row or by capturing five pairs (trapping two opposing stones between two of yours)."),
            Lang::Fr => m("Pente", "Pente", "Cliquez sur une intersection libre : alignez cinq ou prenez des paires.", "Grille 19×19. Gagnez en alignant 5 pions ou en capturant 5 paires (deux pions adverses encadrés par les vôtres)."),
            Lang::De => m("Pente", "Pente", "Freie Kreuzung anklicken: fünf bilden oder Paare schlagen.", "19×19-Raster. Es gewinnt, wer fünf in einer Reihe bildet oder fünf Paare schlägt (zwei gegnerische Steine zwischen eigenen)."),
            Lang::Es => m("Pente", "Pente", "Haz clic en un cruce libre: haz cinco o captura parejas.", "Rejilla 19×19. Gana quien alinee 5 fichas o capture 5 parejas (encerrando dos fichas rivales entre dos propias)."),
        },
        GameId::Abalone => match lang {
            Lang::It => m("Abalone", "Abalone", "Seleziona una tua biglia e usa D0..D5 per spingere.", "Tavoliere esagonale. Puoi spingere biglie avversarie se sono in inferiorità numerica; vince chi ne spinge fuori 6."),
            Lang::En => m("Abalone", "Abalone", "Select one of your marbles and use D0..D5 to push.", "Hexagonal board. You may push opposing marbles when you outnumber them; push six off to win."),
            Lang::Fr => m("Abalone", "Abalone", "Choisissez une bille puis poussez avec D0..D5.", "Plateau hexagonal. On pousse les billes adverses en supériorité numérique ; éjectez-en six pour gagner."),
            Lang::De => m("Abalone", "Abalone", "Eigene Kugel wählen und mit D0..D5 schieben.", "Sechseckiges Brett. In der Überzahl dürfen gegnerische Kugeln geschoben werden; sechs hinausschieben gewinnt."),
            Lang::Es => m("Abalone", "Abalone", "Elige una canica tuya y empuja con D0..D5.", "Tablero hexagonal. Puedes empujar canicas rivales si las superas en número; gana quien expulse seis."),
        },
        GameId::Go => match lang {
            Lang::It => m("Go", "Go 9×9", "Clic su un incrocio; «Passa» è nel pannello PARTITA.", "9×9, apre il Nero. Si catturano i gruppi senza libertà; suicidio e superko sono vietati. Due passaggi chiudono: conta l’area e il Bianco riceve 7,5 punti. Cattura le pietre morte prima di passare."),
            Lang::En => m("Go", "Go 9×9", "Click an intersection; “Pass” is in the GAME panel.", "9×9, Black starts. Groups without liberties are captured; suicide and superko are forbidden. Two passes end the game: area scoring, White gets 7.5 points. Capture dead stones before passing."),
            Lang::Fr => m("Go", "Go 9×9", "Cliquez sur une intersection ; « Passer » est dans le panneau PARTIE.", "9×9, les Noirs commencent. Les groupes sans libertés sont pris ; suicide et superko interdits. Deux passes terminent : décompte par aire, 7,5 points de komi aux Blancs. Prenez les pierres mortes avant de passer."),
            Lang::De => m("Go", "Go 9×9", "Kreuzung anklicken; „Passen“ steht im Feld PARTIE.", "9×9, Schwarz beginnt. Gruppen ohne Freiheiten werden geschlagen; Selbstmord und Superko sind verboten. Zweimal Passen beendet: Flächenwertung, Weiß erhält 7,5 Punkte. Tote Steine vorher schlagen."),
            Lang::Es => m("Go", "Go 9×9", "Haz clic en un cruce; «Pasar» está en el panel PARTIDA.", "9×9, empiezan las negras. Se capturan los grupos sin libertades; suicidio y superko prohibidos. Dos pases acaban: puntuación por área y 7,5 puntos para las blancas. Captura las piedras muertas antes de pasar."),
        },
        GameId::Hex => match lang {
            Lang::It => m("Hex", "Hex 11×11", "Unisci i tuoi due lati con una catena di pedine.", "Apre il Nero, che collega alto e basso; il Bianco collega sinistra e destra. Non esiste patta. Alla seconda mossa il Bianco può usare lo scambio."),
            Lang::En => m("Hex", "Hex 11×11", "Join your two sides with a chain of stones.", "Black starts and connects top to bottom; White connects left to right. There are no draws. On the second move White may use the swap rule."),
            Lang::Fr => m("Hex", "Hex 11×11", "Reliez vos deux bords par une chaîne de pions.", "Les Noirs commencent et relient haut et bas ; les Blancs gauche et droite. Pas de nulle. Au deuxième coup, les Blancs peuvent échanger."),
            Lang::De => m("Hex", "Hex 11×11", "Verbinde deine beiden Seiten mit einer Steinkette.", "Schwarz beginnt und verbindet oben und unten; Weiß links und rechts. Es gibt kein Remis. Im zweiten Zug darf Weiß tauschen."),
            Lang::Es => m("Hex", "Hex 11×11", "Une tus dos lados con una cadena de fichas.", "Empiezan las negras, que unen arriba y abajo; las blancas, izquierda y derecha. No hay tablas. En la segunda jugada las blancas pueden cambiar."),
        },
        GameId::BlokusDuo => match lang {
            Lang::It => m("Blokus Duo", "Blokus Duo", "Scegli un pezzo, ruota con R o clic destro, poi clic sul tavoliere.", "14×14 e 21 poliomini a testa. Il primo pezzo copre una casella di partenza; i successivi toccano i propri solo agli angoli. Punti: -1 per casella rimasta; +15 se posi tutto, +5 se finisci col monomino."),
            Lang::En => m("Blokus Duo", "Blokus Duo", "Pick a piece, rotate with R or right click, then click the board.", "14×14 and 21 polyominoes each. The first piece covers a start square; later ones touch your own only at corners. Score: -1 per square left; +15 for placing all, +5 more if the monomino is last."),
            Lang::Fr => m("Blokus Duo", "Blokus Duo", "Choisissez une pièce, tournez avec R ou clic droit, puis cliquez.", "14×14 et 21 polyominos chacun. La première pièce couvre une case de départ ; les suivantes ne touchent les vôtres que par les coins. Score : -1 par case restante ; +15 si tout est posé, +5 si le monomino est dernier."),
            Lang::De => m("Blokus Duo", "Blokus Duo", "Teil wählen, mit R oder Rechtsklick drehen, dann aufs Brett klicken.", "14×14 und je 21 Polyominos. Das erste Teil bedeckt ein Startfeld; weitere berühren eigene nur an den Ecken. Wertung: -1 pro Restfeld; +15 für alle Teile, +5 wenn das Einerteil zuletzt kommt."),
            Lang::Es => m("Blokus Duo", "Blokus Duo", "Elige una pieza, gira con R o clic derecho y haz clic en el tablero.", "14×14 y 21 poliominós cada uno. La primera pieza cubre una casilla inicial; las siguientes solo tocan las tuyas por las esquinas. Puntos: -1 por casilla sobrante; +15 si colocas todo, +5 si acabas con el monominó."),
        },
        GameId::Stratego => match lang {
            Lang::It => m("Stratego", "Stratego duello", "Schiera l’esercito, poi conquista la bandiera nemica.", "40 pezzi a testa. Si muove di una casella; l’esploratore (2) di quante vuole. Vince il grado più alto, a parità escono entrambi. La spia (S) batte il 10 se attacca; il minatore (3) disinnesca le bombe (B). Prendi la bandiera (F). Non più di tre spole; 300 semimosse senza combattimenti: patta."),
            Lang::En => m("Stratego", "Stratego duel", "Set up your army, then capture the enemy flag.", "40 pieces each. Move one square; the scout (2) moves any distance. The higher rank wins, equals both fall. The spy (S) beats the 10 when attacking; miners (3) defuse bombs (B). Take the flag (F). No more than three shuttles; 300 plies without battle is a draw."),
            Lang::Fr => m("Stratego", "Stratego duel", "Déployez votre armée puis prenez le drapeau ennemi.", "40 pièces chacun. On avance d’une case ; l’éclaireur (2) d’autant qu’il veut. Le grade le plus haut gagne, à égalité les deux sortent. L’espion (S) bat le 10 en attaquant ; le démineur (3) désamorce les bombes (B). Prenez le drapeau (F). Pas plus de trois allers-retours ; 300 demi-coups sans combat : nulle."),
            Lang::De => m("Stratego", "Stratego-Duell", "Stelle deine Armee auf und erobere die gegnerische Fahne.", "Je 40 Figuren. Gezogen wird ein Feld; der Aufklärer (2) beliebig weit. Der höhere Rang gewinnt, bei Gleichstand fallen beide. Der Spion (S) schlägt angreifend die 10; Mineure (3) entschärfen Bomben (B). Erobere die Fahne (F). Höchstens dreimal hin und her; 300 Halbzüge ohne Kampf: Remis."),
            Lang::Es => m("Stratego", "Stratego duelo", "Despliega tu ejército y captura la bandera enemiga.", "40 piezas por bando. Se mueve una casilla; el explorador (2) cuantas quiera. Gana el rango mayor; si empatan, caen ambas. El espía (S) vence al 10 si ataca; los minadores (3) desactivan bombas (B). Toma la bandera (F). Máximo tres idas y vueltas; 300 jugadas sin combate: tablas."),
        },
    }
}
