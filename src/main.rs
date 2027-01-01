mod actions;
mod canvas;
mod icons;
mod model;
mod render;
mod scene;
mod theme;
mod ui;
mod widgets;

use actions::{Action, KINDS, SHORTCUTS};
use eframe::egui::{self, Modifiers, Pos2};
use model::{num, string, Project};
use serde_json::{json, Value};
use std::{path::PathBuf, time::Instant};
use theme::Theme;

fn main() -> eframe::Result {
    if let Some(path) = std::env::args_os().nth(1) {
        if path == "--smoke-render" {
            let output = std::env::args_os()
                .nth(2)
                .expect("Indica el archivo MP4 de salida");
            let source = scene::generate(&model::new_project()).expect("Generación de escena");
            let job = render::Job::start(source, 640, 360, None);
            match job.rx.recv().expect("Proceso de render") {
                Ok(r) => {
                    std::fs::copy(&r.video, output).expect("Guardar video");
                    println!("Render completado: {} fotogramas", r.frames.len());
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("manimlab-video")
            .with_inner_size([1360., 850.])
            .with_min_inner_size([960., 600.]),
        ..Default::default()
    };
    eframe::run_native(
        "Manim Editor",
        options,
        Box::new(|cc| Ok(Box::new(Editor::new(cc)))),
    )
}

const THEME_KEY: &str = "theme";

/// Aviso breve en pantalla. Los errores permanecen hasta que se cierran.
struct Notice {
    text: String,
    error: bool,
    at: Instant,
}

struct Editor {
    p: Project,
    path: Option<PathBuf>,
    selected: Option<usize>,
    time: f64,
    playing: bool,
    last: Instant,
    undo: Vec<Project>,
    redo: Vec<Project>,
    /// Último estado confirmado en el historial.
    snapshot: Project,
    /// Último estado guardado en disco.
    saved: Project,
    code: String,
    code_dirty: bool,
    code_edit_at: Option<Instant>,
    code_tab: bool,
    notice: Option<Notice>,
    job: Option<render::Job>,
    rendered: Option<render::Rendered>,
    export: Option<PathBuf>,
    texture: Option<egui::TextureHandle>,
    frame_index: Option<usize>,
    zoom: f32,
    track_selected: Option<String>,
    drag: Option<(usize, Pos2, Value)>,
    transform: Option<(usize, Pos2, Value, bool)>,
    clip_drag: Option<(usize, Pos2, f64, f64, bool)>,
    theme: Theme,
    palette_open: bool,
    palette_query: String,
    palette_index: usize,
    help_open: bool,
}

impl Default for Editor {
    fn default() -> Self {
        let p = model::new_project();
        let code = scene::generate(&p).unwrap_or_default();
        Self {
            snapshot: p.clone(),
            saved: p.clone(),
            p,
            path: None,
            selected: Some(0),
            time: 3.8,
            playing: false,
            last: Instant::now(),
            undo: vec![],
            redo: vec![],
            code,
            code_dirty: false,
            code_edit_at: None,
            code_tab: false,
            notice: None,
            job: None,
            rendered: None,
            export: None,
            texture: None,
            frame_index: None,
            zoom: 1.,
            track_selected: None,
            drag: None,
            transform: None,
            clip_drag: None,
            theme: Theme::default(),
            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            help_open: false,
        }
    }
}

impl Editor {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = cc
            .storage
            .and_then(|s| s.get_string(THEME_KEY))
            .map(|k| Theme::from_key(&k))
            .unwrap_or_default();
        theme.apply(&cc.egui_ctx);
        Self {
            theme,
            ..Default::default()
        }
    }
    fn info(&mut self, text: impl Into<String>) {
        self.notice = Some(Notice {
            text: text.into(),
            error: false,
            at: Instant::now(),
        });
    }
    fn fail(&mut self, text: impl Into<String>) {
        self.notice = Some(Notice {
            text: text.into(),
            error: true,
            at: Instant::now(),
        });
    }
    fn duration(&self) -> f64 {
        num(&self.p, "duration", 10.).max(0.1)
    }
    fn dirty(&self) -> bool {
        self.code_dirty || self.p != self.saved
    }
    fn invalidate(&mut self) {
        self.rendered = None;
        self.texture = None;
        self.frame_index = None;
    }
    fn checkpoint(&mut self) {
        if self.p != self.snapshot {
            if self.job.take().is_some() {
                self.export = None;
            }
            self.undo.push(self.snapshot.clone());
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
            // Regenerate sources that were produced by this editor. Keep custom
            // source intact and make the divergence visible to the user.
            let source = self.p["manim_source"].as_str().map(str::to_owned);
            if let Some(source) = source {
                let generated = scene::generate(&self.snapshot).ok();
                if generated.as_deref() == Some(source.as_str()) {
                    self.p.as_object_mut().unwrap().remove("manim_source");
                    self.code_dirty = false;
                } else if self.p["objects"] != self.snapshot["objects"] {
                    self.info("El código personalizado se conserva. Usa Regenerar código para incorporar los cambios del lienzo.");
                }
            }
            self.snapshot = self.p.clone();
            self.invalidate();
            if !self.code_dirty && self.p.get("manim_source").is_none() {
                if let Ok(s) = scene::generate(&self.p) {
                    self.code = s;
                }
            }
        }
    }
    /// Confirma los cambios en curso como un solo paso del historial.
    fn commit(&mut self) {
        if self.p != self.snapshot {
            self.extend_duration();
            self.checkpoint();
        }
    }
    fn extend_duration(&mut self) {
        let d = self.p["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| num(o, "start", 0.) + num(o, "duration", 0.))
            .fold(self.duration(), f64::max);
        // Solo si crece: reescribir "10" como "10.0" contaría como cambio.
        if d > self.duration() {
            self.p["duration"] = json!(d);
        }
    }
    fn restore(&mut self, redo: bool) {
        self.commit();
        let next = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some(p) = next {
            if redo {
                self.undo.push(self.p.clone());
            } else {
                self.redo.push(self.p.clone());
            }
            self.p = p;
            self.snapshot = self.p.clone();
            self.selected = None;
            self.code_dirty = false;
            self.code = self.p["manim_source"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| scene::generate(&self.p).unwrap_or_default());
            self.invalidate();
        }
    }
    fn replace(&mut self, p: Project, path: Option<PathBuf>) {
        if let Some(j) = self.job.take() {
            j.stop();
        }
        self.p = p;
        self.path = path;
        self.selected = if self.p["objects"].as_array().is_some_and(|v| !v.is_empty()) {
            Some(0)
        } else {
            None
        };
        self.time = 0.;
        self.playing = false;
        self.undo.clear();
        self.redo.clear();
        self.snapshot = self.p.clone();
        self.saved = self.p.clone();
        self.code_dirty = false;
        self.code_edit_at = None;
        self.code = self.p["manim_source"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| scene::generate(&self.p).unwrap_or_default());
        self.invalidate();
    }
    fn confirm_discard(&self) -> bool {
        !self.dirty()
            || rfd::MessageDialog::new()
                .set_title("Cambios sin guardar")
                .set_description("Se perderán los cambios sin guardar. ¿Continuar?")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    fn open(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Manim Editor", &["manimproj", "json"])
            .pick_file()
        {
            match model::load(&path) {
                Ok(p) => self.replace(p, Some(path)),
                Err(e) => self.fail(e),
            }
        }
    }
    fn save(&mut self) {
        self.commit();
        let path = self.path.clone().or_else(|| {
            rfd::FileDialog::new()
                .set_file_name("proyecto.manimproj")
                .add_filter("Manim Editor", &["manimproj"])
                .save_file()
        });
        if let Some(path) = path {
            if self.code_dirty {
                self.p["manim_source"] = json!(self.code);
            }
            self.p["name"] = json!(path.file_stem().unwrap_or_default().to_string_lossy());
            // Guardar no es una edición: no debe invalidar el video renderizado.
            self.snapshot = self.p.clone();
            match model::save(&path, &self.p) {
                Ok(()) => {
                    self.path = Some(path);
                    self.saved = self.p.clone();
                    self.code_dirty = false;
                    self.info("Proyecto guardado");
                }
                Err(e) => self.fail(e),
            }
        }
    }
    fn export(&mut self) {
        self.commit();
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("video.mp4")
            .add_filter("MP4", &["mp4"])
            .save_file()
        else {
            return;
        };
        if let Some(r) = &self.rendered {
            match std::fs::copy(&r.video, &path) {
                Ok(_) => self.info(format!("Video exportado: {}", path.display())),
                Err(e) => self.fail(e.to_string()),
            }
        } else {
            self.start_render(Some(path));
        }
    }
    fn start_render(&mut self, export: Option<PathBuf>) {
        self.code_edit_at = None;
        if self.job.is_some() {
            return;
        }
        let source = if self.code_dirty || self.p.get("manim_source").is_some() {
            self.code.clone()
        } else {
            match scene::generate(&self.p) {
                Ok(s) => s,
                Err(e) => {
                    self.fail(e);
                    return;
                }
            }
        };
        let config = self
            .path
            .as_ref()
            .and_then(|p| p.parent())
            .map(|p| p.join("manim.cfg"))
            .filter(|p| p.is_file());
        self.job = Some(render::Job::start(
            source,
            num(&self.p, "width", 1920.) as u32,
            num(&self.p, "height", 1080.) as u32,
            config,
        ));
        self.export = export;
        self.playing = false;
        self.notice = None;
    }
    fn add(&mut self, kind: &str) {
        let Some(&(_, label, expr)) = KINDS.iter().find(|k| k.0 == kind) else {
            return;
        };
        self.commit();
        let name = match kind {
            "text" | "equation" => expr,
            "graph" => "Gráfica",
            _ => label,
        };
        // Con el cabezal al final el bloque quedaría sin duración visible.
        let start = self.time.min((self.duration() - 1.).max(0.));
        let i = model::add(&mut self.p, kind, name, expr, start);
        self.selected = Some(i);
        self.time = self.time.max(start);
        self.code_tab = false;
        self.commit();
    }
    fn duplicate(&mut self) {
        if let Some(i) = self.selected {
            if let Some(mut o) = self.p["objects"].as_array().and_then(|v| v.get(i)).cloned() {
                o["name"] = json!(format!("{} (copia)", string(&o, "name", "Objeto")));
                o["position"]["x"] = json!((num(&o["position"], "x", 0.5) + 0.025).min(0.95));
                o["position"]["y"] = json!((num(&o["position"], "y", 0.5) + 0.025).min(0.95));
                o.as_object_mut().unwrap().remove("manim_variable");
                self.p["objects"].as_array_mut().unwrap().insert(i + 1, o);
                self.selected = Some(i + 1);
                self.checkpoint();
            }
        }
    }
    fn delete(&mut self) {
        if let Some(i) = self.selected {
            let v = self.p["objects"].as_array_mut().unwrap();
            if i < v.len() {
                v.remove(i);
                self.selected = if v.is_empty() {
                    None
                } else {
                    Some(i.min(v.len() - 1))
                };
                self.checkpoint();
            }
        }
    }
    fn split(&mut self) {
        if let Some(i) = self.selected {
            if let Some(n) = model::split(&mut self.p, i, self.time) {
                self.selected = Some(n);
                self.checkpoint();
                return;
            }
        }
        self.info("Coloca el cabezal dentro del bloque seleccionado");
    }
    fn track_add(&mut self) {
        let mut n = 1;
        let tracks = self.p["tracks"].as_array_mut().unwrap();
        while tracks.contains(&json!(format!("Pista {n}"))) {
            n += 1;
        }
        tracks.push(json!(format!("Pista {n}")));
        self.checkpoint();
    }
    fn track_remove(&mut self) {
        let tracks = self.p["tracks"].as_array().unwrap();
        if tracks.len() <= 1 {
            self.info("Debe quedar al menos una pista");
            return;
        }
        let Some(name) = self.track_selected.clone() else {
            self.info("Selecciona una pista en la línea de tiempo");
            return;
        };
        let index = tracks.iter().position(|v| v == &name);
        if let Some(i) = index {
            self.p["tracks"].as_array_mut().unwrap().remove(i);
            self.p["objects"]
                .as_array_mut()
                .unwrap()
                .retain(|o| o["track"] != name);
            self.selected = None;
            self.track_selected = None;
            self.checkpoint();
        }
    }
    fn seek(&mut self, time: f64) {
        self.time = time.clamp(0., self.duration());
        self.playing = false;
    }
    fn run(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New => {
                if self.confirm_discard() {
                    self.replace(model::new_project(), None);
                }
            }
            Action::Open => self.open(),
            Action::Save => self.save(),
            Action::Export => self.export(),
            Action::Undo => self.restore(false),
            Action::Redo => self.restore(true),
            Action::Duplicate => {
                self.commit();
                self.duplicate();
            }
            Action::Delete => {
                self.commit();
                self.delete();
            }
            Action::Split => {
                self.commit();
                self.split();
            }
            Action::PlayPause => {
                if self.time >= self.duration() {
                    self.time = 0.;
                }
                self.playing = !self.playing;
                self.last = Instant::now();
            }
            Action::ToStart => self.seek(0.),
            Action::ToEnd => self.seek(self.duration()),
            Action::PrevFrame => self.seek(self.time - 1. / 30.),
            Action::NextFrame => self.seek(self.time + 1. / 30.),
            Action::PrevSecond => self.seek(self.time - 1.),
            Action::NextSecond => self.seek(self.time + 1.),
            Action::AddTrack => {
                self.commit();
                self.track_add();
            }
            Action::RemoveTrack => {
                self.commit();
                self.track_remove();
            }
            Action::ZoomIn => self.zoom = (self.zoom * 1.25).min(8.),
            Action::ZoomOut => self.zoom = (self.zoom / 1.25).max(0.25),
            Action::Render => self.start_render(None),
            Action::CancelRender => {
                if let Some(j) = &self.job {
                    j.stop();
                }
            }
            Action::ShowCanvas => self.code_tab = false,
            Action::ShowCode => self.code_tab = true,
            Action::Palette => {
                self.palette_open = true;
                self.help_open = false;
                self.palette_query.clear();
                self.palette_index = 0;
            }
            Action::Help => self.help_open = !self.help_open,
            Action::SetTheme(theme) => {
                self.theme = theme;
                theme.apply(ctx);
            }
            Action::Add(kind) => self.add(kind),
        }
        ctx.request_repaint();
    }
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.palette_open || self.help_open {
            return;
        }
        let typing = ctx.wants_keyboard_input();
        let focused = ctx.memory(|m| m.focused().is_some());
        let mut actions = Vec::new();
        ctx.input_mut(|input| {
            for (modifiers, key, action) in SHORTCUTS {
                // Escribiendo solo funcionan los comandos globales; las teclas sueltas
                // tampoco actúan si un control tiene el foco.
                let global = matches!(
                    action,
                    Action::Palette
                        | Action::New
                        | Action::Open
                        | Action::Save
                        | Action::Export
                        | Action::Render
                        | Action::Help
                );
                let blocked = !global && (typing || (focused && !modifiers.command));
                if !blocked && input.consume_key(modifiers, key) {
                    actions.push(action);
                }
            }
            if !focused && input.consume_key(Modifiers::NONE, egui::Key::Escape) {
                self.selected = None;
            }
        });
        for action in actions {
            self.run(action, ctx);
        }
    }
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(j) = &self.job {
            match j.rx.try_recv() {
                Ok(result) => {
                    self.job = None;
                    match result {
                        Ok(r) => {
                            if let Some(path) = self.export.take() {
                                match std::fs::copy(&r.video, &path) {
                                    Ok(_) => {
                                        self.info(format!("Video exportado: {}", path.display()))
                                    }
                                    Err(e) => self.fail(e.to_string()),
                                }
                            } else {
                                self.info("Escena renderizada");
                            }
                            if self.code_dirty {
                                if let Ok(mut p) = scene::import(&self.code, &self.p) {
                                    p["manim_source"] = json!(self.code);
                                    if p != self.p {
                                        self.undo.push(self.p.clone());
                                        self.redo.clear();
                                        self.p = p;
                                        self.snapshot = self.p.clone();
                                        self.selected = Some(0);
                                    }
                                }
                            }
                            self.rendered = Some(r);
                            self.frame_index = None;
                        }
                        Err(e) => {
                            self.export = None;
                            self.fail(e);
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    self.fail("El proceso de render terminó inesperadamente");
                }
                Err(_) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
        }
        let now = Instant::now();
        if let Some(edited) = self.code_edit_at {
            let delay = std::time::Duration::from_millis(1000);
            if now.duration_since(edited) >= delay && self.job.is_none() {
                self.code_edit_at = None;
                self.start_render(None);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
            }
        }
        let dt = (now - self.last).as_secs_f64().min(0.1);
        self.last = now;
        if self.playing {
            self.time += dt;
            if self.time >= self.duration() {
                self.time = self.duration();
                self.playing = false;
            }
            ctx.request_repaint();
        }
    }
    fn frame(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        let r = self.rendered.as_ref()?;
        let i = ((self.time / self.duration()) * (r.frames.len() - 1) as f64).round() as usize;
        if self.frame_index != Some(i) {
            if let Ok(img) = image::open(&r.frames[i]) {
                let img = img.to_rgba8();
                let size = [img.width() as usize, img.height() as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
                if let Some(tex) = &mut self.texture {
                    tex.set(color, egui::TextureOptions::LINEAR);
                } else {
                    self.texture =
                        Some(ctx.load_texture("Manim", color, egui::TextureOptions::LINEAR));
                }
                self.frame_index = Some(i);
            }
        }
        self.texture.as_ref().map(|t| t.id())
    }
}

impl eframe::App for Editor {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        self.shortcuts(ctx);
        self.toolbar(ctx);
        self.timeline(ctx);
        self.library(ctx);
        self.inspector(ctx);
        self.central(ctx);
        self.overlays(ctx);
        // Edición en vivo: el historial se cierra al soltar el ratón o dejar de escribir.
        if self.p != self.snapshot {
            if ctx.input(|i| i.pointer.any_down()) || ctx.wants_keyboard_input() {
                self.invalidate();
            } else {
                self.commit();
                ctx.request_repaint();
            }
        }
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(THEME_KEY, self.theme.key().to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adding_and_undoing() {
        let mut editor = Editor::default();
        let ctx = egui::Context::default();
        for (kind, _, _) in KINDS {
            editor.run(Action::Add(kind), &ctx);
        }
        assert_eq!(
            editor.p["objects"].as_array().unwrap().len(),
            3 + KINDS.len()
        );
        assert!(scene::generate(&editor.p).is_ok());
        for _ in KINDS {
            editor.run(Action::Undo, &ctx);
        }
        assert_eq!(editor.p, model::new_project());
        assert!(!editor.dirty());
    }
    #[test]
    fn seeking_is_clamped() {
        let mut editor = Editor::default();
        editor.seek(-5.);
        assert_eq!(editor.time, 0.);
        editor.seek(500.);
        assert_eq!(editor.time, 10.);
    }
}
