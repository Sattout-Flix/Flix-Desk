//! What is new, as panel-update.js news() shows it over the window: once after each update,
//! with every version that came since the last one read; all of them when it is asked for
//! (About). The list fades at its edges where there is more to see (data-edges); the button,
//! Escape, Enter or Space let it go, and it is marked read.
use crate::dom::{h, El};
use crate::panel::{icon, Panel, State};
use serde_json::Value;

/// The card while it is open.
#[derive(Clone, Debug, Default)]
pub struct News {
    /// This version's news, then each older version with its own.
    pub list: Vec<(String, Vec<[String; 3]>)>,
    /// Let go: since when it fades, once the clock has seen it.
    pub gone: Option<Option<f64>>,
}

/// Is version a newer than b?
fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| v.split('.').map(|n| n.parse::<i64>().unwrap_or(0)).collect::<Vec<_>>();
    let (x, y) = (parts(a), parts(b));
    x.iter().zip(&y).find(|(p, q)| p != q).is_some_and(|(p, q)| p > q)
}

/// A version as 1.2.3 is written.
fn is_version(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3 && parts.iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

impl Panel {
    /// Opens what is new: after an update, if this version's was not read (asked false), or
    /// when it is asked for, with all the versions before.
    pub fn news(&self, asked: bool) {
        let s = self.state.borrow();
        let (seen, mine) = (s.settings["seen"].as_str().unwrap_or("").to_string(), s.up.mine.clone());
        if (seen == mine && !asked) || s.news.is_some() {
            return;
        }
        let lang = if s.en() { "en" } else { "ar" };
        drop(s);
        let all: Value = (self.read)("news.json").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        let from = is_version(&seen).then_some(seen);
        let entries = |v: &Value| -> Vec<[String; 3]> { v.as_array().map(|l| l.iter().map(|e| [0, 1, 2].map(|i| e[i].as_str().unwrap_or("").to_string())).collect()).unwrap_or_default() };
        let Some(list) = all.get(&mine).and_then(|v| v.get(lang)).filter(|l| !l.is_null()) else {
            return self.read_news();
        };
        let mut out = vec![(String::new(), entries(list))];
        if let Some(versions) = all.as_object() {
            for (v, by) in versions {
                if newer(&mine, v) && (asked || from.as_deref().is_some_and(|f| newer(v, f))) {
                    out.push((v.clone(), entries(&by[lang])));
                }
            }
        }
        self.state.borrow_mut().news = Some(News { list: out, gone: None });
        self.dirty.set(true);
    }

    /// Lets what is new go, as its button does: it fades, and is read. False if it was not open.
    pub(crate) fn close_news(&self) -> bool {
        let mut s = self.state.borrow_mut();
        let Some(n) = s.news.as_mut().filter(|n| n.gone.is_none()) else {
            return false;
        };
        n.gone = Some(None);
        drop(s);
        self.read_news();
        true
    }

    /// This version's news was read: saved at once.
    fn read_news(&self) {
        let mine = self.state.borrow().up.mine.clone();
        self.change(|v| crate::panel::set(v, &["seen"], Value::from(mine)));
    }

    /// The card over the window, as news() builds it.
    pub(crate) fn news_card(&self, s: &State) -> Option<El> {
        let n = s.news.as_ref()?;
        let entries = |list: &[[String; 3]]| {
            h("ul").children(list.iter().map(|[k, title, text]| {
                h("li").child(h("div").class("mod-badge").html(&icon(k))).child(h("div").child(h("b").text(title.clone())).child(h("span").text(text.clone())))
            }))
        };
        let mut box_ = h("div").class("news-list").id("news-list").attr("tabindex", "0").attr("data-edges", "");
        for (v, list) in &n.list {
            if !v.is_empty() {
                box_ = box_.child(h("h3").text(s.tn("news.version", &[v])));
            }
            box_ = box_.child(entries(list));
        }
        let me = self.clone();
        let button = h("button").class("go").text(s.t("news.ok")).on_click(move || {
            me.close_news();
        });
        let title = s.t("news.title");
        Some(h("div").class("news").class_if("gone", n.gone.is_some())
            .child(h("div").class("news-card").attr("role", "dialog").attr("aria-modal", "true").attr("aria-label", &title)
                .child(h("div").class("news-head").child(h("img").attr("src", "mark.png").attr("alt", "").attr("draggable", "false")).child(h("div").child(h("small").text(s.tn("news.version", &[&s.up.mine]))).child(h("h2").text(title))))
                .child(box_)
                .child(button)))
    }
}
