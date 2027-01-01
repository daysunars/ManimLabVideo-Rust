use crate::model::{num, string, Project};
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use serde_json::Value;
pub fn color(s: &str) -> Color32 {
    let s = s.trim_start_matches('#');
    if s.len() == 6 {
        if let Ok(n) = u32::from_str_radix(s, 16) {
            return Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
        }
    }
    Color32::LIGHT_BLUE
}
fn position(o: &Value, r: Rect) -> Pos2 {
    let p = &o["position"];
    r.left_top()
        + Vec2::new(
            num(p, "x", 0.5) as f32 * r.width(),
            num(p, "y", 0.5) as f32 * r.height(),
        )
}
pub fn frame_rect(area: Rect, p: &Project) -> Rect {
    let aspect = (num(p, "width", 1920.) / num(p, "height", 1080.).max(1.)).clamp(0.1, 10.) as f32;
    let w = area.width().min(area.height() * aspect).max(1.);
    let h = w / aspect;
    Rect::from_center_size(area.center(), Vec2::new(w, h))
}
fn visible(o: &Value, t: f64) -> bool {
    let start = num(o, "start", 0.);
    o["visible"] != false && t >= start && t <= start + num(o, "duration", 0.)
}
pub fn hit(p: &Project, r: Rect, point: Pos2, t: f64) -> Option<usize> {
    p["objects"]
        .as_array()?
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, o)| {
            if !visible(o, t) {
                return None;
            }
            let pos = position(o, r);
            let k = string(o, "kind", "");
            let size = if k == "text" || k == "equation" {
                Vec2::new(
                    (string(o, "expression", "").chars().count() as f32 * 8.).max(30.),
                    24.,
                )
            } else {
                Vec2::splat(r.height() * 0.34 * num(o, "scale", 1.) as f32)
            };
            let bounds = if k == "text" {
                Rect::from_min_size(pos, size)
            } else {
                Rect::from_center_size(pos, size)
            };
            bounds.expand(8.).contains(point).then_some(i)
        })
}
pub fn draw(ui: &egui::Ui, p: &Project, r: Rect, t: f64, selected: Option<usize>) {
    let painter = ui.painter().with_clip_rect(r);
    painter.rect_filled(r, 0., Color32::BLACK);
    if let Some(objects) = p["objects"].as_array() {
        for (i, o) in objects.iter().enumerate() {
            if !visible(o, t) {
                continue;
            }
            let mut pos = position(o, r);
            let k = string(o, "kind", "");
            let start = num(o, "start", 0.);
            let duration = num(o, "duration", 1.).max(0.01);
            let enter = string(o, "animation_in", string(o, "animation", "none"));
            let exit = string(o, "animation_out", "none");
            let ep = ((t - start)
                / num(
                    o,
                    "animation_in_duration",
                    num(o, "animation_duration", 0.5),
                )
                .max(0.01))
            .clamp(0., 1.) as f32;
            let xp = ((start + duration - t) / num(o, "animation_out_duration", 0.5).max(0.01))
                .clamp(0., 1.) as f32;
            let mut alpha = num(o, "opacity", 1.).clamp(0., 1.) as f32;
            let mut effect_scale = 1.0f32;
            for (kind, progress) in [(enter, ep), (exit, xp)] {
                match kind {
                    "FadeIn" | "FadeOut" | "fade" => alpha *= progress,
                    "GrowFromCenter" | "grow" => effect_scale *= progress.max(0.001),
                    "left" => pos.x -= r.width() * 0.12 * (1. - progress),
                    "right" => pos.x += r.width() * 0.12 * (1. - progress),
                    "up" => pos.y -= r.height() * 0.12 * (1. - progress),
                    "down" => pos.y += r.height() * 0.12 * (1. - progress),
                    _ => {}
                }
            }
            let c = color(string(o, "color", "#65d6ff")).gamma_multiply(alpha);
            let scale = num(o, "scale", 1.).clamp(0.01, 50.) as f32 * effect_scale;
            let unit = r.width().min(r.height() * 1.777) / 14.222 * scale;
            let angle = -(num(o, "rotation", 0.) as f32).to_radians();
            let transform = |x: f32, y: f32| {
                pos + Vec2::new(
                    x * angle.cos() - y * angle.sin(),
                    x * angle.sin() + y * angle.cos(),
                ) * unit
            };
            let stroke = Stroke::new(
                (num(o, "stroke_width", 3.) as f32 * r.width() / 1920.).max(1.3),
                c,
            );
            let line = |a: (f32, f32), b: (f32, f32), s: Stroke| {
                painter.line_segment([transform(a.0, a.1), transform(b.0, b.1)], s);
            };
            match k {
                "axes" => {
                    line((-7., 0.), (7., 0.), stroke);
                    line((0., -4.), (0., 4.), stroke);
                }
                "graph" => {
                    if o["show_grid"] != false {
                        let s = Stroke::new(1.0_f32, Color32::from_rgb(44, 50, 60));
                        for x in (-6..=6).step_by(2) {
                            line((x as f32, -4.), (x as f32, 4.), s);
                        }
                        for y in (-4..=4).step_by(2) {
                            line((-7., y as f32), (7., y as f32), s);
                        }
                    }
                    if o["show_axes"] != false {
                        let s = Stroke::new(1.4_f32, Color32::from_gray(95));
                        line((-7., 0.), (7., 0.), s);
                        line((0., -4.), (0., 4.), s);
                    }
                    let expression = string(o, "expression", "sin(x)").replace('^', "^");
                    if let Ok(expr) = expression.parse::<meval::Expr>() {
                        if let Ok(f) = expr.bind("x") {
                            let mut points: Vec<Pos2> = Vec::new();
                            let mut prev: Option<f64> = None;
                            for n in 0..=400 {
                                let x = -7. + 14. * n as f64 / 400.;
                                let y = f(x);
                                if !y.is_finite()
                                    || y.abs() > 4.
                                    || prev.is_some_and(|v| (v - y).abs() > 2.)
                                {
                                    if points.len() > 1 {
                                        painter
                                            .add(Shape::line(std::mem::take(&mut points), stroke));
                                    } else {
                                        points.clear();
                                    }
                                    prev = Some(y);
                                    continue;
                                }
                                points.push(transform(x as f32, -(y as f32)));
                                prev = Some(y);
                            }
                            if points.len() > 1 {
                                painter.add(Shape::line(points, stroke));
                            }
                        }
                    }
                }
                "text" | "equation" => {
                    let size =
                        (num(o, "font_size", 48.) as f32 * r.width() / 1920. * scale).max(10.);
                    let align = if k == "text" {
                        egui::Align2::LEFT_TOP
                    } else {
                        egui::Align2::CENTER_CENTER
                    };
                    painter.text(
                        pos,
                        align,
                        string(o, "expression", ""),
                        egui::FontId::proportional(size),
                        c,
                    );
                }
                "circle" => {
                    painter.circle_stroke(pos, unit, stroke);
                }
                "ellipse" => {
                    let pts = (0..=100)
                        .map(|n| {
                            let a = n as f32 * std::f32::consts::TAU / 100.;
                            transform(a.cos(), 0.5 * a.sin())
                        })
                        .collect();
                    painter.add(Shape::line(pts, stroke));
                }
                "point" => {
                    painter.circle_filled(pos, unit * 0.12, c);
                }
                "line" | "arrow" | "vector" => {
                    let left = if k == "vector" { 0. } else { -1. };
                    line((left, 0.), (1., 0.), stroke);
                    if k != "line" {
                        line((1., 0.), (0.7, -0.18), stroke);
                        line((1., 0.), (0.7, 0.18), stroke);
                    }
                }
                "polygon" => {
                    painter.add(Shape::closed_line(
                        vec![transform(-1., 0.), transform(0., -1.), transform(1., 0.)],
                        stroke,
                    ));
                }
                "table" => {
                    let rect = Rect::from_center_size(pos, Vec2::new(unit * 2., unit));
                    painter.rect_stroke(rect, 0., stroke, egui::StrokeKind::Middle);
                    painter.text(
                        pos,
                        egui::Align2::CENTER_CENTER,
                        string(o, "expression", ""),
                        egui::FontId::proportional(unit * 0.35),
                        c,
                    );
                }
                _ => {}
            }
            if selected == Some(i) {
                let size = if k == "graph" || k == "axes" {
                    Vec2::new(unit * 14., unit * 8.)
                } else if k == "text" {
                    Vec2::new(
                        (string(o, "expression", "").len() as f32 * 7.).max(24.),
                        24.,
                    )
                } else {
                    Vec2::splat(unit * 2.)
                };
                let bounds = if k == "text" {
                    Rect::from_min_size(pos, size)
                } else {
                    Rect::from_center_size(pos, size)
                };
                painter.rect_stroke(
                    bounds,
                    0.,
                    Stroke::new(1.0_f32, Color32::from_rgb(245, 189, 50)),
                    egui::StrokeKind::Outside,
                );
                let (resize, rotate) = handles(selection_bounds(o, r));
                painter.circle_filled(resize, 4., Color32::from_rgb(245, 189, 50));
                painter.circle_filled(rotate, 4., Color32::from_rgb(245, 189, 50));
            }
        }
    }
}

pub fn selection_bounds(o: &Value, r: Rect) -> Rect {
    let pos = position(o, r);
    let k = string(o, "kind", "");
    let unit =
        r.width().min(r.height() * 1.777) / 14.222 * num(o, "scale", 1.).clamp(0.01, 50.) as f32;
    let size = if k == "graph" || k == "axes" {
        Vec2::new(unit * 14., unit * 8.)
    } else if k == "text" {
        Vec2::new(
            (string(o, "expression", "").len() as f32 * 7.).max(24.),
            24.,
        )
    } else {
        Vec2::splat(unit * 2.)
    };
    if k == "text" {
        Rect::from_min_size(pos, size)
    } else {
        Rect::from_center_size(pos, size)
    }
}
pub fn handles(bounds: Rect) -> (Pos2, Pos2) {
    (
        bounds.right_bottom(),
        bounds.center_top() - Vec2::new(0., 18.),
    )
}
