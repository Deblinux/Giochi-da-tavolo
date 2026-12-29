pub const SIZE: usize = 10;
/// semimosse senza combattimenti dopo le quali è patta
const QUIET_LIMIT: u16 = 300;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rank {
    Flag,
    Spy,
    Scout,
    Miner,
    Sergeant,
    Lieutenant,
    Captain,
    Major,
    Colonel,
    General,
    Marshal,
    Bomb,
}

impl Rank {
    pub const ALL: [Rank; 12] = [
        Rank::Flag, Rank::Spy, Rank::Scout, Rank::Miner, Rank::Sergeant, Rank::Lieutenant,
        Rank::Captain, Rank::Major, Rank::Colonel, Rank::General, Rank::Marshal, Rank::Bomb,
    ];

    pub fn count(self) -> usize {
        [1, 1, 8, 5, 4, 4, 4, 3, 2, 1, 1, 6][self as usize]
    }

    /// Sigla: B bomba, F bandiera, S spia, altrimenti il grado.
    pub fn label(self) -> &'static str {
        ["F", "S", "2", "3", "4", "5", "6", "7", "8", "9", "10", "B"][self as usize]
    }

    pub fn movable(self) -> bool {
        !matches!(self, Rank::Flag | Rank::Bomb)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub color: Color,
    pub rank: Rank,
    /// grado noto all'avversario
    pub revealed: bool,
    pub moved: bool,
}

/// Schieramento: 4 righe da 10, dalla prima linea (indici 0..10) al fondo (30..40).
pub type Setup = [Rank; 40];

pub const PRESETS: [&str; 3] = ["Fortezza", "Assalto", "Equilibrato"];

const LAYOUTS: [[&str; 4]; 3] = [
    ["2 2 4 3 2 5 2 4 2 3", "4 6 5 7 2 6 9 5 6 3", "7 3 8 5 10 2 S 7 B 3", "B B 2 4 6 8 B F B B"],
    ["6 2 9 2 7 2 10 2 7 2", "3 5 2 8 S 8 5 6 2 4", "4 B 6 3 B 3 B 6 4 5", "3 4 2 B 7 F B 5 3 B"],
    ["2 5 2 6 2 4 2 7 2 5", "4 9 3 7 6 S 10 6 3 4", "3 B 8 5 B 5 8 B 7 3", "F B 2 6 B 4 2 3 2 B"],
];

pub fn preset(index: usize) -> Setup {
    let mut out = [Rank::Flag; 40];
    let labels = LAYOUTS[index % LAYOUTS.len()].iter().flat_map(|row| row.split_whitespace());
    for (slot, label) in out.iter_mut().zip(labels) {
        *slot = Rank::ALL.into_iter().find(|r| r.label() == label).unwrap_or(Rank::Flag);
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    Deploy(Setup),
    Step(Step),
}

pub fn is_lake(sq: usize) -> bool {
    matches!(sq / SIZE, 4 | 5) && matches!(sq % SIZE, 2 | 3 | 6 | 7)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    pub(crate) board: [Option<Piece>; SIZE * SIZE],
    pub(crate) side: Color,
    /// schieramenti completati (0, 1 o 2)
    pub(crate) deployed: u8,
    /// ultima mossa di ogni lato e quante volte di fila ha fatto la spola
    shuttle: [(Step, u8); 2],
    quiet: u16,
    /// `Some(None)` = patta
    winner: Option<Option<Color>>,
}

impl Default for Position {
    fn default() -> Self {
        Position {
            board: [None; SIZE * SIZE],
            side: Color::White,
            deployed: 0,
            shuttle: [(Step { from: 0, to: 0 }, 0); 2],
            quiet: 0,
            winner: None,
        }
    }
}

/// Casella dello schieramento: il Bianco sta in basso, il Nero in alto.
pub fn home_square(c: Color, i: usize) -> usize {
    let sq = (6 + i / SIZE) * SIZE + i % SIZE;
    if c == Color::White { sq } else { SIZE * SIZE - 1 - sq }
}

impl Position {
    pub fn side_to_move(&self) -> Color { self.side }
    pub fn piece(&self, sq: usize) -> Option<Piece> { self.board[sq] }
    pub fn deploying(&self) -> bool { self.deployed < 2 }
    pub fn winner(&self) -> Option<Option<Color>> { self.winner }

    fn valid_setup(setup: &Setup) -> bool {
        Rank::ALL.iter().all(|&r| setup.iter().filter(|&&s| s == r).count() == r.count())
    }

    /// Destinazioni di `from` per il pezzo che vi si trova.
    pub fn targets(&self, from: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let Some(p) = self.board[from] else { return out };
        if self.deploying() || self.winner.is_some() || p.color != self.side || !p.rank.movable() {
            return out;
        }
        let (last, times) = self.shuttle[p.color as usize];
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (mut r, mut c) = ((from / SIZE) as i32, (from % SIZE) as i32);
            loop {
                r += dr;
                c += dc;
                if r < 0 || c < 0 || r >= SIZE as i32 || c >= SIZE as i32 {
                    break;
                }
                let to = r as usize * SIZE + c as usize;
                if is_lake(to) || self.board[to].is_some_and(|q| q.color == p.color) {
                    break;
                }
                // non più di tre volte di fila avanti e indietro tra due caselle
                if !(times >= 3 && last.from == to && last.to == from) {
                    out.push(to);
                }
                if p.rank != Rank::Scout || self.board[to].is_some() {
                    break;
                }
            }
        }
        out
    }

    pub fn steps(&self) -> Vec<Step> {
        (0..SIZE * SIZE).flat_map(|from| self.targets(from).into_iter().map(move |to| Step { from, to })).collect()
    }

    fn can_move(&self, c: Color) -> bool {
        let probe = Position { side: c, winner: None, ..*self };
        (0..SIZE * SIZE).any(|sq| !probe.targets(sq).is_empty())
    }

    pub fn apply(&self, m: Move) -> Option<Position> {
        if self.winner.is_some() {
            return None;
        }
        let mut next = *self;
        next.side = self.side.opposite();
        let step = match m {
            Move::Deploy(setup) => {
                if !self.deploying() || !Self::valid_setup(&setup) {
                    return None;
                }
                for (i, &rank) in setup.iter().enumerate() {
                    next.board[home_square(self.side, i)] = Some(Piece { color: self.side, rank, revealed: false, moved: false });
                }
                next.deployed += 1;
                return Some(next);
            }
            Move::Step(s) => s,
        };
        if step.from >= SIZE * SIZE || !self.targets(step.from).contains(&step.to) {
            return None;
        }
        let mut mover = self.board[step.from]?;
        mover.moved = true;
        // uno scatto di più caselle rivela l'esploratore
        let distance = (step.from / SIZE).abs_diff(step.to / SIZE) + (step.from % SIZE).abs_diff(step.to % SIZE);
        mover.revealed |= distance > 1;
        next.board[step.from] = None;
        next.quiet += 1;
        match self.board[step.to] {
            None => next.board[step.to] = Some(mover),
            Some(mut defender) => {
                next.quiet = 0;
                mover.revealed = true;
                defender.revealed = true;
                let (a, d) = (mover.rank, defender.rank);
                next.board[step.to] = if d == Rank::Flag {
                    next.winner = Some(Some(self.side));
                    Some(mover)
                } else if (d == Rank::Bomb && a == Rank::Miner) || (a == Rank::Spy && d == Rank::Marshal) {
                    Some(mover)
                } else if d == Rank::Bomb {
                    Some(defender)
                } else {
                    match (a as u8).cmp(&(d as u8)) {
                        std::cmp::Ordering::Greater => Some(mover),
                        std::cmp::Ordering::Less => Some(defender),
                        std::cmp::Ordering::Equal => None,
                    }
                };
            }
        }
        let (last, times) = self.shuttle[self.side as usize];
        let back = last.from == step.to && last.to == step.from;
        next.shuttle[self.side as usize] = (step, if back { times + 1 } else { 1 });
        if next.winner.is_none() {
            next.winner = match (next.can_move(next.side), next.can_move(self.side)) {
                (false, false) => Some(None),
                (false, true) => Some(Some(self.side)),
                _ if next.quiet >= QUIET_LIMIT => Some(None),
                _ => None,
            };
        }
        Some(next)
    }
}

fn square_name(sq: usize) -> String {
    format!("{}{}", (b'A' + (sq % SIZE) as u8) as char, SIZE - sq / SIZE)
}

#[derive(Clone, Debug)]
pub struct Game {
    positions: Vec<Position>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self {
        Game { positions: vec![Position::default()], notation: Vec::new(), cursor: 0 }
    }
}

impl Game {
    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.notation.len()); }

    /// Ultimo movimento che porta alla posizione mostrata.
    pub fn last_step(&self) -> Option<Step> {
        let (last, _) = self.position().shuttle[self.position().side.opposite() as usize];
        (last.from != last.to).then_some(last)
    }

    pub fn play(&mut self, m: Move) -> bool {
        let before = *self.position();
        let Some(next) = before.apply(m) else { return false };
        // la notazione rivela solo ciò che un combattimento ha mostrato
        let text = match m {
            Move::Deploy(_) => "schieramento".into(),
            Move::Step(s) => match (before.board[s.from], before.board[s.to]) {
                (Some(a), Some(d)) => {
                    let result = match next.board[s.to] {
                        Some(p) if p.color == a.color => "vince",
                        Some(_) => "perde",
                        None => "pari",
                    };
                    format!("{}x{} {}/{} {result}", square_name(s.from), square_name(s.to), a.rank.label(), d.rank.label())
                }
                _ => format!("{}-{}", square_name(s.from), square_name(s.to)),
            },
        };
        self.positions.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        self.notation.push(text);
        self.positions.push(next);
        self.cursor += 1;
        true
    }
}
