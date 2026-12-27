//! The settings window as the program opens it. The page's files, its settings and how its
//! parts do come from the program; what is changed is saved by it a moment later, as app.js
//! does; what the page asks is asked of it, and its answers and what it tells are shown as
//! they come. The window runs on the thread that calls `open`, until it is closed.
use crate::dom::El;
use crate::host::{self, Page};
use crate::panel::Panel;
use crate::program::Answer;
use crate::scene::Scene;
use serde_json::Value;
use skia_safe::{images, AlphaType, ColorType, Data, EncodedImageFormat, ImageInfo};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, DrawIconEx, DI_NORMAL, HICON};

/// What the program answers, from any thread.
pub type Reply = Box<dyn FnOnce(Result<Value, String>) + Send>;

/// Mishmish drawn as asked: looks all as large, standing or falling; a PNG for each.
pub type Friend = Arc<dyn Fn(&[Value], u32, u32, bool) -> Vec<Vec<u8>> + Send + Sync>;

/// What the program gives the window.
pub struct Program {
    /// A file of the page (ui/), by its path there.
    pub read: Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>,
    /// The page's scripts that have its words and icons, by their paths there.
    pub scripts: Vec<String>,
    /// Does what the page asks, as invoke(): its name and what it needs; `Reply` is told the
    /// answer. It may take long (a dialog): it is not to keep the window waiting.
    pub ask: Arc<dyn Fn(&str, Value, Reply) + Send + Sync>,
    pub friend: Friend,
    /// Pictures the program made for the page, by the names its answers give them.
    pub pictures: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    /// The page it opens on, as "desk" or "dock:3"; none for the first.
    pub page: String,
}

enum Incoming {
    Event(String, Value),
    Answer(u64, Result<Value, String>),
    Status(Value),
    Failed(String),
}

/// What the program tells the open window: its events. The window is woken to hear them.
#[derive(Clone, Default)]
pub struct Tell(Arc<Mutex<VecDeque<Incoming>>>);

impl Tell {
    pub fn event(&self, name: &str, payload: Value) {
        self.push(Incoming::Event(name.into(), payload));
    }

    fn push(&self, what: Incoming) {
        self.0.lock().unwrap().push_back(what);
        host::wake();
    }

    fn take(&self) -> Vec<Incoming> {
        self.0.lock().unwrap().drain(..).collect()
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn expand(s: &str) -> String {
    let from = wide(s);
    let mut out = vec![0u16; 2048];
    let n = unsafe { ExpandEnvironmentStringsW(from.as_ptr(), out.as_mut_ptr(), out.len() as u32) } as usize;
    if n == 0 || n > out.len() {
        return s.to_string();
    }
    String::from_utf16_lossy(&out[..n - 1])
}

/// An item of the dock as a picture, as Windows shows its icon, 64 pixels a side.
pub fn dock_icon(item: &Value) -> Option<Vec<u8>> {
    const N: i32 = 64;
    unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut icon: HICON = std::ptr::null_mut();
        if let Some(from) = item["icon"].as_str().filter(|s| !s.is_empty()) {
            let (file, index) = match from.rsplit_once(',') {
                Some((f, i)) if i.trim().parse::<i32>().is_ok() => (f, i.trim().parse().unwrap()),
                _ => (from, 0),
            };
            let file = wide(&expand(file));
            SHDefExtractIconW(file.as_ptr(), index, 0, &mut icon, std::ptr::null_mut(), N as u32);
        }
        if icon.is_null() {
            let path = expand(item["path"].as_str()?);
            let mut info: SHFILEINFOW = std::mem::zeroed();
            let size = size_of::<SHFILEINFOW>() as u32;
            if path.starts_with("shell:") {
                let mut pidl = std::ptr::null_mut();
                if SHParseDisplayName(wide(&path).as_ptr(), std::ptr::null_mut(), &mut pidl, 0, std::ptr::null_mut()) == 0 {
                    SHGetFileInfoW(pidl as _, 0, &mut info, size, SHGFI_PIDL | SHGFI_ICON | SHGFI_LARGEICON);
                    CoTaskMemFree(pidl as _);
                }
            } else {
                SHGetFileInfoW(wide(&path).as_ptr(), 0, &mut info, size, SHGFI_ICON | SHGFI_LARGEICON);
            }
            icon = info.hIcon;
        }
        if icon.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let mut b: BITMAPINFO = std::mem::zeroed();
        b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        b.bmiHeader.biWidth = N;
        b.bmiHeader.biHeight = -N;
        b.bmiHeader.biPlanes = 1;
        b.bmiHeader.biBitCount = 32;
        b.bmiHeader.biCompression = BI_RGB;
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(dc, &b, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        let old = SelectObject(dc, bitmap as _);
        DrawIconEx(dc, 0, 0, icon, N, N, 0, std::ptr::null_mut(), DI_NORMAL);
        GdiFlush();
        let pixels = std::slice::from_raw_parts(bits as *const u8, (N * N * 4) as usize).to_vec();
        SelectObject(dc, old);
        DeleteObject(bitmap as _);
        DeleteDC(dc);
        DestroyIcon(icon);
        let info = ImageInfo::new((N, N), ColorType::BGRA8888, AlphaType::Premul, None);
        let image = images::raster_from_data(&info, Data::new_copy(&pixels), (N * 4) as usize)?;
        Some(image.encode(None, EncodedImageFormat::PNG, None)?.as_bytes().to_vec())
    }
}

/// Pictures of Mishmish drawn on the side while the window is open: what is asked for at once
/// is drawn together, up to 24 at a time, which is much faster. The last few hundred are kept.
#[derive(Default)]
pub struct Drawn {
    pub ready: HashMap<String, Vec<u8>>,
    order: VecDeque<String>,
    pub asked: HashSet<String>,
}

const KEPT: usize = 400;

/// Draws what is sent to it ("friend:{look, width, height, falling}") on its own thread, and
/// wakes the window as each lot is ready.
pub fn drawer(drawn: Arc<Mutex<Drawn>>, friend: Friend) -> mpsc::Sender<String> {
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        while let Ok(first) = rx.recv() {
            let mut all = vec![first];
            all.extend(rx.try_iter());
            // The large picture follows what is chosen, but only the last of many: the rest are let go.
            let big = |src: &String| src.contains(r#""width":340"#);
            if let Some(last) = all.iter().rev().find(|s| big(s)).cloned() {
                let gone: Vec<String> = all.iter().filter(|s| big(s) && **s != last).cloned().collect();
                if !gone.is_empty() {
                    let mut d = drawn.lock().unwrap();
                    for g in &gone {
                        d.asked.remove(g);
                    }
                }
                all.retain(|s| !big(s) || *s == last);
            }
            // Each size alone, as the program draws them.
            let mut sizes: Vec<((u64, u64, bool), Vec<(String, Value)>)> = Vec::new();
            for src in all {
                let Some(asked) = src.strip_prefix("friend:").and_then(|j| serde_json::from_str::<Value>(j).ok()) else { continue };
                let size = (asked["width"].as_u64().unwrap_or(150), asked["height"].as_u64().unwrap_or(168), asked["falling"].as_bool() == Some(true));
                match sizes.iter_mut().find(|(s, _)| *s == size) {
                    Some((_, list)) => list.push((src, asked["look"].clone())),
                    None => sizes.push((size, vec![(src, asked["look"].clone())])),
                }
            }
            for ((w, h, falling), list) in sizes {
                for some in list.chunks(24) {
                    let looks: Vec<Value> = some.iter().map(|(_, l)| l.clone()).collect();
                    let pictures = friend(&looks, (w as u32).clamp(32, 1200), (h as u32).clamp(32, 1200), falling);
                    let mut d = drawn.lock().unwrap();
                    for ((src, _), png) in some.iter().zip(pictures) {
                        d.asked.remove(src);
                        if !png.is_empty() {
                            d.ready.insert(src.clone(), png);
                            d.order.push_back(src.clone());
                        }
                    }
                    while d.order.len() > KEPT {
                        if let Some(old) = d.order.pop_front() {
                            d.ready.remove(&old);
                        }
                    }
                    drop(d);
                    host::wake();
                }
            }
        }
    });
    tx
}

/// The program's answer, waited for: what the page waits for before it is shown.
fn ask_now(ask: &Arc<dyn Fn(&str, Value, Reply) + Send + Sync>, name: &str, args: Value) -> Option<Value> {
    let (tx, rx) = mpsc::channel();
    ask(name, args, Box::new(move |r| drop(tx.send(r))));
    rx.recv_timeout(Duration::from_secs(10)).ok()?.ok()
}

/// What the program tells and answers, given to the page in the order it came.
fn hear(panel: &Panel, tell: &Tell, waiting: &RefCell<HashMap<u64, Answer>>) {
    for what in tell.take() {
        match what {
            Incoming::Event(name, payload) => panel.heard(&name, &payload),
            Incoming::Status(now) => drop(panel.status(&now)),
            Incoming::Failed(e) => panel.fail(&e),
            Incoming::Answer(id, r) => {
                let then = waiting.borrow_mut().remove(&id);
                if let Some(then) = then {
                    then(panel, r);
                }
            }
        }
    }
}

/// Opens the window and runs it until it is closed. `tell` is how the program tells it what
/// happens meanwhile.
pub fn open(program: Program, tell: Tell) {
    let read = program.read.clone();
    let text = move |path: &str| read(path).and_then(|b| String::from_utf8(b).ok());
    let all = ask_now(&program.ask, "load", Value::Null).unwrap_or(Value::Null);
    let sheet = ["desk/looks.css", "eyes.css", "style.css", "panel-start.css"].iter().filter_map(|f| text(f)).collect::<Vec<_>>().join("\n");
    let fonts: [(&str, &[u8]); 5] = [
        // The verses' letters, made a TrueType file from the page's desk/fonts/AmiriQuran.woff2, which Skia does not read.
        ("Amiri Quran", include_bytes!("../assets/AmiriQuran.ttf")),
        ("Archivo", include_bytes!("../../ui/fonts/Regular.ttf")),
        ("Archivo", include_bytes!("../../ui/fonts/SemiBold.ttf")),
        ("Archivo", include_bytes!("../../ui/fonts/Bold.ttf")),
        ("ArchivoBlack", include_bytes!("../../ui/fonts/ItalicBlack.ttf")),
    ];

    // Mishmish's pictures, drawn on the side; the dock's icons; the program's pictures; the page's files.
    let drawn = Arc::new(Mutex::new(Drawn::default()));
    let (shown, pictures, read) = (drawn.clone(), program.pictures.clone(), program.read.clone());
    let load = move |src: &str| -> Option<Vec<u8>> {
        match src {
            "flix.png" => Some(include_bytes!("../assets/flix.png").to_vec()),
            _ if src.starts_with("dock:") => dock_icon(&serde_json::from_str(&src[5..]).ok()?),
            _ if src.starts_with("friend:") => shown.lock().unwrap().ready.get(src).cloned(),
            _ if src.starts_with("program:") => pictures.lock().unwrap().get(&src[8..]).cloned(),
            _ => read(src),
        }
    };
    let mut scene = Scene::new(&sheet, &fonts, load);

    // Filled in from what `load` gave, below.
    let mut panel = Panel::new(Value::Null, String::new());
    let text_rc = text.clone();
    panel.read = Rc::new(move |path: &str| text_rc(path));
    let ask = drawer(drawn.clone(), program.friend.clone());
    panel.ready = Rc::new(move |src: &str| {
        let mut d = drawn.lock().unwrap();
        if d.ready.contains_key(src) {
            return true;
        }
        if d.asked.insert(src.to_string()) {
            let _ = ask.send(src.to_string());
        }
        false
    });
    panel.close = Rc::new(host::close);
    panel.minimize = Rc::new(host::minimize);

    // What the page asks, answered on this thread when it comes; "later" is answered here.
    let waiting: Rc<RefCell<HashMap<u64, Answer>>> = Default::default();
    let next = Rc::new(Cell::new(0u64));
    let (program_ask, told, wait) = (program.ask.clone(), tell.clone(), waiting.clone());
    let asked: Rc<dyn Fn(&str, Value, Answer)> = Rc::new(move |name: &str, args: Value, then: Answer| {
        let id = next.get();
        next.set(id + 1);
        wait.borrow_mut().insert(id, then);
        let told = told.clone();
        let reply: Reply = Box::new(move |r| told.push(Incoming::Answer(id, r)));
        if name == "later" {
            let ms = args["ms"].as_u64().unwrap_or(0);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(ms));
                reply(Ok(Value::Null));
            });
        } else {
            program_ask(name, args, reply);
        }
    });
    panel.asked = asked.clone();
    panel.act = Rc::new(move |name: &str, args: Value| asked(name, args, Box::new(|_, _| {})));

    // A slider sends many values a second: only where it rests is saved, 220 ms after.
    let (save_tx, save_rx) = mpsc::channel::<Option<Value>>();
    let (program_ask, told) = (program.ask.clone(), tell.clone());
    let saver = std::thread::spawn(move || {
        let save = |v: Value| {
            let told = told.clone();
            program_ask("save", serde_json::json!({ "settings": v }), Box::new(move |r| {
                if let Err(e) = r {
                    told.push(Incoming::Failed(e));
                }
            }));
        };
        while let Ok(Some(mut v)) = save_rx.recv() {
            loop {
                match save_rx.recv_timeout(Duration::from_millis(220)) {
                    Ok(Some(newer)) => v = newer,
                    Ok(None) | Err(mpsc::RecvTimeoutError::Disconnected) => return save(v),
                    Err(mpsc::RecvTimeoutError::Timeout) => break,
                }
            }
            save(v);
        }
    });
    let to_save = save_tx.clone();
    panel.save = Rc::new(move |v: &Value| drop(to_save.send(Some(v.clone()))));

    {
        let sources: Vec<String> = program.scripts.iter().filter_map(|f| text(f)).collect();
        let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
        let mut s = panel.state.borrow_mut();
        s.words = Rc::new(crate::words::Words::from_js(&sources));
        crate::panel::set_icons(crate::words::icons_from_js(&sources));
        s.wardrobe = ask_now(&program.ask, "friend_wardrobe", Value::Null).unwrap_or(Value::Null);
    }
    panel.loaded(&all);
    if let Some(now) = ask_now(&program.ask, "status", Value::Null) {
        panel.status(&now);
    }
    if !program.page.is_empty() {
        panel.go(&program.page);
    }
    // What is new, once after each update.
    panel.news(false);

    // How each part does, asked each second; the window hears of it when it changed.
    let open = Arc::new(AtomicBool::new(true));
    {
        let (open, program_ask, told) = (open.clone(), program.ask.clone(), tell.clone());
        std::thread::spawn(move || {
            let last: Arc<Mutex<Value>> = Arc::new(Mutex::new(Value::Null));
            while open.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(1000));
                let (last, told) = (last.clone(), told.clone());
                program_ask("status", Value::Null, Box::new(move |r| {
                    if let Ok(now) = r {
                        let mut was = last.lock().unwrap();
                        if *was != now {
                            *was = now.clone();
                            told.push(Incoming::Status(now));
                        }
                    }
                }));
            }
        });
    }

    let settings = panel.state.borrow().settings.clone();
    let opened = (settings["windowWide"].as_u64().unwrap_or(1220) as u32, settings["windowTall"].as_u64().unwrap_or(840) as u32);
    let (size_panel, dark_panel, animate_panel, render_panel, focus_panel) = (panel.clone(), panel.clone(), panel.clone(), panel.clone(), panel.clone());
    let dark = Rc::new(move || dark_panel.state.borrow().settings["theme"].as_str() != Some("light"));
    let size = Rc::new(move || size_panel.state.borrow().settings["windowSize"].as_u64().unwrap_or(100) as u32);
    let animate: Rc<dyn Fn(f64, f64, bool) -> bool> = Rc::new(move |now, touched, front| animate_panel.animate(now, touched, front));
    let (tell_r, waiting_r) = (tell.clone(), waiting.clone());
    let render: Rc<dyn Fn() -> El> = Rc::new(move || {
        hear(&render_panel, &tell_r, &waiting_r);
        render_panel.render()
    });
    // The tray menu and the taskbar change the same settings: they are read again on return.
    let focused: Rc<dyn Fn()> = Rc::new(move || focus_panel.reload(|_| {}));
    let program_ask = program.ask.clone();
    let sized: Rc<dyn Fn(u32, u32)> = Rc::new(move |w, h| program_ask("sized", serde_json::json!({ "wide": w, "tall": h }), Box::new(|_| {})));
    scene.set(render());
    let key_panel = panel.clone();
    let key: Rc<dyn Fn(u32, bool) -> bool> = Rc::new(move |code, ctrl| key_panel.window_key(code, ctrl));
    host::run("Flix Desk", Page { scene, render, size, dark, opened, sized, dirty: panel.dirty.clone(), animate, focused, key });
    open.store(false, Ordering::Relaxed);
    // What was changed last is saved before the window is gone.
    let _ = save_tx.send(None);
    let _ = saver.join();
}
