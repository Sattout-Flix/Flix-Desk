//! Flix Desk: one program for the look of this Windows. It fits the taskbar,
//! Start, the notifications, Settings and Explorer with the modules in
//! `native`, and has a window and a tray icon to steer them. GPL-3.0-or-later.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod battery;
mod calendar;
mod clocks;
mod control;
mod desk;
mod edit;
mod dock;
mod early;
mod engine;
mod face;
mod flurry;
mod friend;
mod hold;
mod icons;
mod ink;
mod lay;
mod look;
mod looks;
mod native;
use native::show;
mod near;
mod net;
mod notch;
mod notes;
mod numbers;
mod over;
mod paint;
mod pc;
mod plate;
mod prayer;
mod process;
mod recording;
mod settings;
mod setup;
mod sky;
mod surahs;
mod snow;
mod symbols;
mod text;
mod texts;
mod toast;
mod update;
mod voice;
mod wall;

use battery::Battery;
use control::Control;
use desk::Desk;
use edit::Edit;
use dock::Dock;
use engine::{Engine, Part, State};
use friend::Friend;
use notch::Notch;
use pc::Pc;
use serde_json::{json, Value};
use settings::{DockItem, Settings};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use update::Updates;

struct App {
    engine: Engine,
    battery: Battery,
    desk: Desk,
    dock: Dock,
    pc: Pc,
    control: Control,
    notch: Notch,
    friend: Friend,
    updates: Updates,
    settings: Mutex<Settings>,
    /// What was done while things are arranged on the desktop.
    edit: Mutex<Edit>,
}

impl App {
    fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }
}

/// Saves, applies, and brings the tray menu up to date.
fn change(app: &AppHandle, new: Settings) -> Result<(), String> {
    new.save(&setup::dir().join("settings.json"))?;
    let state = app.state::<App>();
    *state.settings.lock().unwrap() = new.clone();
    state.battery.apply(new.clone());
    state.desk.apply(&new);
    state.dock.apply(&new);
    state.control.apply(&new);
    state.notch.apply(&new);
    state.friend.apply(&new);
    state.updates.automatic(new.updates);
    state.engine.apply(new);
    renew_menu(app);
    Ok(())
}

fn renew_menu(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), tray_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn load(app: tauri::State<App>) -> Value {
    json!({
        "settings": app.settings(),
        "defaults": Settings::defaults(),
        "autostart": setup::autostart(),
        "installed": setup::installed(),
        "screens": battery::screens(),
        "kept": app.desk.kept(),
        "version": env!("CARGO_PKG_VERSION"),
        "update": app.updates.found(),
        "updating": app.updates.busy(),
        "updateFailed": app.updates.failed(),
    })
}

fn status(app: tauri::State<App>) -> Value {
    let s = app.engine.status();
    let (battery, devices) = app.battery.status();
    let icue = app.battery.icue();
    let of = |p: Part| s.states.get(&p).copied().unwrap_or(State::Waiting);
    json!({
        "taskbar": of(Part::Taskbar),
        "start": of(Part::Start),
        "notify": of(Part::Notify),
        "settingsApp": of(Part::SettingsApp),
        "explorer": of(if app.settings().explorer.effect == settings::GLASS { Part::Folders } else { Part::Explorer }),
        "volume": of(Part::Volume),
        "logo": of(Part::Logo),
        "battery": battery,
        "desk": if app.desk.shown() { "on" } else { "starting" },
        "dock": app.dock.status(),
        "control": app.control.status(),
        "notch": app.notch.status(),
        "mishmish": app.friend.status(),
        "notchKeys": app.notch.taken(),
        "devices": devices,
        "icue": icue,
        "symbolsError": s.symbols_error,
    })
}

/// How Mishmish is, or nothing while it is away.
async fn friend_state(app: tauri::State<'_, App>) -> Result<Option<mishmish::Status>, ()> {
    Ok(app.friend.state())
}

/// Fed, washed, called: what the person does with it.
fn friend_do(app: tauri::State<App>, event: mishmish::Event) {
    app.friend.event(event);
}

/// One of the clocks that belong to the wallpaper, on the screen of a page.
#[tauri::command]
async fn clock_art(app: AppHandle, window: WebviewWindow, asked: clocks::Asked) -> tauri::ipc::Response {
    let lies = app.state::<App>().desk.lies(window.label());
    tauri::ipc::Response::new(lies.map(|l| clocks::one(&l, &asked)).unwrap_or_default())
}

/// All it can wear.
fn friend_wardrobe() -> Value {
    friend::wardrobe()
}

fn save(app: AppHandle, settings: Value) -> Result<(), String> {
    change(&app, Settings::from_value(settings)?)
}

fn set_autostart(on: bool) -> Result<bool, String> {
    setup::set_autostart(on)?;
    Ok(setup::autostart())
}

fn restart_explorer(app: tauri::State<App>) {
    app.engine.restart_explorer();
}

fn retry(app: tauri::State<App>) {
    app.engine.retry();
}

fn refresh_batteries(app: tauri::State<App>) {
    app.battery.refresh();
}

/// What a page on the desktop starts from.
#[tauri::command]
fn desk_load(app: tauri::State<App>, window: WebviewWindow) -> Value {
    app.desk.load(window.label())
}

/// Gets Corsair's own file, so that iCUE can be asked for the batteries.
async fn get_icue(app: AppHandle) -> Result<(), String> {
    battery::fetch_icue()?;
    app.state::<App>().battery.refresh();
    Ok(())
}

/// Where the file comes from, and under which licence.
fn icue_page() {
    process::open_page("https://github.com/CorsairOfficial/cue-sdk");
}

#[tauri::command]
fn desk_keep(app: tauri::State<App>, patch: serde_json::Map<String, Value>) -> Result<(), String> {
    app.desk.keep(patch)
}

/// The page has drawn itself.
#[tauri::command]
fn desk_ready(app: tauri::State<App>, window: WebviewWindow) {
    app.desk.ready(window.label());
}

/// The panel in it was closed.
#[tauri::command]
fn desk_closed(app: tauri::State<App>) {
    app.desk.close_sheet();
}

/// Without pieces the whole window is there.
#[tauri::command]
fn desk_region(window: WebviewWindow, pieces: Option<Vec<desk::Piece>>) {
    desk::set_region(&window, pieces);
}

/// The pointer is over an icon of the desktop, and not over one of these.
#[tauri::command]
fn desk_through(app: tauri::State<App>, window: WebviewWindow, buttons: Vec<desk::Piece>) {
    app.desk.let_through(&window, buttons);
}

#[tauri::command]
fn desk_arrange(app: AppHandle, on: bool) {
    arrange(&app, on);
}

/// Everything as it was before the arranging, which is over.
#[tauri::command]
fn desk_cancel(app: AppHandle) {
    let state = app.state::<App>();
    let now = state.settings();
    let first = {
        let edit = state.edit.lock().unwrap();
        edit.on().then(|| edit.first(now))
    };
    if let Some(first) = first {
        let _ = change(&app, first);
        arrange(&app, false);
    }
}

fn arrange(app: &AppHandle, on: bool) {
    let state = app.state::<App>();
    let now = state.settings();
    let before = {
        let mut edit = state.edit.lock().unwrap();
        if edit.on() == on {
            return;
        }
        let before = edit.before;
        if on { edit.begin(&now) } else { edit.end() }
        before
    };
    if before {
        state.desk.apply(&now);
        state.dock.apply(&now);
    }
    state.desk.arrange(on);
    state.dock.place(on);
    edited(app);
}

/// The pages and the settings window hear what it is like now.
fn edited(app: &AppHandle) {
    let state = app.state::<App>();
    let _ = app.emit("desk-edit", state.edit.lock().unwrap().state());
    let s = state.settings();
    let _ = app.emit("edited", json!({ "desk": s.desk, "dock": s.dock }));
}

/// One step of the arranging; `what` it is about.
fn step(app: &AppHandle, what: &str, new: Settings) -> Result<(), String> {
    let state = app.state::<App>();
    let now = state.settings();
    state.edit.lock().unwrap().step(what, &now);
    change(app, new)?;
    edited(app);
    Ok(())
}

#[tauri::command]
fn desk_edit(app: AppHandle, what: String, desk: Value, dock: Value) -> Result<(), String> {
    let new = edit::changed(&app.state::<App>().settings(), desk, dock)?;
    step(&app, &what, new)
}

#[tauri::command]
fn desk_undo(app: AppHandle, back: bool) -> Result<(), String> {
    let state = app.state::<App>();
    let mut s = state.settings();
    if state.edit.lock().unwrap().walk(back, &mut s) {
        change(&app, s)?;
        edited(&app);
    }
    Ok(())
}

/// Everything back in its first place.
#[tauri::command]
fn desk_reset(app: AppHandle) -> Result<(), String> {
    let new = edit::reset(&app.state::<App>().settings());
    step(&app, "reset", new)
}

/// Shows how it was before the arranging, and how it is now again.
#[tauri::command]
fn desk_before(app: AppHandle, on: bool) {
    let state = app.state::<App>();
    let now = state.settings();
    let shown = {
        let mut edit = state.edit.lock().unwrap();
        edit.before = on && edit.on();
        if edit.before { edit.first(now) } else { now }
    };
    state.desk.apply(&shown);
    state.dock.apply(&shown);
    edited(&app);
}

/// The dock's own card is open on the desktop.
#[tauri::command]
fn desk_pick(app: tauri::State<App>, on: bool) {
    app.dock.pick(on);
}

/// Everything about one part is in the settings window.
#[tauri::command]
fn desk_more(app: AppHandle, page: String) {
    arrange(&app, false);
    show(&app, &page);
}

/// The dock goes back to its edge, on every screen.
fn dock_reset(app: AppHandle) -> Result<(), String> {
    let mut s = app.state::<App>().settings();
    s.dock.places.clear();
    s.dock.sides.clear();
    let dock = s.dock.clone();
    change(&app, s)?;
    let _ = app.emit("dock", dock);
    Ok(())
}

#[tauri::command]
async fn recite(url: String) -> Result<tauri::ipc::Response, String> {
    desk::recitation(&setup::dir(), &url).map(tauri::ipc::Response::new)
}

/// What was changed in the control center itself.
fn control_set(app: AppHandle, patch: Value) -> Result<(), String> {
    let mut all = serde_json::to_value(app.state::<App>().settings()).map_err(|e| e.to_string())?;
    for name in ["hidden", "color", "tiles"] {
        if let Some(value) = patch.get(name) {
            all["control"][name] = value.clone();
        }
    }
    change(&app, Settings::from_value(all)?)
}

fn control_open() {
    control::open();
}

/// What was changed in Notchi itself.
fn notch_set(app: AppHandle, patch: Value) -> Result<(), String> {
    let mut all = serde_json::to_value(app.state::<App>().settings()).map_err(|e| e.to_string())?;
    settings::merge(&mut all["notch"], patch);
    let new = Settings::from_value(all)?;
    let notch = new.notch.clone();
    change(&app, new)?;
    let _ = app.emit("notch-set", notch);
    Ok(())
}

/// Opens it on one of its pages.
fn notch_open(app: tauri::State<App>, page: String) {
    app.notch.open(&page);
}

/// A sound file of the person's own, chosen in Windows' dialog.
async fn choose_sound(app: AppHandle) -> Option<String> {
    let path = app.dialog().file().add_filter("", &["mp3", "m4a", "ogg", "opus", "wav", "flac", "aac"]).blocking_pick_file()?;
    Some(path.into_path().ok()?.to_string_lossy().into_owned())
}

async fn notes_list(ask: bool) -> Value {
    notes::list(ask)
}

#[tauri::command]
async fn desk_notify(app: AppHandle, title: String, text: String, stay: Option<bool>) {
    tell(&app, title, text, stay.unwrap_or(false));
}

/// A notification of Windows; one for a prayer stays.
fn tell(app: &AppHandle, title: String, text: String, stay: bool) {
    // At the very start not everything is there yet.
    let Some(app) = app.try_state::<App>() else { return battery::notify(&title, &text) };
    let s = app.settings();
    if stay {
        app.friend.event(mishmish::Event::Prayer { name: title.clone() });
    }
    // Notchi plays the sound of a prayer.
    let silent = stay && s.notch.on && s.notch.word("prayer", "sound") != "none" && !s.notch.flag("notice", "calm");
    let close = if s.lang == "en" { "Close" } else { "إغلاق" };
    // On a thread of its own: the ones here belong to someone else.
    std::thread::spawn(move || {
        if toast::show(&toast::Toast { title: &title, text: &text, stay: stay.then_some(close), silent }).is_err() {
            battery::notify(&title, &text);
        }
    });
}

/// Shows and plays what happens at a prayer.
fn prayer_try(app: tauri::State<App>) {
    app.notch.prayer();
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    process::copy(&text)
}

#[tauri::command]
fn open_verse(surah: u32, ayah: u32, english: bool) {
    process::open_page(&format!("https://quran.com/{}{surah}/{ayah}", if english { "" } else { "ar/" }));
}

#[tauri::command]
fn open_hadith(id: u32, english: bool) {
    process::open_page(&format!("https://hadeethenc.com/{}/browse/hadith/{id}", if english { "en" } else { "ar" }));
}

#[tauri::command]
fn open_settings(app: AppHandle, page: Option<String>) {
    show(&app, page.as_deref().unwrap_or("desk"));
}

/// Something for the dock, chosen in Windows' own dialog.
async fn dock_choose(app: AppHandle, folder: bool) -> Option<DockItem> {
    let dialog = app.dialog().file();
    let path = if folder { dialog.blocking_pick_folder() } else { dialog.blocking_pick_file() };
    Some(dock::item(&path?.into_path().ok()?.to_string_lossy()))
}

/// A file that was dropped on the panel.
async fn dock_item(path: String) -> DockItem {
    dock::item(&path)
}

/// Looks for a new version now.
async fn check_update(app: AppHandle) -> Result<Option<update::Version>, String> {
    let new = app.state::<App>().updates.check()?;
    renew_menu(&app);
    Ok(new)
}

/// When it went well, the installer ends this program soon after.
async fn install_update(app: AppHandle) -> Result<(), String> {
    let updates = app.state::<App>().updates.clone();
    updates.install(|percent| drop(app.emit("update-progress", percent)))
}

/// The pages of Flix Desk and of who made it.
fn project_page(what: &str) {
    const SITE: &str = "https://sattout-flix.github.io/Flix-Desk/";
    let page = match what {
        "site" => return process::open_page(SITE),
        "site-en" => return process::open_page(&format!("{SITE}en/")),
        "flix" => "",
        "releases" => "/Flix-Desk/releases",
        "issues" => "/Flix-Desk/issues",
        "license" => "/Flix-Desk/blob/main/LICENSE",
        "credits" => "/Flix-Desk#credits",
        _ => "/Flix-Desk",
    };
    process::open_page(&format!("https://github.com/Sattout-Flix{page}"));
}

/// Its own program does it, and tells this one when to end.
fn uninstall() -> Result<(), String> {
    setup::uninstall()
}

/// Both return false if the person closed the file dialog.
async fn export(app: AppHandle) -> Result<bool, String> {
    let file = app.dialog().file().add_filter("Flix Desk", &["json"]).set_file_name("Flix Desk.json").blocking_save_file();
    let Some(path) = file.and_then(|f| f.into_path().ok()) else { return Ok(false) };
    let settings = app.state::<App>().settings();
    settings.save(&path).map(|_| true)
}

/// The settings file that the person chooses, if they do. Some editors put a
/// mark at the start of the text.
fn pick(app: &AppHandle) -> Result<Option<Value>, String> {
    let file = app.dialog().file().add_filter("Flix Desk", &["json"]).blocking_pick_file();
    let Some(path) = file.and_then(|f| f.into_path().ok()) else { return Ok(None) };
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map(Some).map_err(|e| e.to_string())
}

/// The look alone, to give to someone else.
async fn look_save(app: AppHandle) -> Result<bool, String> {
    let file = app.dialog().file().add_filter("Flix Desk", &["json"]).set_file_name("My look.json").blocking_save_file();
    let Some(path) = file.and_then(|f| f.into_path().ok()) else { return Ok(false) };
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let look = look::save(&app.state::<App>().settings(), &name)?;
    let text = serde_json::to_string_pretty(&look).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map(|_| true).map_err(|e| e.to_string())
}

async fn look_open(app: AppHandle) -> Result<bool, String> {
    let Some(value) = pick(&app)? else { return Ok(false) };
    change(&app, look::wear(&app.state::<App>().settings(), &value)?).map(|_| true)
}

async fn import(app: AppHandle) -> Result<bool, String> {
    let Some(value) = pick(&app)? else { return Ok(false) };
    // As a copy of everything it would take the dock's icons and the city away.
    if look::is_look(&value) {
        return change(&app, look::wear(&app.state::<App>().settings(), &value)?).map(|_| true);
    }
    if !value.is_object() || value.get("taskbar").is_none() {
        return Err("not a Flix Desk file".into());
    }
    let mut new = Settings::from_value(value)?;
    // An older copy knows less of what was visited here.
    new.visited.extend(app.state::<App>().settings().visited);
    new.visited.sort();
    new.visited.dedup();
    change(&app, new).map(|_| true)
}

/// Everything back to Windows' own look, then the end. Asked for again while it
/// is at it, it must not begin once more: Explorer would restart twice.
fn quit(app: &AppHandle) {
    static BEGUN: AtomicBool = AtomicBool::new(false);
    if BEGUN.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        native::close();
        let state = app.state::<App>();
        state.control.stop();
        state.friend.stop();
        let states = state.engine.status().states;
        let explorer = states.get(&Part::Explorer) == Some(&State::On) || states.get(&Part::Folders) == Some(&State::Restart);
        state.engine.stop();
        // Explorer's own module leaves only when Explorer does.
        if explorer {
            engine::restart_explorer();
        }
        engine::wait_for_explorer();
        app.exit(0);
    });
}

fn stop(app: AppHandle) {
    quit(&app);
}

/// Someone has dragged the window to another size: kept for the next time.
/// Nothing else is told, as nothing else depends on it.
fn sized(app: &AppHandle, wide: u32, tall: u32) {
    let state = app.state::<App>();
    let new = {
        let mut settings = state.settings.lock().unwrap();
        (settings.window_wide, settings.window_tall) = (wide, tall);
        settings.clone()
    };
    let _ = new.save(&setup::dir().join("settings.json"));
    let _ = app.emit("window-size", (wide, tall));
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let s = app.state::<App>().settings();
    let ar = s.lang == "ar";
    let t = |a: &'static str, e: &'static str| if ar { a } else { e };
    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(app, "open", t("افتح Flix Desk", "Open Flix Desk"), true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "arrange", t("رتّب سطح المكتب", "Arrange the desktop"), true, None::<&str>)?)?;
    if let Some(new) = app.state::<App>().updates.found() {
        menu.append(&MenuItem::with_id(app, "update", format!("{} {}", t("يوجد تحديث جديد:", "Update available:"), new.version), true, None::<&str>)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    for (id, text, on) in [
        ("taskbar", t("حجم شريط المهام", "Taskbar size"), s.taskbar.on),
        ("glass", t("شفافية شريط المهام", "Taskbar transparency"), s.glass.on),
        ("start", t("قائمة ابدأ", "Start menu"), s.start.on),
        ("notify", t("الإشعارات", "Notifications"), s.notify.on),
        ("settingsApp", t("تطبيق الإعدادات", "Settings app"), s.settings_app.on),
        ("explorer", t("مستكشف الملفات", "File Explorer"), s.explorer.on),
        ("battery", t("البطاريات", "Batteries"), s.battery.on),
        ("desk", t("سطح المكتب", "Desktop"), s.desk.on),
        ("dock", t("شريط الأيقونات", "Dock"), s.dock.on),
        ("control", t("لوحة التحكم", "Control center"), s.control.on),
        ("notch", t("نوتشي", "Notchi"), s.notch.on),
        ("mishmish", &friend::name(&s), s.mishmish.on),
    ] {
        menu.append(&CheckMenuItem::with_id(app, id, text, true, on, None::<&str>)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "restart", t("إعادة تشغيل Explorer", "Restart Explorer"), true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "quit", t("إيقاف وإعادة شكل ويندوز", "Quit and restore Windows' look"), true, None::<&str>)?)?;
    Ok(menu)
}

fn on_menu(app: &AppHandle, id: &str) {
    let mut s = app.state::<App>().settings();
    let on = match id {
        "open" | "update" => return show(app, ""),
        "arrange" => return arrange(app, true),
        "restart" => return app.state::<App>().engine.restart_explorer(),
        "quit" => return quit(app),
        "taskbar" => &mut s.taskbar.on,
        "glass" => &mut s.glass.on,
        "start" => &mut s.start.on,
        "notify" => &mut s.notify.on,
        "settingsApp" => &mut s.settings_app.on,
        "explorer" => &mut s.explorer.on,
        "battery" => &mut s.battery.on,
        "desk" => &mut s.desk.on,
        "dock" => &mut s.dock.on,
        "control" => &mut s.control.on,
        "notch" => &mut s.notch.on,
        "mishmish" => &mut s.mishmish.on,
        _ => return,
    };
    *on = !*on;
    let _ = change(app, s);
}

/// Only the dock, for trying it out next to a Flix Desk that runs.
#[cfg(feature = "alone")]
fn alone() {
    let mut settings = Settings::load(&setup::dir().join("settings.json"));
    let (send, events) = std::sync::mpsc::channel();
    let dock = Dock::start(&settings, move |event| drop(send.send(event)));
    let file = setup::dir().join("settings.json");
    let mut seen = None;
    loop {
        let event = match events.recv_timeout(std::time::Duration::from_millis(250)) {
            Ok(event) => event,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            // The file can be changed by hand while it runs.
            Err(_) => {
                let now = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
                if now != seen {
                    seen = now;
                    settings = Settings::load(&file);
                    dock.apply(&settings);
                }
                continue;
            }
        };
        match event {
            dock::Event::Items(items) => settings.dock.items = items,
            dock::Event::Lock(locked) => settings.dock.locked = locked,
            dock::Event::Place(screen, side, to) => {
                settings.dock.sides.insert(screen.clone(), side);
                settings.dock.places.insert(screen, to);
            }
            dock::Event::Size(size) => settings.dock.size = size,
            dock::Event::Placed | dock::Event::Cancel => dock.place(false),
            dock::Event::Hide => return,
            _ => {}
        }
        let _ = settings.save(&file);
        seen = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        dock.apply(&settings);
    }
}

fn main() {
    #[cfg(feature = "alone")]
    return alone();
    let early = std::env::args().any(|a| a == early::FLAG);
    let tray = early || std::env::args().any(|a| a == "--tray");
    if early && !early::wanted() || !setup::enter(tray) {
        return;
    }
    let dir = setup::dir();
    let _ = std::fs::create_dir_all(&dir);
    let settings = Settings::load(&dir.join("settings.json"));
    let engine = match Engine::start(&dir, settings.clone()) {
        Ok(engine) => engine,
        Err(e) => {
            let _ = std::fs::write(dir.join("error.txt"), e);
            return;
        }
    };
    if tray {
        setup::await_taskbar();
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            desk_load, desk_ready, desk_closed, desk_keep, desk_region, desk_through, desk_arrange, desk_cancel, desk_edit, desk_undo, desk_reset, desk_before, desk_pick, desk_more, desk_notify, recite, copy_text, open_verse, open_hadith, open_settings, clock_art
        ])
        // The cover of the music that plays.
        .register_uri_scheme_protocol("pc", |context, _| {
            let cover = context.app_handle().try_state::<App>().map(|a| a.pc.cover()).unwrap_or_default();
            tauri::http::Response::builder().status(if cover.is_empty() { 404 } else { 200 }).header("access-control-allow-origin", "*").body(cover).unwrap()
        })
        // The wallpaper of a screen, for what is behind the glass on it.
        .register_asynchronous_uri_scheme_protocol("wall", |context, request, responder| {
            let app = context.app_handle().clone();
            std::thread::spawn(move || {
                let label = request.uri().path().trim_start_matches('/').to_owned();
                let file = app.try_state::<App>().and_then(|a| a.desk.wall_file(&label));
                let status = if file.is_some() { 200 } else { 404 };
                // The page of the desktop reads its colors for the glass clock.
                responder.respond(tauri::http::Response::builder().status(status).header("access-control-allow-origin", "*").body(file.unwrap_or_default()).unwrap());
            });
        })
        // The recorded adhkar ("morning-abbad"), piece by piece as the player asks.
        .register_asynchronous_uri_scheme_protocol("sound", |context, request, responder| {
            let app = context.app_handle().clone();
            std::thread::spawn(move || {
                let kind = request.uri().path().trim_start_matches('/').to_owned();
                let range = request.headers().get("range").and_then(|r| r.to_str().ok());
                // The person's own sound for the prayers.
                let own = (kind == "own").then(|| app.try_state::<App>().map(|a| a.settings().notch.word("prayer", "file").to_owned())).flatten();
                let answer = tauri::http::Response::builder().header("content-type", "audio/mpeg").header("accept-ranges", "bytes");
                let sound = match own {
                    Some(file) => recording::own(file.as_ref(), range),
                    None if kind == "falah" => recording::falah(range),
                    None => recording::part(&setup::dir(), &kind, range),
                };
                responder.respond(match sound {
                    Some((bytes, from, size)) => answer.status(206).header("content-range", format!("bytes {from}-{}/{size}", from + bytes.len() as u64 - 1)).body(bytes),
                    None => answer.status(404).body(Vec::new()),
                }.unwrap());
            });
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            let on = handle.clone();
            let battery = Battery::start(settings.clone(), move |event| {
                let app = on.clone();
                // The row's window doesn't wait for what this sets off.
                std::thread::spawn(move || {
                    let mut s = app.state::<App>().settings();
                    match event {
                        battery::Event::Open => return show(&app, "battery"),
                        battery::Event::Moved(screen, x) => s.battery.shift(&screen, x),
                        battery::Event::Hide => s.battery.on = false,
                    }
                    let _ = change(&app, s);
                });
            });
            let desk = Desk::start(&handle, &setup::dir(), &settings);
            let on = handle.clone();
            let dock = Dock::start(&settings, move |event| {
                let mut s = on.state::<App>().settings();
                match event {
                    dock::Event::Open => return show(&on, "dock"),
                    dock::Event::Edit(n) => return show(&on, &format!("dock:{n}")),
                    dock::Event::Items(items) => s.dock.items = items,
                    dock::Event::Lock(locked) => s.dock.locked = locked,
                    dock::Event::Near(screen, side) => {
                        let _ = on.emit("desk-near", json!({ "screen": screen, "side": side }));
                        return;
                    }
                    dock::Event::Pick(screen) => {
                        let _ = on.emit("desk-pick", screen);
                        return;
                    }
                    dock::Event::Place(screen, side, to) => {
                        let _ = on.emit("desk-near", json!({ "screen": screen, "side": "" }));
                        s.dock.sides.insert(screen.clone(), side);
                        s.dock.places.insert(screen, to);
                        return drop(step(&on, "dock.place", s));
                    }
                    dock::Event::Size(size) => {
                        s.dock.size = size;
                        return drop(step(&on, "dock.size", s));
                    }
                    dock::Event::Arrange => return arrange(&on, true),
                    dock::Event::Placed => return arrange(&on, false),
                    dock::Event::Cancel => return desk_cancel(on.clone()),
                    dock::Event::Hide => s.dock.on = false,
                }
                let dock = s.dock.clone();
                let _ = change(&on, s);
                let _ = on.emit("dock", dock);
            });
            let on = handle.clone();
            let updates = Updates::start(&setup::dir(), settings.updates, move |new, tell| {
                renew_menu(&on);
                let _ = on.emit("update", new);
                if tell {
                    let ar = on.state::<App>().settings().lang == "ar";
                    let (title, text) = if ar { ("يوجد تحديث لـ Flix Desk", "افتح البرنامج واضغط حدّث الآن. النسخة") } else { ("Flix Desk has an update", "Open it and press Update now. Version") };
                    battery::notify(title, &format!("{text} {}", new.version));
                }
            });
            let pc = Pc::start(&handle);
            let control = Control::start(&handle, &pc, &settings);
            let notch = Notch::start(&handle, &pc, &desk, &settings);
            let friend = Friend::start(&settings);
            app.manage(App { engine, battery, desk, dock, pc, control, notch, friend, updates, settings: Mutex::new(settings), edit: Mutex::default() });
            TrayIconBuilder::with_id("main")
                .icon(tauri::image::Image::from_bytes(include_bytes!("../icons/icon.ico"))?)
                .tooltip("Flix Desk")
                .menu(&tray_menu(&handle)?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        show(tray.app_handle(), "");
                    }
                })
                .build(app)?;
            let listener = handle.clone();
            setup::listen(move |signal| match signal {
                setup::Signal::Show => show(&listener, ""),
                setup::Signal::Quit => {
                    listener.state::<App>().friend.stop();
                    engine::wait_for_explorer();
                    listener.exit(0);
                }
                setup::Signal::Stop => quit(&listener),
            });
            if !tray {
                show(&handle, "");
            }
            early::keep();
            setup::come_back();
            // An update that got this far, and doesn't end right away, is good.
            if std::env::args().any(|a| a == "--updated") {
                std::thread::spawn(|| {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    setup::ready();
                });
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Flix Desk")
        .run(|_, event| {
            // Closing the window leaves the tray icon and the look.
            if let RunEvent::ExitRequested { api, code: None, .. } = event {
                api.prevent_exit();
            }
        });
}
