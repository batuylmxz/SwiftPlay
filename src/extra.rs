use eframe::egui::{self, vec2, Color32, Pos2, Rect, Stroke};
use std::{io::Write, path::{Path, PathBuf}, sync::mpsc};

const PIPE: &str = r"\\.\pipe\SwiftPlay";
const ORANGE: Color32 = Color32::from_rgb(255, 102, 0);

/// Hands the file to a running SwiftPlay. True if it was delivered.
pub fn forward(path: &Path) -> bool {
    if !cfg!(windows) { return false; }
    let Ok(mut pipe) = std::fs::OpenOptions::new().write(true).open(PIPE) else { return false };
    #[cfg(windows)]
    unsafe {
        if let Ok(user) = libloading::Library::new("user32.dll") {
            if let Ok(allow) = user.get::<unsafe extern "system" fn(u32) -> i32>(b"AllowSetForegroundWindow\0") { allow(u32::MAX); }
        }
    }
    let full = std::path::absolute(path).unwrap_or(path.to_path_buf());
    pipe.write_all(full.to_string_lossy().as_bytes()).is_ok()
}

#[cfg(windows)]
pub fn listen(ctx: egui::Context) -> mpsc::Receiver<PathBuf> {
    use std::{io::Read, os::windows::io::FromRawHandle, ffi::c_void, ptr::null_mut};
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateNamedPipeW(name: *const u16, open: u32, mode: u32, max: u32, out: u32, inp: u32, wait: u32, sec: *mut c_void) -> *mut c_void;
        fn ConnectNamedPipe(pipe: *mut c_void, overlapped: *mut c_void) -> i32;
    }
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let name: Vec<u16> = PIPE.encode_utf16().chain([0]).collect();
        loop {
            let h = unsafe { CreateNamedPipeW(name.as_ptr(), 1, 0, 255, 0, 4096, 0, null_mut()) };
            if h as isize == -1 { return; }
            unsafe { ConnectNamedPipe(h, null_mut()) };
            let mut pipe = unsafe { std::fs::File::from_raw_handle(h as _) };
            let mut s = String::new();
            if pipe.read_to_string(&mut s).is_ok() && !s.is_empty() {
                let _ = tx.send(PathBuf::from(s));
                ctx.request_repaint();
            }
        }
    });
    rx
}

#[cfg(not(windows))]
pub fn listen(_: egui::Context) -> mpsc::Receiver<PathBuf> { mpsc::channel().1 }

/// Previous or next video in the same folder.
pub fn neighbor(current: &Path, step: isize) -> Option<PathBuf> {
    let video = ["mp4", "mkv", "webm", "mov", "avi", "flv", "wmv", "m4v"];
    let mut list: Vec<PathBuf> = std::fs::read_dir(current.parent()?).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| video.contains(&e.to_string_lossy().to_lowercase().as_str()))).collect();
    list.sort_by_key(|p| p.to_string_lossy().to_lowercase());
    let i = list.iter().position(|p| p.file_name() == current.file_name())?;
    list.get(i.checked_add_signed(step)?).cloned()
}

fn config() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("SwiftPlay").join("config.ini")
}
pub fn onboarded() -> bool {
    std::fs::read_to_string(config()).is_ok_and(|s| s.contains("onboarding_done=true"))
}
pub fn set_onboarded() {
    if let Some(dir) = config().parent() { let _ = std::fs::create_dir_all(dir); }
    let _ = std::fs::write(config(), "onboarding_done=true\n");
}

pub fn default_apps() {
    let _ = std::process::Command::new("explorer.exe").arg("ms-settings:defaultapps?registeredAppUser=SwiftPlay").spawn();
}

pub fn logo(p: &egui::Painter, c: Pos2, size: f32) {
    p.rect(Rect::from_center_size(c, vec2(size, size)), size * 0.26, Color32::BLACK, Stroke::new(1.0, Color32::from_white_alpha(30)));
    let tri = |k: f32, col: Color32| {
        let at = |x: f32, y: f32| c + vec2(x, y) * size * k;
        p.add(egui::Shape::convex_polygon(vec![at(-0.14, -0.23), at(0.26, 0.0), at(-0.14, 0.23)], col, Stroke::NONE));
    };
    for k in [1.5, 1.35, 1.2] { tri(k, ORANGE.gamma_multiply(0.12)); }
    tri(1.0, ORANGE);
    tri(0.55, Color32::from_white_alpha(45));
}

pub fn window_icon() -> egui::IconData {
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let inside = dx.abs().powi(4) + dy.abs().powi(4) < 31.0f32.powi(4);
            let play = dx > -9.0 && dy.abs() < (17.0 - dx) * 0.58;
            rgba.extend_from_slice(&if play { [255, 102, 0, 255] } else { [0, 0, 0, if inside { 255 } else { 0 }] });
        }
    }
    egui::IconData { rgba, width: 64, height: 64 }
}
