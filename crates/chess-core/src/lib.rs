//! Regole degli scacchi, FEN, PGN e cronologia della partita.
mod game;
mod moves;
mod position;

pub use game::{Game, Outcome};
pub use moves::Move;
pub use position::{square_name, parse_square, Color, Kind, Piece, Position, START_FEN};

#[cfg(test)]
mod tests;
