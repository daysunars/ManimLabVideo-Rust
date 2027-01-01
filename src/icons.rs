//! Iconos vectoriales propios: nítidos a cualquier escala y sin depender de la fuente.
use eframe::egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Text,
    Equation,
    Graph,
    Table,
    Point,
    Line,
    Vector,
    Arrow,
    Circle,
    Ellipse,
    Polygon,
    Axes,
    Play,
    Pause,
    ToStart,
    ToEnd,
    Undo,
    Redo,
    Split,
    Plus,
    Minus,
    Eye,
    EyeOff,
    Copy,
    Trash,
    Search,
    Help,
    Close,
}

impl Icon {
    pub fn for_kind(kind: &str) -> Icon {
        match kind {
            "text" => Icon::Text,
            "equation" => Icon::Equation,
            "graph" => Icon::Graph,
            "table" => Icon::Table,
            "point" => Icon::Point,
            "line" => Icon::Line,
            "vector" => Icon::Vector,
            "arrow" => Icon::Arrow,
            "circle" => Icon::Circle,
            "ellipse" => Icon::Ellipse,
            "polygon" => Icon::Polygon,
            _ => Icon::Axes,
        }
    }

    /// Dibuja el icono en un cuadrado centrado dentro de `rect`.
    pub fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        let c = rect.center();
        let r = rect.width().min(rect.height()) / 2.0;
        let at = |x: f32, y: f32| pos2(c.x + x * r, c.y + y * r);
        let s = Stroke::new((r * 0.17).max(1.4), color);
        let path = |points: &[(f32, f32)]| {
            painter.add(Shape::line(
                points.iter().map(|&(x, y)| at(x, y)).collect(),
                s,
            ));
        };
        let fill = |points: &[(f32, f32)]| {
            painter.add(Shape::convex_polygon(
                points.iter().map(|&(x, y)| at(x, y)).collect(),
                color,
                Stroke::NONE,
            ));
        };
        let boxed = |a: Pos2, b: Pos2| {
            painter.rect_stroke(Rect::from_two_pos(a, b), 2.0, s, StrokeKind::Middle);
        };
        let oval = |rx: f32, ry: f32| {
            let points = (0..32)
                .map(|n| {
                    let a = n as f32 * std::f32::consts::TAU / 32.0;
                    at(rx * a.cos(), ry * a.sin())
                })
                .collect();
            painter.add(Shape::closed_line(points, s));
        };
        match self {
            Icon::Text => {
                path(&[(-0.75, -0.75), (0.75, -0.75)]);
                path(&[(0.0, -0.75), (0.0, 0.8)]);
            }
            Icon::Equation => {
                path(&[
                    (0.7, -0.8),
                    (-0.7, -0.8),
                    (0.1, 0.0),
                    (-0.7, 0.8),
                    (0.7, 0.8),
                ]);
            }
            Icon::Graph => {
                let points = (0..=24)
                    .map(|n| {
                        let t = n as f32 / 24.0;
                        at(-0.9 + 1.8 * t, -0.65 * (t * std::f32::consts::TAU).sin())
                    })
                    .collect();
                painter.add(Shape::line(points, s));
            }
            Icon::Table => {
                boxed(at(-0.85, -0.7), at(0.85, 0.7));
                path(&[(-0.85, -0.2), (0.85, -0.2)]);
                path(&[(0.0, -0.7), (0.0, 0.7)]);
            }
            Icon::Point => {
                painter.circle_filled(c, r * 0.35, color);
            }
            Icon::Line => path(&[(-0.8, 0.7), (0.8, -0.7)]),
            Icon::Vector => {
                painter.circle_filled(at(-0.65, 0.65), r * 0.18, color);
                path(&[(-0.65, 0.65), (0.7, -0.7)]);
                path(&[(0.05, -0.7), (0.7, -0.7), (0.7, -0.05)]);
            }
            Icon::Arrow => {
                path(&[(-0.85, 0.0), (0.85, 0.0)]);
                path(&[(0.3, -0.5), (0.85, 0.0), (0.3, 0.5)]);
            }
            Icon::Circle => oval(0.8, 0.8),
            Icon::Ellipse => oval(0.95, 0.55),
            Icon::Polygon => {
                path(&[(0.0, -0.8), (0.88, 0.7), (-0.88, 0.7), (0.0, -0.8)]);
            }
            Icon::Axes => {
                path(&[(-0.6, -0.9), (-0.6, 0.6), (0.9, 0.6)]);
                path(&[(-0.85, -0.6), (-0.6, -0.9), (-0.35, -0.6)]);
                path(&[(0.65, 0.35), (0.9, 0.6), (0.65, 0.85)]);
            }
            Icon::Play => fill(&[(-0.5, -0.75), (0.75, 0.0), (-0.5, 0.75)]),
            Icon::Pause => {
                for x in [-0.35, 0.35] {
                    painter.rect_filled(
                        Rect::from_center_size(at(x, 0.0), vec2(r * 0.35, r * 1.4)),
                        1.0,
                        color,
                    );
                }
            }
            Icon::ToStart => {
                path(&[(-0.7, -0.65), (-0.7, 0.65)]);
                fill(&[(0.7, -0.65), (0.7, 0.65), (-0.4, 0.0)]);
            }
            Icon::ToEnd => {
                path(&[(0.7, -0.65), (0.7, 0.65)]);
                fill(&[(-0.7, -0.65), (0.4, 0.0), (-0.7, 0.65)]);
            }
            Icon::Undo => {
                path(&[(-0.35, -0.75), (-0.8, -0.3), (-0.35, 0.15)]);
                path(&[
                    (-0.8, -0.3),
                    (0.35, -0.3),
                    (0.75, 0.1),
                    (0.65, 0.55),
                    (0.2, 0.75),
                ]);
            }
            Icon::Redo => {
                path(&[(0.35, -0.75), (0.8, -0.3), (0.35, 0.15)]);
                path(&[
                    (0.8, -0.3),
                    (-0.35, -0.3),
                    (-0.75, 0.1),
                    (-0.65, 0.55),
                    (-0.2, 0.75),
                ]);
            }
            Icon::Split => {
                path(&[(0.0, -0.9), (0.0, 0.9)]);
                path(&[(-0.35, -0.55), (-0.85, -0.55), (-0.85, 0.55), (-0.35, 0.55)]);
                path(&[(0.35, -0.55), (0.85, -0.55), (0.85, 0.55), (0.35, 0.55)]);
            }
            Icon::Plus => {
                path(&[(-0.7, 0.0), (0.7, 0.0)]);
                path(&[(0.0, -0.7), (0.0, 0.7)]);
            }
            Icon::Minus => path(&[(-0.7, 0.0), (0.7, 0.0)]),
            Icon::Eye | Icon::EyeOff => {
                path(&[
                    (-0.9, 0.0),
                    (-0.45, -0.45),
                    (0.0, -0.58),
                    (0.45, -0.45),
                    (0.9, 0.0),
                ]);
                path(&[
                    (-0.9, 0.0),
                    (-0.45, 0.45),
                    (0.0, 0.58),
                    (0.45, 0.45),
                    (0.9, 0.0),
                ]);
                painter.circle_filled(c, r * 0.24, color);
                if self == Icon::EyeOff {
                    path(&[(-0.75, 0.8), (0.75, -0.8)]);
                }
            }
            Icon::Copy => {
                boxed(at(-0.3, -0.3), at(0.8, 0.8));
                path(&[(-0.75, 0.3), (-0.75, -0.75), (0.3, -0.75)]);
            }
            Icon::Trash => {
                path(&[(-0.8, -0.5), (0.8, -0.5)]);
                path(&[(-0.3, -0.5), (-0.3, -0.8), (0.3, -0.8), (0.3, -0.5)]);
                path(&[(-0.6, -0.5), (-0.5, 0.8), (0.5, 0.8), (0.6, -0.5)]);
            }
            Icon::Search => {
                painter.circle_stroke(at(-0.15, -0.15), r * 0.55, s);
                path(&[(0.28, 0.28), (0.8, 0.8)]);
            }
            Icon::Help => {
                path(&[
                    (-0.45, -0.4),
                    (-0.3, -0.75),
                    (0.1, -0.85),
                    (0.45, -0.6),
                    (0.42, -0.25),
                    (0.0, 0.05),
                    (0.0, 0.35),
                ]);
                painter.circle_filled(at(0.0, 0.75), r * 0.13, color);
            }
            Icon::Close => {
                path(&[(-0.6, -0.6), (0.6, 0.6)]);
                path(&[(-0.6, 0.6), (0.6, -0.6)]);
            }
        }
    }
}
