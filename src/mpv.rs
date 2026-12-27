use libloading::Library;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

#[repr(C)]
pub struct Param { kind: c_int, data: *mut c_void }
#[repr(C)]
struct GlInit { get: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void, ctx: *mut c_void }
#[repr(C)]
struct Fbo { fbo: c_int, w: c_int, h: c_int, format: c_int }

type Render = unsafe extern "C" fn(*mut c_void, *mut Param) -> c_int;
type Update = unsafe extern "C" fn(*mut c_void);

/// Engine loaded off the UI thread, so it runs in parallel with window creation.
pub struct Core { lib: Library, handle: *mut c_void }
// The mpv client API is thread safe; the handle is moved to the UI thread once.
unsafe impl Send for Core {}

pub struct Mpv {
    lib: Library,
    handle: *mut c_void,
    pub render_ctx: usize,
    pub render_fn: Render,
}

unsafe extern "C" fn gl_proc(_: *mut c_void, name: *const c_char) -> *mut c_void {
    type Get = unsafe extern "system" fn(*const c_char) -> *mut c_void;
    static GL: OnceLock<Option<Library>> = OnceLock::new();
    let Some(gl) = GL.get_or_init(|| Library::new("opengl32.dll").ok()) else { return null_mut() };
    if let Ok(wgl) = gl.get::<Get>(b"wglGetProcAddress\0") {
        let p = wgl(name);
        if !matches!(p as isize, -1..=3) { return p; }
    }
    gl.get::<*mut c_void>(CStr::from_ptr(name).to_bytes_with_nul()).map(|s| *s).unwrap_or(null_mut())
}

unsafe extern "C" fn wake(data: *mut c_void) {
    (*(data as *const eframe::egui::Context)).request_repaint();
}

macro_rules! sym {
    ($lib:expr, $name:literal, $ty:ty) => {
        *$lib.get::<$ty>(concat!($name, "\0").as_bytes()).map_err(|e| e.to_string())?
    };
}

impl Mpv {
    pub fn preload() -> Result<Core, String> {
        unsafe {
            let dll = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("libmpv-2.dll");
            let lib = Library::new(dll).map_err(|e| format!("Could not load libmpv-2.dll: {e}"))?;
            let handle = sym!(lib, "mpv_create", unsafe extern "C" fn() -> *mut c_void)();
            if handle.is_null() { return Err("Could not start the video engine".into()); }
            let option = sym!(lib, "mpv_set_option_string", unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> c_int);
            for (k, v) in [(c"vo", c"libmpv"), (c"hwdec", c"d3d11va,d3d11va-copy,auto-safe"), (c"ao", c"wasapi,"), (c"profile", c"fast"),
                           (c"config", c"no"), (c"osc", c"no"), (c"sub-auto", c"no"), (c"keep-open", c"yes"),
                           (c"load-scripts", c"no"), (c"ytdl", c"no"), (c"video-timing-offset", c"0"),
                           (c"demuxer-max-bytes", c"64MiB"), (c"demuxer-max-back-bytes", c"32MiB")] {
                option(handle, k.as_ptr(), v.as_ptr());
            }
            if sym!(lib, "mpv_initialize", unsafe extern "C" fn(*mut c_void) -> c_int)(handle) < 0 {
                return Err("Could not initialize the video engine".into());
            }
            Ok(Core { lib, handle })
        }
    }

    /// Must be called on the thread that owns the current OpenGL context.
    pub fn new(core: Result<Core, String>, egui: eframe::egui::Context) -> Result<Self, String> {
        let Core { lib, handle } = core?;
        unsafe {
            let mut init = GlInit { get: gl_proc, ctx: null_mut() };
            let mut params = [
                Param { kind: 1, data: c"opengl".as_ptr() as *mut c_void },
                Param { kind: 2, data: &mut init as *mut _ as *mut c_void },
                Param { kind: 0, data: null_mut() },
            ];
            let mut rctx = null_mut();
            let create = sym!(lib, "mpv_render_context_create", unsafe extern "C" fn(*mut *mut c_void, *mut c_void, *mut Param) -> c_int);
            if create(&mut rctx, handle, params.as_mut_ptr()) < 0 {
                return Err("Could not create the video renderer".into());
            }
            let set_cb = sym!(lib, "mpv_render_context_set_update_callback", unsafe extern "C" fn(*mut c_void, Update, *mut c_void));
            set_cb(rctx, wake, Box::into_raw(Box::new(egui)) as *mut c_void);
            let render_fn = sym!(lib, "mpv_render_context_render", Render);
            Ok(Self { handle, render_ctx: rctx as usize, render_fn, lib })
        }
    }

    pub fn command(&self, args: &[&str]) {
        let owned: Vec<CString> = args.iter().filter_map(|a| CString::new(*a).ok()).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|a| a.as_ptr()).collect();
        ptrs.push(null());
        unsafe {
            if let Ok(f) = self.lib.get::<unsafe extern "C" fn(*mut c_void, *const *const c_char) -> c_int>(b"mpv_command\0") {
                f(self.handle, ptrs.as_ptr());
            }
        }
    }

    pub fn set(&self, name: &str, value: impl ToString) {
        self.command(&["set", name, &value.to_string()]);
    }

    pub fn get(&self, name: &str) -> Option<String> {
        let name = CString::new(name).ok()?;
        unsafe {
            let get = self.lib.get::<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_char>(b"mpv_get_property_string\0").ok()?;
            let p = get(self.handle, name.as_ptr());
            if p.is_null() { return None; }
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            self.lib.get::<unsafe extern "C" fn(*mut c_void)>(b"mpv_free\0").ok()?(p as *mut c_void);
            Some(s)
        }
    }

    pub fn num(&self, name: &str) -> f64 {
        self.get(name).and_then(|s| s.parse().ok()).unwrap_or(0.0)
    }

    pub fn drain_events(&self) {
        unsafe {
            if let Ok(wait) = self.lib.get::<unsafe extern "C" fn(*mut c_void, f64) -> *const c_int>(b"mpv_wait_event\0") {
                while *wait(self.handle, 0.0) != 0 {}
            }
        }
    }
}

pub fn render(f: Render, ctx: usize, fbo: i32, w: i32, h: i32) {
    let mut target = Fbo { fbo, w, h, format: 0 };
    let mut flip: c_int = 1;
    // Never block the UI thread waiting for the frame's display time.
    let mut block: c_int = 0;
    let mut params = [
        Param { kind: 12, data: &mut block as *mut _ as *mut c_void },
        Param { kind: 3, data: &mut target as *mut _ as *mut c_void },
        Param { kind: 4, data: &mut flip as *mut _ as *mut c_void },
        Param { kind: 0, data: null_mut() },
    ];
    unsafe { f(ctx as *mut c_void, params.as_mut_ptr()); }
}
