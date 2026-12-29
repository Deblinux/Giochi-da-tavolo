//! Pentago (6×6, quattro quadranti 3×3 rotabili): regole, cronologia e IA leggera.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{quadrant_of, rotate_cell, Color, Game, Move, Outcome, Position, N, QUADRANTS};

#[cfg(test)]
mod tests;
