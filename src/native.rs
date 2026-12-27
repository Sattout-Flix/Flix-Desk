//! The settings window, drawn by Flix Desk itself (the flixui crate) and without a browser.
//! What it asks is done here, and what the program tells of is told to it. It is made when
//! it's asked for and gone when it's closed.
use crate::App;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Listener, Manager};
use windows_sys::Win32::System::Memory::{HeapOptimizeResources, HeapSetInformation};
use windows_sys::Win32::System::SystemServices::{HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, HEAP_OPTIMIZE_RESOURCES_INFORMATION};
use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, PostMessageW, SetForegroundWindow, ShowWindow, SW_RESTORE, WM_CLOSE};

/// What the program tells the page, by name, as app.js and panel-update.js listen for it.
/// "page" and "held" are not here: they are of one window, and told to it alone.
const EVENTS: [&str; 8] = ["window-size", "desk", "control", "notch-set", "edited", "dock", "update", "update-progress"];

static OPEN: AtomicBool = AtomicBool::new(false);
/// The sound that is tried now.
static HEARD: Mutex<Option<crate::voice::Playing>> = Mutex::new(None);
static TELL: Mutex<Option<flixui::app::Tell>> = Mutex::new(None);
/// Asked for while the last one was going (it saves what was changed): opened again after, on this page.
static AGAIN: Mutex<Option<String>> = Mutex::new(None);

/// Closes the window, if it is open: the program ends, or gives Windows its look back.
pub fn close() {
    let window = flixui::host::window();
    if !window.is_null() {
        unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
    }
}

/// Opens the window on a page ("" for the first), or brings it back if it is open.
pub fn show(app: &AppHandle, page: &str) {
    if OPEN.swap(true, Ordering::SeqCst) {
        let window = flixui::host::window();
        if !window.is_null() {
            unsafe {
                if IsIconic(window) != 0 {
                    ShowWindow(window, SW_RESTORE);
                }
                SetForegroundWindow(window);
            }
        }
        if window.is_null() && flixui::host::gone() {
            *AGAIN.lock().unwrap() = Some(page.to_owned());
            // It may have ended just now, and not seen this: then it is opened here.
            if OPEN.load(Ordering::SeqCst) {
                return;
            }
            return again(app);
        }
        if let (false, Some(tell)) = (page.is_empty(), TELL.lock().unwrap().as_ref()) {
            tell.event("page", json!(page));
        }
        return;
    }
    let (app, page) = (app.clone(), page.to_owned());
    std::thread::spawn(move || {
        let tell = flixui::app::Tell::default();
        let heard: Vec<_> = EVENTS.iter().map(|&name| {
            let tell = tell.clone();
            app.listen_any(name, move |e| tell.event(name, serde_json::from_str(e.payload()).unwrap_or(Value::Null)))
        }).collect();
        *TELL.lock().unwrap() = Some(tell.clone());
        let read_app = app.clone();
        let read: Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync> = Arc::new(move |path: &str| read_app.asset_resolver().get(path.to_string()).map(|a| a.bytes));
        // The page's scripts that hold its words and icons: those beside index.html, and three others.
        let mut scripts: Vec<String> = app.asset_resolver().iter().map(|(p, _)| p.trim_start_matches('/').to_string()).filter(|p| p.ends_with(".js") && !p.contains('/')).collect();
        scripts.sort();
        scripts.extend(["desk/looks.js", "desk/prayer.js", "control/icons.js"].map(String::from));
        let pictures: Arc<Mutex<HashMap<String, Vec<u8>>>> = Default::default();
        let (ask_app, ask_pictures) = (app.clone(), pictures.clone());
        let ask: Arc<dyn Fn(&str, Value, flixui::app::Reply) + Send + Sync> = Arc::new(move |name: &str, args: Value, reply: flixui::app::Reply| {
            let (app, name, pictures) = (ask_app.clone(), name.to_string(), ask_pictures.clone());
            // A dialog may be opened: never on the window's thread.
            std::thread::spawn(move || reply(answer(&app, &name, args, &pictures)));
        });
        let friend: flixui::app::Friend = Arc::new(|looks: &[Value], w: u32, h: u32, falling: bool| {
            let looks: Vec<mishmish::Look> = looks.iter().filter_map(|l| serde_json::from_value(l.clone()).ok()).collect();
            let draw = if falling { mishmish::portraits_falling } else { mishmish::portraits };
            draw(&looks, w, h).unwrap_or_default().iter().map(|p| p.png().unwrap_or_default()).collect()
        });
        let dock: Arc<dyn Fn(&Value) -> Option<Vec<u8>> + Send + Sync> = Arc::new(|item: &Value| crate::dock::picture(&serde_json::from_value(item.clone()).ok()?, 64));
        flixui::app::open(flixui::app::Program { read, scripts, ask, friend, dock, pictures, page }, tell);
        for id in heard {
            app.unlisten(id);
        }
        *TELL.lock().unwrap() = None;
        *HEARD.lock().unwrap() = None;
        // The Start menu kept open is let go with the window.
        crate::hold::stop();
        OPEN.store(false, Ordering::SeqCst);
        again(&app);
        // What the window used goes back to Windows, once its last threads are done.
        std::thread::sleep(std::time::Duration::from_secs(2));
        if !OPEN.load(Ordering::SeqCst) {
            give_back();
        }
    });
}

/// Heaps keep what was freed for the next time. The program goes on for days
/// without this window, so all of them let go of it.
fn give_back() {
    let about = HEAP_OPTIMIZE_RESOURCES_INFORMATION { Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, Flags: 0 };
    unsafe { HeapSetInformation(std::ptr::null_mut(), HeapOptimizeResources, (&raw const about).cast(), size_of_val(&about)) };
}

/// Opens the window that was asked for while the last one was going.
fn again(app: &AppHandle) {
    let page = AGAIN.lock().unwrap().take();
    if let Some(page) = page {
        show(app, &page);
    }
}

/// What the page asks, done as the command of the same name does.
fn answer(app: &AppHandle, name: &str, a: Value, pictures: &Mutex<HashMap<String, Vec<u8>>>) -> Result<Value, String> {
    use tauri::async_runtime::block_on;
    let state = || app.state::<App>();
    let text = |k: &str| a[k].as_str().unwrap_or("").to_string();
    let on = |k: &str| a[k].as_bool().unwrap_or(false);
    let null = |_| Value::Null;
    let value = |v: Result<Value, serde_json::Error>| v.map_err(|e| e.to_string());
    match name {
        "load" => Ok(crate::load(state())),
        "status" => Ok(crate::status(state())),
        "save" => crate::save(app.clone(), a["settings"].clone()).map(null),
        "sized" => {
            crate::sized(app, a["wide"].as_u64().unwrap_or(0) as u32, a["tall"].as_u64().unwrap_or(0) as u32);
            Ok(Value::Null)
        }
        "set_autostart" => crate::set_autostart(on("on")).map(Value::Bool),
        "restart_explorer" => Ok(null(crate::restart_explorer(state()))),
        "hold_start" => {
            let window = flixui::host::window() as usize;
            if on("on") && window != 0 {
                let tell = TELL.lock().unwrap().clone();
                crate::hold::start_on(window, move |what| {
                    if let Some(tell) = &tell {
                        tell.event("held", json!(what));
                    }
                });
            } else {
                crate::hold::stop();
            }
            Ok(Value::Null)
        }
        "retry" => Ok(null(crate::retry(state()))),
        "refresh_batteries" => Ok(null(crate::refresh_batteries(state()))),
        "get_icue" => block_on(crate::get_icue(app.clone())).map(null),
        "icue_page" => Ok(null(crate::icue_page())),
        "desk_keep" => crate::desk_keep(state(), a["patch"].as_object().cloned().unwrap_or_default()).map(null),
        "desk_arrange" => Ok(null(crate::desk_arrange(app.clone(), on("on")))),
        "dock_reset" => crate::dock_reset(app.clone()).map(null),
        "control_open" => Ok(null(crate::control_open())),
        "notch_open" => Ok(null(crate::notch_open(state(), text("page")))),
        "prayer_try" => Ok(null(crate::prayer_try(state()))),
        // A melody is a moment; a recording is answered when it is over: true if by itself.
        "sound_try" => {
            let (kind, loud) = (text("kind"), Arc::new(AtomicU32::new(a["volume"].as_u64().unwrap_or(0).min(100) as u32)));
            let file = state().settings().notch.word("prayer", "file").to_owned();
            let Some((what, long)) = crate::notch::sound(&kind, &file) else { return Ok(Value::Bool(true)) };
            let (over, wait) = std::sync::mpsc::channel();
            *HEARD.lock().unwrap() = Some(crate::voice::play(what, loud, move |heard| if !matches!(heard, crate::voice::Heard::Began(_)) { drop(over.send(())) }));
            Ok(Value::Bool(!long || wait.recv().is_ok()))
        }
        "sound_stop" => Ok(null(drop(HEARD.lock().unwrap().take()))),
        "choose_sound" => Ok(json!(block_on(crate::choose_sound(app.clone())))),
        "notes_list" => Ok(block_on(crate::notes_list(on("ask")))),
        "dock_choose" => value(serde_json::to_value(block_on(crate::dock_choose(app.clone(), on("folder"))))),
        "dock_item" => value(serde_json::to_value(block_on(crate::dock_item(text("path"))))),
        "dock_icon" => {
            use tauri_plugin_dialog::DialogExt;
            let Some(path) = app.dialog().file().add_filter("", &["ico", "png", "jpg", "jpeg", "bmp", "exe", "dll"]).blocking_pick_file() else { return Ok(Value::Null) };
            let path = path.into_path().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
            let many = [".exe", ".dll"].iter().any(|end| path.to_lowercase().ends_with(end));
            Ok(json!(if many { crate::dock::choose_icon(flixui::host::window() as isize, &path) } else { Some(path) }))
        }
        "check_update" => block_on(crate::check_update(app.clone())).and_then(|v| value(serde_json::to_value(v))),
        "install_update" => block_on(crate::install_update(app.clone())).map(null),
        "project_page" => Ok(null(crate::project_page(&text("what")))),
        "uninstall" => crate::uninstall().map(null),
        "export" => block_on(crate::export(app.clone())).map(Value::Bool),
        "import" => block_on(crate::import(app.clone())).map(Value::Bool),
        "look_save" => block_on(crate::look_save(app.clone())).map(Value::Bool),
        "look_open" => block_on(crate::look_open(app.clone())).map(Value::Bool),
        "stop" => Ok(null(crate::stop(app.clone()))),
        "friend_state" => value(serde_json::to_value(block_on(crate::friend_state(state())).ok().flatten())),
        "friend_do" => {
            let event: mishmish::Event = serde_json::from_value(a["event"].clone()).map_err(|e| e.to_string())?;
            Ok(null(crate::friend_do(state(), event)))
        }
        "friend_wardrobe" => Ok(crate::friend_wardrobe()),
        // The clocks the program draws, each a picture kept for the window: their names, in order.
        "clock_samples" => {
            let all = crate::clocks::samples(&text("ink"), &text("other"), &text("text"));
            let of = format!("clock/{}/{}/{}", text("ink"), text("other"), text("text"));
            let mut names = Vec::new();
            let mut kept = pictures.lock().unwrap();
            kept.retain(|k, _| !k.starts_with("clock/"));
            let mut at = 0;
            while at + 4 <= all.len() {
                let long = u32::from_le_bytes([all[at], all[at + 1], all[at + 2], all[at + 3]]) as usize;
                at += 4;
                let file = all.get(at..at + long).unwrap_or_default();
                at += long;
                let key = format!("{of}/{}", names.len());
                names.push(if file.is_empty() { Value::String(String::new()) } else { Value::String(format!("program:{key}")) });
                if !file.is_empty() {
                    kept.insert(key, file.to_vec());
                }
            }
            Ok(Value::Array(names))
        }
        _ => Err(format!("unknown: {name}")),
    }
}
