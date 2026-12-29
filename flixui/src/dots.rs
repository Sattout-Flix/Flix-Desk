//! What each version added to the pages (ui/added.json), as dots() in panel-update.js: a red
//! dot leads to it, in the menu, on its tab and beside its row. Who has been there once has
//! found it: the first two go, the one beside the row when that place is left.
use crate::dom::El;
use crate::panel::{set, Panel};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Added {
    id: String,
    page: String,
    part: String,
    /// The words of its row, by their name.
    row: String,
}

fn read(text: &str) -> Vec<Added> {
    let all: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let word = |a: &Value, k: &str| a[k].as_str().unwrap_or("").to_string();
    let lists = all.as_object().into_iter().flatten().filter_map(|(_, l)| l.as_array()).flatten();
    lists.map(|a| {
        let at = word(a, "at");
        let (page, part) = at.split_once(':').unwrap_or((&at, ""));
        Added { id: word(a, "id"), page: page.into(), part: part.into(), row: word(a, "row") }
    }).collect()
}

/// The dots to paint now.
#[derive(Default)]
pub(crate) struct Dots {
    left: Vec<Added>,
    rows: Vec<String>,
}

impl Panel {
    /// Where one is counts as visited, and is saved so; what still waits has its dots.
    pub(crate) fn dots(&self) -> Dots {
        let all = self.added.get_or_init(|| read(&(self.read)("added.json").unwrap_or_default()));
        let (seen, found, rows) = {
            let s = self.state.borrow();
            if all.is_empty() || !s.settings["desk"].is_object() {
                return Dots::default();
            }
            let part = match s.page.as_str() {
                "desk" => &s.desk_item,
                "notch" => &s.notch_tab,
                "mishmish" => &s.friend_tab,
                _ => "",
            };
            let here = |a: &&Added| a.page == s.page && (a.part.is_empty() || a.part == part);
            let mut seen: Vec<String> = s.settings["visited"].as_array().into_iter().flatten().filter_map(|v| Some(v.as_str()?.to_string())).collect();
            let found: Vec<String> = all.iter().filter(here).map(|a| a.id.clone()).filter(|id| !seen.contains(id)).collect();
            let mut shown = self.shown.borrow_mut();
            *shown = all.iter().filter(here).map(|a| a.id.clone()).filter(|id| shown.contains(id) || found.contains(id)).collect();
            let rows = all.iter().filter(|a| shown.contains(&a.id)).map(|a| s.t(&a.row)).collect();
            // Not under the card with the news.
            let found = !found.is_empty() && s.news.is_none() && { seen.extend(found); true };
            (seen, found, rows)
        };
        if found {
            self.change(|v| set(v, &["visited"], Value::from(seen.clone())));
        }
        Dots { left: all.iter().filter(|a| !seen.contains(&a.id)).cloned().collect(), rows }
    }
}

impl Dots {
    /// Marks those of the page that is built which have one.
    pub(crate) fn on(&self, el: &mut El, page: &str) {
        if self.left.is_empty() && self.rows.is_empty() {
            return;
        }
        let attr = |el: &El, k: &str| el.attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()).unwrap_or_default();
        let is = |c: &str| el.classes.iter().any(|x| x == c);
        let part = |p: String| !p.is_empty() && self.left.iter().any(|a| a.page == page && a.part == p);
        let new = if is("nav") {
            let to = attr(el, "value");
            self.left.iter().any(|a| a.page == to)
        } else if is("tab") {
            part(attr(el, "value"))
        } else if is("piece") {
            part(attr(el, "data-item"))
        } else if is("row") {
            // On some pages an icon stands before the label.
            let name = el.kids.iter().find(|k| k.classes.iter().any(|c| c == "label")).and_then(|label| label.kids.first()).and_then(|b| b.text.as_ref().or(b.kids.first()?.text.as_ref()));
            name.is_some_and(|n| self.rows.contains(n))
        } else {
            false
        };
        if new {
            el.classes.push("new".into());
        }
        el.kids.iter_mut().for_each(|k| self.on(k, page));
    }
}

#[cfg(test)]
mod tests {
    use crate::notch::tests::window;
    use serde_json::json;

    /// The names of what has a dot: menu, tabs and rows.
    fn marked(p: &crate::panel::Panel) -> Vec<String> {
        fn walk(el: &crate::dom::El, out: &mut Vec<String>) {
            if el.classes.iter().any(|c| c == "new") {
                out.push(el.attrs.iter().find(|(k, _)| k == "value" || k == "data-item").map_or_else(|| "row".into(), |(_, v)| v.clone()));
            }
            el.kids.iter().for_each(|k| walk(k, out));
        }
        let mut out = Vec::new();
        walk(&p.render(), &mut out);
        out
    }

    #[test]
    fn a_dot_leads_there_and_goes() {
        let mut p = window("visited", json!([]));
        p.read = std::rc::Rc::new(|f| std::fs::read_to_string(format!("{}/../ui/{f}", env!("CARGO_MANIFEST_DIR"))).ok());
        assert_eq!(marked(&p), ["desk", "notch", "mishmish", "about"]);
        p.show("mishmish");
        assert_eq!(marked(&p), ["desk", "notch", "mishmish", "about", "does"]);
        // There: its rows have theirs as long as one stays, however often it is drawn.
        p.state.borrow_mut().friend_tab = "does".into();
        assert_eq!(marked(&p), ["desk", "notch", "about", "row", "row", "row", "row"]);
        assert_eq!(marked(&p), ["desk", "notch", "about", "row", "row", "row", "row"]);
        assert_eq!(p.state.borrow().settings["visited"].as_array().unwrap().len(), 4);
        p.show("home");
        assert_eq!(marked(&p), ["desk", "notch", "about"]);
        p.show("mishmish");
        assert_eq!(marked(&p), ["desk", "notch", "about"]);
        // A page without tabs, whose row is the website.
        p.show("about");
        assert_eq!(marked(&p), ["desk", "notch", "row"]);
    }

    #[test]
    fn nothing_is_saved_before_the_settings_came() {
        let mut p = window("visited", json!([]));
        p.read = std::rc::Rc::new(|_| Some(r#"{"1.0.0":[{"id":"a","at":"home","row":"x"}]}"#.into()));
        p.save = std::rc::Rc::new(|_| panic!("saved"));
        p.state.borrow_mut().settings = serde_json::Value::Null;
        p.dots();
    }
}
