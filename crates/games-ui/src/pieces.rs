//! Pezzi vettoriali disegnati a codice: unioni di cerchi e poligoni convessi
//! in un quadrato unitario (y verso il basso).
use chess_core::Kind;
use eframe::egui::{vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};

enum Part { Circle(f32, f32, f32), Poly(&'static [(f32, f32)]) }
use Part::{Circle, Poly};

const BASE: Part = Poly(&[(0.22, 0.81), (0.78, 0.81), (0.82, 0.92), (0.18, 0.92)]);

fn parts(kind: Kind) -> &'static [Part] {
    match kind {
        Kind::Pawn => &[
            BASE,
            Poly(&[(0.43, 0.45), (0.57, 0.45), (0.71, 0.82), (0.29, 0.82)]),
            Poly(&[(0.37, 0.43), (0.63, 0.43), (0.63, 0.49), (0.37, 0.49)]),
            Circle(0.5, 0.32, 0.14),
        ],
        Kind::Rook => &[
            BASE,
            Poly(&[(0.33, 0.38), (0.67, 0.38), (0.72, 0.82), (0.28, 0.82)]),
            Poly(&[(0.25, 0.29), (0.75, 0.29), (0.72, 0.42), (0.28, 0.42)]),
            Poly(&[(0.25, 0.16), (0.36, 0.16), (0.36, 0.30), (0.25, 0.30)]),
            Poly(&[(0.445, 0.16), (0.555, 0.16), (0.555, 0.30), (0.445, 0.30)]),
            Poly(&[(0.64, 0.16), (0.75, 0.16), (0.75, 0.30), (0.64, 0.30)]),
        ],
        Kind::Knight => &[
            BASE,
            Poly(&[(0.55, 0.48), (0.76, 0.48), (0.74, 0.82), (0.32, 0.82), (0.39, 0.66)]),
            Poly(&[(0.46, 0.21), (0.67, 0.29), (0.76, 0.49), (0.55, 0.50)]),
            Poly(&[(0.63, 0.29), (0.46, 0.21), (0.34, 0.27), (0.17, 0.51), (0.22, 0.61), (0.33, 0.61), (0.56, 0.49)]),
            Poly(&[(0.45, 0.24), (0.52, 0.08), (0.62, 0.28)]),
        ],
        Kind::Bishop => &[
            BASE,
            Poly(&[(0.42, 0.55), (0.58, 0.55), (0.69, 0.82), (0.31, 0.82)]),
            Poly(&[(0.5, 0.17), (0.63, 0.31), (0.66, 0.43), (0.58, 0.57), (0.42, 0.57), (0.34, 0.43), (0.37, 0.31)]),
            Circle(0.5, 0.14, 0.05),
        ],
        Kind::Queen => &[
            BASE,
            Poly(&[(0.31, 0.60), (0.69, 0.60), (0.73, 0.82), (0.27, 0.82)]),
            Poly(&[(0.14, 0.29), (0.38, 0.55), (0.28, 0.66)]),
            Poly(&[(0.31, 0.19), (0.46, 0.60), (0.29, 0.62)]),
            Poly(&[(0.5, 0.15), (0.60, 0.62), (0.40, 0.62)]),
            Poly(&[(0.69, 0.19), (0.71, 0.62), (0.54, 0.60)]),
            Poly(&[(0.86, 0.29), (0.72, 0.66), (0.62, 0.55)]),
            Circle(0.14, 0.28, 0.055), Circle(0.31, 0.18, 0.055), Circle(0.5, 0.14, 0.055),
            Circle(0.69, 0.18, 0.055), Circle(0.86, 0.28, 0.055),
        ],
        Kind::King => &[
            BASE,
            Poly(&[(0.34, 0.55), (0.66, 0.55), (0.73, 0.82), (0.27, 0.82)]),
            Poly(&[(0.25, 0.37), (0.40, 0.31), (0.60, 0.31), (0.75, 0.37), (0.66, 0.58), (0.34, 0.58)]),
            Poly(&[(0.465, 0.06), (0.535, 0.06), (0.535, 0.32), (0.465, 0.32)]),
            Poly(&[(0.40, 0.12), (0.60, 0.12), (0.60, 0.19), (0.40, 0.19)]),
        ],
    }
}

pub fn draw(painter: &Painter, rect: Rect, kind: Kind, fill: Color32, line: Color32) {
    let at = |x: f32, y: f32| rect.min + vec2(x * rect.width(), y * rect.height());
    let width = (rect.width() * 0.05).max(1.0);
    let shape = |part: &Part, color: Color32, stroke: Stroke| match *part {
        Circle(x, y, r) => painter.add(Shape::Circle(eframe::epaint::CircleShape {
            center: at(x, y), radius: r * rect.width(), fill: color, stroke,
        })),
        Poly(points) => {
            let mut p: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
            let area: f32 = (0..p.len()).map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                a.x * b.y - b.x * a.y
            }).sum();
            if area < 0.0 { p.reverse(); }
            painter.add(Shape::convex_polygon(p, color, stroke))
        }
    };
    // Prima il contorno di tutte le parti, poi i riempimenti: resta solo la sagoma
    for p in parts(kind) { shape(p, line, Stroke::new(width, line)); }
    for p in parts(kind) { shape(p, fill, Stroke::NONE); }
    let detail = Stroke::new(width * 0.55, line);
    let seg = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([at(a.0, a.1), at(b.0, b.1)], detail);
    };
    seg((0.25, 0.815), (0.75, 0.815));
    match kind {
        Kind::Bishop => seg((0.56, 0.27), (0.45, 0.43)),
        Kind::Knight => {
            painter.circle_filled(at(0.42, 0.34), rect.width() * 0.03, line);
            seg((0.21, 0.52), (0.26, 0.55));
        }
        Kind::Queen | Kind::King => seg((0.34, 0.63), (0.66, 0.63)),
        _ => {}
    }
}
