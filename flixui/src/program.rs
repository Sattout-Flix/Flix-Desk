//! What the program tells the window and what it answers it, as app.js has them: load(),
//! the status asked each second, the program's events, and each invoke() that is awaited.
use crate::panel::{Device, Panel, Screen};
use serde_json::Value;
use std::collections::HashMap;

/// What the window does with an answer, on its own thread, when it comes.
pub type Answer = Box<dyn FnOnce(&Panel, Result<Value, String>)>;

/// The update, as panel-update.js keeps it in `up`: its step is "" (nothing new), "new",
/// "load", "end", or what went wrong.
#[derive(Clone, Debug, Default)]
pub struct Update {
    pub version: String,
    pub step: String,
    pub percent: i64,
    /// The version that did not start and was put back, if one was.
    pub back: String,
    /// This version.
    pub mine: String,
    /// What the version's row on the program's page says while it looks, and after.
    pub note: Option<String>,
    pub checking: bool,
}

impl Update {
    /// What went wrong, in words (upError).
    pub fn error_key(&self) -> &'static str {
        match self.step.as_str() {
            "disk" => "up.disk",
            "file" => "up.file",
            "not installed" => "up.folder",
            e if e.starts_with("internet") || e.starts_with("answer") => "up.net",
            _ => "up.stuck",
        }
    }
}

fn screens_of(v: &Value) -> Vec<Screen> {
    v.as_array().map(|all| all.iter().map(|s| Screen { name: s["name"].as_str().unwrap_or("").into(), primary: s["primary"].as_bool().unwrap_or(false), width: s["width"].as_i64().unwrap_or(0), height: s["height"].as_i64().unwrap_or(0) }).collect()).unwrap_or_default()
}

fn device_of(d: &Value) -> Device {
    Device { kind: d["kind"].as_str().unwrap_or("").into(), name: d["name"].as_str().unwrap_or("").into(), percent: d["percent"].as_i64().unwrap_or(0), charging: d["charging"].as_bool().unwrap_or(false) }
}

impl Panel {
    /// Asks the program, as invoke(): `then` is told its answer, on this thread, when it comes.
    pub(crate) fn ask(&self, name: &str, args: Value, then: impl FnOnce(&Panel, Result<Value, String>) + 'static) {
        (self.asked)(name, args, Box::new(then));
    }

    /// Something the program could not do, at the foot of the window (fail).
    pub(crate) fn fail(&self, e: &str) {
        let text = format!("{}{e}", self.state.borrow().t("error"));
        self.say(text, true);
    }

    /// What `load` gives. True if it is not what the page shows, as app.js load() tells.
    pub fn loaded(&self, all: &Value) -> bool {
        let mut s = self.state.borrow_mut();
        // updateFound
        s.up.mine = all["version"].as_str().unwrap_or("").into();
        s.up.back = all["updateFailed"].as_str().unwrap_or("").into();
        if all["updating"].as_bool() == Some(true) && !["load", "end"].contains(&s.up.step.as_str()) {
            s.up.step = "load".into();
        } else if all["update"].is_object() && s.up.step.is_empty() {
            s.up.version = all["update"]["version"].as_str().unwrap_or("").into();
            s.up.step = "new".into();
        }
        self.dirty.set(true);
        // Asked before the last change here was saved: it would take that change back.
        if !s.settings.is_null() && self.just_edited() {
            return false;
        }
        let mut settings = all["settings"].clone();
        if all["defaults"].is_object() {
            crate::panel::shaped(&mut settings, &all["defaults"]);
        }
        let kept = |k: &Value| [k["favorites"].clone(), k["khatma"].clone()];
        let screens = screens_of(&all["screens"]);
        let autostart = all["autostart"].as_bool().unwrap_or(false);
        if s.settings == settings && s.autostart == autostart && s.screens == screens && kept(&s.kept) == kept(&all["kept"]) {
            return false;
        }
        s.settings = settings;
        s.defaults = all["defaults"].clone();
        s.autostart = autostart;
        s.installed = all["installed"].as_bool().unwrap_or(false);
        s.screens = screens;
        s.kept = if all["kept"].is_object() { all["kept"].clone() } else { Value::Object(Default::default()) };
        s.version = all["version"].as_str().unwrap_or("").into();
        // Built again, the page has no card to choose a color open.
        if !s.up.checking {
            s.up.note = None;
        }
        drop(s);
        self.close_picker();
        true
    }

    /// Something was changed here a moment ago, which may not be saved yet: that is 220 ms after.
    fn just_edited(&self) -> bool {
        self.edited.get().is_some_and(|t| t.elapsed().as_millis() < 500)
    }

    /// The settings after the program told a part of them: nothing in them is missing.
    fn mend(s: &mut crate::panel::State) {
        let crate::panel::State { settings, defaults, .. } = s;
        if defaults.is_object() {
            crate::panel::shaped(settings, defaults);
        }
    }

    /// What `status` gives: how each part does, the devices, the keys taken. True if
    /// something is not as the page shows it.
    pub fn status(&self, now: &Value) -> bool {
        let Some(all) = now.as_object() else { return false };
        let mut states = HashMap::new();
        let mut devices = Vec::new();
        for (k, v) in all {
            match (k.as_str(), v) {
                ("devices", Value::Array(list)) => devices = list.iter().map(device_of).collect(),
                (_, Value::String(x)) => drop(states.insert(k.clone(), x.clone())),
                (_, Value::Bool(true)) => drop(states.insert(k.clone(), "true".into())),
                (_, Value::Number(n)) => drop(states.insert(k.clone(), n.to_string())),
                (_, Value::Array(list)) if !list.is_empty() => drop(states.insert(k.clone(), list.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect::<Vec<_>>().join(","))),
                _ => {}
            }
        }
        let mut s = self.state.borrow_mut();
        if s.states == states && s.devices == devices {
            return false;
        }
        s.states = states;
        s.devices = devices;
        self.dirty.set(true);
        true
    }

    /// What the program tells, as app.js and panel-update.js hear it.
    pub fn heard(&self, event: &str, payload: &Value) {
        match event {
            "window-size" => {
                let mut s = self.state.borrow_mut();
                if let (Some(w), Some(h)) = (payload[0].as_u64(), payload[1].as_u64()) {
                    s.settings["windowWide"] = Value::from(w);
                    s.settings["windowTall"] = Value::from(h);
                }
            }
            // Dragged on the desktop while this window is open.
            "desk" => {
                let mut s = self.state.borrow_mut();
                if s.settings["desk"].is_object() {
                    s.settings["desk"]["places"] = payload["desk"]["places"].clone();
                }
            }
            // The Start menu that was kept open.
            "held" => {
                self.hold(payload.as_str() == Some("open"));
                if payload.as_str() == Some("failed") {
                    self.toast("s.hold.failed", true);
                }
            }
            // Changed in the control center itself; the same for Notchi.
            "control" => {
                let mut s = self.state.borrow_mut();
                if s.settings["control"] != payload["control"] {
                    s.settings["control"] = payload["control"].clone();
                    Self::mend(&mut s);
                    self.dirty.set(true);
                }
            }
            "notch-set" => {
                let mut s = self.state.borrow_mut();
                if s.settings["notch"] != *payload {
                    s.settings["notch"] = payload.clone();
                    Self::mend(&mut s);
                    self.dirty.set(true);
                }
            }
            // Arranged on the desktop, with everything about it.
            "edited" => {
                let mut s = self.state.borrow_mut();
                if s.settings["desk"] != payload["desk"] || s.settings["dock"] != payload["dock"] {
                    if let Some(all) = payload.as_object() {
                        for (k, v) in all {
                            s.settings[k] = v.clone();
                        }
                    }
                    Self::mend(&mut s);
                    self.dirty.set(true);
                }
            }
            "dock" => {
                let mut s = self.state.borrow_mut();
                s.settings["dock"] = payload.clone();
                Self::mend(&mut s);
                self.dirty.set(true);
            }
            "page" => {
                if let Some(to) = payload.as_str() {
                    self.go(to);
                }
            }
            "update" => {
                let mut s = self.state.borrow_mut();
                if !["load", "end"].contains(&s.up.step.as_str()) {
                    s.up.version = payload["version"].as_str().unwrap_or("").into();
                    s.up.step = "new".into();
                    self.dirty.set(true);
                }
            }
            "update-progress" => {
                let mut s = self.state.borrow_mut();
                s.up.step = "load".into();
                s.up.percent = payload.as_i64().unwrap_or(0);
                self.dirty.set(true);
            }
            _ => {}
        }
    }

    /// A page, and in it a tab of Notchi or an icon of the dock: "dock:3", "notch:keys".
    pub fn go(&self, to: &str) {
        let (id, item) = to.split_once(':').unwrap_or((to, ""));
        if !crate::panel::PAGES.contains(&id) {
            return;
        }
        if id == "notch" {
            if crate::notch::TABS.iter().any(|(t, _)| *t == item) {
                self.state.borrow_mut().notch_tab = item.into();
            }
        } else if let Ok(i) = item.parse::<i64>() {
            self.state.borrow_mut().dock_item = i;
        }
        self.show(id);
    }

    /// The update is installed (updateNow): its bar fills as it comes.
    pub(crate) fn update_now(&self) {
        {
            let mut s = self.state.borrow_mut();
            s.up.step = "load".into();
            s.up.percent = 0;
        }
        self.dirty.set(true);
        self.ask("install_update", Value::Null, |me, r| {
            let done = r.is_ok();
            me.state.borrow_mut().up.step = match r {
                Ok(_) => "end".into(),
                Err(e) => e,
            };
            me.dirty.set(true);
            // The installer ends this program within seconds: if it is still here, it stuck.
            if done {
                me.ask("later", serde_json::json!({ "ms": 45000 }), |me, _| {
                    if me.state.borrow().up.step != "end" {
                        return;
                    }
                    me.ask("load", Value::Null, |me, r| {
                        if r.is_ok_and(|all| all["updating"].as_bool() != Some(true)) && me.state.borrow().up.step == "end" {
                            me.state.borrow_mut().up.step = "stuck".into();
                            me.dirty.set(true);
                        }
                    });
                });
            }
        });
    }

    /// The version's row: looks for a new one (updateRows).
    pub(crate) fn check_update(&self) {
        {
            let mut s = self.state.borrow_mut();
            s.up.checking = true;
            s.up.note = Some(s.t("check.wait"));
        }
        self.dirty.set(true);
        self.ask("check_update", Value::Null, |me, r| {
            let mut s = me.state.borrow_mut();
            s.up.checking = false;
            s.up.note = Some(match r {
                Ok(found) if found.is_object() => {
                    let v = found["version"].as_str().unwrap_or("").to_string();
                    s.up.version = v.clone();
                    s.up.step = "new".into();
                    s.tn("up.new", &[&v])
                }
                Ok(_) => format!("\u{200e}{}\u{200e} · {}", s.up.mine, s.t("check.none")),
                Err(_) => s.t("check.fail"),
            });
            me.dirty.set(true);
        });
    }

    /// How Mishmish is, asked every 1.5 s while its page is open (friendAsk).
    pub(crate) fn friend_poll(&self) {
        {
            let mut s = self.state.borrow_mut();
            if s.page != "mishmish" {
                s.busy.remove("friend");
                return;
            }
            s.busy.insert("friend".into());
        }
        let on = self.state.borrow().settings["mishmish"]["on"].as_bool() == Some(true);
        let next = |me: &Panel| me.ask("later", serde_json::json!({ "ms": 1500 }), |me, _| me.friend_poll());
        if !on {
            self.set_friend(Value::Null);
            return next(self);
        }
        self.ask("friend_state", Value::Null, move |me, r| {
            let now = r.unwrap_or(Value::Null);
            me.set_friend(if now["needs"].is_null() { Value::Null } else { now });
            next(me);
        });
    }

    fn set_friend(&self, now: Value) {
        let mut s = self.state.borrow_mut();
        if s.friend_now != now {
            s.friend_now = now;
            self.dirty.set(true);
        }
    }

    /// Loaded again, as after a look or a backup was opened: built anew if it changed.
    pub(crate) fn reload(&self, then: impl FnOnce(&Panel) + 'static) {
        self.ask("load", Value::Null, move |me, r| match r {
            Ok(all) => {
                me.loaded(&all);
                // Not taken, for a change just made here: asked again once that is saved.
                if me.just_edited() {
                    me.ask("later", serde_json::json!({ "ms": 700 }), |me, _| me.ask("load", Value::Null, |me, r| if let Ok(all) = r {
                        me.loaded(&all);
                    }));
                }
                then(me);
            }
            Err(e) => me.fail(&e),
        });
    }
}
