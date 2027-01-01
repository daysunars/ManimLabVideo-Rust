use crate::model::{num, string, Project};
use regex::Regex;
use serde_json::{json, Value};

fn quote(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}
pub fn function_expr(s: &str) -> Result<String, String> {
    // Restrict generated expressions to mathematical tokens.
    let tokens = Regex::new(r"[A-Za-z_][A-Za-z_0-9]*|[0-9]+(?:\.[0-9]+)?|[+\-*/^(),.\s]").unwrap();
    let mut out = String::new();
    let mut end = 0;
    for m in tokens.find_iter(s) {
        if m.start() != end {
            return Err("Expresión matemática inválida".into());
        }
        end = m.end();
        let t = m.as_str();
        match t {
            "sin" | "cos" | "tan" | "exp" | "sqrt" | "log" | "sinh" | "cosh" | "tanh" | "abs" => {
                out.push_str("np.");
                out.push_str(t);
            }
            "pi" | "e" => {
                out.push_str("np.");
                out.push_str(t);
            }
            "x" => out.push('x'),
            "^" => out.push_str("**"),
            _ if t.chars().next().unwrap().is_alphabetic() || t == "." => {
                return Err("Función no admitida".into())
            }
            _ => out.push_str(t),
        }
    }
    if end != s.len() || out.trim().is_empty() {
        return Err("Expresión matemática inválida".into());
    }
    Ok(out)
}
pub fn generate(p: &Project) -> Result<String, String> {
    let mut out=String::from("# ManimLabVideo Rust generated scene\nfrom manim import *\nimport numpy as np\n\nclass ProjectScene(Scene):\n    def construct(self):\n");
    let w = num(p, "width", 1920.).max(1.);
    let h = num(p, "height", 1080.).max(1.);
    let fw = 14.222;
    let fh = fw * h / w;
    let mut clips: Vec<usize> = Vec::new();
    if let Some(objects) = p["objects"].as_array() {
        for (i, o) in objects.iter().enumerate() {
            if o["visible"] == false {
                continue;
            }
            out.push_str(&format!(
                "        # manimlab-object: {}\n",
                serde_json::to_string(o).unwrap()
            ));
            let kind = string(o, "kind", "");
            let expr = string(o, "expression", "");
            let color = quote(string(o, "color", "#65d6ff"));
            let base = match kind {
                "text" => format!(
                    "Text({}, font={}, font_size={}, weight={}, color={})",
                    quote(expr),
                    quote(string(o, "font_family", "sans-serif")),
                    num(o, "font_size", 48.) as i32,
                    quote(if num(o, "font_weight", 400.) >= 700. {
                        "BOLD"
                    } else {
                        "NORMAL"
                    }),
                    color
                ),
                "equation" => format!("MathTex({}, color={})", quote(expr), color),
                "axes" => format!(
                    "Axes(x_range=[-7,7,1], y_range=[-4,4,1], tips=False).set_color({color})"
                ),
                "point" => format!("Dot(color={color})"),
                "line" => format!("Line(LEFT, RIGHT, color={color})"),
                "vector" => format!("Arrow(ORIGIN, RIGHT, color={color})"),
                "arrow" => format!("Arrow(LEFT, RIGHT, color={color})"),
                "circle" => format!("Circle(color={color})"),
                "ellipse" => format!("Ellipse(width=2, height=1, color={color})"),
                "polygon" => format!("Polygon(LEFT, UP, RIGHT, color={color})"),
                "table" => format!(
                    "Table([[{}]], include_outer_lines=True).set_color({color})",
                    quote(expr)
                ),
                "graph" => {
                    let f = function_expr(expr)?;
                    let axes="Axes(x_range=[-7,7,1], y_range=[-4,4,1], x_length=14.222, y_length=14.222*config.pixel_height/config.pixel_width, tips=False)";
                    let mut parts = Vec::new();
                    if o["show_grid"] != false {
                        parts.push("NumberPlane(x_range=[-7,7,2], y_range=[-4,4,2], x_length=14.222, y_length=14.222*config.pixel_height/config.pixel_width, axis_config={'stroke_opacity':0}, background_line_style={'stroke_color':'#586273','stroke_opacity':0.35})".to_owned());
                    }
                    if o["show_axes"] != false {
                        parts.push(axes.to_owned());
                    }
                    parts.push(format!(
                        "{axes}.plot(lambda x: {f}, x_range=[-7,7], color={color})"
                    ));
                    format!("VGroup({})", parts.join(", "))
                }
                _ => continue,
            };
            let pos = &o["position"];
            let x = (num(pos, "x", 0.5) - 0.5) * fw;
            let y = (0.5 - num(pos, "y", 0.5)) * fh;
            let scale = num(o, "scale", 1.).max(0.001);
            let rot = num(o, "rotation", 0.);
            let edge = if kind == "text" {
                ", aligned_edge=UL"
            } else {
                ""
            };
            let opacity = num(o, "opacity", 1.).clamp(0., 1.);
            let alpha = if opacity < 1. {
                format!(".set_opacity({opacity:.6})")
            } else {
                String::new()
            };
            out.push_str(&format!("        obj{i} = ({base}).scale({scale:.6}).rotate({rot:.6} * DEGREES){alpha}.move_to([{x:.6}, {y:.6}, 0]{edge})\n"));
            clips.push(i);
        }
    }
    let total = num(p, "duration", 10.).max(0.1);
    if clips.is_empty() {
        out.push_str(&format!("        self.wait({total:.6})\n"));
    } else {
        out.push_str("        clips = []\n");
        for i in clips {
            let o = &p["objects"][i];
            let start = num(o, "start", 0.).max(0.);
            let duration = num(o, "duration", 1.).max(0.01);
            let enter = string(o, "animation_in", string(o, "animation", "None"));
            let exit = string(o, "animation_out", "none");
            let enter = match enter {
                "Create" | "FadeIn" | "Write" | "GrowFromCenter" => enter,
                _ => "FadeIn",
            };
            let exit = if exit == "none" || exit == "None" {
                "FadeOut"
            } else {
                "FadeOut"
            };
            let a = if string(o, "animation_in", string(o, "animation", "None")) == "None"
                || string(o, "animation_in", string(o, "animation", "none")) == "none"
            {
                1. / 30.
            } else {
                num(
                    o,
                    "animation_in_duration",
                    num(o, "animation_duration", 0.5),
                )
            };
            let b = if string(o, "animation_out", "none") == "none" {
                1. / 30.
            } else {
                num(o, "animation_out_duration", 0.5)
            };
            let a = a.clamp(0.001, duration * 0.49);
            let b = b.clamp(0.001, duration * 0.49);
            let hold = (duration - a - b).max(0.001);
            let delay = if start > 0. {
                format!("Wait({start:.6}), ")
            } else {
                String::new()
            };
            out.push_str(&format!("        clips.append(Succession({delay}{enter}(obj{i}, run_time={a:.6}), Wait({hold:.6}), {exit}(obj{i}, run_time={b:.6}), rate_func=linear))\n"));
        }
        out.push_str(&format!("        self.play(AnimationGroup(*clips, Wait({total:.6}), lag_ratio=0, rate_func=linear))\n"));
    }
    Ok(out)
}
/// Import simple Manim declarations. Unrecognized source remains available for rendering.
pub fn import(source: &str, p: &Project) -> Result<Project, String> {
    let mut metadata: Vec<Value> = Vec::new();
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        if let Some(raw) = line.trim().strip_prefix("# manimlab-object: ") {
            if let Ok(mut object) = serde_json::from_str::<Value>(raw) {
                if let Some(declaration) = lines.next() {
                    // Read edited string literals from generated Text and MathTex declarations.
                    for constructor in ["Text(", "MathTex("] {
                        if let Some((_, tail)) = declaration.split_once(constructor) {
                            let mut stream =
                                serde_json::Deserializer::from_str(tail).into_iter::<String>();
                            if let Some(Ok(text)) = stream.next() {
                                object["expression"] = json!(text);
                            }
                        }
                    }
                }
                metadata.push(object);
            }
        }
    }
    if !metadata.is_empty() {
        let mut result = p.clone();
        result["objects"] = Value::Array(metadata.clone());
        let mut tracks = Vec::new();
        for o in &metadata {
            if let Some(t) = o.get("track") {
                if !tracks.contains(t) {
                    tracks.push(t.clone());
                }
            }
        }
        if !tracks.is_empty() {
            result["tracks"] = Value::Array(tracks);
        }
        return Ok(result);
    }
    let re=Regex::new(r#"(?m)^\s*(\w+)\s*=\s*(Text|MathTex|Tex|Circle|Ellipse|Dot|Line|Arrow|Polygon|Axes|Table|(?:\w+\.)?plot)\s*\((.*)"#).unwrap();
    let quoted = Regex::new(r#"["']([^"'\n]*)["']"#).unwrap();
    let color_re = Regex::new(r##"color\s*=\s*["'](#[0-9a-fA-F]{6})["']"##).unwrap();
    let pos_re = Regex::new(r"move_to\(\[?\s*([+-]?[0-9.]+)\s*,\s*([+-]?[0-9.]+)").unwrap();
    let graph_re = Regex::new(r"lambda\s+x\s*:\s*([^,]+)").unwrap();
    let mut result = p.clone();
    let mut objects = Vec::new();
    for cap in re.captures_iter(source) {
        let kind = match &cap[2] {
            "Text" => "text",
            "MathTex" | "Tex" => "equation",
            "Circle" => "circle",
            "Ellipse" => "ellipse",
            "Dot" => "point",
            "Line" => "line",
            "Arrow" => "arrow",
            "Polygon" => "polygon",
            "Axes" => "axes",
            "Table" => "table",
            _ => "graph",
        };
        let mut expr = quoted
            .captures(&cap[3])
            .map(|c| c[1].to_owned())
            .unwrap_or_default();
        if kind == "graph" {
            if let Some(c) = graph_re.captures(&cap[3]) {
                expr = c[1].replace("np.", "").replace("**", "^");
            }
        }
        let color = color_re
            .captures(&cap[3])
            .map(|c| c[1].to_owned())
            .unwrap_or_else(|| "#65d6ff".into());
        let mut x = 0.5;
        let mut y = 0.5;
        if let Some(c) = pos_re.captures(&cap[3]) {
            x = 0.5 + c[1].parse::<f64>().unwrap_or(0.) / 14.222;
            let fh = 14.222 * num(p, "height", 1080.) / num(p, "width", 1920.).max(1.);
            y = 0.5 - c[2].parse::<f64>().unwrap_or(0.) / fh.max(0.01);
        }
        let i = objects.len();
        objects.push(json!({"name":&cap[1],"manim_variable":&cap[1],"kind":kind,"expression":expr,
        "color":color,"start":0,"duration":num(p,"duration",10.),"visible":true,"track":format!("Pista {}",i+1),"position":{"x":x,"y":y},"scale":1,"rotation":0}));
    }
    // Read straightforward add, play, wait and remove calls in source order.
    let timing = Regex::new(r"self\.(wait|add|remove|play)\((.*)\)").unwrap();
    let seconds = Regex::new(r"^\s*([0-9.]+)").unwrap();
    let run_time = Regex::new(r"run_time\s*=\s*([0-9.]+)").unwrap();
    let mut clock = 0.0f64;
    let mut starts = vec![None; objects.len()];
    let mut ends = vec![None; objects.len()];
    for line in source.lines() {
        let Some(c) = timing.captures(line) else {
            continue;
        };
        let op = &c[1];
        let args = &c[2];
        let delay = if op == "wait" {
            seconds
                .captures(args)
                .and_then(|c| c[1].parse::<f64>().ok())
                .unwrap_or(1.)
        } else if op == "play" {
            run_time
                .captures(args)
                .and_then(|c| c[1].parse::<f64>().ok())
                .unwrap_or(1.)
        } else {
            0.
        };
        if op != "wait" {
            for (i, o) in objects.iter().enumerate() {
                let var = string(o, "manim_variable", "");
                if !var.is_empty()
                    && Regex::new(&format!(r"\b{}\b", regex::escape(var)))
                        .unwrap()
                        .is_match(args)
                {
                    if op == "remove" || args.contains("FadeOut") {
                        ends[i] = Some(clock + delay);
                    } else if starts[i].is_none() {
                        starts[i] = Some(clock);
                    }
                }
            }
        }
        clock += delay.max(0.);
    }
    for (i, o) in objects.iter_mut().enumerate() {
        if let Some(start) = starts[i] {
            o["start"] = json!(start);
            o["duration"] =
                json!((ends[i].unwrap_or(num(p, "duration", 10.).max(clock)) - start).max(0.01));
        }
    }
    if objects.is_empty() {
        return Err(
            "No se reconocieron objetos simples. El código se puede ejecutar directamente.".into(),
        );
    }
    result["objects"] = Value::Array(objects);
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generates() {
        let s = generate(&crate::model::new_project()).unwrap();
        assert!(s.contains("np.sin(x)"));
        assert!(s.contains("class ProjectScene"));
    }
    #[test]
    fn rejects_injection() {
        assert!(function_expr("__import__('os')").is_err());
    }
    #[test]
    fn imports() {
        let p = import(
            "a = Circle()\nb = Text('Hola')",
            &crate::model::new_project(),
        )
        .unwrap();
        assert_eq!(p["objects"].as_array().unwrap().len(), 2);
    }
}
