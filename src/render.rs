use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::Duration,
};
use tempfile::TempDir;

pub struct Rendered {
    pub _dir: TempDir,
    pub video: PathBuf,
    pub frames: Vec<PathBuf>,
}
pub struct Job {
    pub cancel: Arc<AtomicBool>,
    pub rx: mpsc::Receiver<Result<Rendered, String>>,
}
impl Job {
    pub fn start(source: String, width: u32, height: u32, config: Option<PathBuf>) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(render(&source, width, height, config.as_deref(), &flag));
        });
        Self { cancel, rx }
    }
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.stop();
    }
}
fn run(cmd: &mut Command, flag: &AtomicBool, log: &Path) -> Result<(), String> {
    let file = fs::File::create(log).map_err(|e| e.to_string())?;
    let mut child = cmd
        .stdout(Stdio::from(file.try_clone().map_err(|e| e.to_string())?))
        .stderr(Stdio::from(file))
        .spawn()
        .map_err(|e| format!("No se pudo iniciar el proceso: {e}"))?;
    loop {
        if flag.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Render cancelado".into());
        }
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(s) if s.success() => return Ok(()),
            Some(_) => {
                return Err(fs::read_to_string(log).unwrap_or_else(|_| "Error de render".into()))
            }
            None => thread::sleep(Duration::from_millis(100)),
        }
    }
}
fn walk(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().and_then(|s| s.to_str()) != Some("partial_movie_files") {
                    walk(&p, ext, out)
                }
            } else if p.extension().and_then(|s| s.to_str()) == Some(ext) {
                out.push(p)
            }
        }
    }
}
fn render(
    source: &str,
    width: u32,
    height: u32,
    config: Option<&Path>,
    flag: &AtomicBool,
) -> Result<Rendered, String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let root = dir.path();
    let scene = root.join("scene.py");
    let media = root.join("media");
    let log = root.join("render.log");
    fs::write(&scene, source).map_err(|e| e.to_string())?;
    // The Manim CLI is an external dependency and accepts Python scene files.
    let class_re = regex::Regex::new(r"class\s+(\w+)\s*\([^\n]*Scene[^\n]*\)").unwrap();
    let name = class_re
        .captures(source)
        .map(|c| c[1].to_owned())
        .ok_or("No se encontró una clase Scene.")?;
    let mut cmd = Command::new("manim");
    cmd.args([
        "render",
        "--disable_caching",
        "--verbosity",
        "warning",
        "--fps",
        "30",
        "--resolution",
        &format!("{width},{height}"),
        "--format",
        "mp4",
        "--media_dir",
    ])
    .arg(&media);
    if let Some(config) = config {
        cmd.arg("--config_file").arg(config);
    }
    cmd.arg(&scene).arg(name);
    run(&mut cmd, flag, &log)?;
    let mut videos = Vec::new();
    walk(&media, "mp4", &mut videos);
    let video = videos
        .into_iter()
        .next()
        .ok_or("Manim no generó un video MP4.")?;
    let pattern = root.join("frame_%06d.png");
    run(
        Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-i"])
            .arg(&video)
            .args(["-vsync", "0", "-start_number", "0"])
            .arg(pattern),
        flag,
        &log,
    )?;
    let mut frames = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("png") {
            frames.push(p);
        }
    }
    frames.sort();
    if frames.is_empty() {
        return Err("No se extrajeron fotogramas.".into());
    }
    Ok(Rendered {
        _dir: dir,
        video,
        frames,
    })
}
