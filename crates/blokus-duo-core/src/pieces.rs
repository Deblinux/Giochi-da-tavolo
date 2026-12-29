use std::sync::OnceLock;

pub const PIECES: usize = 21;

/// Forma base di ogni pezzo come celle (x, y).
const SHAPES: [&[(u8, u8)]; PIECES] = [
    &[(0, 0)],
    &[(0, 0), (1, 0)],
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (1, 0), (0, 1)],
    &[(0, 0), (1, 0), (2, 0), (3, 0)],
    &[(0, 0), (1, 0), (2, 0), (0, 1)],
    &[(0, 0), (1, 0), (2, 0), (1, 1)],
    &[(0, 0), (1, 0), (0, 1), (1, 1)],
    &[(1, 0), (2, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (0, 1)],
    &[(0, 0), (1, 0), (2, 0), (2, 1), (3, 1)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (2, 1)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (1, 1)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (0, 2)],
    &[(0, 0), (1, 0), (2, 0), (1, 1), (1, 2)],
    &[(0, 0), (0, 1), (1, 1), (1, 2), (2, 2)],
    &[(0, 0), (0, 1), (1, 1), (2, 1), (2, 2)],
    &[(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)],
    &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)],
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Orientation {
    /// celle normalizzate (minimo 0,0), ordinate
    pub cells: Vec<(u8, u8)>,
    /// indice dell'orientamento ruotato di 90° e di quello specchiato
    pub rotated: usize,
    pub mirrored: usize,
}

fn normalize(cells: &[(i8, i8)]) -> Vec<(u8, u8)> {
    let x0 = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let y0 = cells.iter().map(|c| c.1).min().unwrap_or(0);
    let mut out: Vec<(u8, u8)> = cells.iter().map(|&(x, y)| ((x - x0) as u8, (y - y0) as u8)).collect();
    out.sort_unstable();
    out
}

fn transform(cells: &[(u8, u8)], f: impl Fn(i8, i8) -> (i8, i8)) -> Vec<(u8, u8)> {
    normalize(&cells.iter().map(|&(x, y)| f(x as i8, y as i8)).collect::<Vec<_>>())
}

fn build(shape: &[(u8, u8)]) -> Vec<Orientation> {
    let rotate = |c: &[(u8, u8)]| transform(c, |x, y| (-y, x));
    let mirror = |c: &[(u8, u8)]| transform(c, |x, y| (-x, y));
    let mut all = vec![transform(shape, |x, y| (x, y))];
    let mut i = 0;
    while i < all.len() {
        for next in [rotate(&all[i]), mirror(&all[i])] {
            if !all.contains(&next) {
                all.push(next);
            }
        }
        i += 1;
    }
    let index = |c: Vec<(u8, u8)>| all.iter().position(|o| *o == c).unwrap_or(0);
    all.iter()
        .map(|c| Orientation { cells: c.clone(), rotated: index(rotate(c)), mirrored: index(mirror(c)) })
        .collect()
}

/// Orientamenti distinti del pezzo `piece`.
pub fn orientations(piece: usize) -> &'static [Orientation] {
    static ALL: OnceLock<Vec<Vec<Orientation>>> = OnceLock::new();
    &ALL.get_or_init(|| SHAPES.iter().map(|s| build(s)).collect())[piece]
}
