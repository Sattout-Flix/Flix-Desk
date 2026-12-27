//! The page of what is on the desktop, as panel-desk.js builds it: which
//! screen, and for each piece its look, its size, how clear it is, its blur.
//! The looks are those of desk/looks.js, each as it really is, at this minute.
use crate::calendar::{self, Kind};
use crate::controls::{editor, label, whole};
use crate::dom::{h, parse_html, El};
use crate::pages::minutes;
use crate::panel::{set, Panel, State};
use serde_json::Value;

const ITEMS: [&str; 6] = ["clock", "date", "prayers", "reminders", "verse", "hadith"];
/// The looks of the clock, in the order of DeskLooks.CLOCKS.
const CLOCKS: [&str; 23] = ["glass", "wave", "land", "horizon", "fog", "stars", "beams", "water", "carved", "mirror", "drip", "paper", "minimal", "glow", "ring", "card", "line", "analog", "flip", "stack", "neon", "dots", "arabic"];
/// Those the program draws itself, with the wallpaper (src/art/mod.rs).
const ARTS: [&str; 10] = ["land", "horizon", "fog", "stars", "beams", "water", "carved", "mirror", "drip", "paper"];
const DATES: [&str; 5] = ["plain", "pill", "stack", "hero", "tile"];
/// The time in dots, five wide and seven high; one number is one line.
const DOTS: [&str; 10] = ["EHJLPHE", "4C4444E", "EH1248V", "V2421HE", "26AIV22", "VGU11HE", "68GUHHE", "V124888", "EHHEHHE", "EHHF12C"];
const STAR: &str = r#"<svg class="star" viewBox="0 0 24 24"><path d="M12 3l2.2 3.6 4.1-1-1 4.1L21 12l-3.7 2.3 1 4.1-4.1-1L12 21l-2.2-3.6-4.1 1 1-4.1L3 12l3.7-2.3-1-4.1 4.1 1z"/></svg>"#;

/// Each piece as a sign of itself, for its card: SIGHTS of desk/looks.js.
fn sight(k: &str, t: &Moment) -> String {
    let lines = |all: &[(i32, i32, i32, &str)]| all.iter().map(|(x, y, w, o)| format!(r#"<rect x="{x}" y="{y}" width="{w}" height="4" rx="2" opacity="{o}"/>"#)).collect::<String>();
    match k {
        "clock" => format!(r#"<b data-k="hh">{}</b><i>:</i><b data-k="mm">{}</b>"#, t.hh, t.mm),
        "date" => format!(r#"<div data-k="day">{}</div>"#, t.day),
        "prayers" => r#"<svg viewBox="0 0 100 48"><path class="arc" stroke-dasharray="1 5" d="M8 45a42 42 0 0 1 84 0"/><path d="M50 12c1 4 15 10 15 20 0 2-.6 3.500-1.500 5H36.500c-.900-1.500-1.500-3-1.500-5 0-10 14-16 15-20zM34 39h32v7H55v-1a5 5 0 0 0-10 0v1H34z"/><circle class="lit" cx="83" cy="19" r="5"/></svg>"#.into(),
        "reminders" => r#"<svg viewBox="0 0 100 48"><path class="lit" d="M66 31.500A20 20 0 1 1 48.500 4a16 16 0 0 0 17.500 27.500z"/><path d="M70 6c.7 4.300 1.700 5.300 6 6-4.300.7-5.300 1.700-6 6-.7-4.300-1.700-5.300-6-6 4.300-.7 5.300-1.700 6-6z"/><path opacity=".6" d="M84 22c.5 2.900 1.100 3.500 4 4-2.900.5-3.500 1.100-4 4-.5-2.900-1.100-3.500-4-4 2.900-.5 3.500-1.100 4-4z"/></svg>"#.into(),
        "verse" => format!("<b>\u{fd3e}</b><svg viewBox=\"0 0 52 28\">{}</svg><b>\u{fd3f}</b>", lines(&[(0, 6, 52, ".9"), (8, 18, 36, ".5")])),
        "hadith" => format!(r#"<svg viewBox="0 0 100 48"><path class="lit" d="M88 8v8c0 4-2 6.500-6 7.500v-3.500c1.800-.6 2.600-1.700 2.700-3.500H81V8zM78 8v8c0 4-2 6.500-6 7.500v-3.500c1.800-.6 2.600-1.700 2.700-3.500H71V8z"/>{}</svg>"#, lines(&[(14, 13, 48, ".9"), (14, 25, 74, ".55"), (36, 37, 52, ".55")])),
        _ => String::new(),
    }
}

/// How small each look is drawn in the gallery.
fn fit(k: &str) -> f32 {
    match k {
        "minimal" => 0.47,
        "glow" => 0.36,
        "ring" => 0.43,
        "card" => 0.62,
        "line" => 0.95,
        "analog" => 0.43,
        "flip" => 0.42,
        "stack" => 0.42,
        "neon" => 0.4,
        "dots" => 0.5,
        "arabic" => 0.5,
        "plain" => 0.56,
        "pill" => 0.5,
        "hero" => 0.4,
        "tile" => 0.62,
        _ => 1.0,
    }
}

/// A moment, as the looks show it.
struct Moment {
    hh: String,
    mm: String,
    period: String,
    greet: String,
    hour: i32,
    minute: i32,
    greg: String,
    hijri: String,
    weekday: String,
    day: String,
    month: String,
    hday: String,
    hmonth: String,
}

impl Moment {
    fn now(s: &State, hour24: bool) -> Moment {
        let en = s.settings["lang"].as_str() == Some("en");
        let at = calendar::now();
        let day = calendar::day(None, Kind::Common, at);
        let (h, m) = (day.hour, day.minute);
        let two = |n: i32| format!("{n:02}");
        let shown = if hour24 { h } else if h % 12 == 0 { 12 } else { h % 12 };
        let greet = if (4..12).contains(&h) { "morning" } else if (12..17).contains(&h) && en { "afternoon" } else { "evening" };
        Moment {
            hh: two(shown),
            mm: two(m),
            period: if hour24 { String::new() } else { s.t(if h < 12 { "w.am" } else { "w.pm" }) },
            greet: s.t(&format!("w.{greet}")),
            hour: h,
            minute: m,
            greg: calendar::say(en, Kind::Common, "EEEEdMMMMy", None, at),
            hijri: calendar::say(en, Kind::Hijri, "dMMMMy", None, at),
            weekday: calendar::say(en, Kind::Common, "EEEE", None, at),
            day: day.day.to_string(),
            month: calendar::say(en, Kind::Common, "MMMMy", None, at),
            hday: calendar::say(en, Kind::Hijri, "d", None, at),
            hmonth: calendar::say(en, Kind::Hijri, "MMMMy", None, at),
        }
    }
}

/// As JavaScript's toFixed(2).
fn fixed(v: f64) -> String {
    format!("{v:.2}")
}

/// A line from the middle outwards, at the k-th of n turns.
fn spoke(c: f64, k: usize, n: usize, r1: f64, r2: f64, cls: &str) -> String {
    let a = k as f64 / n as f64 * 2.0 * std::f64::consts::PI;
    let p = |r: f64| (fixed(c + r * a.sin()), fixed(c - r * a.cos()));
    let ((x1, y1), (x2, y2)) = (p(r1), p(r2));
    format!(r#"<line class="{cls}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/>"#)
}

/// The time in dots: a picture of each number.
fn dots(text: &str) -> String {
    let glyph = |rows: &[u32], w: u32| {
        let mut out = format!(r#"<svg viewBox="0 0 {} 70" style="width:{}px">"#, w * 10, w * 10);
        for (y, r) in rows.iter().enumerate() {
            for x in 0..w {
                let lit = r >> (w - 1 - x) & 1 == 1;
                out.push_str(&format!(r#"<circle class="{}" cx="{}" cy="{}" r="3.700"/>"#, if lit { "lit" } else { "" }, x * 10 + 5, y * 10 + 5));
            }
        }
        out + "</svg>"
    };
    text.chars().map(|c| match c.to_digit(10) {
        Some(d) => glyph(&DOTS[d as usize].chars().map(|ch| ch.to_digit(32).unwrap_or(0)).collect::<Vec<_>>(), 5),
        None => glyph(&[0, 0, 1, 0, 1, 0, 0], 1),
    }).collect()
}

/// `٠` to `٩`.
fn arabic(text: &str) -> String {
    calendar::arabic(text)
}

/// A look of the clock, filled in with the moment.
fn clock_html(k: &str, t: &Moment, art: Option<&str>) -> String {
    let hm = format!(r#"<span class="hm" dir="ltr"><b data-k="hh">{}</b><i class="colon">:</i><b data-k="mm">{}</b></span>"#, t.hh, t.mm);
    let period = format!(r#"<small class="period" data-k="period">{}</small>"#, t.period);
    let time = format!("{}:{}", t.hh, t.mm);
    match k {
        // The glass of the gallery, an evening over the hills; those the program draws are so too
        // until it gives its own (clock_samples).
        "glass" | "wave" => format!(r#"<div class="ck-glass fade" data-k="glass"><canvas width="460" height="232" src="glass/{time}/255,255,255/{}"></canvas></div>"#, (k == "wave") as u8),
        // As the program draws it, once it has (sample() in desk/looks.js).
        _ if art.is_some() && ARTS.contains(&k) => format!(r#"<div class="ck-glass fade" data-k="glass" data-art="{k}"><img alt="" src="{}"></div>"#, art.unwrap_or_default()),
        _ if ARTS.contains(&k) => format!(r#"<div class="ck-glass fade" data-k="glass" data-art="{k}"><canvas width="460" height="232" src="glass/{time}/255,255,255/0"></canvas></div>"#),
        "minimal" => format!(r#"<div class="ck-minimal fade">{hm}</div>"#),
        "glow" => format!(r#"<div class="ck-glow fade"><div class="greet" data-k="greet">{}</div><div class="big" dir="ltr">{hm}{period}</div></div>"#, t.greet),
        "ring" => {
            let ticks: String = (0..24).map(|k| spoke(118.0, k, 24, if k % 6 != 0 { 108.0 } else { 106.0 }, 112.0, "tick")).collect();
            // How much of the day has passed.
            let day = (t.hour * 60 + t.minute) as f64 / 1440.0;
            let a = day * 2.0 * std::f64::consts::PI;
            format!(
                r#"<div class="ck-ring"><div class="disc glass"></div><svg class="fade" viewBox="0 0 236 236">{ticks}<circle class="track" cx="118" cy="118" r="100"/><circle class="arc" data-k="arc" cx="118" cy="118" r="100" pathLength="1000" stroke-dasharray="{:.1} 1000"/><circle class="knob" data-k="knob" r="5" cx="{}" cy="{}"/></svg><div class="in fade">{hm}{period}</div></div>"#,
                day * 1000.0,
                fixed(118.0 + 100.0 * a.sin()),
                fixed(118.0 - 100.0 * a.cos())
            )
        }
        "card" => format!(r#"<div class="ck-card glass"><div class="fade">{hm}{period}</div></div>"#),
        "line" => format!(r#"<div class="ck-line fade" dir="ltr">{hm}{period}</div>"#),
        "analog" => {
            let ticks: String = (0..60).map(|k| if k % 5 != 0 { spoke(120.0, k, 60, 108.0, 111.0, "tick") } else { spoke(120.0, k, 60, if k % 15 != 0 { 101.0 } else { 95.0 }, 111.0, "tick hour") }).collect();
            let hour = (t.hour % 12) as f64 * 30.0 + t.minute as f64 / 2.0;
            let minute = t.minute as f64 * 6.0;
            format!(r#"<div class="ck-analog"><div class="disc glass"></div><svg class="fade" viewBox="0 0 240 240">{ticks}<line class="hand h" data-k="hour" x1="120" y1="130" x2="120" y2="66" transform="rotate({hour} 120 120)"/><line class="hand m" data-k="minute" x1="120" y1="134" x2="120" y2="38" transform="rotate({minute} 120 120)"/><circle class="pin" cx="120" cy="120" r="5.500"/></svg></div>"#)
        }
        "flip" => format!(r#"<div class="ck-flip" dir="ltr"><div class="leaf glass"><b class="fade" data-k="hh">{}</b></div><div class="leaf glass"><b class="fade" data-k="mm">{}</b></div></div>"#, t.hh, t.mm),
        "stack" => format!(r#"<div class="ck-stack fade" dir="ltr"><b data-k="hh">{}</b><b class="mm" data-k="mm">{}</b></div>"#, t.hh, t.mm),
        "neon" => format!(r#"<div class="ck-neon fade">{hm}</div>"#),
        "dots" => format!(r#"<div class="ck-dots fade" dir="ltr" data-k="dots">{}</div>"#, dots(&time)),
        "arabic" => format!(r#"<div class="ck-arabic fade" dir="ltr"><b data-k="hhAr">{}</b><i class="colon">:</i><b data-k="mmAr">{}</b></div>"#, arabic(&t.hh), arabic(&t.mm)),
        _ => String::new(),
    }
}

/// A look of the date, filled in with the moment.
fn date_html(k: &str, t: &Moment) -> String {
    let (greg, hijri) = (&t.greg, &t.hijri);
    match k {
        "plain" => format!(r#"<div class="dt-plain fade"><span class="greg" data-k="greg">{greg}</span><i class="sep"></i><span class="hijri" data-k="hijri">{hijri}</span></div>"#),
        "pill" => format!(r#"<div class="dt-pill glass"><div class="fade"><span class="hijri" data-k="hijri">{hijri}</span><i class="split"></i><span class="greg" data-k="greg">{greg}</span></div></div>"#),
        "stack" => format!(r#"<div class="dt-stack fade"><span class="hijri" data-k="hijri">{hijri}</span><span class="greg" data-k="greg">{greg}</span></div>"#),
        "hero" => format!(r#"<div class="dt-hero fade"><span class="hijri" data-k="hijri">{hijri}</span><div class="divider"><i></i>{STAR}<i></i></div><span class="greg" data-k="greg">{greg}</span></div>"#),
        "tile" => format!(
            r#"<div class="dt-tile glass"><div class="fade"><span class="wd" data-k="weekday">{}</span><b class="greg" data-k="day">{}</b><span class="greg" data-k="month">{}</span><b class="hijri" data-k="hday">{}</b><span class="hijri" data-k="hmonth">{}</span></div></div>"#,
            t.weekday, t.day, t.month, t.hday, t.hmonth
        ),
        _ => String::new(),
    }
}

/// So many hours, as the page says it.
fn hours(en: bool, n: i64) -> String {
    match (en, n) {
        (true, 1) => "hour".into(),
        (true, _) => format!("{n} hours"),
        (false, 1) => "ساعة".into(),
        (false, 2) => "ساعتان".into(),
        (false, _) => format!("{n}{}", if n < 11 { " ساعات" } else { " ساعة" }),
    }
}

/// The name of a prayer (MonQuranPrayer.NAMES), in a language.
fn prayer_name(s: &State, en: bool, k: &str) -> String {
    s.words.get(k, en).unwrap_or(k).to_string()
}

impl Panel {
    pub(crate) fn desk(&self, page: El, s: &State) -> El {
        let d = &s.settings["desk"];
        let en = s.settings["lang"].as_str() == Some("en");
        let on = |text: &str, key: &'static str, note: bool| {
            let name = format!("k.{text}");
            self.row(&s.t(&name), &if note { s.t(&format!("{name}.note")) } else { String::new() }, vec![self.toggle(d[key].as_bool().unwrap_or(false), move |v, on| set(v, &["desk", key], Value::Bool(on)))])
        };
        let choice = |text: &str, key: &'static str, prefix: &str, options: &[&str], note: bool| {
            let name = format!("k.{text}");
            let options = options.iter().map(|o| (o.to_string(), s.t(&format!("{prefix}{o}")))).collect();
            self.row(&s.t(&name), &if note { s.t(&format!("{name}.note")) } else { String::new() }, vec![self.seg(options, d[key].as_str().unwrap_or(""), move |v, o| set(v, &["desk", key], Value::String(o.into())))])
        };
        let hour24 = d["hour24"].as_bool().unwrap_or(false);
        let moment = Moment::now(s, hour24);
        let (ink, soft) = (d["color"].as_str().unwrap_or("#ffffff").to_string(), d["accent"].as_str().unwrap_or("#72d9f3").to_string());
        // The clocks the program draws, for this time and these colors: asked once (artsOf), and
        // only while they are shown; for another color when it has rested, as drawArts waits.
        let of = format!("{}:{}{ink}{soft}", moment.hh, moment.mm);
        if s.desk_item == "clock" && *self.arts_asked.borrow() != of {
            *self.arts_asked.borrow_mut() = of.clone();
            let args = serde_json::json!({ "ink": ink, "other": soft, "text": format!("{}:{}", moment.hh, moment.mm) });
            let draw = move |me: &Panel| {
                // Another color was chosen since.
                if *me.arts_asked.borrow() != of {
                    return;
                }
                me.ask("clock_samples", args, move |me, r| {
                    if let Ok(Value::Array(all)) = r {
                        if *me.arts_asked.borrow() == of {
                            me.state.borrow_mut().arts = Some((of, all.iter().map(|u| u.as_str().unwrap_or("").to_string()).collect()));
                            me.dirty.set(true);
                        }
                    }
                });
            };
            if s.arts.is_none() {
                draw(self);
            } else {
                self.ask("later", serde_json::json!({ "ms": 300 }), move |me, _| draw(me));
            }
        }
        // Those before stay until the new ones come.
        let art_of = |k: &str| s.arts.as_ref().and_then(|(_, all)| ARTS.iter().position(|a| *a == k).and_then(|i| all.get(i))).filter(|u| !u.is_empty()).cloned();
        // Every look as it really is, with the time and the colors of now.
        let gallery = |list: &[&str], key: &'static str| {
            let now = d[key].as_str().unwrap_or("").to_string();
            h("div").class("gallery").class_if("five", key == "dateStyle").children(list.iter().map(|&k| {
                let html = if key == "dateStyle" { date_html(k, &moment) } else { clock_html(k, &moment, art_of(k).as_deref()) };
                let zoom = if key == "dateStyle" && k == "stack" { 0.62 } else { fit(k) };
                let drawn = h("div").class("looks").var("max-width", "100%").attr("dir", if en { "ltr" } else { "rtl" }).var("zoom", format!("{zoom}")).var("--ink", ink.clone()).var("--soft", soft.clone()).children(parse_html(&html));
                let name = format!("c.{}", if key == "dateStyle" && k == "stack" { "stack2" } else { k });
                let chosen = now == k;
                let me = self.clone();
                let value = k.to_string();
                h("button").class("look").class_if("on", chosen).attr("aria-pressed", if chosen { "true" } else { "false" })
                    .on_click(move || me.change(|v| set(v, &["desk", key], Value::String(value.clone()))))
                    .child(h("div").class("pic").attr("aria-hidden", "true").child(drawn))
                    .child(h("span").text(s.t(&name)))
            }))
        };
        let often = |key: &'static str, name: &str| {
            let now = d[key].as_i64().unwrap_or(60);
            let mut all = vec![15, 30, 60, 120, 180, 360, 720];
            if !all.contains(&now) {
                all.push(now);
            }
            all.sort_unstable();
            let options = all.into_iter().map(|m| (m.to_string(), if m < 60 || m % 60 != 0 { minutes(en, m) } else { hours(en, m / 60) })).collect();
            let _ = name;
            self.select(options, &now.to_string(), move |v, m| set(v, &["desk", key], Value::from(m.parse::<i64>().unwrap_or(60))))
        };
        // One or more voices for the morning or the evening; one always stays.
        let voices = |key: &'static str| -> Vec<El> {
            let evening = key == "adhkarEvening";
            let mut list: Vec<Vec<String>> = s.words.list("VOICES").iter().filter(|v| !evening || v.get(3).map(String::as_str) != Some("true")).cloned().collect();
            let at = if en { 2 } else { 1 };
            list.retain(|v| v.len() > at);
            list.sort_by(|a, b| calendar::compare(en, &a[at], &b[at]));
            let name = s.t(if evening { "k.vevening" } else { "k.vmorning" });
            let chosen: Vec<String> = d[key].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
            let buttons = list.iter().map(|v| {
                let on = chosen.contains(&v[0]);
                let (me, voice) = (self.clone(), v[0].clone());
                h("button").class("voice").class_if("on", on).attr("aria-pressed", if on { "true" } else { "false" }).text(v[at].clone()).on_click(move || {
                    me.change(|s| {
                        let mut now: Vec<Value> = s["desk"][key].as_array().cloned().unwrap_or_default();
                        if now.iter().any(|n| n.as_str() == Some(&voice)) {
                            if now.len() == 1 {
                                return;
                            }
                            now.retain(|n| n.as_str() != Some(&voice));
                        } else {
                            now.push(Value::String(voice.clone()));
                        }
                        set(s, &["desk", key], Value::Array(now));
                    })
                })
            });
            let boxed = h("div").class("voices").attr("role", "group").attr("aria-label", name.clone()).hidden_if(!d["adhkar"].as_bool().unwrap_or(false)).children(buttons);
            vec![self.row(&name, &s.t("k.voices.note"), vec![]), boxed]
        };
        let item = s.desk_item.as_str();
        let i = &d[item];
        let own: Vec<El> = match item {
            "clock" => {
                // The small line is only there for who still has it.
                let list: Vec<&str> = CLOCKS.iter().copied().filter(|&k| k != "line" || d["clockStyle"].as_str() == Some("line")).collect();
                vec![
                    self.group(s, "k.style"),
                    gallery(&list, "clockStyle"),
                    self.row(&s.t("k.hours"), "", vec![self.seg(vec![("12".into(), s.t("h.12")), ("24".into(), s.t("h.24"))], if hour24 { "24" } else { "12" }, |v, h| set(v, &["desk", "hour24"], Value::Bool(h == "24")))]),
                ]
            }
            "date" => vec![self.group(s, "k.style"), gallery(&DATES, "dateStyle"), choice("kind", "dateKind", "kind.", &["both", "hijri", "greg"], false)],
            "prayers" => vec![choice("view", "prayerView", "v.", &["all", "tall", "next"], false)],
            "reminders" => {
                let mut all = vec![on("adhkar", "adhkar", true)];
                all.extend(voices("adhkarMorning"));
                all.extend(voices("adhkarEvening"));
                all.push(on("virtue", "virtue", true));
                all
            }
            "hadith" => {
                let modes = ["random", "daily"].iter().map(|m| (m.to_string(), s.t(&format!("hm.{m}")))).collect();
                vec![
                    self.row(&s.t("k.hmode"), &s.t("k.hsource"), vec![self.seg(modes, d["hadithMode"].as_str().unwrap_or("random"), |v, m| set(v, &["desk", "hadithMode"], Value::String(m.into())))]),
                    self.row(&s.t("k.hevery"), "", vec![often("hadithEvery", "k.hevery")]).hidden_if(d["hadithMode"].as_str() == Some("daily")),
                    choice("hbuttons", "verseButtons", "b.", &["soft", "always", "none"], true),
                    on("htranslation", "translation", true),
                ]
            }
            _ => {
                let modes = ["random", "daily", "khatma"].iter().map(|m| (m.to_string(), s.t(&format!("m.{m}")))).collect();
                let mode = d["verseMode"].as_str().unwrap_or("random");
                let khatma = if mode == "khatma" {
                    let done = (s.kept["khatma"].as_f64().unwrap_or(0.0) / 62.36).floor() as i64;
                    let count = s.kept["khatmaCount"].as_i64().unwrap_or(0);
                    let note = if en {
                        format!("{done}% done{}", if count > 0 { format!(" · {count} completed before") } else { String::new() })
                    } else {
                        format!("وصلت {done}٪{}", if count > 0 { format!(" · أتممت {count} سابقًا") } else { String::new() })
                    };
                    let me = self.clone();
                    self.row(&s.t("k.khatma"), &note, vec![h("button").class("ghost").text(s.t("k.khatma.reset")).on_click(move || {
                        me.keep_desk(serde_json::json!({ "khatma": 0, "slot": "" }));
                    })])
                } else {
                    on("short", "verseShort", false)
                };
                let at = if en { 3 } else { 2 };
                let mut reciters: Vec<Vec<String>> = s.words.list("RECITERS").iter().filter(|r| r.len() > at).cloned().collect();
                reciters.sort_by(|a, b| calendar::compare(en, &a[at], &b[at]));
                let reciters = reciters.into_iter().map(|r| (r[0].clone(), r[at].clone())).collect();
                vec![
                    self.row(&s.t("k.mode"), "", vec![self.seg(modes, mode, |v, m| set(v, &["desk", "verseMode"], Value::String(m.into())))]),
                    self.row(&s.t("k.every"), "", vec![often("verseEvery", "k.every")]).hidden_if(mode == "daily"),
                    khatma,
                    choice("font", "verseFont", "f.", &["amiri", "scheherazade", "naskh"], false),
                    self.row(&s.t("k.reciter"), "", vec![self.select(reciters, d["reciter"].as_str().unwrap_or(""), |v, r| set(v, &["desk", "reciter"], Value::String(r.into())))]),
                    on("continuous", "continuous", true),
                    on("joined", "joined", true).hidden_if(!d["continuous"].as_bool().unwrap_or(false)),
                    choice("buttons", "verseButtons", "b.", &["soft", "always", "none"], false),
                    on("info", "verseInfo", false),
                    on("translation", "translation", false),
                    self.favorites(s),
                ]
            }
        };
        let item_on = i["on"].as_bool().unwrap_or(false);
        let sized = |k: &'static str, min: f64, max: f64, turned: bool| {
            let name = format!("k.{k}");
            let now = i[k].as_f64().unwrap_or(0.0);
            let key = item.to_string();
            self.row(&s.t(&name), &s.t(&format!("{name}.note")), vec![self.number(min, max, if turned { 100.0 - now } else { now }, move |v, n| set(v, &["desk", &key, k], whole(if turned { 100.0 - n } else { n })))])
        };
        let mut part = own;
        part.push(self.group(s, "k.size"));
        part.push(sized("scale", 30.0, 300.0, false));
        part.push(sized("opacity", 0.0, 100.0, true));
        part.push(sized("box", 0.0, 100.0, true));
        part.push(sized("blur", 0.0, 100.0, false));
        let part = h("div").class("rows").class_if("off", !item_on).attr_if("inert", "", !item_on).children(part);
        let times = h("div").class("rows").id("reckon").hidden_if(item != "prayers").children(if item == "prayers" { self.reckon(s) } else { Vec::new() });
        // Each piece as a small picture of the desktop, lit while it is on: two times three.
        let piece = |&k: &&'static str| {
            let (me, me2) = (self.clone(), self.clone());
            let enabled = d[k]["on"].as_bool().unwrap_or(false);
            // Its switch turns it on or off and shows it too.
            let switch = h("label").class("switch").child(h("input").attr("type", "checkbox").checked(enabled).on_change(move |on| {
                me2.change(|v| set(v, &["desk", k, "on"], Value::Bool(on)));
                me2.pick_desk(k);
            })).child(h("i"));
            h("div").class("piece").class_if("chosen", k == item).class_if("enabled", enabled).attr("data-item", k).on_click(move || me.pick_desk(k))
                .child(h("div").class("sight").class(k).attr("dir", "ltr").attr("aria-hidden", "true").html(&sight(k, &moment)))
                .child(switch)
                .child(h("button").class("name").attr("aria-pressed", if k == item { "true" } else { "false" }).text(s.t(&format!("i.{k}"))))
        };
        let cards = h("div").class("pieces").children(ITEMS.chunks(3).map(|three| h("div").children(three.iter().map(piece))));
        // Whose settings follow.
        let chosen = h("h3").class("piece-head").text(s.t(&format!("i.{item}")));
        // On which screen: all, the main one, or another.
        let mut where_: Vec<(String, String)> = vec![("all".into(), s.t("k.all")), ("primary".into(), s.t("mo.primary"))];
        for (n, sc) in s.screens.iter().enumerate().filter(|(_, sc)| !sc.primary) {
            where_.push((sc.name.clone(), format!("{} {}", s.t("screen"), n + 1)));
        }
        let monitor = d["monitor"].as_str().unwrap_or("primary");
        let is = if s.screens.iter().any(|sc| sc.primary && sc.name == monitor) { "primary" } else { monitor };
        let sizes = s.screens.iter().enumerate().map(|(n, sc)| format!("{}: \u{2066}{} × {}\u{2069}", if sc.primary { s.t("mo.primary") } else { format!("{} {}", s.t("screen"), n + 1) }, sc.width, sc.height)).collect::<Vec<_>>().join("، ");
        let me = self.clone();
        let tint = d["tint"].as_str().unwrap_or("").to_string();
        page.child(self.head(s, "desk", Some(&["desk"])))
            .child(self.master(s, "desk", "desk", "desk", &s.t("desk"), ""))
            .child(self.rows(s, "desk", vec![
                self.row(&s.t("k.on"), &sizes, vec![self.seg(where_, is, |v, m| set(v, &["desk", "monitor"], Value::String(m.into())))]),
                self.row(&s.t("k.arrange"), &s.t("k.arrange.note"), vec![
                    h("button").class("ghost").text(s.t("k.arrange.reset")).on_click(move || me.change(|v| set(v, &["desk", "places"], serde_json::json!({})))),
                    { let me = self.clone(); h("button").class("ghost").text(s.t("k.arrange.do")).on_click(move || (me.act)("desk_arrange", serde_json::json!({ "on": true }))) },
                ]),
                self.row(&s.t("k.color"), "", vec![self.color(&ink, |v, c| set(v, &["desk", "color"], Value::String(c.into())))]),
                self.row(&s.t("k.accent"), &s.t("k.accent.note"), vec![self.color(&soft, |v, c| set(v, &["desk", "accent"], Value::String(c.into())))]),
                self.row(&s.t("k.tint"), &s.t("k.tint.note"), vec![
                    { let me = self.clone(); h("button").class("ghost").text(s.t("k.tint.auto")).on_click(move || me.change(|v| set(v, &["desk", "tint"], Value::String(String::new())))) },
                    self.color(if tint.is_empty() { "#000000" } else { &tint }, |v, c| set(v, &["desk", "tint"], Value::String(c.into()))),
                ]),
                cards,
                chosen,
            ]))
            .child(times)
            .child(h("div").class("rows").class_if("off", !s.on("desk")).attr("data-rows", "desk").child(part))
    }

    /// The one place that says when the prayers are: for the desktop, for Notchi and
    /// for the notices, also while the piece itself is off.
    fn reckon(&self, s: &State) -> Vec<El> {
        let d = &s.settings["desk"];
        let en = s.settings["lang"].as_str() == Some("en");
        let mut ways = vec![("auto".to_string(), s.t("k.method.auto"))];
        // The ways of working out the times (MonQuranPrayer.METHODS), each with its two names.
        ways.extend(s.words.list("METHODS").iter().map(|m| (m[0].clone(), m[if en { 2 } else { 1 }].clone())));
        let sources = ["online", "offline"].iter().map(|o| (o.to_string(), s.t(&format!("s.{o}")))).collect();
        let mut out = vec![
            self.group(s, "k.reckon"),
            self.foot_note(s.t("k.reckon.note")),
            self.city(s),
            self.row(&s.t("k.method"), &s.t("k.method.note"), vec![self.select(ways, d["prayerMethod"].as_str().unwrap_or("auto"), |v, m| set(v, &["desk", "prayerMethod"], Value::String(m.into())))]),
            self.row(&s.t("k.source"), &s.t("k.source.note"), vec![self.seg(sources, d["prayerSource"].as_str().unwrap_or("online"), |v, o| set(v, &["desk", "prayerSource"], Value::String(o.into())))]),
            self.row(&s.t("k.notify"), &s.t("k.notify.note"), vec![self.toggle(d["prayerNotify"].as_bool().unwrap_or(false), |v, on| set(v, &["desk", "prayerNotify"], Value::Bool(on)))]),
            self.group(s, "k.tune"),
            self.foot_note(s.t("k.tune.note")),
        ];
        for k in ["fajr", "dhuhr", "asr", "maghrib", "isha"] {
            let name = prayer_name(s, en, k);
            out.push(self.row(&name, "", vec![self.number(-30.0, 30.0, d["prayerTune"][k].as_f64().unwrap_or(0.0), move |v, n| set(v, &["desk", "prayerTune", k], whole(n)))]));
        }
        out
    }

    /// The city: typed, then chosen. Shown here as it is now.
    fn city(&self, s: &State) -> El {
        let d = &s.settings["desk"];
        let en = s.settings["lang"].as_str() == Some("en");
        let place = if d["place"].is_object() { Some(d["place"].clone()) } else { guess(s) };
        let name = place.as_ref().and_then(|p| p[if en { "en" } else { "ar" }].as_str().map(String::from)).unwrap_or_default();
        let typing = s.city.as_ref();
        let (me, typed, left) = (self.clone(), self.clone(), self.clone());
        // All of it chosen when it is pressed, as input.select() on focus; what is typed is looked for.
        // A box of its own, not one on a line of words, whose baseline would move it part of a pixel.
        let input = h("input").class("text").var("display", "flex").attr("placeholder", s.t("k.city.type")).attr("aria-label", s.t("k.city")).attr("spellcheck", "false").attr("autocomplete", "off").attr("data-select-all", "")
            .child(editor(typing.map_or(&name, |c| &c.query), &s.t("k.city.type")))
            .on_edit(move |q| typed.city_search(q))
            .on_blur(move || {
                left.state.borrow_mut().city = None;
                left.dirty.set(true);
            })
            .on_key(move |code| me.city_key(code));
        let mut options = h("div").class("options");
        match typing.filter(|c| !c.items.is_empty() || !c.note.is_empty()) {
            None => options = options.attr("hidden", ""),
            Some(c) => {
                for (k, (name, sub, place)) in c.items.iter().enumerate() {
                    let (me, place) = (self.clone(), place.clone());
                    // Pressed, the field keeps the focus, as mousedown's preventDefault.
                    options = options.child(h("button").class_if("on", k == c.at).attr("data-keep-focus", "").attr_if("data-into-view", "", k == c.at).on_click(move || me.city_take(place.clone())).child(h("b").text(name.clone())).child(h("span").text(sub.clone())));
                }
                if !c.note.is_empty() {
                    options = options.child(h("small").text(c.note.clone()));
                }
            }
        }
        let note = s.t(if d["place"].is_object() { "k.city.note" } else { "k.city.guess" });
        h("div").class("row").class("over").child(label(&s.t("k.city"), &note)).child(h("div").class("city").child(input).child(options))
    }

    /// What is typed is looked for among the cities the program knows, at once; a moment
    /// later of Open-Meteo too, for any town in the world.
    fn city_search(&self, typed: &str) {
        let q = typed.trim().to_string();
        let f = fold(&q);
        let near = if f.chars().count() < 2 {
            Vec::new()
        } else {
            let s = self.state.borrow();
            let en = s.settings["lang"].as_str() == Some("en");
            let at = |n: &str| fold(n).find(&f).map(|b| fold(n)[..b].chars().count());
            let mut found: Vec<(usize, &Vec<String>)> = s.words.list("CITIES").iter().filter(|c| c.len() > 6).filter_map(|c| [c.get(1), c.get(2)].into_iter().flatten().filter_map(|n| at(n)).min().map(|i| (i, c))).collect();
            found.sort_by_key(|x| x.0);
            found.into_iter().take(5).map(|(_, c)| (c[if en { 2 } else { 1 }].clone(), c[if en { 1 } else { 2 }].clone(), city_place(c))).collect()
        };
        let wait = self.state.borrow().t("k.city.wait");
        let mut s = self.state.borrow_mut();
        let c = s.city.get_or_insert_with(Default::default);
        c.query = typed.to_string();
        c.asked = None;
        c.at = 0;
        if near.is_empty() && f.chars().count() < 2 {
            c.items.clear();
            c.near.clear();
            c.note.clear();
            c.due = None;
        } else {
            c.items = near.clone();
            c.near = near;
            c.note = wait;
            c.due = Some(std::time::Instant::now() + std::time::Duration::from_millis(280));
        }
        drop(s);
        self.dirty.set(true);
    }

    /// The towns asked for come, or the time to ask came. True while it waits.
    pub(crate) fn city_tick(&self) -> bool {
        let mut s = self.state.borrow_mut();
        let en = s.settings["lang"].as_str() == Some("en");
        let (none, offline) = (s.t("k.city.none"), s.t("k.city.offline"));
        let Some(c) = &mut s.city else {
            return false;
        };
        if let Some(due) = c.due {
            if std::time::Instant::now() < due {
                return true;
            }
            c.due = None;
            let q = c.query.trim().to_string();
            let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=12&language={}&format=json", crate::net::escape(&q), if en { "en" } else { "ar" });
            c.asked = Some((q, crate::net::ask(url)));
        }
        let Some((q, rx)) = &c.asked else {
            return false;
        };
        let reply = match rx.try_recv() {
            Ok(reply) => reply,
            Err(std::sync::mpsc::TryRecvError::Empty) => return true,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
        };
        // Only for what is still typed.
        let still = c.query.trim() == q;
        c.asked = None;
        if !still {
            return false;
        }
        match reply.and_then(|r| serde_json::from_str::<Value>(&r).ok()) {
            Some(found) => {
                let spot = |a: f64, b: f64| format!("{a:.1},{b:.1}");
                let known: std::collections::HashSet<String> = c.near.iter().map(|n| spot(n.2["lat"].as_f64().unwrap_or(0.0), n.2["lng"].as_f64().unwrap_or(0.0))).collect();
                let sep = if en { ", " } else { "، " };
                let more = found["results"].as_array().into_iter().flatten().filter(|r| r["timezone"].as_str().is_some_and(|z| !z.is_empty())).filter_map(|r| {
                    let (lat, lng) = (r["latitude"].as_f64()?, r["longitude"].as_f64()?);
                    if known.contains(&spot(lat, lng)) {
                        return None;
                    }
                    let name = r["name"].as_str().unwrap_or("").to_string();
                    let sub = [&r["admin1"], &r["country"]].iter().filter_map(|x| x.as_str()).filter(|x| !x.is_empty() && *x != name).collect::<Vec<_>>().join(sep);
                    let label = if sub.is_empty() { name.clone() } else { format!("{name}{sep}{sub}") };
                    let round = |v: f64| (v * 1e4).round() / 1e4;
                    let place = serde_json::json!({ "key": format!("geo-{}", r["id"]), "ar": label, "en": label, "lat": round(lat), "lng": round(lng), "tz": r["timezone"], "method": method_for(r["country_code"].as_str().unwrap_or("")) });
                    Some((name, sub, place))
                });
                c.items = c.near.iter().cloned().chain(more).collect();
                c.note = if c.items.is_empty() { none } else { String::new() };
            }
            None => {
                c.items = c.near.clone();
                c.note = offline;
            }
        }
        c.at = 0;
        drop(s);
        self.dirty.set(true);
        false
    }

    /// The keys in the city's field: Escape leaves it, Enter takes the town lit, the arrows
    /// go round the towns.
    fn city_key(&self, code: u32) -> bool {
        match code {
            0x1B => {
                crate::dom::blur_soon();
                true
            }
            0x0D => {
                let place = self.state.borrow().city.as_ref().and_then(|c| c.items.get(c.at).map(|i| i.2.clone()));
                place.is_some_and(|p| {
                    self.city_take(p);
                    true
                })
            }
            0x26 | 0x28 => {
                let mut s = self.state.borrow_mut();
                let Some(c) = s.city.as_mut().filter(|c| !c.items.is_empty()) else {
                    return false;
                };
                let n = c.items.len();
                c.at = if code == 0x28 { (c.at + 1) % n } else { (c.at + n - 1) % n };
                drop(s);
                self.dirty.set(true);
                true
            }
            _ => false,
        }
    }

    /// A town chosen: the program's place from now on; the field is left.
    fn city_take(&self, place: Value) {
        self.state.borrow_mut().city = None;
        self.change(|v| set(v, &["desk", "place"], place));
        crate::dom::blur_soon();
    }

    /// The verses with a heart.
    fn favorites(&self, s: &State) -> El {
        let list = s.kept["favorites"].as_array().map_or(0, Vec::len);
        let note = if list == 0 {
            s.t("k.favorites.none")
        } else if s.settings["lang"].as_str() == Some("en") {
            format!("{list} kept. Press one to show it on the desktop")
        } else {
            format!("{list} محفوظة. اضغط على آية لتظهر على سطح المكتب")
        };
        // Opened, each verse: its sura and number, and its words; pressed, it is shown on the
        // desktop; its cross takes it out of the list.
        self.details(s, "favorites", "rules", label(&s.t("k.favorites"), &note), || {
            let mut body = h("div").class("rules-body");
            let Some(q) = self.quran() else {
                return body;
            };
            let en = s.settings["lang"].as_str() == Some("en");
            let kept: Vec<u64> = s.kept["favorites"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect();
            for &i in &kept {
                let (mut k, mut first) = (0usize, 0u64);
                while k < q.suras.len() && first + q.suras[k].2 <= i {
                    first += q.suras[k].2;
                    k += 1;
                }
                let Some(sura) = q.suras.get(k) else {
                    continue;
                };
                let me = self.clone();
                let show = h("button").on_click(move || me.keep_desk(serde_json::json!({ "verse": i })))
                    .child(h("b").text(format!("{} {}", if en { &sura.1 } else { &sura.0 }, i - first + 1)))
                    .child(h("span").attr("lang", "ar").attr("dir", "rtl").text(q.verses.get(i as usize).cloned().unwrap_or_default()));
                let (me, rest) = (self.clone(), kept.iter().copied().filter(|&f| f != i).collect::<Vec<_>>());
                let gone = h("button").text("✕").attr("title", s.t("adv.del")).attr("aria-label", s.t("adv.del")).on_click(move || me.keep_desk(serde_json::json!({ "favorites": rest })));
                body = body.child(h("div").class("fav").child(show).child(gone));
            }
            body
        })
    }

    /// As keepDesk: what the desktop keeps, changed here and told to the program.
    pub(crate) fn keep_desk(&self, patch: Value) {
        {
            let mut st = self.state.borrow_mut();
            if !st.kept.is_object() {
                st.kept = serde_json::json!({});
            }
            if let Some(all) = patch.as_object() {
                for (k, v) in all {
                    st.kept[k] = v.clone();
                }
            }
        }
        self.dirty.set(true);
        self.ask("desk_keep", serde_json::json!({ "patch": patch }), |me, r| {
            if let Err(e) = r {
                me.fail(&e);
            }
        });
    }

    /// The Quran, read from desk/quran.js the first time it is needed.
    fn quran(&self) -> Option<std::rc::Rc<Quran>> {
        if let Some(q) = self.quran.borrow().clone() {
            return Some(q);
        }
        let file = (self.read)("desk/quran.js")?;
        let line = |name: &str| file.lines().find_map(|l| l.trim_start().strip_prefix(name)).map(|l| l.trim().trim_end_matches(',').to_string());
        let suras: Vec<Value> = serde_json::from_str(&line("surahs:")?).ok()?;
        let words: String = serde_json::from_str(&line("ar:")?).ok()?;
        let q = std::rc::Rc::new(Quran {
            suras: suras.iter().map(|s| (s[0].as_str().unwrap_or("").to_string(), s[1].as_str().unwrap_or("").to_string(), s[3].as_u64().unwrap_or(0))).collect(),
            verses: words.split('\n').map(String::from).collect(),
        });
        *self.quran.borrow_mut() = Some(q.clone());
        Some(q)
    }
}

/// The suras, each with its Arabic and English names and how many verses it has; the
/// verses of the whole Quran in order.
pub struct Quran {
    suras: Vec<(String, String, u64)>,
    verses: Vec<String>,
}

/// The city being typed: what is typed, the towns found, the one lit, the small words under
/// them; when to ask the internet, and what was asked of it.
#[derive(Default)]
pub struct City {
    query: String,
    items: Vec<(String, String, Value)>,
    near: Vec<(String, String, Value)>,
    at: usize,
    note: String,
    due: Option<std::time::Instant>,
    asked: Option<(String, std::sync::mpsc::Receiver<Option<String>>)>,
}

/// As panel-desk.js compares names: small letters, Arabic without its marks and with its
/// alifs, yaa and taa marbuta made one.
fn fold(x: &str) -> String {
    x.to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\u{64B}'..='\u{65F}' | '\u{670}' | '\u{640}'))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            c => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// The method each country's own calendars follow; the rest, the Muslim World League's (prayer.js).
fn method_for(cc: &str) -> &'static str {
    match cc.to_uppercase().as_str() {
        "SA" | "YE" | "BH" => "makkah",
        "AE" => "dubai",
        "KW" => "kuwait",
        "QA" => "qatar",
        "JO" | "PS" => "jordan",
        "EG" | "SD" | "LY" => "egypt",
        "TR" => "turkey",
        "MA" => "morocco",
        "PK" | "IN" | "BD" | "AF" => "karachi",
        "MY" | "ID" | "SG" | "BN" => "sea",
        "US" | "CA" => "isna",
        "FR" => "france",
        _ => "mwl",
    }
}

/// A city the program knows, as the place it keeps.
fn city_place(c: &[String]) -> Value {
    serde_json::json!({ "key": c[0], "ar": c[1], "en": c[2], "lat": c[3].parse::<f64>().ok(), "lng": c[4].parse::<f64>().ok(), "tz": c[5], "method": c[6] })
}

/// A first guess from the computer's time zone, before anything is chosen.
fn guess(s: &State) -> Option<Value> {
    let zone = calendar::own_zone();
    s.words.list("CITIES").iter().find(|c| c.len() > 6 && c[5] == zone).map(|c| city_place(c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::Event;
    use serde_json::json;

    fn page_file(f: &str) -> String {
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui").join(f)).unwrap()
    }

    thread_local! {
        /// The page's words, read once.
        static WORDS: std::rc::Rc<crate::words::Words> = {
            let js = ["app.js", "panel-desk.js", "panel-dock.js", "panel-control.js", "desk/looks.js", "desk/prayer.js"].map(page_file);
            std::rc::Rc::new(crate::words::Words::from_js(&js.each_ref().map(String::as_str)))
        };
    }

    /// The panel with the page's words, on one of its pages.
    fn panel(settings: Value, page: &str) -> Panel {
        let p = Panel::new(settings, String::new());
        p.state.borrow_mut().words = WORDS.with(Clone::clone);
        p.state.borrow_mut().page = page.into();
        p
    }

    fn draw(p: &Panel) -> El {
        let s = p.state.borrow();
        match s.page.as_str() {
            "desk" => p.desk(h("section"), &s),
            "dock" => p.dock(h("section"), &s),
            _ => p.control(h("section"), &s),
        }
    }

    fn all<'a>(e: &'a El, out: &mut Vec<&'a El>) {
        out.push(e);
        e.kids.iter().for_each(|k| all(k, out));
    }

    /// The row whose name is this.
    fn row<'a>(page: &'a El, name: &str) -> Option<&'a El> {
        let mut every = Vec::new();
        all(page, &mut every);
        every.into_iter().find(|e| {
            let mut under = Vec::new();
            all(e, &mut under);
            e.classes.iter().any(|c| c == "row") && under.iter().any(|u| u.text.as_deref() == Some(name))
        })
    }

    /// The signs of the pieces are those of the page, mark by mark.
    #[test]
    fn the_signs_are_the_page_s() {
        let looks = page_file("desk/looks.js");
        let block = looks.split_once("const SIGHTS = {").unwrap().1.split_once("\n  };").unwrap().0;
        let shapes = |t: &str| t.split(" d=\"").skip(1).map(|p| p.split('"').next().unwrap().to_string()).collect::<Vec<_>>();
        let p = panel(json!({"lang": "en", "desk": {}}), "desk");
        let s = p.state.borrow();
        let moment = Moment::now(&s, true);
        let ours: String = ITEMS.iter().map(|k| sight(k, &moment)).collect();
        assert_eq!(shapes(block), shapes(&ours));
        let rects: usize = block.split("lines([").skip(1).map(|l| l.split("])").next().unwrap().matches('[').count() + 1).sum();
        assert_eq!(rects, ours.matches("<rect").count());
        assert!(ITEMS.iter().all(|k| !sight(k, &moment).is_empty() && block.contains(&format!("\n    {k}: "))));
    }

    #[test]
    fn joined_is_offered_while_reciting_goes_on() {
        for continuous in [true, false] {
            let p = panel(json!({"lang": "en", "desk": {"on": true, "verse": true, "continuous": continuous, "joined": false}}), "desk");
            p.state.borrow_mut().desk_item = "verse".into();
            let name = p.state.borrow().t("k.joined");
            assert_ne!(name, "k.joined");
            let page = draw(&p);
            let row = row(&page, &name).expect("its row");
            assert_eq!(row.attrs.iter().any(|a| a.0 == "hidden"), !continuous);
            let mut under = Vec::new();
            all(row, &mut under);
            let press = under.iter().find_map(|e| e.on_change.clone()).expect("its switch");
            press(&Event::Change(true));
            assert_eq!(p.state.borrow().settings["desk"]["joined"], true);
        }
    }

    #[test]
    fn every_way_of_reckoning_is_offered() {
        let p = panel(Value::Null, "desk");
        assert_eq!(p.state.borrow().words.list("METHODS").len(), 13);
    }

    #[test]
    fn set_makes_the_way_there() {
        for odd in [Value::Null, json!(3), json!([1]), json!({"desk": null}), json!({"desk": "x"})] {
            let mut v = odd;
            set(&mut v, &["desk", "prayerTune", "asr"], json!(2));
            assert_eq!(v["desk"]["prayerTune"]["asr"], 2);
        }
    }

    /// Settings gone wrong are shown, and each thing pressed, without a panic.
    #[test]
    fn odd_settings_do_no_harm() {
        let odd = [Value::Null, json!(1), json!("ع"), json!([]), json!([null, 1, {}]), json!({}), json!(true)];
        let defaults: Value = serde_json::from_str(&page_file("../defaults.json")).unwrap();
        for part in ["desk", "dock", "control"] {
            let mut cases = odd.to_vec();
            cases.extend(odd.iter().map(|o| json!({ part: o })));
            for key in defaults[part].as_object().unwrap().keys() {
                cases.extend(odd.iter().map(|o| {
                    let mut v = defaults.clone();
                    v[part]["on"] = json!(true);
                    v[part][key] = o.clone();
                    v
                }));
            }
            for case in cases {
                for item in ITEMS {
                    let p = panel(case.clone(), part);
                    p.state.borrow_mut().desk_item = item.into();
                    p.state.borrow_mut().dock_item = 0;
                    let page = draw(&p);
                    let mut every = Vec::new();
                    // Without what is above, the same on every page (controls.rs).
                    let above = |k: &El| k.classes.iter().any(|c| c == "page-head" || c == "master");
                    page.kids.iter().filter(|k| !above(k)).for_each(|k| all(k, &mut every));
                    for e in every {
                        let events = [(&e.on_click, Event::Click), (&e.on_change, Event::Change(true)), (&e.on_change, Event::Pick("x".into())), (&e.on_input, Event::Input(3.0)), (&e.on_edit, Event::Edit("a".into())), (&e.on_commit, Event::Commit("a".into()))];
                        for (does, event) in events {
                            if let Some(does) = does {
                                does(&event);
                            }
                        }
                    }
                    draw(&p);
                    if part != "desk" {
                        break;
                    }
                }
            }
        }
    }
}
