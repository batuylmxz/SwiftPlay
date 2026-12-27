#![windows_subsystem = "windows"]
mod extra;
mod mpv;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Id, Key, Pos2, Rect, Sense, Stroke, ViewportCommand as Cmd};
use std::{path::PathBuf, sync::{mpsc, Arc}, time::Instant};

const TEXT: Color32 = Color32::from_rgb(244, 244, 245);
const DIM: Color32 = Color32::from_rgb(161, 161, 170);
const ICE: Color32 = Color32::from_rgb(186, 222, 255);

#[derive(Clone, Copy)]
enum Icon { Play, Pause, Volume, Mute, Cut, Full, Min, Max, Close, Pin, Replay }

struct App {
    mpv: Result<mpv::Mpv, String>,
    file: Option<PathBuf>,
    active: Instant,
    trim: Option<(f64, f64)>,
    toast: Option<(String, Instant)>,
    job: Option<mpsc::Receiver<String>>,
    rounded: bool,
    core: Option<std::thread::JoinHandle<Result<mpv::Core, String>>>,
    incoming: mpsc::Receiver<PathBuf>,
    osd: Option<(String, Instant)>,
    pinned: bool,
    onboarded: bool,
}

fn icon(p: &egui::Painter, c: Pos2, i: Icon, col: Color32) {
    let s = Stroke::new(1.6, col);
    let at = |x: f32, y: f32| c + vec2(x, y);
    let line = |a: (f32, f32), b: (f32, f32)| { p.line_segment([at(a.0, a.1), at(b.0, b.1)], s); };
    let fill = |v: Vec<Pos2>| { p.add(egui::Shape::convex_polygon(v, col, Stroke::NONE)); };
    match i {
        Icon::Play => fill(vec![at(-4.0, -7.0), at(7.0, 0.0), at(-4.0, 7.0)]),
        Icon::Pause => for x in [-5.0, 2.0] { p.rect_filled(Rect::from_min_size(at(x, -7.0), vec2(3.0, 14.0)), 1.0, col); },
        Icon::Volume | Icon::Mute => {
            fill(vec![at(-7.0, -3.0), at(-4.0, -3.0), at(-4.0, 3.0), at(-7.0, 3.0)]);
            fill(vec![at(-4.0, -3.0), at(1.0, -7.0), at(1.0, 7.0), at(-4.0, 3.0)]);
            if matches!(i, Icon::Mute) { line((4.0, -3.0), (9.0, 3.0)); line((9.0, -3.0), (4.0, 3.0)); }
            else { line((4.0, -3.0), (5.0, 0.0)); line((5.0, 0.0), (4.0, 3.0)); line((7.0, -5.0), (9.0, 0.0)); line((9.0, 0.0), (7.0, 5.0)); }
        }
        Icon::Cut => {
            for y in [-4.0, 4.0] { p.circle_stroke(at(-4.0, y), 2.5, s); }
            line((-2.0, -3.0), (7.0, 4.0)); line((-2.0, 3.0), (7.0, -4.0));
        }
        Icon::Full => for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            line((7.0 * x, 7.0 * y), (3.0 * x, 7.0 * y)); line((7.0 * x, 7.0 * y), (7.0 * x, 3.0 * y));
        },
        Icon::Pin => { p.circle_stroke(at(0.0, -3.0), 4.0, s); line((0.0, 1.0), (0.0, 8.0)); }
        Icon::Replay => {
            // Open circle with an arrow head at its end.
            let pts = (0..=24).map(|k| { let a = -0.9 + k as f32 / 24.0 * 5.3; at(7.0 * a.cos(), 7.0 * a.sin()) }).collect();
            p.add(egui::Shape::line(pts, s));
            fill(vec![at(7.3, -7.8), at(7.6, -1.2), at(1.4, -3.4)]);
        }
        Icon::Min => line((-5.0, 0.0), (5.0, 0.0)),
        Icon::Max => { p.rect_stroke(Rect::from_center_size(c, vec2(10.0, 10.0)), 2.0, s); }
        Icon::Close => { line((-5.0, -5.0), (5.0, 5.0)); line((5.0, -5.0), (-5.0, 5.0)); }
    }
}

fn button(ui: &egui::Ui, c: Pos2, i: Icon, tip: &str, on: bool) -> bool {
    let r = ui.interact(Rect::from_center_size(c, vec2(38.0, 34.0)), Id::new(tip), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(r.id.with("h"), r.hovered(), 0.12);
    let press = ui.ctx().animate_bool_with_time(r.id.with("p"), r.is_pointer_button_down_on(), 0.08);
    let size = vec2(30.0 + 8.0 * hover, 28.0 + 6.0 * hover) - vec2(5.0, 5.0) * press;
    let close = tip == "Close";
    let back = if close { Color32::from_rgb(196, 43, 58) } else { Color32::from_white_alpha(28) };
    ui.painter().rect_filled(Rect::from_center_size(c, size), 10.0, back.gamma_multiply(hover));
    icon(ui.painter(), c + vec2(0.0, press), i, if on { ICE } else { TEXT });
    r.on_hover_text(tip).clicked()
}

/// Soft black fade so controls stay readable without a panel.
fn scrim(p: &egui::Painter, r: Rect, top: u8, bottom: u8) {
    let mut mesh = egui::Mesh::default();
    for (pos, a) in [(r.left_top(), top), (r.right_top(), top), (r.right_bottom(), bottom), (r.left_bottom(), bottom)] {
        mesh.colored_vertex(pos, Color32::from_black_alpha(a));
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}

/// At the end of the video, play means "start over".
fn play_pause(m: &mpv::Mpv) {
    if m.get("eof-reached").as_deref() == Some("yes") {
        m.command(&["seek", "0", "absolute"]);
        m.set("pause", "no");
    } else {
        m.command(&["cycle", "pause"]);
    }
}

fn clock(t: f64) -> String {
    let t = t.max(0.0) as u64;
    if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{:02}:{:02}", t / 60, t % 60) }
}

fn export(src: PathBuf, a: f64, b: f64) -> String {
    let stem = src.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = src.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or("mp4".into());
    let mut out = src.with_file_name(format!("{stem}_trimmed.{ext}"));
    let mut n = 2;
    while out.exists() { out = src.with_file_name(format!("{stem}_trimmed_{n}.{ext}")); n += 1; }
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args(["-nostdin", "-n", "-ss", &a.to_string(), "-i"]).arg(&src)
        .args(["-t", &(b - a).to_string(), "-map", "0:v?", "-map", "0:a?", "-map", "0:s?", "-c", "copy", "-avoid_negative_ts", "make_zero"]).arg(&out);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
    match cmd.output() {
        Ok(o) if o.status.success() => format!("Saved {}", out.file_name().unwrap_or_default().to_string_lossy()),
        Ok(_) => "FFmpeg could not trim this file".into(),
        Err(_) => "FFmpeg not found. Run: winget install Gyan.FFmpeg, then restart SwiftPlay".into(),
    }
}

/// Asks Windows 11 to round the corners of the frameless window.
fn round_corners() -> bool {
    unsafe {
        let (Ok(user), Ok(dwm)) = (libloading::Library::new("user32.dll"), libloading::Library::new("dwmapi.dll")) else { return true };
        let Ok(active) = user.get::<unsafe extern "system" fn() -> isize>(b"GetActiveWindow\0") else { return true };
        let hwnd = active();
        if hwnd == 0 { return false; }
        if let Ok(set) = dwm.get::<unsafe extern "system" fn(isize, u32, *const u32, u32) -> i32>(b"DwmSetWindowAttribute\0") {
            set(hwnd, 33, &2, 4);
        }
        true
    }
}

impl App {
    fn open(&mut self, path: PathBuf) {
        if self.core.is_some() { self.file = Some(path); return; }
        if let Ok(m) = &self.mpv {
            m.command(&["loadfile", &path.to_string_lossy()]);
            m.set("pause", "no");
            self.file = Some(path);
            self.trim = None;
        }
    }
    fn toggle_pin(&mut self, ctx: &egui::Context) {
        self.pinned = !self.pinned;
        let level = if self.pinned { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
        ctx.send_viewport_cmd(Cmd::WindowLevel(level));
    }
    fn pick(&mut self) {
        let types = ["mp4", "mkv", "webm", "mov", "avi", "m4v", "ts", "wmv", "mp3", "flac", "opus", "m4a"];
        if let Some(p) = rfd::FileDialog::new().add_filter("Media", &types).pick_file() { self.open(p); }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] { [0.0, 0.0, 0.0, 1.0] }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if !self.rounded { self.rounded = round_corners(); }
        // The black window is already up; attach the engine once its thread is done.
        if self.core.as_ref().is_some_and(|c| c.is_finished()) {
            let core = self.core.take().unwrap().join().unwrap_or_else(|_| Err("Video engine failed to start".into()));
            self.mpv = mpv::Mpv::new(core, ctx.clone());
            if let Some(p) = self.file.take() { self.open(p); }
        }
        if self.core.is_some() { ctx.request_repaint_after(std::time::Duration::from_millis(5)); }
        if let Ok(p) = self.incoming.try_recv() {
            self.open(p);
            ctx.send_viewport_cmd(Cmd::Minimized(false));
            ctx.send_viewport_cmd(Cmd::Focus);
        }
        let (next, prev, pin) = ctx.input(|i| (i.key_pressed(Key::N) || i.key_pressed(Key::PageDown),
            i.key_pressed(Key::P) || i.key_pressed(Key::PageUp), i.key_pressed(Key::T)));
        if next || prev {
            if let Some(p) = self.file.as_ref().and_then(|f| extra::neighbor(f, if next { 1 } else { -1 })) { self.open(p); }
        }
        if pin { self.toggle_pin(ctx); }
        let wheel = ctx.input(|i| i.raw_scroll_delta.y);
        if let (Ok(m), true) = (&self.mpv, wheel != 0.0) {
            let v = (m.num("volume") + 5.0 * wheel.signum() as f64).clamp(0.0, 100.0);
            m.set("volume", v);
            self.osd = Some((format!("Volume {v:.0}%"), Instant::now()));
        }
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) { self.open(p); }
        if let Some(msg) = self.job.as_ref().and_then(|j| j.try_recv().ok()) {
            self.toast = Some((msg, Instant::now()));
            self.job = None;
        }
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_down() || !i.events.is_empty()) {
            self.active = Instant::now();
        }

        let (mut pos, mut dur, mut vol, mut speed, mut paused, mut muted) = (0.0, 0.0, 100.0, 1.0, true, false);
        if let Ok(m) = &self.mpv {
            m.drain_events();
            (pos, dur, vol, speed) = (m.num("time-pos"), m.num("duration"), m.num("volume"), m.num("speed"));
            paused = m.get("pause").as_deref() == Some("yes");
            muted = m.get("mute").as_deref() == Some("yes");
            let (space, left, right, up, down, mute) = ctx.input(|i| (i.key_pressed(Key::Space), i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight), i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::M)));
            if space { play_pause(m); }
            if left { m.command(&["seek", "-5"]); }
            if right { m.command(&["seek", "5"]); }
            if up { m.set("volume", (vol + 5.0).min(100.0)); }
            if down { m.set("volume", (vol - 5.0).max(0.0)); }
            if mute { m.command(&["cycle", "mute"]); }
        }
        if ctx.input(|i| i.key_pressed(Key::F)) { ctx.send_viewport_cmd(Cmd::Fullscreen(!full)); }
        if ctx.input(|i| i.key_pressed(Key::Escape)) { ctx.send_viewport_cmd(Cmd::Fullscreen(false)); }

        let visible = self.file.is_none() || paused || self.trim.is_some() || self.active.elapsed().as_secs_f32() < 2.0;
        let alpha = ctx.animate_bool_with_time(Id::new("fade"), visible, 0.2);

        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let area = ui.max_rect();
            let bg = ui.interact(area, Id::new("bg"), Sense::click_and_drag());
            if let (Ok(m), true) = (&self.mpv, self.file.is_some()) {
                let (f, rc) = (m.render_fn, m.render_ctx);
                ui.painter().add(egui::PaintCallback { rect: area, callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
                    let [w, h] = info.screen_size_px;
                    let fbo = painter.intermediate_fbo().map_or(0, |f| f.0.get() as i32);
                    mpv::render(f, rc, fbo, w as i32, h as i32);
                })) });
            } else {
                let c = area.center();
                let p = ui.painter().clone();
                let text = |y: f32, t: &str, size: f32, col: Color32| { p.text(c + vec2(0.0, y), Align2::CENTER_CENTER, t, FontId::proportional(size), col); };
                if let Some(e) = self.mpv.as_ref().err().filter(|e| !e.is_empty()) {
                    text(0.0, e, 15.0, DIM);
                } else if self.onboarded {
                    extra::logo(&p, c - vec2(0.0, 30.0), 88.0);
                    text(42.0, "Drag & drop a video here, or click to open", 15.0, DIM);
                } else {
                    p.rect(Rect::from_center_size(c, vec2(440.0, 284.0)), 22.0, Color32::from_rgb(10, 10, 12), Stroke::new(1.0, Color32::from_white_alpha(22)));
                    extra::logo(&p, c - vec2(0.0, 88.0), 68.0);
                    text(-30.0, "SwiftPlay", 26.0, TEXT);
                    text(0.0, "Lightweight. Instant. Hardware Accelerated.", 13.0, DIM);
                    text(36.0, "Instant startup, hardware acceleration,", 13.0, TEXT);
                    text(56.0, "built-in lossless trim", 13.0, TEXT);
                    let pill = |x: f32, label: &str, fill: Color32, col: Color32| {
                        let r = Rect::from_center_size(c + vec2(x, 104.0), vec2(184.0, 36.0));
                        let res = ui.interact(r, Id::new(label), Sense::click());
                        let lift = ui.ctx().animate_bool_with_time(res.id, res.hovered(), 0.12);
                        p.rect_filled(r.expand(2.0 * lift), 12.0, fill);
                        p.text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.0), col);
                        res.clicked()
                    };
                    if pill(-98.0, "Set as Default Player", Color32::from_rgb(255, 102, 0), Color32::BLACK) { extra::default_apps(); }
                    if pill(98.0, "Get Started", Color32::from_white_alpha(28), TEXT) { extra::set_onboarded(); self.onboarded = true; }
                }
            }

            // Window resize, move, fullscreen
            let mut edge = None;
            if let (false, false, Some(p)) = (full, maximized, ctx.input(|i| i.pointer.hover_pos())) {
                use egui::{CursorIcon as C, ResizeDirection as D};
                let (l, r, t, b) = (p.x - area.left() < 6.0, area.right() - p.x < 6.0, p.y - area.top() < 6.0, area.bottom() - p.y < 6.0);
                edge = match (l, r, t, b) {
                    (true, _, true, _) => Some((D::NorthWest, C::ResizeNwSe)), (_, true, true, _) => Some((D::NorthEast, C::ResizeNeSw)),
                    (true, _, _, true) => Some((D::SouthWest, C::ResizeNeSw)), (_, true, _, true) => Some((D::SouthEast, C::ResizeNwSe)),
                    (true, ..) => Some((D::West, C::ResizeHorizontal)), (_, true, ..) => Some((D::East, C::ResizeHorizontal)),
                    (_, _, true, _) => Some((D::North, C::ResizeVertical)), (_, _, _, true) => Some((D::South, C::ResizeVertical)),
                    _ => None,
                };
            }
            if let Some((dir, cursor)) = edge {
                ctx.set_cursor_icon(cursor);
                if ctx.input(|i| i.pointer.primary_pressed()) { ctx.send_viewport_cmd(Cmd::BeginResize(dir)); }
            } else if bg.double_clicked() && self.file.is_some() {
                ctx.send_viewport_cmd(Cmd::Fullscreen(!full));
            } else if bg.drag_started() {
                ctx.send_viewport_cmd(Cmd::StartDrag);
            } else if bg.clicked() && self.file.is_none() && self.onboarded {
                self.pick();
            }

            if let Some((msg, at)) = &self.osd {
                let fade = ((1.3 - at.elapsed().as_secs_f32()) / 0.3).clamp(0.0, 1.0);
                if fade > 0.0 {
                    let r = Rect::from_center_size(pos2(area.center().x, area.top() + 68.0), vec2(132.0, 34.0));
                    ui.painter().rect_filled(r, 17.0, Color32::from_black_alpha(180).gamma_multiply(fade));
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, msg, FontId::monospace(13.0), TEXT.gamma_multiply(fade));
                    ctx.request_repaint();
                }
            }

            if alpha <= 0.0 { ctx.set_cursor_icon(egui::CursorIcon::None); return; }
            ui.set_opacity(alpha);

            scrim(ui.painter(), Rect::from_min_size(area.min, vec2(area.width(), 72.0)), 170, 0);
            if let Some(name) = self.file.as_ref().and_then(|p| p.file_name()) {
                let clip = Rect::from_min_max(area.min, pos2(area.right() - 180.0, area.top() + 44.0));
                ui.painter().with_clip_rect(clip).text(area.min + vec2(18.0, 23.0), Align2::LEFT_CENTER, name.to_string_lossy(), FontId::proportional(13.0), TEXT);
            }
            let top = area.right_top() + vec2(-27.0, 23.0);
            if button(ui, top, Icon::Close, "Close", false) { ctx.send_viewport_cmd(Cmd::Close); }
            if button(ui, top - vec2(42.0, 0.0), Icon::Max, "Maximize", false) { ctx.send_viewport_cmd(Cmd::Maximized(!maximized)); }
            if button(ui, top - vec2(84.0, 0.0), Icon::Min, "Minimize", false) { ctx.send_viewport_cmd(Cmd::Minimized(true)); }

            if button(ui, top - vec2(126.0, 0.0), Icon::Pin, "Always on top (T)", self.pinned) { self.toggle_pin(ctx); }

            if let Some((msg, at)) = &self.toast {
                if at.elapsed().as_secs() < 5 {
                    let g = ui.painter().layout_no_wrap(msg.clone(), FontId::proportional(13.0), TEXT);
                    let r = Rect::from_center_size(pos2(area.center().x, area.bottom() - 120.0), g.size() + vec2(28.0, 16.0));
                    ui.painter().rect_filled(r, 12.0, Color32::from_rgb(20, 20, 23));
                    ui.painter().galley(r.min + vec2(14.0, 8.0), g, TEXT);
                }
            }

            let Ok(m) = &self.mpv else { return };
            if self.file.is_none() { return; }
            let bar = Rect::from_min_max(pos2(area.left(), area.bottom() - 90.0), area.max);
            scrim(ui.painter(), Rect::from_min_max(pos2(area.left(), area.bottom() - 150.0), area.max), 0, 215);
            ui.interact(bar, Id::new("bar"), Sense::click_and_drag());

            // Seek bar
            let (x0, x1, y) = (bar.left() + 18.0, bar.right() - 18.0, bar.top() + 26.0);
            let len = dur.max(0.001);
            let x_of = |t: f64| x0 + (x1 - x0) * (t / len).clamp(0.0, 1.0) as f32;
            let t_of = |x: f32| ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) as f64 * dur;
            let seek = ui.interact(Rect::from_x_y_ranges(x0..=x1, y - 10.0..=y + 10.0), Id::new("seek"), Sense::click_and_drag());
            let hot = seek.hovered() || seek.dragged();
            let h = ctx.animate_value_with_time(Id::new("thick"), if hot { 6.0 } else { 3.0 }, 0.12);
            let track = |a: f32, b: f32, c: Color32| { ui.painter().rect_filled(Rect::from_x_y_ranges(a..=b, y - h / 2.0..=y + h / 2.0), h / 2.0, c); };
            track(x0, x1, Color32::from_white_alpha(40));
            track(x0, x_of(pos), Color32::WHITE);
            if let Some(p) = seek.interact_pointer_pos() { m.command(&["seek", &t_of(p.x).to_string(), "absolute"]); }
            if hot { ui.painter().circle_filled(pos2(x_of(pos), y), 6.0, Color32::WHITE); }
            if let Some(p) = seek.hover_pos() {
                ui.painter().text(pos2(p.x, bar.top() - 12.0), Align2::CENTER_CENTER, clock(t_of(p.x)), FontId::monospace(12.0), TEXT);
            }
            if let Some((a, b)) = &mut self.trim {
                track(x_of(*a), x_of(*b), ICE.gamma_multiply(0.6));
                for (id, is_start) in [("a", true), ("b", false)] {
                    let x = x_of(if is_start { *a } else { *b });
                    let grip = Rect::from_center_size(pos2(x, y), vec2(8.0, 20.0));
                    let r = ui.interact(grip.expand(3.0), Id::new(id), Sense::drag());
                    ui.painter().rect_filled(grip, 3.0, ICE);
                    if let Some(p) = r.interact_pointer_pos() {
                        let t = t_of(p.x);
                        if is_start { *a = t.min(*b - 0.5).max(0.0); } else { *b = t.max(*a + 0.5).min(dur); }
                        m.command(&["seek", &(if is_start { *a } else { *b }).to_string(), "absolute+exact"]);
                    }
                }
            }

            // Controls
            let y = bar.top() + 62.0;
            let (l, r) = (bar.left() + 28.0, bar.right() - 28.0);
            let ended = m.get("eof-reached").as_deref() == Some("yes");
            let play = if ended { Icon::Replay } else if paused { Icon::Play } else { Icon::Pause };
            if button(ui, pos2(l, y), play, "Play / Pause (Space)", false) { play_pause(m); }
            if button(ui, pos2(l + 42.0, y), if muted { Icon::Mute } else { Icon::Volume }, "Mute (M)", muted) { m.command(&["cycle", "mute"]); }
            let vr = Rect::from_min_size(pos2(l + 68.0, y - 10.0), vec2(64.0, 20.0));
            let v = ui.interact(vr, Id::new("vol"), Sense::click_and_drag());
            let grow = ctx.animate_bool_with_time(Id::new("vol_hot"), v.hovered() || v.dragged(), 0.15);
            let th = 3.0 + 3.0 * grow;
            let level = vr.left() + vr.width() * (vol / 100.0).clamp(0.0, 1.0) as f32;
            for (end, col) in [(vr.right(), Color32::from_white_alpha(40)), (level, TEXT)] {
                ui.painter().rect_filled(Rect::from_x_y_ranges(vr.left()..=end, y - th / 2.0..=y + th / 2.0), th / 2.0, col);
            }
            if grow > 0.0 { ui.painter().circle_filled(pos2(level, y), 5.5 * grow, Color32::WHITE.gamma_multiply(grow)); }
            if let Some(p) = v.interact_pointer_pos() { m.set("volume", ((p.x - vr.left()) / vr.width()).clamp(0.0, 1.0) * 100.0); }
            let label = match self.trim { Some((a, b)) => format!("{} - {}", clock(a), clock(b)), None => format!("{} / {}", clock(pos), clock(dur)) };
            ui.painter().text(pos2(l + 146.0, y), Align2::LEFT_CENTER, label, FontId::monospace(12.0), DIM);

            if button(ui, pos2(r, y), Icon::Full, "Fullscreen (F)", full) { ctx.send_viewport_cmd(Cmd::Fullscreen(!full)); }
            if button(ui, pos2(r - 42.0, y), Icon::Cut, "Trim", self.trim.is_some()) {
                self.trim = if self.trim.is_some() { None } else { Some((0.0, dur)) };
            }
            let sr = Rect::from_center_size(pos2(r - 90.0, y), vec2(44.0, 28.0));
            let s = ui.interact(sr, Id::new("speed"), Sense::click());
            if s.hovered() { ui.painter().rect_filled(sr, 14.0, Color32::from_white_alpha(26)); }
            ui.painter().text(sr.center(), Align2::CENTER_CENTER, format!("{speed:.2}x"), FontId::monospace(12.0), TEXT);
            if s.on_hover_text("Playback speed").clicked() {
                let next = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0].into_iter().find(|v| *v > speed + 0.01).unwrap_or(0.5);
                m.set("speed", next);
            }
            if let (Some((a, b)), Some(src), true) = (self.trim, &self.file, self.job.is_none()) {
                let save = Rect::from_center_size(pos2(r - 146.0, y), vec2(52.0, 26.0));
                let res = ui.interact(save, Id::new("save"), Sense::click());
                ui.painter().rect_filled(save, 13.0, ICE);
                ui.painter().text(save.center(), Align2::CENTER_CENTER, "Save", FontId::proportional(13.0), Color32::BLACK);
                if res.on_hover_text("Save the selection as a new file").clicked() {
                    let (tx, rx) = mpsc::channel();
                    let (src, ctx) = (src.clone(), ctx.clone());
                    std::thread::spawn(move || { let _ = tx.send(export(src, a, b)); ctx.request_repaint(); });
                    self.job = Some(rx);
                }
            }
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
}

fn main() -> eframe::Result {
    let arg = std::env::args_os().nth(1).map(PathBuf::from);
    if arg.as_deref().is_some_and(extra::forward) { return Ok(()); }
    let core = std::thread::spawn(mpv::Mpv::preload);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("SwiftPlay").with_inner_size([960.0, 540.0])
            .with_min_inner_size([520.0, 300.0]).with_decorations(false)
            .with_icon(extra::window_icon()),
        // Waiting for vsync is what makes live resizing stutter.
        vsync: false,
        ..Default::default()
    };
    eframe::run_native("SwiftPlay", options, Box::new(move |cc| {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = Color32::from_rgb(14, 14, 16);
        visuals.window_stroke = Stroke::new(1.0, Color32::from_white_alpha(20));
        cc.egui_ctx.set_visuals(visuals);
        let mut app = App { mpv: Err(String::new()), core: Some(core), incoming: extra::listen(cc.egui_ctx.clone()),
            osd: None, pinned: false, onboarded: extra::onboarded(), file: None, active: Instant::now(),
            trim: None, toast: None, job: None, rounded: false };
        if let Some(arg) = arg { app.open(arg); }
        Ok(Box::new(app))
    }))
}
