//! The pieces every page of the window is made of, as app.js makes them with
//! h(): the head of a page, the switch of a part, rows, switches, choices,
//! sliders with their number, colors. The same elements and classes, so that
//! the same sheet styles them; what live() changes in them is set as they are built.
use crate::dom::{h, El};
use crate::panel::{icon, Panel, State};
use serde_json::Value;
use std::rc::Rc;

/// A setting's place in the settings, as "glass.line".
fn at<'a>(v: &'a mut Value, path: &str) -> &'a mut Value {
    path.split('.').fold(v, |v, k| &mut v[k])
}

impl Panel {
    /// The title of a page, what it is for, and the button that puts it back as it was.
    pub(crate) fn head(&self, s: &State, id: &str, reset: Option<&'static [&'static str]>) -> El {
        let mut head = h("div").class("page-head").child(h("div").child(h("h2").text(s.t(id))).child(h("p").class("muted").text(s.t(&format!("{id}.lead")))));
        if let Some(parts) = reset {
            let me = self.clone();
            head = head.child(h("button").class("ghost").text(s.t("reset")).on_click(move || {
                let d = me.state.borrow().defaults.clone();
                me.change(|v| {
                    for &p in parts {
                        // What was chosen, not set, stays: the city of the desktop, the dock's icons,
                        // whether a part is on, the name of Mishmish.
                        let keep: &[&str] = match p {
                            "desk" => &["place"],
                            "dock" => &["items"],
                            "control" | "notch" => &["on"],
                            "mishmish" => &["on", "name"],
                            _ => &[],
                        };
                        let was: Vec<(&str, Value)> = keep.iter().map(|&k| (k, v[p][k].clone())).collect();
                        v[p] = d[p].clone();
                        for (k, old) in was.into_iter().filter(|(_, old)| !old.is_null()) {
                            v[p][k] = old;
                        }
                    }
                });
                me.toast("reset.done", false);
            }));
        }
        head
    }

    /// A part that is switched on and off: its icon, its name, how it does, its switch.
    pub(crate) fn master(&self, s: &State, ico: &str, key: &str, state: &str, title: &str, note: &str) -> El {
        self.master_with(s, ico, key, state, title, note, Vec::new())
    }

    /// The same, with more buttons before its switch.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn master_with(&self, s: &State, ico: &str, key: &str, state: &str, title: &str, note: &str, more: Vec<El>) -> El {
        let on = s.on(key);
        let now = s.state_of(key, state);
        let special = format!("st.{state}.{now}");
        let mut words = if s.words.get(&special, false).is_some() {
            s.t(&special)
        } else if now == "symbols" && s.states.contains_key("symbolsError") {
            s.t("st.symbolsError")
        } else {
            s.t(&format!("st.{now}"))
        };
        if !note.is_empty() && now == "on" {
            words = format!("{words} · {note}");
        }
        let retry = !matches!(s.states.get(state).map(String::as_str), Some("paused" | "failed"));
        let key_owned = key.to_string();
        h("div").class("master").class_if("enabled", on).attr("data-on", key)
            .child(h("div").class("mod-badge").html(&icon(ico)))
            .child(h("div").class("label").child(h("b").text(title)).child(h("span").child(h("span").class("state").class(&now).attr("data-state", state).attr("data-key", key).attr("data-note", note).text(words))))
            .child({
                let me = self.clone();
                h("button").class("ghost").hidden_if(retry).attr("data-retry", state).text(s.t("retry")).on_click(move || (me.act)("retry", Value::Null))
            })
            .children(more)
            .child(self.toggle(on, move |v, on| v[&key_owned]["on"] = Value::Bool(on)))
    }

    /// A row: its name, what it does, and the controls that set it.
    pub(crate) fn row(&self, title: &str, note: &str, controls: Vec<El>) -> El {
        h("div").class("row").child(label(title, note)).children(controls)
    }

    /// Rows under a part's switch: quiet while it is off.
    pub(crate) fn rows(&self, s: &State, key: &str, kids: Vec<El>) -> El {
        h("div").class("rows").class_if("off", !key.is_empty() && !s.on(key)).attr("data-rows", key).children(kids)
    }

    pub(crate) fn group(&self, s: &State, k: &str) -> El {
        h("h4").class("group").text(s.t(k))
    }

    pub(crate) fn foot_note(&self, text: String) -> El {
        h("p").class("foot-note").text(text)
    }

    /// A switch.
    pub(crate) fn toggle(&self, on: bool, set: impl Fn(&mut Value, bool) + 'static) -> El {
        let me = self.clone();
        h("label").class("switch").child(h("input").attr("type", "checkbox").checked(on).on_change(move |v| me.change(|s| set(s, v)))).child(h("i"))
    }

    /// A switch for a setting that is true or false.
    pub(crate) fn flag(&self, s: &State, path: &'static str) -> El {
        let on = path.split('.').fold(&s.settings, |v, k| &v[k]).as_bool().unwrap_or(false);
        self.toggle(on, move |v, on| *at(v, path) = Value::Bool(on))
    }

    /// One of a few choices, side by side.
    pub(crate) fn seg(&self, options: Vec<(String, String)>, now: &str, set: impl Fn(&mut Value, &str) + 'static) -> El {
        let set = std::rc::Rc::new(set);
        h("div").class("seg").children(options.into_iter().map(|(value, text)| {
            let (me, set, v) = (self.clone(), set.clone(), value.clone());
            h("button").attr("value", value.clone()).class_if("on", value == now).attr("aria-pressed", if value == now { "true" } else { "false" }).text(text).on_click(move || me.change(|s| set(s, &v)))
        }))
    }

    /// A number: a slider to drag, and the number to read or type.
    pub(crate) fn number(&self, min: f64, max: f64, now: f64, set: impl Fn(&mut Value, f64) + 'static) -> El {
        let set = std::rc::Rc::new(set);
        let (me, slid) = (self.clone(), set.clone());
        let p = ((now - min) / (max - min)).clamp(0.0, 1.0);
        // The thumb where the browser puts it: along the track less its own width.
        // A share of the track less the thumb's own width: the thumb sits in a box that much narrower.
        // Never squeezed at the end, where it reaches past that box.
        let thumb = h("div").attr("pseudo", "-webkit-slider-thumb").var("margin-left", format!("{}%", p * 100.0)).var("flex-shrink", "0");
        let thumb = h("div").var("display", "flex").var("margin-right", "18px").child(thumb);
        let range = h("input").attr("type", "range").attr("min", fmt(min)).attr("max", fmt(max)).var("--p", format!("{}%", p * 100.0))
            .child(h("div").attr("pseudo", "-webkit-slider-container").child(h("div").attr("pseudo", "-webkit-slider-runnable-track").child(thumb)))
            .slider(min, max, now, move |v| me.change(|s| slid(s, v)));
        // The number typed, as app.js takes it: rounded, kept between the ends; what is not a
        // number leaves it as it was.
        let me = self.clone();
        let field = h("input").attr("type", "number").attr("min", fmt(min)).attr("max", fmt(max)).child(h("div").attr("pseudo", "-internal-inner-editor").text(fmt(now)))
            .on_commit(move |typed| {
                let v = typed.trim().parse::<f64>().ok().map(|n| (n + 0.5).floor()).filter(|n| n.is_finite()).map_or(now, |n| n.clamp(min, max));
                me.change(|s| set(s, v));
            });
        h("div").class("num").child(range).child(field)
    }

    /// A number setting, as a row.
    pub(crate) fn number_row(&self, s: &State, part: &str, k: &'static str, min: f64, max: f64) -> El {
        let part_owned = part.to_string();
        let now = s.num(part, k, min);
        self.row(&s.t(k), "", vec![self.number(min, max, now, move |v, n| v[&part_owned][k] = whole(n))])
    }

    /// A color, shown; pressed, the card to choose another opens.
    /// What cannot be taken back needs a second press: the first turns the button red and
    /// asks again for 4 seconds; the second does it.
    pub(crate) fn sure(&self, s: &State, k: &str, class: &str, f: impl Fn(&Panel) + 'static) -> El {
        let armed = s.sure.as_ref().is_some_and(|x| x.0 == k);
        let (me, key) = (self.clone(), k.to_string());
        let b = h("button").class("ghost");
        let b = if class.is_empty() { b } else { b.class(class) };
        b.class_if("sure", armed).text(s.t(if armed { "sure" } else { k })).on_click(move || {
            let armed = me.state.borrow().sure.as_ref().is_some_and(|x| x.0 == key);
            me.state.borrow_mut().sure = if armed { None } else { Some((key.clone(), None)) };
            me.dirty.set(true);
            if armed {
                f(&me);
            }
        })
    }

    /// A choice among words, as a <select>: the chosen word shown, the browser's arrow at its end.
    pub(crate) fn select(&self, options: Vec<(String, String)>, now: &str, set: impl Fn(&mut Value, &str) + 'static) -> El {
        let on = options.iter().position(|(v, _)| v == now).unwrap_or(0);
        let shown = options.get(on).map(|(_, t)| t.clone()).unwrap_or_default();
        let me = self.clone();
        // Its options, unseen, as the list the browser opens shows them.
        h("select").child(h("div").attr("pseudo", "-internal-menulist-text").text(shown))
            .children(options.into_iter().enumerate().map(|(i, (v, t))| h("option").attr("value", v).checked(i == on).text(t)))
            .on_pick(move |v| me.change(|s| set(s, v)))
    }

    /// What opens and closes under its line, as <details>: shut, only the line is there.
    pub(crate) fn details(&self, s: &State, key: &str, class: &str, line: El, body: impl FnOnce() -> El) -> El {
        let open = s.open.contains(key);
        let me = self.clone();
        let k = key.to_string();
        let mut d = h("details").class(class);
        if open {
            d = d.attr("open", "");
        }
        d = d.child(h("summary").child(line).on_click(move || me.flip_open(&k)));
        if open {
            d = d.child(body());
        }
        d
    }

    /// The program's colors to choose, and one of the user's own: the one on now marked.
    pub(crate) fn tones(&self, s: &State) -> Vec<El> {
        let accent = s.settings["accent"].as_str().unwrap_or("orange").to_string();
        let mine = if accent.starts_with('#') { "own".to_string() } else { accent };
        let colors: Vec<String> = s.words.list("ACCENTS").iter().filter_map(|r| r.first().cloned()).collect();
        colors.into_iter().chain(Some("own".to_string())).map(|c| {
            let me = self.clone();
            let pick = c.clone();
            let title = s.t(&format!("c.{c}"));
            h("button").attr("data-c", &c).attr("title", &title).attr("aria-label", format!("{}: {title}", s.t("accent"))).class_if("on", c == mine).attr("aria-pressed", if c == mine { "true" } else { "false" }).on_click(move || {
                // The user's own opens the card to choose it, which is not made yet.
                if pick != "own" {
                    me.change(|v| v["accent"] = Value::String(pick.clone()));
                }
            })
        }).collect()
    }

    /// Ready-made colors and one of the person's own. `words` are those that are not a
    /// color: the class of their dot, their name, and the color they are now, if not the program's.
    pub(crate) fn shades(&self, s: &State, list: &[&str], now: &str, words: &[(&str, &str, &str, Option<String>)], set: impl Fn(&mut Value, &str) + 'static) -> El {
        let set = std::rc::Rc::new(set);
        let word = |c: &str| words.iter().find(|w| w.0 == c);
        // What a word's dot is now: its own color, or the program's.
        let shown = |c: &str| if c.starts_with('#') { c.to_string() } else { word(c).and_then(|w| w.3.clone()).unwrap_or_else(|| "rgb(var(--a))".into()) };
        let dots = list.iter().map(|&c| {
            let (me, set, pick) = (self.clone(), set.clone(), c.to_string());
            let w = word(c);
            let title = w.map_or(String::new(), |w| s.t(w.2));
            let mut dot = h("button").class("dot").attr("title", title.clone()).attr("aria-label", if w.is_some() { title } else { c.to_string() }).class_if("on", c == now).on_click(move || me.change(|v| set(v, &pick)));
            match w {
                Some(w) => dot = dot.class(w.1),
                None => dot = dot.var("--c", c.to_string()),
            }
            dot
        });
        let own = self.color(&shown(now), {
            let set = set.clone();
            move |v, c| set(v, c)
        });
        h("div").class("dots").children(dots).child(own)
    }

    /// A word that shows a while at the foot of the window.
    pub(crate) fn toast(&self, k: &str, bad: bool) {
        let text = self.state.borrow().t(k);
        self.say(text, bad);
    }

    /// A button that asks the program and, if it says it did (true), does `then`; what went
    /// wrong is told, as `invoke(name).then(ok => ok && …).catch(fail)`.
    pub(crate) fn asking(&self, button: El, name: &'static str, then: impl Fn(&Panel) + 'static) -> El {
        let me = self.clone();
        let then = Rc::new(then);
        button.on_click(move || {
            let then = then.clone();
            me.ask(name, Value::Null, move |me, r| match r {
                Ok(Value::Bool(true)) => then(me),
                Err(e) => me.fail(&e),
                _ => {}
            });
        })
    }

    /// A word at the foot of the window, for a while, as toast() shows it.
    pub fn say(&self, text: String, bad: bool) {
        self.state.borrow_mut().toast = (text, bad, true, None);
        self.dirty.set(true);
    }
}

/// Which way words go when a field says dir="auto": that of the first letter that has one.
/// What a field shows inside it: its words, or the words it shows while it is empty.
pub(crate) fn editor(value: &str, placeholder: &str) -> El {
    let e = h("div").attr("pseudo", "-internal-inner-editor");
    if !value.is_empty() {
        e.text(value)
    } else if !placeholder.is_empty() {
        e.child(h("div").attr("pseudo", "-webkit-input-placeholder").text(placeholder))
    } else {
        e
    }
}

pub(crate) fn auto_dir(text: &str) -> &'static str {
    for c in text.chars() {
        if matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}') {
            return "rtl";
        }
        if c.is_alphabetic() {
            return "ltr";
        }
    }
    "ltr"
}

/// A name, and what it does under it.
pub(crate) fn label(title: &str, note: &str) -> El {
    let mut l = h("div").class("label").child(h("b").text(title));
    if !note.is_empty() {
        l = l.child(h("span").text(note));
    }
    l
}

/// A number for the settings as JavaScript keeps it: a whole one as a whole number, which
/// the program reads as one, not as 46.0.
pub fn whole(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9e15 { Value::from(n as i64) } else { Value::from(n) }
}

/// A number as JavaScript writes it: no ".0" for a whole one.
pub fn fmt(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}
