//! Controles propios. Todos anuncian su nombre a los lectores de pantalla
//! y muestran el foco del teclado.
use crate::{icons::Icon, theme::Palette};
use eframe::egui::{
    self, vec2, Align2, FontId, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType,
};

fn frame(ui: &Ui, rect: egui::Rect, response: &Response) {
    let v = ui.style().interact(response);
    ui.painter().rect(
        rect,
        v.corner_radius,
        v.weak_bg_fill,
        v.bg_stroke,
        StrokeKind::Inside,
    );
}

/// Botón cuadrado de solo icono con nombre accesible y ayuda emergente.
pub fn icon_button(ui: &mut Ui, icon: Icon, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        frame(ui, rect, &response);
        icon.paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
            ui.visuals().text_color(),
        );
    }
    response.on_hover_text(label)
}

/// Botón con icono y texto. `primary` lo rellena con el color de acento.
pub fn action_button(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, primary: bool) -> Response {
    let font = FontId::proportional(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER);
    let size = vec2(galley.size().x + 40.0, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        let fg = if primary {
            let stroke = if response.hovered() || response.has_focus() {
                Stroke::new(2.0_f32, p.text)
            } else {
                Stroke::NONE
            };
            ui.painter()
                .rect(rect, 7.0, p.accent, stroke, StrokeKind::Inside);
            p.on_accent
        } else {
            frame(ui, rect, &response);
            p.text
        };
        icon.paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.left_center() + vec2(17.0, 0.0), vec2(14.0, 14.0)),
            fg,
        );
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter()
            .galley(egui::pos2(rect.left() + 30.0, y), galley, fg);
    }
    response
}

/// Ficha de la biblioteca: icono grande y nombre.
pub fn tile(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 58.0), Sense::click());
    response
        .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, format!("Agregar {label}")));
    if ui.is_rect_visible(rect) {
        frame(ui, rect, &response);
        icon.paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.center() - vec2(0.0, 9.0), vec2(19.0, 19.0)),
            p.accent,
        );
        ui.painter().text(
            rect.center_bottom() - vec2(0.0, 13.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.0),
            p.text,
        );
    }
    response
}

/// Título de panel en mayúsculas discretas.
pub fn section(ui: &mut Ui, p: &Palette, title: &str) {
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .size(11.5)
            .strong()
            .color(p.muted),
    );
}
