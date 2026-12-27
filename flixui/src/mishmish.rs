//! The page of Mishmish, the creature on the desktop, as panel-mishmish.js builds
//! it: how it is, what one can do with it, how it looks, what it wears and what
//! it may do by itself. Its pictures are asked of the host by their src.
use crate::controls::{fmt, label, whole};
use crate::dom::{h, El};
use crate::panel::{icon, Panel, State};
use serde_json::{json, Value};

const FUR: [&str; 7] = ["#EDAA7C", "#E2CBAA", "#C99A66", "#A97952", "#F5EFE6", "#B9CBD8", "#CDB6DE"];
const SKIN: [&str; 4] = ["#F4CFA8", "#FBE3C4", "#EFCDA5", "#D9A57C"];
const EYE: [&str; 5] = ["#6B4030", "#2E2522", "#4C86B8", "#6E9A4A", "#8A5FB0"];
const TABS: [&str; 3] = ["look", "clothes", "does"];
const NEEDS: [(&str, &str); 5] = [("food", "bowl"), ("energy", "charge"), ("clean", "drop"), ("short", "scissors"), ("joy", "heart")];

/// Ready-made looks: what each leaves out is as at first.
const LOOKS: [(&str, &str, &str); 11] = [
    ("المعتاد", "The usual one", "{}"),
    ("كراميل", "Caramel", r##"{"fur":{"color":"#E2CBAA","second":"#F6E8D2","length":30,"belly":false},"skin":"#F3D9B8","hair":{"style":"none"},"nose":{"on":false},"eyes":{"shape":"bead","color":"#2E2522"}}"##),
    ("ورقة", "Leaf", r##"{"fur":{"color":"#EDAA7C","second":"#FBDDBD","length":55,"belly":false},"hair":{"style":"leaf","color":"#7DB35A"}}"##),
    ("دبدوب", "Bear", r##"{"fur":{"color":"#C99A66","second":"#F0DBB8","belly":true,"length":45},"skin":"#F2D3AC","hair":{"style":"tuft"},"ears":{"shape":"round","size":110},"eyes":{"shape":"bead","color":"#3A2A20"}}"##),
    ("بسبوس", "Kitty", r##"{"fur":{"color":"#F0C98F","second":"#FFF1DA","belly":true,"length":50},"skin":"#FBE3C4","hair":{"style":"wave"},"ears":{"shape":"pointed"},"tail":"bushy","eyes":{"shape":"bright","color":"#6E9A4A"}}"##),
    ("أرنوب", "Bunny", r##"{"fur":{"color":"#F3E9DC","second":"#F7C9C2","length":45,"belly":false},"skin":"#FBE0CF","hair":{"style":"none"},"ears":{"shape":"long"},"tail":"puff","eyes":{"shape":"oval","color":"#3B2B2B"}}"##),
    ("بندق", "Hazel", r##"{"fur":{"color":"#A97952","second":"#E9CDA8","length":60,"belly":false},"skin":"#EFCDA5","hair":{"style":"fringe"},"ears":{"shape":"floppy"},"tail":"puff","eyes":{"shape":"bead","color":"#33231B"}}"##),
    ("غيمة", "Cloud", r##"{"fur":{"color":"#F5EFE6","second":"#FFFFFF","length":100,"belly":false},"skin":"#F6D8BE","hair":{"style":"curl"},"eyes":{"shape":"bead","color":"#3A3030"}}"##),
    ("ثعلوب", "Foxy", r##"{"fur":{"color":"#C4754A","second":"#F8E2C4","belly":true,"length":60},"skin":"#F8DDBC","hair":{"style":"tuft"},"ears":{"shape":"pointed","size":80},"tail":"bushy","eyes":{"shape":"oval","color":"#33221A"}}"##),
    ("ثلج", "Snow", r##"{"fur":{"color":"#B9CBD8","second":"#EEF5F9","belly":true,"length":80},"skin":"#F1DCCB","hair":{"style":"wave"},"ears":{"shape":"round","size":80},"eyes":{"shape":"bright","color":"#4C86B8"}}"##),
    ("ليلك", "Lilac", r##"{"fur":{"color":"#CDB6DE","second":"#F3E6F8","length":55,"belly":false},"skin":"#F8DDD0","hair":{"style":"curl"},"ears":{"shape":"floppy","size":80},"eyes":{"shape":"bright","color":"#8A5FB0"}}"##),
];

/// What it may do by itself, each with its place in the settings.
const DOES: [(&str, &str); 14] = [
    ("does.walk", "does.walk"), ("does.climb", "does.climb"), ("does.sleep", "does.sleep"), ("does.dream", "does.dream"), ("does.dance", "does.dance"),
    ("does.watch", "does.watch"), ("does.knock", "does.knock"), ("does.remind", "does.remind"), ("does.bring", "does.bring"), ("does.peek", "does.peek"), ("does.think", "does.think"),
    ("does.paper", "does.paper"), ("does.tricks", "does.tricks"), ("does.slip", "does.slip"),
];

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// An icon of the program's own windows (control/icons.js).
fn pc_icon(name: &str) -> String {
    icon(&format!("pc:{name}"))
}

/// The icon in a ring. The sheet makes a circle that begins an svg there faint
/// (.needs circle:first-child, meant for the ring): the scissors begin with one.
fn needs_icon(name: &str) -> String {
    pc_icon(name).replacen("><circle ", r#"><circle opacity="0.16" "#, 1)
}

/// The setting at a path such as "look.fur.color", under Mishmish's settings. What is on the
/// way and holds nothing (a word, a number) is begun again: indexing it would end the program.
fn at<'a>(v: &'a mut Value, path: &str) -> &'a mut Value {
    ["mishmish"].into_iter().chain(path.split('.')).fold(v, |v, k| {
        if !v.is_object() {
            *v = json!({});
        }
        &mut v[k]
    })
}

/// A look with its clothes changed to these.
fn in_clothes(look: &Value, clothes: Value) -> Value {
    let mut l = if look.is_object() { look.clone() } else { json!({}) };
    l["clothes"] = clothes;
    l
}

/// Clothes with one piece changed.
fn with_piece(clothes: &Value, key: &str, piece: Value) -> Value {
    let mut c = if clothes.is_object() { clothes.clone() } else { json!({}) };
    c[key] = piece;
    c
}

fn get<'a>(s: &'a State, path: &str) -> &'a Value {
    path.split('.').fold(&s.settings["mishmish"], |v, k| &v[k])
}

/// Each of `b` in `a`: what is an object in both goes in deeper, as over() does.
fn over(a: &mut Value, b: &Value) {
    if let Some(b) = b.as_object() {
        if !a.is_object() {
            *a = json!({});
        }
        for (k, v) in b {
            if a[k].is_object() {
                over(&mut a[k], v);
            } else {
                a[k] = v.clone();
            }
        }
    }
}

/// A look as JSON.stringify writes it, its clothes left out.
fn bare(look: &Value) -> String {
    let mut l = look.clone();
    if let Some(o) = l.as_object_mut() {
        o.insert("clothes".into(), json!(0));
    }
    serde_json::to_string(&l).unwrap_or_default()
}

impl Panel {
    /// The picture of a look, at a size, as the host draws it: shown once it is ready.
    pub(crate) fn friend_picture(&self, look: &Value, wide: u32, high: u32, falling: bool) -> El {
        let src = format!("friend:{}", json!({ "look": look, "width": wide, "height": high, "falling": falling }));
        let img = h("img").attr("alt", "").attr("draggable", "false");
        if (self.ready)(&src) { img.attr("src", src) } else { img }
    }

    /// Something done with it: how it is, is asked soon after; what went wrong is told.
    fn friend_tell(&self, event: Value) {
        self.ask("friend_do", json!({ "event": event }), |me, r| match r {
            Ok(_) => me.friend_soon(300),
            Err(e) => me.fail(&e),
        });
    }

    /// Only told, with nothing after it but what went wrong.
    fn friend_event(&self, kind: &str) {
        self.ask("friend_do", json!({ "event": { "kind": kind } }), |me, r| if let Err(e) = r { me.fail(&e) });
    }

    /// How it is, asked once more before its turn comes (friendAsk).
    fn friend_soon(&self, ms: u32) {
        self.ask("later", json!({ "ms": ms }), |me, _| {
            let looks = { let s = me.state.borrow(); s.page == "mishmish" && s.on("mishmish") };
            if looks {
                me.ask("friend_state", Value::Null, |me, r| {
                    let now = r.ok().filter(|n| n["needs"].is_object()).unwrap_or(Value::Null);
                    let mut s = me.state.borrow_mut();
                    if s.friend_now != now {
                        s.friend_now = now;
                        me.dirty.set(true);
                    }
                });
            }
        });
    }

    pub(crate) fn pick_friend_tab(&self, k: &str) {
        self.state.borrow_mut().friend_tab = k.into();
        self.dirty.set(true);
        // What there is to wear, if it is not known yet.
        let known = !self.state.borrow().wardrobe.is_null();
        if k == "clothes" && !known {
            self.ask("friend_wardrobe", Value::Null, |me, r| match r {
                Ok(all) => {
                    me.state.borrow_mut().wardrobe = all;
                    me.dirty.set(true);
                }
                Err(e) => me.fail(&e),
            });
        }
    }

    pub(crate) fn mishmish(&self, page: El, s: &State) -> El {
        let m = &s.settings["mishmish"];
        let on = s.on("mishmish");
        let en = s.en();
        let me = self.clone();
        let call = h("button").class("ghost").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).text(s.t("m.call")).on_click(move || me.friend_tell(json!({ "kind": "call" })));
        let act = |text: String, event: Value, sign: &str| {
            let me = self.clone();
            h("button").class("ghost").html(&format!("{}<span>{}</span>", pc_icon(sign), escape(&text))).on_click(move || me.friend_tell(event.clone()))
        };
        let name_now = m["name"].as_str().unwrap_or("");
        let placeholder = if en { "Mishmish" } else { "مشمش" };
        // Empty, it shows what it would be called, in the browser's gray.
        let editor = h("div").attr("pseudo", "-internal-inner-editor");
        let editor = if name_now.is_empty() { editor.child(h("div").attr("pseudo", "-webkit-input-placeholder").text(placeholder)) } else { editor.text(name_now) };
        let me = self.clone();
        let name = h("input").class("friend-name").attr("type", "text").attr("maxlength", "24").attr("spellcheck", "false").attr("placeholder", placeholder).attr("aria-label", s.t("m.name")).attr("title", s.t("m.name")).child(editor)
            .on_commit(move |typed| me.change(|v| *at(v, "name") = Value::String(typed.trim().to_string())));
        // Back to its first day: that has to be pressed twice.
        let anew = self.sure(s, "m.anew", "", |me| {
            me.ask("friend_do", json!({ "event": { "kind": "anew" } }), |me, r| match r {
                Ok(_) => {
                    me.toast("m.anew.done", false);
                    me.friend_soon(300);
                }
                Err(e) => me.fail(&e),
            });
        }).id("friend-anew").attr("title", s.t("m.anew.note")).class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" });
        // How it is: the program says it while the page is open; away, nothing.
        let now = if on { &s.friend_now } else { &Value::Null };
        let known = now["needs"].is_object();
        let doing = if known {
            let age = now["age"].as_i64().unwrap_or(1);
            let mut words = format!("{} · {}", s.t(&format!("m.do.{}", now["doing"].as_str().unwrap_or("stand"))), age_words(age, en));
            if now["old"].as_f64().unwrap_or(0.0) >= 0.7 {
                words = format!("{words} · {}", s.t("m.old"));
            }
            words
        } else {
            s.t(if on { "st.starting" } else { "m.away" })
        };
        let needs = NEEDS.iter().map(|&(k, sign)| {
            let share = if k == "short" { 1.0 - now["hair"].as_f64().unwrap_or(1.0) } else { now["needs"][k].as_f64().unwrap_or(0.0) };
            let n = (share * 100.0).round() as i64;
            let ring = format!(r#"<svg viewBox="0 0 64 64"><circle cx="32" cy="32" r="28"/><circle class="now" cx="32" cy="32" r="28" pathLength="100" stroke-dasharray="{n} 200"/></svg>{}"#, needs_icon(sign));
            h("div").attr("data-need", k).class_if("low", known && n < 25)
                .child(h("div").class("ring").html(&ring))
                .child(h("div").child(h("b").text(if known { format!("\u{200e}{n}%") } else { String::new() })).child(h("span").text(s.t(&format!("m.{k}")))))
        });
        let feed = ["apricot", "cookie", "milk", "candy"].map(|food| act(s.t(&format!("m.feed.{food}")), json!({ "kind": "feed", "food": food }), food));
        let sleeps = matches!(now["doing"].as_str(), Some("sleep" | "bed"));
        let bed_value = if sleeps { "wake" } else { "sleep" };
        let me = self.clone();
        let bed = h("button").id("friend-bed").class("ghost").attr("value", bed_value).html(&format!("{}<span>{}</span>", pc_icon(if sleeps { "sunny" } else { "sleep" }), s.t(&format!("m.{bed_value}")))).on_click(move || me.friend_tell(json!({ "kind": bed_value })));
        let cares = vec![
            act(s.t("m.wash"), json!({ "kind": "wash" }), "bath"),
            act(s.t("m.cut"), json!({ "kind": "cut" }), "scissors"),
            act(s.t("m.play"), json!({ "kind": "play" }), "ball"),
            act(s.t("m.papers"), json!({ "kind": "papers" }), "plane"),
            act(s.t("m.write"), json!({ "kind": "note" }), "memo"),
            bed,
        ];
        // The large one follows what is chosen; until the new one is drawn, the last stays.
        let big = {
            let src = format!("friend:{}", json!({ "look": m["look"], "width": 340, "height": 380, "falling": false }));
            let img = h("img").id("friend-now").attr("alt", "").attr("draggable", "false");
            if (self.ready)(&src) {
                *self.friend_shown.borrow_mut() = src.clone();
                img.attr("src", src)
            } else {
                let last = self.friend_shown.borrow().clone();
                if last.is_empty() { img } else { img.attr("src", last) }
            }
        };
        let friend = h("div").class("friend")
            .child(h("div").class("friend-room").child(big))
            .child(h("div").class("friend-side")
                .child(h("div").class("friend-head").child(name).child(anew))
                .child(h("p").id("friend-doing").class("muted").text(doing))
                .child(h("div").class("needs").children(needs))
                .child(h("div").class("cares").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).child(h("span").class("muted").text(s.t("m.feed"))).children(feed))
                .child(h("div").class("cares").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).children(cares)));
        let tabs = h("div").class("tabs").attr("role", "tablist").children(TABS.iter().map(|&k| {
            let me = self.clone();
            let chosen = s.friend_tab == k;
            h("button").class("tab").class_if("on", chosen).attr("role", "tab").attr("value", k).attr("aria-selected", if chosen { "true" } else { "false" })
                .html(&format!("{}<span>{}</span>", icon(&format!("m.{k}")), s.t(&format!("m.tab.{k}")))).on_click(move || me.pick_friend_tab(k))
        }));
        page.child(self.head(s, "mishmish", Some(&["mishmish"])))
            .child(self.master_with(s, "mishmish", "mishmish", "mishmish", &s.t("mishmish"), "", vec![call]))
            .child(friend)
            .child(tabs)
            .child(h("div").id("friend-body").class("stack").children(self.friend_body(s)))
            .child(self.foot_note(s.t("m.foot")))
    }

    fn friend_body(&self, s: &State) -> Vec<El> {
        match s.friend_tab.as_str() {
            "clothes" => self.friend_clothes(s),
            "does" => self.friend_does(s),
            _ => self.friend_look(s),
        }
    }

    /// A row of its own: its name, what it says under it, its controls.
    fn f_row(&self, s: &State, k: &str, controls: Vec<El>) -> El {
        let note = s.words.get(&format!("m.{k}.note"), s.en()).unwrap_or("").to_string();
        self.row(&s.t(&format!("m.{k}")), &note, controls)
    }

    fn f_number(&self, s: &State, k: &str, path: &'static str, min: f64, max: f64) -> El {
        let now = get(s, path).as_f64().unwrap_or(min);
        self.f_row(s, k, vec![self.number(min, max, now, move |v, n| *at(v, path) = whole(n))])
    }

    fn f_flip(&self, s: &State, k: &str, path: &'static str) -> El {
        let on = get(s, path).as_bool().unwrap_or(false);
        self.f_row(s, k, vec![self.toggle(on, move |v, on| *at(v, path) = Value::Bool(on))])
    }

    /// Colors to choose; with `auto`, the first is no color, which follows that one.
    fn f_color(&self, s: &State, path: &'static str, list: &[&str], auto: Option<&str>) -> El {
        let mut all: Vec<&str> = Vec::new();
        if auto.is_some() {
            all.push("");
        }
        all.extend_from_slice(list);
        let now = get(s, path).as_str().unwrap_or("").to_string();
        let words = [("", "auto", "m.auto", auto.map(String::from))];
        self.shades(s, &all, &now, &words, move |v, c| *at(v, path) = Value::String(c.into()))
    }

    /// A kind among a few, side by side; among more, a list.
    fn f_kind(&self, s: &State, k: &str, path: &'static str, values: &[&str]) -> El {
        let words: Vec<(String, String)> = values.iter().map(|&v| {
            let key = if v == "none" && s.words.get(&format!("m.{k}.none"), true).is_none() { "m.none".to_string() } else { format!("m.{k}.{v}") };
            (v.to_string(), s.t(&key))
        }).collect();
        let now = get(s, path).as_str().unwrap_or("").to_string();
        let set = move |v: &mut Value, x: &str| *at(v, path) = Value::String(x.into());
        if values.len() > 4 { self.select(words, &now, set) } else { self.seg(words, &now, set) }
    }

    fn f_rows(&self, s: &State, kids: Vec<Option<El>>) -> El {
        self.rows(s, "mishmish", kids.into_iter().flatten().collect())
    }

    /// One to choose, with its picture.
    fn friend_card(&self, look: &Value, on: bool, name: &str, falling: bool, used: impl Fn(&mut Value) + 'static) -> El {
        let me = self.clone();
        h("button").class("pick").class("friend-look").class_if("on", on).attr("aria-pressed", if on { "true" } else { "false" })
            .child(self.friend_picture(look, 150, 168, falling)).child(h("b").text(name))
            .on_click(move || me.change(|v| used(v)))
    }

    fn friend_look(&self, s: &State) -> Vec<El> {
        let on = s.on("mishmish");
        let l = &s.settings["mishmish"]["look"];
        let first = &s.defaults["mishmish"]["look"];
        let en = s.en();
        // A ready-made look, in the clothes it wears now.
        let made = |some: &Value, clothes: &Value| {
            let mut look = first.clone();
            over(&mut look, some);
            in_clothes(&look, clothes.clone())
        };
        let mine = bare(l);
        let cards = LOOKS.iter().map(|&(ar, en_name, some)| {
            let some: Value = serde_json::from_str(some).unwrap_or(json!({}));
            let shown = made(&some, &first["clothes"]);
            let on = bare(&made(&some, &l["clothes"])) == mine;
            let first = first.clone();
            self.friend_card(&shown, on, if en { en_name } else { ar }, false, move |v| {
                let clothes = at(v, "look.clothes").clone();
                let mut look = first.clone();
                over(&mut look, &some);
                *at(v, "look") = in_clothes(&look, clothes);
            })
        });
        let skin = l["skin"].as_str().unwrap_or("");
        let fur = l["fur"]["color"].as_str().unwrap_or("");
        let hair = l["hair"]["style"].as_str().unwrap_or("none") != "none";
        let ears = l["ears"]["shape"].as_str().unwrap_or("none") != "none";
        let flag = |path: &'static str| {
            let on = get(s, path).as_bool().unwrap_or(false);
            self.toggle(on, move |v, on| *at(v, path) = Value::Bool(on))
        };
        vec![
            self.group(s, "m.ready"),
            h("div").class("picks").class("friend-looks").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).children(cards),
            self.group(s, "m.fine"),
            self.f_rows(s, vec![
                Some(self.f_row(s, "fur", vec![self.f_color(s, "look.fur.color", &FUR, None)])),
                Some(self.f_row(s, "fur.second", vec![self.f_color(s, "look.fur.second", &["#FFF8EE", "#F6E8D2", "#E9CDA8", "#F7C9C2"], None)])),
                Some(self.f_flip(s, "belly", "look.fur.belly")),
                Some(self.f_number(s, "length", "look.fur.length", 0.0, 100.0)),
                Some(self.f_row(s, "skin", vec![self.f_color(s, "look.skin", &SKIN, None)])),
                Some(self.f_row(s, "hands", vec![self.f_color(s, "look.hands", &SKIN, Some(skin))])),
                Some(self.f_row(s, "feet", vec![self.f_color(s, "look.feet", &SKIN, Some(skin))])),
            ]),
            self.f_rows(s, vec![
                Some(self.f_row(s, "hair", vec![self.f_kind(s, "hair", "look.hair.style", &["curl", "wave", "fringe", "tuft", "leaf", "none"])])),
                hair.then(|| self.f_row(s, "hair.color", vec![self.f_color(s, "look.hair.color", &["#7DB35A", "#A97952", "#FFF8EE"], Some(fur))])),
                hair.then(|| self.f_number(s, "hair.size", "look.hair.size", 50.0, 160.0)),
            ]),
            self.f_rows(s, vec![
                Some(self.f_row(s, "eyes", vec![self.f_kind(s, "eyes", "look.eyes.shape", &["bead", "oval", "bright"])])),
                Some(self.f_row(s, "eyes.color", vec![self.f_color(s, "look.eyes.color", &EYE, None)])),
                Some(self.f_number(s, "eyes.size", "look.eyes.size", 60.0, 150.0)),
                Some(self.f_row(s, "nose", vec![self.f_color(s, "look.nose.color", &["#C67F62", "#4A3A34"], None), flag("look.nose.on")])),
                Some(self.f_row(s, "cheeks", vec![self.f_color(s, "look.cheeks.color", &["#F58F7C", "#F2A7B8"], None), flag("look.cheeks.on")])),
                Some(self.f_number(s, "strength", "look.cheeks.strength", 0.0, 100.0)),
            ]),
            self.f_rows(s, vec![
                Some(self.f_row(s, "ears", vec![self.f_kind(s, "ears", "look.ears.shape", &["none", "round", "pointed", "long", "floppy"])])),
                ears.then(|| self.f_number(s, "ears.size", "look.ears.size", 50.0, 160.0)),
                Some(self.f_row(s, "tail", vec![self.f_kind(s, "tail", "look.tail", &["none", "puff", "bushy"])])),
            ]),
        ]
    }

    fn friend_clothes(&self, s: &State) -> Vec<El> {
        let on = s.on("mishmish");
        let w = &s.wardrobe;
        let Some(pieces) = w["pieces"].as_array() else {
            return Vec::new();
        };
        let en = s.en();
        let word = |names: &Value| names[en as usize].as_str().unwrap_or("").to_string();
        let l = &s.settings["mishmish"]["look"];
        let none = json!({ "kind": "none", "color": "", "second": "" });
        let same = |c: &Value| {
            let all: Vec<Value> = pieces.iter().map(|p| {
                let key = p["key"].as_str().unwrap_or("");
                if c[key]["kind"].as_str() == Some("none") { json!(key) } else { json!([key, c[key]["kind"], c[key]["color"], c[key]["second"]]) }
            }).collect();
            serde_json::to_string(&all).unwrap_or_default()
        };
        // What carries it down is no part of an outfit.
        let dressed = |clothes: &Value| {
            with_piece(clothes, "chute", l["clothes"]["chute"].clone())
        };
        let worn = same(&l["clothes"]);
        let outfits = w["outfits"].as_array().into_iter().flatten().map(|o| {
            let look = in_clothes(l, o["clothes"].clone());
            let on = same(&dressed(&o["clothes"])) == worn;
            let put = dressed(&o["clothes"]);
            self.friend_card(&look, on, &word(&o["names"]), false, move |v| *at(v, "look.clothes") = put.clone())
        });
        // All there is of one piece, each kind alone on it, and its colors.
        let piece = |p: &Value| -> Vec<El> {
            let key = p["key"].as_str().unwrap_or("").to_string();
            let now = &l["clothes"][&key];
            let kinds = p["kinds"].as_array().cloned().unwrap_or_default();
            let model = kinds.iter().find(|m| m["key"] == now["kind"]).cloned();
            let card = |kind: &str, name: String| {
                let mut one = none.clone();
                one["kind"] = json!(kind);
                let look = in_clothes(l, with_piece(&s.defaults["mishmish"]["look"]["clothes"], &key, one.clone()));
                let key = key.clone();
                self.friend_card(&look, Some(kind) == now["kind"].as_str(), &name, key == "chute" && kind != "none", move |v| *at(v, &format!("look.clothes.{key}")) = one.clone())
            };
            let mut out = vec![h("div").class("picks").class("friend-looks").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).attr("data-piece", &key)
                .child(card("none", word(&p["none"])))
                .children(kinds.iter().map(|m| card(m["key"].as_str().unwrap_or(""), word(&m["names"]))))];
            if let Some(model) = model {
                let swatch = |part: &str, name: &str| {
                    let shown = now[part].as_str().filter(|c| !c.is_empty()).or(model[part].as_str()).unwrap_or("").to_string();
                    let (key, part) = (key.clone(), part.to_string());
                    self.color(&shown, move |v, c| *at(v, &format!("look.clothes.{key}.{part}")) = json!(c)).attr("title", s.t(name)).attr("aria-label", format!("{}: {}", word(&p["names"]), s.t(name)))
                };
                let k2 = key.clone();
                let me = self.clone();
                let back = h("button").class("ghost").text(s.t("m.usual")).hidden_if(now["color"].as_str().unwrap_or("").is_empty() && now["second"].as_str().unwrap_or("").is_empty())
                    .on_click(move || me.change(|v| {
                        *at(v, &format!("look.clothes.{k2}.color")) = json!("");
                        *at(v, &format!("look.clothes.{k2}.second")) = json!("");
                    }));
                let mut controls = vec![back, swatch("color", "m.color")];
                if model["second"].as_str().is_some_and(|c| !c.is_empty()) {
                    controls.push(swatch("second", "m.second"));
                }
                out.push(self.rows(s, "mishmish", vec![h("div").class("row").child(label(&format!("{}: {}", s.t("m.colors"), word(&model["names"])), "")).children(controls)]));
            }
            out
        };
        let chute = pieces.iter().find(|p| p["key"] == "chute");
        let others: Vec<&Value> = pieces.iter().filter(|p| p["key"] != "chute").collect();
        let open = others.iter().find(|p| p["key"].as_str() == Some(s.friend_piece.as_str())).or(others.first()).copied();
        let chips = others.iter().map(|p| {
            let key = p["key"].as_str().unwrap_or("").to_string();
            let chosen = open.is_some_and(|o| o["key"] == p["key"]);
            let me = self.clone();
            h("button").class("friend-piece").class_if("on", chosen).class_if("worn", l["clothes"][&key]["kind"].as_str().unwrap_or("none") != "none")
                .attr("value", &key).attr("aria-pressed", if chosen { "true" } else { "false" }).text(word(&p["names"]))
                .on_click(move || {
                    me.state.borrow_mut().friend_piece = key.clone();
                    me.dirty.set(true);
                })
        });
        let mut out = vec![
            self.group(s, "m.outfits"),
            h("div").class("picks").class("friend-looks").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).attr("data-piece", "outfits").children(outfits),
            self.group(s, "m.pieces"),
            h("div").class("friend-pieces").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).children(chips),
        ];
        if let Some(open) = open {
            out.extend(piece(open));
        }
        if let Some(chute) = chute {
            out.push(self.group(s, "m.chute"));
            out.extend(piece(chute));
            let me = self.clone();
            out.push(h("button").class("ghost").class("friend-try").text(s.t("m.try")).attr_if("disabled", "", !s.on("mishmish")).on_click(move || me.friend_event("dive")));
        }
        out
    }

    fn friend_does(&self, s: &State) -> Vec<El> {
        let on = s.on("mishmish");
        let m = &s.settings["mishmish"];
        let en = s.en();
        let sound = m["sound"].as_bool().unwrap_or(false);
        let note = m["does"]["note"].as_bool().unwrap_or(false);
        let mut first = Vec::new();
        if s.screens.len() > 1 {
            let mut where_ = vec![(String::new(), s.t("m.anywhere")), ("main".to_string(), s.t("mo.primary"))];
            for (n, sc) in s.screens.iter().enumerate().filter(|(_, sc)| !sc.primary) {
                where_.push((sc.name.clone(), format!("{} {}", s.t("screen"), n + 1)));
            }
            first.push(Some(self.f_row(s, "where", vec![self.seg(where_, m["screen"].as_str().unwrap_or(""), |v, x| *at(v, "screen") = json!(x))])));
        }
        first.push(Some(self.f_number(s, "high", "size", 60.0, 300.0)));
        first.push(Some(self.f_number(s, "activity", "activity", 0.0, 100.0)));
        first.push(Some(self.f_flip(s, "saves", "saves")));
        first.push(Some(self.f_flip(s, "sound", "sound")));
        first.push(sound.then(|| self.f_number(s, "volume", "volume", 0.0, 100.0)));
        // A length of time, one of these: in seconds, or in so many of them.
        let long = |k: &str, path: &'static str, all: &[i64], of: i64, never: &str| {
            let now = get(s, path).as_i64().unwrap_or(0);
            let mut some: Vec<i64> = all.to_vec();
            if !some.contains(&now) {
                some.insert(0, now);
            }
            let words = some.iter().map(|&n| (n.to_string(), if n == 0 { s.t(never) } else { time_words(n.saturating_mul(of), en, s) })).collect();
            self.f_row(s, k, vec![self.select(words, &now.to_string(), move |v, x| *at(v, path) = json!(x.parse::<i64>().unwrap_or(0)))])
        };
        let kinds = {
            let of = &m["notes"]["kinds"];
            h("div").class("friend-kinds").children(["verse", "hadith", "prayer", "wisdom", "proverb"].iter().map(|&k| {
                let on = of[k].as_bool().unwrap_or(false);
                let others = ["verse", "hadith", "prayer", "wisdom", "proverb"].iter().filter(|&&o| of[o].as_bool().unwrap_or(false)).count();
                let me = self.clone();
                h("button").class("friend-piece").class_if("on", on).attr("aria-pressed", if on { "true" } else { "false" }).text(s.t(&format!("m.kind.{k}"))).on_click(move || {
                    // At least one stays.
                    if on && others < 2 {
                        me.toast("m.kind.one", false);
                        return;
                    }
                    me.change(|v| *at(v, &format!("notes.kinds.{k}")) = json!(!on));
                })
            }))
        };
        // A sheet of one's own: its button gives one, while Mishmish is there.
        let pen = {
            let me = self.clone();
            h("button").class("ghost").text(s.t("m.pen.do")).attr_if("disabled", "", !on).on_click(move || me.friend_event("write"))
        };
        vec![
            self.f_rows(s, first),
            self.group(s, "m.own"),
            self.f_rows(s, vec![
                Some(self.f_row(s, "pen", vec![pen])),
                Some(long("own.stays", "notes.own", &[900, 1800, 3600, 10800, 21600, 43200, 86400, 259200, 604800, 0], 1, "m.never")),
            ]),
            self.group(s, "m.notes"),
            self.f_rows(s, vec![
                Some(self.f_flip(s, "note", "does.note")),
                note.then(|| long("stays", "notes.stays", &[15, 30, 60, 120, 180, 300, 600, 1800, 3600, 0], 1, "m.until")),
                note.then(|| long("every", "notes.every", &[10, 20, 30, 60, 120, 180, 360, 720, 1440], 60, "m.until")),
                note.then(|| self.f_row(s, "kinds", vec![kinds])),
            ]),
            self.group(s, "m.does"),
            h("div").class("rows").class("two").class_if("off", !on).attr("data-rows", "mishmish").var("pointer-events", if on { "auto" } else { "none" }).children(DOES.iter().map(|&(k, path)| self.f_flip(s, k, path))),
        ]
    }
}

/// How long it has been with you, as the words say it.
fn age_words(n: i64, en: bool) -> String {
    if en {
        if n == 1 { "Its first day with you".into() } else { format!("With you for {n} days") }
    } else {
        match n {
            1 => "يومه الأول معك".into(),
            2 => "يومه الثاني معك".into(),
            _ => format!("معك منذ {n} {}", if n <= 10 { "أيام" } else { "يومًا" }),
        }
    }
}

/// A length of time in words, as fTime says it.
fn time_words(secs: i64, en: bool, s: &State) -> String {
    // Arabic has words of their own for one and for two; from eleven on the other plural.
    let count = |n: f64, ar: [&str; 4], one: &str, more: &str| match n {
        _ if en => format!("{} {}", fmt(n), if n == 1.0 { one } else { more }),
        1.0 => ar[0].to_string(),
        2.0 => ar[1].to_string(),
        _ => format!("{} {}", fmt(n), if n < 11.0 { ar[2] } else { ar[3] }),
    };
    let n = secs as f64;
    if secs == 0 {
        s.t("m.until")
    } else if secs < 60 {
        if en { format!("{secs} seconds") } else { format!("{secs} ثانية") }
    } else if secs < 3600 {
        count(n / 60.0, ["دقيقة", "دقيقتان", "دقائق", "دقيقة"], "minute", "minutes")
    } else if secs % 86400 != 0 {
        count(n / 3600.0, ["ساعة", "ساعتان", "ساعات", "ساعة"], "hour", "hours")
    } else {
        count(n / 86400.0, ["يوم", "يومان", "أيام", "أيام"], "day", "days")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notch::tests::{odd, press, window, words};

    fn page(p: &Panel, tab: &str) -> El {
        p.state.borrow_mut().friend_tab = tab.into();
        p.mishmish(h("div"), &p.state.borrow())
    }

    #[test]
    fn odd_settings_end_nothing() {
        let part = window("mishmish", json!("as it is")).state.borrow().settings["mishmish"].clone();
        let kinds = json!([{ "key": "none", "names": ["بدون", "None"] }, { "key": "cap", "names": ["قبعة", "Cap"], "color": "#ff0000", "second": "" }]);
        let known = json!({ "pieces": [{ "key": "hat", "names": ["قبعة", "Hat"], "kinds": kinds }], "outfits": [{ "key": "a", "names": ["أ", "A"], "clothes": {} }, 4] });
        for to in odd(&part) {
            for wardrobe in [Value::Null, json!(5), json!({ "pieces": [1, null], "outfits": "x" }), known.clone()] {
                for tab in TABS {
                    let p = window("mishmish", to.clone());
                    p.state.borrow_mut().wardrobe = wardrobe.clone();
                    p.state.borrow_mut().friend_now = to.clone();
                    press(&page(&p, tab));
                    page(&p, tab);
                }
            }
        }
    }

    #[test]
    fn a_length_of_time_in_words() {
        let p = window("mishmish", json!("as it is"));
        let s = p.state.borrow();
        for (secs, en, ar) in [(45, "45 seconds", "45 ثانية"), (900, "15 minutes", "15 دقيقة"), (3600, "1 hour", "ساعة"), (10800, "3 hours", "3 ساعات"), (86400, "1 day", "يوم"), (259200, "3 days", "3 أيام"), (604800, "7 days", "7 أيام")] {
            assert_eq!((time_words(secs, true, &s).as_str(), time_words(secs, false, &s).as_str()), (en, ar));
        }
    }

    #[test]
    fn all_it_does_is_offered() {
        let p = window("mishmish", json!("as it is"));
        let does = words(&page(&p, "does"));
        for k in ["m.own", "m.never", "m.saves", "m.does.bring"] {
            let word = p.state.borrow().t(k);
            assert!(word != k && does.contains(&word), "{k}: {word}");
        }
    }
}
