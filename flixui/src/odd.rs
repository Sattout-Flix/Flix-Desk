//! Odd input, which must never panic: the program is built to end on a panic, and the
//! taskbar, the clock and all would go with this window.
use crate::{panel::Panel, scene::Scene};
use serde_json::{json, Value};
use std::panic::{catch_unwind, AssertUnwindSafe};

const PAGES: [&str; 15] = ["home", "taskbar", "start", "notify", "settingsApp", "program", "battery", "explorer", "desk", "dock", "control", "notch", "mishmish", "about", "no such page"];

fn ui(path: &str) -> Option<Vec<u8>> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui").join(path)).ok()
}

fn defaults() -> Value {
    serde_json::from_str(include_str!("../../defaults.json")).unwrap()
}

fn sheet() -> String {
    ["desk/looks.css", "eyes.css", "style.css", "panel-start.css"].iter().map(|f| String::from_utf8(ui(f).unwrap()).unwrap()).collect::<Vec<_>>().join("\n")
}

fn panel(settings: Value) -> Panel {
    let panel = Panel::new(settings, "0".into());
    panel.state.borrow_mut().defaults = defaults();
    panel
}

/// Every place in the settings, groups and lists too.
fn places(v: &Value, at: String, out: &mut Vec<String>) {
    out.push(at.clone());
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| places(v, format!("{at}/{k}"), out)),
        Value::Array(a) => a.iter().take(1).for_each(|v| places(v, format!("{at}/0"), out)),
        _ => {}
    }
}

fn odd() -> Vec<Value> {
    vec![Value::Null, json!(""), json!("\u{202e}💧\u{0}ﷺ"), json!(-1), json!(1e300), json!(i64::MIN), json!(u64::MAX), json!([]), json!([null, 7, "", {}]), json!({}), json!(true), json!("ا".repeat(5000))]
}

/// Each value of the settings in turn as something it never is, on every page.
#[test]
fn settings_of_any_kind_are_drawn() {
    let mut all = Vec::new();
    places(&defaults(), String::new(), &mut all);
    let work = std::sync::Mutex::new(all.split_off(1));
    let bad = std::sync::Mutex::new(std::collections::BTreeSet::new());
    std::thread::scope(|t| {
        for _ in 0..8 {
            t.spawn(|| {
                while let Some(place) = { let next = work.lock().unwrap().pop(); next } {
                    for v in odd() {
                        drawn_with(&place, &v).into_iter().for_each(|b| { bad.lock().unwrap().insert(b); });
                    }
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{} panic:\\n{}", bad.len(), bad.into_iter().take(40).collect::<Vec<_>>().join("\\n"));
}

/// The pages that panic with this value there.
fn drawn_with(place: &str, v: &Value) -> Vec<String> {
    let mut s = defaults();
    *s.pointer_mut(place).unwrap() = v.clone();
    crate::app::mend(&mut s, &defaults());
    // A page's tabs, where the place is of that page; else the first of them.
    let of = |page: &str, tabs: &'static [&'static str]| if place.starts_with(&format!("/{page}")) { tabs } else { &tabs[..1] };
    let mut bad = Vec::new();
    for page in PAGES {
        let tabs = match page {
            "desk" => of(page, &["", "clock", "date", "prayers", "reminders", "hadith", "verse", "quran", "nonsense"]),
            "notch" => of(page, &["place", "look", "small", "pages", "notice", "keys", "music", "timer", "water", "shelf", "tasks", "calendar", "prayers", "control", "dhikr", "remind", "weather", "nonsense"]),
            "mishmish" => of(page, &["", "clothes", "does", "nonsense"]),
            _ => &[""],
        };
        for tab in tabs {
            let drawn = catch_unwind(AssertUnwindSafe(|| {
                let p = panel(s.clone());
                {
                    let mut state = p.state.borrow_mut();
                    state.page = page.into();
                    match page {
                        "desk" => state.desk_item = tab.to_string(),
                        "notch" => state.notch_tab = tab.to_string(),
                        "mishmish" => state.friend_tab = tab.to_string(),
                        _ => {}
                    }
                }
                p.render();
            }));
            if drawn.is_err() {
                bad.push(format!("{page} {tab}: {place} = {}", v.to_string().chars().take(30).collect::<String>()));
            }
        }
    }
    bad
}

/// Pages in windows of any size, with no letters, no sheet and no pictures; then pressed,
/// typed in and scrolled all over.
#[test]
fn windows_of_any_size_are_drawn() {
    let whole = sheet();
    for (css, bytes) in [(whole.as_str(), None), ("", None), ("}{ a { width: calc(; } @media (", None), (whole.as_str(), Some(vec![1u8, 2, 3]))] {
        for page in ["home", "desk", "dock", "taskbar"] {
            let bytes = bytes.clone();
            let fonts: Vec<(&str, &[u8])> = if css.is_empty() { vec![] } else { vec![("Archivo", b"not a font")] };
            let mut scene = Scene::new(css, &fonts, move |_| bytes.clone());
            let p = panel(defaults());
            p.state.borrow_mut().page = page.into();
            for (w, h, scale) in [(0.0, 0.0, 1.0), (1.0, 1.0, 5.0), (300.0, 20.0, 0.5), (4000.0, 90.0, 3.0), (980.0, 640.0, 1.0)] {
                scene.resize(w, h, scale);
                scene.set(p.render());
                scene.settle();
                let mut surface = crate::host::canvas_for((w as i32).max(1), (h as i32).max(1)).unwrap();
                scene.paint(surface.canvas());
                for (x, y) in [(-1.0, -1.0), (f32::NAN, 5.0), (w / 2.0, h / 2.0), (w * 0.8, h * 0.4), (1e9, 1e9)] {
                    scene.moved(x, y);
                    scene.pressed(x, y);
                    for unit in [0x41, 0xd83d, 0xd83d, 0xdca7, 0xdca7, 0, 0xffff] {
                        scene.typed(unit);
                    }
                    for key in [0x08, 0x2e, 0x25, 0x27, 0x26, 0x28, 0x24, 0x23, 0x0d, 0x1b] {
                        scene.key(key);
                    }
                    scene.released(x, y);
                    scene.wheel(x, y, 1e9);
                    scene.wheel(x, y, -1e9);
                    if p.dirty.take() {
                        scene.set(p.render());
                    }
                    let damage = scene.take_damage();
                    scene.paint_parts(surface.canvas(), &damage, skia_safe::Color::BLACK);
                }
            }
        }
    }
}
