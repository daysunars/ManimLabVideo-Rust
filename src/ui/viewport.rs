use crate::{actions::Action, canvas, icons::Icon, model::num, scene, widgets, Editor};
use eframe::egui::{self, Color32, Rect, Sense, Stroke};
use serde_json::json;
use std::time::Instant;

impl Editor {
    pub(crate) fn central(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let frame = egui::Frame::new()
            .fill(palette.bg)
            .inner_margin(egui::Margin::same(10));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(!self.code_tab, "Lienzo").clicked() {
                    self.run(Action::ShowCanvas, ui.ctx());
                }
                if ui.selectable_label(self.code_tab, "Código Manim").clicked() {
                    self.run(Action::ShowCode, ui.ctx());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.job.is_some() {
                        if ui.button("Cancelar render").clicked() {
                            self.run(Action::CancelRender, ui.ctx());
                        }
                        ui.label("Renderizando con Manim…");
                        ui.spinner();
                    } else {
                        let label = if self.code_tab {
                            "Ejecutar escena"
                        } else {
                            "Renderizar"
                        };
                        if widgets::action_button(ui, &palette, Icon::Play, label, false)
                            .on_hover_text("Renderizar con Manim (Ctrl+R)")
                            .clicked()
                        {
                            self.run(Action::Render, ui.ctx());
                        }
                        if !self.code_tab
                            && self.rendered.is_some()
                            && ui.button("Volver al lienzo").clicked()
                        {
                            self.invalidate();
                        }
                    }
                });
            });
            ui.add_space(4.0);
            if self.code_tab {
                self.code_editor(ui);
            } else {
                self.stage(ui);
            }
        });
    }

    fn code_editor(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Sincronizar con lienzo").clicked() {
                match scene::import(&self.code, &self.p) {
                    Ok(mut p) => {
                        p["manim_source"] = json!(self.code);
                        self.p = p;
                        self.selected = Some(0);
                        self.code_dirty = true;
                        self.checkpoint();
                        self.code_tab = false;
                    }
                    Err(e) => self.fail(e),
                }
            }
            if ui.button("Regenerar código").clicked() {
                self.code = scene::generate(&self.p).unwrap_or_default();
                self.code_dirty = false;
                self.p.as_object_mut().unwrap().remove("manim_source");
                self.checkpoint();
            }
        });
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let edit = egui::TextEdit::multiline(&mut self.code)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(30);
                if ui.add(edit).changed() {
                    self.code_dirty = true;
                    self.code_edit_at = Some(Instant::now());
                    if let Some(job) = &self.job {
                        job.stop();
                    }
                    self.invalidate();
                }
            });
    }

    fn stage(&mut self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Image, true, "Lienzo de la escena")
        });
        let frame = canvas::frame_rect(area.shrink(8.), &self.p);
        let ctx = ui.ctx().clone();
        if let Some(tex) = self.frame(&ctx) {
            ui.painter().image(
                tex,
                frame,
                Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        } else {
            canvas::draw(ui, &self.p, frame, self.time, self.selected);
        }
        ui.painter().rect_stroke(
            frame,
            0.,
            Stroke::new(1.0_f32, palette.border),
            egui::StrokeKind::Outside,
        );
        if self.p["objects"].as_array().is_some_and(Vec::is_empty) {
            ui.painter().text(
                frame.center(),
                egui::Align2::CENTER_CENTER,
                "Elige un elemento a la izquierda o pulsa Ctrl+K",
                egui::FontId::proportional(16.),
                Color32::from_gray(190),
            );
        }
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                self.selected = canvas::hit(&self.p, frame, pos, self.time);
            }
            // Suelta el foco para que los atajos vuelvan a actuar.
            if let Some(id) = ui.memory(|m| m.focused()) {
                ui.memory_mut(|m| m.surrender_focus(id));
            }
        }
        if response.drag_started() {
            if let Some(pos) = ui.input(|i| i.pointer.press_origin()) {
                if let Some(i) = self.selected {
                    if let Some(o) = self.p["objects"].as_array().and_then(|v| v.get(i)) {
                        let bounds = canvas::selection_bounds(o, frame);
                        let (resize, rotate) = canvas::handles(bounds);
                        if pos.distance(resize) < 14. || pos.distance(rotate) < 14. {
                            self.transform =
                                Some((i, bounds.center(), o.clone(), pos.distance(rotate) < 14.));
                            self.invalidate();
                        }
                    }
                }
                if self.transform.is_none() {
                    if let Some(i) = canvas::hit(&self.p, frame, pos, self.time) {
                        self.selected = Some(i);
                        self.drag = Some((i, pos, self.p["objects"][i]["position"].clone()));
                        self.invalidate();
                    }
                }
            }
        }
        if response.dragged() {
            if let (Some((i, center, old, rotate)), Some(pos)) =
                (&self.transform, response.interact_pointer_pos())
            {
                if *rotate {
                    let v = pos - *center;
                    self.p["objects"][*i]["rotation"] =
                        json!((-v.y.atan2(v.x).to_degrees() as f64 - 90.).rem_euclid(360.));
                } else {
                    let ratio = (pos.distance(*center) / frame.width().max(1.)).max(0.01);
                    let bounds = canvas::selection_bounds(old, frame);
                    let initial = bounds.right_bottom().distance(*center) / frame.width().max(1.);
                    self.p["objects"][*i]["scale"] = json!((num(old, "scale", 1.) * ratio as f64
                        / initial.max(0.001) as f64)
                        .clamp(0.01, 50.));
                }
            }
            if let (Some((i, origin, old)), Some(pos)) =
                (&self.drag, response.interact_pointer_pos())
            {
                let delta = pos - *origin;
                let x = num(old, "x", 0.5) + delta.x as f64 / frame.width() as f64;
                let y = num(old, "y", 0.5) + delta.y as f64 / frame.height() as f64;
                self.p["objects"][*i]["position"] = json!({"x":x.clamp(0.,1.),"y":y.clamp(0.,1.)});
            }
        }
        if response.drag_stopped() {
            self.drag = None;
            self.transform = None;
            self.commit();
        }
    }
}
