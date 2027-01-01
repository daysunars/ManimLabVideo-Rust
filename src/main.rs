mod canvas;
mod model;
mod render;
mod scene;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use model::{num, string, Project};
use serde_json::{json, Value};
use std::{path::PathBuf, time::Instant};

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
        viewport: egui::ViewportBuilder::default().with_inner_size([1360., 850.]),
        ..Default::default()
    };
    eframe::run_native(
        "Manim Editor",
        options,
        Box::new(|_| Ok(Box::new(Editor::default()))),
    )
}
struct Editor {
    p: Project,
    path: Option<PathBuf>,
    selected: Option<usize>,
    draft: Option<(usize, Value, Value)>,
    time: f64,
    playing: bool,
    last: Instant,
    undo: Vec<Project>,
    redo: Vec<Project>,
    snapshot: Project,
    code: String,
    code_dirty: bool,
    code_edit_at: Option<Instant>,
    code_tab: bool,
    message: String,
    job: Option<render::Job>,
    rendered: Option<render::Rendered>,
    export: Option<PathBuf>,
    texture: Option<egui::TextureHandle>,
    frame_index: Option<usize>,
    zoom: f32,
    add_kind: String,
    add_expr: String,
    show_add: bool,
    track_selected: Option<String>,
    drag: Option<(usize, Pos2, Value)>,
    transform: Option<(usize, Pos2, Value, bool)>,
    clip_drag: Option<(usize, f64, f64, bool)>,
}
impl Default for Editor {
    fn default() -> Self {
        let p = model::new_project();
        let code = scene::generate(&p).unwrap_or_default();
        Self {
            snapshot: p.clone(),
            p,
            path: None,
            selected: Some(0),
            draft: None,
            time: 3.8,
            playing: false,
            last: Instant::now(),
            undo: vec![],
            redo: vec![],
            code,
            code_dirty: false,
            code_edit_at: None,
            code_tab: false,
            message: String::new(),
            job: None,
            rendered: None,
            export: None,
            texture: None,
            frame_index: None,
            zoom: 1.,
            add_kind: "text".into(),
            add_expr: String::new(),
            show_add: false,
            track_selected: None,
            drag: None,
            transform: None,
            clip_drag: None,
        }
    }
}
impl Editor {
    fn duration(&self) -> f64 {
        num(&self.p, "duration", 10.).max(0.1)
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
                    self.message = "El código personalizado se conserva. Usa Regenerar código para incorporar los cambios del lienzo.".into();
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
    fn restore(&mut self, redo: bool) {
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
        self.code_dirty = false;
        self.code_edit_at = None;
        self.code = self.p["manim_source"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| scene::generate(&self.p).unwrap_or_default());
        self.invalidate();
    }
    fn open(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Manim Editor", &["manimproj", "json"])
            .pick_file()
        {
            match model::load(&path) {
                Ok(p) => self.replace(p, Some(path)),
                Err(e) => self.message = e,
            }
        }
    }
    fn save(&mut self) {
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
            match model::save(&path, &self.p) {
                Ok(()) => {
                    self.path = Some(path);
                    self.message = "Proyecto guardado".into();
                }
                Err(e) => self.message = e,
            }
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
                    self.message = e;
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
        self.message = "Renderizando con Manim…".into();
    }
    fn add(&mut self) {
        if self.add_kind == "graph" && scene::function_expr(&self.add_expr).is_err() {
            self.message = "Expresión matemática inválida".into();
            return;
        }
        let name = match self.add_kind.as_str() {
            "text" | "equation" if !self.add_expr.is_empty() => self.add_expr.clone(),
            "graph" => "Gráfica".into(),
            k => match k {
                "circle" => "Círculo",
                "ellipse" => "Elipse",
                "polygon" => "Triángulo",
                "axes" => "Ejes",
                "point" => "Punto",
                "line" => "Recta",
                "vector" => "Vector",
                "arrow" => "Flecha",
                "table" => "Tabla",
                _ => "Texto",
            }
            .into(),
        };
        let i = model::add(
            &mut self.p,
            &self.add_kind,
            &name,
            &self.add_expr,
            self.time,
        );
        self.selected = Some(i);
        self.show_add = false;
        self.checkpoint();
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
            self.message = "Debe quedar al menos una pista".into();
            return;
        }
        let Some(name) = self.track_selected.clone() else {
            self.message = "Selecciona una pista".into();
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
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(j) = &self.job {
            match j.rx.try_recv() {
                Ok(result) => {
                    self.job = None;
                    match result {
                        Ok(r) => {
                            if let Some(path) = self.export.take() {
                                self.message = match std::fs::copy(&r.video, &path) {
                                    Ok(_) => format!("Video exportado: {}", path.display()),
                                    Err(e) => e.to_string(),
                                };
                            } else {
                                self.message = "Escena renderizada".into();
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
                            self.message = e;
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    self.message = "El proceso de render terminó inesperadamente".into();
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
    fn toolbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Manim Editor");
                ui.separator();
                ui.label(string(&self.p, "name", "Proyecto"));
                ui.menu_button("Archivo ▾", |ui| {
                    if ui.button("Nuevo").clicked() {
                        self.replace(model::new_project(), None);
                        ui.close_menu();
                    }
                    if ui.button("Abrir").clicked() {
                        self.open();
                        ui.close_menu();
                    }
                    if ui.button("Guardar").clicked() {
                        self.save();
                        ui.close_menu();
                    }
                    if ui.button("Exportar MP4").clicked() {
                        if let Some(p) = rfd::FileDialog::new()
                            .set_file_name("video.mp4")
                            .add_filter("MP4", &["mp4"])
                            .save_file()
                        {
                            if let Some(r) = &self.rendered {
                                self.message = match std::fs::copy(&r.video, &p) {
                                    Ok(_) => format!("Video exportado: {}", p.display()),
                                    Err(e) => e.to_string(),
                                };
                            } else {
                                self.start_render(Some(p));
                            }
                        }
                        ui.close_menu();
                    }
                });
                ui.selectable_value(&mut self.code_tab, false, "▶ Video");
                ui.selectable_value(&mut self.code_tab, true, "</> Código Manim");
                ui.separator();
                let mut format = string(&self.p, "format", "youtube").to_owned();
                egui::ComboBox::from_id_salt("format")
                    .selected_text(if format == "vertical" {
                        "Reels / Shorts · 9:16"
                    } else {
                        "YouTube · 16:9"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut format, "youtube".into(), "YouTube · 16:9");
                        ui.selectable_value(
                            &mut format,
                            "vertical".into(),
                            "Reels / Shorts · 9:16",
                        );
                    });
                if format != string(&self.p, "format", "youtube") {
                    self.p["format"] = json!(format);
                    let vertical = self.p["format"] == "vertical";
                    self.p["width"] = json!(if vertical { 1080 } else { 1920 });
                    self.p["height"] = json!(if vertical { 1920 } else { 1080 });
                    self.checkpoint();
                }
                if ui.button("↶").on_hover_text("Deshacer").clicked() {
                    self.restore(false);
                }
                if ui.button("↷").on_hover_text("Rehacer").clicked() {
                    self.restore(true);
                }
            });
        });
    }
    fn inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector")
            .default_width(260.)
            .show(ctx, |ui| {
                ui.heading("Capas");
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(185.)
                    .show(ui, |ui| {
                        for (i, o) in self.p["objects"].as_array().unwrap().iter().enumerate() {
                            if ui
                                .selectable_label(
                                    self.selected == Some(i),
                                    string(o, "name", "Objeto"),
                                )
                                .clicked()
                            {
                                self.selected = Some(i);
                            }
                        }
                    });
                ui.horizontal(|ui| {
                    if ui.button("Duplicar").clicked() {
                        self.duplicate();
                    }
                    if ui.button("Eliminar").clicked() {
                        self.delete();
                    }
                });
                ui.separator();
                ui.heading("Propiedades");
                if let Some(i) = self.selected {
                    if let Some(original) = self.p["objects"].as_array().unwrap().get(i).cloned() {
                        let mut o = match &self.draft {
                            Some((index, base, draft)) if *index == i && *base == original => {
                                draft.clone()
                            }
                            _ => original.clone(),
                        };
                        let mut name = string(&o, "name", "").to_owned();
                        let mut expr = string(&o, "expression", "").to_owned();
                        ui.label("Nombre");
                        ui.text_edit_singleline(&mut name);
                        ui.label("Función / texto");
                        ui.text_edit_multiline(&mut expr);
                        o["name"] = json!(name);
                        o["expression"] = json!(expr);
                        let mut start = num(&o, "start", 0.);
                        let mut end = start + num(&o, "duration", 1.);
                        ui.add(
                            egui::DragValue::new(&mut start)
                                .range(0.0..=999.0)
                                .speed(0.1)
                                .prefix("Inicio "),
                        );
                        ui.add(
                            egui::DragValue::new(&mut end)
                                .range(0.01..=999.0)
                                .speed(0.1)
                                .prefix("Final "),
                        );
                        o["start"] = json!(start);
                        o["duration"] = json!((end - start).max(0.01));
                        let mut visible = o["visible"] != false;
                        ui.checkbox(&mut visible, "Visible");
                        o["visible"] = json!(visible);
                        let mut anim =
                            string(&o, "animation_in", string(&o, "animation", "None")).to_owned();
                        egui::ComboBox::from_id_salt("anim")
                            .selected_text(&anim)
                            .show_ui(ui, |ui| {
                                for a in ["None", "Create", "FadeIn", "Write", "GrowFromCenter"] {
                                    ui.selectable_value(&mut anim, a.into(), a);
                                }
                            });
                        o["animation_in"] = json!(anim);
                        let mut exit = string(&o, "animation_out", "none").to_owned();
                        egui::ComboBox::from_id_salt("exit")
                            .selected_text(format!("Salida: {exit}"))
                            .show_ui(ui, |ui| {
                                for a in ["none", "FadeOut"] {
                                    ui.selectable_value(&mut exit, a.into(), a);
                                }
                            });
                        o["animation_out"] = json!(exit);
                        for (k, label) in [
                            ("animation_in_duration", "Entrada (s) "),
                            ("animation_out_duration", "Salida (s) "),
                            ("scale", "Escala "),
                            ("rotation", "Rotación "),
                            ("opacity", "Opacidad "),
                            ("stroke_width", "Trazo "),
                        ] {
                            let mut v = num(
                                &o,
                                k,
                                match k {
                                    "scale" | "opacity" => 1.,
                                    "stroke_width" => 3.,
                                    "rotation" => 0.,
                                    _ => 0.5,
                                },
                            );
                            if ui
                                .add(egui::DragValue::new(&mut v).speed(0.05).prefix(label))
                                .changed()
                            {
                                o[k] = json!(v);
                            }
                        }
                        let mut family = string(&o, "font_family", "sans-serif").to_owned();
                        if string(&o, "kind", "") == "text" || string(&o, "kind", "") == "equation"
                        {
                            ui.label("Fuente");
                            ui.text_edit_singleline(&mut family);
                            o["font_family"] = json!(family);
                            let mut size = num(&o, "font_size", 48.);
                            ui.add(egui::DragValue::new(&mut size).prefix("Tamaño "));
                            o["font_size"] = json!(size);
                            let mut weight = num(&o, "font_weight", 400.);
                            ui.add(egui::DragValue::new(&mut weight).prefix("Grosor "));
                            o["font_weight"] = json!(weight);
                        }
                        let rgb = canvas::color(string(&o, "color", "#65d6ff")).to_array();
                        let mut rgb = [rgb[0], rgb[1], rgb[2]];
                        ui.horizontal(|ui| {
                            ui.label("Color");
                            if ui.color_edit_button_srgb(&mut rgb).changed() {
                                o["color"] =
                                    json!(format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]));
                            }
                        });
                        let clip =
                            canvas::color(string(&o, "clip_color", string(&o, "color", "#65d6ff")))
                                .to_array();
                        let mut clip = [clip[0], clip[1], clip[2]];
                        ui.horizontal(|ui| {
                            ui.label("Bloque");
                            if ui.color_edit_button_srgb(&mut clip).changed() {
                                o["clip_color"] = json!(format!(
                                    "#{:02x}{:02x}{:02x}",
                                    clip[0], clip[1], clip[2]
                                ));
                            }
                        });
                        let apply = ui.button("Aplicar cambios").clicked();
                        if apply {
                            self.p["objects"][i] = o;
                            self.draft = None;
                            self.extend_duration();
                            self.checkpoint();
                        } else {
                            self.draft = Some((i, original, o));
                        }
                    }
                }
            });
    }
    fn extend_duration(&mut self) {
        let d = self.p["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| num(o, "start", 0.) + num(o, "duration", 0.))
            .fold(self.duration(), f64::max);
        self.p["duration"] = json!(d);
    }
    fn timeline(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("timeline")
            .resizable(true)
            .default_height(220.)
            .min_height(110.)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(if self.playing { "❚❚" } else { "▶" }).clicked() {
                        if self.time >= self.duration() {
                            self.time = 0.;
                        }
                        self.playing = !self.playing;
                    }
                    let duration = self.duration();
                    if ui
                        .add(egui::Slider::new(&mut self.time, 0.0..=duration).show_value(false))
                        .changed()
                    {
                        self.playing = false;
                    }
                    let f = (self.time * 30.).round() as u64;
                    ui.label(format!(
                        "{:02}:{:02}:{:02}:{:02}",
                        f / 108000,
                        (f / 1800) % 60,
                        (f / 30) % 60,
                        f % 30
                    ));
                    if ui.button("✂ Trim").clicked() {
                        if let Some(i) = self.selected {
                            if let Some(n) = model::split(&mut self.p, i, self.time) {
                                self.selected = Some(n);
                                self.checkpoint();
                            } else {
                                self.message =
                                    "Coloca el cabezal dentro del bloque seleccionado".into();
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("+ Pista").clicked() {
                        self.track_add();
                    }
                    if ui.button("− Pista").clicked() {
                        self.track_remove();
                    }
                    ui.label("Zoom");
                    if ui.button("−").clicked() {
                        self.zoom = (self.zoom / 1.25).max(0.25);
                    }
                    if ui.button("+").clicked() {
                        self.zoom = (self.zoom * 1.25).min(8.);
                    }
                    if ui.button("+ Elemento").clicked() {
                        self.show_add = true;
                    }
                });
                let tracks = self.p["tracks"].as_array().unwrap().clone();
                let objects = self.p["objects"].as_array().unwrap().clone();
                egui::ScrollArea::both().show(ui, |ui| {
                    let label_w = 80.;
                    let row_h = 32.;
                    let ruler = 24.;
                    let w = (ui.available_width() - label_w).max(200.) * self.zoom;
                    let (rect, response) = ui.allocate_exact_size(
                        Vec2::new(w + label_w, ruler + row_h * tracks.len() as f32),
                        Sense::click_and_drag(),
                    );
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 0., Color32::from_rgb(25, 27, 31));
                    let duration = self.duration();
                    let x_at = |t: f64| rect.left() + label_w + (t / duration) as f32 * w;
                    let t_at = |x: f32| {
                        (((x - rect.left() - label_w) / w) as f64 * duration).clamp(0., duration)
                    };
                    for n in 0..=10 {
                        let x = x_at(duration * n as f64 / 10.);
                        painter.line_segment(
                            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                            Stroke::new(1.0_f32, Color32::from_gray(50)),
                        );
                        painter.text(
                            egui::pos2(x + 2., rect.top() + 2.),
                            egui::Align2::LEFT_TOP,
                            format!("{:.1}s", duration * n as f64 / 10.),
                            egui::FontId::proportional(10.),
                            Color32::GRAY,
                        );
                    }
                    for (row, track) in tracks.iter().enumerate() {
                        let y = rect.top() + ruler + row as f32 * row_h;
                        let tr = Rect::from_min_size(
                            egui::pos2(rect.left(), y),
                            Vec2::new(label_w, row_h),
                        );
                        if self.track_selected.as_deref() == track.as_str() {
                            painter.rect_filled(tr, 0., Color32::from_gray(55));
                        }
                        painter.text(
                            tr.left_center() + Vec2::new(4., 0.),
                            egui::Align2::LEFT_CENTER,
                            track.as_str().unwrap_or("Pista"),
                            egui::FontId::proportional(12.),
                            Color32::WHITE,
                        );
                        if response.clicked()
                            && ui
                                .input(|i| i.pointer.interact_pos())
                                .is_some_and(|p| tr.contains(p))
                        {
                            self.track_selected = track.as_str().map(str::to_owned);
                        }
                        painter.line_segment(
                            [
                                egui::pos2(rect.left(), y + row_h),
                                egui::pos2(rect.right(), y + row_h),
                            ],
                            Stroke::new(1.0_f32, Color32::from_gray(48)),
                        );
                        for (i, o) in objects.iter().enumerate() {
                            if o["track"] != *track {
                                continue;
                            }
                            let start = num(o, "start", 0.);
                            let end = start + num(o, "duration", 1.);
                            let clip = Rect::from_min_max(
                                egui::pos2(x_at(start), y + 4.),
                                egui::pos2(x_at(end).max(x_at(start) + 4.), y + row_h - 4.),
                            );
                            let c = canvas::color(string(
                                o,
                                "clip_color",
                                string(o, "color", "#65d6ff"),
                            ))
                            .gamma_multiply(0.65);
                            painter.rect_filled(clip, 4., c);
                            if self.selected == Some(i) {
                                painter.rect_stroke(
                                    clip,
                                    4.,
                                    Stroke::new(2.0_f32, Color32::from_rgb(245, 189, 50)),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            painter.with_clip_rect(clip).text(
                                clip.left_center() + Vec2::new(5., 0.),
                                egui::Align2::LEFT_CENTER,
                                string(o, "name", "Objeto"),
                                egui::FontId::proportional(12.),
                                Color32::WHITE,
                            );
                            let id = ui.interact(
                                clip,
                                ui.id().with(("clip", i)),
                                Sense::click_and_drag(),
                            );
                            if id.clicked() {
                                self.selected = Some(i);
                                self.track_selected = track.as_str().map(str::to_owned);
                            }
                            if id.drag_started() {
                                let resize = id
                                    .interact_pointer_pos()
                                    .is_some_and(|p| p.x > clip.right() - 10.);
                                self.clip_drag = Some((i, start, num(o, "duration", 1.), resize));
                                self.selected = Some(i);
                            }
                            if id.dragged() {
                                if let Some((idx, s, d, resize)) = self.clip_drag {
                                    if idx == i {
                                        let delta = id.drag_delta().x as f64 / w as f64 * duration;
                                        if resize {
                                            self.p["objects"][i]["duration"] =
                                                json!((d + delta).max(0.01));
                                        } else {
                                            self.p["objects"][i]["start"] = json!(
                                                (s + delta).clamp(0., (duration - d).max(0.))
                                            );
                                        }
                                    }
                                }
                            }
                            if id.drag_stopped() {
                                self.clip_drag = None;
                                self.extend_duration();
                                self.checkpoint();
                            }
                        }
                    }
                    let x = x_at(self.time);
                    painter.line_segment(
                        [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                        Stroke::new(2.0_f32, Color32::from_rgb(245, 189, 50)),
                    );
                    if response.clicked() || response.dragged() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            if pos.y < rect.top() + ruler {
                                self.time = t_at(pos.x);
                                self.playing = false;
                            }
                        }
                    }
                });
            });
    }
    fn central(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.code_tab {
                ui.horizontal(|ui| {
                    if ui.button("▶ Ejecutar escena").clicked() {
                        self.start_render(None);
                    }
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
                            Err(e) => self.message = e,
                        }
                    }
                    if ui.button("Regenerar código").clicked() {
                        self.code = scene::generate(&self.p).unwrap_or_default();
                        self.code_dirty = false;
                        self.p.as_object_mut().unwrap().remove("manim_source");
                        self.checkpoint();
                    }
                });
                egui::ScrollArea::both().show(ui, |ui| {
                    let edit = egui::TextEdit::multiline(&mut self.code)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(35);
                    if ui.add(edit).changed() {
                        self.code_dirty = true;
                        self.code_edit_at = Some(Instant::now());
                        if let Some(job) = &self.job {
                            job.stop();
                        }
                        self.invalidate();
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    if ui.button("+ Agregar elemento").clicked() {
                        self.show_add = true;
                    }
                    if ui.button("Renderizar Manim").clicked() {
                        self.start_render(None);
                    }
                    if self.job.is_some() && ui.button("Cancelar render").clicked() {
                        if let Some(j) = &self.job {
                            j.stop();
                        }
                    }
                    if self.rendered.is_some() && ui.button("Volver al lienzo").clicked() {
                        self.invalidate();
                    }
                });
                let (area, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                ui.painter()
                    .rect_filled(area, 0., Color32::from_rgb(15, 17, 20));
                let frame = canvas::frame_rect(area.shrink(8.), &self.p);
                if let Some(tex) = self.frame(ctx) {
                    ui.painter().image(
                        tex,
                        frame,
                        Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
                        Color32::WHITE,
                    );
                } else {
                    canvas::draw(ui, &self.p, frame, self.time, self.selected);
                }
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        self.selected = canvas::hit(&self.p, frame, pos, self.time);
                    }
                }
                if response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if let Some(i) = self.selected {
                            if let Some(o) = self.p["objects"].as_array().and_then(|v| v.get(i)) {
                                let bounds = canvas::selection_bounds(o, frame);
                                let (resize, rotate) = canvas::handles(bounds);
                                if pos.distance(resize) < 12. || pos.distance(rotate) < 12. {
                                    self.transform = Some((
                                        i,
                                        bounds.center(),
                                        o.clone(),
                                        pos.distance(rotate) < 12.,
                                    ));
                                    self.invalidate();
                                }
                            }
                        }
                        if self.transform.is_none() {
                            if let Some(i) = canvas::hit(&self.p, frame, pos, self.time) {
                                self.selected = Some(i);
                                self.drag =
                                    Some((i, pos, self.p["objects"][i]["position"].clone()));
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
                            let initial =
                                bounds.right_bottom().distance(*center) / frame.width().max(1.);
                            self.p["objects"][*i]["scale"] = json!((num(old, "scale", 1.)
                                * ratio as f64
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
                        self.p["objects"][*i]["position"] =
                            json!({"x":x.clamp(0.,1.),"y":y.clamp(0.,1.)});
                    }
                }
                if response.drag_stopped() {
                    self.drag = None;
                    self.transform = None;
                    self.checkpoint();
                }
            }
        });
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.show_add {
            let mut open = true;
            let mut add = false;
            egui::Window::new("Agregar elemento")
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    egui::ComboBox::from_id_salt("kind")
                        .selected_text(&self.add_kind)
                        .show_ui(ui, |ui| {
                            for (k, label) in [
                                ("text", "Texto"),
                                ("equation", "Ecuación"),
                                ("graph", "Función"),
                                ("table", "Tabla"),
                                ("point", "Punto"),
                                ("line", "Recta"),
                                ("vector", "Vector"),
                                ("arrow", "Flecha"),
                                ("circle", "Círculo"),
                                ("ellipse", "Elipse"),
                                ("polygon", "Triángulo"),
                                ("axes", "Ejes"),
                            ] {
                                ui.selectable_value(&mut self.add_kind, k.into(), label);
                            }
                        });
                    ui.label("Texto o expresión");
                    ui.text_edit_singleline(&mut self.add_expr);
                    if self.add_kind == "graph" {
                        ui.label("Ejemplo: sin(x), x^2, cos(x)");
                    }
                    if ui.button("Insertar").clicked() {
                        add = true;
                    }
                });
            if add {
                self.add();
            }
            if !open {
                self.show_add = false;
            }
        }
        if !self.message.is_empty() {
            egui::Window::new("Estado")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(&self.message);
                    if ui.button("Cerrar").clicked() {
                        self.message.clear();
                    }
                });
        }
    }
}
impl eframe::App for Editor {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        self.toolbar(ctx);
        self.inspector(ctx);
        self.timeline(ctx);
        self.central(ctx);
        self.dialogs(ctx);
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::S)) {
            self.save();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
            self.restore(false);
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Y)) {
            self.restore(true);
        }
    }
}
