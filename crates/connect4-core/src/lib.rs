//! Forza 4 (7×6): regole su bitboard, cronologia e IA alpha-beta.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{Color, Game, Outcome, Position, COLS, ROWS};

#[cfg(test)]
mod tests;
