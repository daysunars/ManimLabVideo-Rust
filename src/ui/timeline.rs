use crate::{
    actions::Action,
    canvas,
    icons::Icon,
    model::{num, string},
    theme, widgets, Editor,
};
use eframe::egui::{self, vec2, Align2, FontId, Rect, Sense, Stroke, StrokeKind};
use serde_json::json;

const LABEL_W: f32 = 92.0;
const ROW_H: f32 = 34.0;
const RULER_H: f32 = 24.0;

struct Clip {
    index: usize,
    start: f64,
    duration: f64,
    track: String,
    name: String,
    color: egui::Color32,
    icon: Icon,
}

/// Separación entre marcas: la menor "redonda" que deja al menos 70 px.
fn tick_step(duration: f64, width: f32) -> f64 {
    let min = duration * 70.0 / width.max(1.0) as f64;
    [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0]
        .into_iter()
        .find(|&s| s >= min)
        .unwrap_or(300.0)
}

fn timecode(time: f64) -> String {
    let f = (time * 30.).round() as u64;
    format!("{:02}:{:02}:{:02}", f / 1800, (f / 30) % 60, f % 30)
}

impl Editor {
    pub(crate) fn timeline(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("timeline")
            .resizable(true)
            .default_height(236.)
            .min_height(120.)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                self.transport(ui);
                self.tracks(ui);
            });
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        ui.horizontal(|ui| {
            let (icon, label) = if self.playing {
                (Icon::Pause, "Pausar (Espacio)")
            } else {
                (Icon::Play, "Reproducir (Espacio)")
            };
            for (icon, label, action) in [
                (Icon::ToStart, "Ir al inicio (Inicio)", Action::ToStart),
                (icon, label, Action::PlayPause),
                (Icon::ToEnd, "Ir al final (Fin)", Action::ToEnd),
            ] {
                if widgets::icon_button(ui, icon, label).clicked() {
                    self.run(action, ui.ctx());
                }
            }
            ui.label(
                egui::RichText::new(timecode(self.time))
                    .monospace()
                    .size(16.0)
                    .color(palette.highlight),
            );
            ui.label(
                egui::RichText::new(format!("/ {}", timecode(self.duration())))
                    .monospace()
                    .color(palette.muted),
            );
            ui.separator();
            if widgets::action_button(ui, &palette, Icon::Split, "Dividir", false)
                .on_hover_text("Dividir el bloque en el cabezal (S)")
                .clicked()
            {
                self.run(Action::Split, ui.ctx());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::Plus, "Acercar (+)").clicked() {
                    self.run(Action::ZoomIn, ui.ctx());
                }
                ui.label(
                    egui::RichText::new(format!("Zoom {:.0} %", self.zoom * 100.0))
                        .color(palette.muted),
                );
                if widgets::icon_button(ui, Icon::Minus, "Alejar (-)").clicked() {
                    self.run(Action::ZoomOut, ui.ctx());
                }
                ui.separator();
                if ui
                    .button("Quitar pista")
                    .on_hover_text("Elimina la pista seleccionada y sus bloques")
                    .clicked()
                {
                    self.run(Action::RemoveTrack, ui.ctx());
                }
                if ui.button("Nueva pista").clicked() {
                    self.run(Action::AddTrack, ui.ctx());
                }
            });
        });
    }

    fn tracks(&mut self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        let tracks: Vec<String> = self.p["tracks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t.as_str().unwrap_or("Pista").to_owned())
            .collect();
        let clips: Vec<Clip> = self.p["objects"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(index, o)| Clip {
                index,
                start: num(o, "start", 0.),
                duration: num(o, "duration", 1.),
                track: string(o, "track", "").to_owned(),
                name: string(o, "name", "Objeto").to_owned(),
                color: canvas::color(string(o, "clip_color", string(o, "color", "#65d6ff"))),
                icon: Icon::for_kind(string(o, "kind", "")),
            })
            .collect();
        let duration = self.duration();
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let w = (ui.available_width() - LABEL_W - 8.0).max(200.) * self.zoom;
                let (rect, response) = ui.allocate_exact_size(
                    vec2(w + LABEL_W, RULER_H + ROW_H * tracks.len() as f32),
                    Sense::click_and_drag(),
                );
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8., palette.bg);
                let x0 = rect.left() + LABEL_W;
                let x_at = |t: f64| x0 + (t / duration) as f32 * w;
                let t_at = |x: f32| (((x - x0) / w) as f64 * duration).clamp(0., duration);

                let step = tick_step(duration, w);
                for n in 0..=(duration / step).floor() as usize {
                    let t = n as f64 * step;
                    let x = x_at(t);
                    painter.vline(x, rect.y_range(), Stroke::new(1.0_f32, palette.surface));
                    painter.text(
                        egui::pos2(x + 4., rect.top() + 5.),
                        Align2::LEFT_TOP,
                        format!("{}s", (t * 100.).round() / 100.),
                        FontId::proportional(11.),
                        palette.muted,
                    );
                }

                for (row, track) in tracks.iter().enumerate() {
                    let y = rect.top() + RULER_H + row as f32 * ROW_H;
                    let label =
                        Rect::from_min_size(egui::pos2(rect.left(), y), vec2(LABEL_W, ROW_H));
                    let active = self.track_selected.as_deref() == Some(track.as_str());
                    let header = ui.interact(label, ui.id().with(("track", row)), Sense::click());
                    header.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::SelectableLabel,
                            true,
                            active,
                            track,
                        )
                    });
                    if active || header.hovered() || header.has_focus() {
                        painter.rect_filled(label.shrink(2.0), 6., palette.hover);
                    }
                    if active {
                        painter.rect_filled(
                            Rect::from_min_size(label.min + vec2(2., 6.), vec2(4., ROW_H - 12.)),
                            2.,
                            palette.accent,
                        );
                    }
                    painter.text(
                        label.left_center() + vec2(12., 0.),
                        Align2::LEFT_CENTER,
                        track,
                        FontId::proportional(12.5),
                        palette.text,
                    );
                    if header.clicked() {
                        self.track_selected = Some(track.clone());
                    }
                    painter.hline(
                        rect.x_range(),
                        y + ROW_H,
                        Stroke::new(1.0_f32, palette.surface),
                    );

                    for clip in clips.iter().filter(|c| &c.track == track) {
                        let i = clip.index;
                        let left = x_at(clip.start);
                        let block = Rect::from_min_max(
                            egui::pos2(left, y + 4.),
                            egui::pos2(
                                x_at(clip.start + clip.duration).max(left + 8.),
                                y + ROW_H - 4.,
                            ),
                        );
                        let id =
                            ui.interact(block, ui.id().with(("clip", i)), Sense::click_and_drag());
                        let selected = self.selected == Some(i);
                        id.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel,
                                true,
                                selected,
                                format!(
                                    "{}, de {:.1} a {:.1} segundos",
                                    clip.name,
                                    clip.start,
                                    clip.start + clip.duration
                                ),
                            )
                        });
                        let fg = theme::readable_on(clip.color);
                        painter.rect(
                            block,
                            7.,
                            clip.color,
                            // El borde mantiene la silueta si el color se parece al fondo.
                            Stroke::new(1.0_f32, palette.muted),
                            StrokeKind::Inside,
                        );
                        if selected || id.has_focus() {
                            painter.rect_stroke(
                                block.expand(2.),
                                8.,
                                Stroke::new(2.5_f32, palette.highlight),
                                StrokeKind::Inside,
                            );
                        }
                        let inside = painter.with_clip_rect(block.shrink(2.).intersect(rect));
                        clip.icon.paint(
                            &inside,
                            Rect::from_center_size(
                                block.left_center() + vec2(14., 0.),
                                vec2(12., 12.),
                            ),
                            fg,
                        );
                        inside.text(
                            block.left_center() + vec2(26., 0.),
                            Align2::LEFT_CENTER,
                            &clip.name,
                            FontId::proportional(12.5),
                            fg,
                        );
                        // Asa visible para cambiar la duración.
                        if selected || id.hovered() {
                            inside.vline(
                                block.right() - 5.,
                                block.y_range().shrink(5.),
                                Stroke::new(2.0_f32, fg),
                            );
                        }
                        if let Some(pos) = id.hover_pos() {
                            ui.ctx().set_cursor_icon(if pos.x > block.right() - 10. {
                                egui::CursorIcon::ResizeHorizontal
                            } else {
                                egui::CursorIcon::Grab
                            });
                        }
                        if id.clicked() {
                            self.selected = Some(i);
                            self.track_selected = Some(track.clone());
                        }
                        if id.drag_started() {
                            if let Some(origin) = ui.input(|input| input.pointer.press_origin()) {
                                let resize = origin.x > block.right() - 10.;
                                self.clip_drag =
                                    Some((i, origin, clip.start, clip.duration, resize));
                                self.selected = Some(i);
                            }
                        }
                        if id.dragged() {
                            if let (Some((idx, origin, s, d, resize)), Some(pos)) =
                                (self.clip_drag, id.interact_pointer_pos())
                            {
                                if idx == i {
                                    // Desplazamiento total desde el punto de agarre.
                                    let delta = (pos.x - origin.x) as f64 / w as f64 * duration;
                                    if resize {
                                        self.p["objects"][i]["duration"] =
                                            json!((d + delta).max(0.01));
                                    } else {
                                        self.p["objects"][i]["start"] =
                                            json!((s + delta).clamp(0., (duration - d).max(0.)));
                                    }
                                }
                            }
                        }
                        if id.drag_stopped() {
                            self.clip_drag = None;
                            self.commit();
                        }
                    }
                }

                let x = x_at(self.time);
                painter.vline(x, rect.y_range(), Stroke::new(2.0_f32, palette.highlight));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(x - 6., rect.top()),
                        egui::pos2(x + 6., rect.top()),
                        egui::pos2(x, rect.top() + 9.),
                    ],
                    palette.highlight,
                    Stroke::NONE,
                ));
                if response.clicked() || response.dragged() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if pos.y < rect.top() + RULER_H && pos.x >= x0 {
                            self.seek(t_at(pos.x));
                        }
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ruler_and_timecode() {
        assert_eq!(tick_step(10.0, 1000.0), 1.0);
        assert_eq!(tick_step(600.0, 700.0), 60.0);
        assert_eq!(timecode(3.8), "00:03:24");
    }
}
