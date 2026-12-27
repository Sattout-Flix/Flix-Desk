//! The page of the control center, as panel-control.js builds it: its color, how
//! clear it is, its size and which controls are on it.
use crate::controls::whole;
use crate::panel::set;
use crate::dom::{h, El};
use crate::panel::{Panel, State};
use serde_json::{json, Value};

const SHADES: [&str; 6] = ["#223044", "#0c0d11", "#2b2140", "#12382f", "#4a1f2b", "#e6eaf2"];
const TILES: [&str; 12] = ["wifi", "media", "bluetooth", "hotspot", "quiet", "lock", "airplane", "light", "sound", "capture", "power", "settings"];

impl Panel {
    pub(crate) fn control(&self, page: El, s: &State) -> El {
        let c = &s.settings["control"];
        let num = |k: &'static str, min: f64, max: f64| {
            let name = format!("q.{k}");
            self.row(&s.t(&name), &s.t(&format!("{name}.note")), vec![self.number(min, max, c[k].as_f64().unwrap_or(min), move |v, n| set(v, &["control", k], whole(n)))])
        };
        let me = self.clone();
        let show = h("button").class("ghost").text(s.t("control.show")).on_click(move || (me.act)("control_open", Value::Null));
        let hidden: Vec<String> = c["hidden"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
        let tiles = TILES.iter().map(|&k| {
            self.row(&s.t(&format!("q.{k}")), "", vec![self.toggle(!hidden.iter().any(|x| x == k), move |v, on| {
                let mut now: Vec<Value> = v["control"]["hidden"].as_array().cloned().unwrap_or_default();
                now.retain(|x| x.as_str() != Some(k));
                if !on {
                    now.push(json!(k));
                }
                set(v, &["control", "hidden"], Value::Array(now));
            })])
        });
        page.child(self.head(s, "control", Some(&["control"])))
            .child(self.master_with(s, "control", "control", "control", &s.t("control"), "", vec![show]))
            .child(self.group(s, "q.look"))
            .child(self.rows(s, "control", vec![
                self.row(&s.t("q.color"), &s.t("q.color.note"), vec![self.shades(s, &SHADES, c["color"].as_str().unwrap_or(""), &[], |v, col| set(v, &["control", "color"], Value::String(col.into())))]),
                num("fill", 0.0, 100.0),
                self.row(&s.t("q.panel"), &s.t("q.panel.note"), vec![self.toggle(c["panel"].as_bool().unwrap_or(false), |v, on| set(v, &["control", "panel"], Value::Bool(on)))]),
                num("cover", 0.0, 100.0),
                num("blur", 0.0, 60.0),
                num("scale", 70.0, 150.0),
            ]))
            .child(self.group(s, "q.tiles"))
            .child(h("div").class("rows").class("two").class_if("off", !s.on("control")).attr("data-rows", "control").children(tiles))
            .child(self.foot_note(s.t("q.tiles.foot")))
    }
}
