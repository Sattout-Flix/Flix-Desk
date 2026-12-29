//! The pages of the window after the first, as the `build` of app.js makes
//! them, each from the settings as they are now.
use crate::controls::{editor, label, whole};
use crate::dom::{h, El};
use crate::panel::{set, Panel, State};
use serde_json::{json, Value};

/// The account or the power button dragged in the small picture of the Start menu: which,
/// where it was taken, and where it was moved to then.
#[derive(Clone, Copy, Debug)]
pub struct MenuDrag {
    name: &'static str,
    from: (f32, f32),
    was: (f64, f64),
}

/// How far the two may go, right and left, up and down.
const NEAR: [(f64, f64); 2] = [(-1600.0, 1600.0), (-60.0, 1300.0)];

impl Panel {
    /// The taskbar: its size, its glass, where things are on it, its colors, the sound keys.
    pub(crate) fn taskbar(&self, page: El, s: &State) -> El {
        let g = &s.settings["glass"];
        let tint = g["tint"].as_str().unwrap_or("#00000000").to_string();
        let alpha = (i64::from_str_radix(tint.get(7..9).unwrap_or("0"), 16).unwrap_or(0) as f64 / 2.55).round();
        let mode = g["mode"].as_str().unwrap_or("normal").to_string();
        let trouble = matches!(s.states.get("logo").map(String::as_str), Some("failed" | "conflict" | "paused"));
        // A place on the bar, with only trouble told under it.
        let place = |k: &'static str, name: &str| {
            let on = s.settings["logo"][k].as_bool().unwrap_or(false);
            let bad = on && trouble;
            let state = h("span").class("state").class(s.states.get("logo").map(String::as_str).unwrap_or("")).hidden_if(!bad).attr("data-logo", k).text(if bad { s.t(&format!("st.{}", s.states["logo"])) } else { String::new() });
            let name_t = s.t(name);
            h("div").class("row").child(label(&name_t, &s.t(&format!("{name}.note"))).child(state)).child(self.toggle(on, move |v, on| set(v, &["logo", k], Value::Bool(on))))
        };
        // A color, or none: then it is as Windows has it.
        let logo = |k: &'static str, own: &'static str| {
            let cap = format!("logo{}{}", k[..1].to_uppercase(), &k[1..]);
            let now = s.settings["logo"][k].as_str().unwrap_or("").to_string();
            let bad = !now.is_empty() && trouble;
            let state = h("span").class("state").class(s.states.get("logo").map(String::as_str).unwrap_or("")).hidden_if(!bad).attr("data-logo", k).text(if bad { s.t(&format!("st.{}", s.states["logo"])) } else { String::new() });
            let me = self.clone();
            let back = h("button").class("ghost").text(s.t("logo.same")).hidden_if(now.is_empty()).on_click(move || me.change(|v| set(v, &["logo", k], Value::String(String::new()))));
            let swatch = self.color(if now.is_empty() { own } else { &now }, move |v, c| set(v, &["logo", k], Value::String(c.to_string())));
            h("div").class("row").child(label(&s.t(&cap), &s.t(&format!("{cap}.note"))).child(state)).child(back).child(swatch)
        };
        let more = |k: &str| s.words.get(&format!("{k}."), s.settings["lang"].as_str() == Some("en")).unwrap_or("").to_string();
        let flip = |k: &'static str| {
            let path = format!("v.{k}");
            let on = s.settings["volume"][k].as_bool().unwrap_or(false);
            self.row(&s.t(&path), &more(&path), vec![self.toggle(on, move |v, on| set(v, &["volume", k], Value::Bool(on)))])
        };
        page.child(self.head(s, "taskbar", Some(&["taskbar", "glass", "logo", "volume"])))
            .child(self.master(s, "size", "taskbar", "taskbar", &s.t("size"), &s.t("size.note")))
            .child(self.rows(s, "taskbar", vec![self.number_row(s, "taskbar", "height", 24.0, 96.0), self.number_row(s, "taskbar", "icon", 12.0, 64.0), self.number_row(s, "taskbar", "button", 24.0, 120.0)]))
            .child(self.master(s, "glass", "glass", "taskbar", &s.t("glass"), &s.t("glass.note")))
            .child(self.rows(s, "glass", vec![
                self.row(&s.t("mode"), &s.t("mode.note"), vec![self.seg(["clear", "acrylic", "normal"].iter().map(|m| (m.to_string(), s.t(&format!("m.{m}")))).collect(), &mode, |v, m| set(v, &["glass", "mode"], Value::String(m.into())))]),
                self.row(&s.t("tint"), &s.t("tint.note"), vec![
                    self.number(0.0, 100.0, alpha, |v, a| {
                        let color = v["glass"]["tint"].as_str().and_then(|t| t.get(..7)).unwrap_or("#000000").to_string();
                        set(v, &["glass", "tint"], Value::String(format!("{color}{:02x}", (a * 2.55).round() as u8)));
                    }),
                    self.color(tint.get(..7).unwrap_or("#000000"), |v, c| {
                        let fill = v["glass"]["tint"].as_str().and_then(|t| t.get(7..)).unwrap_or("").to_string();
                        set(v, &["glass", "tint"], Value::String(format!("{c}{fill}")));
                    }),
                ]),
                self.row(&s.t("line"), &s.t("line.note"), vec![self.flag(s, "glass.line")]),
                self.row(&s.t("taskView"), &s.t("taskView.note"), vec![self.flag(s, "glass.taskViewNormal")]),
            ]))
            .child(self.group(s, "place"))
            .child(self.rows(s, "", vec![place("center", "middle"), place("tidy", "tidy"), place("icons", "corner")]))
            .child(self.group(s, "logo"))
            .child(self.rows(s, "", vec![logo("start", "#4cc2ff"), logo("search", "#0078d4")]))
            .child(self.master(s, "volume", "volume", "volume", &s.t("volume"), &s.t("volume.note")))
            .child(self.rows(s, "volume", vec![
                self.row(&s.t("v.step"), "", vec![self.number(1.0, 25.0, s.num("volume", "step", 1.0), |v, n| set(v, &["volume", "step"], whole(n)))]),
                flip("ctrl"),
                flip("ctrlMute"),
                flip("middleMute"),
            ]))
            .child(self.group(s, "small"))
            .child(self.foot_note(s.t("small.note")))
            .child(self.rows(s, "taskbar", vec![self.number_row(s, "taskbar", "iconSmall", 12.0, 48.0), self.number_row(s, "taskbar", "buttonSmall", 20.0, 96.0)]))
    }

    /// A look of Windows the mods give (Start, notifications, the Settings app): a ready
    /// look to choose, the user's own changes, and those changes one by one.
    pub(crate) fn style_page(&self, page: El, s: &State, id: &'static str, ico: &'static str) -> El {
        let st = &s.settings[id];
        let own = s.defaults[id]["rules"].as_array().is_some_and(|r| !r.is_empty());
        let mut themes = vec![(String::new(), s.t("theme.none"))];
        themes.extend(themes_of(id).iter().map(|(v, t)| (v.to_string(), t.to_string())));
        let me = self.clone();
        let theme = self.select(themes, st["theme"].as_str().unwrap_or(""), move |v, now| {
            let was = v[id]["theme"].as_str().unwrap_or("").to_string();
            set(v, &[id, "theme"], Value::String(now.into()));
            // A ready look and the user's own changes do not go together: one gives way.
            if own && was.is_empty() != now.is_empty() && v[id]["useRules"].as_bool() == Some(!now.is_empty()) {
                set(v, &[id, "useRules"], Value::Bool(now.is_empty()));
                me.toast(if now.is_empty() { "theme.back" } else { "theme.swap" }, false);
            }
        });
        let mut kids = Vec::new();
        if id == "notify" {
            kids.push(self.row(&s.t("radius"), &s.t("radius.note"), vec![self.number(0.0, 48.0, radius(&s.settings), |v, n| set_radius(v, n))]));
        }
        kids.push(self.row(&s.t("theme"), &s.t("theme.note"), vec![theme]));
        if id == "start" {
            let layouts = LAYOUTS.iter().map(|l| (l.to_string(), s.t(&format!("l.{l}")))).collect();
            kids.push(self.row(&s.t("layout"), &s.t("layout.note"), vec![self.select(layouts, st["layout"].as_str().unwrap_or(""), |v, l| set(v, &["start", "layout"], Value::String(l.into())))]));
        }
        let count = st["rules"].as_array().map_or(0, Vec::len).to_string();
        let rules: &'static str = match id {
            "start" => "start.useRules",
            "notify" => "notify.useRules",
            _ => "settingsApp.useRules",
        };
        kids.push(self.row(&s.t("rulesOn"), &s.tn("rulesOn.note", &[&count]), vec![self.flag(s, rules)]));
        kids.push(self.advanced(s, id));
        let reset: &'static [&'static str] = match id {
            "start" => &["start", "menu"],
            "notify" => &["notify"],
            _ => &["settingsApp"],
        };
        let mut page = page.child(self.head(s, id, Some(reset))).child(self.master(s, ico, id, id, &s.t(id), ""));
        if id == "start" {
            page = page.child(self.menu_parts(s)).child(self.group(s, "s.ready"));
        }
        page.child(self.rows(s, id, kids))
    }

    /// The Start menu of the user's choice: drawn small, and its settings under it, as menuParts.
    fn menu_parts(&self, s: &State) -> El {
        let m = &s.settings["menu"];
        let en = s.settings["lang"].as_str() == Some("en");
        let more = |k: &str| s.words.get(&format!("{k}."), en).unwrap_or("").to_string();
        let on = |k: &str| m[k].as_bool().unwrap_or(false);
        let flip = |k: &'static str, name: &str, turned: bool| {
            let name = format!("s.{name}");
            self.row(&s.t(&name), &more(&name), vec![self.toggle(on(k) != turned, move |v, now| set(v, &["menu", k], Value::Bool(now != turned)))])
        };
        let num = |k: &'static str, min: f64, max: f64| {
            let name = format!("s.{k}");
            self.row(&s.t(&name), &more(&name), vec![self.number(min, max, m[k].as_f64().unwrap_or(min), move |v, n| set(v, &["menu", k], whole(n)))])
        };
        let at = |k: &'static str| {
            let places = ["", "left", "middle", "right"].iter().map(|p| (p.to_string(), s.t(&format!("s.at.{p}")))).collect();
            self.row(&s.t(&format!("s.{k}")), "", vec![self.seg(places, m[k].as_str().unwrap_or(""), move |v, p| set(v, &["menu", k], Value::String(p.into())))])
        };
        // Settings under a switch: panel-start.js quiets them while it is off, but live()
        // in app.js wakes every row of no part after each change, so they never look so.
        let part = |_k: &str, kids: Vec<El>| self.rows(s, "", kids);
        // The account and the power button, moved by the pixel: with buttons too, as
        // nothing can be typed while the menu is held open.
        let fine = |k: &'static str| {
            let (min, max) = NEAR[k.ends_with('Y') as usize];
            let now = m[k].as_f64().unwrap_or(0.0);
            let step = |by: f64| {
                let me = self.clone();
                h("button").class("ghost").class("step").text(if by < 0.0 { "−" } else { "+" }).attr("aria-label", s.t(if by < 0.0 { "s.less" } else { "s.more" }))
                    .on_click(move || me.change(|v| {
                        let next = whole((v["menu"][k].as_f64().unwrap_or(0.0) + by).clamp(min, max));
                        set(v, &["menu", k], next);
                    }))
            };
            self.row(&s.t(&format!("s.{k}")), "", vec![h("div").class("steps").child(step(-1.0)).child(self.number(min, max, now, move |v, n| set(v, &["menu", k], whole(n)))).child(step(1.0))])
        };
        let me = self.clone();
        let mut places = vec![self.row(&s.t("s.moved"), &s.t("s.moved."), vec![h("button").class("ghost").text(s.t("s.moved.do")).on_click(move || me.change(|v| {
            for k in ["accountX", "accountY", "powerX", "powerY"] {
                set(v, &["menu", k], Value::from(0));
            }
        }))])];
        places.extend(["accountX", "accountY", "powerX", "powerY"].map(fine));
        let sides = [("", "s.side.as"), ("left", "s.side.left"), ("right", "s.side.right")].iter().map(|(v, k)| (v.to_string(), s.t(k))).collect();
        let hides = [("hideSearch", "search"), ("hidePinned", "pinned"), ("hideRecommended", "recommended"), ("hideNames", "names"), ("hideAccount", "account"), ("hidePower", "power"), ("hidePhone", "phone")]
            .map(|(k, name)| flip(k, name, true));
        h("div").class("stack").class_if("off", !s.on("start")).attr("data-rows", "start")
            .child(self.mini_menu(m))
            .child(self.rows(s, "", vec![self.row(&s.t("s.hold"), &more("s.hold"), vec![{
                let me = self.clone();
                h("label").class("switch").child(h("input").attr("type", "checkbox").id("hold").checked(s.held).on_change(move |on| {
                    me.hold(on);
                    me.ask("hold_start", json!({ "on": on }), |me, r| {
                        if let Err(e) = r {
                            me.fail(&e);
                        }
                    });
                })).child(h("i"))
            }])]))
            .child(self.group(s, "s.back"))
            .child(self.rows(s, "", vec![flip("ownBack", "ownBack", false)]))
            .child(part("ownBack", vec![
                self.row(&s.t("s.color"), "", vec![self.color(m["color"].as_str().unwrap_or("#000000"), |v, c| set(v, &["menu", "color"], Value::String(c.into())))]),
                num("fill", 0.0, 100.0), num("blur", 0.0, 100.0),
            ]))
            .child(self.group(s, "s.edge"))
            .child(self.rows(s, "", vec![flip("ownEdge", "ownEdge", false)]))
            .child(part("ownEdge", vec![
                num("radius", 0.0, 60.0), num("border", 0.0, 6.0),
                self.row(&s.t("s.borderColor"), &more("s.borderColor"), vec![
                    self.number(0.0, 100.0, m["borderFill"].as_f64().unwrap_or(0.0), |v, n| set(v, &["menu", "borderFill"], whole(n))),
                    self.color(m["borderColor"].as_str().unwrap_or("#ffffff"), |v, c| set(v, &["menu", "borderColor"], Value::String(c.into()))),
                ]),
            ]))
            .child(self.group(s, "s.size"))
            .child(self.rows(s, "", vec![flip("ownSize", "ownSize", false)]))
            .child(part("ownSize", vec![num("width", 400.0, 1600.0), num("height", 360.0, 1300.0)]))
            .child(self.group(s, "s.place"))
            .child(self.rows(s, "", vec![
                flip("middle", "middle", false),
                self.row(&s.t("s.side"), &s.t("s.side."), vec![self.seg(sides, m["side"].as_str().unwrap_or(""), |v, side| set(v, &["menu", "side"], Value::String(side.into())))]),
                at("accountPlace"), at("powerPlace"), num("footEdge", 0.0, 200.0),
            ]))
            .child(h("div").class("rows").children(places))
            .child(self.group(s, "s.hide"))
            .child(h("div").class("rows").class("two").children(hides))
            .child(self.foot_note(s.t("s.foot")))
    }

    /// The program itself: its version and updates, its words, colors and size, what is done with it.
    pub(crate) fn program(&self, page: El, s: &State) -> El {
        let act = |k: &str, controls: Vec<El>| self.row(&s.t(k), &s.t(&format!("{k}.note")), controls);
        let btn = |k: &str, cls: &str| {
            let b = h("button").class("ghost").text(s.t(k));
            if cls.is_empty() { b } else { b.class(cls) }
        };
        let all = &s.settings;
        let text = &all["text"];
        let font_now = text["font"].as_str().unwrap_or("").to_string();
        let mut fonts = vec![(String::new(), s.t("text.own"))];
        let mut seen: Vec<String> = Vec::new();
        for f in std::iter::once(font_now.clone()).chain(s.words.list("FONTS").iter().filter_map(|r| r.first().cloned())) {
            if !f.is_empty() && !seen.contains(&f) {
                seen.push(f.clone());
                fonts.push((f.clone(), f));
            }
        }
        let weight_now = text["weight"].as_i64().unwrap_or(0);
        let mut weights: Vec<i64> = vec![0, 300, 400, 600];
        if !weights.contains(&weight_now) {
            weights.push(weight_now);
        }
        let weights = weights.into_iter().map(|w| (w.to_string(), if [0, 300, 400, 600].contains(&w) { s.t(&format!("w.{w}")) } else { w.to_string() })).collect();
        let size = all["windowSize"].as_i64().unwrap_or(100);
        // What the version's row says: this version, or the one that did not start; while it looks, and after.
        let mine = if s.up.mine.is_empty() { s.version.clone() } else { s.up.mine.clone() };
        let note = s.up.note.clone().unwrap_or_else(|| if s.up.back.is_empty() { format!("\u{200e}{mine}") } else { s.tn("check.back", &[&s.up.back]) });
        let me = self.clone();
        let updates = [
            h("div").class("row").child(h("div").class("label").child(h("b").text(s.t("check"))).child(h("span").text(note))).child(btn("check.do", "").attr_if("disabled", "", s.up.checking).on_click(move || {
                if !me.state.borrow().up.checking {
                    me.check_update();
                }
            })),
            self.row(&s.t("updates"), &s.t("updates.note"), vec![self.toggle(all["updates"].as_bool().unwrap_or(false), |v, on| set(v, &["updates"], Value::Bool(on)))]),
        ];
        let mut rows: Vec<El> = updates.into_iter().collect();
        rows.extend([
            act("lang", vec![self.seg(vec![("ar".into(), "عربي".into()), ("en".into(), "English".into())], all["lang"].as_str().unwrap_or("ar"), |v, l| set(v, &["lang"], Value::String(l.into())))]),
            act("accent", vec![h("div").class("tones").children(self.tones(s))]),
            act("bright", vec![self.seg(vec![("dark".into(), s.t("bright.dark")), ("light".into(), s.t("bright.light"))], all["theme"].as_str().unwrap_or("dark"), |v, t| set(v, &["theme"], Value::String(t.into())))]),
            act("text", vec![
                self.select(fonts, &font_now, |v, f| set(v, &["text", "font"], Value::String(f.into()))),
                self.select(weights, &weight_now.to_string(), |v, w| set(v, &["text", "weight"], Value::from(w.parse::<i64>().unwrap_or(0)))),
            ]),
            act("win", vec![
                h("output").id("win-size").text(format!("{size}%")),
                self.seg(vec![("100".into(), s.t("win.s")), ("110".into(), s.t("win.m")), ("125".into(), s.t("win.l"))], &size.to_string(), |v, n| set(v, &["windowSize"], Value::from(n.parse::<i64>().unwrap_or(100)))),
            ]),
            // Whether it starts with Windows is the program's to tell and set, not the settings'.
            act("autostart", vec![{
                let me = self.clone();
                h("label").class("switch").child(h("input").attr("type", "checkbox").checked(s.autostart).on_change(move |on| {
                    let was = std::mem::replace(&mut me.state.borrow_mut().autostart, on);
                    me.dirty.set(true);
                    me.ask("set_autostart", json!({ "on": on }), move |me, r| {
                        match r {
                            Ok(v) => me.state.borrow_mut().autostart = v.as_bool().unwrap_or(was),
                            Err(e) => {
                                me.state.borrow_mut().autostart = was;
                                me.fail(&e);
                            }
                        }
                        me.dirty.set(true);
                    });
                })).child(h("i"))
            }]),
            act("look.file", vec![self.asking(btn("look.save", ""), "look_save", |me| me.toast("look.saved", false)), self.asking(btn("look.open", ""), "look_open", |me| me.reload(|me| me.toast("look.opened", false)))]),
            act("backup", vec![self.asking(btn("backup.save", ""), "export", |me| me.toast("backup.saved", false)), self.asking(btn("backup.load", ""), "import", |me| me.reload(|me| me.toast("backup.loaded", false)))]),
            act("all", vec![self.sure(s, "reset", "danger", |me| {
                let d = me.state.borrow().defaults.clone();
                me.change(|v| {
                    // All as it came, but the language, the updates, what was seen and the desktop's city.
                    let keep = [("lang", v["lang"].clone()), ("updates", v["updates"].clone()), ("seen", v["seen"].clone()), ("visited", v["visited"].clone())];
                    let place = v["desk"]["place"].clone();
                    *v = d;
                    for (k, was) in keep.into_iter().filter(|(_, was)| !was.is_null()) {
                        set(v, &[k], was);
                    }
                    if !place.is_null() {
                        set(v, &["desk", "place"], place);
                    }
                });
                me.toast("reset.done", false);
            })]),
            act("quit", vec![{
                let me = self.clone();
                btn("quit.do", "").on_click(move || (me.act)("stop", Value::Null))
            }]),
        ]);
        if s.installed {
            let me = self.clone();
            rows.push(act("remove", vec![btn("remove.do", "danger").on_click(move || me.ask("uninstall", Value::Null, |me, r| {
                if let Err(e) = r {
                    me.fail(&e);
                }
            }))]));
        }
        page.child(self.head(s, "program", None)).child(self.rows(s, "", rows))
    }

    /// Who made the program, where its project is, and what it is built on.
    pub(crate) fn about(&self, page: El, s: &State) -> El {
        // Each opens its page of the project, as project_page does.
        let link = |name: &str, cls: &str| {
            let what = match name {
                "about.flix" => "flix",
                "about.releases" => "releases",
                "about.write" => "issues",
                "about.all" => "credits",
                _ => "",
            };
            let (me, what) = (self.clone(), what.to_string());
            let news = name == "about.news";
            h("button").class(cls).text(s.t(name)).on_click(move || {
                if news {
                    me.news(true);
                } else if !what.is_empty() {
                    (me.act)("project_page", json!({ "what": what }));
                }
            })
        };
        let open = |what: &'static str| {
            let me = self.clone();
            h("button").class("ghost").text(s.t("about.open")).on_click(move || (me.act)("project_page", json!({ "what": what })))
        };
        let line = |ico: &str, name: &str, more: Vec<El>| {
            let note = if name == "about.version" { format!("\u{200e}{}", s.version) } else { s.t(&format!("{name}.note")) };
            h("div").class("row").child(h("div").class("mod-badge").html(&crate::panel::icon(ico))).child(label(&s.t(name), &note)).children(more)
        };
        let en = s.settings["lang"].as_str() == Some("en");
        let thanks = s.words.list("THANKS").iter().map(|r| {
            let get = |i: usize| r.get(i).cloned().unwrap_or_default();
            h("div").child(h("b").attr("dir", "ltr").text(get(0))).child(h("span").text(get(if en { 2 } else { 1 })))
        });
        page.child(self.head(s, "about", None))
            .child(h("div").class("maker")
                .child(h("img").attr("src", "flix.png").attr("alt", "Flix").attr("draggable", "false"))
                .child(h("div").class("maker-text").child(h("small").text(s.t("about.by"))).child(h("div").class("maker-name").attr("dir", "ltr").text("FLIX")).child(h("p").text(s.t("about.text"))))
                .child(link("about.flix", "go")))
            .child(h("div").class("rows")
                .child(line("tag", "about.version", vec![link("about.news", "ghost"), link("about.releases", "ghost")]))
                .child(line("web", "about.site", vec![open(if en { "site-en" } else { "site" })]))
                .child(line("code", "about.project", vec![open("project")]))
                .child(line("talk", "about.issues", vec![link("about.write", "ghost")]))
                .child(line("paper", "about.license", vec![open("license")])))
            .child(self.group(s, "about.thanks"))
            .child(h("div").class("thanks").children(thanks))
            .child(h("div").child(link("about.all", "ghost")))
    }

    /// File windows: their background, as Windows draws it or as the glass look does.
    pub(crate) fn explorer(&self, page: El, s: &State) -> El {
        let e = &s.settings["explorer"];
        let effect = e["effect"].as_i64().unwrap_or(1);
        let me = self.clone();
        let effects = [1, GLASSY, 3, 2].iter().map(|n| (n.to_string(), s.t(&format!("e.{n}")))).collect();
        let mut rows = vec![self.row(&s.t("effect"), "", vec![self.seg(effects, &effect.to_string(), move |v, now| {
            let now: i64 = now.parse().unwrap_or(1);
            let other = (v["explorer"]["effect"].as_i64() == Some(GLASSY)) != (now == GLASSY);
            set(v, &["explorer", "effect"], Value::from(now));
            if other && now == GLASSY {
                me.toast("f.swap", false);
            }
        })])];
        if effect == GLASSY {
            rows.extend(self.folder_parts(s));
        } else {
            // A color with how much it covers, kept as four numbers.
            let paint = |k: &'static str| {
                let c = &e[k];
                let part = |p: &str| c[p].as_i64().unwrap_or(0).clamp(0, 255);
                let hex = format!("#{:02x}{:02x}{:02x}", part("r"), part("g"), part("b"));
                self.row(&s.t(k), &s.t("color.note"), vec![
                    self.number(0.0, 100.0, (part("a") as f64 / 2.55).round(), move |v, n| set(v, &["explorer", k, "a"], Value::from((n * 2.55).round() as i64))),
                    self.color(&hex, move |v, c| {
                        for (i, p) in ["r", "g", "b"].iter().enumerate() {
                            set(v, &["explorer", k, *p], Value::from(i64::from_str_radix(c.get(1 + i * 2..3 + i * 2).unwrap_or("0"), 16).unwrap_or(0)));
                        }
                    }),
                ])
            };
            rows.push(paint("dark"));
            rows.push(paint("light"));
            for k in ["clearAddress", "clearBarBg", "clearWinUIBg", "showLine"] {
                rows.push(self.row(&s.t(k), "", vec![self.toggle(e[k].as_bool().unwrap_or(false), move |v, on| set(v, &["explorer", k], Value::Bool(on)))]));
            }
        }
        let me = self.clone();
        let mut page = page.child(self.head(s, "explorer", Some(&["explorer"])))
            .child(self.master(s, "explorer", "explorer", "explorer", &s.t("explorer"), ""))
            .child(self.rows(s, "explorer", rows));
        if effect != GLASSY {
            page = page.child(self.foot_note(s.t("explorer.foot")));
        }
        // It works while this part is off too: that is when it is needed.
        page.child(self.rows(s, "", vec![self.row(&s.t("restart"), &s.t("restart.note"), vec![h("button").class("ghost").text(s.t("restart.do")).on_click(move || {
            (me.act)("restart_explorer", Value::Null);
            me.toast("restart.done", false);
        })])]))
    }

    /// The glass look of file windows: drawn small, and its settings under it.
    fn folder_parts(&self, s: &State) -> Vec<El> {
        let g = &s.settings["explorer"]["glass"];
        let en = s.settings["lang"].as_str() == Some("en");
        let more = |k: &str| s.words.get(&format!("{k}."), en).unwrap_or("").to_string();
        let flip = |k: &'static str| {
            let name = format!("f.{k}");
            self.row(&s.t(&name), &more(&name), vec![self.toggle(g[k].as_bool().unwrap_or(false), move |v, on| set(v, &["explorer", "glass", k], Value::Bool(on)))])
        };
        let num = |k: &'static str, min: f64, max: f64| self.row(&s.t(&format!("f.{k}")), "", vec![self.number(min, max, g[k].as_f64().unwrap_or(min), move |v, n| set(v, &["explorer", "glass", k], whole(n)))]);
        let paint = |k: &'static str, fill: &'static str| {
            let name = format!("f.{k}");
            self.row(&s.t(&name), &more(&name), vec![
                self.number(0.0, 100.0, g[fill].as_f64().unwrap_or(0.0), move |v, n| set(v, &["explorer", "glass", fill], whole(n))),
                self.color(g[k].as_str().unwrap_or("#000000"), move |v, c| set(v, &["explorer", "glass", k], Value::String(c.into()))),
            ])
        };
        let backs = ["acrylic", "acrylicblur", "mica"].iter().map(|b| (b.to_string(), s.t(&format!("f.back.{b}")))).collect();
        vec![
            folder(g),
            self.row(&s.t("f.back"), "", vec![self.seg(backs, g["back"].as_str().unwrap_or("acrylic"), |v, b| set(v, &["explorer", "glass", "back"], Value::String(b.into())))]),
            paint("color", "fill"), num("blur", 0.0, 60.0), num("radius", 0.0, 24.0), num("border", 0.0, 4.0), paint("borderColor", "borderFill"),
            self.group(s, "f.show"),
            h("div").class("rows").class("two").child(flip("commands")).child(flip("search")).child(flip("labels")).child(flip("icons")),
        ]
    }

    /// The batteries of the wireless devices, on the taskbar: which, how they look, where, when told.
    pub(crate) fn battery(&self, page: El, s: &State) -> El {
        let b = &s.settings["battery"];
        let en = s.settings["lang"].as_str() == Some("en");
        let flip = |k: &'static str| self.row(&s.t(k), "", vec![self.toggle(b[k].as_bool().unwrap_or(false), move |v, on| set(v, &["battery", k], Value::Bool(on)))]);
        let num = |k: &'static str, min: f64, max: f64, note: &str| self.row(&s.t(k), note, vec![self.number(min, max, b[k].as_f64().unwrap_or(min), move |v, n| set(v, &["battery", k], whole(n)))]);
        let main = b["color"].as_str().unwrap_or("#ffffff").to_string();
        let tone = |k: &'static str| self.row(&s.t(k), "", vec![self.color(b[k].as_str().unwrap_or(""), move |v, c| set(v, &["battery", k], Value::String(c.into())))]);
        // A device's own color, or none: then it follows the main one.
        let own = |k: &'static str| {
            let now = b[k].as_str().unwrap_or("").to_string();
            let me = self.clone();
            let back = h("button").class("ghost").text(s.t("same")).hidden_if(now.is_empty()).on_click(move || me.change(|v| set(v, &["battery", k], Value::String(String::new()))));
            let swatch = self.color(if now.is_empty() { &main } else { &now }, move |v, c| set(v, &["battery", k], Value::String(c.into())));
            self.row(&s.t(k), "", vec![back, swatch])
        };
        let low_level = b["lowLevel"].as_i64().unwrap_or(20);
        let devices = if s.on("battery") { s.devices.as_slice() } else { &[] };
        let cell = |k: &str| {
            let key = format!("show{}{}", k[..1].to_uppercase(), &k[1..]);
            let mine: Vec<_> = devices.iter().filter(|d| d.kind == k).collect();
            let level = if mine.is_empty() {
                s.t(if k == "laptop" { "laptop.none" } else { "away" })
            } else {
                mine.iter().map(|d| format!("\u{200e}{}%\u{200e}{}", d.percent, if d.charging { format!(" · {}", s.t("charging")) } else { String::new() })).collect::<Vec<_>>().join(if en { ", " } else { "، " })
            };
            let model = mine.iter().map(|d| d.name.clone()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" · ");
            let percent = mine.first().map_or(0, |d| d.percent);
            h("div").class("cell").class_if("enabled", !mine.is_empty()).class_if("low", mine.iter().any(|d| d.percent <= low_level)).attr("data-device", k)
                .child(h("div").class("mod-badge").html(&crate::panel::icon(k)))
                .child(h("div").class("label").child(h("b").text(s.t(&format!("d.{k}")))).child(h("span").class("level").text(level)).child(h("small").class("model").attr("dir", "ltr").attr("title", &model).text(model)))
                .child(self.toggle(b[&key].as_bool().unwrap_or(false), move |v, on| set(v, &["battery", &key], Value::Bool(on))))
                .child(h("div").class("charge").child(h("i").var("width", format!("{percent}%"))))
        };
        let kinds: Vec<String> = s.words.list("DEVICES").iter().filter_map(|r| r.first().cloned()).collect();
        let monitors = b["monitors"].as_str().unwrap_or("primary").to_string();
        let selected: Vec<String> = b["selected"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect();
        let named = |sc: &crate::panel::Screen| if sc.primary { s.t("mo.primary") } else { format!("{} {}", s.t("screen"), s.screens.iter().position(|o| o.name == sc.name).map_or(0, |i| i + 1)) };
        let picks = s.screens.iter().map(|sc| {
            let name = sc.name.clone();
            self.row(&named(sc), &format!("\u{200e}{} × {}\u{200e}", sc.width, sc.height), vec![self.toggle(selected.contains(&sc.name), move |v, on| {
                let mut list: Vec<Value> = v["battery"]["selected"].as_array().cloned().unwrap_or_default();
                list.retain(|n| n.as_str() != Some(&name));
                if on {
                    list.push(Value::String(name.clone()));
                }
                set(v, &["battery", "selected"], Value::Array(list));
            })])
        });
        let pick = h("div").class("rows").hidden_if(monitors != "selected").children(picks);
        // Where they are, on one screen at a time.
        let shown: Vec<&crate::panel::Screen> = s.screens.iter().filter(|sc| monitors == "all" || if monitors == "selected" { selected.contains(&sc.name) } else { sc.primary }).collect();
        let on = shown.iter().find(|sc| sc.name == s.seat_of).or(shown.first()).copied().or(s.screens.first());
        let seat = |k: &str| on.and_then(|sc| b["seats"].get(&sc.name)).filter(|seat| seat.is_object()).map_or(b[k].clone(), |seat| seat[k].clone());
        let seat_name = on.map(|sc| sc.name.clone()).unwrap_or_default();
        let sit = move |v: &mut Value, k: &str, now: Value| {
            if seat_name.is_empty() {
                return;
            }
            if !v["battery"]["seats"].is_object() {
                set(v, &["battery", "seats"], json!({}));
            }
            let base = v["battery"]["seats"].get(&seat_name).filter(|seat| seat.is_object()).cloned().unwrap_or_else(|| serde_json::json!({ "anchor": v["battery"]["anchor"], "offsetX": v["battery"]["offsetX"], "offsetY": v["battery"]["offsetY"] }));
            let mut seat = base;
            seat[k] = now;
            set(v, &["battery", "seats", &seat_name], seat);
        };
        let sit2 = sit.clone();
        let sit3 = sit.clone();
        let mut place = Vec::new();
        if shown.len() > 1 {
            place.push(self.row(&s.t("seat"), &s.t("seat.note"), vec![h("div").class("seg").children(shown.iter().map(|sc| {
                let (me, name, now) = (self.clone(), sc.name.clone(), Some(sc.name.as_str()) == on.map(|o| o.name.as_str()));
                h("button").text(named(sc)).class_if("on", now).attr("aria-pressed", if now { "true" } else { "false" }).on_click(move || {
                    me.state.borrow_mut().seat_of = name.clone();
                    me.dirty.set(true);
                })
            }))]));
        }
        let anchor = seat("anchor").as_str().unwrap_or("center").to_string();
        place.push(self.row(&s.t("anchor"), "", vec![h("div").attr("dir", "ltr").child(self.seg(["left", "center", "tray"].iter().map(|a| (a.to_string(), s.t(&format!("a.{a}")))).collect(), &anchor, move |v, a| sit(v, "anchor", Value::String(a.into()))))]));
        place.push(self.row(&s.t("offsetX"), "", vec![self.number(-2500.0, 2500.0, seat("offsetX").as_f64().unwrap_or(0.0), move |v, n| sit2(v, "offsetX", whole(n)))]));
        place.push(self.row(&s.t("offsetY"), "", vec![self.number(-20.0, 20.0, seat("offsetY").as_f64().unwrap_or(0.0), move |v, n| sit3(v, "offsetY", whole(n)))]));
        let refresh = b["refreshSeconds"].as_i64().unwrap_or(60);
        let mut times = vec![15, 30, 60, 120, 300, 600];
        if !times.contains(&refresh) {
            times.push(refresh);
        }
        let times = times.into_iter().map(|t| (t.to_string(), if t < 60 { s.tn("sec", &[&t.to_string()]) } else { s.tn("min", &[&(t as f64 / 60.0).to_string()]) })).collect();
        let font_now = b["font"].as_str().unwrap_or("").to_string();
        let mut fonts: Vec<(String, String)> = Vec::new();
        for f in std::iter::once(font_now.clone()).chain(s.words.list("FONTS").iter().filter_map(|r| r.first().cloned())) {
            if !fonts.iter().any(|(v, _)| *v == f) {
                fonts.push((f.clone(), f));
            }
        }
        let icue_state = if s.on("battery") { s.states.get("icue").cloned().unwrap_or_default() } else { String::new() };
        let icue = h("div").class("row").id("icue").hidden_if(icue_state.is_empty())
            .child(h("div").class("label").child(h("b").text("iCUE")).child(h("span").text(if icue_state.is_empty() { String::new() } else { s.t(&format!("icue.{icue_state}")) })))
            .child(h("div").class("choices").hidden_if(icue_state != "missing")
                .child({
                    let me = self.clone();
                    h("button").class("ghost").text(s.t("icue.page")).on_click(move || (me.act)("icue_page", Value::Null))
                })
                .child({
                    // Corsair's program: the button waits while it is fetched.
                    let me = self.clone();
                    let busy = s.busy.contains("icue");
                    h("button").class("ghost").attr_if("disabled", "", busy).text(s.t(if busy { "icue.wait" } else { "icue.get" })).on_click(move || {
                        if !me.state.borrow_mut().busy.insert("icue".into()) {
                            return;
                        }
                        me.dirty.set(true);
                        me.ask("get_icue", Value::Null, |me, r| {
                            me.state.borrow_mut().busy.remove("icue");
                            match r {
                                Ok(_) => me.toast("icue.done", false),
                                Err(e) => me.fail(&e),
                            }
                            me.dirty.set(true);
                        });
                    })
                }));
        page.child(self.head(s, "battery", Some(&["battery"])))
            .child(self.master(s, "battery", "battery", "battery", &s.t("battery"), ""))
            .child(h("div").class("cells").children(kinds.iter().map(|k| cell(k))))
            .child(self.rows(s, "battery", vec![self.row(&s.t("hideWindows"), &s.t("hideWindows.note"), vec![self.toggle(b["hideWindows"].as_bool().unwrap_or(false), |v, on| set(v, &["battery", "hideWindows"], Value::Bool(on)))])]))
            .child(self.rows(s, "battery", vec![icue]).hidden_if(icue_state.is_empty()))
            .child(self.group(s, "g.look"))
            .child(self.rows(s, "battery", vec![
                self.row(&s.t("look"), &s.t("look.note"), vec![self.seg(["pill", "inside", "line"].iter().map(|k| (k.to_string(), s.t(&format!("lk.{k}")))).collect(), b["look"].as_str().unwrap_or("pill"), |v, l| set(v, &["battery", "look"], Value::String(l.into())))]),
                flip("icons"), flip("percent"), flip("bar"), flip("glow"),
                num("scale", 70.0, 170.0, &s.t("scale.note")), num("spacing", 4.0, 40.0, ""),
                tone("color"), own("laptopColor"), own("mouseColor"), own("keyboardColor"), own("headsetColor"), own("controllerColor"), own("otherColor"), tone("textColor"),
                self.row(&s.t("low"), &s.t("low.note"), vec![
                    self.number(0.0, 50.0, low_level as f64, |v, n| set(v, &["battery", "lowLevel"], whole(n))),
                    self.color(b["lowColor"].as_str().unwrap_or(""), |v, c| set(v, &["battery", "lowColor"], Value::String(c.into()))),
                ]),
                self.row(&s.t("font"), "", vec![self.select(fonts, &font_now, |v, f| set(v, &["battery", "font"], Value::String(f.into())))]),
            ]))
            .child(self.group(s, "g.place"))
            .child(self.rows(s, "battery", vec![
                self.row(&s.t("monitors"), "", vec![self.seg(["primary", "all", "selected"].iter().map(|m| (m.to_string(), s.t(&format!("mo.{m}")))).collect(), &monitors, |v, m| set(v, &["battery", "monitors"], Value::String(m.into())))]),
                pick,
                h("div").class("rows").children(place),
            ]))
            .child(self.group(s, "g.alerts"))
            .child(self.rows(s, "battery", vec![
                flip("alerts"),
                num("alertLevel", 5.0, 50.0, ""),
                self.row(&s.t("refresh"), "", vec![{
                    let me = self.clone();
                    h("button").class("ghost").text(s.t("refresh.now")).on_click(move || (me.act)("refresh_batteries", Value::Null))
                }, self.select(times, &refresh.to_string(), |v, t| set(v, &["battery", "refreshSeconds"], Value::from(t.parse::<i64>().unwrap_or(60))))]),
            ]))
    }

    /// Each element of the look changed by hand: shut, only its line.
    /// Opened: a card for each, what it changes and how; one more to add; the constants and
    /// variables the rules may use, as app.js builds them.
    fn advanced(&self, s: &State, id: &str) -> El {
        self.details(s, &format!("adv.{id}"), "rules", label(&s.t("adv"), &s.t("adv.note")), || {
            let id = id.to_string();
            let part = &s.settings[&id];
            let rules = part["rules"].as_array().cloned().unwrap_or_default();
            let last = rules.len().saturating_sub(1);
            let lines_of = |v: &Value| v.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("\n")).unwrap_or_default();
            let split = |text: &str| Value::Array(text.split('\n').filter(|x| !x.trim().is_empty()).map(|x| Value::String(x.to_string())).collect());
            let mut body = h("div").class("rules-body");
            for (k, rule) in rules.iter().enumerate() {
                let target = rule["target"].as_str().unwrap_or("");
                let (me, left, part) = (self.clone(), self.clone(), id.clone());
                let input = h("input").attr("spellcheck", "false").attr("placeholder", s.t("adv.target")).attr("aria-label", s.t("adv.target")).attr_if("autofocus", "", s.rule_new && k == last)
                    .child(editor(target, &s.t("adv.target")))
                    .on_commit(move |typed| me.change(|v| set_rule(v, &part, k, "target", Value::String(typed.trim().to_string()))))
                    .on_blur(move || left.state.borrow_mut().rule_new = false);
                let (me, part) = (self.clone(), id.clone());
                let gone = h("button").attr("title", s.t("adv.del")).attr("aria-label", s.t("adv.del")).text("✕").on_click(move || {
                    me.change(|v| {
                        if let Some(all) = rules_of(v, &part) {
                            if k < all.len() {
                                all.remove(k);
                            }
                        }
                    })
                });
                let (me, part) = (self.clone(), id.clone());
                let styles = lines_of(&rule["styles"]);
                let how = h("textarea").attr("rows", "1").attr("spellcheck", "false").attr("placeholder", s.t("adv.styles")).attr("aria-label", s.t("adv.styles"))
                    .child(editor(&styles, &s.t("adv.styles")))
                    .on_commit(move |typed| me.change(|v| set_rule(v, &part, k, "styles", split(typed))));
                body = body.child(h("div").class("rule").child(input).child(gone).child(how));
            }
            let (me, part) = (self.clone(), id.clone());
            body = body.child(h("button").class("ghost").text(s.t("adv.add")).on_click(move || {
                me.state.borrow_mut().rule_new = true;
                // Saved once something is written in it.
                me.edit(|v| {
                    if !v[&part]["rules"].is_array() {
                        set(v, &[&part, "rules"], Value::Array(Vec::new()));
                    }
                    if let Some(all) = rules_of(v, &part) {
                        all.push(serde_json::json!({ "target": "", "styles": [] }));
                    }
                });
            }));
            for k in ["constants", "variables"] {
                let (me, part) = (self.clone(), id.clone());
                body = body.child(h("b").class("group").text(s.t(k))).child(
                    h("textarea").class("lines").attr("rows", "1").attr("spellcheck", "false").attr("placeholder", s.t("lines.note")).attr("aria-label", s.t(k))
                        .child(editor(&lines_of(&s.settings[&id][k]), &s.t("lines.note")))
                        .on_commit(move |typed| me.change(|v| set(v, &[&part, k], split(typed)))),
                );
            }
            body
        })
    }
}

/// The ready looks of each, as THEMES of app.js: the name, and what is shown.
fn themes_of(id: &str) -> &'static [(&'static str, &'static str)] {
    match id {
        "start" => &[
            ("TranslucentStartMenu", "TranslucentStartMenu"), ("NoRecommendedSection", "NoRecommendedSection"), ("SideBySide", "SideBySide"), ("SideBySide2", "SideBySide2"),
            ("SideBySideMinimal", "SideBySideMinimal"), ("Down Aero", "Down Aero"), ("Windows10", "Windows10"), ("Windows10_variant_Minimal", "Windows10 (Minimal)"),
            ("Windows11_Metro10", "Windows11_Metro10"), ("Fluent2Inspired", "Fluent2Inspired"), ("RosePine", "RosePine"), ("Windows11_Metro10Minimal", "Windows11_Metro10Minimal"),
            ("Everblush", "Everblush"), ("SunValley", "SunValley"), ("21996", "SunValley (Legacy)"), ("UniMenu", "UniMenu"), ("LegacyFluent", "LegacyFluent"), ("OnlySearch", "OnlySearch"),
            ("OnlySearch_variant_Minimal", "OnlySearch (Minimal)"), ("WindowGlass", "WindowGlass"), ("Fluid", "Fluid"), ("Oversimplified&Accentuated", "Oversimplified&Accentuated"),
            ("LiquidGlass2", "LiquidGlass"), ("LiquidGlass", "LiquidGlass (Legacy)"), ("Windows10X", "Windows10X"), ("TintedGlass", "TintedGlass"), ("LayerMicaUI", "LayerMicaUI"),
            ("Borderless", "Borderless"), ("Command Center", "Command Center"), ("FullScreen", "FullScreen"), ("FrostyGlass", "FrostyGlass"),
        ],
        "notify" => &[
            ("TranslucentShell", "TranslucentShell"), ("Matter", "Matter"), ("Unified", "Unified"), ("10JumpLists", "10JumpLists"), ("WindowGlass", "WindowGlass"),
            ("WindowGlass_variant_alternative", "WindowGlass (Alternative)"), ("Oversimplified&Accentuated", "Oversimplified&Accentuated"), ("TintedGlass", "TintedGlass"),
            ("Fluid", "Fluid"), ("LiquidGlass", "LiquidGlass"), ("BetterControl11", "BetterControl11"), ("LayerMicaUI", "LayerMicaUI"), ("Borderless", "Borderless"), ("Densy", "Densy"),
            ("FrostyGlass", "FrostyGlass"), ("OS26 Tahoe Glass", "OS26 Tahoe Glass"),
        ],
        _ => &[
            ("Densy", "Densy"), ("ClassicSearchBar", "ClassicSearchBar"), ("StoreFrame11", "StoreFrame11"), ("Blue", "Blue"), ("Translucent_Settings11", "Translucent Settings11"),
            ("WindowGlass", "WindowGlass"), ("OLED_variant_ModrinthGreen", "OLED (Modrinth Green)"), ("OLED_variant_SystemAscent", "OLED (System Ascent)"),
        ],
    }
}

/// How Start is laid out, as LAYOUTS of app.js.
const LAYOUTS: [&str; 6] = ["", "default", "forceNewLayout", "newLayoutSideBySide", "disableNewLayoutKeepPhoneLink", "legacyClassicLayout"];

/// The rules of a part, if it has a list of them.
fn rules_of<'a>(v: &'a mut Value, part: &str) -> Option<&'a mut Vec<Value>> {
    v.get_mut(part)?.get_mut("rules")?.as_array_mut()
}

/// One rule's element or its lines, if the rule is still there.
fn set_rule(v: &mut Value, part: &str, k: usize, what: &str, now: Value) {
    if let Some(rule) = rules_of(v, part).and_then(|all| all.get_mut(k)).and_then(Value::as_object_mut) {
        rule.insert(what.into(), now);
    }
}

/// A line "CornerRadius=12" of the notifications' changes.
fn is_radius(line: &str) -> bool {
    line.trim().strip_prefix("CornerRadius").map(str::trim_start).and_then(|r| r.strip_prefix('=')).is_some_and(|n| !n.trim().is_empty() && n.trim().chars().all(|c| c.is_ascii_digit()))
}

/// How round the notifications' corners are: the first such line, or 8.
pub(crate) fn radius(settings: &Value) -> f64 {
    let lines = settings["notify"]["rules"].as_array().into_iter().flatten().flat_map(|r| r["styles"].as_array().into_iter().flatten()).filter_map(Value::as_str);
    lines.filter(|l| is_radius(l)).find_map(|l| l.split('=').nth(1)?.trim().parse().ok()).unwrap_or(8.0)
}

/// Every such line of every change made so.
fn set_radius(v: &mut Value, n: f64) {
    if let Some(rules) = rules_of(v, "notify") {
        for styles in rules.iter_mut().filter_map(|r| r.get_mut("styles")?.as_array_mut()) {
            for line in styles.iter_mut().filter(|l| l.as_str().is_some_and(is_radius)) {
                *line = Value::String(format!("CornerRadius={}", crate::controls::fmt(n)));
            }
        }
    }
}

/// The effect that is the glass look of the mods, not one of Windows.
const GLASSY: i64 = 5;

/// A color with how much of it covers, as "#rrggbbaa".
fn clear(color: &str, fill: f64) -> String {
    format!("{}{:02x}", color, (fill * 2.55).round().clamp(0.0, 255.0) as u8)
}

/// A folder window with the glass look, drawn small, as drawFolder does.
fn folder(g: &Value) -> El {
    let num = |k: &str| g[k].as_f64().unwrap_or(0.0);
    let color = g["color"].as_str().unwrap_or("#000000");
    let line = format!("{}px solid {}", num("border"), clear(g["borderColor"].as_str().unwrap_or("#000000"), num("borderFill")));
    let piece = |class: &str, r: f64, fill: f64| h("div").class(class).var("background", clear(color, fill.clamp(0.0, 100.0))).var("border-radius", format!("{r}px")).var("border", line.clone());
    let on = |k: &str| g[k].as_bool().unwrap_or(false);
    let tab = |n: usize| {
        let el = piece("fold-tab", (num("radius") - 2.0).clamp(0.0, 14.0), num("fill") - if n > 0 { 6.0 } else { 0.0 });
        let el = if on("icons") { el.child(h("i")) } else { el };
        el.child(h("b"))
    };
    let icons = (0..10).map(|_| {
        let el = h("span").child(h("i"));
        if on("labels") { el.child(h("b")) } else { el }
    });
    let mut top = h("div").class("fold-top").child(piece("fold-way", num("radius"), num("fill")));
    if on("search") {
        top = top.child(piece("fold-find", num("radius"), num("fill")));
    }
    let mut win = h("div").class("fold-win").class(g["back"].as_str().unwrap_or("acrylic"))
        .child(h("div").class("fold-tabs").child(tab(0)).child(tab(1)))
        .child(top);
    if on("commands") {
        win = win.child(h("div").class("fold-tools").children((0..6).map(|_| h("i"))));
    }
    win = win.child(h("div").class("fold-files").children(icons));
    h("div").class("mini").class("fold").attr("aria-hidden", "true").child(win)
}

impl Panel {
    /// The Start menu as it will be, drawn small: sizes at about a third, the rest as chosen.
    /// The account and the power button are dragged in it.
    fn mini_menu(&self, m: &Value) -> El {
        let on = |k: &str| m[k].as_bool().unwrap_or(false);
        let num = |k: &str| m[k].as_f64().unwrap_or(0.0);
        let text = |k: &str| m[k].as_str().unwrap_or("").to_string();
        let bits = |n: usize| (0..n).map(|_| h("i"));
        let side = text("side");
        let left = {
            let mut col = h("div").class("mini-col");
            if !on("hidePinned") {
                col = col.child(h("div").class("mini-pins").class_if("bare", on("hideNames")).children(bits(12)));
            }
            if !on("hideRecommended") {
                col = col.child(h("div").class("mini-more").children(bits(4)));
            }
            col
        };
        let all = h("div").class("mini-all").children(bits(if side.is_empty() { 3 } else { 6 }));
        // Side by side, the power button is the outer one.
        let mut foot: [Vec<El>; 3] = Default::default();
        let spot = |p: String, or: usize| match p.as_str() { "left" => 0, "middle" => 1, "right" => 2, _ => or };
        let (who, off) = (spot(text("accountPlace"), 0), spot(text("powerPlace"), 2));
        let (wide, tall) = if on("ownSize") { (num("width"), num("height")) } else { (640.0, 720.0) };
        let k = 0.36f64.min(250.0 / tall).min(560.0 / wide);
        // As JavaScript writes a number in a style: no "-0", no ".0".
        let js = |n: f64| if n == 0.0 { "0".to_string() } else { format!("{n}") };
        let moved = |el: El, name: &str| el.var("transform", format!("translate({}px, {}px)", js(num(&format!("{name}X")) * k), js(-num(&format!("{name}Y")) * k)));
        let held = |el: El, name: &'static str| {
            let (me, end) = (self.clone(), self.clone());
            el.on_drag(move |x, y, _, _| me.drag_menu(name, k, x, y)).on_drop(move |_| {
                end.state.borrow_mut().menu_drag = None;
            })
        };
        if !on("hideAccount") {
            foot[who].push(held(moved(h("i").class("who"), "account"), "account"));
        }
        if !on("hidePower") {
            let power = held(moved(h("i").class("power"), "power"), "power");
            if off == 0 { foot[off].insert(0, power) } else { foot[off].push(power) }
        }
        let mut menu = h("div").class("mini-menu");
        if !on("hideSearch") {
            menu = menu.child(h("div").class("mini-find"));
        }
        menu = match side.as_str() {
            "" => menu.child(h("div").class("mini-col").child(left).child(all)),
            "left" => menu.child(h("div").class("mini-two").child(left).child(all)),
            _ => menu.child(h("div").class("mini-two").child(all).child(left)),
        };
        menu = menu.child(h("div").class("mini-foot").children(foot.into_iter().map(|kids| h("span").children(kids))));
        menu = menu.var("width", format!("{}px", js(wide * k))).var("height", format!("{}px", js(tall * k)));
        if on("ownBack") {
            menu = menu.var("background", clear(&text("color"), num("fill"))).var("backdrop-filter", format!("blur({}px)", js(num("blur") * 0.6 * k)));
        }
        if on("ownEdge") {
            let border = if num("border") == 0.0 { 0.0 } else { (num("border") * k * 1.6).max(1.0) };
            menu = menu.var("border-radius", format!("{}px", js(num("radius") * k * 1.6))).var("border", format!("{}px solid {}", js(border), clear(&text("borderColor"), num("borderFill"))));
        }
        let mut mini = h("div").class("mini").class_if("middle", on("middle")).attr("aria-hidden", "true").child(menu);
        if !on("hidePhone") {
            mini = mini.child(h("div").class("mini-phone"));
        }
        mini.child(h("div").class("mini-bar").children(bits(5)))
    }

    /// The pointer on the account or the power button, held: it goes along, at the picture's scale.
    fn drag_menu(&self, name: &'static str, scale: f64, x: f32, y: f32) {
        let Some((at, _)) = crate::dom::target() else { return };
        let now = (at[0] + x, at[1] + y);
        let (across, up) = (format!("{name}X"), format!("{name}Y"));
        let drag = {
            let mut s = self.state.borrow_mut();
            match s.menu_drag.filter(|d| d.name == name) {
                Some(d) => d,
                None => {
                    let was = |k: &str| s.settings["menu"][k].as_f64().unwrap_or(0.0);
                    s.menu_drag = Some(MenuDrag { name, from: now, was: (was(&across), was(&up)) });
                    return;
                }
            }
        };
        if scale <= 0.0 {
            return;
        }
        let keep = |v: f64, (least, most): (f64, f64)| whole((v + 0.5).floor().clamp(least, most));
        let (dx, dy) = ((now.0 - drag.from.0) as f64 / scale, (now.1 - drag.from.1) as f64 / scale);
        self.change(|v| {
            set(v, &["menu", &across], keep(drag.was.0 + dx, NEAR[0]));
            set(v, &["menu", &up], keep(drag.was.1 - dy, NEAR[1]));
        });
    }
}

/// So many minutes, as the page says it: one, two, or more.
pub(crate) fn minutes(en: bool, n: i64) -> String {
    match (en, n) {
        (true, 1) => "minute".into(),
        (true, _) => format!("{n} minutes"),
        (false, 1) => "دقيقة".into(),
        (false, 2) => "دقيقتان".into(),
        (false, _) => format!("{n} دقائق"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::tests::{page, window};

    /// The words in quotes of a list in app.js.
    fn quoted(from: &str, to: &str) -> Vec<String> {
        let js = page("ui/app.js");
        let at = js.find(from).unwrap();
        let part = &js[at..at + js[at..].find(to).unwrap()];
        part.split('\'').skip(1).step_by(2).map(String::from).collect()
    }

    #[test]
    fn the_ready_looks_are_those_of_the_page() {
        for (id, from, to) in [("start", "  start: ['Trans", "\n  notify:"), ("notify", "  notify: ['Trans", "\n  settingsApp:"), ("settingsApp", "  settingsApp: ['Densy", "\n};")] {
            let ours: Vec<String> = themes_of(id).iter().flat_map(|(v, t)| if v == t { vec![v.to_string()] } else { vec![v.to_string(), t.to_string()] }).collect();
            assert_eq!(quoted(from, to), ours, "{id}");
        }
        assert_eq!(quoted("const LAYOUTS = ", ";"), LAYOUTS);
        assert_eq!(quoted("const PAGES = ", ";"), crate::panel::PAGES);
    }

    #[test]
    fn the_corners_are_read_and_set_in_every_line() {
        let mut v = json!({ "notify": { "rules": [{ "styles": ["Width=3", " CornerRadius = 12 "] }, { "styles": ["CornerRadius=4", "CornerRadius=x"] }, 5] } });
        assert_eq!(radius(&v), 12.0);
        set_radius(&mut v, 20.0);
        assert_eq!(v["notify"]["rules"][0]["styles"], json!(["Width=3", "CornerRadius=20"]));
        assert_eq!(v["notify"]["rules"][1]["styles"], json!(["CornerRadius=20", "CornerRadius=x"]));
    }

    /// Taken at the press, then moved with the pointer at the picture's scale; up is more.
    #[test]
    fn the_account_is_dragged_in_the_picture() {
        let panel = window(|v| v["menu"]["accountX"] = json!(10));
        let at = |x: f32, y: f32| {
            crate::dom::set_target(Some(([x, y, 0.0, 0.0], [1220.0, 840.0])));
            panel.drag_menu("account", 0.5, 0.0, 0.0);
            crate::dom::set_target(None);
        };
        at(100.0, 100.0);
        at(110.0, 80.0);
        assert_eq!(panel.state.borrow().settings["menu"]["accountX"], 30);
        assert_eq!(panel.state.borrow().settings["menu"]["accountY"], 40);
        at(100.0, 900.0);
        assert_eq!(panel.state.borrow().settings["menu"]["accountY"], -60);
    }
}
