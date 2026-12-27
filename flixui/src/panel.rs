//! Flix Desk's settings window, as ui/index.html and ui/app.js build it: the
//! frame, the side with its pages, and the first page. The same classes, so
//! that the same sheet styles it.
use crate::dom::{h, El};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// The words of the window, Arabic and English, as app.js has them.
const WORDS: &[(&str, &str, &str)] = &[
    ("home", "الرئيسية", "Home"),
    ("taskbar", "شريط المهام", "Taskbar"),
    ("start", "قائمة ابدأ", "Start menu"),
    ("notify", "الإشعارات", "Notifications"),
    ("settingsApp", "إعدادات ويندوز", "Windows Settings"),
    ("explorer", "مستكشف الملفات", "File Explorer"),
    ("program", "البرنامج", "Program"),
    ("battery", "البطاريات", "Batteries"),
    ("desk", "سطح المكتب", "Desktop"),
    ("dock", "شريط الأيقونات", "Dock"),
    ("control", "لوحة التحكم", "Control center"),
    ("notch", "نوتشي", "Notchi"),
    ("mishmish", "مشمش", "Mishmish"),
    ("about", "حول", "About"),
    ("about.by", "من صنع فليكس", "Made by Flix"),
    ("size", "حجم شريط المهام", "Taskbar size"),
    ("glass", "شفافية شريط المهام", "Taskbar transparency"),
    ("home.eyebrow", "شكل ويندوز من مكان واحد", "Your Windows' look, in one place"),
    ("home.real", "شريط المهام بحجمه الحقيقي", "Your taskbar at its real size"),
    ("lead.ok", "كل شيء يعمل. أي تغيير يُطبَّق فورًا.", "Everything is on. Changes apply right away."),
    ("lead.some", "أحد الأقسام يحتاج انتباهك، انظر حالته في الأسفل.", "One part needs your attention. See its status below."),
    ("lead.off", "كل الأقسام مطفأة، وويندوز بشكله الأصلي.", "Every part is off. Windows has its own look."),
    ("stat.size", "ارتفاع شريط المهام", "Taskbar height"),
    ("stat.glass", "خلفية شريط المهام", "Taskbar background"),
    ("stat.radius", "تدوير الإشعارات", "Notification corners"),
    ("st.on", "يعمل", "On"),
    ("st.off", "مطفأ", "Off"),
    ("st.waiting", "جاهز، يعمل عند أول فتح", "Ready. Starts when you open it"),
    ("st.starting", "جارٍ التشغيل…", "Starting…"),
    ("st.failed", "لم يعمل، ستُعاد المحاولة بعد دقيقة", "Didn't start. Tries again in a minute"),
    ("st.conflict", "برنامج آخر يعدّل القسم نفسه. أغلقه أولًا", "Another program is styling this part. Close it first"),
    ("st.symbols", "جارٍ تنزيل ملف من مايكروسوفت يناسب نسخة ويندوز لديك", "Downloading a file from Microsoft for your version of Windows"),
    ("st.symbolsError", "تعذّر تنزيل ملف من مايكروسوفت. تحقق من الإنترنت", "Couldn't download a file from Microsoft. Check your internet"),
    ("st.paused", "أوقفته لأن ويندوز أُغلق أكثر من مرة وهو يعمل", "Turned off because Windows kept closing while it was on"),
    ("m.clear", "شفاف", "Clear"),
    ("m.acrylic", "مضبب", "Frosted"),
    ("m.normal", "عادي", "Windows"),
    ("accent", "لون البرنامج", "Color of the program"),
    ("c.orange", "برتقالي", "Orange"),
    ("c.blue", "أزرق", "Blue"),
    ("c.yellow", "أصفر", "Yellow"),
    ("c.green", "أخضر", "Green"),
    ("c.purple", "بنفسجي", "Purple"),
    ("c.red", "أحمر", "Red"),
    ("c.own", "لون من اختيارك", "A color of your own"),
    ("i.clock", "الساعة", "Clock"),
    ("i.date", "التاريخ", "Date"),
    ("i.prayers", "مواقيت الصلاة", "Prayer times"),
    ("i.reminders", "الأذكار والمناسبات", "Adhkar, days"),
    ("i.verse", "الآية", "Verse"),
    ("i.hadith", "الحديث", "Hadith"),
];

/// The icons, as app.js and the panel-*.js files have them.
const ICONS: &[(&str, &str)] = &[
    ("home", r#"<path d="M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z"/>"#),
    ("taskbar", r#"<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 15.5h18M8 17.8h.01M12 17.8h.01M16 17.8h.01"/>"#),
    ("size", r#"<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 15.5h18M12 12V7M9.8 9.2L12 7l2.2 2.2"/>"#),
    ("glass", r#"<path d="M12 3.5c3.6 4 5.5 7 5.5 9.8a5.5 5.5 0 0 1-11 0c0-2.8 1.9-5.8 5.5-9.8z"/><path d="M9.300 13.500a2.700 2.700 0 0 0 2.700 2.700"/>"#),
    ("start", r#"<path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"/>"#),
    ("notify", r#"<path d="M6 16V11a6 6 0 0 1 12 0v5l1.500 2h-15zM10 20.500h4"/>"#),
    ("settingsApp", r#"<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>"#),
    ("explorer", r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.500h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#),
    ("program", r#"<circle cx="12" cy="12" r="3.200"/><path d="M12 3v2.600M12 18.400V21M3 12h2.600M18.400 12H21M5.600 5.600l1.900 1.900M16.500 16.500l1.900 1.900M18.400 5.600l-1.900 1.900M7.500 16.500l-1.900 1.900"/><circle cx="12" cy="12" r="6.400"/>"#),
    ("battery", r#"<rect x="2.500" y="7.500" width="16.500" height="9" rx="2.500"/><path d="M21.500 10.800v2.400M6 10.500v3M9.200 10.500v3M12.400 10.500v3"/>"#),
    ("laptop", r#"<rect x="4.500" y="5" width="15" height="10.500" rx="2"/><path d="M2.500 19h19"/>"#),
    ("mouse", r#"<rect x="6.500" y="3" width="11" height="18" rx="5.500"/><path d="M6.500 10h11M12 3v7"/>"#),
    ("keyboard", r#"<rect x="2.500" y="6.500" width="19" height="11" rx="2.500"/><path d="M6 10h.01M9 10h.01M12 10h.01M15 10h.01M18 10h.01M8 14h8"/>"#),
    ("headset", r#"<path d="M4 15v-3a8 8 0 0 1 16 0v3"/><rect x="3" y="13.500" width="4.500" height="6.500" rx="1.800"/><rect x="16.500" y="13.500" width="4.500" height="6.500" rx="1.800"/>"#),
    ("controller", r#"<rect x="2.500" y="6.500" width="19" height="11" rx="5.500"/><path d="M8 10v4M6 12h4M15 13.300h.01M17.500 10.700h.01"/>"#),
    ("other", r#"<rect x="3" y="8" width="16" height="8" rx="2.500"/><path d="M21.500 10.800v2.400M12 9.800l-2.200 2.700h3.400L11 15"/>"#),
    ("radius", r#"<path d="M4 20V12a8 8 0 0 1 8-8h8"/>"#),
    ("desk", r#"<rect x="3" y="4" width="18" height="13" rx="2.500"/><path d="M9 21h6M12 17v4M12 8v2.800l1.900 1.100"/>"#),
    ("clock", r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.300 2"/>"#),
    ("date", r#"<rect x="4" y="5" width="16" height="15" rx="2.500"/><path d="M4 10h16M8.500 3v4M15.500 3v4"/>"#),
    ("prayers", r#"<path d="M12 3c2.500 2 4 3.800 4 5.600a4 4 0 0 1-8 0C8 6.800 9.500 5 12 3z"/><path d="M5 21v-6.500a7 7 0 0 1 14 0V21M3 21h18M10 21v-3a2 2 0 0 1 4 0v3"/>"#),
    ("reminders", r#"<path d="M21 13A9 9 0 1 1 11 3a7 7 0 0 0 10 10z"/>"#),
    ("verse", r#"<path d="M12 6.500C10 5 7 4.500 4 5v13c3-.5 6 0 8 1.500 2-1.500 5-2 8-1.500V5c-3-.5-6 0-8 1.500z"/><path d="M12 6.500v13"/>"#),
    ("hadith", r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3z"/><path d="M9 9h6M9 13h6M5 17a3 3 0 0 1 3-3h11"/>"#),
    ("dock", r#"<rect x="2.500" y="13" width="19" height="7" rx="2.500"/><path d="M6.500 16.500h.01M10.200 16.500h.01M13.800 16.500h.01M17.500 16.500h.01M12 4v5M9.800 7L12 9.200 14.200 7"/>"#),
    ("control", r#"<rect x="3.500" y="4" width="17" height="6.500" rx="3.250"/><circle cx="7" cy="7.250" r="1"/><rect x="3.500" y="13.500" width="17" height="6.500" rx="3.250"/><circle cx="17" cy="16.750" r="1"/>"#),
    ("notch", r#"<rect x="3" y="4.500" width="18" height="14.500" rx="2.500"/><path d="M8 4.500V6.300a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V4.500z" fill="currentColor"/>"#),
    ("mishmish", r#"<path d="M12 5.200c4.800 0 8 3.300 8 7.900 0 4.400-3.200 7.200-8 7.200s-8-2.800-8-7.200c0-4.600 3.200-7.900 8-7.900zM12 5.200c-.3-1.700.9-2.900 2.300-2.500 1.200.4 1.100 1.900 0 1.900"/><path d="M9 12.300v1M15 12.300v1M10.500 15.800c.9.800 2.100.8 3 0"/>"#),
    ("about", r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>"#),
];

pub(crate) const PAGES: &[&str] = &["home", "taskbar", "start", "notify", "settingsApp", "explorer", "battery", "desk", "dock", "control", "notch", "mishmish", "program", "about"];
const DESK_ITEMS: &[&str] = &["clock", "date", "prayers", "reminders", "verse", "hadith"];
/// The parts that switch on and off: the name, its page, its settings, whose state it shows.
const PARTS: &[(&str, &str, &str, &str)] = &[
    ("size", "taskbar", "taskbar", "taskbar"),
    ("glass", "taskbar", "glass", "taskbar"),
    ("start", "start", "start", "start"),
    ("notify", "notify", "notify", "notify"),
    ("settingsApp", "settingsApp", "settingsApp", "settingsApp"),
    ("explorer", "explorer", "explorer", "explorer"),
    ("battery", "battery", "battery", "battery"),
    ("desk", "desk", "desk", "desk"),
    ("dock", "dock", "dock", "dock"),
    ("control", "control", "control", "control"),
    ("notch", "notch", "notch", "notch"),
    ("mishmish", "mishmish", "mishmish", "mishmish"),
];

/// What the window shows: the settings, how each part does, and where one is.
pub struct State {
    pub settings: Value,
    /// As the program's `status` gives them: "taskbar" → "on", "notify" → "starting".
    pub states: HashMap<String, String>,
    pub version: String,
    pub page: String,
    /// Where the pointer last was over the picture, in its pixels: its rim is lit there.
    pub lit: Option<(f32, f32)>,
    /// How far the light has gone around the picture, in percent.
    pub beam: f32,
    /// The words of the page, as app.js and the panel-*.js files have them.
    pub words: Rc<crate::words::Words>,
    /// The settings the program comes with, for "back to the original look".
    pub defaults: Value,
    /// What is open of what opens and closes (<details>), by its name.
    pub open: std::collections::HashSet<String>,
    /// Whether the program starts with Windows, and whether it was installed, as `load` tells.
    pub autostart: bool,
    pub installed: bool,
    /// The real Start menu is held open (src/hold.rs), to see each change on it.
    pub held: bool,
    /// The piece of the desktop whose settings are shown.
    pub desk_item: String,
    /// What the desktop keeps for itself: favorites, the khatma.
    pub kept: Value,
    /// The screens, as `load` tells them: each name, whether it is the main one, its size.
    pub screens: Vec<Screen>,
    /// The devices whose batteries are read, as the program's status tells them.
    pub devices: Vec<Device>,
    /// The dock's icon whose settings are open, by its place; -1 for none.
    pub dock_item: i64,
    /// What was taken off the dock last, and where it was, to put it back.
    pub dock_gone: Option<(usize, Value)>,
    /// Which tab of Notchi's page is open.
    pub notch_tab: String,
    /// Which tab of Mishmish's page is open, and which piece of its clothes.
    pub friend_tab: String,
    pub friend_piece: String,
    /// All it can wear, as the host tells it (friend_wardrobe); null until then.
    pub wardrobe: Value,
    /// The word at the foot of the window: what it says, whether something went wrong,
    /// whether it shows, and since when (set at the next tick).
    pub toast: (String, bool, bool, Option<f64>),
    /// How it is now, as the host tells it (friend_state); null while it is away.
    pub friend_now: Value,
    /// The card to choose a color in, while it is open (src/picker.rs).
    pub picker: Option<crate::picker::Picker>,
    /// The button pressed once of what cannot be taken back, asking to be pressed again; since when.
    pub sure: Option<(String, Option<f64>)>,
    /// The city being typed, and the towns found for it.
    pub city: Option<crate::desk::City>,
    /// A rule was just added: its first field takes the focus.
    pub rule_new: bool,
    /// The keys of Notchi that wait to be pressed: which.
    pub key_wait: Option<String>,
    /// A dock icon in the hand; and whether the button went up after a drag, so its click is none.
    pub dock_drag: Option<crate::dock::DockDrag>,
    pub dock_dragged: bool,
    /// Files dragged over the window: where among the dock's icons their place is (dockFiles).
    pub dock_files: Option<usize>,
    /// A new version: found, coming, being installed, or what went wrong (panel-update.js).
    pub up: crate::program::Update,
    /// Buttons that wait for what they asked, as get_icue: by name.
    pub busy: std::collections::HashSet<String>,
    /// The words' size shown while it changes by the keys, and since when (set at the next tick).
    pub win_now: Option<(u32, Option<f64>)>,
    /// The clocks the program draws, for a time and two colors: what for, and their pictures.
    pub arts: Option<(String, Vec<String>)>,
    /// What is new, open over the window (news()): since when it goes, if it goes.
    pub news: Option<crate::news::News>,
    /// The screen whose batteries are arranged, by its name (seatOf); "" for the first.
    pub seat_of: String,
    /// The account or the power button in the hand, in the small picture of the Start menu.
    pub menu_drag: Option<crate::pages::MenuDrag>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    pub name: String,
    pub primary: bool,
    pub width: i64,
    pub height: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub kind: String,
    pub name: String,
    pub percent: i64,
    pub charging: bool,
}

/// The window's state, shared with what is clicked in it.
#[derive(Clone)]
pub struct Panel {
    pub state: Rc<RefCell<State>>,
    /// Set when something was done that the page shows: it is built again.
    pub dirty: Rc<Cell<bool>>,
    /// Called with the settings after something was changed in them.
    pub save: Rc<dyn Fn(&Value)>,
    /// When something was last changed here: what the program answers just after may be from before.
    pub(crate) edited: Rc<Cell<Option<std::time::Instant>>>,
    pub close: Rc<dyn Fn()>,
    pub minimize: Rc<dyn Fn()>,
    /// Asks the program to do something, as invoke() does: its name and what it needs.
    pub act: Rc<dyn Fn(&str, Value)>,
    /// The same, awaited: what it answers is told on this thread when it comes ("later",
    /// with { ms }, answers after that long, as setTimeout).
    pub asked: Rc<dyn Fn(&str, Value, crate::program::Answer)>,
    /// Whether a picture the host draws (Mishmish's) is ready to show; when not,
    /// it is asked for, and the page is built again once it is. Until then the
    /// element has no src, as in the page.
    pub ready: Rc<dyn Fn(&str) -> bool>,
    /// The large picture of Mishmish shown last: it stays until the next one is ready.
    pub(crate) friend_shown: Rc<RefCell<String>>,
    /// The color buttons counted as the page is built: which one opened the card.
    pub(crate) colors: Rc<Cell<usize>>,
    /// Reads a file of the page (ui/), as the page loads a script it needs.
    pub read: Rc<dyn Fn(&str) -> Option<String>>,
    /// The Quran's suras and verses, once read (desk/quran.js).
    pub(crate) quran: Rc<RefCell<Option<Rc<crate::desk::Quran>>>>,
    /// What the program's clocks were last asked for, so that they are asked once.
    pub(crate) arts_asked: Rc<RefCell<String>>,
    /// What each version added (dots.rs), once read; and which of it is shown where one is.
    pub(crate) added: Rc<std::cell::OnceCell<Vec<crate::dots::Added>>>,
    pub(crate) shown: Rc<RefCell<Vec<String>>>,
}

/// Each ready-made color of the program, as --a of style.css has it: the card opens with it.
const TONES: [(&str, [u8; 3]); 6] = [("orange", [255, 122, 0]), ("blue", [47, 125, 246]), ("yellow", [245, 184, 0]), ("green", [32, 178, 84]), ("purple", [139, 92, 246]), ("red", [238, 51, 68])];

/// The colors that go with a color of the person's own, as accentOn of ui/accent.js gives them
/// to an element: each variable and its value. None for a ready-made color, which the sheet
/// has. `notch`: Notchi has only --a and --a2, as colors.
pub fn accent_vars(accent: &str, notch: bool) -> Vec<(&'static str, String)> {
    if accent.len() != 7 {
        return Vec::new();
    }
    let (true, Some(rgb)) = (accent[..].bytes().skip(1).all(|b| b.is_ascii_hexdigit()), crate::picker::rgb_of(accent)) else { return Vec::new() };
    // toHsl
    let [r, g, b] = rgb.map(|v| v as f64 / 255.0);
    let (top, low) = (r.max(g).max(b), r.min(g).min(b));
    let (d, mut l) = (top - low, (top + low) / 2.0);
    let h = if d == 0.0 { 0.0 } else if top == r { (g - b) / d % 6.0 } else if top == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    let (h, s) = ((h * 60.0 + 360.0) % 360.0, if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) });
    let round = |n: f64| (n + 0.5).floor();
    let to_rgb = |h: f64, s: f64, l: f64| [0.0, 8.0, 4.0].map(|n: f64| {
        let k = (n + h / 30.0) % 12.0;
        round(255.0 * (l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0)))
    });
    // How bright it is to the eye: words on it can be read, and it is seen on the dark window.
    let at = |l: f64| {
        let part = |v: f64| { let v = v / 255.0; if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
        let [r, g, b] = to_rgb(h, s, l);
        part(r) * 0.2126 + part(g) * 0.7152 + part(b) * 0.0722
    };
    while at(l) < 0.13 && l < 0.95 {
        l += 0.01;
    }
    while at(l) > 0.55 && l > 0.05 {
        l -= 0.01;
    }
    let mut light = (l + 0.15).min(0.9);
    while at(light) > 0.72 && light > l {
        light -= 0.01;
    }
    let numbers = |c: [f64; 3]| format!("{} {} {}", c[0], c[1], c[2]);
    let color = |c: [f64; 3]| format!("rgb({} {} {})", c[0], c[1], c[2]);
    let (a, a2) = (to_rgb(h, s, l), to_rgb(h, s, light));
    if notch {
        return vec![("--a", color(a)), ("--a2", color(a2))];
    }
    let (dark, warm) = (at(l) > 0.36, h < 70.0 || h > 320.0);
    let sky = |by: f64, l: f64| to_rgb((h + if warm { -by } else { by * 0.4 } + 360.0) % 360.0, s * 0.6, l);
    vec![
        ("--a", numbers(a)),
        ("--a2", numbers(a2)),
        ("--high", color(to_rgb(h, s, light.min(l + 0.09)))),
        ("--low", color(to_rgb(h, s, l * 0.74))),
        ("--pale", color(to_rgb(h, s, 0.88))),
        ("--on", color(if dark { to_rgb(h, s * 0.8, 0.08) } else { [255.0; 3] })),
        ("--ink", numbers(if dark { to_rgb(h, s, 0.85) } else { to_rgb(h, s, 0.16) })),
        ("--sky", numbers(sky(45.0, 0.3))),
        ("--sky-2", numbers(sky(80.0, 0.2))),
        ("--turn", format!("{}deg", round(h - 29.0))),
        ("--full", format!("{:.2}", (s * 1.15).min(1.0))),
    ]
}

/// Sets what is at this place in the settings. What stands in the way and holds nothing
/// (a word or a number where a part should be) is replaced, never a panic.
pub(crate) fn set(v: &mut Value, path: &[&str], to: Value) {
    let mut at = v;
    for &k in path {
        if !at.is_object() {
            *at = serde_json::json!({});
        }
        at = &mut at[k];
    }
    *at = to;
}

/// Gives what is missing of the parts and lists of the settings, or is of another kind, as it
/// comes with the program: what is changed inside them is then there to be changed. A single
/// value stays as it is.
pub(crate) fn shaped(v: &mut Value, d: &Value) {
    match d {
        Value::Object(parts) => {
            if !v.is_object() {
                *v = d.clone();
            }
            for (k, part) in parts.iter().filter(|(_, p)| p.is_object() || p.is_array()) {
                shaped(&mut v[k.as_str()], part);
            }
        }
        Value::Array(_) if !v.is_array() => *v = d.clone(),
        _ => {}
    }
}

thread_local! {
    /// The icons as the page's files have them, read when the window begins.
    static PAGE_ICONS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// The icons of the page, from its files (`words::icons_from_js`).
pub fn set_icons(icons: HashMap<String, String>) {
    PAGE_ICONS.with(|i| *i.borrow_mut() = icons);
}

pub(crate) fn icon(k: &str) -> String {
    let inner = PAGE_ICONS.with(|i| i.borrow().get(k).cloned()).unwrap_or_else(|| ICONS.iter().find(|i| i.0 == k).map_or("", |i| i.1).to_string());
    format!(r#"<svg viewBox="0 0 24 24">{inner}</svg>"#)
}

impl State {
    pub(crate) fn en(&self) -> bool {
        self.settings["lang"].as_str() == Some("en")
    }

    pub fn t(&self, k: &str) -> String {
        if k == "mishmish" {
            if let Some(name) = self.settings["mishmish"]["name"].as_str().filter(|n| !n.is_empty()) {
                return name.to_string();
            }
        }
        if let Some(w) = self.words.get(k, self.en()) {
            return w.to_string();
        }
        WORDS.iter().find(|w| w.0 == k).map_or(k.to_string(), |w| (if self.en() { w.2 } else { w.1 }).to_string())
    }

    /// A sentence of the page's with what goes in it.
    pub fn tn(&self, k: &str, args: &[&str]) -> String {
        self.words.say(k, self.en(), args).unwrap_or_else(|| self.t(k))
    }

    /// The color of the program now, as #rrggbb.
    pub(crate) fn accent_now(&self) -> String {
        match self.settings["accent"].as_str() {
            Some(accent) if accent.starts_with('#') => accent.to_string(),
            _ => self.tone_now(),
        }
    }

    /// The same as the window has it, --a: a color of the person's own is made to be seen.
    pub(crate) fn tone_now(&self) -> String {
        let accent = self.settings["accent"].as_str().unwrap_or("orange");
        if let Some((_, a)) = accent_vars(accent, false).first() {
            let mut parts = a.split(' ').map(|n| n.parse().unwrap_or(0));
            return crate::picker::hex_of([0; 3].map(|_: u8| parts.next().unwrap_or(0)));
        }
        crate::picker::hex_of(TONES.iter().find(|t| t.0 == accent).unwrap_or(&TONES[0]).1)
    }

    pub(crate) fn on(&self, part: &str) -> bool {
        self.settings[part]["on"].as_bool().unwrap_or(false)
    }

    pub(crate) fn num(&self, part: &str, k: &str, or: f64) -> f64 {
        self.settings[part][k].as_f64().unwrap_or(or)
    }

    pub(crate) fn state_of(&self, key: &str, state: &str) -> String {
        let mut s = if self.on(key) { self.states.get(state).cloned().unwrap_or_else(|| "starting".into()) } else { "off".into() };
        if s == "off" && self.on(key) {
            s = "starting".into();
        }
        s
    }

    /// How a part does, in words, as live() writes it: its own words for it first
    /// (st.battery.conflict), and what the part is for beside "on".
    pub(crate) fn state_words(&self, now: &str, state: &str, note: &str) -> String {
        let special = format!("st.{state}.{now}");
        let words = if self.words.get(&special, false).is_some() {
            self.t(&special)
        } else if now == "symbols" && self.states.contains_key("symbolsError") {
            self.t("st.symbolsError")
        } else {
            self.t(&format!("st.{now}"))
        };
        if !note.is_empty() && now == "on" { format!("{words} · {note}") } else { words }
    }
}

impl Panel {
    pub fn new(settings: Value, version: String) -> Panel {
        Panel {
            state: Rc::new(RefCell::new(State { settings, states: HashMap::new(), version, page: "home".into(), lit: None, beam: 0.0, words: Default::default(), defaults: Value::Null, open: Default::default(), autostart: false, installed: false, held: false, desk_item: "clock".into(), kept: Value::Null, screens: Vec::new(), devices: Vec::new(), dock_item: -1, dock_gone: None, notch_tab: "place".into(), friend_tab: "look".into(), friend_piece: "hat".into(), wardrobe: Value::Null, friend_now: Value::Null, toast: (String::new(), false, false, None), picker: None, sure: None, city: None, rule_new: false, key_wait: None, dock_drag: None, dock_dragged: false, dock_files: None, up: Default::default(), busy: Default::default(), win_now: None, arts: None, news: None, seat_of: String::new(), menu_drag: None })),
            edited: Rc::new(Cell::new(None)),
            dirty: Rc::new(Cell::new(false)),
            save: Rc::new(|_| {}),
            close: Rc::new(|| {}),
            minimize: Rc::new(|| {}),
            act: Rc::new(|_, _| {}),
            asked: Rc::new(|_, _, _| {}),
            ready: Rc::new(|_| true),
            read: Rc::new(|_| None),
            quran: Default::default(),
            arts_asked: Default::default(), added: Default::default(), shown: Default::default(),
            friend_shown: Rc::new(RefCell::new(String::new())),
            colors: Rc::new(Cell::new(0)),
        }
    }

    /// Opens what is shut, or shuts what is open, of what opens under a line.
    pub(crate) fn flip_open(&self, key: &str) {
        let mut s = self.state.borrow_mut();
        if !s.open.remove(key) {
            s.open.insert(key.to_string());
        }
        self.dirty.set(true);
    }

    /// The piece of the desktop whose settings are shown.
    pub(crate) fn pick_desk(&self, k: &str) {
        self.state.borrow_mut().desk_item = k.to_string();
        self.dirty.set(true);
    }

    /// The real Start menu held open, or let go: no setting, only while the window is open.
    pub(crate) fn hold(&self, on: bool) {
        self.state.borrow_mut().held = on;
        self.dirty.set(true);
    }

    /// Changes the settings as `f` does, saves them, and has the page built again.
    pub(crate) fn change(&self, f: impl FnOnce(&mut Value)) {
        self.edit(f);
        let now = self.state.borrow().settings.clone();
        (self.save)(&now);
    }

    /// The same, not saved: a row that was only added and says nothing yet. `f` may show a
    /// toast or look at the state: nothing of it is held meanwhile.
    pub(crate) fn edit(&self, f: impl FnOnce(&mut Value)) {
        let (mut now, was) = {
            let s = self.state.borrow();
            (s.settings.clone(), s.settings["lang"].clone())
        };
        f(&mut now);
        let mut s = self.state.borrow_mut();
        // The version's row is said again in the other language.
        if now["lang"] != was && !s.up.checking {
            s.up.note = None;
        }
        s.settings = now;
        self.edited.set(Some(std::time::Instant::now()));
        self.dirty.set(true);
    }

    /// The light that goes around the picture of the first page, while someone
    /// looks: as app.js moves it 20 times a second, for 15 seconds after the
    /// window was touched. True while it still goes.
    pub fn animate(&self, now_ms: f64, touched_ms: f64, focused: bool) -> bool {
        let mut s = self.state.borrow_mut();
        // The word at the foot goes after a while: longer when something went wrong.
        let mut toast = false;
        if s.toast.2 {
            let since = *s.toast.3.get_or_insert(now_ms);
            if now_ms - since >= if s.toast.1 { 5000.0 } else { 2600.0 } {
                s.toast.2 = false;
                s.toast.3 = None;
                self.dirty.set(true);
            } else {
                toast = true;
            }
        }
        // The words' size, shown while it changes, goes 700 ms after.
        if let Some((_, since)) = &mut s.win_now {
            let since = *since.get_or_insert(now_ms);
            if now_ms - since >= 700.0 {
                s.win_now = None;
                self.dirty.set(true);
            } else {
                toast = true;
            }
        }
        // The towns asked of the internet come.
        drop(s);
        let mut toast = self.city_tick() || toast;
        let mut s = self.state.borrow_mut();
        // A button that asked to be pressed again stops asking after 4 seconds.
        if let Some((_, since)) = &mut s.sure {
            let since = *since.get_or_insert(now_ms);
            if now_ms - since >= 4000.0 {
                s.sure = None;
                self.dirty.set(true);
            } else {
                toast = true;
            }
        }
        // What is new goes 200 ms after it was let go, as it fades.
        if let Some(since) = s.news.as_mut().and_then(|n| n.gone.as_mut()) {
            let since = *since.get_or_insert(now_ms);
            if now_ms - since >= 200.0 {
                s.news = None;
                self.dirty.set(true);
            } else {
                toast = true;
            }
        }
        if s.page != "home" || !focused || now_ms - touched_ms >= 15e3 || s.news.is_some() {
            return toast;
        }
        s.beam = (now_ms / 140.0 % 100.0) as f32;
        self.dirty.set(true);
        true
    }

    /// A part switched on or off, by its card or on its page.
    pub(crate) fn switch_part(&self, key: &str, on: bool) {
        self.change(|v| set(v, &[key, "on"], Value::Bool(on)));
        if key == "explorer" && !on {
            self.toast("explorer.offToast", false);
        }
    }

    pub(crate) fn show(&self, page: &str) {
        self.close_picker();
        // The Start menu kept open is let go when its page is left.
        let held = self.state.borrow().held;
        if held && page != "start" {
            self.hold(false);
            (self.act)("hold_start", serde_json::json!({ "on": false }));
        }
        let mut s = self.state.borrow_mut();
        s.menu_drag = None;
        s.page = page.into();
        let poll = page == "mishmish" && !s.busy.contains("friend");
        drop(s);
        self.dirty.set(true);
        if poll {
            self.friend_poll();
        }
    }

    /// A key the window has: with Ctrl, +, - or 0, as in a browser, by the key's place too:
    /// the words larger, smaller, or as they were; from 93 % to 100 %, not to 103 %. Without,
    /// one the page left: Escape lets what is new go; Enter and Space press its button, which
    /// has the focus. True if it was such a key.
    pub fn window_key(&self, code: u32, ctrl: bool) -> bool {
        if !ctrl {
            // The card to choose a color shuts, as picker.js has it.
            if matches!(code, 0x1B | 0x0D) && self.picker_open() {
                self.close_picker();
                return true;
            }
            return matches!(code, 0x1B | 0x0D | 0x20) && self.close_news();
        }
        let by = match code {
            0xBB | 0x6B => 10,
            0xBD | 0x6D => -10,
            0x30 | 0x60 => 0,
            _ => return false,
        };
        let now = self.state.borrow().settings["windowSize"].as_i64().unwrap_or(100);
        let size = if by == 0 { 100 } else if by > 0 { now.div_euclid(10) * 10 + by } else { (now + 9).div_euclid(10) * 10 + by };
        let size = size.clamp(80, 150);
        self.change(|v| set(v, &["windowSize"], Value::from(size)));
        self.state.borrow_mut().win_now = Some((size as u32, None));
        true
    }

    /// The whole window as it is now: index.html with what render() and live() put in it.
    pub fn render(&self) -> El {
        self.colors.set(0);
        let dots = self.dots();
        let s = self.state.borrow();
        let en = s.en();
        let accent = s.settings["accent"].as_str().unwrap_or("orange").to_string();
        let mut root = h("html").attr("lang", if en { "en" } else { "ar" }).attr("dir", if en { "ltr" } else { "rtl" }).attr("data-theme", s.settings["theme"].as_str().unwrap_or("dark")).attr("data-accent", if accent.starts_with('#') { "own".to_string() } else { accent.clone() });
        for (k, v) in accent_vars(&accent, false) {
            root = root.var(k, v);
        }
        if let Some(font) = s.settings["text"]["font"].as_str().filter(|f| !f.is_empty()) {
            root = root.var("--font", format!("\"{}\"", font.replace('"', "")));
        }
        let side = h("aside").class("side").attr("data-tauri-drag-region", "")
            .child(h("div").class("brand").attr("data-tauri-drag-region", "").child(h("img").class("mark").attr("src", "mark.png")).child(h("span").class("word").text("FLIX DESK")))
            .child(h("nav").id("nav").children(PAGES.iter().map(|&p| {
                let me = self.clone();
                h("button").class("nav").class_if("on", s.page == p).attr("value", p).html(&icon(p)).child(h("span").text(s.t(p))).on_click(move || me.show(p))
            })))
            .child(h("div").class("side-foot").attr("data-tauri-drag-region", "").child(h("span").id("ver").text(s.version.clone())).child({
                let me = self.clone();
                h("button").class("by").id("by").child(h("img").attr("src", "flix.png")).child(h("span").text("FLIX")).on_click(move || me.show("about"))
            }));
        let (close, minimize) = (self.close.clone(), self.minimize.clone());
        let bar = h("header").class("bar").attr("data-tauri-drag-region", "")
            .child(h("div").class("bar-title").attr("data-tauri-drag-region", "").id("title").text(s.t(&s.page)))
            .child(h("div").class("win").child(h("button").id("close").class("x").text("✕").on_click(move || close())).child(h("button").id("min").text("—").on_click(move || minimize())));
        // The bar under the title: a new version, coming, being installed, or what went wrong (updateBar).
        let up = &s.up;
        let busy = up.step == "load" || up.step == "end";
        let text = match up.step.as_str() {
            "new" => s.tn("up.new", &[&up.version]),
            "load" | "end" => s.t(&format!("up.{}", up.step)),
            "" => String::new(),
            _ => s.t(up.error_key()),
        };
        let me = self.clone();
        let update = h("div").class("update").class(if up.step == "new" || busy { up.step.as_str() } else { "bad" }).id("update").hidden_if(up.step.is_empty())
            .var("--p", format!("{}%", if up.step == "end" { 100 } else if up.step == "load" { up.percent } else { 0 }))
            .child(h("i")).child(h("span").class("update-text").text(text)).child(h("span").class("update-percent").text(if up.step == "load" { format!("\u{200e}{}%", up.percent) } else { String::new() }))
            .child(h("button").class("go").hidden_if(busy).text(s.t(if up.step == "new" { "up.do" } else { "up.again" })).on_click(move || me.update_now()));
        let mut main = h("main").child(bar).child(update);
        for &p in PAGES {
            let page = h("section").class("page").class_if("on", s.page == p).id(p);
            main = main.child(match p {
                _ if s.page != p => page,
                "home" => self.home(page, &s),
                "taskbar" => self.taskbar(page, &s),
            "start" => self.style_page(page, &s, "start", "start"),
            "notify" => self.style_page(page, &s, "notify", "notify"),
            "settingsApp" => self.style_page(page, &s, "settingsApp", "settingsApp"),
            "program" => self.program(page, &s),
            "battery" => self.battery(page, &s),
            "explorer" => self.explorer(page, &s),
            "desk" => self.desk(page, &s),
            "dock" => self.dock(page, &s),
            "control" => self.control(page, &s),
            "notch" => self.notch(page, &s),
            "mishmish" => self.mishmish(page, &s),
            "about" => self.about(page, &s),
                _ => page,
            });
        }
        let toast = h("div").class("toast").class_if("show", s.toast.2).class_if("bad", s.toast.1 && s.toast.2).id("toast").attr("role", "status").text(s.toast.0.clone());
        let card = self.picker_card(&s);
        let hand = self.dock_hand(&s);
        let dragging = hand.is_some();
        let (win_now, held) = (s.win_now.map(|w| w.0), s.held);
        let (news, page) = (self.news_card(&s), s.page.clone());
        drop(s);
        let body = h("body").class_if("dragging", dragging).class_if("menu-held", held).child(h("div").class("app").child(side).child(main).child_if(news)).child(toast).child(h("output").id("win-now").class_if("on", win_now.is_some()).text(win_now.map_or(String::new(), |n| format!("{n}%"))));
        let mut root = root.child(body.child_if(card).child_if(hand));
        dots.on(&mut root, &page);
        root
    }

    /// The first page: the picture with the taskbar as it is, the three numbers, the parts.
    fn home(&self, page: El, s: &State) -> El {
        let b = if s.on("taskbar") { (s.num("taskbar", "height", 48.0), s.num("taskbar", "icon", 24.0), s.num("taskbar", "button", 44.0)) } else { (48.0, 24.0, 44.0) };
        let glass_on = s.on("glass");
        let mode = if glass_on { s.settings["glass"]["mode"].as_str().unwrap_or("normal").to_string() } else { "normal".into() };
        let line = if glass_on { s.settings["glass"]["line"].as_bool().unwrap_or(true) } else { true };
        let tint = s.settings["glass"]["tint"].as_str().unwrap_or("#00000000").to_string();
        let rad = if s.on("notify") && s.settings["notify"]["useRules"].as_bool().unwrap_or(false) { crate::pages::radius(&s.settings) } else { 8.0 };

        // The light around the picture: where the pointer was, and how far it has gone.
        let mut hero = h("div").class("hero").id("hero");
        if let Some((x, y)) = s.lit {
            hero = hero.var("--gx", format!("{x}px")).var("--gy", format!("{y}px"));
        }
        let me = self.clone();
        hero.on_move = Some(Rc::new(move |e| {
            if let crate::dom::Event::Move(x, y) = e {
                me.state.borrow_mut().lit = Some((*x, *y));
                me.dirty.set(true);
            }
        }));
        let bar_background = match mode.as_str() {
            "normal" => "rgba(28,30,38,.94)".to_string(),
            "acrylic" => format!("linear-gradient({tint}, {tint}), rgba(40,42,54,.35)"),
            _ => tint.clone(),
        };
        let lead = {
            let on: Vec<_> = PARTS.iter().filter(|p| s.on(p.2)).collect();
            let trouble = |st: &str| matches!(s.states.get(st).map(String::as_str), Some("failed" | "conflict" | "paused"));
            if on.is_empty() {
                "lead.off"
            } else if on.iter().any(|p| trouble(p.3)) || s.states.contains_key("symbolsError") {
                "lead.some"
            } else {
                "lead.ok"
            }
        };
        let hero = hero
            .child(h("div").class("hero-sky"))
            .child(h("div").class("hero-edge"))
            .child(h("div").class("beam").child(h("span").var("offset-distance", format!("{}%", s.beam))))
            .child(h("div").class("hero-text")
                .child(h("div").class("eyebrow").text(s.t("home.eyebrow")))
                .child(h("div").class("hero-title").child(h("img").class("hero-mark").attr("src", "mark.png")).child(h("h1").text("FLIX DESK")))
                .child(h("p").id("hero-lead").text(s.t(lead))))
            .child(h("div").class("desk").var("--h", format!("{}px", b.0)).var("--i", format!("{}px", b.1)).var("--b", format!("{}px", b.2)).var("--rad", format!("{rad}px"))
                .child(h("div").class("desk-pop").child(h("i")).child(h("i")).child(h("i")).child(h("b")))
                .child(h("div").class("desk-bar").id("tones").var("background", bar_background).var("backdrop-filter", if mode == "acrylic" { "blur(18px)" } else { "none" }).var("border-top-color", if line { "rgba(255,255,255,.16)" } else { "transparent" }).children(self.tones(s)))
                .child(h("small").text(s.t("home.real"))));

        let glass_word = s.t(&format!("m.{mode}"));
        let stats = [("size", "taskbar", format!("\u{200e}{} px", b.0)), ("glass", "taskbar", glass_word), ("radius", "notify", format!("\u{200e}{rad} px"))];
        let strip = h("div").class("strip").id("strip").children(stats.into_iter().map(|(k, go, value)| {
            let me = self.clone();
            h("button").class("stat").on_click(move || me.show(go))
                .child(h("span").class("stat-icon").html(&icon(k)))
                .child(h("div").child(h("strong").id(&format!("stat-{k}")).text(value)).child(h("span").text(s.t(&format!("stat.{k}")))))
        }));

        let parts = h("div").class("parts").id("parts").children(PARTS.iter().map(|&(name, go, key, state)| {
            let on = s.on(key);
            let st = s.state_of(key, state);
            let words = s.state_words(&st, state, "");
            let extra = match key {
                "battery" => {
                    let low = s.settings["battery"]["lowLevel"].as_i64().unwrap_or(0);
                    let all = if on { s.devices.as_slice() } else { &[] };
                    Some(h("div").class("chips").children(all.iter().map(|d| {
                        let title = if d.name.is_empty() { s.t(&format!("d.{}", d.kind)) } else { d.name.clone() };
                        h("span").class("chip").class_if("low", d.percent <= low).attr("title", title).html(&format!("{}<b>{}%</b>", icon(&d.kind), d.percent))
                    })))
                }
                "desk" => Some(h("div").class("marks").children(DESK_ITEMS.iter().map(|&k| h("span").attr("data-mark", k).attr("title", s.t(&format!("i.{k}"))).class_if("on", on && s.settings["desk"][k]["on"].as_bool().unwrap_or(false)).html(&icon(k))))),
                "dock" => Some(h("div").class("marks tiny").attr("dir", "ltr").children(
                    s.settings["dock"]["items"].as_array().into_iter().flatten().filter(|i| i["path"].as_str() != Some("-")).take(12).map(crate::dock::picture),
                )),
                _ => None,
            };
            let (go_me, flip) = (self.clone(), self.clone());
            h("div").class("mod").class_if("wide", matches!(key, "battery" | "desk" | "dock" | "mishmish")).class_if("enabled", on).attr("data-on", key)
                .child(h("div").class("mod-badge").html(&icon(name)))
                .child(h("div").class("label").on_click(move || go_me.show(go))
                    .child(h("b").text(s.t(name)))
                    .child(h("span").child(h("span").class("state").class(&st).attr("data-state", state).attr("data-key", key).attr("title", &words).text(words))))
                .child_if(extra)
                .child(h("label").class("switch").child(h("input").attr("type", "checkbox").checked(on).on_change(move |v| flip.switch_part(key, v))).child(h("i")))
        }));
        page.child(hero).child(strip).child(parts)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn page(file: &str) -> String {
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file)).unwrap()
    }

    pub(crate) fn window(change: impl FnOnce(&mut Value)) -> Panel {
        let defaults: Value = serde_json::from_str(&page("defaults.json")).unwrap();
        let mut settings = defaults.clone();
        change(&mut settings);
        let panel = Panel::new(Value::Null, String::new());
        thread_local! {
            static WORDS: Rc<crate::words::Words> = Rc::new(crate::words::Words::from_js(&crate::words::tests::page().iter().map(String::as_str).collect::<Vec<_>>()));
        }
        panel.state.borrow_mut().words = WORDS.with(Rc::clone);
        panel.loaded(&json!({ "settings": settings, "defaults": defaults, "version": "2.15.0" }));
        panel
    }

    /// The numbers are those that node gives for accentParts of ui/accent.js.
    #[test]
    fn an_own_color_gives_what_the_page_gives() {
        let all = [
            ("#eb1212", ["235 18 18", "242 87 87", "rgb(240 59 59)", "rgb(174 13 13)", "rgb(251 198 198)", "rgb(255 255 255)", "76 6 6", "116 37 96", "60 25 77", "-29deg", "0.99"]),
            ("#000000", ["102 102 102", "140 140 140", "rgb(125 125 125)", "rgb(75 75 75)", "rgb(224 224 224)", "rgb(255 255 255)", "41 41 41", "77 77 77", "51 51 51", "-29deg", "0.00"]),
            ("#ffffff", ["194 194 194", "219 219 219", "rgb(217 217 217)", "rgb(143 143 143)", "rgb(224 224 224)", "rgb(20 20 20)", "217 217 217", "77 77 77", "51 51 51", "-29deg", "0.00"]),
            ("#12AB9F", ["18 171 159", "34 232 216", "rgb(22 213 198)", "rgb(13 127 118)", "rgb(200 249 245)", "rgb(255 255 255)", "8 74 69", "39 97 114", "26 53 76", "146deg", "0.93"]),
            ("#ffe600", ["214 193 0", "245 221 0", "rgb(245 221 0)", "rgb(159 143 0)", "rgb(255 249 194)", "rgb(37 34 4)", "255 248 179", "122 45 31", "82 20 47", "25deg", "1.00"]),
            ("#1a0033", ["140 20 255", "177 97 255", "rgb(162 66 255)", "rgb(104 0 204)", "rgb(225 194 255)", "rgb(255 255 255)", "42 0 82", "105 31 122", "82 20 79", "242deg", "1.00"]),
        ];
        for (hex, want) in all {
            assert_eq!(accent_vars(hex, false).iter().map(|v| v.1.as_str()).collect::<Vec<_>>(), want, "{hex}");
        }
        assert_eq!(accent_vars("#eb1212", true), [("--a", "rgb(235 18 18)".to_string()), ("--a2", "rgb(242 87 87)".to_string())]);
        for none in ["orange", "", "#abc", "#12345", "#12345g", "#اااa", "احمررر"] {
            assert!(accent_vars(none, false).is_empty(), "{none}");
        }
        // And the page has them on it.
        let el = window(|v| v["accent"] = json!("#eb1212")).render();
        assert!(el.style.contains(&("--a".into(), "235 18 18".into())));
    }

    #[test]
    fn the_ready_made_colors_are_the_sheets() {
        let sheet = page("ui/style.css");
        for (name, [r, g, b]) in TONES {
            assert!(sheet.contains(&if name == "orange" { format!("--a: {r} {g} {b};") } else { format!("[data-accent={name}] {{ --a: {r} {g} {b};") }), "{name}");
        }
    }

    /// The program ends when anything in it panics: no settings may do that to a page.
    #[test]
    fn odd_settings_end_nothing() {
        let odd = [Value::Null, json!(5), json!(-1e300), json!("x"), json!("ععععععع"), json!([]), json!([1, null, "x"]), json!({}), json!(true)];
        let draw = |settings: &Value| {
            let panel = window(|v| *v = settings.clone());
            for p in ["home", "taskbar", "start", "notify", "settingsApp", "explorer", "battery", "program", "about"] {
                panel.state.borrow_mut().open.extend(["adv.start", "adv.notify", "adv.settingsApp"].map(String::from));
                panel.show(p);
                // As they are too, were they ever to come so while the window is open.
                panel.state.borrow_mut().settings = settings.clone();
                let page = panel.render();
                click_all(&page);
                panel.render();
            }
        };
        // What a click, a switch, a slider and a field do, each once.
        fn click_all(el: &El) {
            use crate::dom::Event;
            let told = [(&el.on_change, Event::Change(true)), (&el.on_change, Event::Pick("x".into())), (&el.on_input, Event::Input(7.0)), (&el.on_commit, Event::Commit("a\nb".into()))];
            for (f, e) in told {
                if let Some(f) = f {
                    f(&e);
                }
            }
            if let (Some(f), true) = (&el.on_click, el.tag != "summary") {
                f(&Event::Click);
            }
            el.kids.iter().for_each(click_all);
        }
        for bad in &odd {
            draw(bad);
        }
        let whole: Value = serde_json::from_str(&page("defaults.json")).unwrap();
        for part in ["taskbar", "glass", "logo", "menu", "volume", "start", "notify", "settingsApp", "explorer", "battery", "text", "accent", "lang", "theme", "windowSize"] {
            for bad in &odd {
                let mut v = whole.clone();
                v[part] = bad.clone();
                draw(&v);
            }
            for k in whole[part].as_object().into_iter().flat_map(|o| o.keys()) {
                for bad in [&odd[0], &odd[2], &odd[4], &odd[6]] {
                    let mut v = whole.clone();
                    v[part][k] = bad.clone();
                    draw(&v);
                }
            }
        }
    }

    /// A ready look chosen: the person's own changes give way, and a toast says so (it once ended the program).
    #[test]
    fn a_change_may_show_a_toast() {
        let panel = window(|_| {});
        panel.change(|v| {
            v["lang"] = json!("en");
            panel.toast("theme.swap", false);
        });
        assert!(panel.state.borrow().toast.2);
        panel.switch_part("explorer", false);
        assert_eq!(panel.state.borrow().toast.0, panel.state.borrow().t("explorer.offToast"));
    }

    /// A color that is the program's opens the card with it, as the window has it.
    #[test]
    fn a_shade_without_a_color_opens_on_the_programs() {
        for (accent, now) in [("blue", "#2f7df6"), ("#EB1212", "#eb1212"), ("#000000", "#666666")] {
            let panel = window(|v| v["accent"] = json!(accent));
            let s = panel.state.borrow();
            let dots = panel.shades(&s, &["", "#223044"], "", &[("", "mine", "q.mine", None)], |_, _| {});
            assert!(dots.kids[2].style.contains(&("--c".into(), now.into())), "{accent}");
            assert_eq!(s.accent_now(), if accent == "blue" { now } else { accent });
        }
    }

    #[test]
    fn a_part_says_how_it_does_in_its_own_words() {
        let panel = window(|_| {});
        let s = panel.state.borrow();
        assert_eq!(s.state_words("conflict", "battery", ""), s.t("st.battery.conflict"));
        assert_eq!(s.state_words("on", "taskbar", "x"), format!("{} · x", s.t("st.on")));
    }

    /// What the program answers just after a change here is from before it.
    #[test]
    fn an_answer_from_before_a_change_takes_nothing_back() {
        let panel = window(|_| {});
        let before = panel.state.borrow().settings.clone();
        panel.change(|v| v["taskbar"]["height"] = json!(77));
        let answer = json!({ "settings": before, "defaults": before, "version": "2.15.0" });
        assert!(!panel.loaded(&answer));
        assert_eq!(panel.state.borrow().settings["taskbar"]["height"], 77);
        panel.edited.set(None);
        assert!(panel.loaded(&answer));
        assert_ne!(panel.state.borrow().settings["taskbar"]["height"], 77);
    }
}
