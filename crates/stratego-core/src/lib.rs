//! Stratego 10×10: schieramento, regole, informazione nascosta, cronologia e motore.
mod ai;
mod rules;
#[cfg(test)]
mod tests;

pub use ai::{choose, Limits, Thinker};
pub use rules::{home_square, is_lake, preset, Color, Game, Move, Piece, Position, Rank, Setup, Step, PRESETS, SIZE};
