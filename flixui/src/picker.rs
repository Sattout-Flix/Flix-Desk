//! Choosing any color, as ui/picker.js does it: a small card beside the button that was
//! pressed, with a field of saturation and brightness, a bar of hues, and the color in HEX
//! and R, G, B. What it is for changes color while the pointer moves; a press anywhere
//! else, the wheel away from it or a change of the window's size closes it.
use crate::dom::{h, El};
use crate::panel::{Panel, State};
use serde_json::Value;
use std::rc::Rc;

const PIPETTE: &str = r#"<svg viewBox="0 0 20 20"><path d="M14 4a2.3 2.3 0 0 1 3.2 3.2L14.8 9.6 11.6 6.4ZM10.3 5.2 16 10.9M12.3 7.3 4.5 15.1V17.5H6.9L14.7 9.7"/></svg>"#;
/// The card's size as the sheet makes it, for its place: place() reads offsetWidth and offsetHeight, whole numbers.
const WIDE: f32 = 266.0;
const TALL: f32 = 295.0;

pub struct Picker {
    /// The button that opened it: its place among the color buttons as the page is built.
    from: usize,
    /// Where that button is, in pixels of the page.
    from_box: [f32; 4],
    /// Hue from 0 to 360, the rest from 0 to 1.
    hsv: [f64; 3],
    /// Whether a color was chosen since it opened.
    touched: bool,
    /// Hidden while a color is taken from the screen.
    dropping: bool,
    /// Where the card is, from the corner of the page.
    at: (f32, f32),
    set: Rc<dyn Fn(&mut Value, &str)>,
    /// The box typed in and what it holds, which the color drawn does not change.
    typing: Option<(usize, String)>,
}

/// Hue from 0 to 360, the rest from 0 to 1.
pub fn from_hsv(h: f64, s: f64, v: f64) -> [u8; 3] {
    [5.0, 3.0, 1.0].map(|n: f64| {
        let k = (n + h / 60.0) % 6.0;
        (255.0 * (v - v * s * 1f64.min(k).min(4.0 - k).max(0.0))).round() as u8
    })
}

pub fn to_hsv([r, g, b]: [u8; 3]) -> [f64; 3] {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let top = r.max(g).max(b);
    let d = top - r.min(g).min(b);
    let h = if d == 0.0 {
        0.0
    } else if top == r {
        (g - b) / d
    } else if top == g {
        2.0 + (b - r) / d
    } else {
        4.0 + (r - g) / d
    };
    [(h * 60.0 + 360.0) % 360.0, if top > 0.0 { d / top } else { 0.0 }, top]
}

pub fn rgb_of(hex: &str) -> Option<[u8; 3]> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() < 6 || !hex.is_char_boundary(6) {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

pub fn hex_of(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn part(n: f32) -> f64 {
    n.clamp(0.0, 1.0) as f64
}

impl Panel {
    /// A color shown, as a button: pressed, the card opens beside it, or shuts if it is its own.
    pub(crate) fn color(&self, now: &str, set: impl Fn(&mut Value, &str) + 'static) -> El {
        self.opens_picker(h("button").class("color").attr("aria-haspopup", "dialog").var("--c", now.to_string()).child(h("i")), now.to_string(), set)
    }

    /// A button that opens the card beside it, with the color it is for as it is now.
    pub(crate) fn opens_picker(&self, button: El, hex: String, set: impl Fn(&mut Value, &str) + 'static) -> El {
        let from = self.colors.get();
        self.colors.set(from + 1);
        let (me, set): (Panel, Rc<dyn Fn(&mut Value, &str)>) = (self.clone(), Rc::new(set));
        button.on_click(move || me.pick_color(from, &hex, set.clone()))
    }

    fn pick_color(&self, from: usize, hex: &str, set: Rc<dyn Fn(&mut Value, &str)>) {
        let again = self.state.borrow().picker.as_ref().is_some_and(|p| p.from == from);
        self.close_picker();
        if again {
            return;
        }
        let Some((r, page)) = crate::dom::target() else {
            return;
        };
        // Under the button if it fits there or not above it; in the middle of it; within the page.
        let gap = 8.0;
        let below = r[1] + r[3] + gap + TALL <= page[1] - 8.0 || r[1] - gap - TALL < 8.0;
        let left = (r[0] + r[2] / 2.0 - WIDE / 2.0).min(page[0] - WIDE - 8.0).max(8.0);
        let top = (if below { r[1] + r[3] + gap } else { r[1] - gap - TALL }).min(page[1] - TALL - 8.0).max(8.0);
        let hsv = to_hsv(rgb_of(hex).unwrap_or([0, 0, 0]));
        self.state.borrow_mut().picker = Some(Picker { from, from_box: r, hsv, touched: false, at: (left, top), set, typing: None, dropping: false });
        self.dirty.set(true);
    }

    /// The card shuts; what was chosen in it stays.
    pub(crate) fn close_picker(&self) {
        if self.state.borrow_mut().picker.take().is_some() {
            self.dirty.set(true);
        }
    }

    pub fn picker_open(&self) -> bool {
        self.state.borrow().picker.is_some()
    }

    /// The arrows on the field or the hues move the knob a step, ten with Shift, as picker.js does.
    /// Escape and Enter shut the card.
    fn picker_key(&self, code: u32, by: impl FnOnce(&mut [f64; 3], (f64, f64))) -> bool {
        if matches!(code, 0x1B | 0x0D) {
            self.close_picker();
            return true;
        }
        let step = match code {
            0x25 => (-1.0, 0.0),
            0x27 => (1.0, 0.0),
            0x26 => (0.0, 1.0),
            0x28 => (0.0, -1.0),
            _ => return false,
        };
        let n = if crate::host::held(0x10) { 10.0 } else { 1.0 };
        self.picker_moved(|hsv| by(hsv, (step.0 * n, step.1 * n)));
        true
    }

    /// A box of the card typed in: a whole color typed is taken; gray keeps the hue it had.
    fn picker_typed(&self, i: usize, typed: &str) {
        let rgb = {
            let mut s = self.state.borrow_mut();
            let Some(p) = &mut s.picker else {
                return;
            };
            p.typing = Some((i, typed.to_string()));
            let now = from_hsv(p.hsv[0], p.hsv[1], p.hsv[2]);
            let text = typed.trim().trim_start_matches('#');
            if i == 0 {
                (text.len() == 6 && text.chars().all(|c| c.is_ascii_hexdigit())).then(|| rgb_of(&format!("#{text}"))).flatten()
            } else {
                let mut all = [0u8; 3];
                let mut whole = true;
                for (k, part) in all.iter_mut().enumerate() {
                    let word = if k + 1 == i { text.to_string() } else { now[k].to_string() };
                    match word.parse::<u16>() {
                        Ok(n) if n < 256 && (1..=3).contains(&word.len()) && word.chars().all(|c| c.is_ascii_digit()) => *part = n as u8,
                        _ => whole = false,
                    }
                }
                whole.then_some(all)
            }
        };
        self.dirty.set(true);
        if let Some(rgb) = rgb {
            self.picker_moved(|hsv| {
                let mut next = to_hsv(rgb);
                if next[1] == 0.0 {
                    next[0] = hsv[0];
                }
                *hsv = next;
            });
        }
    }

    /// The color moved in the card: what it is for takes it.
    fn picker_moved(&self, f: impl FnOnce(&mut [f64; 3])) {
        let (hex, set) = {
            let mut s = self.state.borrow_mut();
            let Some(p) = &mut s.picker else {
                return;
            };
            let was = p.hsv;
            f(&mut p.hsv);
            if p.hsv == was && p.touched {
                return;
            }
            p.touched = true;
            (hex_of(from_hsv(p.hsv[0], p.hsv[1], p.hsv[2])), p.set.clone())
        };
        self.change(|v| set(v, &hex));
    }

    /// The card, where place() puts it, as the page has it at the end of its body.
    pub(crate) fn picker_card(&self, s: &State) -> Option<El> {
        let p = s.picker.as_ref()?;
        let [hue, sat, val] = p.hsv;
        let rgb = from_hsv(hue, sat, val);
        let now = hex_of(rgb);
        let me = self.clone();
        let field = h("div").class("pk-field").attr("tabindex", "0").attr("role", "slider").attr("aria-label", s.t("pk.field")).attr("aria-valuetext", now.clone()).child(h("i"))
            .on_drag(move |x, y, w, ht| me.picker_moved(|hsv| {
                hsv[1] = part(x / w);
                hsv[2] = 1.0 - part(y / ht);
            }));
        let me = self.clone();
        let field = field.on_key(move |code| me.picker_key(code, |hsv, (x, y)| {
            hsv[1] = (hsv[1] + x / 100.0).clamp(0.0, 1.0);
            hsv[2] = (hsv[2] + y / 100.0).clamp(0.0, 1.0);
        }));
        let me = self.clone();
        // Just under 360, which would be the red of 0 again and throw the knob back to the start.
        let bar = h("div").class("pk-hue").attr("tabindex", "0").attr("role", "slider").attr("aria-label", s.t("pk.hue")).attr("aria-valuetext", now.clone()).child(h("i"))
            .on_drag(move |x, _, w, _| me.picker_moved(|hsv| hsv[0] = (part((x - 9.0) / (w - 18.0)) * 360.0).min(359.9)));
        let me = self.clone();
        let bar = bar.on_key(move |code| me.picker_key(code, |hsv, (x, y)| hsv[0] = (hsv[0] + x + y).clamp(0.0, 359.9)));
        let names = ["HEX", "R", "G", "B"];
        let values = [now.to_uppercase(), rgb[0].to_string(), rgb[1].to_string(), rgb[2].to_string()];
        let boxes = h("div").class("pk-boxes").children(names.iter().zip(values).enumerate().map(|(i, (&name, value))| {
            // The box typed in keeps what is typed; the others show the color.
            let value = match &p.typing {
                Some((k, typed)) if *k == i => typed.clone(),
                _ => value,
            };
            let (me, left, keys) = (self.clone(), self.clone(), self.clone());
            let input = h("input").attr("aria-label", name).attr("maxlength", if i > 0 { "3" } else { "7" }).attr("spellcheck", "false").attr("inputmode", if i > 0 { "numeric" } else { "text" }).attr("data-select-all", "")
                .child(h("div").attr("pseudo", "-internal-inner-editor").text(value))
                .on_edit(move |typed| me.picker_typed(i, typed))
                .on_key(move |code| matches!(code, 0x1B | 0x0D) && {
                    keys.close_picker();
                    true
                })
                .on_blur(move || {
                    if let Some(p) = &mut left.state.borrow_mut().picker {
                        p.typing = None;
                    }
                    left.dirty.set(true);
                });
            h("label").child(input).child(h("span").text(name))
        }));
        // It is out of the way while a color is taken from the screen; the card shuts after.
        let me = self.clone();
        let drop = h("button").class("pk-drop").attr("title", s.t("pk.drop")).attr("aria-label", s.t("pk.drop")).html(PIPETTE).on_click(move || {
            if let Some(p) = &mut me.state.borrow_mut().picker {
                p.dropping = true;
            }
            me.dirty.set(true);
            let back = me.clone();
            crate::dom::pick_from_screen(move |rgb| {
                if let Some(rgb) = rgb {
                    back.picker_moved(|hsv| {
                        let mut next = to_hsv(rgb);
                        if next[1] == 0.0 {
                            next[0] = hsv[0];
                        }
                        *hsv = next;
                    });
                }
                back.close_picker();
            });
        });
        let (me, b) = (self.clone(), p.from_box);
        Some(
            h("div").class("picker").attr("role", "dialog").attr("aria-label", s.t("pk")).attr("dir", "ltr")
                .var("--hue", hex_of(from_hsv(hue, 1.0, 1.0))).var("--now", now).var("--s", sat.to_string()).var("--v", val.to_string()).var("--h", (hue / 360.0).to_string())
                .var("left", format!("{}px", p.at.0)).var("top", format!("{}px", p.at.1))
                .var("visibility", if p.dropping { "hidden" } else { "visible" })
                .child(field)
                .child(h("div").class("pk-middle").child(drop).child(h("b")).child(bar))
                .child(boxes)
                // A press on its own button is that button's: its click shuts the card.
                .on_outside(move |x, y| {
                    if !(x >= b[0] && x <= b[0] + b[2] && y >= b[1] && y <= b[1] + b[3]) {
                        me.close_picker();
                    }
                }),
        )
    }
}
