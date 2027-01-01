//! Identidad visual "Pizarra": tres temas con contraste verificado por pruebas.
use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Contrast,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub highlight: Color32,
    pub danger: Color32,
}

const fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Palette {
    /// `color` si se distingue sobre el panel (3:1 en gráficos); si no, el del texto.
    pub fn visible_on_panel(&self, color: Color32) -> Color32 {
        if contrast(color, self.panel) >= 3.0 {
            color
        } else {
            self.text
        }
    }
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Dark, Theme::Light, Theme::Contrast];

    pub fn label(self) -> &'static str {
        match self {
            Theme::Dark => "Oscuro",
            Theme::Light => "Claro",
            Theme::Contrast => "Alto contraste",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::Contrast => "contrast",
        }
    }
    pub fn from_key(s: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|t| t.key() == s)
            .unwrap_or_default()
    }
    pub fn palette(self) -> Palette {
        match self {
            Theme::Dark => Palette {
                bg: rgb(0x0f1218),
                panel: rgb(0x161a23),
                surface: rgb(0x212735),
                hover: rgb(0x2c3447),
                border: rgb(0x333c50),
                text: rgb(0xeef1f7),
                muted: rgb(0xa3adc0),
                accent: rgb(0x58c4dd),
                on_accent: rgb(0x06141a),
                highlight: rgb(0xffd166),
                danger: rgb(0xff8a82),
            },
            Theme::Light => Palette {
                bg: rgb(0xe9ecf3),
                panel: rgb(0xffffff),
                surface: rgb(0xeef1f7),
                hover: rgb(0xdde3ee),
                border: rgb(0xc3cad9),
                text: rgb(0x141824),
                muted: rgb(0x4a5366),
                accent: rgb(0x0a6880),
                on_accent: rgb(0xffffff),
                highlight: rgb(0x855400),
                danger: rgb(0xa8201a),
            },
            Theme::Contrast => Palette {
                bg: rgb(0x000000),
                panel: rgb(0x000000),
                surface: rgb(0x101010),
                hover: rgb(0x2a2a2a),
                border: rgb(0x9a9a9a),
                text: rgb(0xffffff),
                muted: rgb(0xe4e4e4),
                accent: rgb(0x7fe7ff),
                on_accent: rgb(0x000000),
                highlight: rgb(0xffe600),
                danger: rgb(0xff9d96),
            },
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let p = self.palette();
        ctx.set_theme(if self == Theme::Light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        ctx.all_styles_mut(|s| {
            let mut v = if self == Theme::Light {
                egui::Visuals::light()
            } else {
                egui::Visuals::dark()
            };
            v.panel_fill = p.panel;
            v.window_fill = p.panel;
            v.window_stroke = Stroke::new(1.0_f32, p.border);
            v.window_corner_radius = CornerRadius::same(12);
            v.menu_corner_radius = CornerRadius::same(10);
            v.extreme_bg_color = p.bg;
            v.code_bg_color = p.bg;
            v.faint_bg_color = p.surface;
            v.selection.bg_fill = p.accent;
            v.selection.stroke = Stroke::new(1.5_f32, p.on_accent);
            v.hyperlink_color = p.accent;
            v.warn_fg_color = p.highlight;
            v.error_fg_color = p.danger;
            let outline = if self == Theme::Contrast {
                Stroke::new(1.0_f32, p.border)
            } else {
                Stroke::NONE
            };
            for (w, fill, stroke) in [
                (&mut v.widgets.noninteractive, p.panel, outline),
                (&mut v.widgets.inactive, p.surface, outline),
                // El borde marca a la vez el paso del ratón y el foco del teclado.
                (
                    &mut v.widgets.hovered,
                    p.hover,
                    Stroke::new(1.5_f32, p.accent),
                ),
                (
                    &mut v.widgets.active,
                    p.hover,
                    Stroke::new(2.0_f32, p.highlight),
                ),
                (&mut v.widgets.open, p.hover, outline),
            ] {
                w.bg_fill = fill;
                w.weak_bg_fill = fill;
                w.bg_stroke = stroke;
                w.fg_stroke = Stroke::new(1.2_f32, p.text);
                w.corner_radius = CornerRadius::same(7);
                w.expansion = 0.0;
            }
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
            v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
            s.visuals = v;
            s.spacing.item_spacing = egui::vec2(8.0, 7.0);
            s.spacing.button_padding = egui::vec2(10.0, 5.0);
            s.spacing.interact_size.y = 30.0;
            s.spacing.menu_margin = egui::Margin::same(8);
            s.interaction.selectable_labels = false;
            s.animation_time = 0.08;
            s.text_styles = [
                (TextStyle::Heading, FontId::proportional(17.0)),
                (TextStyle::Body, FontId::proportional(14.0)),
                (TextStyle::Button, FontId::proportional(14.0)),
                (TextStyle::Small, FontId::proportional(12.0)),
                (TextStyle::Monospace, FontId::monospace(13.5)),
            ]
            .into();
        });
    }
}

fn luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// Relación de contraste WCAG 2.x.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Blanco o negro, el que mejor se lea sobre `background`.
pub fn readable_on(background: Color32) -> Color32 {
    if contrast(Color32::BLACK, background) >= contrast(Color32::WHITE, background) {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_meets_wcag_aa() {
        for theme in Theme::ALL {
            let p = theme.palette();
            for bg in [p.bg, p.panel, p.surface, p.hover] {
                for fg in [p.text, p.muted, p.accent, p.highlight, p.danger] {
                    assert!(contrast(fg, bg) >= 4.5, "{theme:?}: {fg:?} sobre {bg:?}");
                }
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5, "{theme:?}");
        }
    }
    #[test]
    fn clip_labels_stay_readable() {
        for v in 0..=255u8 {
            let bg = Color32::from_gray(v);
            assert!(contrast(readable_on(bg), bg) >= 4.5);
        }
    }
    #[test]
    fn element_icons_never_vanish() {
        for theme in Theme::ALL {
            let p = theme.palette();
            for color in [p.panel, Color32::WHITE, Color32::BLACK] {
                assert!(contrast(p.visible_on_panel(color), p.panel) >= 3.0);
            }
        }
    }
    #[test]
    fn theme_keys_roundtrip() {
        for theme in Theme::ALL {
            assert_eq!(Theme::from_key(theme.key()), theme);
        }
    }
}
