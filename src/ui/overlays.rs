//! Capas flotantes: paleta de comandos, ayuda de atajos y avisos.
use crate::{
    actions::{self, Action, COMMANDS, KINDS},
    icons::Icon,
    widgets, Editor,
};
use eframe::egui::{self, vec2, Align2, Key, Modifiers, RichText};
use std::time::Duration;

const NOTICE_TIME: Duration = Duration::from_secs(5);

impl Editor {
    pub(crate) fn overlays(&mut self, ctx: &egui::Context) {
        self.command_palette(ctx);
        self.shortcut_help(ctx);
        self.notice_card(ctx);
    }

    fn command_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
            return;
        }
        let palette = self.theme.palette();
        let (up, down, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        let mut chosen = None;
        let modal = egui::Modal::new(egui::Id::new("palette")).show(ctx, |ui| {
            ui.set_width(440.0);
            let field = egui::TextEdit::singleline(&mut self.palette_query)
                .hint_text("Escribe un comando…")
                .desired_width(f32::INFINITY);
            let field = ui.add(field);
            field.request_focus();
            if field.changed() {
                self.palette_index = 0;
            }
            let found: Vec<Action> = KINDS
                .iter()
                .map(|k| Action::Add(k.0))
                .chain(COMMANDS)
                .filter(|a| actions::matches(&a.label(), &self.palette_query))
                .collect();
            if found.is_empty() {
                ui.label(RichText::new("Sin resultados").color(palette.muted));
                return;
            }
            if down {
                self.palette_index = (self.palette_index + 1) % found.len();
            }
            if up {
                self.palette_index = (self.palette_index + found.len() - 1) % found.len();
            }
            self.palette_index = self.palette_index.min(found.len() - 1);
            if enter {
                chosen = Some(found[self.palette_index]);
            }
            egui::ScrollArea::vertical()
                .max_height(340.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (n, action) in found.iter().enumerate() {
                        let button = egui::Button::new(action.label())
                            .shortcut_text(action.shortcut())
                            .selected(n == self.palette_index)
                            .min_size(vec2(ui.available_width(), 30.0));
                        let response = ui.add(button);
                        if n == self.palette_index && (up || down) {
                            response.scroll_to_me(None);
                        }
                        if response.clicked() {
                            chosen = Some(*action);
                        }
                    }
                });
        });
        if modal.should_close() {
            self.palette_open = false;
        }
        if let Some(action) = chosen {
            self.palette_open = false;
            self.run(action, ctx);
        }
    }

    fn shortcut_help(&mut self, ctx: &egui::Context) {
        if !self.help_open {
            return;
        }
        let palette = self.theme.palette();
        let close = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1));
        let modal = egui::Modal::new(egui::Id::new("help")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading("Atajos de teclado");
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height(ctx.screen_rect().height() - 160.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    egui::Grid::new("shortcuts")
                        .num_columns(2)
                        .spacing(vec2(32.0, 6.0))
                        .striped(true)
                        .show(ui, |ui| {
                            let row = |ui: &mut egui::Ui, what: &str, keys: &str| {
                                ui.label(what);
                                ui.label(RichText::new(keys).monospace().color(palette.accent));
                                ui.end_row();
                            };
                            let palette_keys = Action::Palette.shortcut();
                            row(ui, &Action::Palette.label(), &palette_keys);
                            for action in COMMANDS {
                                let keys = action.shortcut();
                                if !keys.is_empty() {
                                    row(ui, &action.label(), &keys);
                                }
                            }
                            row(ui, "Quitar la selección", "Esc");
                            row(ui, "Moverse entre controles", "Tab");
                            row(ui, "Tamaño de la interfaz", "Ctrl + / Ctrl -");
                        });
                });
        });
        if close || modal.should_close() {
            self.help_open = false;
        }
    }

    fn notice_card(&mut self, ctx: &egui::Context) {
        let Some(notice) = &self.notice else {
            return;
        };
        let age = notice.at.elapsed();
        if !notice.error {
            if age >= NOTICE_TIME {
                self.notice = None;
                return;
            }
            ctx.request_repaint_after(NOTICE_TIME - age);
        }
        let palette = self.theme.palette();
        let (color, title) = if notice.error {
            (palette.danger, "Error")
        } else {
            (palette.accent, "Aviso")
        };
        let mut close = false;
        egui::Area::new(egui::Id::new("notice"))
            .anchor(Align2::CENTER_TOP, vec2(0.0, 108.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .stroke(egui::Stroke::new(1.5_f32, color))
                    .show(ui, |ui| {
                        ui.set_width(420.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(title).strong().color(color));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    close =
                                        widgets::icon_button(ui, Icon::Close, "Cerrar").clicked();
                                },
                            );
                        });
                        egui::ScrollArea::vertical()
                            .max_height(220.0)
                            .show(ui, |ui| {
                                ui.add(egui::Label::new(&notice.text).selectable(true).wrap());
                            });
                    });
            });
        if close {
            self.notice = None;
        }
    }
}
