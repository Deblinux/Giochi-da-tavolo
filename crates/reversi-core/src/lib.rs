//! Reversi / Othello 8×8: regole su bitboard, cronologia e motore alpha-beta.
//!
//! Caselle in notazione Othello: 0 = a1 in alto a sinistra, 63 = h8 in basso a destra.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{square_name, Color, Game, Outcome, Position};

#[cfg(test)]
mod tests;
