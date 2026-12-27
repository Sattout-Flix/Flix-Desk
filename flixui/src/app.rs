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
use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED};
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
    /// An item of the dock (its icon and path) as the program draws it: 64 × 64 pixels, red,
    /// green, blue, alpha, a byte each, as the page's dock_picture; asked on a thread of its own.
    pub dock: Arc<dyn Fn(&Value) -> Option<Vec<u8>> + Send + Sync>,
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
    /// What was saved is not all that is shown: something else was changed meanwhile.
    Stale,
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

/// COM begun on this thread, and ended as often as it was begun.
struct Com(bool);

impl Com {
    fn begin() -> Com {
        Com(unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) } >= 0)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// A picture of `n` × `n` pixels (red, green, blue, alpha) as a PNG.
fn png(n: i32, rgba: &[u8]) -> Option<Vec<u8>> {
    if rgba.len() != (n * n * 4) as usize {
        return None;
    }
    let info = ImageInfo::new((n, n), ColorType::RGBA8888, AlphaType::Unpremul, None);
    let image = images::raster_from_data(&info, Data::new_copy(rgba), (n * 4) as usize)?;
    Some(image.encode(None, EncodedImageFormat::PNG, None)?.as_bytes().to_vec())
}

/// An item of the dock as a picture, as Windows shows its icon, 64 pixels a side: where no
/// program draws it (examples/home.rs).
pub fn dock_icon(item: &Value) -> Option<Vec<u8>> {
    const N: i32 = 64;
    unsafe {
        let _com = Com::begin();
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
        // Let go whatever happens below.
        struct Icon(HICON);
        impl Drop for Icon {
            fn drop(&mut self) {
                unsafe { DestroyIcon(self.0) };
            }
        }
        let icon = Icon(icon);
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        if dc.is_null() {
            return None;
        }
        let mut b: BITMAPINFO = std::mem::zeroed();
        b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        b.bmiHeader.biWidth = N;
        b.bmiHeader.biHeight = -N;
        b.bmiHeader.biPlanes = 1;
        b.bmiHeader.biBitCount = 32;
        b.bmiHeader.biCompression = BI_RGB;
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(dc, &b, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bitmap as _);
        DrawIconEx(dc, 0, 0, icon.0, N, N, 0, std::ptr::null_mut(), DI_NORMAL);
        GdiFlush();
        let pixels = std::slice::from_raw_parts(bits as *const u8, (N * N * 4) as usize).to_vec();
        SelectObject(dc, old);
        DeleteObject(bitmap as _);
        DeleteDC(dc);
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
                        // What could not be drawn stays asked for: else it would be asked, and
                        // the page built again, without end.
                        if !png.is_empty() {
                            d.asked.remove(src);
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

/// What was changed here, from `base` to `mine`, laid over what the program has by now: what
/// was not touched here stays as another window, the tray or the desktop left it.
fn merged(base: &Value, mine: &Value, theirs: &Value) -> Value {
    if mine == base {
        return theirs.clone();
    }
    let (Value::Object(b), Value::Object(m), Value::Object(t)) = (base, mine, theirs) else {
        return mine.clone();
    };
    let mut out = t.clone();
    for (k, v) in m {
        match (b.get(k), t.get(k)) {
            (Some(was), _) if was == v => {}
            (Some(was), Some(now)) => drop(out.insert(k.clone(), merged(was, v, now))),
            _ => drop(out.insert(k.clone(), v.clone())),
        }
    }
    for k in b.keys().filter(|k| !m.contains_key(*k)) {
        out.shift_remove(k);
    }
    Value::Object(out)
}

/// Settings where a group is written as something else (by hand, in the file) get the
/// program's own group there: the page sets values within its groups.
pub(crate) fn mend(settings: &mut Value, defaults: &Value) {
    let Value::Object(own) = defaults else { return };
    match settings {
        Value::Object(s) => own.iter().filter(|(_, d)| d.is_object()).for_each(|(k, d)| {
            if let Some(v) = s.get_mut(k) {
                mend(v, d);
            }
        }),
        // Nothing there: a value is set in it as in an empty group.
        Value::Null => {}
        other => *other = defaults.clone(),
    }
}

/// What `load` gave, if it holds the settings: without them nothing is shown, or saved.
fn whole(all: Result<Value, String>) -> Result<Value, String> {
    let mut all = all?;
    if !all["settings"].as_object().is_some_and(|s| !s.is_empty()) {
        return Err("settings".into());
    }
    let defaults = all["defaults"].clone();
    mend(&mut all["settings"], &defaults);
    Ok(all)
}

/// Whether what the program tells holds what the page takes from it.
fn sound(name: &str, payload: &Value) -> bool {
    match name {
        "desk" => payload["desk"]["places"].is_object(),
        "control" => payload["control"].is_object(),
        "edited" => payload["desk"].is_object() && payload["dock"].is_object(),
        "notch-set" | "dock" => payload.is_object(),
        _ => true,
    }
}

type Ask = Arc<dyn Fn(&str, Value, Reply) + Send + Sync>;

/// What the saver is given, in the order it was done.
enum Work {
    Settings(Value),
    Ask(String, Value, Reply),
    End,
}

/// Saves what was changed once it rests, 220 ms after, and asks what the page asks: always
/// after what was changed before it, so that no answer is older than what is shown. `base`
/// is what `load` gave last; before it did, nothing is saved.
fn saver(ask: Ask, tell: Tell, base: Arc<Mutex<Option<Value>>>, work: mpsc::Receiver<Work>) {
    let save = |v: Value| {
        let Some(was) = base.lock().unwrap().clone() else {
            return tell.push(Incoming::Failed("settings".into()));
        };
        let out = match whole(answer(&ask, "load", Value::Null)) {
            Ok(all) => merged(&was, &v, &all["settings"]),
            Err(_) => v.clone(),
        };
        match answer(&ask, "save", serde_json::json!({ "settings": out })) {
            Err(e) => tell.push(Incoming::Failed(e)),
            Ok(_) => {
                let other = out != v;
                *base.lock().unwrap() = Some(v);
                if other {
                    tell.push(Incoming::Stale);
                }
            }
        }
    };
    let mut changed: Option<Value> = None;
    // Asked for while something was still being changed: they wait until it rests.
    let mut loads: Vec<Reply> = Vec::new();
    loop {
        let next = if changed.is_some() { work.recv_timeout(Duration::from_millis(220)) } else { work.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected) };
        match next {
            Ok(Work::Settings(v)) => {
                changed = Some(v);
                continue;
            }
            Ok(Work::Ask(name, _, reply)) if name == "load" && changed.is_some() => {
                loads.push(reply);
                continue;
            }
            Ok(Work::Ask(name, args, reply)) => {
                changed.take().into_iter().for_each(&save);
                ask(&name, args, reply);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => changed.take().into_iter().for_each(&save),
            Ok(Work::End) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                changed.take().into_iter().for_each(&save);
                return;
            }
        }
        for reply in loads.drain(..) {
            ask("load", Value::Null, reply);
        }
    }
}

/// As `asked`, for `load`: an answer that has no settings is none, and one from before
/// something was changed here is let go, and asked for again.
fn load_settled(raw: Rc<dyn Fn(&str, Value, Answer)>, edits: Rc<Cell<u64>>, base: Arc<Mutex<Option<Value>>>, then: Answer) {
    let (at, again) = (edits.get(), raw.clone());
    raw("load", Value::Null, Box::new(move |panel, r| {
        if r.is_ok() && edits.get() != at {
            return load_settled(again, edits, base, then);
        }
        let r = whole(r);
        if let Ok(all) = &r {
            *base.lock().unwrap() = Some(all["settings"].clone());
        }
        then(panel, r);
    }));
}

/// The program's answer, waited for: what the page waits for before it is shown.
fn answer(ask: &Ask, name: &str, args: Value) -> Result<Value, String> {
    let (tx, rx) = mpsc::channel();
    ask(name, args, Box::new(move |r| drop(tx.send(r))));
    rx.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|_| Err("no answer".into()))
}

/// What the program tells and answers, given to the page in the order it came.
fn hear(panel: &Panel, tell: &Tell, waiting: &RefCell<HashMap<u64, Answer>>) {
    for what in tell.take() {
        match what {
            Incoming::Event(name, payload) if !sound(&name, &payload) => {}
            Incoming::Event(name, payload) => panel.heard(&name, &payload),
            Incoming::Stale => panel.reload(|_| {}),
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
/// happens meanwhile. False when the program did not give its settings: no window then, for
/// what it would show, and save, were not the person's.
pub fn open(program: Program, tell: Tell) -> bool {
    host::coming();
    let read = program.read.clone();
    let text = move |path: &str| read(path).and_then(|b| String::from_utf8(b).ok());
    let Ok(all) = whole(answer(&program.ask, "load", Value::Null)) else { return false };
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
    let icons = icons(program.dock.clone(), &all["settings"]["dock"]["items"]);
    let load = move |src: &str| -> Option<Vec<u8>> {
        match src {
            "flix.png" => Some(include_bytes!("../assets/flix.png").to_vec()),
            _ if src.starts_with("dock:") => icons(&src[5..]),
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
    let (work, works) = mpsc::channel::<Work>();
    let (asks, told, wait) = (work.clone(), tell.clone(), waiting.clone());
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
            let _ = asks.send(Work::Ask(name.into(), args, reply));
        }
    });
    let (edits, base) = (Rc::new(Cell::new(0u64)), Arc::new(Mutex::new(Some(all["settings"].clone()))));
    let asked: Rc<dyn Fn(&str, Value, Answer)> = {
        let (raw, edits, base) = (asked, edits.clone(), base.clone());
        Rc::new(move |name: &str, args: Value, then: Answer| if name == "load" { load_settled(raw.clone(), edits.clone(), base.clone(), then) } else { raw(name, args, then) })
    };
    panel.asked = asked.clone();
    panel.act = Rc::new(move |name: &str, args: Value| asked(name, args, Box::new(|_, _| {})));

    // A slider sends many values a second: only where it rests is saved, 220 ms after.
    let (program_ask, told) = (program.ask.clone(), tell.clone());
    let saving = std::thread::spawn(move || saver(program_ask, told, base, works));
    let changes = work.clone();
    panel.save = Rc::new(move |v: &Value| {
        edits.set(edits.get() + 1);
        let _ = changes.send(Work::Settings(v.clone()));
    });

    {
        let sources: Vec<String> = program.scripts.iter().filter_map(|f| text(f)).collect();
        let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
        let mut s = panel.state.borrow_mut();
        s.words = Rc::new(crate::words::Words::from_js(&sources));
        crate::panel::set_icons(crate::words::icons_from_js(&sources));
        s.wardrobe = answer(&program.ask, "friend_wardrobe", Value::Null).unwrap_or(Value::Null);
    }
    panel.loaded(&all);
    if let Ok(now) = answer(&program.ask, "status", Value::Null) {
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
                // Not while nobody sees it, as the page.
                if host::small() {
                    continue;
                }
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
    let _ = work.send(Work::End);
    let _ = saving.join();
    true
}

/// The dock's pictures, by what they are drawn from, drawn by the program on a thread of their
/// own: those the first page shows are begun at once, while the window is made ready.
fn icons(draw: Arc<dyn Fn(&Value) -> Option<Vec<u8>> + Send + Sync>, items: &Value) -> impl Fn(&str) -> Option<Vec<u8>> {
    type Wanted = (String, Option<mpsc::Sender<Option<Vec<u8>>>>);
    let (tx, rx) = mpsc::channel::<Wanted>();
    for item in items.as_array().into_iter().flatten().filter(|i| i["path"].as_str() != Some("-")).take(12) {
        if let Some(src) = crate::dock::picture(item).get("src") {
            let _ = tx.send((src.trim_start_matches("dock:").into(), None));
        }
    }
    std::thread::spawn(move || {
        let mut made: HashMap<String, Option<Vec<u8>>> = HashMap::new();
        for (key, reply) in rx {
            let picture = made.entry(key).or_insert_with_key(|key| draw(&serde_json::from_str(key).ok()?).and_then(|p| png(64, &p)));
            if let Some(reply) = reply {
                let _ = reply.send(picture.clone());
            }
        }
    });
    move |key| {
        let (reply, answer) = mpsc::channel();
        tx.send((key.into(), Some(reply))).ok()?;
        answer.recv().ok()?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A program with these settings that keeps what is saved, in order; a save takes `slow` ms.
    fn program(settings: Value, slow: u64) -> (Ask, Arc<Mutex<Value>>, Arc<Mutex<Vec<String>>>) {
        let (now, done) = (Arc::new(Mutex::new(settings)), Arc::new(Mutex::new(Vec::new())));
        let (n, d) = (now.clone(), done.clone());
        let ask: Ask = Arc::new(move |name: &str, args: Value, reply: Reply| {
            let (n, d, name) = (n.clone(), d.clone(), name.to_string());
            std::thread::spawn(move || {
                if name == "save" {
                    std::thread::sleep(Duration::from_millis(slow));
                    *n.lock().unwrap() = args["settings"].clone();
                    d.lock().unwrap().push(name.clone());
                }
                let all = json!({ "settings": *n.lock().unwrap(), "defaults": {} });
                if name != "load" && name != "save" {
                    d.lock().unwrap().push(name);
                }
                reply(Ok(all));
            });
        });
        (ask, now, done)
    }

    #[test]
    fn a_change_here_leaves_what_others_changed() {
        let base = json!({ "a": { "x": 1, "y": 1, "gone": 1 }, "b": [1], "c": 1 });
        let mine = json!({ "a": { "x": 2, "y": 1, "new": 5 }, "b": [1], "c": 1 });
        let theirs = json!({ "a": { "x": 1, "y": 9, "gone": 1 }, "b": [1, 2], "c": 3 });
        assert_eq!(merged(&base, &mine, &theirs), json!({ "a": { "x": 2, "y": 9, "new": 5 }, "b": [1, 2], "c": 3 }));
        assert_eq!(merged(&base, &base, &theirs), theirs);
    }

    #[test]
    fn settings_that_did_not_come_are_none() {
        for bad in [Value::Null, json!([]), json!({}), json!({ "settings": null }), json!({ "settings": {} }), json!({ "settings": "x" })] {
            assert!(whole(Ok(bad)).is_err());
        }
        let all = whole(Ok(json!({ "settings": { "desk": 7, "lang": "ar" }, "defaults": { "desk": { "on": true }, "lang": "en", "dock": { "on": false } } }))).unwrap();
        assert_eq!(all["settings"], json!({ "desk": { "on": true }, "lang": "ar" }));
    }

    #[test]
    fn nothing_is_saved_before_a_load() {
        let (ask, now, done) = program(json!({ "a": 1 }), 0);
        let (tx, rx) = mpsc::channel();
        tx.send(Work::Settings(json!({ "b": 2 }))).unwrap();
        tx.send(Work::End).unwrap();
        saver(ask, Tell::default(), Default::default(), rx);
        assert_eq!((now.lock().unwrap().clone(), done.lock().unwrap().len()), (json!({ "a": 1 }), 0));
    }

    /// The window is come back to right after a change: `load` is answered with the change in it.
    #[test]
    fn a_load_waits_for_what_was_changed() {
        let (ask, now, done) = program(json!({ "a": 1, "tray": 1 }), 30);
        let base = Arc::new(Mutex::new(Some(json!({ "a": 1, "tray": 0 }))));
        let (tx, rx) = mpsc::channel();
        let (told, heard) = mpsc::channel();
        tx.send(Work::Settings(json!({ "a": 2, "tray": 0 }))).unwrap();
        tx.send(Work::Ask("load".into(), Value::Null, Box::new(move |r| drop(told.send(r))))).unwrap();
        let tell = Tell::default();
        let t = tell.clone();
        let run = std::thread::spawn(move || saver(ask, t, base, rx));
        let all = heard.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        assert_eq!(all["settings"], json!({ "a": 2, "tray": 1 }));
        // The tray's change is not shown yet: the page is told to load again.
        assert!(matches!(tell.take()[..], [Incoming::Stale]));
        // What is asked after a change is done after it, and the last change is saved at the end.
        tx.send(Work::Settings(json!({ "a": 3, "tray": 0 }))).unwrap();
        tx.send(Work::Ask("export".into(), Value::Null, Box::new(|_| {}))).unwrap();
        tx.send(Work::Settings(json!({ "a": 4, "tray": 0 }))).unwrap();
        tx.send(Work::End).unwrap();
        run.join().unwrap();
        assert_eq!(now.lock().unwrap().clone(), json!({ "a": 4, "tray": 1 }));
        assert_eq!(done.lock().unwrap().iter().filter(|d| *d == "save").count(), 3);
    }

    #[test]
    fn a_picture_of_another_size_is_none() {
        assert!(png(64, &[0; 7]).is_none());
        assert!(png(2, &[255; 16]).is_some());
    }
}
