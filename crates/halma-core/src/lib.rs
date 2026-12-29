//! Halma 8×8 (10 pezzi per lato, salti a catena): regole, cronologia e IA leggera.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{target_distances, Color, Game, Move, Outcome, Position, BOTTOM, N, SQUARES, TARGET, TOP};

#[cfg(test)]
mod tests;
