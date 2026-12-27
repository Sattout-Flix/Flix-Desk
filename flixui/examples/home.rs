//! The settings window drawn by flixui, on its own: the first page with the
//! settings that are there now, read and not written.
//!   home                         opens the window
//!   home --shot out.png W H S    draws it W × H at scale S into a picture
//!        [--beam P] [--lit X Y]  with the light that far around, the rim lit there
//!   home --help                  tells all it does
use flixui::dom::El;
use flixui::app::Drawn;
use flixui::host::{self, Page};
use flixui::panel::Panel;
use flixui::scene::Scene;
use serde_json::Value;
use skia_safe::{images, AlphaType, ColorType, Data, EncodedImageFormat, ImageInfo};
use std::path::PathBuf;
use std::rc::Rc;

/// Pixels that differ by more than 2, and how many of them have six or more of
/// the eight about them so: along the edge of a shape some differ where Skia
/// smooths it a little otherwise, as where the shape lies elsewhere; a part
/// that was not painted again differs all over.
fn differing(a: &[u8], b: &[u8], w: i32) -> (usize, usize) {
    let h = (a.len() / 4) as i32 / w;
    let bad: Vec<bool> = a.chunks(4).zip(b.chunks(4)).map(|(x, y)| x.iter().zip(y).any(|(p, q)| p.abs_diff(*q) > 2)).collect();
    let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && bad[(y * w + x) as usize];
    let mut together = 0;
    for y in 0..h {
        for x in 0..w {
            if at(x, y) && (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&(dx, dy)| (dx, dy) != (0, 0) && at(x + dx, y + dy)).count() >= 6 {
                together += 1;
            }
        }
    }
    // Where they are, when asked: the box around them.
    if std::env::var_os("FLIXUI_WHERE").is_some() {
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1, -1);
        for y in 0..h {
            for x in 0..w {
                if at(x, y) {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                }
            }
        }
        if x1 >= 0 {
            println!("  differ within x {x0}..{x1}, y {y0}..{y1}");
        }
    }
    (bad.iter().filter(|b| **b).count(), together)
}

fn ui() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui")
}

/// Mishmish in a look, as big as asked, standing or falling: what friend_pictures gives.
fn friend_picture(asked: &Value) -> Option<Vec<u8>> {
    let look: mishmish::Look = serde_json::from_value(asked["look"].clone()).ok()?;
    let (w, h) = (asked["width"].as_u64()? as u32, asked["height"].as_u64()? as u32);
    let draw = if asked["falling"].as_bool() == Some(true) { mishmish::portrait_falling } else { mishmish::portrait };
    draw(&look, w.clamp(32, 1200), h.clamp(32, 1200)).ok()?.png().ok()
}

/// All Mishmish can wear, each kind with its usual colors, and whole outfits: what friend_wardrobe gives.
fn wardrobe() -> Value {
    use mishmish::clothes::Outfit;
    let outfits: Vec<Value> = Outfit::ALL.iter().map(|o| serde_json::json!({ "key": serde_json::json!(o).as_str().unwrap_or_default(), "names": o.names(), "clothes": o.clothes() })).collect();
    serde_json::json!({ "pieces": mishmish::clothes::wardrobe(), "outfits": outfits })
}

const USAGE: &str = "home [--page PAGE]                opens the window on a page (home, desk, dock, notch, ...)
home --open N                     opens and closes the window N times, and tells what stays
home --shot OUT.png W H S         a picture of a page, W x H pixels at scale S (1 = 100 %)
     [--do STEPS]                 after these steps: move:X,Y press release wheel:N key:CODE shift:CODE wait:MS focus
     [--beam P] [--lit X Y] [--dump NAME] [--rects OUT] [--moves] [--profile]
home --CHECK W H S                does what a person does, and tells what it finds, as: home --hovers 1220 840 1
     any page:  hovers keeptest layertest herotest newstest asktest filestest
     its own:   dragtest (dock)  keytest (notch)  citytest droppertest pickertest (desk)
                typetest slide (taskbar)  popuptest (dock); --page for another
     to look:   scrolltime; bench needs W H S N
     the settings are those of FLIX_SETTINGS (a file), else of the installed program; only read";

/// Tells what is wrong, and ends.
fn stop(why: &str) -> ! {
    eprintln!("{why}\n\n{USAGE}");
    std::process::exit(2)
}

/// The window opened and closed `n` times, each on a thread of its own as the program opens
/// it, and what stays of it each time.
fn open_often(n: usize) {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    #[link(name = "user32")]
    extern "system" {
        fn GetGuiResources(process: *mut std::ffi::c_void, what: u32) -> u32;
    }
    let settings = settings();
    let sources = || std::fs::read_dir(ui()).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|f| f.ends_with(".js"));
    for turn in 1..=n {
        let all = serde_json::json!({ "settings": settings, "defaults": {}, "version": "0" });
        let program = flixui::app::Program {
            read: std::sync::Arc::new(|path: &str| std::fs::read(ui().join(path)).ok()),
            scripts: sources().chain(["desk/looks.js", "desk/prayer.js", "control/icons.js"].map(String::from)).collect(),
            ask: std::sync::Arc::new(move |name: &str, _: Value, reply: flixui::app::Reply| reply(match name {
                "load" => Ok(all.clone()),
                "friend_wardrobe" => Ok(wardrobe()),
                "save" => Err("not here".into()),
                _ => Ok(Value::Null),
            })),
            friend: std::sync::Arc::new(|looks: &[Value], _, _, _| looks.iter().map(|_| Vec::new()).collect()),
            dock: std::sync::Arc::new(|_: &Value| None),
            pictures: Default::default(),
            page: ["", "desk", "notch", "dock"][turn % 4].into(),
        };
        let window = std::thread::spawn(move || flixui::app::open(program, Default::default()));
        let since = std::time::Instant::now();
        while host::window().is_null() && !window.is_finished() && since.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let shown = since.elapsed();
        std::thread::sleep(std::time::Duration::from_millis(700));
        unsafe { PostMessageW(host::window(), WM_CLOSE, 0, 0) };
        let opened = window.join().is_ok_and(|o| o);
        let (mut handles, process) = (0, unsafe { GetCurrentProcess() });
        unsafe { GetProcessHandleCount(process, &mut handles) };
        println!("{turn:3}: opened {opened} in {} ms; {handles} handles, {} GDI, {} USER", shown.as_millis(), unsafe { GetGuiResources(process, 0) }, unsafe { GetGuiResources(process, 1) });
    }
    // Long enough to be measured from outside.
    std::thread::sleep(std::time::Duration::from_secs(std::env::var("FLIXUI_STAY").ok().and_then(|s| s.parse().ok()).unwrap_or(0)));
}

/// The program's settings, or a copy kept to compare with (FLIX_SETTINGS); only read.
fn settings() -> Value {
    let file = std::env::var("FLIX_SETTINGS").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("GlassBar\\settings.json"));
    match std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string())) {
        Ok(settings) => settings,
        Err(e) => stop(&format!("settings: {}: {e}", file.display())),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| matches!(a.as_str(), "--help" | "-h" | "/?")) {
        println!("{USAGE}");
        return;
    }
    let arg = |name: &str, n: usize| {
        let i = args.iter().position(|a| a == name)?;
        let given: Vec<String> = args[i + 1..].iter().take(n).cloned().collect();
        // Sizes, last: a mistake in them is told, not a panic later.
        let sizes = match (name, n) {
            ("--shot", _) => given.get(1..).unwrap_or_default(),
            (_, 3 | 4) => &given[..],
            _ => &[],
        };
        if given.len() < n || sizes.iter().any(|v| !v.parse::<f32>().is_ok_and(|v| v > 0.0)) {
            stop(&format!("{name} needs {n} values{}", if sizes.is_empty() { "" } else { ", its sizes as numbers: 1220 840 1" }));
        }
        Some(given)
    };
    if let Some(n) = arg("--open", 1) {
        return open_often(n[0].parse().unwrap_or(1));
    }
    // A check of one kind of thing is on a page that has it, unless it is told another.
    let needs = [("--dragtest", "dock", ""), ("--keytest", "notch", "keys"), ("--citytest", "desk", "prayers"), ("--droppertest", "desk", "clock"), ("--pickertest", "desk", "clock"), ("--typetest", "taskbar", ""), ("--slide", "taskbar", ""), ("--popuptest", "dock", "")];
    let needed = needs.iter().find(|n| args.iter().any(|a| a == n.0)).filter(|_| arg("--page", 1).is_none());

    let sheet = ["desk/looks.css", "eyes.css", "style.css", "panel-start.css"].iter().map(|f| std::fs::read_to_string(ui().join(f)).unwrap_or_default()).collect::<Vec<_>>().join("\n")
        // Rules to try, laid over the page's own (FLIX_CSS).
        + "\n" + &std::env::var("FLIX_CSS").unwrap_or_default();
    let fonts: [(&str, &[u8]); 5] = [
        // The verses' letters, made a TrueType file from the page's desk/fonts/AmiriQuran.woff2, which Skia does not read.
        ("Amiri Quran", include_bytes!("../assets/AmiriQuran.ttf")),
        ("Archivo", include_bytes!("../../ui/fonts/Regular.ttf")),
        ("Archivo", include_bytes!("../../ui/fonts/SemiBold.ttf")),
        ("Archivo", include_bytes!("../../ui/fonts/Bold.ttf")),
        ("ArchivoBlack", include_bytes!("../../ui/fonts/ItalicBlack.ttf")),
    ];
    let settings = settings();
    let version = std::fs::read_to_string(ui().join("../Cargo.toml")).ok().and_then(|c| c.lines().find(|l| l.starts_with("version")).map(|l| l.split('"').nth(1).unwrap_or("").to_string())).unwrap_or_default();

    // Mishmish's pictures: drawn on the side while the window is open, at once for a picture to compare.
    let drawn = std::sync::Arc::new(std::sync::Mutex::new(Drawn::default()));
    // FLIXUI_ASYNC=1 draws them on the side in a picture too, as the window does: built, waited for, built again.
    let at_once = std::env::var_os("FLIXUI_ASYNC").is_none() && args.iter().any(|a| a == "--shot" || a == "--hovers" || a == "--keeptest" || a == "--slide" || a == "--popuptest" || a == "--pickertest" || a == "--typetest" || a == "--citytest" || a == "--keytest" || a == "--dragtest" || a == "--droppertest" || a == "--asktest" || a == "--newstest" || a == "--filestest" || a == "--layertest" || a == "--herotest");
    let waiting = drawn.clone();
    let drawn_load = drawn.clone();
    let load = move |src: &str| -> Option<Vec<u8>> {
        match src {
            "flix.png" => Some(include_bytes!("../assets/flix.png").to_vec()),
            // The dock's pictures, by what they are drawn from; none to compare with the browser's, which has none (FLIXUI_BLANK_DOCK).
            _ if src.starts_with("dock:") => if std::env::var_os("FLIXUI_BLANK_DOCK").is_some() { None } else { flixui::app::dock_icon(&serde_json::from_str(&src[5..]).ok()?) },
            // Mishmish as the program draws it; none to compare with the browser's (FLIXUI_BLANK_FRIEND).
            _ if src.starts_with("friend:") => {
                if std::env::var_os("FLIXUI_BLANK_FRIEND").is_some() {
                    return None;
                }
                let kept = drawn_load.lock().unwrap().ready.get(src).cloned();
                let png = kept.or_else(|| friend_picture(&serde_json::from_str(&src[7..]).ok()?));
                // Kept with what was asked, for the browser to show the same ones (FLIXUI_FRIEND_KEEP, a folder).
                if let (Some(dir), Some(png)) = (std::env::var_os("FLIXUI_FRIEND_KEEP").map(PathBuf::from), &png) {
                    use std::hash::{Hash, Hasher};
                    let mut key = std::collections::hash_map::DefaultHasher::new();
                    src.hash(&mut key);
                    let name = dir.join(format!("{:016x}", key.finish()));
                    let _ = std::fs::write(name.with_extension("json"), &src[7..]);
                    let _ = std::fs::write(name.with_extension("png"), png);
                }
                png
            }
            _ => std::fs::read(ui().join(src)).ok(),
        }
    };
    let mut scene = Scene::new(&sheet, &fonts, load);

    let mut panel = Panel::new(settings.clone(), version);
    panel.read = Rc::new(|path: &str| std::fs::read_to_string(ui().join(path)).ok());
    // What the desktop keeps, to show the list of verses with a heart (FLIXUI_KEPT, as JSON).
    if let Some(k) = std::env::var("FLIXUI_KEPT").ok().and_then(|k| serde_json::from_str(&k).ok()) {
        panel.state.borrow_mut().kept = k;
    }
    if !at_once && std::env::var_os("FLIXUI_BLANK_FRIEND").is_none() {
        // As the program draws them: a PNG for each look.
        let friend: flixui::app::Friend = std::sync::Arc::new(|looks: &[Value], w: u32, h: u32, falling: bool| {
            let looks: Vec<mishmish::Look> = looks.iter().filter_map(|l| serde_json::from_value(l.clone()).ok()).collect();
            let draw = if falling { mishmish::portraits_falling } else { mishmish::portraits };
            draw(&looks, w, h).unwrap_or_default().iter().map(|p| p.png().unwrap_or_default()).collect()
        });
        let ask = flixui::app::drawer(drawn.clone(), friend);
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
    }
    panel.close = Rc::new(host::close);
    panel.minimize = Rc::new(host::minimize);
    {
        // The words and icons as the page's files have them, and the settings the program comes with.
        // With the looks and the prayers of the desktop: its reciters, voices, cities and ways of reckoning.
        let files: Vec<String> = std::fs::read_dir(ui()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "js")).chain(["desk/looks.js", "desk/prayer.js", "control/icons.js"].map(|f| ui().join(f))).filter_map(|p| std::fs::read_to_string(p).ok()).collect();
        let sources: Vec<&str> = files.iter().map(String::as_str).collect();
        let mut s = panel.state.borrow_mut();
        s.words = Rc::new(flixui::words::Words::from_js(&sources));
        flixui::panel::set_icons(flixui::words::icons_from_js(&sources));
        // As the program tells it: installed, not started with Windows.
        s.installed = true;
        s.defaults = std::fs::read_to_string(ui().join("../defaults.json")).ok().and_then(|d| serde_json::from_str(&d).ok()).unwrap_or(Value::Null);
        if let Some(p) = arg("--page", 1) {
            s.page = p[0].clone();
        }
        if let Some((_, page, part)) = needed {
            s.page = page.to_string();
            match *page {
                "desk" => s.desk_item = part.to_string(),
                "notch" => s.notch_tab = part.to_string(),
                _ => {}
            }
        }
        // What opens under its line, open (FLIXUI_DETAILS, keys by commas, as adv.start).
        if let Ok(k) = std::env::var("FLIXUI_DETAILS") {
            s.open.extend(k.split(',').map(String::from));
        }
        // Which piece of the desktop is shown (FLIXUI_DESK), as a click on its card does.
        if let Ok(k) = std::env::var("FLIXUI_DESK") {
            s.desk_item = k;
        }
        // The screens, as `load` tells them (FLIXUI_SCREENS, as JSON).
        if let Some(Value::Array(all)) = std::env::var("FLIXUI_SCREENS").ok().and_then(|k| serde_json::from_str(&k).ok()) {
            s.screens = all.iter().map(|x| flixui::panel::Screen { name: x["name"].as_str().unwrap_or("").into(), primary: x["primary"].as_bool().unwrap_or(false), width: x["width"].as_i64().unwrap_or(0), height: x["height"].as_i64().unwrap_or(0) }).collect();
        }
        // Which icon of the dock is open (FLIXUI_DOCK), as a click on it does.
        if let Some(i) = std::env::var("FLIXUI_DOCK").ok().and_then(|v| v.parse().ok()) {
            s.dock_item = i;
        }
        // Which tab of the notch page is open (FLIXUI_NOTCH), as a click on it does.
        if let Ok(k) = std::env::var("FLIXUI_NOTCH") {
            s.notch_tab = k;
        }
        // Which tab of Mishmish's page is open (FLIXUI_FRIEND), and what it can wear.
        if let Ok(k) = std::env::var("FLIXUI_FRIEND") {
            s.friend_tab = k;
        }
        s.wardrobe = wardrobe();
        // More screens than one (FLIXUI_SCREENS, how many), for the rows that choose among them.
        if let Some(screens) = std::env::var("FLIXUI_SCREENS").ok().and_then(|n| n.parse::<usize>().ok()) {
            s.screens = (1..=screens).map(|n| flixui::panel::Screen { name: format!(r"\\.\DISPLAY{n}"), primary: n == 1, width: 2560, height: 1440 }).collect();
        }
        // How Mishmish is, as friend_state tells it (FLIXUI_FRIEND_NOW, as JSON).
        if let Some(now) = std::env::var("FLIXUI_FRIEND_NOW").ok().and_then(|k| serde_json::from_str(&k).ok()) {
            s.friend_now = now;
        }
        // A word at the foot of the window, by its key (FLIXUI_TOAST; FLIXUI_TOAST_BAD=1 for one that went wrong).
        if let Ok(k) = std::env::var("FLIXUI_TOAST") {
            s.toast = (s.t(&k), std::env::var_os("FLIXUI_TOAST_BAD").is_some(), true, None);
        }
        if let Some(out) = arg("--wardrobe", 1) {
            std::fs::write(&out[0], serde_json::to_string(&s.wardrobe).unwrap_or_default()).expect("write");
            return;
        }
    }
    {
        // How each part does: what the program's status said when the picture to compare with was taken.
        let mut s = panel.state.borrow_mut();
        for part in ["taskbar", "glass", "start", "settingsApp", "explorer", "battery", "desk", "dock", "control", "notch", "mishmish"] {
            s.states.insert(part.into(), "on".into());
        }
        s.states.insert("notify".into(), "starting".into());
        if let Some(b) = arg("--beam", 1) {
            s.beam = b[0].parse().unwrap_or(0.0);
        }
        if let Some(l) = arg("--lit", 2) {
            s.lit = Some((l[0].parse().unwrap_or(0.0), l[1].parse().unwrap_or(0.0)));
        }
    }
    // What load gives and how each part does, as the program tells them (FLIXUI_LOAD, FLIXUI_STATUS: files of JSON).
    let told = |name: &str| std::env::var(name).ok().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok());
    if let Some(more) = told("FLIXUI_LOAD") {
        let mut all = {
            let s = panel.state.borrow();
            serde_json::json!({ "settings": s.settings, "defaults": s.defaults, "autostart": s.autostart, "installed": s.installed, "version": s.version })
        };
        for (k, v) in more.as_object().into_iter().flatten() {
            all[k] = v.clone();
        }
        panel.loaded(&all);
    }
    if let Some(now) = told("FLIXUI_STATUS") {
        panel.status(&now);
    }
    // What is new, open over the window (FLIXUI_NEWS: "asked" as About asks it, else as after an update).
    if let Ok(how) = std::env::var("FLIXUI_NEWS") {
        let v = panel.state.borrow().version.clone();
        panel.state.borrow_mut().up.mine = v;
        panel.news(how == "asked");
    }

    if let Some(k) = arg("--hovers", 3) {
        // The pointer over the side, the cards and the switches, then a switch
        // turned: each step styled only where it changed, which must be as the
        // page styled anew, and painted only there, which must look the same.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        scene.take_damage();
        let mut screen = Vec::new();
        host::screen_pixels(&mut surface, &mut screen);
        let center = |class: &str, nth: usize| -> Option<(f32, f32)> {
            let mut found = scene.boxes.items.iter().filter(|i| !i.anonymous && scene.tree.nodes[i.node].el.classes.iter().any(|c| c == class));
            found.nth(nth).map(|i| (i.rect.center_x(), i.rect.center_y()))
        };
        let mut points: Vec<(String, (f32, f32))> = Vec::new();
        for n in 0..5 {
            if let Some(p) = center("nav", n) { points.push((format!("nav {n}"), p)); }
        }
        for n in 0..4 {
            if let Some(p) = center("mod", n) { points.push((format!("card {n}"), p)); }
            if let Some(p) = center("switch", n) { points.push((format!("switch {n}"), p)); }
        }
        for n in 0..3 {
            if let Some(p) = center("stat", n) { points.push((format!("stat {n}"), p)); }
        }
        let click = center("switch", 1);
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        let mut step = |name: &str, scene: &mut Scene, f: &dyn Fn(&mut Scene)| {
            let t = std::time::Instant::now();
            f(scene);
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let styled = ms(t);
            let damage = scene.take_damage();
            let t = std::time::Instant::now();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut screen, w, h, part));
            let painted = ms(t);
            // What fades, frame by frame till it rests.
            let (mut frames, mut work) = (0, 0.0);
            while scene.moving() {
                std::thread::sleep(std::time::Duration::from_millis(16));
                let t = std::time::Instant::now();
                scene.tick();
                let damage = scene.take_damage();
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut screen, w, h, part));
                work += ms(t);
                frames += 1;
            }
            println!("{name:10} styled {styled:6.2} ms, painted {painted:6.2} ms, {} rects; then {frames} frames, {:.2} ms each", damage.len(), if frames > 0 { work / frames as f64 } else { 0.0 });
        };
        for (name, (x, y)) in &points {
            let (x, y) = (*x, *y);
            step(name, &mut scene, &move |s: &mut Scene| { s.moved(x, y); });
        }
        if let Some((x, y)) = click {
            step("press", &mut scene, &move |s: &mut Scene| { s.pressed(x, y); });
            step("release", &mut scene, &move |s: &mut Scene| { s.released(x, y); });
        }
        step("leave", &mut scene, &|s: &mut Scene| { s.left(); });
        // Styled anew from the start: every style the same?
        let styles: Vec<flixui::style::Style> = scene.tree.nodes.iter().map(|n| n.style.clone()).collect();
        scene.rebuild();
        scene.take_damage();
        let differ_styles: Vec<usize> = scene.tree.nodes.iter().enumerate().filter(|(i, n)| styles.get(*i) != Some(&n.style)).map(|(i, _)| i).collect();
        println!("styled anew: {} of {} elements styled otherwise", differ_styles.len(), styles.len());
        for &i in differ_styles.iter().take(6) {
            let e = &scene.tree.nodes[i].el;
            println!("  {}{}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>());
        }
        let mut whole = scene.canvas(w, h).expect("surface");
        whole.canvas().clear(ground);
        scene.set_keeping(false);
        scene.paint(whole.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut whole, &mut px);
        let (all, together) = differing(&screen, &px, w);
        println!("painted in steps vs all again: {all} pixels differ by more than 2 ({together} of them together)");
        // Both pictures, to look at, when asked.
        if let Some(dir) = std::env::var_os("FLIXUI_SAVE") {
            for (name, bytes) in [("steps.png", &screen), ("whole.png", &px)] {
                let shown = images::raster_from_data(&ImageInfo::new((w, h), ColorType::BGRA8888, AlphaType::Premul, None), Data::new_copy(bytes), (w * 4) as usize).expect("picture");
                std::fs::write(PathBuf::from(&dir).join(name), shown.encode(None, EncodedImageFormat::PNG, None).expect("png").as_bytes()).expect("write");
            }
        }
        return;
    }

    if let Some(k) = arg("--slide", 3) {
        // The first slider of the page pressed, dragged along, past both ends, and let go:
        // each value as the browser would take it, styled and painted only where it changed,
        // which must be as the page styled and painted anew.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        // Scrolled down first (FLIX_SCROLL), for a slider low on the page.
        if let Some(down) = std::env::var("FLIX_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
            scene.wheel(w as f32 * 0.4, h as f32 * 0.5, down * scale);
            scene.take_damage();
        }
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        scene.take_damage();
        let mut screen = Vec::new();
        host::screen_pixels(&mut surface, &mut screen);
        let pseudo = |scene: &Scene, name: &str| scene.tree.nodes.iter().position(|n| n.el.get("pseudo") == Some(name)).and_then(|n| scene.boxes.of.get(&n).map(|&i| scene.on_screen(i)));
        let Some(track) = pseudo(&scene, "-webkit-slider-runnable-track") else { println!("no slider on this page"); return; };
        let thumb = pseudo(&scene, "-webkit-slider-thumb").map_or(0.0, |r| r.width());
        let shown = |scene: &Scene| -> String {
            // The number beside the slider: the field of a number, not of words.
            let n = scene.tree.nodes.iter().position(|n| n.el.get("pseudo") == Some("-internal-inner-editor") && n.parent.is_some_and(|p| scene.tree.nodes[p].el.get("type") == Some("number"))).unwrap();
            scene.tree.nodes[n].kids.iter().filter_map(|&k| scene.tree.nodes[k].el.text.clone()).collect()
        };
        let (min, max) = scene.tree.nodes.iter().find_map(|n| n.el.range).unwrap();
        let raw = |x: f32| -> f64 { min + ((x - track.left - thumb / 2.0) / (track.width() - thumb)).clamp(0.0, 1.0) as f64 * (max - min) };
        let expect = |x: f32| -> f64 { raw(x).round() };
        let y = track.center_y();
        println!("track {:.1}..{:.1} at y {:.1}, thumb {thumb:.1}, {min}..{max}, now {}", track.left, track.right, track.center_y(), shown(&scene));
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        let mut bad = 0;
        let mut steps: Vec<(&str, f32)> = vec![("hover", 0.3), ("press", 0.75), ("move", 0.1), ("move", -0.3), ("move", 1.4), ("move", 0.5)];
        // A long drag, as a hand makes one: back and forth along the track, a step each frame.
        if let Ok(n) = std::env::var("FLIXUI_DRAG").map(|v| v.parse::<usize>().unwrap_or(24)) {
            steps.extend((0..n).map(|i| ("move", 0.5 + 0.4 * ((i as f32) * 0.37).sin())));
        }
        steps.push(("release", steps.last().unwrap().1));
        let mut sums = (0.0, 0.0, 0usize);
        let count = steps.len();
        for (step_no, (what, along)) in steps.into_iter().enumerate() {
            let x = track.left + along * track.width();
            let t = std::time::Instant::now();
            match what {
                "press" => { scene.pressed(x, y); }
                "move" | "hover" => { scene.moved(x, y); }
                _ => { scene.released(x, y); }
            }
            let event = ms(t);
            let (mut built, mut set) = (0.0, 0.0);
            if panel.dirty.take() {
                let t = std::time::Instant::now();
                let root = panel.render();
                built = ms(t);
                let t = std::time::Instant::now();
                scene.set(root);
                set = ms(t);
            }
            let styled = ms(t);
            let damage = scene.take_damage();
            let area: f32 = damage.iter().map(|r| r.width() * r.height()).sum();
            print!("  [event {event:.2}, built {built:.2}, set {set:.2}; {} rects, {:.0} kpx {:?}] ", damage.len(), area / 1e3, damage.iter().map(|r| (r.left as i32, r.top as i32, r.right as i32, r.bottom as i32)).collect::<Vec<_>>());
            let profiling = std::env::var_os("FLIXUI_ITEMS").is_some();
            if profiling {
                flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
            }
            let t = std::time::Instant::now();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut screen, w, h, part));
            if profiling {
                let all = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
                // Each by itself: less what is painted in it.
                let mut sum: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
                for &(ms, i) in &all { *sum.entry(i).or_default() += ms; }
                let mut took: Vec<(f64, usize)> = sum.iter().map(|(&i, &ms)| {
                    let kids: f64 = scene.boxes.items[i].kids.iter().filter_map(|k| sum.get(k)).sum();
                    (ms - kids, i)
                }).collect();
                took.sort_by(|a, b| b.0.total_cmp(&a.0));
                let names: Vec<String> = took.iter().take(5).map(|&(ms, i)| {
                    let e = &scene.tree.nodes[scene.boxes.items[i].node].el;
                    format!("{}{} {ms:.2}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>())
                }).collect();
                print!("\n    most: {} ", names.join(", "));
            }
            while scene.moving() {
                scene.tick();
                let damage = scene.take_damage();
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut screen, w, h, part));
            }
            let painted = ms(t);
            let now = shown(&scene);
            let want = if what == "hover" { now.clone() } else { flixui::controls::fmt(expect(x)) };
            // Just at a half the sums may go either way.
            let near_half = (raw(x).fract() - 0.5).abs() < 1e-3;
            if now != want && !near_half { bad += 1; }
            println!("{what:8} at {along:5.2}: shows {now:>3} (want {want:>3}), styled {styled:6.2} ms, painted {painted:6.2} ms");
            // The last moves, once what stays is kept.
            if what == "move" && step_no + 17 >= count {
                sums = (sums.0 + styled, sums.1 + painted, sums.2 + 1);
            }
        }
        if sums.2 > 0 {
            println!("last {} moves: styled {:.2} ms, painted {:.2} ms each", sums.2, sums.0 / sums.2 as f64, sums.1 / sums.2 as f64);
        }
        let styles: Vec<flixui::style::Style> = scene.tree.nodes.iter().map(|n| n.style.clone()).collect();
        let places: Vec<(usize, skia_safe::Rect, skia_safe::Rect)> = scene.boxes.items.iter().map(|i| (i.node, i.exact, i.rect)).collect();
        scene.rebuild();
        scene.take_damage();
        let differ_styles = scene.tree.nodes.iter().enumerate().filter(|(i, n)| styles.get(*i) != Some(&n.style)).count();
        // Laid out in parts while it moved, and all anew: every box in the same place?
        let anew: Vec<(usize, skia_safe::Rect, skia_safe::Rect)> = scene.boxes.items.iter().map(|i| (i.node, i.exact, i.rect)).collect();
        let off = places.iter().zip(&anew).filter(|(a, b)| a.0 != b.0 || a.2 != b.2 || (a.1.left - b.1.left).abs() > 1e-3 || (a.1.top - b.1.top).abs() > 1e-3 || (a.1.width() - b.1.width()).abs() > 1e-3 || (a.1.height() - b.1.height()).abs() > 1e-3).count();
        println!("laid out anew: {} of {} boxes ({} before) elsewhere", off, anew.len(), places.len());
        let mut whole = scene.canvas(w, h).expect("surface");
        whole.canvas().clear(ground);
        scene.set_keeping(false);
        scene.paint(whole.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut whole, &mut px);
        let (all, together) = differing(&screen, &px, w);
        println!("{bad} values wrong; styled anew: {differ_styles} elements otherwise; painted in steps vs all again: {all} pixels differ ({together} together)");
        return;
    }

    if let Some(k) = arg("--dragtest", 3) {
        // The dock's icons dragged as a person drags them: a little, then over another; away;
        // back and let go; one dragged off; one given up with Escape; one clicked.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        scene.take_damage();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut surface, &mut px);
        let save_in = std::env::var("FLIXUI_SAVE").ok();
        let icons = |scene: &Scene| -> Vec<usize> { scene.tree.nodes.iter().enumerate().filter(|(k, n)| n.el.classes.iter().any(|c| c == "dock-icon") && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect() };
        let names = |scene: &Scene| -> String { icons(scene).iter().map(|&n| { let e = &scene.tree.nodes[n].el; let t = e.get("title").unwrap_or("").chars().take(6).collect::<String>(); format!("{}{t}", if e.classes.iter().any(|c| c == "held") { "^" } else { "" }) }).collect::<Vec<_>>().join("|") };
        let kept = |panel: &Panel| -> String { panel.state.borrow().settings["dock"]["items"].as_array().map(|a| a.iter().map(|i| i["name"].as_str().unwrap_or("-").chars().take(6).collect::<String>()).collect::<Vec<_>>().join("|")).unwrap_or_default() };
        let mut check = |scene: &mut Scene, panel: &Panel, name: &str, save: Option<&str>| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let damage = scene.take_damage();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            let mut fresh_s = scene.canvas(w, h).expect("surface");
            fresh_s.canvas().clear(ground);
            scene.paint(fresh_s.canvas());
            let mut fresh = Vec::new();
            host::screen_pixels(&mut fresh_s, &mut fresh);
            let bad = px.chunks(4).zip(fresh.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            let hand = scene.tree.nodes.iter().find(|n| n.el.classes.iter().any(|c| c == "dock-hand")).map(|n| if n.el.classes.iter().any(|c| c == "off") { "hand off" } else { "hand" }).unwrap_or("-");
            if let Some(n) = scene.tree.nodes.iter().position(|n| n.el.classes.iter().any(|c| c == "dock-hand")) {
                println!("    hand box {:?}", scene.boxes.of.get(&n).map(|&i| scene.on_screen(i)));
            }
            println!("{name:<30} {hand:<8} {bad} px differ\n    shown {}\n    kept  {}  open {}", names(scene), kept(panel), panel.state.borrow().dock_item);
            let slid: Vec<String> = icons(scene).iter().enumerate().filter_map(|(k, &n)| match scene.tree.nodes[n].style.translate {
                Some((flixui::values::Length::Px(x), flixui::values::Length::Px(y))) if x != 0.0 || y != 0.0 => Some(format!("{k}:({x:.1},{y:.1})")),
                _ => None,
            }).collect();
            if !slid.is_empty() || scene.moving() {
                println!("    sliding {} moving {}", slid.join(" "), scene.moving());
            }
            if let (Some(dir), Some(file)) = (&save_in, save) {
                let shown = images::raster_from_data(&ImageInfo::new((w, h), ColorType::BGRA8888, AlphaType::Premul, None), Data::new_copy(&fresh), (w * 4) as usize).expect("picture");
                std::fs::write(PathBuf::from(dir).join(file), shown.encode(None, EncodedImageFormat::PNG, None).expect("png").as_bytes()).expect("write");
            }
        };
        let mid = |scene: &Scene, i: usize| { let r = scene.on_screen(scene.boxes.of[icons(scene).get(i).unwrap_or_else(|| stop("the page has not that many dock icons: --page dock, with icons in the settings"))]); (r.center_x(), r.center_y()) };
        check(&mut scene, &panel, "as it is", None);
        let a = mid(&scene, 0);
        scene.pressed(a.0, a.1);
        scene.moved(a.0 + 3.0, a.1);
        check(&mut scene, &panel, "pressed on 0, moved 3 px", None);
        let b = mid(&scene, 2);
        let t = scene.time();
        scene.hold_time(Some(t));
        scene.moved(b.0 + 4.0, b.1);
        check(&mut scene, &panel, "over 2", Some("drag-over.png"));
        // The others slide 150 ms, easing out: ease-out at a third of the time is 0.48 there.
        scene.hold_time(Some(t + 50.0));
        scene.tick();
        check(&mut scene, &panel, "50 ms later", Some("drag-slide.png"));
        scene.hold_time(Some(t + 170.0));
        scene.tick();
        check(&mut scene, &panel, "170 ms later: there", None);
        scene.hold_time(None);
        scene.moved(b.0, b.1 + 300.0);
        check(&mut scene, &panel, "far below: would go", Some("drag-off.png"));
        let c = mid(&scene, 3);
        scene.moved(c.0 + 4.0, c.1);
        scene.released(c.0 + 4.0, c.1);
        check(&mut scene, &panel, "over 3 and let go", None);
        let a = mid(&scene, 1);
        scene.pressed(a.0, a.1);
        scene.moved(a.0, a.1 + 300.0);
        scene.released(a.0, a.1 + 300.0);
        check(&mut scene, &panel, "1 dragged off", None);
        let a = mid(&scene, 0);
        scene.pressed(a.0, a.1);
        let b = mid(&scene, 2);
        scene.moved(b.0 + 4.0, b.1);
        host::hold_keys(&[]);
        scene.key(0x1B);
        check(&mut scene, &panel, "0 over 2, Escape: as it was", None);
        scene.released(b.0, b.1);
        let a = mid(&scene, 1);
        scene.pressed(a.0, a.1);
        scene.released(a.0, a.1);
        check(&mut scene, &panel, "1 clicked: open", None);
        return;
    }

    if let Some(k) = arg("--keytest", 3) {
        // Notchi's keys set as a person sets them (FLIXUI_NOTCH=keys): pressed, keys held and
        // pressed; Escape; a letter alone, which is not taken; F5 alone; Delete; left.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        scene.take_damage();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut surface, &mut px);
        let save_in = std::env::var("FLIXUI_SAVE").ok();
        let boxes = |scene: &Scene| -> Vec<usize> { scene.tree.nodes.iter().enumerate().filter(|(k, n)| n.el.tag == "button" && n.el.classes.iter().any(|c| c == "keys") && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect() };
        let words = |scene: &Scene, n: usize| -> String {
            let mut out = Vec::new();
            let mut stack = vec![n];
            while let Some(k) = stack.pop() {
                if let Some(t) = &scene.tree.nodes[k].el.text { out.push(t.clone()); }
                stack.extend(scene.tree.nodes[k].kids.iter().rev().copied());
            }
            out.join(" ")
        };
        let mut check = |scene: &mut Scene, panel: &Panel, name: &str, save: Option<&str>| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let damage = scene.take_damage();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            let mut fresh_s = scene.canvas(w, h).expect("surface");
            fresh_s.canvas().clear(ground);
            scene.paint(fresh_s.canvas());
            let mut fresh = Vec::new();
            host::screen_pixels(&mut fresh_s, &mut fresh);
            let bad = px.chunks(4).zip(fresh.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            let b = *boxes(scene).first().unwrap_or_else(|| stop("no box for keys on this page: --page notch, FLIXUI_NOTCH=keys, Notchi on in the settings"));
            let wait = scene.tree.nodes[b].el.classes.iter().any(|c| c == "wait");
            println!("{name:<28} box {:<14} wait {wait:<5} notch.keys.open {} {bad} px differ", format!("{:?}", words(scene, b)), panel.state.borrow().settings["notch"]["keys"]["open"]);
            if let (Some(dir), Some(file)) = (&save_in, save) {
                let shown = images::raster_from_data(&ImageInfo::new((w, h), ColorType::BGRA8888, AlphaType::Premul, None), Data::new_copy(&fresh), (w * 4) as usize).expect("picture");
                std::fs::write(PathBuf::from(dir).join(file), shown.encode(None, EncodedImageFormat::PNG, None).expect("png").as_bytes()).expect("write");
            }
        };
        let press = |scene: &mut Scene| {
            let r = scene.on_screen(scene.boxes.of[&boxes(scene)[0]]);
            scene.pressed(r.center_x(), r.center_y());
            scene.released(r.center_x(), r.center_y());
        };
        let key = |scene: &mut Scene, held: &[u16], code: u32| {
            host::hold_keys(held);
            scene.key(code);
            host::hold_keys(&[]);
        };
        host::hold_keys(&[]);
        check(&mut scene, &panel, "as it is", None);
        press(&mut scene);
        check(&mut scene, &panel, "pressed: waits", Some("keys-wait.png"));
        key(&mut scene, &[0x11, 0x12], 0x4E);
        check(&mut scene, &panel, "Ctrl+Alt+N", Some("keys-set.png"));
        press(&mut scene);
        key(&mut scene, &[], 0x1B);
        check(&mut scene, &panel, "pressed, Escape", None);
        press(&mut scene);
        key(&mut scene, &[], 0x41);
        check(&mut scene, &panel, "A alone: not taken", None);
        key(&mut scene, &[], 0x74);
        check(&mut scene, &panel, "F5 alone: taken", None);
        press(&mut scene);
        key(&mut scene, &[0x11, 0x10], 0x20);
        check(&mut scene, &panel, "Ctrl+Shift+Space", None);
        press(&mut scene);
        scene.pressed(w as f32 * 0.5, 30.0);
        scene.released(w as f32 * 0.5, 30.0);
        check(&mut scene, &panel, "pressed, then elsewhere", None);
        press(&mut scene);
        key(&mut scene, &[], 0x2E);
        check(&mut scene, &panel, "pressed, Delete: none", None);
        return;
    }

    if let Some(k) = arg("--citytest", 3) {
        // The city typed and chosen as a person does (FLIXUI_DESK=prayers): pressed, typed,
        // the towns gone round with the arrows, one taken with Enter; typed and left with
        // Escape; typed and one pressed. FLIXUI_NET=1 waits for Open-Meteo's towns too.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        if let Some(down) = std::env::var("FLIX_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
            scene.wheel(w as f32 * 0.4, h as f32 * 0.5, down * scale);
        }
        scene.take_damage();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut surface, &mut px);
        let save_in = std::env::var("FLIXUI_SAVE").ok();
        let has = |e: &flixui::dom::El, c: &str| e.classes.iter().any(|k| k == c);
        let words = |scene: &Scene, n: usize| -> String {
            let mut out = String::new();
            let mut stack = vec![n];
            while let Some(k) = stack.pop() {
                if let Some(t) = &scene.tree.nodes[k].el.text { out.push_str(t); }
                stack.extend(scene.tree.nodes[k].kids.iter().rev().copied());
            }
            out
        };
        let input = |scene: &Scene| scene.tree.nodes.iter().position(|n| n.el.tag == "input" && scene.tree.nodes[n.parent.unwrap_or(0)].el.classes.iter().any(|c| c == "city")).unwrap_or_else(|| stop("no field for a city on this page: --page desk, FLIXUI_DESK=prayers, the prayers on in the settings"));
        let say = |scene: &Scene, panel: &Panel| {
            let options = scene.tree.nodes.iter().position(|n| has(&n.el, "options")).expect("options");
            let shown = scene.tree.nodes[options].el.get("hidden").is_none();
            let towns: Vec<String> = scene.tree.nodes[options].kids.iter().filter(|&&k| scene.tree.nodes[k].el.tag == "button").map(|&k| format!("{}{}", if has(&scene.tree.nodes[k].el, "on") { "*" } else { "" }, words(scene, k))).collect();
            let small: String = scene.tree.nodes[options].kids.iter().filter(|&&k| scene.tree.nodes[k].el.tag == "small").map(|&k| words(scene, k)).collect();
            let place = panel.state.borrow().settings["desk"]["place"]["key"].to_string();
            format!("field {:?} list {} {:?} {:?} place {place}", words(scene, input(scene)), if shown { "shown" } else { "hidden" }, towns, small)
        };
        let mut check = |scene: &mut Scene, panel: &Panel, name: &str, save: Option<&str>| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let damage = scene.take_damage();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            let mut fresh_s = scene.canvas(w, h).expect("surface");
            fresh_s.canvas().clear(ground);
            scene.paint(fresh_s.canvas());
            let mut fresh = Vec::new();
            host::screen_pixels(&mut fresh_s, &mut fresh);
            let bad = px.chunks(4).zip(fresh.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            println!("{name:<26} focus {:<5} {bad} px differ\n    {}", scene.editing(), say(scene, panel));
            if let (Some(dir), Some(file)) = (&save_in, save) {
                let shown = images::raster_from_data(&ImageInfo::new((w, h), ColorType::BGRA8888, AlphaType::Premul, None), Data::new_copy(&fresh), (w * 4) as usize).expect("picture");
                std::fs::write(PathBuf::from(dir).join(file), shown.encode(None, EncodedImageFormat::PNG, None).expect("png").as_bytes()).expect("write");
            }
        };
        let key = |scene: &mut Scene, code: u32| {
            host::hold_keys(&[]);
            scene.key(code);
        };
        let press = |scene: &mut Scene| {
            let r = scene.on_screen(scene.boxes.of[&input(scene)]);
            scene.pressed(r.center_x(), r.center_y());
            scene.released(r.center_x(), r.center_y());
        };
        let type_in = |scene: &mut Scene, panel: &Panel, text: &str| {
            for u in text.encode_utf16() {
                scene.typed(u);
                if panel.dirty.take() {
                    scene.set(panel.render());
                }
            }
        };
        host::hold_keys(&[]);
        press(&mut scene);
        check(&mut scene, &panel, "pressed: all chosen", Some("city-focus.png"));
        let first = std::env::var("FLIXUI_TYPE").unwrap_or_else(|_| "دمش".into());
        type_in(&mut scene, &panel, &first);
        check(&mut scene, &panel, &format!("typed {first}"), Some("city-typed.png"));
        if std::env::var_os("FLIXUI_NET").is_some() {
            let began = std::time::Instant::now();
            while began.elapsed().as_secs_f64() < 12.0 {
                let now = began.elapsed().as_secs_f64() * 1e3;
                let more = panel.animate(now, now, true);
                if panel.dirty.take() {
                    scene.set(panel.render());
                }
                if !more {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            check(&mut scene, &panel, "Open-Meteo answered", Some("city-net.png"));
        }
        key(&mut scene, 0x28);
        key(&mut scene, 0x28);
        key(&mut scene, 0x26);
        check(&mut scene, &panel, "Down, Down, Up", None);
        key(&mut scene, 0x0D);
        check(&mut scene, &panel, "Enter: taken, left", None);
        press(&mut scene);
        type_in(&mut scene, &panel, "zq");
        check(&mut scene, &panel, "typed zq", None);
        key(&mut scene, 0x1B);
        check(&mut scene, &panel, "Escape: left, as it was", None);
        press(&mut scene);
        type_in(&mut scene, &panel, "مك");
        check(&mut scene, &panel, "typed مك", Some("city-list.png"));
        let second = scene.tree.nodes.iter().enumerate().filter(|(_, n)| n.el.tag == "button" && n.el.get("data-keep-focus").is_some()).map(|(k, _)| k).nth(1);
        if let Some(b) = second {
            let r = scene.on_screen(scene.boxes.of[&b]);
            scene.pressed(r.center_x(), r.center_y());
            check(&mut scene, &panel, "second town pressed", None);
            scene.released(r.center_x(), r.center_y());
            check(&mut scene, &panel, "and let go: taken", None);
        }
        return;
    }

    if let Some(k) = arg("--typetest", 3) {
        // A field typed in as a person types (FLIXUI_FIELD, which field; FLIXUI_SETTING, the
        // setting it sets; FLIXUI_TYPE, what is typed): pressed, all chosen, typed, the caret
        // moved, words deleted and chosen, told with Enter, stepped, left. Each step painted only
        // where it changed must look as all of it painted anew. FLIXUI_SAVE is a folder for the
        // pictures of some steps.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        if let Some(down) = std::env::var("FLIX_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
            scene.wheel(w as f32 * 0.4, h as f32 * 0.5, down * scale);
        }
        scene.take_damage();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut surface, &mut px);
        let which: usize = std::env::var("FLIXUI_FIELD").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let setting = std::env::var("FLIXUI_SETTING").unwrap_or_default();
        let typing = std::env::var("FLIXUI_TYPE").unwrap_or_else(|_| "75".into());
        let save_in = std::env::var("FLIXUI_SAVE").ok();
        let value = |panel: &Panel| if setting.is_empty() { String::new() } else { setting.split('.').fold(panel.state.borrow().settings.clone(), |v, k| v[k].clone()).to_string() };
        let fields = |scene: &Scene| -> Vec<usize> { scene.tree.nodes.iter().enumerate().filter(|(k, n)| (n.el.tag == "textarea" || n.el.tag == "input" && matches!(n.el.get("type"), None | Some("text" | "number"))) && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect() };
        let field = |scene: &Scene| -> (skia_safe::Rect, String) {
            let n = *fields(scene).get(which).unwrap_or_else(|| stop("no such field on this page: --page for another, FLIXUI_FIELD for which"));
            let shown = scene.tree.nodes[n].kids.iter().find(|&&k| scene.tree.nodes[k].el.get("pseudo") == Some("-internal-inner-editor")).map(|&k| scene.tree.nodes[k].kids.iter().filter_map(|&t| scene.tree.nodes[t].el.text.clone()).collect::<String>()).unwrap_or_default();
            (scene.on_screen(scene.boxes.of[&n]), shown)
        };
        println!("{} fields; this one at {:?}", fields(&scene).len(), field(&scene).0);
        if std::env::var_os("FLIXUI_LINES").is_some() {
            let n = fields(&scene)[which];
            let ed = scene.tree.nodes[n].kids.iter().copied().find(|&k| scene.tree.nodes[k].el.get("pseudo") == Some("-internal-inner-editor")).expect("editor");
            for it in scene.boxes.items.iter().filter(|it| it.node == ed) {
                println!("  editor item anonymous {} exact {:?}", it.anonymous, it.exact);
                if let Some(t) = &it.text {
                    use skia_safe::textlayout::{RectHeightStyle, RectWidthStyle};
                    println!("    lines {:?}", scene.fonts.lines(t.key));
                    for hs in [RectHeightStyle::Tight, RectHeightStyle::Max, RectHeightStyle::IncludeLineSpacingMiddle, RectHeightStyle::Strut] {
                        let r = scene.fonts.with(t.key, t.width, |p| p.get_rects_for_range(0..2, hs, RectWidthStyle::Tight).iter().map(|b| b.rect).collect::<Vec<_>>());
                        println!("    {hs:?} {r:?}");
                    }
                    let m = scene.fonts.with(t.key, t.width, |p| p.get_line_metrics().iter().map(|m| (m.ascent, m.descent, m.height, m.baseline)).collect::<Vec<_>>());
                    println!("    metrics {m:?}; style line-height {:?} font {}", scene.tree.nodes[ed].style.line_height, scene.tree.nodes[ed].style.font_size);
                }
            }
        }
        let mut check = |scene: &mut Scene, panel: &Panel, name: &str, took: f64, save: Option<&str>| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let began = std::time::Instant::now();
            while scene.moving() && began.elapsed().as_secs_f64() < 2.0 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                scene.tick();
                let damage = scene.take_damage();
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            }
            let damage = scene.take_damage();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            let mut fresh_s = scene.canvas(w, h).expect("surface");
            fresh_s.canvas().clear(ground);
            scene.paint(fresh_s.canvas());
            let mut fresh = Vec::new();
            host::screen_pixels(&mut fresh_s, &mut fresh);
            let bad: Vec<usize> = px.chunks(4).zip(fresh.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).map(|(i, _)| i).collect();
            println!("{name:<30} {took:>6.1} ms  focus {:<5} shown {:<10} {setting} {:<8} {} pixels differ", scene.editing(), format!("{:?}", field(scene).1), value(panel), bad.len());
            if let Some(&i) = bad.first() {
                println!("    first at {},{}", i as i32 % w, i as i32 / w);
            }
            if let (Some(dir), Some(file)) = (&save_in, save) {
                let shown = images::raster_from_data(&ImageInfo::new((w, h), ColorType::BGRA8888, AlphaType::Premul, None), Data::new_copy(&fresh), (w * 4) as usize).expect("picture");
                std::fs::write(PathBuf::from(dir).join(file), shown.encode(None, EncodedImageFormat::PNG, None).expect("png").as_bytes()).expect("write");
            }
        };
        let timed = |f: &mut dyn FnMut()| {
            let t = std::time::Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        };
        let key = |scene: &mut Scene, held: &[u16], code: u32| {
            host::hold_keys(held);
            scene.key(code);
            host::hold_keys(&[]);
        };
        host::hold_keys(&[]);
        let r = field(&scene).0;
        let t = timed(&mut || { scene.pressed(r.center_x(), r.center_y()); scene.released(r.center_x(), r.center_y()); });
        check(&mut scene, &panel, "pressed: focused, caret", t, Some("type-caret.png"));
        let t = timed(&mut || key(&mut scene, &[0x11], 0x41));
        check(&mut scene, &panel, "Ctrl+A: all chosen", t, Some("type-all.png"));
        let t = timed(&mut || { for u in typing.encode_utf16() { scene.typed(u); } });
        check(&mut scene, &panel, &format!("typed {typing}"), t, Some("type-typed.png"));
        let t = timed(&mut || { key(&mut scene, &[], 0x25); key(&mut scene, &[], 0x08); });
        check(&mut scene, &panel, "Left, Backspace", t, None);
        let t = timed(&mut || key(&mut scene, &[0x10], 0x24));
        check(&mut scene, &panel, "Shift+Home: chosen to start", t, Some("type-start.png"));
        let t = timed(&mut || key(&mut scene, &[], 0x0D));
        check(&mut scene, &panel, "Enter: told", t, None);
        let t = timed(&mut || { key(&mut scene, &[0x11], 0x41); for u in "999".encode_utf16() { scene.typed(u); } key(&mut scene, &[], 0x0D); });
        check(&mut scene, &panel, "999, Enter: kept within", t, None);
        let t = timed(&mut || key(&mut scene, &[], 0x28));
        check(&mut scene, &panel, "Down: a step", t, None);
        let t = timed(&mut || key(&mut scene, &[], 0x26));
        check(&mut scene, &panel, "Up: a step", t, None);
        std::thread::sleep(std::time::Duration::from_millis(600));
        let t = timed(&mut || { scene.blink(); });
        check(&mut scene, &panel, "a while later: caret hidden", t, None);
        std::thread::sleep(std::time::Duration::from_millis(530));
        let t = timed(&mut || { scene.blink(); });
        check(&mut scene, &panel, "and shown again", t, None);
        let t = timed(&mut || { key(&mut scene, &[0x11], 0x41); for u in "12".encode_utf16() { scene.typed(u); } });
        check(&mut scene, &panel, "12 typed, not told", t, None);
        let t = timed(&mut || { scene.pressed(w as f32 * 0.5, 30.0); scene.released(w as f32 * 0.5, 30.0); });
        check(&mut scene, &panel, "pressed elsewhere: told, left", t, Some("type-left.png"));
        return;
    }

    if let Some(k) = arg("--asktest", 3) {
        // The page with a made-up program: each thing it asks is written down and answered at once
        // as the program would; then what the program tells. The buttons pressed as a person does.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        let log: Rc<std::cell::RefCell<Vec<String>>> = Default::default();
        let answers: Rc<std::cell::RefCell<Vec<(flixui::program::Answer, Result<Value, String>)>>> = Default::default();
        {
            let (log, answers) = (log.clone(), answers.clone());
            panel.asked = Rc::new(move |name: &str, args: Value, then: flixui::program::Answer| {
                log.borrow_mut().push(format!("{name} {args}"));
                let r = match name {
                    "check_update" => Ok(serde_json::json!({ "version": "2.15.0" })),
                    "set_autostart" => Ok(Value::Bool(args["on"].as_bool() == Some(true))),
                    "look_open" | "export" => Ok(Value::Bool(true)),
                    "look_save" => Err("disk full".into()),
                    "load" => Ok(serde_json::json!({ "settings": { "lang": "ar", "theme": "dark", "windowSize": 100, "taskbar": { "on": true } }, "version": "2.14.1", "autostart": true, "installed": true, "screens": [{ "name": "\\\\.\\DISPLAY1", "primary": true, "width": 1920, "height": 1080 }], "kept": {} })),
                    "dock_choose" => Ok(serde_json::json!({ "name": "Notepad", "path": "C:\\Windows\\notepad.exe" })),
                    "choose_sound" => Ok(Value::String("C:\\sounds\\a.mp3".into())),
                    "get_icue" => Err("no internet".into()),
                    _ => Ok(Value::Null),
                };
                answers.borrow_mut().push((then, r));
            });
            let asked = panel.asked.clone();
            panel.act = Rc::new(move |name: &str, args: Value| asked(name, args, Box::new(|_, _| {})));
        }
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let answer_all = |panel: &Panel| {
            loop {
                let next = answers.borrow_mut().pop();
                let Some((then, r)) = next else { break };
                then(panel, r);
            }
        };
        let show = |scene: &mut Scene, panel: &Panel, name: &str| {
            answer_all(panel);
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let s = panel.state.borrow();
            let said: Vec<String> = log.borrow_mut().drain(..).collect();
            println!("{name:<30} asked [{}]\n    page {} toast {:?} up {:?}/{:?} note {:?} autostart {} held {}", said.join("; "), s.page, (s.toast.2, &s.toast.0), s.up.step, s.up.version, s.up.note, s.autostart, s.held);
        };
        // An element and the words in it, as the tree has them.
        let find = |scene: &Scene, test: &dyn Fn(&flixui::dom::El, &str) -> bool| -> Option<skia_safe::Rect> {
            let words_of = |n: &flixui::style::Node| n.kids.iter().filter_map(|&c| scene.tree.nodes[c].el.text.clone()).collect::<String>();
            scene.tree.nodes.iter().enumerate().find(|(k, n)| test(&n.el, &words_of(n)) && scene.boxes.of.contains_key(k)).map(|(k, _)| scene.on_screen(scene.boxes.of[&k]))
        };
        let words = |_: &Scene, panel: &Panel, key: &str| { let t = panel.state.borrow().t(key); move |e: &flixui::dom::El, w: &str| e.tag == "button" && w == t };
        let click = |scene: &mut Scene, r: Option<skia_safe::Rect>, what: &str| match r {
            Some(r) => { scene.pressed(r.center_x(), r.center_y()); scene.released(r.center_x(), r.center_y()); }
            None => println!("    !! no {what}"),
        };
        let page = |scene: &mut Scene, panel: &Panel, p: &str| { panel.go(p); scene.set(panel.render()); scene.settle(); };
        page(&mut scene, &panel, "program");
        show(&mut scene, &panel, "program page");
        let r = find(&scene, &words(&scene, &panel, "check.do")); click(&mut scene, r, "check.do");
        show(&mut scene, &panel, "check.do pressed");
        for key in ["look.open", "look.save", "backup.save"] {
            let r = find(&scene, &words(&scene, &panel, key)); click(&mut scene, r, key);
            show(&mut scene, &panel, &format!("{key} pressed"));
        }
        panel.heard("update-progress", &serde_json::json!(42));
        show(&mut scene, &panel, "heard update-progress 42");
        panel.heard("page", &Value::String("dock:2".into()));
        show(&mut scene, &panel, "heard page dock:2");
        let r = find(&scene, &|e, w| e.tag == "button" && w.starts_with("+ "));
        click(&mut scene, r, "+ file");
        show(&mut scene, &panel, "dock + file");
        println!("    dock item {} = {}", panel.state.borrow().dock_item, panel.state.borrow().settings["dock"]["items"][panel.state.borrow().dock_item as usize]);
        panel.heard("held", &Value::String("failed".into()));
        show(&mut scene, &panel, "heard held failed");
        let changed = panel.status(&serde_json::json!({ "taskbar": "failed", "battery": "on", "devices": [{ "kind": "mouse", "name": "G502", "percent": 15, "charging": false }], "notchKeys": ["Ctrl+Alt+N"], "symbolsError": false }));
        show(&mut scene, &panel, &format!("status (changed {changed})"));
        println!("    states {:?} devices {:?}", panel.state.borrow().states, panel.state.borrow().devices);
        page(&mut scene, &panel, "about");
        for key in ["about.releases", "about.write"] {
            let r = find(&scene, &words(&scene, &panel, key)); click(&mut scene, r, key);
            show(&mut scene, &panel, &format!("{key} pressed"));
        }
        page(&mut scene, &panel, "explorer");
        let r = find(&scene, &words(&scene, &panel, "restart.do")); click(&mut scene, r, "restart.do");
        show(&mut scene, &panel, "restart.do pressed");
        page(&mut scene, &panel, "start");
        let r = find(&scene, &|e, _| e.id.as_deref() == Some("hold")); click(&mut scene, r, "hold");
        show(&mut scene, &panel, "hold pressed");
        page(&mut scene, &panel, "home");
        show(&mut scene, &panel, "left for home");
        return;
    }

    if let Some(k) = arg("--filestest", 3) {
        // Files dragged from outside over the dock's page, as the window's drop target tells
        // them: between two icons, away from the strip, over the first, gone; then over the
        // third and let go, two files of which the program knows one. The mouse is not moved.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        let log: Rc<std::cell::RefCell<Vec<String>>> = Default::default();
        let answers: Rc<std::cell::RefCell<Vec<(flixui::program::Answer, Result<Value, String>)>>> = Default::default();
        {
            let (log, answers) = (log.clone(), answers.clone());
            panel.asked = Rc::new(move |name: &str, args: Value, then: flixui::program::Answer| {
                log.borrow_mut().push(format!("{name} {args}"));
                let r = match (name, args["path"].as_str()) {
                    ("dock_item", Some(p)) if p.ends_with("notepad.exe") => Ok(serde_json::json!({ "name": "Notepad", "path": p })),
                    ("dock_item", _) => Err("not found".into()),
                    _ => Ok(Value::Null),
                };
                answers.borrow_mut().push((then, r));
            });
        }
        panel.go("dock");
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let rect_of = |scene: &Scene, test: &dyn Fn(&flixui::dom::El) -> bool| scene.tree.nodes.iter().enumerate().filter(|(k, n)| test(&n.el) && scene.boxes.of.contains_key(k)).map(|(k, _)| scene.on_screen(scene.boxes.of[&k])).collect::<Vec<_>>();
        let icons = rect_of(&scene, &|e| e.classes.iter().any(|c| c == "dock-icon"));
        let n = icons.len();
        println!("{n} icons, first at {:?}", icons.first().map(|r| (r.left, r.top, r.width())));
        let show = |scene: &mut Scene, panel: &Panel, name: &str| {
            loop {
                let next = answers.borrow_mut().pop();
                let Some((then, r)) = next else { break };
                then(panel, r);
            }
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let s = panel.state.borrow();
            let strip = scene.tree.nodes.iter().find(|n| n.el.classes.iter().any(|c| c == "dock-strip")).map(|n| n.el.classes.join(" "));
            let names: Vec<String> = s.settings["dock"]["items"].as_array().map(|a| a.iter().map(|i| i["name"].as_str().unwrap_or("-").to_string()).collect()).unwrap_or_default();
            let said: Vec<String> = log.borrow_mut().drain(..).collect();
            println!("{name:<26} place {:?} strip {:?} sliding {} asked [{}]\n    items {}: {:?}", s.dock_files, strip, scene.moving(), said.join("; "), names.len(), &names[..names.len().min(6)]);
        };
        use flixui::dom::Files;
        let (a, b) = (icons[1], icons[2]);
        scene.files(Files::Over(a.right, a.center_y()));
        show(&mut scene, &panel, "over between 1 and 2");
        scene.settle();
        if let Ok(out) = std::env::var("FLIXUI_FILESSHOT") {
            let mut surface = skia_safe::surfaces::raster_n32_premul((w, h)).unwrap();
            scene.paint(surface.canvas());
            let png = surface.image_snapshot().encode(None, EncodedImageFormat::PNG, None).unwrap();
            std::fs::write(out, png.as_bytes()).unwrap();
        }
        scene.files(Files::Over(5.0, 5.0));
        show(&mut scene, &panel, "away from the strip");
        scene.settle();
        let now = rect_of(&scene, &|e| e.classes.iter().any(|c| c == "dock-icon"));
        println!("    now: first {:?} 15th {:?} place {:?} (of {})", now.first().map(|r| (r.left, r.top)), now.get(15).map(|r| (r.left, r.top)), now.last().map(|r| (r.left, r.top)), now.len());
        scene.files(Files::Over(now[0].left + 2.0, now[0].center_y()));
        show(&mut scene, &panel, "over the first's left");
        scene.files(Files::Leave);
        show(&mut scene, &panel, "left the window");
        scene.settle();
        scene.files(Files::Over(b.center_x() + 1.0, b.center_y()));
        show(&mut scene, &panel, "over the third");
        scene.settle();
        scene.files(Files::Drop(vec!["C:\\Windows\\notepad.exe".into(), "C:\\nothing.txt".into()], b.center_x() + 1.0, b.center_y()));
        show(&mut scene, &panel, "let go there");
        panel.state.borrow_mut().settings["dock"]["locked"] = Value::Bool(true);
        panel.dirty.set(true);
        show(&mut scene, &panel, "locked");
        scene.files(Files::Over(a.right, a.center_y()));
        show(&mut scene, &panel, "over, locked");
        return;
    }

    if let Some(k) = arg("--newstest", 3) {
        // What is new: after an update from 2.13.0, with the versions since; the list scrolled
        // by the wheel, which marks its edges; let go by Enter, read, gone 200 ms after; not
        // again; then asked for on About, with all the versions.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        {
            let mut s = panel.state.borrow_mut();
            s.settings["seen"] = Value::String("2.13.0".into());
            s.up.mine = s.version.clone();
        }
        scene.resize(w as f32, h as f32, scale);
        let list_of = |scene: &Scene| scene.tree.nodes.iter().enumerate().find(|(_, n)| n.el.id.as_deref() == Some("news-list")).map(|(k, n)| (n.el.classes.join(" "), scene.boxes.of.get(&k).map(|&i| scene.on_screen(i))));
        let card_of = |scene: &Scene| scene.tree.nodes.iter().find(|n| n.el.classes.iter().any(|c| c == "news")).map(|n| n.el.classes.join(" "));
        let show = |scene: &mut Scene, panel: &Panel, name: &str| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let s = panel.state.borrow();
            let versions: Vec<String> = s.news.iter().flat_map(|n| n.list.iter().map(|(v, l)| format!("{}:{}", if v.is_empty() { "this" } else { v }, l.len()))).collect();
            println!("{name:<28} news [{}] card {:?} list {:?} seen {}", versions.join(", "), card_of(scene), list_of(scene).map(|l| l.0), s.settings["seen"]);
        };
        panel.news(false);
        show(&mut scene, &panel, "after the update");
        scene.settle();
        let Some((_, Some(r))) = list_of(&scene) else { println!("!! no list"); return };
        scene.wheel(r.center_x(), r.center_y(), 120.0);
        show(&mut scene, &panel, "wheel down 120");
        scene.wheel(r.center_x(), r.center_y(), 5000.0);
        show(&mut scene, &panel, "wheel to the end");
        scene.wheel(r.center_x(), r.center_y(), -5000.0);
        show(&mut scene, &panel, "wheel to the top");
        println!("    Enter taken {}", panel.window_key(0x0D, false));
        show(&mut scene, &panel, "Enter");
        panel.animate(1000.0, 0.0, true);
        show(&mut scene, &panel, "fading");
        panel.animate(1250.0, 0.0, true);
        show(&mut scene, &panel, "250 ms after");
        println!("    Escape taken now {}", panel.window_key(0x1B, false));
        panel.news(false);
        show(&mut scene, &panel, "after the update, again");
        panel.go("about");
        scene.set(panel.render());
        scene.settle();
        let t = panel.state.borrow().t("about.news");
        let r = scene.tree.nodes.iter().enumerate().find(|(k, n)| n.el.tag == "button" && n.kids.iter().filter_map(|&c| scene.tree.nodes[c].el.text.clone()).collect::<String>() == t && scene.boxes.of.contains_key(k)).map(|(k, _)| scene.on_screen(scene.boxes.of[&k]));
        match r {
            Some(r) => { scene.pressed(r.center_x(), r.center_y()); scene.released(r.center_x(), r.center_y()); }
            None => println!("    !! no about.news"),
        }
        show(&mut scene, &panel, "about.news pressed");
        scene.settle();
        if let Some((_, Some(r))) = list_of(&scene) {
            for (by, name) in [(120.0, "wheel down 120"), (99999.0, "wheel to the end"), (-99999.0, "wheel to the top")] {
                scene.wheel(r.center_x(), r.center_y(), by);
                show(&mut scene, &panel, name);
                println!("    list {:?}", list_of(&scene).map(|l| l.0));
            }
        }
        if let Some(out) = arg("--newsshot", 1) {
            scene.wheel(0.0, 0.0, 0.0);
            let (_, Some(r)) = list_of(&scene).unwrap() else { return };
            scene.wheel(r.center_x(), r.center_y(), 300.0);
            if panel.dirty.take() { scene.set(panel.render()); }
            scene.settle();
            let mut surface = skia_safe::surfaces::raster_n32_premul((w, h)).unwrap();
            scene.paint(surface.canvas());
            let png = surface.image_snapshot().encode(None, EncodedImageFormat::PNG, None).unwrap();
            std::fs::write(&out[0], png.as_bytes()).unwrap();
        }
        println!("    Escape taken {}", panel.window_key(0x1B, false));
        show(&mut scene, &panel, "Escape");
        return;
    }

    if let Some(k) = arg("--droppertest", 3) {
        // The color taken from the screen: the loupe painted on a made-up screen (FLIXUI_SAVE gets
        // its picture, ten times as large); then the card's 💧 pressed, which hides the card and
        // asks the window for a color; a color told as if taken, which the setting gets as the
        // card shuts; and given up, which shuts it as it was. The mouse is not moved.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        let (sw, sh) = (64, 48);
        let mut bgra = Vec::new();
        for y in 0..sh {
            for x in 0..sw {
                // Stripes a pixel wide that change color, so the grid shows each pixel.
                let (r, g, b) = (((x * 37) % 256) as u8, ((y * 53) % 256) as u8, if (x + y) % 2 == 0 { 40 } else { 220 });
                bgra.extend_from_slice(&[b, g, r, 0]);
            }
        }
        let shot = flixui::dropper::Shot { left: -10, top: 5, w: sw, h: sh, bgra };
        for (at, sc) in [((20, 25), 1.0f32), ((20, 25), 1.25), ((-8, 7), 1.5)] {
            let (n, px) = flixui::dropper::loupe(&shot, at, sc);
            let middle = shot.at(at.0, at.1);
            let c = ((n / 2 * n + n / 2) * 4) as usize;
            let edge = (((n / 2) * n + (n as f32 * 0.04) as i32) * 4) as usize;
            println!("loupe at {at:?} x{sc}: {n} px, middle {middle:?}, painted middle {:?}, alpha at edge {} corner {}", [px[c + 2], px[c + 1], px[c]], px[edge + 3], px[3]);
            if let Ok(dir) = std::env::var("FLIXUI_SAVE") {
                let info = ImageInfo::new((n, n), ColorType::BGRA8888, AlphaType::Premul, None);
                let image = images::raster_from_data(&info, Data::new_copy(&px), (n * 4) as usize).expect("picture");
                let mut big = skia_safe::surfaces::raster_n32_premul((n * 4, n * 4)).expect("surface");
                big.canvas().clear(skia_safe::Color::from_rgb(0x30, 0x60, 0x30));
                big.canvas().scale((4.0, 4.0));
                big.canvas().draw_image_with_sampling_options(&image, (0, 0), skia_safe::SamplingOptions::new(skia_safe::FilterMode::Nearest, skia_safe::MipmapMode::None), None);
                let shown = big.image_snapshot();
                std::fs::write(PathBuf::from(&dir).join(format!("loupe-{sc}.png")), shown.encode(None, EncodedImageFormat::PNG, None).expect("png").as_bytes()).expect("write");
            }
        }
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let which: usize = std::env::var("FLIXUI_PICK").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let setting = std::env::var("FLIXUI_SETTING").unwrap_or_else(|_| "desk.accent".into());
        let value = |panel: &Panel| setting.split('.').fold(panel.state.borrow().settings.clone(), |v, k| v[k].clone()).to_string();
        let find = |scene: &Scene, name: &str, nth: usize| -> Option<skia_safe::Rect> {
            let all: Vec<usize> = scene.tree.nodes.iter().enumerate().filter(|(k, n)| n.el.classes.iter().any(|c| c == name) && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect();
            all.get(nth).map(|&n| scene.on_screen(scene.boxes.of[&n]))
        };
        let card_hidden = |scene: &Scene| scene.tree.nodes.iter().find(|n| n.el.classes.iter().any(|c| c == "picker")).map(|n| n.style.hidden);
        let show = |scene: &mut Scene, panel: &Panel, name: &str| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            println!("{name:<34} open {:<5} card hidden {:<12} {setting} {}", panel.picker_open(), format!("{:?}", card_hidden(scene)), value(panel));
        };
        let click = |scene: &mut Scene, r: skia_safe::Rect| {
            scene.pressed(r.center_x(), r.center_y());
            scene.released(r.center_x(), r.center_y());
        };
        for (name, told) in [("taken #29abcc", Some([0x29u8, 0xab, 0xcc])), ("given up (Escape)", None)] {
            let b = find(&scene, "color", which).unwrap_or_else(|| stop("no color button on this page: --page desk"));
            click(&mut scene, b);
            show(&mut scene, &panel, "card opened");
            let drop = find(&scene, "pk-drop", 0).expect("dropper button");
            click(&mut scene, drop);
            let asked = flixui::dom::take_screen_pick();
            show(&mut scene, &panel, &format!("💧 pressed: asked {}", asked.is_some()));
            if let Some(done) = asked {
                done(told);
            }
            show(&mut scene, &panel, name);
        }
        return;
    }

    if let Some(k) = arg("--pickertest", 3) {
        // The card to choose a color used as a person uses it (FLIXUI_PICK, which button): opened,
        // dragged in its field and along its hues; shut by a press outside, by its own button, by
        // the wheel, by a new size. Each step painted only where it changed must look as all of it
        // painted anew. FLIXUI_SETTING is the setting it changes, as desk.accent.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        scene.take_damage();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut surface, &mut px);
        let which: usize = std::env::var("FLIXUI_PICK").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let setting = std::env::var("FLIXUI_SETTING").unwrap_or_else(|_| "desk.accent".into());
        let value = |panel: &Panel| setting.split('.').fold(panel.state.borrow().settings.clone(), |v, k| v[k].clone()).to_string();
        let find = |scene: &Scene, test: &dyn Fn(&flixui::dom::El) -> bool, nth: usize| -> skia_safe::Rect {
            let all: Vec<usize> = scene.tree.nodes.iter().enumerate().filter(|(k, n)| test(&n.el) && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect();
            scene.on_screen(scene.boxes.of[all.get(nth).unwrap_or_else(|| stop("no color button on this page, or no card: --page desk"))])
        };
        let button = |scene: &Scene| find(scene, &|e| e.tag == "button" && e.classes.iter().any(|c| c == "color"), which);
        let class = |name: &'static str| move |e: &flixui::dom::El| e.classes.iter().any(|c| c == name);
        let mut check = |scene: &mut Scene, panel: &Panel, name: &str, took: f64| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            // What moves moves as the window moves it, a picture at a time, each painted where it changed.
            let began = std::time::Instant::now();
            while scene.moving() && began.elapsed().as_secs_f64() < 2.0 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                scene.tick();
                let damage = scene.take_damage();
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            }
            let damage = scene.take_damage();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            let mut fresh_s = scene.canvas(w, h).expect("surface");
            fresh_s.canvas().clear(ground);
            scene.paint(fresh_s.canvas());
            let mut fresh = Vec::new();
            host::screen_pixels(&mut fresh_s, &mut fresh);
            let bad = px.chunks(4).zip(fresh.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            println!("{name:<32} {took:>6.1} ms  open {:<5} {setting} {:<12} {bad} pixels differ", panel.picker_open(), value(panel));
            let wrong: Vec<String> = px.chunks(4).zip(fresh.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).take(4).map(|(i, (a, b))| {
                let (x, y) = (i as i32 % w, i as i32 / w);
                let under: Vec<String> = scene.hit(x as f32 + 0.5, y as f32 + 0.5).iter().take(3).map(|&n| { let e = &scene.tree.nodes[n].el; format!("{}{}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>()) }).collect();
                format!("{x},{y} {:?}/{:?} {}", &a[..3], &b[..3], under.join("<"))
            }).collect();
            if !wrong.is_empty() {
                println!("    {}", wrong.join("; "));
            }
        };
        let timed = |f: &mut dyn FnMut()| {
            let t = std::time::Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        };
        let click = |scene: &mut Scene, (x, y): (f32, f32)| {
            scene.pressed(x, y);
            scene.released(x, y);
        };
        let mid = |r: skia_safe::Rect| (r.center_x(), r.center_y());
        let b = mid(button(&scene));
        let t = timed(&mut || click(&mut scene, b));
        check(&mut scene, &panel, "opened", t);
        let field = find(&scene, &class("pk-field"), 0);
        let t = timed(&mut || { scene.pressed(field.left + field.width() * 0.25, field.top + field.height() * 0.6); });
        check(&mut scene, &panel, "field pressed at 25%, 60%", t);
        let t = timed(&mut || { scene.moved(field.left + field.width() * 0.8, field.top + field.height() * 0.2); });
        check(&mut scene, &panel, "dragged to 80%, 20%", t);
        let t = timed(&mut || { scene.moved(field.right + 40.0, field.top - 40.0); });
        check(&mut scene, &panel, "dragged out past the corner", t);
        scene.released(field.right + 40.0, field.top - 40.0);
        check(&mut scene, &panel, "let go outside: still open", 0.0);
        let hue = find(&scene, &class("pk-hue"), 0);
        let t = timed(&mut || { scene.pressed(hue.left + hue.width() * 0.7, hue.center_y()); scene.moved(hue.left + hue.width() * 0.3, hue.center_y()); scene.released(hue.left + hue.width() * 0.3, hue.center_y()); });
        check(&mut scene, &panel, "hue dragged from 70% to 30%", t);
        let key = |scene: &mut Scene, held: &[u16], code: u32| {
            host::hold_keys(held);
            scene.key(code);
            host::hold_keys(&[]);
        };
        let t = timed(&mut || key(&mut scene, &[], 0x27));
        check(&mut scene, &panel, "hue focused: Right", t);
        let t = timed(&mut || key(&mut scene, &[0x10], 0x25));
        check(&mut scene, &panel, "Shift+Left: ten back", t);
        let field = find(&scene, &class("pk-field"), 0);
        click(&mut scene, (field.left + field.width() * 0.5, field.top + field.height() * 0.5));
        let t = timed(&mut || { key(&mut scene, &[], 0x26); key(&mut scene, &[], 0x27); });
        check(&mut scene, &panel, "field: Up, Right", t);
        let boxed = |scene: &Scene, name: &'static str| mid(find(scene, &move |e: &flixui::dom::El| e.tag == "input" && e.get("aria-label") == Some(name), 0));
        let at = boxed(&scene, "HEX");
        let t = timed(&mut || { click(&mut scene, at); for u in "29abcc".encode_utf16() { scene.typed(u); } });
        check(&mut scene, &panel, "HEX: all chosen, 29abcc typed", t);
        let at = boxed(&scene, "R");
        let t = timed(&mut || { click(&mut scene, at); for u in "255".encode_utf16() { scene.typed(u); } });
        check(&mut scene, &panel, "R: 255 typed", t);
        let t = timed(&mut || { key(&mut scene, &[0x11], 0x41); for u in "300".encode_utf16() { scene.typed(u); } });
        check(&mut scene, &panel, "R: 300 typed: not a color", t);
        let at = boxed(&scene, "G");
        let t = timed(&mut || click(&mut scene, at));
        check(&mut scene, &panel, "G pressed: R shows 255 again", t);
        let r_now = { let n = scene.tree.nodes.iter().position(|n| n.el.tag == "input" && n.el.get("aria-label") == Some("R")).unwrap(); scene.tree.nodes[n].kids.iter().flat_map(|&k| scene.tree.nodes[k].kids.clone()).filter_map(|t| scene.tree.nodes[t].el.text.clone()).collect::<String>() };
        println!("    R box shows {r_now:?}");
        let t = timed(&mut || click(&mut scene, (w as f32 * 0.5, 30.0)));
        check(&mut scene, &panel, "pressed outside: shut", t);
        click(&mut scene, b);
        check(&mut scene, &panel, "opened again", 0.0);
        let t = timed(&mut || click(&mut scene, b));
        check(&mut scene, &panel, "its button pressed: shut", t);
        click(&mut scene, b);
        check(&mut scene, &panel, "opened again", 0.0);
        let t = timed(&mut || { scene.wheel(w as f32 * 0.5, 30.0, 40.0); });
        check(&mut scene, &panel, "wheel outside: shut", t);
        let b = mid(button(&scene));
        click(&mut scene, b);
        check(&mut scene, &panel, "opened again", 0.0);
        let t = timed(&mut || { scene.resize(w as f32, h as f32 - 2.0, scale); });
        check(&mut scene, &panel, "window resized: shut", t);
        return;
    }

    if let Some(k) = arg("--popuptest", 3) {
        // A select's list used as a person uses it (FLIXUI_OPEN, which select): opened, a row
        // lit, the keys, a row chosen; shut by its select pressed again, by the wheel, by Escape.
        // Each step painted only where it changed must look as all of it painted anew.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        if let Some(down) = std::env::var("FLIX_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
            scene.wheel(w as f32 * 0.4, h as f32 * 0.5, down * scale);
        }
        scene.take_damage();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut surface, &mut px);
        let which: usize = std::env::var("FLIXUI_OPEN").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let select = |scene: &Scene| -> (skia_safe::Rect, String) {
            let selects: Vec<usize> = scene.tree.nodes.iter().enumerate().filter(|(k, n)| n.el.tag == "select" && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect();
            let n = *selects.get(which).unwrap_or_else(|| stop("no such list on this page: --page for another, FLIXUI_OPEN for which"));
            let shown = scene.tree.nodes[n].kids.iter().find(|&&k| scene.tree.nodes[k].el.get("pseudo") == Some("-internal-menulist-text")).map(|&k| scene.tree.nodes[k].kids.iter().filter_map(|&t| scene.tree.nodes[t].el.text.clone()).collect::<String>()).unwrap_or_default();
            (scene.on_screen(scene.boxes.of[&n]), shown)
        };
        // Brought into the window first, if the page has it further down.
        for _ in 0..40 {
            if select(&scene).0.bottom < h as f32 * 0.6 {
                break;
            }
            scene.wheel(w as f32 * 0.4, h as f32 * 0.5, 100.0 * scale);
            scene.settle();
        }
        scene.take_damage();
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        host::screen_pixels(&mut surface, &mut px);
        let row = |scene: &Scene, i: usize| -> Option<(skia_safe::Rect, bool)> {
            let n = scene.tree.nodes.iter().position(|n| n.el.get("pseudo") == Some("-internal-option") && n.el.get("data-index") == Some(i.to_string().as_str()))?;
            Some((scene.on_screen(*scene.boxes.of.get(&n)?), scene.tree.nodes[n].el.get("selected").is_some()))
        };
        let lit = |scene: &Scene| (0..100).find(|&i| row(scene, i).is_some_and(|r| r.1));
        let mut check = |scene: &mut Scene, name: &str, took: f64| {
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let damage = scene.take_damage();
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut px, w, h, part));
            let mut fresh_s = scene.canvas(w, h).expect("surface");
            fresh_s.canvas().clear(ground);
            scene.paint(fresh_s.canvas());
            let mut fresh = Vec::new();
            host::screen_pixels(&mut fresh_s, &mut fresh);
            let bad = px.chunks(4).zip(fresh.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            println!("{name:<28} {took:>6.1} ms  open {:<5} lit {:<8} shown {:<24} {bad} pixels differ", scene.popup_open(), format!("{:?}", lit(scene)), select(scene).1);
        };
        let timed = |f: &mut dyn FnMut()| {
            let t = std::time::Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        };
        let at = |r: skia_safe::Rect| (r.center_x(), r.center_y());
        let open = |scene: &mut Scene| {
            let (x, y) = at(select(scene).0);
            scene.pressed(x, y);
            scene.released(x, y);
        };
        let t = timed(&mut || open(&mut scene));
        check(&mut scene, "opened", t);
        let r2 = row(&scene, 2).unwrap_or_else(|| stop("the list did not open, or is shorter than three")).0;
        let t = timed(&mut || { scene.moved(at(r2).0, at(r2).1); });
        check(&mut scene, "pointer over row 2", t);
        for (name, code) in [("Down", 0x28u32), ("Down", 0x28), ("Up", 0x26), ("End", 0x23), ("Home", 0x24), ("PageDown", 0x22)] {
            let t = timed(&mut || { scene.key(code); });
            check(&mut scene, &format!("key {name}"), t);
        }
        let r1 = row(&scene, 1).expect("row 1").0;
        let t = timed(&mut || { let (x, y) = at(r1); scene.moved(x, y); scene.pressed(x, y); scene.released(x, y); });
        check(&mut scene, "row 1 clicked", t);
        let t = timed(&mut || open(&mut scene));
        check(&mut scene, "opened again", t);
        let t = timed(&mut || { let (x, y) = at(select(&scene).0); scene.pressed(x, y); scene.released(x, y); });
        check(&mut scene, "its select pressed: shut", t);
        open(&mut scene);
        check(&mut scene, "opened again", 0.0);
        let t = timed(&mut || { scene.wheel(w as f32 * 0.6, h as f32 * 0.5, 40.0); });
        check(&mut scene, "wheel outside: shut", t);
        open(&mut scene);
        check(&mut scene, "opened again", 0.0);
        let t = timed(&mut || { scene.key(0x1B); });
        check(&mut scene, "Escape: shut", t);
        open(&mut scene);
        let r0 = row(&scene, 0).expect("row 0").0;
        scene.moved(at(r0).0, at(r0).1);
        check(&mut scene, "opened, pointer over row 0", 0.0);
        let t = timed(&mut || { scene.key(0x28); scene.key(0x0D); });
        check(&mut scene, "Down, Enter: row 1 again?", t);
        return;
    }

    if let Some(k) = arg("--herotest", 3) {
        // The pointer drawn across the picture at the top of the first page as a hand
        // draws it, a move each 8 ms: the light around it follows. Each move timed, what
        // it costs to build the page again and to paint; then the screen as painted anew.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        scene.set_layers(std::env::var_os("FLIXUI_NOLAYER").is_none());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let mut clock = 1000.0;
        scene.hold_time(Some(clock));
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        scene.take_damage();
        let mut screen = Vec::new();
        host::screen_pixels(&mut surface, &mut screen);
        scene.prepare_layer(surface.canvas());
        let hero = scene.tree.nodes.iter().position(|n| n.el.id.as_deref() == Some("hero")).and_then(|n| scene.boxes.of.get(&n).copied()).map(|i| scene.on_screen(i)).expect("the picture");
        println!("picture at {:?}", (hero.left as i32, hero.top as i32, hero.right as i32, hero.bottom as i32));
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        let (mut built, mut painted, mut area) = (Vec::new(), Vec::new(), Vec::new());
        let steps = 40;
        for n in 0..=steps {
            let f = n as f32 / steps as f32;
            let (x, y) = (hero.left + hero.width() * (0.15 + 0.7 * f), hero.top + hero.height() * (0.3 + 0.4 * (f * 6.0).sin().abs()));
            clock += 8.0;
            scene.hold_time(Some(clock));
            let t = std::time::Instant::now();
            scene.moved(x, y);
            let moved = ms(t);
            if panel.dirty.take() {
                let r = std::time::Instant::now();
                let root = panel.render();
                let rendered = ms(r);
                scene.set(root);
                if n == steps / 2 {
                    println!("  move {n}: moved {moved:.2} ms, page built {rendered:.2} ms, set {:.2} ms", ms(r) - rendered);
                }
            }
            built.push(ms(t));
            scene.tick();
            let t = std::time::Instant::now();
            let damage = scene.take_damage();
            let pending = scene.layer_pending();
            area.push(damage.iter().chain(&pending).map(|r| r.width() * r.height()).sum::<f32>());
            let profiling = std::env::var_os("FLIXUI_ITEMS").is_some() && n == steps / 2;
            if profiling {
                flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
                println!("  move {n}: damage {:?}, layer {:?}", damage.iter().map(|r| (r.left as i32, r.top as i32, r.width() as i32, r.height() as i32)).collect::<Vec<_>>(), pending.iter().map(|r| (r.left as i32, r.top as i32, r.width() as i32, r.height() as i32)).collect::<Vec<_>>());
            }
            scene.paint_layer(surface.canvas(), &mut screen, w, h);
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut screen, w, h, part));
            painted.push(ms(t));
            if profiling {
                let all = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
                let mut sum: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
                for &(ms, i) in &all { *sum.entry(i).or_default() += ms; }
                let mut took: Vec<(f64, usize)> = sum.iter().map(|(&i, &ms)| (ms - scene.boxes.items[i].kids.iter().filter_map(|k| sum.get(k)).sum::<f64>(), i)).collect();
                took.sort_by(|a, b| b.0.total_cmp(&a.0));
                let names: Vec<String> = took.iter().take(8).map(|&(ms, i)| { let e = &scene.tree.nodes[scene.boxes.items[i].node].el; format!("{}{} {ms:.2}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>()) }).collect();
                println!("  most: {}; all {:.2} ms", names.join(", "), painted.last().unwrap());
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
        println!("built again: mean {:.2} ms, slowest {:.2}; painted: mean {:.2} ms, slowest {:.2}; {:.0} kpx a move", mean(&built), most(&built), mean(&painted), most(&painted), area.iter().sum::<f32>() / area.len() as f32 / 1e3);
        println!("the last half: painted mean {:.2} ms", mean(&painted[painted.len() / 2..]));
        let mut fresh = scene.canvas(w, h).expect("surface");
        fresh.canvas().clear(ground);
        scene.set_keeping(false);
        scene.paint(fresh.canvas());
        let mut px = Vec::new();
        host::screen_pixels(&mut fresh, &mut px);
        let off: Vec<u8> = px.iter().zip(screen.iter()).map(|(a, b)| a.abs_diff(*b)).collect();
        let bad = off.chunks(4).filter(|p| p.iter().any(|&d| d > 2)).count();
        println!("then: {bad} pixels differ by more than 2, at most {}", off.iter().copied().max().unwrap_or(0));
        if bad > 0 {
            if let Some(at) = off.chunks(4).position(|p| p.iter().any(|&d| d > 2)) {
                println!("    first at {},{}", at as i32 % w, at as i32 / w);
            }
        }
        return;
    }
    if let Some(k) = arg("--layertest", 3) {
        // The wheel as a hand turns it, in the window's way: what the page holds kept to
        // slide (the layer), notches gliding frame by frame, the pointer lighting what it
        // is on. Each frame timed; at each step the screen must look as all painted anew.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let layers = std::env::var_os("FLIXUI_NOLAYER").is_none();
        scene.set_layers(layers);
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let mut clock = 1000.0;
        scene.hold_time(Some(clock));
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        scene.take_damage();
        let mut screen = Vec::new();
        host::screen_pixels(&mut surface, &mut screen);
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        let t = std::time::Instant::now();
        let made = scene.prepare_layer(surface.canvas());
        println!("layer made: {made} in {:.1} ms, {:?}", ms(t), scene.layer_of());
        let (x, y) = (w as f32 * 0.6, h as f32 * 0.5);
        if std::env::var_os("FLIXUI_NOPOINT").is_none() {
            scene.moved(x, y);
        }
        let mut bad_total = 0;
        let frame = |scene: &mut Scene, panel: &Panel, surface: &mut skia_safe::Surface, screen: &mut Vec<u8>| -> f64 {
            let t = std::time::Instant::now();
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            let damage = scene.take_damage();
            if !scene.moving() && scene.take_unsettled() {
                scene.settle_layer();
            }
            scene.paint_layer(surface.canvas(), screen, w, h);
            scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, screen, w, h, part));
            ms(t)
        };
        let mut check = |scene: &Scene, screen: &Vec<u8>, name: &str, times: &[f64]| {
            let mut fresh = scene.canvas(w, h).expect("surface");
            fresh.canvas().clear(ground);
            scene.set_keeping(false);
            scene.paint(fresh.canvas());
            scene.set_keeping(true);
            let mut px = Vec::new();
            host::screen_pixels(&mut fresh, &mut px);
            let off: Vec<u8> = px.iter().zip(screen.iter()).map(|(a, b)| a.abs_diff(*b)).collect();
            let bad = off.chunks(4).filter(|p| p.iter().any(|&d| d > 2)).count();
            let most = off.iter().copied().max().unwrap_or(0);
            bad_total += bad;
            if let Some(dir) = std::env::var_os("FLIXUI_LAYERDUMP") {
                let save = |bytes: &[u8], what: &str| {
                    let img = skia_safe::images::raster_from_data(&skia_safe::ImageInfo::new((w, h), skia_safe::ColorType::BGRA8888, skia_safe::AlphaType::Premul, None), skia_safe::Data::new_copy(bytes), (w * 4) as usize).unwrap();
                    let png = img.encode(None, skia_safe::EncodedImageFormat::PNG, None).unwrap();
                    std::fs::write(std::path::Path::new(&dir).join(format!("{}-{what}.png", name.replace(' ', "_").replace(',', ""))), png.as_bytes()).unwrap();
                };
                save(screen, "layer");
                save(&px, "fresh");
            }
            let mut sorted = times.to_vec();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mean = if times.is_empty() { 0.0 } else { times.iter().sum::<f64>() / times.len() as f64 };
            println!("{name:28} {} frames: mean {mean:6.2} ms, slowest {:6.2}; {bad} pixels differ by more than 2, at most {most}", times.len(), sorted.last().copied().unwrap_or(0.0));
            if bad > 0 {
                if let Some(at) = off.chunks(4).position(|p| p.iter().any(|&d| d > 2)) {
                    println!("    first at {},{}", at as i32 % w, at as i32 / w);
                }
                if let Some(at) = off.chunks(4).position(|p| p.iter().any(|&d| d > 24)) {
                    let (x, y) = (at as i32 % w, at as i32 / w);
                    println!("    worst-ish at {x},{y}: fresh {:?} screen {:?} layer {:?}", &px[at * 4..at * 4 + 4], &screen[at * 4..at * 4 + 4], scene.layer_pixel(x, y));
                    let hits: Vec<String> = scene.hit(x as f32 + 0.5, y as f32 + 0.5).iter().take(5).map(|&n| { let e = &scene.tree.nodes[n].el; format!("{}{}{}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>(), e.get("pseudo").map(|p| format!("[{p}]")).unwrap_or_default()) }).collect();
                    println!("    under it: {}; moving: {}", hits.join(" < "), scene.moving());
                }
            }
        };
        if std::env::var_os("FLIXUI_LAYERCHECK").is_some() {
            // The layer as it was made, laid over what is under it, before anything slid.
            let mut made = screen.clone();
            scene.compose_layer(&mut made, w, h);
            check(&scene, &made, "as made", &[]);
        }
        let notch = 100.0 * scale;
        // (what, notches down, ms between them)
        let steps: Vec<(&str, f32, usize, f64)> = vec![("one notch down", 1.0, 1, 0.0), ("three notches, 60 ms apart", 1.0, 3, 60.0), ("five quick notches", 1.0, 5, 25.0), ("two notches up", -1.0, 2, 80.0), ("to the end", 1.0, 40, 30.0), ("back to the top", -1.0, 40, 30.0)];
        for (name, dir, count, apart) in steps {
            let mut times = Vec::new();
            let mut next_notch = clock;
            let mut sent = 0;
            loop {
                if sent < count && clock >= next_notch {
                    scene.wheel_notch(x, y, dir * notch);
                    sent += 1;
                    next_notch = clock + apart;
                }
                clock += 1000.0 / 60.0;
                scene.hold_time(Some(clock));
                scene.tick();
                times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
                if sent >= count && !scene.moving() {
                    times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
                    break;
                }
            }
            check(&scene, &screen, name, &times);
        }
        // The pointer on another card while the layer is kept, then the light moves along.
        let mut times = Vec::new();
        for n in 0..12 {
            scene.moved(x - 200.0 + n as f32 * 30.0, y - 120.0 + n as f32 * 18.0);
            clock += 1000.0 / 60.0;
            scene.hold_time(Some(clock));
            scene.tick();
            times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
        }
        while scene.moving() {
            clock += 1000.0 / 60.0;
            scene.hold_time(Some(clock));
            scene.tick();
            times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
        }
        check(&scene, &screen, "pointer moved over cards", &times);
        let mut times = Vec::new();
        for _ in 0..3 {
            scene.wheel_notch(x - 200.0 + 11.0 * 30.0, y - 120.0 + 11.0 * 18.0, notch);
            for _ in 0..4 {
                clock += 1000.0 / 60.0;
                scene.hold_time(Some(clock));
                scene.tick();
                times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
            }
        }
        while scene.moving() {
            clock += 1000.0 / 60.0;
            scene.hold_time(Some(clock));
            scene.tick();
            times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
        }
        times.push(frame(&mut scene, &panel, &mut surface, &mut screen));
        check(&scene, &screen, "down, lit again at rest", &times);
        println!("layer at the end: {:?}; {} pixels differed in all", scene.layer_of(), bad_total);
        if let Some(out) = std::env::var_os("FLIXUI_LAYERSHOT") {
            let img = skia_safe::images::raster_from_data(&skia_safe::ImageInfo::new((w, h), skia_safe::ColorType::BGRA8888, skia_safe::AlphaType::Premul, None), skia_safe::Data::new_copy(&screen), (w * 4) as usize).unwrap();
            let png = img.encode(None, skia_safe::EncodedImageFormat::PNG, None).unwrap();
            std::fs::write(out, png.as_bytes()).unwrap();
        }
        return;
    }
    if let Some(k) = arg("--scrolltime", 3) {
        // The page scrolled as the wheel glides it: a few pixels each frame (FLIXUI_STEP,
        // 6 by default), then jumps of a whole notch; how long each frame takes to paint
        // where it changed and to make the screen's pixels there.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        scene.take_damage();
        let mut screen = Vec::new();
        host::screen_pixels(&mut surface, &mut screen);
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        let step: f32 = std::env::var("FLIXUI_STEP").ok().and_then(|v| v.parse().ok()).unwrap_or(6.0);
        let (x, y) = (w as f32 * 0.6, h as f32 * 0.5);
        for (name, by, count) in [("glide", step * scale, 80), ("notch", 100.0 * scale, 12)] {
            let (mut times, mut area) = (Vec::new(), 0.0f32);
            let mut own: std::collections::HashMap<usize, f64> = Default::default();
            for n in 0..count {
                let by = if n >= count / 2 { -by } else { by };
                let t = std::time::Instant::now();
                scene.wheel(x, y, by);
                scene.moved(x, y);
                if panel.dirty.take() {
                    scene.set(panel.render());
                }
                let damage = scene.take_damage();
                area += damage.iter().map(|r| r.width() * r.height()).sum::<f32>();
                let profiling = std::env::var_os("FLIXUI_ITEMS").is_some();
                if profiling {
                    flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
                }
                let before = std::time::Instant::now();
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| {
                    let t = std::time::Instant::now();
                    host::canvas_pixels_in(c, &mut screen, w, h, part);
                    *own.entry(usize::MAX).or_default() += ms(t);
                });
                *own.entry(usize::MAX - 1).or_default() += ms(before);
                if profiling {
                    let all = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
                    let mut sum: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
                    for &(ms, i) in &all { *sum.entry(i).or_default() += ms; }
                    for (&i, &total) in &sum {
                        let kids: f64 = scene.boxes.items[i].kids.iter().filter_map(|k| sum.get(k)).sum();
                        *own.entry(i).or_default() += total - kids;
                    }
                }
                times.push(ms(t));
            }
            let mut took: Vec<(usize, f64)> = own.drain().collect();
            took.sort_by(|a, b| b.1.total_cmp(&a.1));
            for &(i, total) in took.iter().take(14) {
                let name = match i {
                    usize::MAX => "(to the screen's pixels)".to_string(),
                    i if i == usize::MAX - 1 => "(all painting)".to_string(),
                    i => { let it = &scene.boxes.items[i]; let n = &scene.tree.nodes[it.node]; let st = &n.style; format!("{}{}{} [{:.0}x{:.0}{}{}{}{}]", n.el.tag, n.el.id.as_ref().map(|d| format!("#{d}")).unwrap_or_default(), n.el.classes.iter().map(|c| format!(".{c}")).collect::<String>(), it.rect.width(), it.rect.height(), if st.backdrop.is_empty() { "" } else { " glass" }, if st.filters.is_empty() { "" } else { " filter" }, if st.shadows.iter().any(|s| s.blur > 0.0) { " shadow" } else { "" }, if st.mask.is_empty() { "" } else { " mask" }) }
                };
                println!("    {:7.2} ms a frame  {name}", total / count as f64);
            }
            let mut sorted = times.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mean = times.iter().sum::<f64>() / times.len() as f64;
            println!("{name:6} {by:6.1} px: mean {mean:.2} ms, middle {:.2}, slowest {:.2} ms; {:.0} kpx a frame", sorted[sorted.len() / 2], sorted[sorted.len() - 1], area / count as f32 / 1e3);
        }
        return;
    }
    if let Some(k) = arg("--keeptest", 3) {
        // What is kept and copied must look as what is painted anew.
        let (w, h, scale): (i32, i32, f32) = (k[0].parse().unwrap(), k[1].parse().unwrap(), k[2].parse().unwrap());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        let shot = |scene: &Scene| {
            let mut s = scene.canvas(w, h).expect("surface");
            s.canvas().clear(ground);
            scene.paint(s.canvas());
            let mut px = Vec::new();
            host::screen_pixels(&mut s, &mut px);
            px
        };
        scene.set_keeping(false);
        let fresh = shot(&scene);
        {
            // The same, painted 512 pixels lower: does Skia paint an edge alike wherever it is?
            let mut s = scene.canvas(w, h + 512).expect("surface");
            s.canvas().clear(ground);
            s.canvas().translate((0.0, 512.0));
            scene.paint(s.canvas());
            let mut px = Vec::new();
            host::screen_pixels(&mut s, &mut px);
            let lower = &px[(w * 512 * 4) as usize..];
            let bad = lower.chunks(4).zip(fresh.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            let most = lower.iter().zip(&fresh).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
            println!("painted 512 pixels lower: {bad} pixels differ by more than 2, at most {most}");
        }
        scene.set_keeping(true);
        for n in 1..=4 {
            let px = shot(&scene);
            let bad: Vec<(i32, i32)> = px.chunks(4).zip(fresh.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).map(|(i, _)| (i as i32 % w, i as i32 / w)).collect();
            println!("paint {n}: kept {:?}, {} pixels differ ({} of them together)", scene.held(), bad.len(), differing(&px, &fresh, w).1);
            if n == 4 {
                if let Some(out) = std::env::var_os("FLIXUI_KEEPDUMP") {
                    let raw: Vec<u8> = fresh.iter().chain(px.iter()).copied().collect();
                    std::fs::write(out, raw).unwrap();
                }
            }
            for &(x, y) in bad.iter().step_by((bad.len() / 6).max(1)) {
                let hits: Vec<String> = scene.hit(x as f32 + 0.5, y as f32 + 0.5).iter().take(4).map(|&n| { let e = &scene.tree.nodes[n].el; format!("{}{}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>()) }).collect();
                let at = ((y * w + x) * 4) as usize;
                println!("    at {x},{y}: kept {:?} fresh {:?} under {}", &px[at..at + 4], &fresh[at..at + 4], hits.join(" < "));
            }
        }
        return;
    }

    if let Some(b) = arg("--bench", 4) {
        // The window's work, without the window: the light around 20 times a second for
        // 15 seconds, what moves each frame while it moves, each painted where it changed
        // and made into the screen's pixels there. How much of a core it takes, each second.
        let (w, h, scale, secs): (i32, i32, f32, f64) = (b[0].parse().unwrap(), b[1].parse().unwrap(), b[2].parse().unwrap(), b[3].parse().unwrap());
        let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(ground);
        scene.paint(surface.canvas());
        scene.take_damage();
        let mut screen = Vec::new();
        host::screen_pixels(&mut surface, &mut screen);
        let started = std::time::Instant::now();
        let (mut next_tick, mut next_frame, mut second) = (0.0f64, 0.0f64, 1.0f64);
        let (mut busy, mut sets, mut frames, mut area) = (0.0f64, 0, 0, 0.0f32);
        let mut parts = [0.0f64; 4];
        let mut items: std::collections::HashMap<usize, (f64, usize)> = Default::default();
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        let mut diverged = false;
        loop {
            let now = started.elapsed().as_secs_f64() * 1e3;
            if now >= second * 1e3 {
                println!("{second:3.0}s  {:5.1}% of a core  ({sets} built, {frames} frames, {area:.0} px painted)  render {:.1} set {:.1} tick {:.1} paint {:.1} ms", busy / 10.0, parts[0], parts[1], parts[2], parts[3]);
                (busy, sets, frames, area) = (0.0, 0, 0, 0.0);
                parts = [0.0; 4];
                second += 1.0;
                if second > secs + 0.5 {
                    break;
                }
            }
            let work = std::time::Instant::now();
            if now >= next_tick {
                next_tick += 50.0;
                panel.animate(now, 0.0, true);
                if panel.dirty.take() {
                    let t = std::time::Instant::now();
                    let root = panel.render();
                    parts[0] += ms(t);
                    let t = std::time::Instant::now();
                    scene.set(root);
                    parts[1] += ms(t);
                    sets += 1;
                }
            }
            if scene.moving() && now >= next_frame {
                next_frame = now + 16.0;
                let t = std::time::Instant::now();
                scene.tick();
                parts[2] += ms(t);
                frames += 1;
            }
            let damage = scene.take_damage();
            if !damage.is_empty() {
                let profiling = std::env::var_os("FLIXUI_ITEMS").is_some() && now > 16000.0;
                if profiling {
                    flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
                }
                let t = std::time::Instant::now();
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut screen, w, h, part));
                parts[3] += ms(t);
                if profiling {
                    for (took, i) in flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default()) {
                        let e = items.entry(i).or_insert((0.0f64, 0usize));
                        e.0 += took;
                        e.1 += 1;
                    }
                }
                area += damage.iter().map(|r| r.width() * r.height()).sum::<f32>();
                if std::env::var_os("FLIXUI_WATCH").is_some() && !diverged {
                    let mut whole = scene.canvas(w, h).expect("surface");
                    whole.canvas().clear(ground);
                    scene.set_keeping(false);
                    scene.paint(whole.canvas());
                    scene.set_keeping(true);
                    let mut px = Vec::new();
                    host::screen_pixels(&mut whole, &mut px);
                    let bad: Vec<(i32, i32)> = screen.chunks(4).zip(px.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).map(|(i, _)| (i as i32 % w, i as i32 / w)).take(6).collect();
                    if !bad.is_empty() {
                        diverged = true;
                        println!("diverged at {now:.0} ms (built {sets}, frames {frames}) at {bad:?}; damage {:?}", damage.iter().map(|r| (r.left, r.top, r.right, r.bottom)).collect::<Vec<_>>());
                        let (bx, by) = bad[0];
                        let small = skia_safe::Rect::from_xywh(bx as f32 - 3.0, by as f32 - 3.0, 7.0, 7.0);
                        let mut again = Vec::new();
                        flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
                        scene.paint_parts(whole.canvas(), &[small], ground);
                        let painted = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
                        host::screen_pixels(&mut whole, &mut again);
                        let at = ((by * w + bx) * 4) as usize;
                        println!("   all {:?}, then a small part again {:?}, in parts {:?}", &px[at..at + 4], &again[at..at + 4], &screen[at..at + 4]);
                        let names: Vec<String> = painted.iter().map(|(_, i)| { let n = &scene.tree.nodes[scene.boxes.items[*i].node]; format!("{}{}", n.el.tag, n.el.classes.iter().map(|c| format!(".{c}")).collect::<String>()) }).collect();
                        println!("   painted in the small part: {}", names.join(" "));
                        for item in &scene.boxes.items {
                            let n = &scene.tree.nodes[item.node];
                            if bad.iter().any(|&(x, y)| { let (px, py) = (x as f32 + 0.5, y as f32 + 0.5); item.rect.left <= px && px < item.rect.right && item.rect.top <= py && py < item.rect.bottom }) && item.rect.width() < 600.0 {
                                println!("   over it: {}{} {:?} {:?}", n.el.tag, n.el.classes.iter().map(|c| format!(".{c}")).collect::<String>(), n.made, item.rect);
                            }
                        }
                    }
                }
            }
            busy += work.elapsed().as_secs_f64() * 1e3;
            let wake = if scene.moving() { next_tick.min(next_frame) } else { next_tick.min(second * 1e3) };
            let wait = (wake - started.elapsed().as_secs_f64() * 1e3).max(0.5);
            std::thread::sleep(std::time::Duration::from_secs_f64(wait / 1e3));
        }
        if !items.is_empty() {
            let mut all: Vec<_> = items.into_iter().collect();
            all.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
            println!("what took the time while only the dot breathed (with what is in each):");
            for (i, (took, times)) in all.into_iter().take(25) {
                let n = &scene.tree.nodes[scene.boxes.items[i].node];
                println!("  {took:8.2} ms  {times:4}x  {}{}{}", n.el.tag, n.el.id.as_deref().map(|d| format!("#{d}")).unwrap_or_default(), n.el.classes.iter().map(|c| format!(".{c}")).collect::<String>());
            }
        }
        // What was painted a part at a time must look as all of it painted again: first
        // as the page is styled now, then styled anew from the start.
        let (kept, pixels) = scene.held();
        println!("kept: {kept} pictures, {pixels} pixels ({:.1} MB)", pixels as f64 * 8.0 / 1048576.0);
        let all_of = |scene: &Scene| {
            let mut whole = scene.canvas(w, h).expect("surface");
            whole.canvas().clear(ground);
            scene.set_keeping(false);
            scene.paint(whole.canvas());
            scene.set_keeping(true);
            let mut px = Vec::new();
            host::screen_pixels(&mut whole, &mut px);
            px
        };
        let count = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
        let now_px = all_of(&scene);
        {
            // The same, through one part as large as the window: a clip of the whole.
            let mut whole = scene.canvas(w, h).expect("surface");
            whole.canvas().clear(ground);
            scene.paint_parts(whole.canvas(), &[skia_safe::Rect::from_wh(w as f32, h as f32)], ground);
            let mut px = Vec::new();
            host::screen_pixels(&mut whole, &mut px);
            println!("all of it vs one part as large: {} pixels differ by more than 2", count(&now_px, &px));
            for half in [skia_safe::Rect::from_ltrb(0.0, 0.0, w as f32, 300.0), skia_safe::Rect::from_ltrb(500.0, 0.0, w as f32, h as f32)] {
                scene.paint_parts(whole.canvas(), &[half], ground);
                host::screen_pixels(&mut whole, &mut px);
                println!("  after a part {:?} painted again: {} pixels differ", (half.left, half.top, half.right, half.bottom), count(&now_px, &px));
                let bad: Vec<(i32, i32)> = now_px.chunks(4).zip(px.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).map(|(i, _)| (i as i32 % w, i as i32 / w)).collect();
                println!("    {:?}", bad.iter().step_by((bad.len() / 16).max(1)).collect::<Vec<_>>());
            }
        }
        println!("painted in parts vs all of it as styled now: {} pixels differ by more than 2", count(&screen, &now_px));
        scene.rebuild();
        println!("moving after styled anew: {}", scene.moving());
        scene.take_damage();
        let whole_px = all_of(&scene);
        println!("as styled now vs styled anew: {} pixels differ by more than 2", count(&now_px, &whole_px));
        let differ = screen.chunks(4).zip(whole_px.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
        let (_, together) = differing(&screen, &whole_px, w);
        println!("painted in parts vs all again: {differ} pixels differ by more than 2 ({together} of them together)");
        for (i, (a, b)) in screen.chunks(4).zip(whole_px.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).take(12) {
            println!("  at {},{}: parts {:?} all {:?}", i as i32 % w, i as i32 / w, a, b);
        }
        return;
    }

    if let Some(shot) = arg("--shot", 4) {
        let (w, h, scale): (i32, i32, f32) = (shot[1].parse().unwrap(), shot[2].parse().unwrap(), shot[3].parse().unwrap());
        let started = std::time::Instant::now();
        // The scale is the screen's, but for FLIXUI_ZOOM=1, when it is the size of the words.
        scene.fine.set(scale >= 1.5 && std::env::var_os("FLIXUI_ZOOM").is_none());
        scene.resize(w as f32, h as f32, scale);
        scene.set(panel.render());
        scene.settle();
        if std::env::var_os("FLIXUI_ASYNC").is_some() {
            let asked = std::time::Instant::now();
            while !waiting.lock().unwrap().asked.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            println!("pictures drawn on the side in {:.0} ms; {} kept", asked.elapsed().as_secs_f64() * 1e3, waiting.lock().unwrap().ready.len());
            let again = std::time::Instant::now();
            scene.set(panel.render());
            scene.settle();
            println!("built again with them in {:.1} ms", again.elapsed().as_secs_f64() * 1e3);
        }
        // The page scrolled down so far (FLIX_SCROLL, in pixels of the page), as the browser's picture is.
        if let Some(down) = std::env::var("FLIX_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
            scene.wheel(w as f32 * 0.4, h as f32 * 0.5, down * scale);
            scene.take_damage();
        }
        // What a person does, a step at a time (--do), on a clock of its own.
        if let Some(from) = args.iter().position(|a| a == "--do") {
            let mut time = 10_000.0;
            scene.hold_time(Some(time));
            let mut at = (-5.0, -5.0);
            for step in args[from + 1..].iter().take_while(|a| !a.starts_with("--")) {
                let (what, with) = step.split_once(':').unwrap_or((step, ""));
                let number = |s: &str| s.parse::<f32>().unwrap_or_else(|_| stop(&format!("--do {step}: a number is missing")));
                match what {
                    "move" => {
                        let (x, y) = with.split_once(',').unwrap_or((with, ""));
                        at = (number(x) * scale, number(y) * scale);
                        scene.moved(at.0, at.1);
                    }
                    "press" => drop(scene.pressed(at.0, at.1)),
                    "release" => scene.released(at.0, at.1),
                    "wheel" => drop(scene.wheel_notch(at.0, at.1, number(with) * scale)),
                    "key" | "shift" => {
                        let code = number(with) as u32;
                        host::hold_keys(if what == "shift" { &[0x10] } else { &[] });
                        scene.key(code);
                        scene.key_up(code);
                        host::hold_keys(&[]);
                    }
                    "wait" => time += number(with) as f64,
                    "focus" => println!("focus {}", scene.focus_named()),
                    _ => stop(&format!("--do {step}: no such step")),
                }
                scene.hold_time(Some(time));
                scene.tick();
                if panel.dirty.take() {
                    scene.set(panel.render());
                }
            }
            scene.take_damage();
        }
        // A button clicked by its words (FLIXUI_CLICKTEXT), as a person presses it once.
        if let Ok(words) = std::env::var("FLIXUI_CLICKTEXT") {
            let found = scene.tree.nodes.iter().enumerate().find(|(k, n)| n.el.tag == "button" && scene.boxes.of.contains_key(k) && n.kids.iter().filter_map(|&t| scene.tree.nodes[t].el.text.clone()).collect::<String>() == words).map(|(k, _)| k);
            if let Some(n) = found {
                let r = scene.on_screen(scene.boxes.of[&n]);
                scene.pressed(r.center_x(), r.center_y());
                scene.released(r.center_x(), r.center_y());
                if panel.dirty.take() {
                    scene.set(panel.render());
                }
                scene.settle();
                scene.left();
                scene.take_damage();
                println!("clicked {words}");
            } else {
                println!("no button says {words}");
            }
        }
        // A color button clicked (FLIXUI_PICK, which one on the page): its card opens.
        if let Some(i) = std::env::var("FLIXUI_PICK").ok().and_then(|v| v.parse::<usize>().ok()) {
            let buttons: Vec<usize> = scene.tree.nodes.iter().enumerate().filter(|(k, n)| n.el.tag == "button" && n.el.classes.iter().any(|c| c == "color") && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect();
            let r = scene.on_screen(scene.boxes.of[&buttons[i]]);
            let t = std::time::Instant::now();
            scene.pressed(r.center_x(), r.center_y());
            scene.released(r.center_x(), r.center_y());
            if panel.dirty.take() {
                scene.set(panel.render());
            }
            scene.settle();
            scene.left();
            println!("card opened in {:.1} ms: open {}", t.elapsed().as_secs_f64() * 1e3, panel.picker_open());
            scene.take_damage();
        }
        // A select's list opened (FLIXUI_OPEN, which select on the page), as a press on it opens
        // it; a row lit (FLIXUI_LIT), as the pointer over it lights it.
        if let Some(i) = std::env::var("FLIXUI_OPEN").ok().and_then(|v| v.parse::<usize>().ok()) {
            let selects: Vec<usize> = scene.tree.nodes.iter().enumerate().filter(|(k, n)| n.el.tag == "select" && scene.boxes.of.contains_key(k)).map(|(k, _)| k).collect();
            let r = scene.on_screen(scene.boxes.of[&selects[i]]);
            let t = std::time::Instant::now();
            scene.pressed(r.center_x(), r.center_y());
            scene.released(r.center_x(), r.center_y());
            println!("list opened in {:.1} ms: open {}, windows {}", t.elapsed().as_secs_f64() * 1e3, scene.popup_open(), scene.tree.nodes.iter().filter(|n| n.el.get("pseudo") == Some("-internal-popup")).count());
            scene.left();
            if let Some(lit) = std::env::var("FLIXUI_LIT").ok() {
                let row = scene.tree.nodes.iter().position(|n| n.el.get("pseudo") == Some("-internal-option") && n.el.get("data-index") == Some(lit.as_str())).expect("row");
                let r = scene.on_screen(scene.boxes.of[&row]);
                let t = std::time::Instant::now();
                scene.moved(r.center_x(), r.center_y());
                println!("row lit in {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
            }
            scene.take_damage();
        }
        let laid = started.elapsed();
        let mut surface = scene.canvas(w, h).expect("surface");
        surface.canvas().clear(skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12));
        scene.paint(surface.canvas());
        let painted = started.elapsed();
        for _ in 0..2 {
            let again = std::time::Instant::now();
            scene.paint(surface.canvas());
            println!("painted again in {:.1} ms", again.elapsed().as_secs_f64() * 1e3);
        }
        if arg("--moves", 0).is_some() {
            // The light and the beam moved as the window moves them: each step styled, laid
            // out and painted where it changed; then all of it again, which must look the same.
            scene.take_damage();
            let ground = skia_safe::Color::from_rgb(0x0b, 0x0d, 0x12);
            let lights: usize = std::env::var("FLIXUI_LIGHTS").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
            let mut steps: Vec<(Option<(f32, f32)>, f32)> = (0..lights).map(|i| (Some((100.0 + (i % 4) as f32 * 266.0 + (i / 4) as f32 * 20.0, 80.0)), 0.0)).collect();
            steps.extend((0..12).map(|i| (Some((900.0, 80.0)), 30.0 + i as f32 * 0.7)));
            steps.push((None, 38.0));
            let mut took = Vec::new();
            let mut steps_px = Vec::new();
            host::screen_pixels(&mut surface, &mut steps_px);
            for (lit, beam) in steps {
                let started = std::time::Instant::now();
                {
                    let mut s = panel.state.borrow_mut();
                    s.lit = lit;
                    s.beam = beam;
                }
                scene.set(panel.render());
                let laid = started.elapsed();
                let damage = scene.take_damage();
                let profiling = arg("--profile", 0).is_some();
                if profiling {
                    flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
                }
                scene.paint_parts_then(surface.canvas(), &damage, ground, |c, part| host::canvas_pixels_in(c, &mut steps_px, w, h, part));
                if profiling {
                    let took = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
                    // Each element's own time: with what is in it, less what is in it.
                    let mut total: std::collections::HashMap<usize, f64> = Default::default();
                    for (ms, i) in &took {
                        *total.entry(*i).or_default() += ms;
                    }
                    let mut took: Vec<(f64, usize)> = total.iter().map(|(&i, &all)| {
                        let item = &scene.boxes.items[i];
                        let rooms = item.text.as_ref().map(|t| t.rooms.clone()).unwrap_or_default();
                        let inside: f64 = item.kids.iter().chain(rooms.iter()).filter_map(|k| total.get(k)).sum();
                        (all - inside, i)
                    }).collect();
                    took.sort_by(|a, b| b.0.total_cmp(&a.0));
                    let line: Vec<String> = took.iter().take(10).map(|(ms, i)| {
                        let node = &scene.tree.nodes[scene.boxes.items[*i].node];
                        format!("{}{} {ms:.2}", node.el.tag, node.el.classes.iter().map(|c| format!(".{c}")).collect::<String>())
                    }).collect();
                    println!("    {}", line.join(" | "));
                }
                let area: f32 = damage.iter().map(|r| r.width() * r.height()).sum();
                took.push((laid.as_secs_f64() * 1e3, (started.elapsed() - laid).as_secs_f64() * 1e3));
                println!("lit {lit:?} beam {beam:4.1}: built+styled+laid out {:.3} ms, painted {:.2} ms; {} rects, {:.0} px{}", laid.as_secs_f64() * 1e3, (started.elapsed() - laid).as_secs_f64() * 1e3, damage.len(), area, if scene.moving() { ", moving" } else { "" });
            }
            let n = took.len() as f64;
            println!("mean: built+styled+laid out {:.3} ms, painted {:.2} ms", took.iter().map(|t| t.0).sum::<f64>() / n, took.iter().map(|t| t.1).sum::<f64>() / n);
            if std::env::var_os("FLIXUI_REPEAT").is_some() {
                let hero = scene.boxes.items.iter().find(|i| !i.anonymous && scene.tree.nodes[i.node].el.classes.iter().any(|c| c == "hero")).map(|i| i.rect).unwrap();
                let dot = scene.boxes.items.iter().find(|i| scene.tree.nodes[i.node].style.animation.as_ref().is_some_and(|a| a.name == "breathe")).map(|i| { let n = &scene.tree.nodes[i.node]; println!("moving: {} {:?} {:?} {:?}", n.el.tag, n.el.classes, n.made, i.rect); i.rect }).unwrap();
                for (name, r) in [("dot", dot), ("hero", hero), ("strip", skia_safe::Rect::from_xywh(hero.left + 300.0, hero.top, 300.0, 5.0)), ("side", skia_safe::Rect::from_xywh(10.0, 300.0, 150.0, 100.0))] {
                    let times: Vec<String> = (0..5).map(|_| {
                        let t = std::time::Instant::now();
                        scene.paint_parts(surface.canvas(), &[r], ground);
                        format!("{:.2}", t.elapsed().as_secs_f64() * 1e3)
                    }).collect();
                    println!("{name} {:?}: {}", (r.left, r.top, r.width(), r.height()), times.join(" "));
                }
                flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
                scene.paint_parts(surface.canvas(), &[dot], ground);
                let mut took = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
                took.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (ms, i) in took.iter().take(16) {
                    let node = &scene.tree.nodes[scene.boxes.items[*i].node];
                    println!("  dot item {ms:8.3} ms {}{}{}", node.el.tag, node.el.classes.iter().map(|c| format!(".{c}")).collect::<String>(), if scene.boxes.items[*i].anonymous { " ~" } else { "" });
                }
                let t = std::time::Instant::now();
                surface.canvas().clear(ground);
                scene.paint(surface.canvas());
                println!("whole: {:.2}", t.elapsed().as_secs_f64() * 1e3);
            }
            let (kept, pixels) = scene.held();
            println!("kept: {kept} pictures, {pixels} pixels ({:.1} MB)", pixels as f64 * 8.0 / 1048576.0);
            for (n, whole, kw, kh) in scene.held_list() {
                let e = &scene.tree.nodes[n].el;
                println!("  {}{}{} {}: {kw}x{kh}", e.tag, e.id.as_deref().map(|d| format!("#{d}")).unwrap_or_default(), e.classes.iter().map(|c| format!(".{c}")).collect::<String>(), if whole { "with all in it" } else { "itself" });
            }
            scene.rebuild();
            scene.take_damage();
            let mut whole = scene.canvas(w, h).expect("surface");
            whole.canvas().clear(ground);
            scene.set_keeping(false);
            scene.paint(whole.canvas());
            scene.set_keeping(true);
            let mut whole_px = Vec::new();
            host::screen_pixels(&mut whole, &mut whole_px);
            let differ = steps_px.chunks(4).zip(whole_px.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).count();
            let most = steps_px.iter().zip(&whole_px).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
            let (_, together) = differing(&steps_px, &whole_px, w);
            println!("painted in steps vs all again: {differ} pixels differ by more than 2, at most {most} ({together} of them together)");
            let bad: Vec<(i32, i32)> = steps_px.chunks(4).zip(whole_px.chunks(4)).enumerate().filter(|(_, (a, b))| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2)).map(|(i, _)| (i as i32 % w, i as i32 / w)).collect();
            if !bad.is_empty() {
                let (l, t) = (bad.iter().map(|p| p.0).min().unwrap(), bad.iter().map(|p| p.1).min().unwrap());
                let (r, b) = (bad.iter().map(|p| p.0).max().unwrap(), bad.iter().map(|p| p.1).max().unwrap());
                println!("  within {l},{t} .. {r},{b}: {:?}", bad.iter().step_by((bad.len() / 12).max(1)).collect::<Vec<_>>());
                for &(x, y) in bad.iter().step_by((bad.len() / 4).max(1)) {
                    let hits: Vec<String> = scene.hit(x as f32 + 0.5, y as f32 + 0.5).iter().take(4).map(|&n| { let e = &scene.tree.nodes[n].el; format!("{}{}", e.tag, e.classes.iter().map(|c| format!(".{c}")).collect::<String>()) }).collect();
                    let at = ((y * w + x) * 4) as usize;
                    println!("    at {x},{y}: steps {:?} all {:?} under {}", &steps_px[at..at + 4], &whole_px[at..at + 4], hits.join(" < "));
                }
            }
        }
        if arg("--profile", 0).is_some() {
            flixui::paint::PROFILE.with(|p| *p.borrow_mut() = Some(Vec::new()));
            scene.paint(surface.canvas());
            let mut took = flixui::paint::PROFILE.with(|p| p.borrow_mut().take().unwrap_or_default());
            took.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (ms, i) in took.iter().take(25) {
                let item = &scene.boxes.items[*i];
                let node = &scene.tree.nodes[item.node];
                println!("{ms:8.2} ms  {}{}{} {:?}", if item.anonymous { "~" } else { "" }, node.el.tag, node.el.classes.iter().map(|c| format!(".{c}")).collect::<String>(), node.made);
            }
        }
        if let Some(out) = arg("--rects", 1) {
            // Every element where it is exactly, in the order of the page, to set beside Chromium's.
            fn walk(scene: &Scene, n: usize, body: bool, out: &mut Vec<String>) {
                let node = &scene.tree.nodes[n];
                if node.is_text() || node.made.is_some() || node.el.get("pseudo").is_some() {
                    return;
                }
                if body {
                    if let Some(&i) = scene.boxes.of.get(&n) {
                        let r = scene.bounding(i);
                        let name = format!("{}{}{}", node.el.tag, node.el.id.as_ref().map(|i| format!("#{i}")).unwrap_or_default(), node.el.classes.iter().map(|c| format!(".{c}")).collect::<String>());
                        out.push(format!("{{\"name\":{},\"x\":{:.3},\"y\":{:.3},\"w\":{:.3},\"h\":{:.3}}}", serde_json::to_string(&name).unwrap(), r.left, r.top, r.width(), r.height()));
                    }
                }
                let inside = body || node.el.tag == "body";
                for &k in &node.kids {
                    walk(scene, k, inside, out);
                }
            }
            let mut all = Vec::new();
            walk(&scene, 0, false, &mut all);
            std::fs::write(&out[0], format!("{{\"items\":[\n{}\n]}}", all.join(",\n"))).expect("write");
        }
        if let Some(what) = arg("--dump", 1) {
            for item in &scene.boxes.items {
                let node = &scene.tree.nodes[item.node];
                let name = format!("{}{}{}{}", node.el.tag, node.el.id.as_ref().map(|i| format!("#{i}")).unwrap_or_default(), node.el.classes.iter().map(|c| format!(".{c}")).collect::<String>(), if node.made.is_some() { "::made" } else { "" });
                if name.contains(what[0].as_str()) || (item.anonymous && what[0] == "text") {
                    println!("{}{name} {:?} exact ({:.2}, {:.2}, {:.2}x{:.2}) text={} display={:?} columns={:?}", if item.anonymous { "~" } else { "" }, (item.rect.left, item.rect.top, item.rect.width(), item.rect.height()), item.exact.left, item.exact.top, item.exact.width(), item.exact.height(), item.text.is_some(), node.style.display, node.style.columns);
                    if let Some(t) = &item.text {
                        let l = scene.fonts.lines(t.key);
                        let sk = scene.fonts.with(t.key, t.width, |p| p.get_line_metrics().iter().map(|m| (m.baseline as f32, m.height as f32, m.ascent as f32, m.descent as f32)).collect::<Vec<_>>());
                        println!("    lines {:?} drop {:.3} skia {:?}", l, scene.fonts.drop(t.key), sk);
                        let used = scene.fonts.with(t.key, t.width, |p| p.get_fonts().iter().map(|f| format!("{} {:.2}px {:?}", f.font.typeface().family_name(), f.font.size(), f.text_range)).collect::<Vec<_>>());
                        println!("    fonts {:?}", used);
                    }
                }
            }
        }
        let mut bytes = Vec::new();
        host::screen_pixels(&mut surface, &mut bytes);
        let shown = images::raster_from_data(&ImageInfo::new((w, h), ColorType::BGRA8888, AlphaType::Premul, None), Data::new_copy(&bytes), (w * 4) as usize).expect("picture");
        let png = shown.encode(None, EncodedImageFormat::PNG, None).expect("png");
        std::fs::write(&shot[0], png.as_bytes()).expect("write");
        println!("styled and laid out in {:.1} ms, painted in {:.1} ms; {} elements", laid.as_secs_f64() * 1e3, (painted - laid).as_secs_f64() * 1e3, scene.tree.nodes.len());
        return;
    }

    let dark = settings["theme"].as_str() != Some("light");
    let size = settings["windowSize"].as_u64().unwrap_or(100) as u32;
    let opened = (settings["windowWide"].as_u64().unwrap_or(1220) as u32, settings["windowTall"].as_u64().unwrap_or(840) as u32);
    let animate_panel = panel.clone();
    let animate: Rc<dyn Fn(f64, f64, bool) -> bool> = Rc::new(move |now, touched, front| animate_panel.animate(now, touched, front));
    let render_panel = panel.clone();
    let render: Rc<dyn Fn() -> El> = Rc::new(move || render_panel.render());
    scene.set(render());
    // A mode not known here opens no window: the window is only for --page alone.
    if let Some(other) = args.iter().find(|a| a.starts_with("--") && *a != "--page") {
        eprintln!("unknown mode {other}: no window opened");
        return;
    }
    host::run("Flix Desk", Page { scene, render, size: Rc::new(move || size), dark: Rc::new(move || dark), opened, sized: Rc::new(|_, _| {}), dirty: panel.dirty.clone(), animate, focused: Rc::new(|| {}), key: Rc::new(|_, _| false) });
}
