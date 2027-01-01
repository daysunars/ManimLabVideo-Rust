//! Catálogo único de comandos: lo comparten menús, atajos y la paleta.
use crate::theme::Theme;
use eframe::egui::{Key, Modifiers};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    New,
    Open,
    Save,
    Export,
    Undo,
    Redo,
    Duplicate,
    Delete,
    Split,
    PlayPause,
    ToStart,
    ToEnd,
    PrevFrame,
    NextFrame,
    PrevSecond,
    NextSecond,
    AddTrack,
    RemoveTrack,
    ZoomIn,
    ZoomOut,
    Render,
    CancelRender,
    ShowCanvas,
    ShowCode,
    Palette,
    Help,
    SetTheme(Theme),
    Add(&'static str),
}

/// Elementos que se pueden insertar: clave interna, nombre y contenido inicial.
pub const KINDS: [(&str, &str, &str); 12] = [
    ("text", "Texto", "Texto"),
    ("equation", "Ecuación", "e^{i\\pi} + 1 = 0"),
    ("graph", "Función", "sin(x)"),
    ("axes", "Ejes", ""),
    ("table", "Tabla", "A"),
    ("point", "Punto", ""),
    ("line", "Recta", ""),
    ("arrow", "Flecha", ""),
    ("vector", "Vector", ""),
    ("circle", "Círculo", ""),
    ("ellipse", "Elipse", ""),
    ("polygon", "Triángulo", ""),
];

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};
const NONE: Modifiers = Modifiers::NONE;

/// El orden importa: las combinaciones con Mayús van antes que las simples.
pub const SHORTCUTS: [(Modifiers, Key, Action); 22] = [
    (CTRL, Key::K, Action::Palette),
    (CTRL, Key::N, Action::New),
    (CTRL, Key::O, Action::Open),
    (CTRL, Key::S, Action::Save),
    (CTRL, Key::E, Action::Export),
    (CTRL, Key::R, Action::Render),
    (CTRL_SHIFT, Key::Z, Action::Redo),
    (CTRL, Key::Z, Action::Undo),
    (CTRL, Key::Y, Action::Redo),
    (CTRL, Key::D, Action::Duplicate),
    (NONE, Key::F1, Action::Help),
    (NONE, Key::Space, Action::PlayPause),
    (Modifiers::SHIFT, Key::ArrowLeft, Action::PrevSecond),
    (Modifiers::SHIFT, Key::ArrowRight, Action::NextSecond),
    (NONE, Key::ArrowLeft, Action::PrevFrame),
    (NONE, Key::ArrowRight, Action::NextFrame),
    (NONE, Key::Home, Action::ToStart),
    (NONE, Key::End, Action::ToEnd),
    (NONE, Key::S, Action::Split),
    (NONE, Key::Delete, Action::Delete),
    (NONE, Key::Minus, Action::ZoomOut),
    (NONE, Key::Plus, Action::ZoomIn),
];

/// Comandos que aparecen en la paleta, además de "Agregar …" por cada elemento.
pub const COMMANDS: [Action; 28] = [
    Action::New,
    Action::Open,
    Action::Save,
    Action::Export,
    Action::Render,
    Action::CancelRender,
    Action::Undo,
    Action::Redo,
    Action::Duplicate,
    Action::Delete,
    Action::Split,
    Action::PlayPause,
    Action::ToStart,
    Action::ToEnd,
    Action::PrevFrame,
    Action::NextFrame,
    Action::PrevSecond,
    Action::NextSecond,
    Action::AddTrack,
    Action::RemoveTrack,
    Action::ZoomIn,
    Action::ZoomOut,
    Action::ShowCanvas,
    Action::ShowCode,
    Action::Help,
    Action::SetTheme(Theme::Dark),
    Action::SetTheme(Theme::Light),
    Action::SetTheme(Theme::Contrast),
];

impl Action {
    pub fn label(self) -> String {
        match self {
            Action::New => "Nuevo proyecto",
            Action::Open => "Abrir proyecto",
            Action::Save => "Guardar",
            Action::Export => "Exportar MP4",
            Action::Undo => "Deshacer",
            Action::Redo => "Rehacer",
            Action::Duplicate => "Duplicar elemento",
            Action::Delete => "Eliminar elemento",
            Action::Split => "Dividir en el cabezal",
            Action::PlayPause => "Reproducir o pausar",
            Action::ToStart => "Ir al inicio",
            Action::ToEnd => "Ir al final",
            Action::PrevFrame => "Fotograma anterior",
            Action::NextFrame => "Fotograma siguiente",
            Action::PrevSecond => "Retroceder un segundo",
            Action::NextSecond => "Avanzar un segundo",
            Action::AddTrack => "Añadir pista",
            Action::RemoveTrack => "Quitar pista seleccionada",
            Action::ZoomIn => "Acercar la línea de tiempo",
            Action::ZoomOut => "Alejar la línea de tiempo",
            Action::Render => "Renderizar con Manim",
            Action::CancelRender => "Cancelar render",
            Action::ShowCanvas => "Ver lienzo",
            Action::ShowCode => "Ver código Manim",
            Action::Palette => "Paleta de comandos",
            Action::Help => "Atajos de teclado",
            Action::SetTheme(t) => return format!("Tema: {}", t.label()),
            Action::Add(kind) => {
                let name = KINDS.iter().find(|k| k.0 == kind).map_or(kind, |k| k.1);
                return format!("Agregar {}", name.to_lowercase());
            }
        }
        .to_owned()
    }

    /// Texto del atajo principal, vacío si no tiene.
    pub fn shortcut(self) -> String {
        let Some((m, key, _)) = SHORTCUTS.iter().find(|s| s.2 == self) else {
            return String::new();
        };
        let mut text = String::new();
        if m.command {
            text.push_str("Ctrl+");
        }
        if m.shift {
            text.push_str("Mayús+");
        }
        text.push_str(match key {
            Key::Space => "Espacio",
            Key::ArrowLeft => "Izquierda",
            Key::ArrowRight => "Derecha",
            Key::Home => "Inicio",
            Key::End => "Fin",
            Key::Delete => "Supr",
            Key::Minus => "-",
            Key::Plus => "+",
            other => other.name(),
        });
        text
    }
}

/// Búsqueda sin distinguir mayúsculas ni tildes; todas las palabras deben aparecer.
pub fn matches(label: &str, query: &str) -> bool {
    let fold = |s: &str| -> String {
        s.to_lowercase()
            .chars()
            .map(|c| match c {
                'á' => 'a',
                'é' => 'e',
                'í' => 'i',
                'ó' => 'o',
                'ú' => 'u',
                other => other,
            })
            .collect()
    };
    let label = fold(label);
    fold(query)
        .split_whitespace()
        .all(|word| label.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_ignores_case_and_accents() {
        assert!(matches("Agregar ecuación", "ECUACION"));
        assert!(matches("Agregar ecuación", "agr ecu"));
        assert!(!matches("Agregar ecuación", "tabla"));
    }
    #[test]
    fn no_duplicated_shortcuts() {
        for (i, a) in SHORTCUTS.iter().enumerate() {
            assert!(!SHORTCUTS[i + 1..].iter().any(|b| a.0 == b.0 && a.1 == b.1));
        }
    }
}
