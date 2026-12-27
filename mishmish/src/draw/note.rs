//! The yellow sheet it writes on: cut out by hand, with lines and a corner that
//! curls, what is written there, the pencil, and the pin that holds it. The
//! person can write on one as well.
use super::gpu::Gpu;
use super::painter::{placed, point, stepped, Doll, Painter};
use super::picture::{take, Picture};
use crate::body::figure::Part;
use crate::body::motion::Sight;
use crate::body::note::{self, Written, ASKEW, FIRST, HALF, PIN, PITCH, STICKS};
use crate::color::{hex, Rgb};
use crate::geom::{smooth, v, Dice, V2};
use crate::sayings;
use crate::wish::Show;
use serde::{Deserialize, Serialize};
use std::mem::ManuallyDrop;
use windows::core::{w, Result, BOOL, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{ID2D1Layer, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1};
use windows::Win32::Graphics::DirectWrite::*;
use windows_numerics::Matrix3x2;

const INK: Rgb = hex(0x10193F);
const NAME: Rgb = hex(0x7E2410);
const RULE: Rgb = hex(0x5E93BE);
/// What a picture of it has around it, for its shadow and the pin.
const AROUND: V2 = v(22.0, 26.0);

/// What color the paper is.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    #[default]
    Yellow,
    Pink,
    Green,
    Blue,
    White,
}

impl Tone {
    pub const ALL: [Tone; 5] = [Tone::Yellow, Tone::Pink, Tone::Green, Tone::Blue, Tone::White];

    /// What the yellow one has there, on this one: as light, in its own color.
    pub fn of(self, yellow: Rgb) -> Rgb {
        let (strong, which) = match self {
            Tone::Yellow => return yellow,
            Tone::Pink => (0.62, 5.0),
            Tone::Green => (0.66, 145.0),
            Tone::Blue => (0.52, 235.0),
            Tone::White => (0.10, 90.0),
        };
        let [light, much, _] = yellow.lch();
        Rgb::from_lch([light + (1.0 - light) * if self == Tone::White { 0.6 } else { 0.0 }, much * strong, which])
    }
}

/// How a sheet of the person's is cut, in halves of its width and height, how
/// large the letters on it are, and how large all of it is. A longer one has
/// more lines, and nothing on it is stretched.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Cut {
    pub wide: f32,
    pub high: f32,
    pub letters: f32,
    pub size: f32,
}

impl Default for Cut {
    fn default() -> Cut {
        Cut { wide: HALF.x, high: HALF.y, letters: 1.0, size: 1.0 }
    }
}

impl Cut {
    pub const LETTERS: [f32; 9] = [0.6, 0.7, 0.8, 0.9, 1.0, 1.15, 1.3, 1.5, 1.8];
    pub const SIZES: [f32; 9] = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.15, 1.3, 1.5];

    pub fn usual(&self) -> bool {
        *self == Cut::default()
    }

    /// As it can be, whatever a file or a hand wanted.
    pub fn fit(self) -> Cut {
        let within = |x: f32, a: f32, b: f32, else_: f32| if x.is_finite() { x.clamp(a, b) } else { else_ };
        Cut { wide: within(self.wide, 84.0, 320.0, HALF.x), high: within(self.high, 74.0, 320.0, HALF.y), letters: within(self.letters, 0.6, 1.8, 1.0), size: within(self.size, 0.5, 1.5, 1.0) }
    }

    pub fn half(&self) -> V2 {
        v(self.wide, self.high)
    }

    /// The next step from `now`, up or down.
    pub fn next(all: &[f32], now: f32, up: bool) -> f32 {
        let next = if up { all.iter().find(|x| **x > now + 0.01) } else { all.iter().rfind(|x| **x < now - 0.01) };
        *next.unwrap_or(&now)
    }
}

/// What a picture has around a sheet that is so large: one that is long goes
/// further aside, as it hangs a little askew.
fn around(half: V2) -> V2 {
    AROUND + v((half.y - HALF.y).max(0.0), (half.x - HALF.x).max(0.0)) * -ASKEW
}

/// How large the picture of it is, where `by` pixels are one length of its own.
pub fn room(half: V2, by: f32) -> V2 {
    (half + around(half)) * (by * 2.0)
}

/// Before a line of a list: to be done, and done.
pub const BOX: u16 = 0x2610;
pub const TICK: u16 = 0x2611;

/// Where each line begins, and where it ends without its line break.
fn lines(text: &[u16]) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut from = 0;
    text.split_inclusive(|c| *c == 10).map(move |line| {
        let at = from;
        from += line.len();
        (at, at + line.iter().rposition(|c| !matches!(c, 10 | 13)).map_or(0, |n| n + 1))
    })
}

pub fn is_box(c: u16) -> bool {
    matches!(c, BOX | TICK)
}

/// One line, laid out, with its middle at 0.
struct Line {
    words: IDWriteTextLayout,
    wide: f32,
    base: f32,
    row: usize,
}

/// What was written last: it is the same for some hundred pictures.
pub(super) struct Script {
    n: u16,
    lines: Vec<Line>,
}

/// Fonts that look written, and how large each has to be; the first there is.
const ARABIC: [(&str, f32); 4] = [("Sakkal Majalla", 37.0), ("Arabic Typesetting", 38.0), ("Segoe UI", 23.0), ("Tahoma", 21.0)];
const LATIN: [(&str, f32); 3] = [("Segoe Print", 19.0), ("Ink Free", 23.0), ("Segoe UI", 21.0)];

/// The first of those fonts that there is, and how large it has to be.
fn font(factory: &IDWriteFactory, arabic: bool) -> Result<(&'static str, f32)> {
    let mut fonts = None;
    unsafe { factory.GetSystemFontCollection(&mut fonts, false)? };
    let has = |name: &str| {
        let (mut at, mut there) = (0, BOOL(0));
        fonts.as_ref().is_some_and(|f| unsafe { f.FindFamilyName(&HSTRING::from(name), &mut at, &mut there) }.is_ok() && there.as_bool())
    };
    let all: &[(&str, f32)] = if arabic { &ARABIC } else { &LATIN };
    Ok(*all.iter().find(|(name, _)| has(name)).unwrap_or(&all[all.len() - 1]))
}

fn format(factory: &IDWriteFactory, name: &str, size: f32, arabic: bool) -> Result<IDWriteTextFormat> {
    unsafe {
        let format = factory.CreateTextFormat(&HSTRING::from(name), None, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, if arabic { w!("ar") } else { w!("en") })?;
        format.SetReadingDirection(if arabic { DWRITE_READING_DIRECTION_RIGHT_TO_LEFT } else { DWRITE_READING_DIRECTION_LEFT_TO_RIGHT })?;
        Ok(format)
    }
}

/// The little pictures among the letters, from one to the other.
fn pictures(text: &[u16]) -> Vec<DWRITE_TEXT_RANGE> {
    let mut all: Vec<DWRITE_TEXT_RANGE> = Vec::new();
    let mut at = 0;
    for c in char::decode_utf16(text.iter().copied()) {
        let (c, long) = c.map_or((' ', 1), |c| (c, c.len_utf16() as u32));
        // With what joins them, or says that they are in color.
        let one = matches!(c, '\u{1F000}'..='\u{1FAFF}' | '\u{2300}'..='\u{23FF}' | '\u{2600}'..='\u{27BF}' | '\u{2B00}'..='\u{2BFF}' | '\u{200D}' | '\u{FE0F}') && !is_box(c as u32 as u16);
        match all.last_mut() {
            Some(last) if one && last.startPosition + last.length == at => last.length += long,
            _ if one => all.push(DWRITE_TEXT_RANGE { startPosition: at, length: long }),
            _ => {}
        }
        at += long;
    }
    all
}

/// Those are as high as they are wide, and as large as the letters they would
/// lie on the line above: they are only as large as their row.
fn fit(words: &IDWriteTextLayout, text: &[u16], size: f32, pitch: f32) -> Result<()> {
    pictures(text).into_iter().try_for_each(|range| unsafe { words.SetFontSize(size.min(pitch * 0.68), range) })
}

fn script(n: u16) -> Result<Script> {
    let one = sayings::get(n);
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let (name, size) = font(&factory, one.arabic)?;
        let lay = |text: &str, size: f32| -> Result<(IDWriteTextLayout, f32, f32)> {
            let format = format(&factory, name, size, one.arabic)?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let text: Vec<u16> = text.encode_utf16().collect();
            let words = factory.CreateTextLayout(&text, &format, 2000.0, 200.0)?;
            fit(&words, &text, size, PITCH)?;
            let mut m = DWRITE_TEXT_METRICS::default();
            words.GetMetrics(&mut m)?;
            words.SetMaxWidth(m.width)?;
            let (mut line, mut count) = ([DWRITE_LINE_METRICS::default()], 0);
            words.GetLineMetrics(Some(&mut line), &mut count)?;
            Ok((words, m.width, line[0].baseline))
        };
        // As large as each other, and none wider than the sheet.
        let mut widest = 0.0f32;
        for text in one.text.lines() {
            widest = widest.max(lay(text, size)?.1);
        }
        // A short one is written larger.
        let most = if one.text.lines().count() < 3 { 1.22 } else { 1.0 };
        let own = size;
        let size = size * (212.0 / widest).min(most);
        let who = format!("— {}", one.who);
        let small = size.min(own) * 0.74;
        let small = small * (158.0 / lay(&who, small)?.1).min(1.0);
        let mut lines = Vec::new();
        for (text, row) in one.text.lines().chain([who.as_str()]).zip(note::rows(one.text.lines().count())) {
            let (words, wide, base) = lay(text, if row == note::LAST { small } else { size })?;
            lines.push(Line { words, wide, base, row });
        }
        Ok(Script { n, lines })
    }
}

/// What stays free beside what the person writes, both sides together, and
/// above its first row.
const BESIDE: f32 = 28.0;
const ABOVE: f32 = 20.0;

/// What the person wrote, laid out in letters of one size. What finds no room
/// on the lines of the sheet is seen when it is rolled up.
pub struct Letter {
    words: IDWriteTextLayout,
    arabic: bool,
    half: V2,
    /// Its upper left corner on the sheet, and how many of its lines are seen.
    corner: V2,
    pitch: f32,
    seen: usize,
    lines: usize,
}

/// Which way it is read: as its first letter is, or as `else_`.
pub fn is_arabic(text: &str, else_: bool) -> bool {
    text.chars().find(|c| c.is_alphabetic()).map_or(else_, |c| matches!(c, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FEFC}'))
}

impl Letter {
    pub fn new(text: &[u16], arabic: bool, cut: &Cut) -> Result<Letter> {
        unsafe {
            let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let (name, size) = font(&factory, arabic)?;
            let (half, by) = (cut.half(), cut.letters);
            let (pitch, wide) = (PITCH * by, half.x * 2.0 - BESIDE);
            let base = pitch * 0.76;
            let format = format(&factory, name, size * by, arabic)?;
            let list = lines(text).any(|(from, to)| from < to && is_box(text[from]));
            format.SetTextAlignment(if list { DWRITE_TEXT_ALIGNMENT_LEADING } else { DWRITE_TEXT_ALIGNMENT_CENTER })?;
            format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, pitch, base)?;
            let words = factory.CreateTextLayout(text, &format, wide, 160.0)?;
            fit(&words, text, size * by, pitch)?;
            for (from, to) in lines(text).filter(|(from, to)| from < to && is_box(text[*from])) {
                // Both in ink and as wide as each other, and not a picture.
                words.SetFontFamilyName(w!("Segoe UI Symbol"), DWRITE_TEXT_RANGE { startPosition: from as u32, length: 1 })?;
                if text[from] == TICK && from + 2 < to {
                    words.SetStrikethrough(true, DWRITE_TEXT_RANGE { startPosition: from as u32 + 2, length: (to - from) as u32 - 2 })?;
                }
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            words.GetMetrics(&mut m)?;
            let lines = m.lineCount.max(1) as usize;
            // The corner curls over what is below these.
            let seen = (((half.y * 2.0 - 54.0) / pitch) as usize).max(1);
            let from = if seen > 3 && lines < 3 { 1.0 } else { 0.0 };
            Ok(Letter { words, arabic, half, corner: v(-wide / 2.0, ABOVE - half.y + pitch * (from + 1.0) - 3.0 * by - base), pitch, seen, lines })
        }
    }

    /// How many lines it can be rolled up.
    pub fn most(&self) -> usize {
        self.lines.saturating_sub(self.seen)
    }

    /// How far it has to be rolled up for this letter to be seen, if it is
    /// `up` now.
    pub fn follow(&self, letter: u32, up: f32) -> f32 {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        if unsafe { self.words.HitTestTextPosition(letter, false, &mut x, &mut y, &mut m) }.is_err() {
            return up;
        }
        let row = (y / self.pitch).round();
        up.clamp((row + 1.0 - self.seen as f32).max(0.0), row).min(self.most() as f32)
    }

    /// Where the mark for that is: from the first place its middle can have to
    /// the last, and half of how long it is.
    fn mark(&self) -> Option<(V2, V2, f32)> {
        let most = self.most() as f32;
        if most == 0.0 {
            return None;
        }
        let x = (self.half.x - 6.5) * if self.arabic { -1.0 } else { 1.0 };
        let (top, end) = (28.0 - self.half.y, self.half.y - 42.0);
        let long = ((end - top) * self.seen as f32 / self.lines as f32).max(16.0) / 2.0;
        Some((v(x, top + long), v(x, end - long), long))
    }

    /// Whether this point is on that mark or right above or below it.
    pub fn on_mark(&self, p: V2) -> bool {
        self.mark().is_some_and(|(a, b, long)| (p.x - a.x).abs() < 8.0 && (a.y - long..b.y + long).contains(&p.y))
    }

    /// How many lines it is rolled when the mark goes so far down.
    pub fn rolled(&self, down: f32) -> f32 {
        self.mark().map_or(0.0, |(a, b, _)| down / (b.y - a.y).max(1.0) * self.most() as f32)
    }

    /// Before which of its letters this point of the sheet is, if it is rolled
    /// `up` so many lines.
    pub fn at(&self, p: V2, up: f32) -> u32 {
        let p = p + v(0.0, up * self.pitch);
        let (p, mut after, mut on, mut m) = (p - self.corner, BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        match unsafe { self.words.HitTestPoint(p.x, p.y, &mut after, &mut on, &mut m) } {
            Ok(()) => m.textPosition + if after.as_bool() { m.length } else { 0 },
            Err(_) => 0,
        }
    }

    /// Which of its letters is the box at this point, if there is one; `text`
    /// is what was laid out.
    pub fn box_at(&self, text: &[u16], p: V2, up: f32) -> Option<usize> {
        // Not one that is rolled away.
        if self.most() > 0 && !(self.corner.y..self.corner.y + self.seen as f32 * self.pitch).contains(&p.y) {
            return None;
        }
        let n = self.at(p, up) as usize;
        let (from, _) = lines(text).find(|(from, to)| from < to && is_box(text[*from]) && (*from..=from + 1).contains(&n))?;
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        unsafe { self.words.HitTestTextPosition(from as u32, false, &mut x, &mut y, &mut m) }.ok()?;
        let p = p + v(0.0, up * self.pitch) - self.corner;
        // A little beside it is fine, but not anywhere in its row.
        ((m.left - 8.0..m.left + m.width + 5.0).contains(&p.x) && (m.top..m.top + m.height).contains(&p.y)).then_some(from)
    }
}

/// How it looks while somebody writes on it: which letters are chosen, from
/// one to the other, and whether the caret is seen just now; how many lines are
/// rolled up; and whether the corner that is pulled is marked, 1 being a hand on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caret {
    pub from: u32,
    pub to: u32,
    pub on: bool,
    pub up: f32,
    pub grip: Option<bool>,
}

/// Whether this point of a sheet is on one of the corners it is pulled by: the
/// one that curls, and the one across from it.
pub fn pulls(p: V2, half: V2) -> Option<f32> {
    if p.y < half.y - 32.0 || p.y > half.y + 8.0 || p.x.abs() > half.x + 8.0 {
        return None;
    }
    if p.x < 36.0 - half.x { Some(-1.0) } else { (p.x > half.x - 26.0 && p.y > half.y - 26.0).then_some(1.0) }
}

/// Its edge as scissors leave it that a hand leads: nearly straight, with a
/// corner where they were set again. Its lower left corner is rolled up.
fn edge(half: V2) -> Vec<V2> {
    let mut dice = Dice::new(41);
    let corners = |half: V2| [v(-half.x + 2.0, -half.y + 3.0), v(half.x - 3.0, -half.y), v(half.x, half.y - 4.0), v(-half.x + 34.0, half.y)];
    let usual = corners(HALF);
    let corners = corners(half);
    let mut line = Vec::new();
    for (n, (a, b)) in corners.iter().zip(&corners[1..]).enumerate() {
        // As often as in one of the usual size: else the edge would dance while it is pulled.
        let (way, steps) = (*b - *a, ((usual[n + 1] - usual[n]).len() / 23.0) as usize);
        let off = way.unit().side();
        for i in 0..steps {
            let k = i as f32 / steps as f32;
            line.push(*a + way * k + if i == 0 { v(0.0, 0.0) } else { off * (2.3 * dice.about()) });
        }
    }
    line.push(corners[3]);
    // Where it is bent, and up the left side again.
    let y = half.y / HALF.y;
    line.extend([v(-half.x + 17.0, half.y - 13.0), v(-half.x + 1.5, half.y - 31.0), v(-half.x + 3.0, 30.0 * y), v(-half.x - 0.5, -14.0 * y), v(-half.x + 3.2, -52.0 * y)]);
    line
}

impl Painter {
    /// The sheet about 0 in lengths of its own, as `to` has it. `t` is how far
    /// it has written.
    fn yellow(&mut self, n: u16, t: f32, to: &Matrix3x2) -> Result<()> {
        if self.script.as_ref().is_none_or(|s| s.n != n) {
            self.script = Some(script(n)?);
        }
        let script = self.script.take();
        let arabic = sayings::get(n).arabic;
        let drawn = self.paper(Tone::Yellow, arabic, HALF, PITCH, None, to, |me| {
            for (i, l) in script.iter().flat_map(|s| &s.lines).enumerate() {
                let y = FIRST + PITCH * l.row as f32 - 3.0;
                let (from, till) = match note::written(n, i, t) {
                    Written::Not => continue,
                    Written::All => (-HALF.x, HALF.x),
                    Written::To(x) if arabic => (x, HALF.x),
                    Written::To(x) => (-HALF.x, x),
                };
                // A long name keeps away from the corner that curls.
                let middle = if l.row == note::LAST { ((l.wide - 110.0) * 0.28).clamp(0.0, 13.0) } else { 0.0 };
                let ink = me.ink(if l.row == note::LAST { NAME } else { INK }, 1.0);
                unsafe {
                    me.dc.PushAxisAlignedClip(&D2D_RECT_F { left: from, top: y - 40.0, right: till, bottom: y + 24.0 }, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                    me.dc.DrawTextLayout(point(v(middle - l.wide / 2.0, y - l.base)), &l.words, ink, if sayings::is_told(n) { D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT } else { D2D1_DRAW_TEXT_OPTIONS_NONE });
                    me.dc.PopAxisAlignedClip();
                }
            }
            Ok(())
        });
        self.script = script;
        drawn
    }

    /// The same with what the person wrote.
    fn letter(&mut self, letter: &Letter, tone: Tone, caret: Caret, to: &Matrix3x2) -> Result<()> {
        self.paper(tone, letter.arabic, letter.half, letter.pitch, caret.grip, to, |me| unsafe {
            let (o, words, most) = (letter.corner - v(0.0, caret.up * letter.pitch), &letter.words, letter.most() as f32);
            // What is rolled away goes softly, above and below.
            if most > 0.0 {
                let (top, end) = (letter.corner.y + 2.0, letter.corner.y + letter.seen as f32 * letter.pitch + 3.0);
                let soft = 5.0 / (end - top);
                let (above, below) = (smooth(0.4, 0.0, caret.up), smooth(0.4, 0.0, most - caret.up));
                let shade = me.along(v(0.0, top), v(0.0, end), &Matrix3x2::identity(), &[(0.0, INK, stepped(above)), (soft, INK, 1.0), (1.0 - soft, INK, 1.0), (1.0, INK, stepped(below))])?;
                let whole = |near: f32| if near > 0.5 { 60.0 } else { 0.0 };
                let layer = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: D2D_RECT_F { left: -letter.half.x, top: top - whole(above), right: letter.half.x, bottom: end + whole(below) },
                    geometricMask: ManuallyDrop::new(None),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: ManuallyDrop::new(Some(shade.into())),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                me.dc.PushLayer(&layer, None::<&ID2D1Layer>);
                let _ = ManuallyDrop::into_inner(layer.opacityBrush);
            }
            let drawn = (|| -> Result<()> {
            if caret.from < caret.to {
                let mut count = 0;
                let _ = words.HitTestTextRange(caret.from, caret.to - caret.from, o.x, o.y, None, &mut count);
                let mut all = vec![DWRITE_HIT_TEST_METRICS::default(); count.max(1) as usize];
                words.HitTestTextRange(caret.from, caret.to - caret.from, o.x, o.y, Some(&mut all), &mut count)?;
                for m in &all[..(count as usize).min(all.len())] {
                    me.dc.FillRectangle(&D2D_RECT_F { left: m.left, top: m.top, right: m.left + m.width.max(3.0), bottom: m.top + m.height }, me.ink(RULE, 0.38));
                }
            }
            me.dc.DrawTextLayout(point(o), words, me.ink(INK, 1.0), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            if caret.on && caret.from == caret.to {
                let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
                words.HitTestTextPosition(caret.to, false, &mut x, &mut y, &mut m)?;
                let (x, top) = (o.x + x, o.y + y);
                me.dc.DrawLine(point(v(x, top + letter.pitch * 0.08)), point(v(x, top + letter.pitch * 0.98)), me.ink(NAME, 0.9), 1.6, None);
            }
            Ok(())
            })();
            if let Some((a, b, long)) = letter.mark() {
                me.dc.PopLayer();
                // Where one is in it: a stroke of the pencil along the edge.
                let at = a.to(b, caret.up / most);
                me.dc.DrawLine(point(v(a.x, a.y - long)), point(v(a.x, b.y + long)), me.ink(RULE, 0.22), 2.6, &me.round);
                me.dc.DrawLine(point(at - v(0.0, long)), point(at + v(0.0, long)), me.ink(INK, 0.42), 2.6, &me.round);
            }
            drawn
        })
    }

    /// The sheet itself, cut so large, with lines so far from each other, and
    /// `words` on it.
    #[allow(clippy::too_many_arguments)]
    fn paper(&mut self, tone: Tone, arabic: bool, half: V2, pitch: f32, grip: Option<bool>, to: &Matrix3x2, words: impl FnOnce(&mut Painter) -> Result<()>) -> Result<()> {
        let line = edge(half);
        let shape = self.corners(&line, true)?;
        let dc = self.dc.clone();
        unsafe {
            // Its shadow, softer further out.
            dc.SetTransform(&placed(v(2.0, 5.0), 0.0, v(1.0, 1.0), to));
            for wide in [22.0, 16.0, 11.0, 7.0, 3.5] {
                dc.DrawGeometry(&shape, self.ink(hex(0x2B1C05), 0.045), wide, &self.round);
            }
            dc.FillGeometry(&shape, self.ink(hex(0x2B1C05), 0.20), None);
            dc.SetTransform(to);
            let still = Matrix3x2::identity();
            let paper = self.along(v(-60.0 * half.x / HALF.x, -half.y), v(50.0 * half.x / HALF.x, half.y), &still, &[(0.0, 0xF6C23A), (0.22, 0xFBD251), (0.62, 0xFFE37F), (1.0, 0xF8D152)].map(|(at, c)| (at, tone.of(hex(c)), 1.0)))?;
            dc.FillGeometry(&shape, &paper, None);
            // Lines, and one down the side where it begins.
            for row in 1..=((half.y * 2.0 - 34.0) / pitch) as usize {
                let y = ABOVE - half.y + pitch * row as f32;
                let curl = half.y - 34.0;
                let from = if y > curl { -half.x + 30.0 + (y - curl) * 0.2 } else { -half.x + 5.0 };
                dc.DrawLine(point(v(from, y)), point(v(half.x - 4.0, y)), self.ink(RULE, 0.50), 1.1, None);
            }
            let side = if arabic { half.x - 13.0 } else { -half.x + 13.0 };
            dc.DrawLine(point(v(side, -half.y + 4.0)), point(v(side, if side > 0.0 { half.y - if grip.is_some() { 26.0 } else { 6.0 } } else { half.y - 34.0 })), self.ink(hex(0xD9584A), 0.42), 1.1, None);
            dc.DrawGeometry(&shape, self.ink(tone.of(hex(0xB9831A)), 0.55), 0.9, &self.round);

            words(self)?;
            // Three strokes across the corner that is pulled.
            if let Some(held) = grip {
                for far in [7.0, 12.0, 17.0] {
                    dc.DrawLine(point(v(half.x - 5.5 - far, half.y - 8.5)), point(v(half.x - 5.5, half.y - 8.5 - far)), self.ink(INK, if held { 0.75 } else { 0.34 }), 1.5, &self.round);
                }
            }

            // The corner, rolled over: its shadow on the sheet, and its back.
            let (a, b, tip) = (v(-half.x + 1.5, half.y - 31.0), v(-half.x + 34.0, half.y), v(-half.x + 31.0, half.y - 34.0));
            let roll = |off: V2, more: f32| [a + off, a.to(tip, 0.5) + v(-3.0, -5.0) * more + off, tip + off + v(2.0, -2.0) * more, tip.to(b, 0.5) + v(5.0, 3.0) * more + off, b + off, a.to(b, 0.5) + v(2.0, -2.0) + off];
            for (off, more, dark) in [(v(3.0, -3.0), 1.5, 0.06), (v(2.0, -2.0), 1.3, 0.08), (v(1.0, -1.0), 1.1, 0.10)] {
                let shade = self.through(&roll(off, more), true)?;
                dc.FillGeometry(&shade, self.ink(tone.of(hex(0x6B4405)), dark), None);
            }
            let back = self.through(&roll(v(0.0, 0.0), 1.0), true)?;
            let sheen = self.along(a.to(b, 0.5), tip, &still, &[(0.0, 0xE0A62C), (0.35, 0xFFEFAE), (0.70, 0xFFE58C), (1.0, 0xEDBB43)].map(|(at, c)| (at, tone.of(hex(c)), 1.0)))?;
            dc.FillGeometry(&back, &sheen, None);
        }
        Ok(())
    }

    /// A red one, with its needle at 0; `far` is how much of that is in.
    fn push_pin(&mut self, far: f32, to: &Matrix3x2) -> Result<()> {
        let dc = self.dc.clone();
        unsafe {
            dc.SetTransform(to);
            // It leans to the upper right, towards the light.
            let way = v(0.50, -0.866);
            let foot = way * (13.0 - 7.0 * far);
            if far > 0.5 {
                self.glow(v(5.0, 5.0), v(13.0, 7.5), &[(0.0, hex(0x3B1E00), 0.42), (0.5, hex(0x3B1E00), 0.20), (1.0, hex(0x3B1E00), 0.0)])?;
            }
            dc.DrawLine(point(v(0.0, 0.0)), point(foot), self.ink(hex(0x6E7682), 1.0), 1.9, &self.round);
            dc.DrawLine(point(v(-0.3, 0.0)), point(foot + v(-0.3, 0.0)), self.ink(hex(0xE9EEF4), 1.0), 0.8, &self.round);
            // From its foot to its head: a rim, a waist and a broad end.
            let across = way.side();
            let ring = |k: f32, half: f32| -> Vec<V2> { (0..20).map(|i| { let (s, c) = (i as f32 / 20.0 * std::f32::consts::TAU).sin_cos(); foot + way * (k + s * half * 0.42) + across * (c * half) }).collect() };
            let side = |parts: &[(f32, f32)]| -> Vec<V2> { parts.iter().map(|(k, half)| foot + way * *k + across * *half).chain(parts.iter().rev().map(|(k, half)| foot + way * *k - across * *half)).collect() };
            let still = Matrix3x2::identity();
            let red = [(0.0, hex(0xFF7A6B), 1.0), (0.28, hex(0xEE2F2A), 1.0), (0.70, hex(0xC1121A), 1.0), (1.0, hex(0x7E070F), 1.0)];
            for (points, half) in [(ring(0.0, 8.2), 8.2), (ring(1.8, 8.2), 8.2), (side(&[(2.0, 4.6), (6.0, 3.7), (11.0, 4.2), (13.5, 6.4)]), 6.0), (ring(14.0, 6.8), 6.8), (ring(16.5, 6.8), 6.8)] {
                let shape = self.corners(&points, true)?;
                let left = if across.x < 0.0 { across } else { -across };
                let fill = self.along(foot + left * half, foot - left * half, &still, &red)?;
                dc.FillGeometry(&shape, &fill, None);
            }
            let top = self.corners(&ring(16.5, 5.9), true)?;
            dc.FillGeometry(&top, self.ink(hex(0xF4524A), 1.0), None);
            self.glow(foot + way * 17.2 + v(-1.8, -0.8), v(3.4, 2.0), &[(0.0, hex(0xFFFFFF), 0.95), (0.5, hex(0xFFD9D4), 0.6), (1.0, hex(0xFFD9D4), 0.0)])
        }
    }

    /// Its point is at 0, and it lies back in the hand.
    fn note_pencil(&mut self, to: &Matrix3x2) -> Result<()> {
        unsafe { self.dc.SetTransform(to) };
        let part = |from: f32, till: f32, a: f32, b: f32| vec![v(from, -a), v(till, -b), v(till, b), v(from, a)];
        for (points, color) in [(part(9.0, 40.0, 3.1, 3.1), hex(0x2F9E77)), (vec![v(9.0, -3.1), v(40.0, -3.1), v(40.0, -1.1), v(9.0, -1.1)], hex(0x62C9A2)), (part(2.6, 9.0, 0.9, 3.1), hex(0xF0CFA0)), (part(0.0, 2.8, 0.2, 1.0), hex(0x2C2F3A)), (part(40.0, 43.0, 3.1, 3.1), hex(0xC9CFD8)), (part(43.0, 48.0, 3.0, 2.6), hex(0xF2828F))] {
            let shape = self.corners(&points, true)?;
            unsafe { self.dc.FillGeometry(&shape, self.ink(color, 1.0), None) };
        }
        Ok(())
    }

    /// The sheet and what is before it: this comes after the creature and all
    /// that is around it, as its hands are in front again.
    pub fn over(&mut self, doll: &Doll, s: &Sight, view: &Matrix3x2) -> Result<()> {
        let Some((Show::Note(n), t)) = s.show else { return Ok(()) };
        if t < 0.12 {
            return Ok(());
        }
        let t = note::at(n, t);
        let sheet = note::sheet(n, t);
        let to = |at: V2, turn: f32, by: f32| placed(at, turn, v(by, by), view);
        self.yellow(n, t, &to(sheet.at, sheet.turn, sheet.by))?;
        let pin = note::pin(n, t);
        if let Some((at, far)) = pin {
            self.push_pin(far, &to(at, sheet.turn, note::PINNED))?;
        }
        if (0.7..6.75).contains(&t) && !sayings::is_told(n) {
            let tip = note::pencil(n, t).map_or(v(0.0, 0.0), |p| p.at);
            let up = 1.0 - smooth(0.7, 0.95, t) * smooth(6.75, 6.4, t);
            let hand = crate::body::figure::hand(1, &s.pose).times(s.pose.size);
            // It lies in the hand, wherever that is.
            let at = sheet.on(tip).to(hand + v(-7.0, 1.0), up);
            let way = hand + v(-4.5, -5.5) - at;
            self.note_pencil(&to(at, way.y.atan2(way.x), 0.62))?;
        }
        // A star where it went in.
        let past = t - STICKS;
        if (0.0..0.5).contains(&past) {
            for i in 0..5 {
                let (sin, cos) = (-std::f32::consts::PI * (0.05 + 0.225 * i as f32)).sin_cos();
                let at = sheet.on(PIN) + v(cos, sin) * (9.0 + 26.0 * (1.0 - (-past * 8.0).exp()));
                self.star(at, 3.0 * smooth(0.5, 0.1, past), past * 4.0 + i as f32, smooth(0.5, 0.2, past), view)?;
            }
        }
        let (hands, arm) = (note::before(t), note::arm_before(t));
        self.parts(doll, &s.pose, view, |part| match part {
            Part::Hand(i) => hands.get(i).is_some_and(|b| *b),
            Part::Arm(1) => arm,
            _ => false,
        })
    }
}

/// The sheet as it hangs there, `wide` pixels from side to side, and where in
/// the picture the point of the pin is.
pub fn hanging(painter: &mut Painter, n: u16, wide: f32) -> Result<(Picture, V2)> {
    hung(painter, HALF, wide / (HALF.x * 2.0), v(0.0, 0.0), |p, to| p.yellow(n, f32::INFINITY, to))
}

/// The same with what the person wrote, `by` pixels for one of its lengths.
/// While they do, so many pixels more are left on both sides and below, and
/// `more` is drawn there.
pub fn letter(painter: &mut Painter, letter: &Letter, tone: Tone, caret: Caret, by: f32, room: V2, more: impl FnOnce(&mut Painter) -> Result<()>) -> Result<(Picture, V2)> {
    hung(painter, letter.half, by, room, |p, to| p.letter(letter, tone, caret, to).and_then(|_| more(p)))
}

/// From a point of the picture of a sheet to that of the sheet, in its own lengths.
pub fn on_sheet(p: V2, half: V2, by: f32) -> V2 {
    ((p - room(half, by) * 0.5) * (1.0 / by)).turned(-ASKEW)
}

/// Any that can draw, for somebody who has nothing to draw with yet.
pub fn painter() -> Result<Painter> {
    Painter::new(&Gpu::new(false).or_else(|_| Gpu::new(true))?)
}

fn hung(painter: &mut Painter, half: V2, by: f32, more: V2, draw: impl FnOnce(&mut Painter, &Matrix3x2) -> Result<()>) -> Result<(Picture, V2)> {
    // Near the upper edge, however long the sheet is.
    let pin = v(PIN.x, HALF.y + PIN.y - half.y);
    let all = room(half, by);
    let half = all * 0.5 + v(more.x, 0.0);
    let size = ((half.x * 2.0).ceil() as u32, (all.y + more.y).ceil() as u32);
    let to = placed(half, ASKEW, v(by, by), &Matrix3x2::identity());
    let picture = take(painter, size.0, size.1, |p| {
        draw(p, &to)?;
        p.push_pin(1.0, &placed(half + pin.turned(ASKEW) * by, ASKEW, v(by, by), &Matrix3x2::identity()))
    })?;
    Ok((picture, half + pin.turned(ASKEW) * by))
}

/// The same by somebody who has nothing to draw with yet.
pub fn hanging_alone(n: u16, wide: f32) -> Result<(Picture, V2)> {
    hanging(&mut painter()?, n, wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All of them on one sheet, for the eye: MM_OUT is the folder.
    #[test]
    fn each_of_them_can_be_read() {
        let mut painter = Painter::new(&Gpu::new(false).or_else(|_| Gpu::new(true)).unwrap()).unwrap();
        let across = 8;
        let (mut all, mut size) = (Vec::new(), (0, 0));
        for n in 0..sayings::ALL.len() as u16 {
            let (one, pin) = hanging(&mut painter, n, 260.0).unwrap();
            // The pin is red, and the sheet is where it was said.
            assert!(pin.x > 0.0 && pin.y > 0.0 && pin.y < one.height as f32 / 3.0);
            for l in &painter.script.as_ref().unwrap().lines {
                assert!(l.wide <= if l.row == note::LAST { 169.0 } else { 213.0 }, "{n}: {}", l.wide);
            }
            size = (one.width, one.height);
            all.push(one);
        }
        if let Ok(to) = std::env::var("MM_OUT") {
            let (w, h) = size;
            let rows = (all.len() as u32).div_ceil(across);
            let mut sheet = Picture { width: w * across, height: h * rows, pixels: vec![255; (w * across * h * rows * 4) as usize] };
            for (n, one) in all.iter().enumerate() {
                let (x, y) = (n as u32 % across * w, n as u32 / across * h);
                for row in 0..h {
                    for col in 0..w {
                        let (from, at) = (((row * w + col) * 4) as usize, (((y + row) * w * across + x + col) * 4) as usize);
                        let a = one.pixels[from + 3] as u32;
                        for c in 0..3 {
                            sheet.pixels[at + c] = (one.pixels[from + c] as u32 + 235 * (255 - a) / 255).min(255) as u8;
                        }
                    }
                }
            }
            sheet.save(std::path::Path::new(&format!("{to}/notes.png"))).unwrap();
        }
    }

    #[test]
    fn little_pictures_are_as_large_as_their_row() {
        let found = |text: &str| pictures(&text.encode_utf16().collect::<Vec<_>>()).iter().map(|r| (r.startPosition, r.length)).collect::<Vec<_>>();
        assert_eq!(found("ab 💊💊 c ❤\u{FE0F}"), [(3, 4), (10, 2)]);
        assert_eq!((found("☐ خبز"), found("☑ milk")), (vec![], vec![]));
        let text: Vec<u16> = "دواء 💊".encode_utf16().collect();
        let letter = Letter::new(&text, true, &Cut::default()).unwrap();
        let size = |at: u32| {
            let mut size = 0.0;
            unsafe { letter.words.GetFontSize(at, &mut size, None) }.unwrap();
            size
        };
        assert!(size(5) <= letter.pitch * 0.68 + 0.01 && size(0) > size(5), "{} {}", size(0), size(5));
    }

    #[test]
    fn a_long_one_is_rolled_and_a_long_sheet_has_more_lines() {
        let text: Vec<u16> = (1..=12).map(|n| format!("☐ number {n}")).collect::<Vec<_>>().join("\n").encode_utf16().collect();
        let usual = Cut::default();
        let lay = |cut: &Cut| Letter::new(&text, false, cut).unwrap();
        let one = lay(&usual);
        assert_eq!((one.seen, one.lines, one.most()), (4, 12, 8));
        // Its letters are as large as those of a short one.
        assert_eq!(one.pitch, PITCH);
        let long = lay(&Cut { high: 164.0, ..usual });
        assert_eq!((long.seen, long.pitch), (8, PITCH));
        assert_eq!(lay(&Cut { letters: 0.6, ..usual }).seen, 7);
        // The caret takes it along, and no further than needed.
        let end = text.len() as u32;
        assert_eq!((one.follow(end, 0.0), one.follow(end, 8.0), one.follow(0, 5.0), one.follow(0, 0.0)), (8.0, 8.0, 0.0, 0.0));
        // The first box that is seen is another one then.
        let first = v(-101.0, one.corner.y + PITCH * 0.6);
        assert_eq!(one.box_at(&text, first, 0.0), Some(0));
        let third = lines(&text).nth(2).unwrap().0;
        assert_eq!(one.box_at(&text, first, 2.0), Some(third));
        assert_eq!(one.box_at(&text, first - v(0.0, PITCH), 2.0), None);
        assert!((one.rolled(1e4) > 8.0) && one.on_mark(v(113.0, 0.0)) && !one.on_mark(v(90.0, 0.0)));
        let short = Letter::new(&text[..10], false, &usual).unwrap();
        assert!(short.most() == 0 && !short.on_mark(v(113.0, 0.0)));
        assert_eq!((pulls(v(-100.0, 90.0), HALF), pulls(v(112.0, 92.0), HALF), pulls(v(0.0, 95.0), HALF)), (Some(-1.0), Some(1.0), None));
        assert!(Cut { wide: f32::NAN, high: 9000.0, letters: 0.0, size: 2.0 }.fit() == Cut { wide: HALF.x, high: 320.0, letters: 0.6, size: 1.5 });
        assert_eq!((Cut::next(&Cut::SIZES, 1.0, false), Cut::next(&Cut::SIZES, 1.5, true), Cut::next(&Cut::LETTERS, 1.0, true)), (0.9, 1.5, 1.15));
    }
}
