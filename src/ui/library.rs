use crate::{
    actions::{Action, KINDS},
    icons::Icon,
    widgets, Editor,
};
use eframe::egui;

impl Editor {
    /// Biblioteca de elementos: un clic inserta en la posición del cabezal.
    pub(crate) fn library(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        egui::SidePanel::left("library")
            .resizable(false)
            .exact_width(180.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                widgets::section(ui, &palette, "Agregar");
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    let width = (ui.available_width() - 6.0) / 2.0;
                    for row in KINDS.chunks(2) {
                        ui.horizontal(|ui| {
                            for &(kind, label, _) in row {
                                let icon = Icon::for_kind(kind);
                                if widgets::tile(ui, &palette, icon, label, width).clicked() {
                                    self.run(Action::Add(kind), ui.ctx());
                                }
                            }
                        });
                    }
                });
            });
    }
}
