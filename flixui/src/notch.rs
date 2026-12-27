//! The page of Notchi, as panel-notch.js builds it: a picture of it as it will be,
//! and below it a tab for each thing that can be set.
use crate::controls::{auto_dir, fmt, label, whole};
use crate::dom::{h, El};
use crate::panel::{icon, Panel, State};
use serde_json::{json, Value};

const SHADES: [&str; 6] = ["#000000", "#16181d", "#16233a", "#2b2140", "#10302a", "#e9edf4"];
const EYES: [&str; 8] = ["pill", "dots", "round", "shiny", "smile", "cat", "robot", "one"];
const EDGES: [&str; 4] = ["spin", "twin", "pulse", "flash"];
const LIGHTS: [&str; 7] = ["", "#ff375f", "#ffd60a", "#30d158", "#64d2ff", "#bf5af2", "#ffffff"];
/// Each tab and its picture.
pub(crate) const TABS: [(&str, &str); 17] = [
    ("place", "screen"), ("look", "look"), ("small", "strip"), ("pages", "pages"), ("notice", "remind"), ("keys", "keys"), ("music", "note"), ("timer", "timer"), ("water", "water"),
    ("shelf", "shelf"), ("tasks", "tasks"), ("calendar", "calendar"), ("prayers", "prayer"), ("dhikr", "moon"), ("control", "sliders"), ("remind", "alarm"), ("weather", "sky"),
];
/// Notchi's own pages and their pictures.
const PAGES: [(&str, &str); 12] = [
    ("home", "home"), ("music", "note"), ("timer", "timer"), ("water", "water"), ("shelf", "shelf"), ("tasks", "tasks"), ("calendar", "calendar"), ("prayers", "prayer"), ("control", "sliders"), ("remind", "alarm"), ("weather", "sky"), ("notes", "remind"),
];
const SLOTS: [&str; 11] = ["none", "eyes", "clock", "date", "weather", "prayer", "battery", "cpu", "ram", "tasks", "water"];
const SETS: [[&str; 3]; 6] = [["none", "eyes", "none"], ["eyes", "none", "clock"], ["none", "clock", "none"], ["weather", "eyes", "clock"], ["date", "eyes", "clock"], ["battery", "clock", "prayer"]];
/// The melodies Notchi plays itself (control/ring.js), and the recordings for a prayer.
const RINGS: [&str; 5] = ["bells", "drop", "wood", "soft", "alarm"];
const RECORDED: [&str; 1] = ["falah"];

/// An icon of the program's own windows (control/icons.js).
fn pc_icon(name: &str) -> String {
    icon(&format!("pc:{name}"))
}

/// A value as JavaScript's String() writes it.
fn js(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => fmt(n.as_f64().unwrap_or(0.0)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "undefined".into(),
        other => other.to_string(),
    }
}

/// A setting of Notchi by its name, such as "look.fill".
fn at<'a>(notch: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(notch, |v, k| &v[k])
}

/// Sets it. What is on the way and holds nothing (a word, a number) is begun again:
/// indexing it would end the program.
fn put(v: &mut Value, path: &str, value: Value) {
    *["notch"].into_iter().chain(path.split('.')).fold(v, |v, k| {
        if !v.is_object() {
            *v = json!({});
        }
        &mut v[k]
    }) = value;
}

/// One end of how long a reminder waits by chance. The two never cross: the one that is
/// moved takes the other along.
fn put_end(v: &mut Value, least: bool, n: f64) {
    let (k, other) = if least { ("remind.least", "remind.most") } else { ("remind.most", "remind.least") };
    put(v, k, whole(n));
    let past = at(&v["notch"], other).as_f64().is_some_and(|o| if least { n > o } else { n < o });
    if past {
        put(v, other, whole(n));
    }
}

/// The words of the page: under "o.", with `{0}` filled.
fn ot(s: &State, k: &str, v: &str) -> String {
    s.t(&format!("o.{k}")).replace("{0}", v)
}

/// What a setting does, under its name, if the page says.
fn noted(s: &State, k: &str) -> String {
    s.words.get(&format!("o.{k}."), s.settings["lang"].as_str() == Some("en")).unwrap_or("").to_string()
}

fn minutes(s: &State, v: &Value) -> String {
    match v.as_f64() {
        Some(n) if n != 0.0 => ot(s, "v.min", &fmt(n)),
        _ => ot(s, "v.off", ""),
    }
}

impl Panel {
    pub(crate) fn pick_notch_tab(&self, k: &str) {
        self.state.borrow_mut().notch_tab = k.to_string();
        self.dirty.set(true);
    }

    pub(crate) fn notch(&self, page: El, s: &State) -> El {
        let c = &s.settings["notch"];
        let l = &c["look"];
        // The color of the eyes on the cards with eyes, as on Notchi.
        let eyes_color = l["eyesColor"].as_str().unwrap_or("");
        let page = match eyes_color {
            "app" => page.var("--own", "var(--accent)").var("--own2", "var(--accent-2)"),
            "" => page,
            col => page.var("--own", col.to_string()).var("--own2", format!("color-mix(in srgb, {col}, #fff 38%)")),
        };
        let tab = s.notch_tab.as_str();
        let tabs = h("div").class("tabs").attr("role", "tablist").children(TABS.iter().map(|&(k, pic)| {
            let me = self.clone();
            h("button").class("tab").class_if("on", k == tab).attr("role", "tab").attr("value", k).attr("aria-selected", if k == tab { "true" } else { "false" })
                .html(&format!("{}<span>{}</span>", pc_icon(pic), escape(&ot(s, k, ""))))
                .on_click(move || me.pick_notch_tab(k))
        }));
        page.child(self.head(s, "notch", Some(&["notch"])))
            .child(h("div").id("notch-small").class("n-screen").child(self.small_notch(s)))
            .child(self.master(s, "notch", "notch", "notch", &s.t("notch"), ""))
            .child(tabs)
            .child(h("div").id("notch-body").children(self.notch_body(s)))
    }

    /// Notchi as it will look, above everything.
    fn small_notch(&self, s: &State) -> El {
        let c = &s.settings["notch"];
        let l = &c["look"];
        let color = l["color"].as_str().unwrap_or("#000000");
        let part = |i: usize| color.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(0) as f64;
        let (r, g, b) = (part(1), part(3), part(5));
        let light = 0.299 * r + 0.587 * g + 0.114 * b > 150.0;
        let small = &c["small"];
        let places = [small["left"].as_str().unwrap_or("none"), small["middle"].as_str().unwrap_or("none"), small["right"].as_str().unwrap_or("none")];
        let mut el = notch_shape(s, &places)
            .class(l["shape"].as_str().unwrap_or("edge"))
            .class_if("blind", !c["eyes"].as_bool().unwrap_or(false))
            .class_if("glossy", l["gloss"].as_bool().unwrap_or(false))
            .class_if("lit", c["border"]["on"].as_bool().unwrap_or(false))
            .var("--back", format!("{} {} {}", r, g, b))
            .var("--ink", if light { "18 20 26" } else { "255 255 255" })
            .var("--fill", fmt(l["fill"].as_f64().unwrap_or(100.0) / 100.0))
            .var("--tall", format!("{}px", fmt(l["thick"].as_f64().unwrap_or(34.0))))
            .var("zoom", fmt(c["scale"].as_f64().unwrap_or(100.0) / 100.0))
            .var("--x", js(&c["place"]["x"]));
        if let Some(edge) = c["border"]["color"].as_str().filter(|e| !e.is_empty()) {
            el = el.var("--edge", edge.to_string());
        }
        el
    }

    /// The head of the open tab and what can be set in it.
    fn notch_body(&self, s: &State) -> Vec<El> {
        let c = &s.settings["notch"];
        let tab = s.notch_tab.clone();
        let is_page = PAGES.iter().any(|p| p.0 == tab) && tab != "home";
        let part = if tab == "prayers" { "prayer".to_string() } else { tab.clone() };
        let me = self.clone();
        let t2 = tab.clone();
        let back = h("button").class("ghost").text(ot(s, "back", "")).on_click(move || {
            let d = me.state.borrow().defaults["notch"].clone();
            me.change(|v| {
                if t2 == "pages" {
                    put(v, "order", d["order"].clone());
                    put(v, "hidden", json!([]));
                } else {
                    put(v, &part, d[&part].clone());
                }
                if t2 == "look" {
                    for k in ["scale", "eyes", "border"] {
                        put(v, k, d[k].clone());
                    }
                }
            });
            me.toast("reset.done", false);
        });
        let mut head = h("div").class("tab-head").child(h("h3").text(ot(s, &tab, "")));
        if is_page {
            let (me, t3) = (self.clone(), tab.clone());
            head = head.child(h("button").class("ghost").class_if("off", !s.on("notch")).attr("data-rows", "notch").var("pointer-events", if s.on("notch") { "auto" } else { "none" }).text(ot(s, "show", "")).on_click(move || (me.act)("notch_open", json!({ "page": t3 }))));
        }
        let mut out = vec![head.child(back)];
        out.extend(self.notch_tab_body(s, c));
        out
    }

    fn notch_tab_body(&self, s: &State, c: &Value) -> Vec<El> {
        let within = |kids: Vec<El>| self.rows(s, "notch", kids);
        let said = |k: &str| self.foot_note(ot(s, k, ""));
        let flip = |path: &'static str, name: &str| {
            self.row(&ot(s, name, ""), &noted(s, name), vec![self.toggle(at(c, path).as_bool().unwrap_or(false), move |v, on| put(v, path, Value::Bool(on)))])
        };
        let n_flip = |path: &'static str| flip(path, path);
        let number = |path: &'static str, min: f64, max: f64, note: Option<String>| {
            self.row(&ot(s, path, ""), &note.unwrap_or_else(|| noted(s, path)), vec![self.number(min, max, at(c, path).as_f64().unwrap_or(min), move |v, n| put(v, path, whole(n)))])
        };
        // Choices beside each other; a value that is not a word goes there and back as text.
        let choice = |path: &'static str, values: Vec<Value>, words: &dyn Fn(&Value) -> String, name: &str| {
            let options = values.iter().map(|v| (js(v), words(v))).collect();
            self.row(&ot(s, name, ""), &noted(s, name), vec![self.seg(options, &js(at(c, path)), move |v, o| {
                if let Some(x) = values.iter().find(|x| js(x) == o) {
                    put(v, path, x.clone());
                }
            })])
        };
        let words_of = |prefix: &'static str| move |v: &Value| ot(s, &format!("{prefix}{}", js(v)), "");
        let strs = |list: &[&str]| list.iter().map(|x| json!(x)).collect::<Vec<Value>>();
        let nums = |list: &[i64]| list.iter().map(|x| json!(x)).collect::<Vec<Value>>();
        // A choice among more, as a list; what is set now is one of them, even if not offered.
        let pick = |path: &'static str, values: Vec<Value>, words: &dyn Fn(&Value) -> String, more: Vec<El>| {
            let now = at(c, path).clone();
            let mut all = values.clone();
            if !all.iter().any(|x| js(x) == js(&now)) {
                all.push(now.clone());
            }
            let options = all.iter().map(|v| (js(v), words(v))).collect();
            let mut controls = more;
            let me = self.clone();
            controls.push(self.select(options, &js(&now), move |v, o| {
                let x = values.iter().find(|x| js(x) == o).cloned().unwrap_or_else(|| json!(o));
                put(v, path, x);
                // Another sound: the one that is heard is over.
                if path == "prayer.sound" {
                    (me.act)("sound_stop", Value::Null);
                }
            }));
            self.row(&ot(s, path, ""), &noted(s, path), controls)
        };
        let ghost = |text: String| h("button").class("ghost").text(text);
        let minutes_of = |v: &Value| minutes(s, v);
        let melody = |path: &'static str, volume: &'static str, more: &[&str], hidden: bool| {
            let mut values = vec!["none".to_string()];
            values.extend(RINGS.iter().map(|r| r.to_string()));
            values.extend(more.iter().map(|r| r.to_string()));
            let values = values.into_iter().map(Value::String).collect();
            pick(path, values, &|v| ot(s, &format!("r.{}", js(v)), ""), {
                let (me, heard) = (self.clone(), path == "prayer.sound" && s.busy.contains("sound"));
                vec![ghost(ot(s, if heard { "prayer.stop" } else { "try_" }, "")).hidden_if(hidden).on_click(move || me.try_sound(path, volume))]
            })
        };
        // Cards that show what they stand for.
        let cards = |path: &'static str, values: &[&str], draw: &dyn Fn(&str) -> Vec<El>, cls: &str| {
            let now = js(at(c, path));
            h("div").class("picks").class(cls).class_if("off", !s.on("notch")).attr("data-rows", "notch").var("pointer-events", if s.on("notch") { "auto" } else { "none" }).children(values.iter().map(|&v| {
                let (me, value) = (self.clone(), v.to_string());
                h("button").class("pick").attr("value", v).class_if("on", now == v).attr("aria-pressed", if now == v { "true" } else { "false" })
                    .on_click(move || me.change(|s| put(s, path, Value::String(value.clone()))))
                    .children(draw(v))
            }))
        };
        let hidden_list = |path: &'static str, keys: &[&'static str], word: &'static str| {
            let hidden: Vec<String> = at(c, path).as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
            keys.iter().map(|&k| {
                self.row(&ot(s, &format!("{word}{k}"), ""), "", vec![self.toggle(!hidden.iter().any(|x| x == k), move |v, on| {
                    let mut now: Vec<Value> = at(&v["notch"], path).as_array().cloned().unwrap_or_default();
                    now.retain(|x| x.as_str() != Some(k));
                    if !on {
                        now.push(json!(k));
                    }
                    put(v, path, Value::Array(now));
                })])
            }).collect::<Vec<El>>()
        };
        let two = |kids: Vec<El>| h("div").class("rows").class("two").class_if("off", !s.on("notch")).attr("data-rows", "notch").var("pointer-events", if s.on("notch") { "auto" } else { "none" }).children(kids);

        match s.notch_tab.as_str() {
            "place" => {
                let mut rows = Vec::new();
                if s.screens.len() > 1 {
                    let mut where_ = vec![("primary".to_string(), s.t("mo.primary"))];
                    for (n, sc) in s.screens.iter().enumerate().filter(|(_, sc)| !sc.primary) {
                        where_.push((sc.name.clone(), format!("{} {}", s.t("screen"), n + 1)));
                    }
                    rows.push(self.row(&ot(s, "monitor_", ""), "", vec![self.seg(where_, c["monitor"].as_str().unwrap_or(""), |v, m| put(v, "monitor", json!(m)))]));
                }
                rows.push(choice("open", strs(&["hover", "click"]), &words_of("open."), "open_"));
                rows.push(n_flip("place.last"));
                rows.push(n_flip("place.stay"));
                rows.push(n_flip("place.icons"));
                let me = self.clone();
                rows.push(self.row(&ot(s, "place.x", ""), &noted(s, "place.x"), vec![ghost(ot(s, "place.x.do", "")).on_click(move || me.change(|v| put(v, "place.x", json!(0.5))))]));
                rows.push(n_flip("place.locked"));
                rows.push(choice("place.full", strs(&["hide", "stay"]), &words_of("full."), "place.full"));
                rows.push(n_flip("place.thin"));
                rows.push(n_flip("place.hello"));
                vec![within(rows)]
            }
            "look" => {
                let eyes_words = [("", "auto", "o.eyes.auto", None), ("app", "mine", "q.mine", None)];
                let mut eye_list = vec!["", "app"];
                eye_list.extend(&LIGHTS[1..LIGHTS.len() - 1]);
                vec![
                    cards("look.shape", &["edge", "float"], &|v| vec![h("i").class(v), h("b").text(ot(s, &format!("shape.{v}"), "")), h("span").text(noted(s, &format!("shape.{v}")))], "two"),
                    self.group(s, "o.eyes.shape"),
                    cards("look.eyes", &EYES, &|v| vec![h("div").class("face").attr("data-eyes", v).html(r#"<span class="eyes"><i></i><i></i></span>"#), h("b").text(ot(s, &format!("e.{v}"), ""))], "four"),
                    within(vec![
                        self.row(&ot(s, "eyes.color", ""), &noted(s, "eyes.color"), vec![self.shades(s, &eye_list, at(c, "look.eyesColor").as_str().unwrap_or(""), &eyes_words, |v, col| put(v, "look.eyesColor", json!(col)))]),
                        flip("eyes", "eyes_"),
                    ]),
                    self.group(s, "o.border"),
                    cards("border.shape", &EDGES, &|v| vec![h("div").class("edge-show").class(v), h("b").text(ot(s, &format!("b.{v}"), ""))], "four"),
                    within(vec![
                        flip("border.on", "border_"),
                        n_flip("border.notice"),
                        choice("border.music", strs(&["play", "start", "off"]), &words_of("bm."), "border.music"),
                        self.row(&ot(s, "border.color", ""), &noted(s, "border.color"), vec![self.shades(s, &LIGHTS, at(c, "border.color").as_str().unwrap_or(""), &[("", "mine", "q.mine", None)], |v, col| put(v, "border.color", json!(col)))]),
                        choice("border.speed", nums(&[1, 2, 3]), &words_of("bs."), "border.speed"),
                    ]),
                    self.group(s, "o.look.more"),
                    within(vec![
                        self.row(&ot(s, "look.color", ""), &noted(s, "look.color"), vec![self.shades(s, &SHADES, at(c, "look.color").as_str().unwrap_or(""), &[("", "mine", "q.mine", None)], |v, col| put(v, "look.color", json!(col)))]),
                        number("look.fill", 30.0, 100.0, None),
                        n_flip("look.gloss"),
                        self.row(&ot(s, "scale_", ""), &noted(s, "scale_"), vec![self.number(70.0, 160.0, c["scale"].as_f64().unwrap_or(100.0), |v, n| put(v, "scale", whole(n)))]),
                        number("look.thick", 26.0, 56.0, None),
                        n_flip("look.quick"),
                    ]),
                ]
            }
            "small" => {
                let small = &c["small"];
                let now = [small["left"].as_str().unwrap_or(""), small["middle"].as_str().unwrap_or(""), small["right"].as_str().unwrap_or("")].join(",");
                let sets = h("div").class("picks").class("three").class_if("off", !s.on("notch")).attr("data-rows", "notch").var("pointer-events", if s.on("notch") { "auto" } else { "none" }).children(SETS.iter().map(|set| {
                    let me = self.clone();
                    let value = set.join(",");
                    let chosen = value == now;
                    let set = *set;
                    h("button").class("pick").attr("value", value).class_if("on", chosen).on_click(move || me.change(|v| {
                        for (k, x) in ["left", "middle", "right"].iter().zip(set) {
                            put(v, &format!("small.{k}"), json!(x));
                        }
                    })).child(notch_shape(s, &set))
                }));
                let slot_words = words_of("s.");
                vec![
                    self.group(s, "o.small.sets"),
                    sets,
                    within(vec![pick("small.left", strs(&SLOTS), &slot_words, vec![]), pick("small.middle", strs(&SLOTS), &slot_words, vec![]), pick("small.right", strs(&SLOTS), &slot_words, vec![])]),
                    self.group(s, "o.small.when"),
                    within(vec![n_flip("small.music"), n_flip("small.timer"), pick("small.peek", nums(&[0, 1, 5, 15, 30, 60]), &minutes_of, vec![])]),
                    said("small.foot"),
                ]
            }
            "pages" => {
                let mut all: Vec<String> = Vec::new();
                for k in c["order"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).chain(PAGES.iter().map(|p| p.0)) {
                    if PAGES.iter().any(|p| p.0 == k) && !all.iter().any(|a| a == k) {
                        all.push(k.to_string());
                    }
                }
                let hidden: Vec<String> = c["hidden"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
                let rows = all.iter().enumerate().map(|(i, k)| {
                    let step = |by: i64, name: &str| {
                        let to = i as i64 + by;
                        let (me, list) = (self.clone(), all.clone());
                        h("button").class("step").attr("title", ot(s, &format!("pages.{name}"), "")).attr("aria-label", format!("{}: {}", ot(s, k, ""), ot(s, &format!("pages.{name}"), ""))).attr_if("disabled", "", to < 0 || to as usize >= all.len()).html(&pc_icon(name))
                            .on_click(move || {
                                if to < 0 || to as usize >= list.len() {
                                    return;
                                }
                                let mut list = list.clone();
                                list.swap(i, to as usize);
                                me.change(|v| put(v, "order", json!(list)));
                            })
                    };
                    let key = k.clone();
                    let toggle = self.toggle(!hidden.contains(k), move |v, on| {
                        let mut now: Vec<Value> = v["notch"]["hidden"].as_array().cloned().unwrap_or_default();
                        now.retain(|x| x.as_str() != Some(&key));
                        if !on {
                            now.push(json!(key));
                        }
                        put(v, "hidden", Value::Array(now));
                    });
                    let pic = PAGES.iter().find(|p| p.0 == k).map_or("", |p| p.1);
                    h("div").class("row").child(h("div").class("mod-badge").html(&pc_icon(pic))).child(label(&ot(s, k, ""), "")).child(step(-1, "up")).child(step(1, "down")).child(toggle)
                }).collect();
                vec![two(rows).class("pages"), said("pages.foot")]
            }
            "notice" => {
                let news_on = at(c, "notice.news").as_bool().unwrap_or(false);
                let me = self.clone();
                // Windows asks the person the first time; refused, it is off again.
                let news = h("label").class("switch").child(h("input").attr("type", "checkbox").checked(news_on).on_change(move |on| {
                    me.change(|v| put(v, "notice.news", Value::Bool(on)));
                    if on {
                        me.ask("notes_list", json!({ "ask": true }), |me, r| {
                            if r.ok().and_then(|v| v["access"].as_str().map(String::from)).as_deref() != Some("allowed") {
                                me.change(|v| put(v, "notice.news", Value::Bool(false)));
                                let text = ot(&me.state.borrow(), "news.denied", "");
                                me.say(text, true);
                            }
                        });
                    }
                })).child(h("i"));
                vec![
                    within(vec![flip("tell", "tell_"), number("notice.seconds", 2.0, 12.0, None), n_flip("notice.calm")]),
                    self.group(s, "o.notice.what"),
                    two(["songs", "sound", "headset", "net", "power", "light", "caps"].iter().map(|k| match *k {
                        "songs" => n_flip("notice.songs"),
                        "sound" => n_flip("notice.sound"),
                        "headset" => n_flip("notice.headset"),
                        "net" => n_flip("notice.net"),
                        "power" => n_flip("notice.power"),
                        "light" => n_flip("notice.light"),
                        _ => n_flip("notice.caps"),
                    }).collect()),
                    within(vec![self.row(&ot(s, "notice.news", ""), &noted(s, "notice.news"), vec![news]), n_flip("notice.newsText")]),
                    self.group(s, "o.notice.sounds"),
                    within(vec![melody("notice.ring", "notice.volume", &[], false), number("notice.volume", 0.0, 100.0, None)]),
                ]
            }
            "keys" => vec![within(["open", "stay", "shelf", "control", "capture"].iter().map(|k| self.notch_key(s, k)).collect()), said("keys.foot")],
            "music" => vec![within(vec![n_flip("music.lyrics"), n_flip("music.line"), number("music.shift", -50.0, 50.0, None), n_flip("music.pause"), n_flip("small.music"), n_flip("notice.songs")])],
            "timer" => vec![within(vec![
                number("timer.focus", 1.0, 90.0, Some(ot(s, "u_min", ""))),
                number("timer.short", 1.0, 30.0, Some(ot(s, "u_min", ""))),
                number("timer.long", 1.0, 60.0, Some(ot(s, "u_min", ""))),
                number("timer.rounds", 2.0, 8.0, None),
                n_flip("timer.chain"),
                n_flip("small.timer"),
            ])],
            "water" => {
                let hours: Vec<Value> = (0..25).map(|i| json!(i)).collect();
                let text = |v: &Value| format!("{:02}:00", v.as_i64().unwrap_or(0));
                vec![within(vec![
                    number("water.goal", 500.0, 5000.0, None),
                    number("water.glass", 50.0, 750.0, None),
                    pick("water.every", nums(&[0, 30, 45, 60, 90, 120, 180]), &minutes_of, vec![]),
                    pick("water.from", hours.clone(), &text, vec![]),
                    pick("water.to", hours, &text, vec![]),
                ])]
            }
            "shelf" => vec![within(vec![n_flip("shelf.texts"), n_flip("shelf.files"), n_flip("shelf.keep"), number("shelf.most", 5.0, 100.0, None)])],
            "tasks" => vec![within(vec![
                choice("tasks.top", vec![json!(true), json!(false)], &words_of("top."), "tasks.top"),
                choice("tasks.done", strs(&["stay", "day", "now"]), &words_of("done."), "tasks.done"),
            ])],
            "calendar" => vec![within(vec![
                choice("calendar.week", strs(&["auto", "sat", "sun", "mon"]), &words_of("week."), "calendar.week"),
                n_flip("calendar.hijri"),
                choice("calendar.shift", nums(&[-2, -1, 0, 1, 2]), &|v| format!("\u{200e}{}{}", if v.as_i64().unwrap_or(0) > 0 { "+" } else { "" }, js(v)), "calendar.shift"),
            ])],
            "prayers" => {
                let file = at(c, "prayer.file").as_str().unwrap_or("").to_string();
                let name = file.rsplit('\\').next().unwrap_or("").to_string();
                let mut more: Vec<&str> = RECORDED.to_vec();
                if !file.is_empty() {
                    more.push("file");
                }
                let sound = melody("prayer.sound", "prayer.volume", &more, js(at(c, "prayer.sound")) == "none");
                let mut file_row = Vec::new();
                if !name.is_empty() {
                    let me = self.clone();
                    file_row.push(ghost(ot(s, "prayer.none", "")).on_click(move || {
                        let d = me.state.borrow().defaults["notch"]["prayer"]["sound"].as_str().unwrap_or("bells").to_string();
                        me.change(|v| {
                            let now = v["notch"]["prayer"]["sound"].as_str().unwrap_or("").to_string();
                            put(v, "prayer.file", json!(""));
                            put(v, "prayer.sound", json!(if now == "file" { if d == "file" { "bells".to_string() } else { d.clone() } } else { now }));
                        });
                    }));
                }
                let me = self.clone();
                file_row.push(ghost(ot(s, "prayer.pick", "")).on_click(move || me.ask("choose_sound", Value::Null, |me, r| {
                    if let Ok(Value::String(got)) = r {
                        if !got.is_empty() {
                            me.change(|v| {
                                put(v, "prayer.file", Value::String(got));
                                put(v, "prayer.sound", json!("file"));
                            });
                        }
                    }
                })));
                let me = self.clone();
                let try_it = self.row(&ot(s, "prayer.try", ""), &noted(s, "prayer.try"), vec![ghost(ot(s, "prayer.try.do", "")).on_click(move || me.ask("prayer_try", Value::Null, |me, r| {
                    if let Err(e) = r {
                        me.fail(&e);
                    }
                }))]);
                let me = self.clone();
                vec![
                    within(vec![
                        choice("prayer.view", strs(&["sky", "cells"]), &words_of("view."), "prayer.view"),
                        pick("prayer.before", nums(&[0, 5, 10, 15, 20, 30]), &minutes_of, vec![]),
                        pick("prayer.count", nums(&[0, 5, 10, 15, 30]), &minutes_of, vec![]),
                        sound,
                        self.row(&ot(s, "prayer.file", ""), &if name.is_empty() { noted(s, "prayer.file") } else { name.clone() }, file_row),
                        number("prayer.volume", 0.0, 100.0, None),
                        n_flip("prayer.pause"),
                        try_it,
                    ]),
                    h("div").class("rows").child(self.row(&ot(s, "prayer.times", ""), &noted(s, "prayer.times"), vec![ghost(ot(s, "prayer.go", "")).on_click(move || {
                        me.state.borrow_mut().desk_item = "prayers".into();
                        me.show("desk");
                        crate::dom::show_soon("reckon");
                    })])),
                ]
            }
            "control" => vec![
                self.group(s, "o.control.hidden"),
                two(hidden_list("control.hidden", &["light", "sound", "airplane", "wifi", "bluetooth", "hotspot", "quiet", "media", "lock", "capture", "power", "settings"], "c.")),
                said("control.foot"),
            ],
            "dhikr" => {
                let gap_words = |v: &Value| {
                    let n = v.as_f64().unwrap_or(0.0);
                    let key = if n < 60.0 { if n < 11.0 { "v.sec10" } else { "v.sec" } } else if n < 120.0 { "v.min1" } else if n < 660.0 { "v.min10" } else { "v.min15" };
                    ot(s, key, &fmt(if n < 60.0 { n } else { (n / 60.0).round() }))
                };
                let own = at(c, "dhikr.own").as_str().unwrap_or("").to_string();
                let me = self.clone();
                let lines = h("textarea").class("lines").attr("rows", "2").attr("dir", auto_dir(&own)).attr("data-dir-auto", "").attr("spellcheck", "false").attr("aria-label", ot(s, "dhikr.own", ""))
                    .child(h("div").attr("pseudo", "-internal-inner-editor").text(own))
                    .on_commit(move |typed| me.change(|v| put(v, "dhikr.own", Value::String(typed.to_string()))));
                vec![
                    within(vec![n_flip("dhikr.on"), pick("dhikr.gap", nums(&[10, 15, 30, 45, 60, 300, 600, 900]), &gap_words, vec![]), number("dhikr.seconds", 3.0, 60.0, None)]),
                    two(vec![n_flip("dhikr.forgive"), n_flip("dhikr.praise"), n_flip("dhikr.salat")]),
                    within(vec![self.row(&ot(s, "dhikr.own", ""), &noted(s, "dhikr.own"), vec![]), lines]),
                ]
            }
            "remind" => {
                let mut rows = vec![choice("remind.random", vec![json!(false), json!(true)], &words_of("rh."), "remind.how")];
                if at(c, "remind.random").as_bool().unwrap_or(false) {
                    for (path, least) in [("remind.least", true), ("remind.most", false)] {
                        rows.push(self.row(&ot(s, path, ""), &ot(s, "u_min", ""), vec![self.number(1.0, 240.0, at(c, path).as_f64().unwrap_or(1.0), move |v, n| put_end(v, least, n))]));
                    }
                } else {
                    rows.push(pick("remind.every", nums(&[5, 10, 15, 30, 60, 120, 240]), &minutes_of, vec![]));
                }
                rows.push(n_flip("remind.again"));
                vec![within(rows)]
            }
            "weather" => {
                let every = |v: &Value| if v.as_f64().unwrap_or(0.0) != 0.0 { minutes(s, v) } else { ot(s, "every.0", "") };
                let me = self.clone();
                vec![
                    within(vec![
                        n_flip("weather.effect"),
                        n_flip("weather.snow"),
                        choice("weather.sky", strs(&["auto", "sun", "clouds", "rain", "snow", "random"]), &words_of("sky."), "weather.sky"),
                        pick("weather.every", nums(&[0, 5, 10, 15, 30, 60, 120]), &every, vec![]),
                    ]),
                    within(vec![
                        choice("weather.fahrenheit", vec![json!(false), json!(true)], &words_of("deg."), "weather.fahrenheit"),
                        choice("weather.wind", strs(&["km", "ms", "mph"]), &words_of("wind."), "weather.wind"),
                        self.row(&ot(s, "prayer.city", ""), &noted(s, "prayer.city"), vec![ghost(ot(s, "prayer.go", "")).on_click(move || me.show("desk"))]),
                    ]),
                    said("weather.foot"),
                ]
            }
            _ => Vec::new(),
        }
    }

    /// A key pressed while a box waits, as notchKey takes it: Escape stops waiting,
    /// Backspace or Delete clears; a letter, a digit, F1–F24 or Space with Ctrl, Alt or Win
    /// (an F key alone too) is kept, with the keys held, as Ctrl+Alt+Shift+Win+key.
    fn notch_key_pressed(&self, path: &str, code: u32) -> bool {
        if self.state.borrow().key_wait.is_none() {
            return false;
        }
        let held = crate::host::held;
        let stop = |me: &Panel| {
            me.state.borrow_mut().key_wait = None;
            me.dirty.set(true);
        };
        match code {
            0x1B => stop(self),
            0x08 | 0x2E => {
                self.change(|v| put(v, path, Value::String(String::new())));
                stop(self);
            }
            _ => {
                let key = match code {
                    0x41..=0x5A | 0x30..=0x39 => char::from_u32(code).map(|c| c.to_string()),
                    0x70..=0x87 => Some(format!("F{}", code - 0x6F)),
                    0x20 => Some("Space".to_string()),
                    _ => None,
                };
                let (ctrl, alt, shift, win) = (held(0x11), held(0x12), held(0x10), held(0x5B) || held(0x5C));
                if let Some(key) = key.filter(|k| ctrl || alt || win || (k.len() > 1 && k.starts_with('F'))) {
                    let all: Vec<&str> = [(ctrl, "Ctrl"), (alt, "Alt"), (shift, "Shift"), (win, "Win")].iter().filter(|x| x.0).map(|x| x.1).chain(std::iter::once(key.as_str())).collect();
                    let now = all.join("+");
                    self.change(|v| put(v, path, Value::String(now)));
                    stop(self);
                }
            }
        }
        true
    }

    /// A box that takes the keys that are pressed together.
    fn notch_key(&self, s: &State, k: &str) -> El {
        let path = format!("keys.{k}");
        let now = at(&s.settings["notch"], &path).as_str().unwrap_or("").to_string();
        let wait = s.key_wait.as_deref() == Some(k);
        let keys: Vec<El> = if wait {
            vec![crate::dom::text(ot(s, "keys.wait", ""))]
        } else if now.is_empty() {
            vec![crate::dom::text(ot(s, "keys.set", ""))]
        } else {
            now.split('+').map(|x| h("kbd").text(x.to_string())).collect()
        };
        // Pressed, it waits for the keys, which it takes while it has the focus; left, it waits no more.
        let (me, left, keyed, name) = (self.clone(), self.clone(), self.clone(), k.to_string());
        let box_ = h("button").class("keys").class_if("wait", wait).attr("dir", "ltr").attr("aria-label", ot(s, &path, "")).children(keys)
            .on_click(move || {
                me.state.borrow_mut().key_wait = Some(name.clone());
                me.dirty.set(true);
            })
            .on_blur(move || {
                left.state.borrow_mut().key_wait = None;
                left.dirty.set(true);
            })
            .on_key({ let path = path.clone(); move |code| keyed.notch_key_pressed(&path, code) });
        let taken = s.states.get("notchKeys").is_some_and(|all| all.split(',').any(|x| x == k)) && !now.is_empty();
        let name = label(&ot(s, &path, ""), "").child(h("span").class("bad").attr("data-taken", k).hidden_if(!taken).text(ot(s, "keys.taken", "")));
        h("div").class("row").child(name).child(box_)
    }
}

/// The small shape, drawn with examples for what is in it.
fn notch_shape(s: &State, places: &[&str]) -> El {
    let en = s.settings["lang"].as_str() == Some("en");
    let eyes = format!(r#"<span data-eyes="{}"><span class="eyes"><i></i><i></i></span></span>"#, s.settings["notch"]["look"]["eyes"].as_str().unwrap_or("pill"));
    let text = |k: &str| match k {
        "clock" => "10:08",
        "date" => if en { "Wed 23" } else { "الأربعاء 23" },
        "cpu" => "CPU 12%",
        "ram" => "RAM 48%",
        "tasks" => "2/5",
        "water" => "0.75",
        "battery" => "82%",
        "weather" => "21°",
        "prayer" => if en { "Asr 15:20" } else { "العصر 15:20" },
        _ => "",
    };
    let dial = |k: &str| match k {
        "battery" => Some("#34c759"),
        "cpu" | "ram" | "tasks" => Some("var(--accent)"),
        "water" => Some("#4aa8ff"),
        _ => None,
    };
    let pic = |k: &str| match k {
        "weather" => Some("sky"),
        "prayer" => Some("prayer"),
        _ => None,
    };
    h("div").class("n-shape").attr("dir", "ltr").children(places.iter().map(|&k| {
        let html = match k {
            "none" => String::new(),
            "eyes" => eyes.clone(),
            _ => {
                let lead = match (dial(k), pic(k)) {
                    (Some(c), _) => format!(r#"<em style="--c:{c}"></em>"#),
                    (None, Some(p)) => pc_icon(p),
                    _ => String::new(),
                };
                let words = text(k);
                format!(r#"{lead}<b dir="{}">{}</b>"#, auto_dir(words), escape(words))
            }
        };
        h("span").html(&html)
    }))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

impl Panel {
    /// The button beside a sound: hears it, or stops the recording that is heard.
    fn try_sound(&self, path: &str, volume: &str) {
        let (kind, loud, heard) = {
            let s = self.state.borrow();
            let c = &s.settings["notch"];
            (js(at(c, path)), at(c, volume).as_f64().unwrap_or(0.0).clamp(0.0, 100.0) as u64, s.busy.contains("sound"))
        };
        let recording = !RINGS.contains(&kind.as_str());
        if path == "prayer.sound" && heard {
            return (self.act)("sound_stop", Value::Null);
        }
        if recording {
            self.state.borrow_mut().busy.insert("sound".into());
            self.dirty.set(true);
        }
        self.ask("sound_try", json!({ "kind": kind, "volume": loud }), move |me, _| {
            if recording {
                me.state.borrow_mut().busy.remove("sound");
                me.dirty.set(true);
            }
        });
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn a_sound_is_tried_and_stopped() {
        let mut panel = window("notch", json!("as it is"));
        let asked: std::rc::Rc<std::cell::RefCell<Vec<(String, Value, Option<crate::program::Answer>)>>> = Default::default();
        let (a, b) = (asked.clone(), asked.clone());
        panel.asked = std::rc::Rc::new(move |n, v, then| a.borrow_mut().push((n.into(), v, Some(then))));
        panel.act = std::rc::Rc::new(move |n, v| b.borrow_mut().push((n.into(), v, None)));
        // The recording: heard until its answer comes, and its button stops it.
        panel.try_sound("prayer.sound", "prayer.volume");
        assert_eq!(asked.borrow()[0].1["kind"], "falah");
        assert!(panel.state.borrow().busy.contains("sound"));
        panel.try_sound("prayer.sound", "prayer.volume");
        assert_eq!(asked.borrow()[1].0, "sound_stop");
        let then = asked.borrow_mut()[0].2.take().unwrap();
        then(&panel, Ok(json!(false)));
        assert!(!panel.state.borrow().busy.contains("sound"));
        // A melody is over at once.
        panel.try_sound("notice.ring", "notice.volume");
        assert_eq!(asked.borrow()[2].0, "sound_try");
        assert!(!panel.state.borrow().busy.contains("sound"));
    }

    /// A window with the words and the first settings of the program, one part of them changed.
    pub(crate) fn window(part: &str, to: Value) -> Panel {
        let read = |f: &str| std::fs::read_to_string(format!("{}/../{f}", env!("CARGO_MANIFEST_DIR"))).expect(f);
        let js: Vec<String> = ["ui/app.js", "ui/words.js", "ui/panel-notch.js", "ui/panel-mishmish.js", "ui/desk/looks.js", "ui/desk/prayer.js"].iter().map(|f| read(f)).collect();
        let sources: Vec<&str> = js.iter().map(String::as_str).collect();
        let defaults: Value = serde_json::from_str(&read("defaults.json")).expect("defaults");
        let mut settings = defaults.clone();
        settings["lang"] = json!("en");
        if to != json!("as it is") {
            settings[part] = to;
        }
        let panel = Panel::new(settings, String::new());
        {
            let mut s = panel.state.borrow_mut();
            s.words = std::rc::Rc::new(crate::words::Words::from_js(&sources));
            s.defaults = defaults;
        }
        panel
    }

    /// What a hand or an old version may have left in a part of the settings: the part itself,
    /// or everything in it.
    pub(crate) fn odd(part: &Value) -> Vec<Value> {
        let kinds = [Value::Null, json!(true), json!(-7), json!(1e300), json!(u64::MAX), json!(""), json!("é"), json!([]), json!([1, null, "x", {}]), json!({})];
        let mut all = kinds.to_vec();
        for k in &kinds {
            let mut one = part.clone();
            let deeper: Vec<String> = one.as_object().unwrap().keys().cloned().collect();
            for name in deeper {
                match one[&name].as_object_mut() {
                    Some(o) => o.values_mut().for_each(|v| *v = k.clone()),
                    None => one[&name] = k.clone(),
                }
            }
            all.push(one);
            all.push(Value::Object(part.as_object().unwrap().keys().map(|n| (n.clone(), k.clone())).collect()));
        }
        all
    }

    /// Presses all that can be pressed in it.
    pub(crate) fn press(el: &El) {
        use crate::dom::Event;
        let does: [(&Option<crate::dom::Handler>, &[Event]); 5] = [
            (&el.on_click, &[Event::Click]),
            (&el.on_change, &[Event::Change(true), Event::Change(false), Event::Pick(String::new()), Event::Pick("7".into()), Event::Input(f64::NAN)]),
            (&el.on_input, &[Event::Input(0.0), Event::Input(1e300), Event::Input(f64::NAN)]),
            (&el.on_edit, &[Event::Edit("é".into())]),
            (&el.on_commit, &[Event::Commit(String::new()), Event::Commit("é".into())]),
        ];
        for (on, events) in does {
            if let Some(on) = on {
                events.iter().for_each(|e| on(e));
            }
        }
        el.kids.iter().for_each(press);
    }

    pub(crate) fn words(el: &El) -> String {
        el.text.clone().unwrap_or_default() + &el.kids.iter().map(words).collect::<Vec<_>>().join("|")
    }

    fn page(p: &Panel, tab: &str) -> El {
        p.state.borrow_mut().notch_tab = tab.into();
        p.notch(h("div"), &p.state.borrow())
    }

    #[test]
    fn odd_settings_end_nothing() {
        let part = window("notch", json!("as it is")).state.borrow().settings["notch"].clone();
        for to in odd(&part) {
            for (tab, _) in TABS {
                let p = window_of(&to);
                press(&page(&p, tab));
                page(&p, tab);
            }
        }
    }

    fn window_of(to: &Value) -> Panel {
        window("notch", to.clone())
    }

    #[test]
    fn least_and_most_never_cross() {
        let mut v = json!({ "notch": { "remind": { "least": 20, "most": 60 } } });
        put_end(&mut v, true, 90.0);
        assert_eq!(v["notch"]["remind"], json!({ "least": 90, "most": 90 }));
        put_end(&mut v, false, 5.0);
        assert_eq!(v["notch"]["remind"], json!({ "least": 5, "most": 5 }));
        put_end(&mut v, false, 30.0);
        assert_eq!(v["notch"]["remind"], json!({ "least": 5, "most": 30 }));
        let mut v = json!({ "notch": 3 });
        put_end(&mut v, true, 9.0);
        assert_eq!(v["notch"]["remind"]["least"], json!(9));
    }

    #[test]
    fn a_reminder_is_fixed_or_by_chance() {
        let p = window("notch", json!("as it is"));
        let mut told = Vec::new();
        for random in [false, true] {
            p.state.borrow_mut().settings["notch"]["remind"]["random"] = json!(random);
            let w = words(&page(&p, "remind"));
            told.push((w.contains("Shortest time"), w.contains("Longest time"), w.contains("Usual time of a new reminder")));
        }
        assert_eq!(told, [(false, false, true), (true, true, false)]);
    }
}
