use crate::{actions::Action, icons::Icon, model::string, theme::Theme, widgets, Editor};
use eframe::egui::{self, Align, Layout, RichText};
use serde_json::json;

impl Editor {
    fn menu_item(&mut self, ui: &mut egui::Ui, action: Action) {
        let button = egui::Button::new(action.label()).shortcut_text(action.shortcut());
        if ui.add(button).clicked() {
            ui.close_menu();
            self.run(action, ui.ctx());
        }
    }

    pub(crate) fn toolbar(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let frame = egui::Frame::new()
            .fill(palette.panel)
            .inner_margin(egui::Margin::symmetric(12, 8));
        egui::TopBottomPanel::top("top")
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Marca: una curva sobre una placa de acento.
                    let (mark, _) =
                        ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                    ui.painter().rect_filled(mark, 8.0, palette.accent);
                    Icon::Graph.paint(ui.painter(), mark.shrink(5.0), palette.on_accent);
                    ui.menu_button("Archivo", |ui| {
                        for action in [Action::New, Action::Open, Action::Save, Action::Export] {
                            self.menu_item(ui, action);
                        }
                    });
                    ui.menu_button("Vista", |ui| {
                        ui.label(RichText::new("Tema").small().color(palette.muted));
                        for theme in Theme::ALL {
                            if ui.radio(self.theme == theme, theme.label()).clicked() {
                                self.run(Action::SetTheme(theme), ui.ctx());
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        ui.label(
                            RichText::new("Tamaño de interfaz")
                                .small()
                                .color(palette.muted),
                        );
                        ui.horizontal(|ui| {
                            let zoom = ui.ctx().zoom_factor();
                            if widgets::icon_button(ui, Icon::Minus, "Reducir (Ctrl+-)").clicked() {
                                ui.ctx().set_zoom_factor((zoom - 0.1).max(0.7));
                            }
                            if ui.button(format!("{:.0} %", zoom * 100.0)).clicked() {
                                ui.ctx().set_zoom_factor(1.0);
                            }
                            if widgets::icon_button(ui, Icon::Plus, "Ampliar (Ctrl++)").clicked() {
                                ui.ctx().set_zoom_factor((zoom + 0.1).min(2.0));
                            }
                        });
                    });
                    ui.separator();
                    let name = string(&self.p, "name", "Proyecto").to_owned();
                    ui.add(egui::Label::new(RichText::new(name).strong()).truncate());
                    if self.path.is_some() && self.dirty() {
                        ui.label(
                            RichText::new("• cambios sin guardar")
                                .small()
                                .color(palette.highlight),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::action_button(ui, &palette, Icon::ToEnd, "Exportar MP4", true)
                            .on_hover_text(Action::Export.shortcut())
                            .clicked()
                        {
                            self.run(Action::Export, ui.ctx());
                        }
                        if widgets::icon_button(ui, Icon::Help, "Atajos de teclado (F1)").clicked()
                        {
                            self.run(Action::Help, ui.ctx());
                        }
                        if widgets::icon_button(ui, Icon::Search, "Buscar comandos (Ctrl+K)")
                            .clicked()
                        {
                            self.run(Action::Palette, ui.ctx());
                        }
                        ui.separator();
                        ui.add_enabled_ui(!self.redo.is_empty(), |ui| {
                            if widgets::icon_button(ui, Icon::Redo, "Rehacer (Ctrl+Y)").clicked() {
                                self.run(Action::Redo, ui.ctx());
                            }
                        });
                        let can_undo = !self.undo.is_empty() || self.p != self.snapshot;
                        ui.add_enabled_ui(can_undo, |ui| {
                            if widgets::icon_button(ui, Icon::Undo, "Deshacer (Ctrl+Z)").clicked() {
                                self.run(Action::Undo, ui.ctx());
                            }
                        });
                        ui.separator();
                        self.format_picker(ui);
                    });
                });
            });
    }

    fn format_picker(&mut self, ui: &mut egui::Ui) {
        let mut format = string(&self.p, "format", "youtube").to_owned();
        let label = |f: &str| {
            if f == "vertical" {
                "Vertical 9:16"
            } else {
                "YouTube 16:9"
            }
        };
        egui::ComboBox::from_id_salt("format")
            .selected_text(label(&format))
            .show_ui(ui, |ui| {
                for f in ["youtube", "vertical"] {
                    ui.selectable_value(&mut format, f.into(), label(f));
                }
            });
        if format != string(&self.p, "format", "youtube") {
            let vertical = format == "vertical";
            self.p["format"] = json!(format);
            self.p["width"] = json!(if vertical { 1080 } else { 1920 });
            self.p["height"] = json!(if vertical { 1920 } else { 1080 });
            self.checkpoint();
        }
    }
}
