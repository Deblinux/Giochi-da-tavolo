//! Puntini (5×5 punti, 4×4 riquadri): regole, cronologia e IA leggera.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{box_edges, h_edge, v_edge, Color, Game, Outcome, Position, BOXES, BOX_COUNT, DOTS, EDGES, H_EDGES};

#[cfg(test)]
mod tests;
