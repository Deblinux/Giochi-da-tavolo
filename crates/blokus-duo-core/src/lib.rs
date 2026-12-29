//! Blokus Duo 14×14: poliomini, regole, punteggio, cronologia e motore euristico.
mod ai;
mod pieces;
mod rules;
#[cfg(test)]
mod tests;

pub use ai::{choose, Limits, Thinker};
pub use pieces::{orientations, Orientation, PIECES};
pub use rules::{Color, Game, Move, Position, SIZE, STARTS};
