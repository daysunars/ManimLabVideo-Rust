use crate::{
    actions::Action,
    canvas,
    icons::Icon,
    model::{num, string},
    scene, widgets, Editor,
};
use eframe::egui::{self, vec2, Sense};
use serde_json::{json, Value};

const ENTRIES: [(&str, &str); 5] = [
    ("None", "Ninguna"),
    ("Create", "Trazar"),
    ("FadeIn", "Aparecer"),
    ("Write", "Escribir"),
    ("GrowFromCenter", "Crecer"),
];
const EXITS: [(&str, &str); 2] = [("none", "Ninguna"), ("FadeOut", "Desvanecer")];

/// Fila "etiqueta + número" que solo escribe cuando el usuario cambia el valor.
fn number(
    ui: &mut egui::Ui,
    o: &mut Value,
    key: &str,
    label: &str,
    default: f64,
    range: std::ops::RangeInclusive<f64>,
    speed: f64,
) {
    let name = ui.label(label).id;
    let mut v = num(o, key, default);
    let drag = egui::DragValue::new(&mut v)
        .range(range)
        .speed(speed)
        .max_decimals(2);
    if ui.add(drag).labelled_by(name).changed() {
        o[key] = json!(v);
    }
    ui.end_row();
}

fn choice(ui: &mut egui::Ui, o: &mut Value, key: &str, label: &str, options: &[(&str, &str)]) {
    let name = ui.label(label).id;
    let current = string(o, key, string(o, "animation", options[0].0)).to_owned();
    let shown = options
        .iter()
        .find(|(value, _)| value.eq_ignore_ascii_case(&current))
        .map_or(current.as_str(), |(_, shown)| shown);
    let mut picked = None;
    egui::ComboBox::from_id_salt(key)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            for &(value, shown) in options {
                if ui
                    .selectable_label(value.eq_ignore_ascii_case(&current), shown)
                    .clicked()
                {
                    picked = Some(value);
                }
            }
        })
        .response
        .labelled_by(name);
    if let Some(value) = picked {
        o[key] = json!(value);
    }
    ui.end_row();
}

fn color_row(ui: &mut egui::Ui, o: &mut Value, key: &str, label: &str) {
    let name = ui.label(label).id;
    let current = canvas::color(string(o, key, string(o, "color", "#65d6ff")));
    let mut rgb = [current.r(), current.g(), current.b()];
    if ui
        .color_edit_button_srgb(&mut rgb)
        .labelled_by(name)
        .changed()
    {
        o[key] = json!(format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]));
    }
    ui.end_row();
}

fn group(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(true)
        .show_unindented(ui, |ui| {
            egui::Grid::new(title)
                .num_columns(2)
                .min_col_width(90.0)
                .spacing(vec2(8.0, 6.0))
                .show(ui, body);
        });
}

impl Editor {
    pub(crate) fn inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector")
            .default_width(272.0)
            .width_range(240.0..=420.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                self.layers(ui);
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("properties")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.properties(ui));
            });
    }

    fn layers(&mut self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        ui.horizontal(|ui| {
            widgets::section(ui, &palette, "Capas");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(self.selected.is_some(), |ui| {
                    if widgets::icon_button(ui, Icon::Trash, "Eliminar (Supr)").clicked() {
                        self.run(Action::Delete, ui.ctx());
                    }
                    if widgets::icon_button(ui, Icon::Copy, "Duplicar (Ctrl+D)").clicked() {
                        self.run(Action::Duplicate, ui.ctx());
                    }
                });
            });
        });
        let count = self.p["objects"].as_array().map_or(0, Vec::len);
        if count == 0 {
            ui.label(egui::RichText::new("Sin elementos todavía.").color(palette.muted));
        }
        egui::ScrollArea::vertical()
            .id_salt("layers")
            .max_height(170.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for i in 0..count {
                    let o = &self.p["objects"][i];
                    let name = string(o, "name", "Objeto").to_owned();
                    let icon = Icon::for_kind(string(o, "kind", ""));
                    let color = canvas::color(string(o, "color", "#65d6ff"));
                    let visible = o["visible"] != false;
                    let selected = self.selected == Some(i);
                    ui.horizontal(|ui| {
                        let (eye, label) = if visible {
                            (Icon::Eye, format!("Ocultar {name}"))
                        } else {
                            (Icon::EyeOff, format!("Mostrar {name}"))
                        };
                        if widgets::icon_button(ui, eye, &label).clicked() {
                            self.p["objects"][i]["visible"] = json!(!visible);
                        }
                        let size = vec2(ui.available_width(), 30.0);
                        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel,
                                true,
                                selected,
                                &name,
                            )
                        });
                        let v = ui.style().interact(&response);
                        if selected || response.hovered() || response.has_focus() {
                            ui.painter().rect(
                                rect,
                                7.0,
                                palette.surface,
                                v.bg_stroke,
                                egui::StrokeKind::Inside,
                            );
                        }
                        if selected {
                            // La barra lateral distingue la selección sin depender del color.
                            let bar = egui::Rect::from_min_size(rect.min, vec2(4.0, 30.0));
                            ui.painter().rect_filled(bar, 2.0, palette.accent);
                        }
                        let slot = egui::Rect::from_center_size(
                            rect.left_center() + vec2(18.0, 0.0),
                            vec2(14.0, 14.0),
                        );
                        icon.paint(ui.painter(), slot, palette.visible_on_panel(color));
                        ui.painter()
                            .with_clip_rect(rect.intersect(ui.clip_rect()))
                            .text(
                                rect.left_center() + vec2(34.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                &name,
                                egui::FontId::proportional(14.0),
                                if visible { palette.text } else { palette.muted },
                            );
                        if response.clicked() {
                            self.selected = Some(i);
                        }
                    });
                }
            });
    }

    fn properties(&mut self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        widgets::section(ui, &palette, "Propiedades");
        let selected = self.selected.and_then(|i| {
            let o = self.p["objects"].as_array()?.get(i)?;
            Some((i, o.clone()))
        });
        let Some((i, mut o)) = selected else {
            ui.label(
                egui::RichText::new(
                    "Selecciona un elemento en el lienzo, las capas o la línea de tiempo.",
                )
                .color(palette.muted),
            );
            return;
        };
        let before = o.clone();
        let kind = string(&o, "kind", "").to_owned();
        let textual = kind == "text" || kind == "equation";

        let label = ui.label("Nombre").id;
        let mut name = string(&o, "name", "").to_owned();
        let field = egui::TextEdit::singleline(&mut name)
            .id_salt(("name", i))
            .desired_width(f32::INFINITY);
        if ui.add(field).labelled_by(label).changed() {
            o["name"] = json!(name);
        }
        if textual || kind == "graph" || kind == "table" {
            let title = match kind.as_str() {
                "graph" => "Función de x",
                "equation" => "LaTeX",
                _ => "Contenido",
            };
            let label = ui.label(title).id;
            let mut expr = string(&o, "expression", "").to_owned();
            let field = egui::TextEdit::multiline(&mut expr)
                .id_salt(("expression", i))
                .desired_rows(2)
                .desired_width(f32::INFINITY);
            if ui.add(field).labelled_by(label).changed() {
                o["expression"] = json!(expr);
            }
            if kind == "graph" {
                if let Err(e) = scene::function_expr(&expr) {
                    ui.colored_label(palette.danger, e);
                }
            }
        }

        group(ui, "Tiempo", |ui| {
            number(ui, &mut o, "start", "Inicio (s)", 0.0, 0.0..=999.0, 0.05);
            let label = ui.label("Final (s)").id;
            let start = num(&o, "start", 0.);
            let mut end = start + num(&o, "duration", 1.);
            let drag = egui::DragValue::new(&mut end)
                .range(start + 0.01..=999.0)
                .speed(0.05)
                .max_decimals(2);
            if ui.add(drag).labelled_by(label).changed() {
                o["duration"] = json!((end - start).max(0.01));
            }
            ui.end_row();
        });
        group(ui, "Transformación", |ui| {
            number(ui, &mut o, "scale", "Escala", 1.0, 0.01..=50.0, 0.02);
            number(
                ui,
                &mut o,
                "rotation",
                "Rotación (°)",
                0.0,
                -360.0..=360.0,
                1.0,
            );
        });
        group(ui, "Apariencia", |ui| {
            color_row(ui, &mut o, "color", "Color");
            color_row(ui, &mut o, "clip_color", "Color del bloque");
            number(ui, &mut o, "opacity", "Opacidad", 1.0, 0.0..=1.0, 0.01);
            number(ui, &mut o, "stroke_width", "Trazo", 3.0, 0.0..=50.0, 0.1);
            if textual {
                let label = ui.label("Fuente").id;
                let mut family = string(&o, "font_family", "sans-serif").to_owned();
                let field = egui::TextEdit::singleline(&mut family)
                    .id_salt(("font", i))
                    .desired_width(130.0);
                if ui.add(field).labelled_by(label).changed() {
                    o["font_family"] = json!(family);
                }
                ui.end_row();
                number(ui, &mut o, "font_size", "Tamaño", 48.0, 4.0..=400.0, 0.5);
                number(
                    ui,
                    &mut o,
                    "font_weight",
                    "Grosor",
                    400.0,
                    100.0..=900.0,
                    5.0,
                );
            }
        });
        group(ui, "Animación", |ui| {
            choice(ui, &mut o, "animation_in", "Entrada", &ENTRIES);
            number(
                ui,
                &mut o,
                "animation_in_duration",
                "Duración (s)",
                0.5,
                0.0..=60.0,
                0.05,
            );
            choice(ui, &mut o, "animation_out", "Salida", &EXITS);
            number(
                ui,
                &mut o,
                "animation_out_duration",
                "Duración (s) ",
                0.5,
                0.0..=60.0,
                0.05,
            );
        });

        if o != before {
            self.p["objects"][i] = o;
        }
    }
}
