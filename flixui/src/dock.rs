//! The dock's page, as panel-dock.js builds it: its icons, how they look and where they are.
use crate::controls::{auto_dir, whole};
use crate::panel::set;
use crate::dom::{h, El, Files};
use crate::panel::{Panel, State};
use serde_json::{json, Value};

/// Ready-made backgrounds. The first is Nexus's own.
const GROUNDS: [(&str, &str, i64, i64, i64, i64, i64); 4] = [
    ("none", "#000000", 4, 0, 5, 0, 0),
    ("glass", "#0C0E14", 35, 30, 18, 5, 16),
    ("light", "#FFFFFF", 16, 40, 18, 5, 34),
    ("solid", "#0C0E14", 88, 0, 16, 5, 10),
];
const BIN: &str = "shell:RecycleBinFolder";
const PC: &str = "shell:MyComputerFolder";

/// The address of an item's picture: what the program draws it from.
/// A dock icon in the hand: which, the order the icons are in now, where the button went
/// down, where the pointer is once it moved 5 pixels, and whether it is away from the icons.
pub struct DockDrag {
    pub(crate) from: usize,
    pub(crate) order: Vec<usize>,
    start: (f32, f32),
    pub(crate) hand: Option<(f32, f32)>,
    pub(crate) off: bool,
}

impl DockDrag {
    /// Puts the icon where the pointer is, as settle() does: before the first icon of the
    /// nearest line whose middle is past the pointer, else after that line's last.
    fn settle(&mut self, kids: &[[f32; 4]], x: f32, y: f32, frame: [f32; 4]) {
        let Some(me) = self.order.iter().position(|&k| k == self.from) else {
            return;
        };
        let at = |c: usize| (kids[c][0] - frame[0], kids[c][1] - frame[1], kids[c][2], kids[c][3]);
        let over = |c: usize| {
            let (l, t, w, h) = at(c);
            x >= l && x < l + w && y >= t && y < t + h
        };
        if over(me) {
            return;
        }
        let all: Vec<usize> = (0..kids.len()).filter(|&c| c != me).collect();
        let far = |c: usize| {
            let (_, t, _, h) = at(c);
            (t + h / 2.0 - y).abs()
        };
        let Some(near) = all.iter().map(|&c| far(c)).min_by(f32::total_cmp) else {
            return;
        };
        let line: Vec<usize> = all.iter().copied().filter(|&c| far(c) <= near + 1.0).collect();
        let after = line.iter().copied().find(|&c| {
            let (l, _, w, _) = at(c);
            l + w / 2.0 > x
        });
        // Before which it goes, by its place now: past the end when none.
        let next = after.unwrap_or_else(|| line.last().map_or(kids.len(), |&c| c + 1));
        if next == me || me + 1 == next {
            return;
        }
        let item = self.order.remove(me);
        let to = if next > me { next - 1 } else { next };
        self.order.insert(to.min(self.order.len()), item);
    }
}

/// Where the place opened by files goes among the icons, as settle() puts it: `kids` are where
/// the strip's children are, with the place at `now` if it is among them; `n` icons.
fn settle_place(kids: &[[f32; 4]], now: Option<usize>, n: usize, x: f32, y: f32, frame: [f32; 4]) -> usize {
    if kids.len() != n + now.is_some() as usize {
        return now.unwrap_or(n);
    }
    let at = |r: [f32; 4]| (r[0] - frame[0], r[1] - frame[1], r[2], r[3]);
    let over = |r: [f32; 4]| {
        let (l, t, w, h) = at(r);
        x >= l && x < l + w && y >= t && y < t + h
    };
    if let Some(p) = now {
        if over(kids[p]) {
            return p;
        }
    }
    // Each icon by its place among the icons.
    let icon = |i: usize| kids[if now.is_some_and(|p| i >= p) { i + 1 } else { i }];
    let far = |i: usize| {
        let (_, t, _, h) = at(icon(i));
        (t + h / 2.0 - y).abs()
    };
    let Some(near) = (0..n).map(far).min_by(f32::total_cmp) else {
        return 0;
    };
    let line: Vec<usize> = (0..n).filter(|&i| far(i) <= near + 1.0).collect();
    let after = line.iter().copied().find(|&i| {
        let (l, _, w, _) = at(icon(i));
        l + w / 2.0 > x
    });
    after.unwrap_or_else(|| line.last().map_or(n, |&l| l + 1))
}

/// Which icon is open after one went from a place to another.
fn after_move(open: i64, from: i64, to: i64) -> i64 {
    if open < 0 {
        return -1;
    }
    if open == from {
        return to;
    }
    let left = if open > from { open - 1 } else { open };
    if left >= to { left + 1 } else { left }
}

/// The item whose settings were open, to change it: where it was, or where it is now if the
/// dock itself moved it meanwhile; none when it is gone.
fn item_mut<'a>(v: &'a mut Value, i: usize, path: &str) -> Option<&'a mut Value> {
    let items = v.pointer_mut("/dock/items").and_then(Value::as_array_mut)?;
    let is = |item: &Value| item.is_object() && item["path"].as_str() == Some(path);
    let at = if items.get(i).is_some_and(is) { i } else { items.iter().position(is)? };
    items.get_mut(at)
}

/// An address of Windows' own or of the web: it takes no start options.
fn is_web(path: &str) -> bool {
    path.starts_with("shell:") || path.find("://").is_some_and(|at| at >= 2 && path[..at].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
}

/// Whether Ctrl is held.
fn ctrl() -> bool {
    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x11) < 0 }
}

pub(crate) fn picture(item: &Value) -> El {
    let key = json!({ "icon": item["icon"].as_str().unwrap_or(""), "path": if item["icon"].as_str().is_some_and(|i| !i.is_empty()) { "" } else { item["path"].as_str().unwrap_or("") } });
    h("canvas").attr("width", "64").attr("height", "64").attr("src", format!("dock:{key}"))
}

/// A field of words: what it holds shown in it.
pub(crate) fn text_field(value: &str, dir: &str) -> El {
    h("input").class("text").class("wide").attr("dir", dir).attr("spellcheck", "false").child(h("div").attr("pseudo", "-internal-inner-editor").text(value))
}

impl Panel {
    /// The dock's icon whose settings are open, or none; pressed again, it closes.
    pub(crate) fn pick_dock(&self, i: i64) {
        let mut s = self.state.borrow_mut();
        s.dock_item = if s.dock_item == i { -1 } else { i };
        self.dirty.set(true);
    }

    /// An item put after the open one, or at the end; then it is the open one.
    /// Something for the dock, chosen in Windows' own dialog: put after the open icon.
    fn choose_dock(&self, folder: bool) {
        self.ask("dock_choose", json!({ "folder": folder }), |me, r| match r {
            Ok(item) if item["path"].as_str().is_some_and(|p| !p.is_empty()) => me.put_dock(item),
            Err(e) => me.fail(&e),
            _ => {}
        });
    }

    fn put_dock(&self, item: Value) {
        let at = {
            let s = self.state.borrow();
            let len = s.settings["dock"]["items"].as_array().map_or(0, Vec::len);
            if s.dock_item < 0 { len } else { (s.dock_item as usize + 1).min(len) }
        };
        self.state.borrow_mut().dock_item = at as i64;
        self.change(|v| {
            if let Some(items) = v.pointer_mut("/dock/items").and_then(Value::as_array_mut) {
                items.insert(at, item);
            }
        });
    }

    /// An item taken off, kept to be put back.
    /// The pointer moved with the button held on an icon, as grab() follows it: past 5 pixels
    /// the icon is in the hand; over the icons it takes its place among them; away from them
    /// it would go.
    fn dock_drag_to(&self, i: usize, x: f32, y: f32) {
        let (Some((r, _)), places) = (crate::dom::target(), crate::dom::siblings()) else {
            return;
        };
        let (px, py) = (r[0] + x, r[1] + y);
        let mut s = self.state.borrow_mut();
        if s.settings["dock"]["locked"].as_bool().unwrap_or(false) {
            return;
        }
        let n = s.settings["dock"]["items"].as_array().map_or(0, Vec::len);
        let Some(d) = s.dock_drag.as_mut() else {
            s.dock_drag = Some(DockDrag { from: i, order: (0..n).collect(), start: (px, py), hand: None, off: false });
            s.dock_dragged = false;
            return;
        };
        if d.hand.is_none() && (px - d.start.0).hypot(py - d.start.1) < 5.0 {
            return;
        }
        let first = d.hand.is_none();
        d.hand = Some((px, py));
        if let Some((frame, kids)) = places {
            let more = 26.0;
            d.off = !(px > frame[0] - more && px < frame[0] + frame[2] + more && py > frame[1] - more && py < frame[1] + frame[3] + more);
            if !d.off && kids.len() == d.order.len() {
                d.settle(&kids, px - frame[0], py - frame[1], frame);
            }
        }
        if first {
            s.dock_dragged = true;
        }
        drop(s);
        self.dirty.set(true);
    }

    /// The button came up, or the drag was given up: the icon goes where it was put, or off
    /// the dock when it was let go away from it.
    fn dock_drop(&self, done: bool) {
        let Some(d) = self.state.borrow_mut().dock_drag.take() else {
            return;
        };
        self.dirty.set(true);
        if !done || d.hand.is_none() {
            return;
        }
        let to = d.order.iter().position(|&k| k == d.from).unwrap_or(d.from);
        if d.off {
            self.remove_dock(d.from);
        } else if to != d.from {
            self.move_dock(d.from, to);
        }
    }

    /// An icon goes to another place; the open one stays open.
    fn move_dock(&self, from: usize, to: usize) {
        let mut moved = false;
        self.change(|v| {
            if let Some(items) = v.pointer_mut("/dock/items").and_then(Value::as_array_mut).filter(|a| from < a.len() && to < a.len()) {
                let item = items.remove(from);
                items.insert(to, item);
                moved = true;
            }
        });
        if moved {
            let mut s = self.state.borrow_mut();
            s.dock_item = after_move(s.dock_item, from as i64, to as i64);
        }
    }

    /// The same with the keyboard: Delete takes it off, Ctrl and an arrow moves it.
    fn nudge_dock(&self, i: usize, code: u32, ctrl: bool) -> bool {
        let (locked, n) = {
            let s = self.state.borrow();
            let d = &s.settings["dock"];
            (d["locked"].as_bool().unwrap_or(false), d["items"].as_array().map_or(0, Vec::len))
        };
        let to = match code {
            _ if locked => return false,
            0x2E => {
                self.remove_dock(i);
                return true;
            }
            0x25 if ctrl => i.checked_sub(1),
            0x27 if ctrl => Some(i + 1),
            _ => None,
        };
        let Some(to) = to.filter(|&to| to < n) else {
            return false;
        };
        self.move_dock(i, to);
        true
    }

    /// Files from outside, as dockFiles takes them: over the icons they open a place where they
    /// are, or at the end when they are not; let go, what they are goes there.
    fn dock_files(&self, what: &Files) {
        match what {
            Files::Over(x, y) => self.files_over(*x, *y),
            Files::Leave => {
                if self.state.borrow_mut().dock_files.take().is_some() {
                    self.dirty.set(true);
                }
            }
            Files::Drop(paths, x, y) => {
                self.files_over(*x, *y);
                let at = self.state.borrow_mut().dock_files.take();
                self.dirty.set(true);
                let Some(at) = at else {
                    return;
                };
                let got: std::rc::Rc<std::cell::RefCell<Vec<Option<Value>>>> = std::rc::Rc::new(std::cell::RefCell::new(vec![None; paths.len()]));
                let left = std::rc::Rc::new(std::cell::Cell::new(paths.len()));
                for (i, path) in paths.iter().enumerate() {
                    let (got, left) = (got.clone(), left.clone());
                    self.ask("dock_item", json!({ "path": path }), move |me, r| {
                        if let Ok(item) = r {
                            got.borrow_mut()[i] = Some(item);
                        }
                        left.set(left.get() - 1);
                        if left.get() > 0 {
                            return;
                        }
                        let items: Vec<Value> = got.borrow_mut().drain(..).flatten().filter(|item| item["path"].as_str().is_some_and(|p| !p.is_empty())).collect();
                        if items.is_empty() {
                            return;
                        }
                        me.state.borrow_mut().dock_item = -1;
                        me.change(|v| {
                            if let Some(all) = v.pointer_mut("/dock/items").and_then(Value::as_array_mut) {
                                let at = at.min(all.len());
                                for (k, item) in items.into_iter().enumerate() {
                                    all.insert(at + k, item);
                                }
                            }
                        });
                    });
                }
            }
        }
    }

    /// Files over the window: the strip is lit, and their place is where they are over it.
    fn files_over(&self, x: f32, y: f32) {
        let Some((frame, kids)) = crate::dom::siblings() else {
            return;
        };
        let mut s = self.state.borrow_mut();
        if s.settings["dock"]["locked"].as_bool().unwrap_or(false) {
            return;
        }
        let n = s.settings["dock"]["items"].as_array().map_or(0, Vec::len);
        let more = 26.0;
        let inside = x > frame[0] - more && x < frame[0] + frame[2] + more && y > frame[1] - more && y < frame[1] + frame[3] + more;
        let to = if inside { settle_place(&kids, s.dock_files, n, x - frame[0], y - frame[1], frame) } else { n };
        if s.dock_files != Some(to) {
            s.dock_files = Some(to);
            self.dirty.set(true);
        }
    }

    /// The icon in the hand, under the pointer, as the page draws it; red words when it would go.
    pub(crate) fn dock_hand(&self, s: &State) -> Option<El> {
        let d = s.dock_drag.as_ref()?;
        let (x, y) = d.hand?;
        let item = &s.settings["dock"]["items"][d.from];
        let line = item["path"].as_str() == Some("-");
        Some(h("div").class("dock-hand").class_if("off", d.off).var("transform", format!("translate({x}px,{y}px)"))
            .child(if line { h("i") } else { picture(item) })
            .child(h("span").text(s.t("n.off"))))
    }

    fn remove_dock(&self, i: usize) {
        let mut gone = None;
        self.change(|v| {
            if let Some(items) = v.pointer_mut("/dock/items").and_then(Value::as_array_mut).filter(|a| i < a.len()) {
                gone = Some(items.remove(i));
            }
        });
        let mut s = self.state.borrow_mut();
        s.dock_gone = gone.map(|g| (i, g));
        s.dock_item = -1;
    }

    pub(crate) fn dock(&self, page: El, s: &State) -> El {
        let d = &s.settings["dock"];
        let items: Vec<Value> = d["items"].as_array().cloned().unwrap_or_default();
        let open = if s.dock_item >= 0 && (s.dock_item as usize) < items.len() { s.dock_item } else { -1 };
        let num = |k: &'static str, min: f64, max: f64, note: bool| {
            let name = format!("n.{k}");
            self.row(&s.t(&name), &if note { s.t(&format!("{name}.note")) } else { String::new() }, vec![self.number(min, max, d[k].as_f64().unwrap_or(min), move |v, n| set(v, &["dock", k], whole(n)))])
        };
        let flag = |k: &'static str| self.toggle(d[k].as_bool().unwrap_or(false), move |v, on| set(v, &["dock", k], Value::Bool(on)));
        let color = |k: &'static str| self.color(d[k].as_str().unwrap_or("#ffffff"), move |v, c| set(v, &["dock", k], Value::String(c.into())));
        let seg = |k: &'static str, options: Vec<(String, String)>| self.seg(options, d[k].as_str().unwrap_or(""), move |v, o| set(v, &["dock", k], Value::String(o.into())));
        let ghost = |text: String| h("button").class("ghost").text(text);

        // The icons, side by side; pressed, one opens its settings below.
        // In the order they are while one is in the hand; each keeps its key as it moves.
        let order: Vec<usize> = s.dock_drag.as_ref().filter(|d| d.order.len() == items.len()).map_or_else(|| (0..items.len()).collect(), |d| d.order.clone());
        // An icon's key goes with it, so that the focus does too: what it opens, and which of those.
        let names: Vec<String> = items.iter().enumerate().map(|(i, item)| format!("dock-{}-{}", items[..i].iter().filter(|o| o["path"] == item["path"]).count(), item["path"].as_str().unwrap_or(""))).collect();
        let sliding = s.dock_drag.is_some() || s.dock_files.is_some();
        let mut icons: Vec<El> = order.iter().filter_map(|&i| items.get(i).map(|item| (i, item))).map(|(i, item)| {
            let line = item["path"].as_str() == Some("-");
            let name = if line { s.t("n.line") } else { item["name"].as_str().unwrap_or("").to_string() };
            let (me, dragged, dropped, nudged) = (self.clone(), self.clone(), self.clone(), self.clone());
            let held = s.dock_drag.as_ref().filter(|d| d.from == i && d.hand.is_some());
            // The others slide to their new places as one is put among them.
            h("button").key(names[i].clone()).attr_if("data-slide", "", held.is_none() && sliding).class("dock-icon").class_if("line", line).class_if("on", i as i64 == open).class_if("held", held.is_some()).class_if("gone", held.is_some_and(|d| d.off))
                .attr("title", name.clone()).attr("aria-label", name).attr("aria-pressed", if i as i64 == open { "true" } else { "false" })
                .on_click(move || {
                    // The click that comes with letting go after a drag is none.
                    if std::mem::take(&mut me.state.borrow_mut().dock_dragged) {
                        return;
                    }
                    me.pick_dock(i as i64)
                })
                .on_drag(move |x, y, _, _| dragged.dock_drag_to(i, x, y))
                .on_drop(move |done| dropped.dock_drop(done))
                .on_key(move |code| nudged.nudge_dock(i, code, ctrl()))
                .child(if line { h("i") } else { picture(item) })
        }).collect();
        // The place files dragged from outside open among them.
        if let Some(at) = s.dock_files {
            icons.insert(at.min(icons.len()), h("div").key("dock-new").class("dock-icon").class("new"));
        }
        let files = self.clone();
        let strip = h("div").class("dock-strip").class_if("open", s.dock_files.is_some()).attr("dir", "ltr").children(icons).on_files(move |what| files.dock_files(what));

        let form = h("div").class("rows").children(match items.get(open.max(0) as usize).filter(|_| open >= 0) {
            None => {
                let back = s.dock_gone.as_ref().map(|(at, item)| {
                    let name = item["name"].as_str().filter(|n| !n.is_empty()).map_or_else(|| s.t("n.line"), String::from);
                    let (me, at, item) = (self.clone(), *at, item.clone());
                    ghost(format!("{} «{name}»", s.t("n.undo"))).on_click(move || {
                        me.state.borrow_mut().dock_gone = None;
                        me.change(|v| {
                            if let Some(items) = v.pointer_mut("/dock/items").and_then(Value::as_array_mut) {
                                let at = at.min(items.len());
                                items.insert(at, item.clone());
                            }
                        });
                    })
                });
                vec![h("div").class("dock-note").child(self.foot_note(s.t(if d["locked"].as_bool().unwrap_or(false) { "n.held" } else { "n.pick" }))).child_if(back)]
            }
            Some(item) => {
                let path = item["path"].as_str().unwrap_or("");
                let line = path == "-";
                let i = open as usize;
                // As panel-dock.js takes them: trimmed when left; a path left empty is kept as it was.
                let text = |k: &'static str, note: bool| {
                    let value = item[k].as_str().unwrap_or("");
                    let name = format!("n.{k}");
                    let (me, path) = (self.clone(), path.to_string());
                    let field = text_field(value, if k == "name" { auto_dir(value) } else { "ltr" }).attr("aria-label", s.t(&name)).attr_if("data-dir-auto", "", k == "name").on_commit(move |typed| {
                        let v = typed.trim().to_string();
                        if k == "path" && v.is_empty() {
                            me.dirty.set(true);
                            return;
                        }
                        me.change(|s| {
                            if let Some(item) = item_mut(s, i, &path) {
                                item[k] = Value::String(v);
                            }
                        });
                    });
                    self.row(&s.t(&name), &if note { s.t(&format!("{name}.note")) } else { String::new() }, vec![field])
                };
                let web = is_web(path);
                let mut rows = Vec::new();
                if !line {
                    rows.push(text("name", false));
                }
                if !line && path != BIN && path != PC {
                    rows.push(text("path", true));
                }
                if !line && !web {
                    rows.push(text("args", true));
                }
                if !line {
                    let own = item["icon"].as_str().is_some_and(|icon| !icon.is_empty()).then(|| {
                        let (me, path) = (self.clone(), path.to_string());
                        ghost(s.t("n.icon.own")).on_click(move || me.change(|v| {
                            if let Some(o) = item_mut(v, i, &path).and_then(Value::as_object_mut) {
                                o.remove("icon");
                            }
                        }))
                    });
                    let (me, path) = (self.clone(), path.to_string());
                    let change = ghost(s.t("n.icon.do")).on_click(move || {
                        let path = path.clone();
                        me.ask("dock_icon", Value::Null, move |me, r| match r {
                            Ok(Value::String(icon)) if !icon.is_empty() => me.change(|v| {
                                if let Some(item) = item_mut(v, i, &path) {
                                    item["icon"] = Value::String(icon);
                                }
                            }),
                            Err(e) => me.fail(&e),
                            _ => {}
                        });
                    });
                    rows.push(self.row(&s.t("n.icon"), "", own.into_iter().chain(Some(change)).collect()));
                }
                let me = self.clone();
                rows.push(self.row(&s.t("n.gone"), "", vec![h("button").class("ghost").class("danger").text(s.t("n.remove")).on_click(move || me.remove_dock(i))]));
                rows
            }
        });

        let add = |k: &str| ghost(format!("+ {}", s.t(&format!("n.add.{k}"))));
        let has = |p: &str| items.iter().any(|i| i["path"].as_str() == Some(p));
        let (m1, m2, m3, m4, m5, m6) = (self.clone(), self.clone(), self.clone(), self.clone(), self.clone(), self.clone());
        let (link, pc, bin) = (s.t("n.new.link"), s.t("n.add.pc"), s.t("n.add.bin"));
        let adds = h("div").class("adds")
            .child(add("file").on_click(move || m1.choose_dock(false)))
            .child(add("folder").on_click(move || m2.choose_dock(true)))
            .child(add("link").on_click(move || m3.put_dock(json!({ "name": link, "path": "https://" }))))
            .child(add("line").on_click(move || m4.put_dock(json!({ "name": "", "path": "-" }))))
            .child_if((!has(PC)).then(|| add("pc").on_click(move || m5.put_dock(json!({ "name": pc, "path": PC })))))
            .child_if((!has(BIN)).then(|| add("bin").on_click(move || m6.put_dock(json!({ "name": bin, "path": BIN })))));

        // The ready-made background these settings are, if they are one.
        let ready = GROUNDS.iter().find(|g| d["back"].as_str() == Some(g.1) && [("fill", g.2), ("blur", g.3), ("radius", g.4), ("pad", g.5), ("border", g.6)].iter().all(|(k, v)| d[*k].as_f64() == Some(*v as f64))).map_or("", |g| g.0);
        let grounds = GROUNDS.iter().map(|g| (g.0.to_string(), s.t(&format!("g.{}", g.0)))).collect();
        let ready = self.seg(grounds, ready, move |v, k| {
            if let Some(g) = GROUNDS.iter().find(|g| g.0 == k) {
                set(v, &["dock", "back"], Value::String(g.1.into()));
                for (key, n) in [("fill", g.2), ("blur", g.3), ("radius", g.4), ("pad", g.5), ("border", g.6)] {
                    set(v, &["dock", key], Value::from(n));
                }
            }
        });
        let fonts: Vec<(String, String)> = {
            let now = d["font"].as_str().unwrap_or("").to_string();
            let mut all = vec![now.clone()];
            for f in s.words.list("FONTS").iter().filter_map(|r| r.first().cloned()) {
                if !all.contains(&f) {
                    all.push(f);
                }
            }
            all.into_iter().map(|f| (f.clone(), f)).collect()
        };
        let turned = |k: &'static str, min: f64, max: f64| self.number(min, max, 100.0 - d[k].as_f64().unwrap_or(0.0), move |v, n| set(v, &["dock", k], whole(100.0 - n)));

        // On which screen: the main one, all, or another.
        let mut where_ = vec![("primary".to_string(), s.t("mo.primary")), ("all".to_string(), s.t("mo.all"))];
        for (n, sc) in s.screens.iter().enumerate().filter(|(_, sc)| !sc.primary) {
            where_.push((sc.name.clone(), format!("{} {}", s.t("screen"), n + 1)));
        }
        let places = d["places"].as_object().map_or(0, |p| p.len());
        // The edge it was dragged to, or the chosen one; none of them in the open.
        let edge = match d["places"].as_object().and_then(|p| p.keys().next()) {
            None => d["edge"].as_str().unwrap_or("").to_string(),
            Some(screen) => d["sides"][screen].as_str().unwrap_or("").to_string(),
        };
        let edges = ["bottom", "top", "right", "left"].iter().map(|e| (e.to_string(), s.t(&format!("n.{e}")))).collect();
        let away = |k: &'static str| {
            self.row(&s.t(&format!("n.{k}")), &s.t(&format!("n.{k}.note")), vec![self.number(0.0, 400.0, d[k].as_f64().unwrap_or(0.0), move |v, n| {
                set(v, &["dock", k], whole(n));
                // Only from an edge: what is in the open goes back to one.
                let free: Vec<String> = v["dock"]["places"].as_object().map(|p| p.keys().filter(|s| v["dock"]["sides"][s.as_str()].as_str().is_none_or(str::is_empty)).cloned().collect()).unwrap_or_default();
                for s in free {
                    if let Some(p) = v.pointer_mut("/dock/places").and_then(Value::as_object_mut) {
                        p.remove(&s);
                    }
                    if let Some(p) = v.pointer_mut("/dock/sides").and_then(Value::as_object_mut) {
                        p.remove(&s);
                    }
                }
            })])
        };
        let (m_reset, m_do) = (self.clone(), self.clone());
        let mut moves = Vec::new();
        if places > 0 {
            moves.push(ghost(s.t("n.move.reset")).on_click(move || m_reset.ask("dock_reset", Value::Null, |me, r| {
                if let Err(e) = r {
                    me.fail(&e);
                }
            })));
        }
        moves.push(ghost(s.t("n.move.do")).on_click(move || (m_do.act)("desk_arrange", json!({ "on": true }))));
        let hides = ["behind", "never", "max", "cover", "always"].iter().map(|k| (k.to_string(), s.t(&format!("n.{k}")))).collect();
        let lines = ["double", "line", "fade", "dots", "dot", "space"].iter().map(|k| (k.to_string(), s.t(&format!("l.{k}")))).collect();

        page.child(self.head(s, "dock", Some(&["dock"])))
            .child(self.master(s, "dock", "dock", "dock", &s.t("dock"), ""))
            .child(self.group(s, "n.items"))
            .child(self.rows(s, "dock", vec![strip, adds, form]))
            .child(self.group(s, "n.ground"))
            .child(self.rows(s, "dock", vec![
                self.row(&s.t("n.ready"), &s.t("n.ready.note"), vec![ready]),
                self.row(&s.t("n.back"), "", vec![color("back")]),
                self.row(&s.t("n.fill"), &s.t("n.fill.note"), vec![turned("fill", 0.0, 100.0)]),
                num("blur", 0.0, 100.0, true),
                num("radius", 0.0, 60.0, false),
                num("pad", 0.0, 30.0, false),
                self.row(&s.t("n.border"), &s.t("n.border.note"), vec![self.number(0.0, 100.0, d["border"].as_f64().unwrap_or(0.0), |v, n| set(v, &["dock", "border"], whole(n))), color("borderColor")]),
            ]))
            .child(self.group(s, "n.look"))
            .child(self.rows(s, "dock", vec![
                num("size", 16.0, 96.0, false),
                num("gap", 0.0, 60.0, false),
                num("grow", 100.0, 250.0, true),
                num("spread", 0.0, 4.0, true),
                self.row(&s.t("n.labels"), &s.t("n.labels.note"), vec![color("labelColor"), flag("labels")]),
                self.row(&s.t("n.font"), "", vec![self.select(fonts, d["font"].as_str().unwrap_or(""), |v, f| set(v, &["dock", "font"], Value::String(f.into())))]),
                num("fontSize", 9.0, 30.0, false),
                self.row(&s.t("n.dots"), &s.t("n.dots.note"), vec![color("dotColor"), flag("dots")]),
                self.row(&s.t("n.bounce"), "", vec![flag("bounce")]),
            ]))
            .child(self.group(s, "n.lines"))
            .child(self.rows(s, "dock", vec![
                self.row(&s.t("n.style"), "", vec![seg("lineStyle", lines)]),
                self.row(&s.t("n.lineColor"), "", vec![color("lineColor")]),
                self.row(&s.t("n.lineFill"), &s.t("n.lineFill.note"), vec![turned("lineFill", 0.0, 100.0)]),
                num("lineLength", 10.0, 130.0, true),
                num("lineWidth", 1.0, 10.0, false),
            ]))
            .child(self.group(s, "n.place"))
            .child(self.rows(s, "dock", vec![
                self.row(&s.t("n.monitor"), "", vec![seg("monitor", where_)]),
                self.row(&s.t("n.move"), &s.t("n.move.note"), vec![h("div").class("choices").children(moves)]),
                self.row(&s.t("n.edge"), &s.t("n.edge.note"), vec![self.seg(edges, &edge, |v, e| {
                    set(v, &["dock", "edge"], Value::String(e.into()));
                    set(v, &["dock", "places"], json!({}));
                    set(v, &["dock", "sides"], json!({}));
                })]),
                away("offset"),
                away("sideOffset"),
                self.row(&s.t("n.hide"), &s.t("n.hide.note"), vec![self.select(hides, d["hide"].as_str().unwrap_or(""), |v, k| set(v, &["dock", "hide"], Value::String(k.into())))]),
                self.row(&s.t("n.out"), &s.t("n.out.note"), vec![seg("off", vec![("remove".into(), s.t("n.remove.it")), ("shortcut".into(), s.t("n.shortcut"))])]),
                self.row(&s.t("n.locked"), &s.t("n.locked.note"), vec![flag("locked")]),
            ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_open_icon_stays_open_when_icons_move() {
        assert_eq!(after_move(-1, 0, 2), -1);
        assert_eq!(after_move(0, 0, 2), 2);
        assert_eq!(after_move(1, 0, 2), 0);
        assert_eq!(after_move(1, 2, 0), 2);
        assert_eq!(after_move(3, 0, 2), 3);
    }

    #[test]
    fn an_item_is_found_where_it_went() {
        let mut v = json!({"dock": {"items": [null, {"path": "b"}, {"path": "a"}]}});
        assert_eq!(item_mut(&mut v, 0, "a").map(|i| i["path"].clone()), Some(json!("a")));
        assert!(item_mut(&mut v, 9, "gone").is_none());
        assert!(item_mut(&mut json!({"dock": 3}), 0, "a").is_none());
    }

    #[test]
    fn addresses_are_told_from_files() {
        assert!(is_web("https://a.b") && is_web("shell:AppsFolder"));
        assert!(!is_web("C:/a.exe") && !is_web("a://b") && !is_web("ع://b"));
    }

    #[test]
    fn keys_move_and_remove_icons() {
        let p = Panel::new(json!({"dock": {"items": [{"path": "a"}, {"path": "b"}]}}), String::new());
        let first = || p.state.borrow().settings["dock"]["items"][0]["path"].clone();
        assert!(!p.nudge_dock(0, 0x25, true) && !p.nudge_dock(1, 0x27, true) && !p.nudge_dock(0, 0x27, false));
        assert!(p.nudge_dock(0, 0x27, true));
        assert_eq!(first(), "b");
        assert!(p.nudge_dock(0, 0x2E, false));
        assert_eq!(first(), "a");
        p.state.borrow_mut().settings["dock"]["locked"] = json!(true);
        assert!(!p.nudge_dock(0, 0x2E, false));
    }
}
