//! A yellow sheet for the person to write on. Windows' own field has the
//! keyboard, so that every language, the clipboard and undoing work as they
//! do everywhere; nobody sees that one, and what is in it is drawn here.
use super::film::{hand, inside, pointer, points, pulling, turned, under, Film, Roll};
use crate::color::{hex, Rgb};
use crate::draw::note::{is_arabic, is_box, letter, on_sheet, painter, pulls, room, Caret, Cut, Letter, Tone, BOX, TICK};
use crate::draw::painter::{point, Painter};
use crate::draw::picture::Picture;
use crate::body::note::{ASKEW, HALF, PIN};
use crate::geom::{v, V2};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::UI::Controls::{EM_GETSEL, EM_REPLACESEL, EM_SETLIMITTEXT, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Matrix3x2;

const LEAVE: u32 = WM_APP + 1;
const FRONT: u32 = WM_APP + 2;
/// The pointer has left the window; the headers have this among the controls.
const WM_MOUSELEAVE: u32 = 0x02A3;
/// How large it is while one writes and once it hangs there, from side to side
/// at 100%, and the room for the buttons.
const WIDE: f32 = 380.0;
pub const HANGS: f32 = 260.0;
const BELOW: f32 = 86.0;
/// From the row with the colors to the one below it.
const NEXT: f32 = 40.0;
const BUTTON: f32 = 34.0;
/// More than that is no note anymore.
const MOST: usize = 2000;
const BLINK: Duration = Duration::from_millis(530);

/// What has become of it.
pub enum Answer {
    /// What was written, the sheet as it will hang there, where in that its
    /// pin is, and where the pin goes on the desktop.
    Pin { what: What, picture: Picture, pin: V2, at: V2 },
    /// The one it was about shall be gone.
    Remove,
    /// All stays as it was.
    Cancel,
}

/// What is on a sheet, and how that looks where it hangs.
#[derive(Clone, Debug, PartialEq)]
pub struct What {
    pub text: String,
    pub tone: Tone,
    pub cut: Cut,
    /// The language of the program, for a sheet without a word.
    pub arabic: bool,
    /// Of the screen; 1 is 100%.
    pub scale: f32,
}

impl What {
    /// How many pixels one length of the sheet is while it hangs.
    pub fn by(&self) -> f32 {
        HANGS * self.scale * self.cut.size / (HALF.x * 2.0)
    }

    pub fn letter(&self) -> Result<Letter> {
        Letter::new(&self.text.encode_utf16().collect::<Vec<_>>(), is_arabic(&self.text, self.arabic), &self.cut)
    }

    /// As it hangs there, rolled so many lines, and where its pin is.
    pub fn drawn(&self, painter: &mut Painter, letter: &Letter, up: f32) -> Result<(Picture, V2)> {
        self::letter(painter, letter, self.tone, Caret { up, ..Caret::default() }, self.by(), v(0.0, 0.0), |_| Ok(()))
    }

    /// What is on it after a click at this point of the sheet, if that was on
    /// one of its boxes.
    pub fn ticked(&self, p: V2, up: f32) -> Option<String> {
        let mut all: Vec<u16> = self.text.encode_utf16().collect();
        let n = self.letter().ok()?.box_at(&all, p, up)?;
        all[n] = other(all[n]);
        Some(String::from_utf16_lossy(&all))
    }

    /// From its pin to its middle, in pixels.
    pub fn below(&self) -> V2 {
        v(-PIN.x, self.cut.high - HALF.y - PIN.y) * self.by()
    }
}

/// With a corner pulled so far, in pixels; `side` says which, and the screen
/// is so large. The pin stays where it is, between both sides.
pub fn pulled(cut: Cut, off: V2, side: f32, by: f32, screen: V2) -> Cut {
    let off = off.turned(-ASKEW) * (1.0 / by);
    let new = Cut { wide: cut.wide + off.x * side, high: cut.high + off.y / 2.0, ..cut }.fit();
    let most = screen * (0.5 / by) - v(36.0, 40.0);
    Cut { wide: new.wide.min(most.x.max(HALF.x)), high: new.high.min(most.y.max(HALF.y)), ..new }
}

/// The sheet goes when this does.
pub struct Writer {
    window: Arc<AtomicIsize>,
    gone: Arc<AtomicBool>,
}

impl Writer {
    /// About the middle of the sheet `at`. With `known` it hung there before,
    /// and can be taken down.
    pub fn new(what: What, known: bool, at: V2, tell: impl Fn(Answer) + Send + 'static) -> Writer {
        let (window, gone) = (Arc::new(AtomicIsize::new(0)), Arc::new(AtomicBool::new(false)));
        let its = (window.clone(), gone.clone());
        let run = move || {
            let answer = Page::new(what, known, at).and_then(|mut page| {
                its.0.store(page.film.window.0 as isize, SeqCst);
                if its.1.load(SeqCst) {
                    return Ok(None);
                }
                let answer = page.run();
                its.0.store(0, SeqCst);
                answer
            });
            tell(answer.ok().flatten().unwrap_or(Answer::Cancel));
        };
        let _ = std::thread::Builder::new().name("mishmish-paper".into()).spawn(run);
        Writer { window, gone }
    }

    fn tell(&self, message: u32) {
        let window = self.window.load(SeqCst);
        if window != 0 {
            let _ = unsafe { PostMessageW(Some(HWND(window as _)), message, WPARAM(0), LPARAM(0)) };
        }
    }

    pub fn front(&self) {
        self.tell(FRONT);
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.gone.store(true, SeqCst);
        self.tell(LEAVE);
    }
}

thread_local! {
    static TOLD: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn told(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            SetCapture(window);
        }
        WM_LBUTTONUP => {
            // Before the capture ends: that is told as well.
            TOLD.with_borrow_mut(|all| all.push(message));
            let _ = ReleaseCapture();
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let mut leave = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut leave);
        }
        // The field within has the keyboard, not the window around it.
        WM_SETFOCUS => {
            if let Ok(field) = GetWindow(window, GW_CHILD) {
                let _ = SetFocus(Some(field));
            }
            return LRESULT(0);
        }
        WM_SETCURSOR => return points(),
        WM_CAPTURECHANGED | WM_MOUSELEAVE | LEAVE | FRONT => {}
        WM_CLOSE => {
            TOLD.with_borrow_mut(|all| all.push(LEAVE));
            return LRESULT(0);
        }
        WM_DPICHANGED | WM_ERASEBKGND => return LRESULT(0),
        _ => return DefWindowProcW(window, message, w, l),
    }
    TOLD.with_borrow_mut(|all| all.push(message));
    LRESULT(0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Pin,
    Cancel,
    Remove,
    Tone(Tone),
    /// A box before each line, or none anymore.
    List,
    /// The letters larger, or smaller.
    Letters(bool),
    /// The whole sheet.
    Size(bool),
}

struct Button {
    act: Act,
    /// None on a color.
    words: Option<IDWriteTextLayout>,
    /// Left, top, right and bottom, from the middle right below the sheet.
    at: [f32; 4],
}

/// The words of a button, with how wide they are.
fn words(text: &str, size: f32, arabic: bool) -> Result<(IDWriteTextLayout, f32)> {
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let format = factory.CreateTextFormat(w!("Segoe UI"), None, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!(""))?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        format.SetReadingDirection(if arabic { DWRITE_READING_DIRECTION_RIGHT_TO_LEFT } else { DWRITE_READING_DIRECTION_LEFT_TO_RIGHT })?;
        let words = factory.CreateTextLayout(&text.encode_utf16().collect::<Vec<_>>(), &format, 2000.0, 200.0)?;
        let mut m = DWRITE_TEXT_METRICS::default();
        words.GetMetrics(&mut m)?;
        words.SetMaxWidth(m.width)?;
        words.SetMaxHeight(m.height)?;
        Ok((words, m.width))
    }
}

/// The colors and the list, right below the sheet; and what ends it with the
/// sizes, below that.
fn buttons(arabic: bool, known: bool, k: f32) -> Result<Vec<Button>> {
    let mut all = tools(arabic, k)?;
    all.extend(ends(arabic, known, NEXT * k, k)?);
    Ok(all)
}

/// How wide a row can be without leaving the picture, from the middle.
fn reach(all: &[Button]) -> f32 {
    all.iter().map(|b| b.at[2].max(-b.at[0])).fold(0.0, f32::max)
}

fn tools(arabic: bool, k: f32) -> Result<Vec<Button>> {
    let dot = BUTTON * k;
    let mut row: Vec<Button> = Tone::ALL.map(|tone| Button { act: Act::Tone(tone), words: None, at: [0.0, 0.0, dot, dot] }).into();
    let (words, long) = words(if arabic { "قائمة مهام" } else { "To-do list" }, 14.0 * k, arabic)?;
    row.push(Button { act: Act::List, words: Some(words), at: [0.0, 0.0, long + 32.0 * k, dot] });
    if arabic {
        row.reverse();
    }
    place(&mut row, |_, _| 3.0 * k);
    Ok(row)
}

/// Beside each other, about the middle, with that much between two of them.
fn place(row: &mut [Button], gap: impl Fn(Act, Act) -> f32) {
    let mut x = 0.0;
    for i in 0..row.len() {
        if i > 0 {
            x += gap(row[i - 1].act, row[i].act);
        }
        let long = row[i].at[2];
        (row[i].at[0], row[i].at[2]) = (x, x + long);
        x += long;
    }
    row.iter_mut().for_each(|b| (b.at[0], b.at[2]) = (b.at[0] - x / 2.0, b.at[2] - x / 2.0));
}

/// The first one where the reading starts.
fn ends(arabic: bool, known: bool, top: f32, k: f32) -> Result<Vec<Button>> {
    let mut all = vec![(Act::Pin, if arabic { "علّقها" } else { "Pin it" })];
    if known {
        all.push((Act::Remove, if arabic { "أزلها" } else { "Take it down" }));
    }
    all.push((Act::Cancel, if arabic { "إلغاء" } else { "Cancel" }));
    let mut row = all.into_iter().map(|(act, text)| words(text, 14.0 * k, arabic).map(|(words, long)| Button { act, words: Some(words), at: [0.0, top, long + 32.0 * k, top + BUTTON * k] })).collect::<Result<Vec<_>>>()?;
    let dot = [0.0, top, BUTTON * k, top + BUTTON * k];
    for larger in [false, true] {
        let (words, _) = words(if arabic { "أ" } else { "A" }, if larger { 18.0 } else { 12.0 } * k, arabic)?;
        row.push(Button { act: Act::Letters(larger), words: Some(words), at: dot });
    }
    row.extend([false, true].map(|larger| Button { act: Act::Size(larger), words: None, at: dot }));
    if arabic {
        row.reverse();
    }
    place(&mut row, |a, b| match (a, b) {
        (Act::Letters(_), Act::Letters(_)) | (Act::Size(_), Act::Size(_)) => 2.0 * k,
        _ => 8.0 * k,
    });
    Ok(row)
}

const DARK: Rgb = hex(0x1B1A20);
const LIGHT: Rgb = hex(0xFFFFFF);
const YELLOW: Rgb = hex(0xFBD251);

impl Button {
    fn has(&self, p: V2) -> bool {
        let [l, t, r, b] = self.at;
        (l..r).contains(&p.x) && (t..b).contains(&p.y)
    }

    /// `on` is the color of the sheet, `from` the middle right below it; one that
    /// can't do any more is not `able`.
    fn draw(&self, p: &Painter, near: bool, on: Tone, from: V2, able: bool) {
        let near = near && able;
        let solid = if able { 1.0 } else { 0.45 };
        let [left, top, right, bottom] = self.at;
        let round = (bottom - top) / 2.0;
        let shape = D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left, top, right, bottom }, radiusX: round, radiusY: round };
        let first = self.act == Act::Pin;
        let (back, ink) = if first { (YELLOW, DARK) } else { (DARK, LIGHT) };
        unsafe {
            p.dc.SetTransform(&Matrix3x2::translation(from.x, from.y));
            if let Act::Size(larger) = self.act {
                // A small sheet or a large one, of the same paper.
                let (middle, k) = (v(left + right, top + bottom) * 0.5, round / 17.0);
                let half = v(1.2, 1.0) * if larger { 7.4 * k } else { 4.6 * k };
                let (a, b) = (middle - half, middle + half);
                let sheet = D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: a.x, top: a.y, right: b.x, bottom: b.y }, radiusX: 1.6 * k, radiusY: 1.6 * k };
                p.dc.FillRoundedRectangle(&shape, p.ink(DARK, 0.96));
                if near {
                    p.dc.FillRoundedRectangle(&shape, p.ink(LIGHT, 0.14));
                }
                p.dc.FillRoundedRectangle(&sheet, p.ink(on.of(YELLOW), solid));
                let r = if larger { 2.0 * k } else { 1.5 * k };
                p.dc.FillEllipse(&D2D1_ELLIPSE { point: point(v(middle.x, a.y + r)), radiusX: r, radiusY: r }, p.ink(hex(0xE02B2B), solid));
            }
            if let Act::Tone(tone) = self.act {
                let disc = |by: f32| D2D1_ELLIPSE { point: point(v(left + right, top + bottom) * 0.5), radiusX: round * by, radiusY: round * by };
                // The one it has now has a ring around it.
                p.dc.FillEllipse(&disc(if tone == on || near { 0.86 } else { 0.72 }), p.ink(if tone == on { LIGHT } else { DARK }, 0.96));
                p.dc.FillEllipse(&disc(if tone == on { 0.70 } else { 0.64 }), p.ink(tone.of(YELLOW), 1.0));
                if tone == on {
                    p.dc.DrawEllipse(&disc(0.86), p.ink(DARK, 0.85), round * 0.10, None);
                }
            }
            let Some(words) = &self.words else { return };
            let mut m = DWRITE_TEXT_METRICS::default();
            let _ = words.GetMetrics(&mut m);
            p.dc.FillRoundedRectangle(&shape, p.ink(back, 0.96));
            if near {
                p.dc.FillRoundedRectangle(&shape, p.ink(LIGHT, if first { 0.35 } else { 0.14 }));
            }
            p.dc.DrawTextLayout(point(v((left + right - m.width) / 2.0, (top + bottom - m.height) / 2.0)), words, p.ink(ink, solid), D2D1_DRAW_TEXT_OPTIONS_NONE);
        }
    }
}

/// What the hand has taken: all of it, a corner, or the mark at its side.
enum Taken {
    /// Where it was taken, where its corner was then, and whether it moved.
    All(V2, V2, bool),
    Corner(V2, Cut, f32),
    Mark(V2, f32),
}

struct Page {
    film: Film,
    field: HWND,
    painter: Painter,
    letter: Letter,
    /// Its text is the one of before; what is in the field, and on the sheet, is `text`.
    what: What,
    text: Vec<u16>,
    known: bool,
    /// The size of the picture, how much of that is beside the sheet on each
    /// side, and where its pin is.
    size: V2,
    aside: f32,
    pin: V2,
    corner: V2,
    buttons: Vec<Button>,
    near: Option<Act>,
    /// The pointer is on a corner that can be pulled.
    pulls: bool,
    /// What is chosen, and since when the caret stands there.
    chosen: (u32, u32),
    since: Instant,
    roll: Roll,
    /// What the wheel has turned with Ctrl, until that is a whole notch.
    turned: f32,
    hand: Option<Taken>,
}

/// How many pixels one length of the sheet is while one writes on it.
fn by(what: &What) -> f32 {
    what.by() * WIDE / HANGS
}

/// The room beside the sheet and below it, for the buttons.
fn free(what: &What, buttons: &[Button]) -> V2 {
    v((reach(buttons) + 6.0 * what.scale - room(what.cut.half(), by(what)).x / 2.0).max(0.0).ceil(), BELOW * what.scale)
}

/// Where the buttons are in a picture of this size.
fn foot(what: &What, size: V2) -> V2 {
    v(size.x / 2.0, size.y - (BELOW - 4.0) * what.scale)
}

impl Page {
    fn new(what: What, known: bool, at: V2) -> Result<Page> {
        let mut painter = painter()?;
        let on = under(at);
        let what = What { scale: on.scale, ..what };
        let text: Vec<u16> = what.text.replace("\r\n", "\n").replace('\n', "\r\n").encode_utf16().collect();
        let letter = Letter::new(&text, is_arabic(&what.text, what.arabic), &what.cut)?;
        let buttons = buttons(what.arabic, known, what.scale)?;
        let free = free(&what, &buttons);
        let (first, pin) = self::letter(&mut painter, &letter, what.tone, Caret::default(), by(&what), free, |_| Ok(()))?;
        let size = v(first.width as f32, first.height as f32);
        let sheet = v(size.x, size.y - free.y);
        let corner = inside(&on.all, at - sheet * 0.5, size);
        let film = Film::new(w!("Mishmish.Paper"), told, true, corner, (first.width, first.height))?;
        let long = text.len() as u32;
        let how = WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_AUTOHSCROLL | ES_WANTRETURN) as u32);
        // In the middle, where a window that helps to write would come up.
        let field = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), PCWSTR::null(), how, sheet.x as i32 / 2, sheet.y as i32 / 2, 1, 1, Some(film.window), None, None, None)? };
        unsafe { SendMessageW(field, EM_SETLIMITTEXT, Some(WPARAM(MOST)), None) };
        let mut page = Page { film, field, painter, letter, what, text, known, size, aside: free.x, pin, corner, buttons, near: None, pulls: false, chosen: (long, long), since: Instant::now(), roll: Roll::default(), turned: 0.0, hand: None };
        page.roll.set(page.letter.follow(long, 0.0), page.letter.most());
        page.put();
        page.draw()?;
        unsafe {
            // A test leaves the keyboard to the person.
            let _ = ShowWindow(page.film.window, if cfg!(test) { SW_SHOWNOACTIVATE } else { SW_SHOW });
        }
        #[cfg(not(test))]
        page.front();
        Ok(page)
    }

    fn front(&self) {
        unsafe {
            let _ = SetForegroundWindow(self.film.window);
            let _ = SetFocus(Some(self.field));
        }
    }

    /// Puts what is on the sheet into the field, as it was.
    fn put(&self) {
        let text: Vec<u16> = self.text.iter().copied().chain([0]).collect();
        unsafe {
            let _ = SetWindowTextW(self.field, PCWSTR(text.as_ptr()));
        }
        self.turn();
        self.choose(self.chosen);
    }

    /// The keys to the left and to the right go the way it is read.
    fn turn(&self) {
        unsafe {
            let (now, rtl) = (GetWindowLongPtrW(self.field, GWL_EXSTYLE), WS_EX_RTLREADING.0 as isize);
            let new = if is_arabic(&String::from_utf16_lossy(&self.text), self.what.arabic) { now | rtl } else { now & !rtl };
            if new != now {
                SetWindowLongPtrW(self.field, GWL_EXSTYLE, new);
            }
        }
    }

    fn choose(&self, (from, to): (u32, u32)) {
        unsafe { SendMessageW(self.field, EM_SETSEL, Some(WPARAM(from as usize)), Some(LPARAM(to as isize))) };
    }

    /// What is in the field just now, and what is chosen of it.
    fn typed(&self) -> (Vec<u16>, u32, u32) {
        let mut text = vec![0u16; unsafe { GetWindowTextLengthW(self.field) } as usize + 2];
        let long = unsafe { GetWindowTextW(self.field, &mut text) } as usize;
        text.truncate(long);
        let (mut from, mut to) = (0u32, 0u32);
        unsafe { SendMessageW(self.field, EM_GETSEL, Some(WPARAM(&raw mut from as usize)), Some(LPARAM(&raw mut to as isize))) };
        (text, from, to)
    }

    /// Puts this there instead, as if it was typed: it can be undone.
    fn instead(&self, (from, to): (usize, usize), new: &[u16]) {
        self.choose((from as u32, to as u32));
        let new: Vec<u16> = new.iter().copied().chain([0]).collect();
        unsafe { SendMessageW(self.field, EM_REPLACESEL, Some(WPARAM(1)), Some(LPARAM(new.as_ptr() as isize))) };
    }

    /// A new line of a list has a box as well; an empty one ends the list.
    fn next(&self) -> bool {
        let (text, from, to) = self.typed();
        let (from, to) = (from as usize, to as usize);
        let begins = text[..from].iter().rposition(|c| *c == 10).map_or(0, |n| n + 1);
        if from < begins + 2 || !is_box(text[begins]) {
            return false;
        }
        if text[begins + 1..from].iter().all(|c| *c == 32) {
            self.instead((begins, to), &[]);
        } else {
            self.instead((from, to), &[13, 10, BOX, 32]);
        }
        true
    }

    /// What was typed since then. The sheet is rolled to where that is.
    fn read(&mut self) -> Result<bool> {
        let (text, from, to) = self.typed();
        if text != self.text {
            self.text = text;
            self.lay()?;
            self.turn();
        } else if (from, to) == self.chosen {
            return Ok(false);
        }
        // The end that moves is the one that is looked at.
        let end = if to == self.chosen.1 && from != self.chosen.0 { from } else { to };
        self.chosen = (from, to);
        self.roll.to(self.letter.follow(end, self.roll.aim()), self.letter.most());
        self.since = Instant::now();
        Ok(true)
    }

    fn lay(&mut self) -> Result<()> {
        self.letter = Letter::new(&self.text, is_arabic(&String::from_utf16_lossy(&self.text), self.what.arabic), &self.what.cut)?;
        Ok(())
    }

    /// Cut anew. The pin stays where it is, or the buttons do, for one that is
    /// clicked again and again.
    fn cut(&mut self, cut: Cut, buttons: bool) -> Result<()> {
        if cut == self.what.cut {
            return Ok(());
        }
        let stays = |me: &Page| me.corner + if buttons { foot(&me.what, me.size) } else { me.pin };
        let was = stays(self);
        self.what.cut = cut;
        self.lay()?;
        self.roll.set(self.roll.aim(), self.letter.most());
        self.draw()?;
        self.corner += was - stays(self);
        self.film.show(self.corner, 1.0)
    }

    /// All of it is on the screen again.
    fn back(&mut self) -> Result<()> {
        self.corner = inside(&under(self.corner + self.pin).all, self.corner, self.size);
        self.film.show(self.corner, 1.0)
    }

    /// From a point of the picture to that of the sheet.
    fn on(&self, p: V2) -> V2 {
        on_sheet(p - v(self.aside, 0.0), self.what.cut.half(), by(&self.what))
    }

    /// Whether there is a next size that way.
    fn able(cut: &Cut, act: Act) -> bool {
        match act {
            Act::Letters(up) => Cut::next(&Cut::LETTERS, cut.letters, up) != cut.letters,
            Act::Size(up) => Cut::next(&Cut::SIZES, cut.size, up) != cut.size,
            _ => true,
        }
    }

    /// Whether the caret is seen now, and until when.
    fn blinks(&self) -> (bool, Duration) {
        let gone = self.since.elapsed();
        let n = gone.as_millis() / BLINK.as_millis();
        (n % 2 == 0, BLINK * (n as u32 + 1) - gone)
    }

    fn draw(&mut self) -> Result<()> {
        let pulled = self.pulls || matches!(self.hand, Some(Taken::Corner(..)));
        let caret = Caret { from: self.chosen.0, to: self.chosen.1, on: self.blinks().0, up: self.roll.now, grip: Some(pulled) };
        let (buttons, near, tone, cut) = (&self.buttons, self.near, self.what.tone, self.what.cut);
        let free = free(&self.what, buttons);
        let from = foot(&self.what, v((room(cut.half(), by(&self.what)).x + free.x * 2.0).ceil(), (room(cut.half(), by(&self.what)).y + free.y).ceil()));
        let (picture, pin) = letter(&mut self.painter, &self.letter, tone, caret, by(&self.what), free, |p| {
            buttons.iter().for_each(|b| b.draw(p, near == Some(b.act), tone, from, Self::able(&cut, b.act)));
            Ok(())
        })?;
        self.film.resize((picture.width, picture.height))?;
        self.film.pixels().copy_from_slice(&picture.pixels);
        (self.size, self.aside, self.pin) = (v(picture.width as f32, picture.height as f32), free.x, pin);
        Ok(())
    }

    fn show(&mut self) -> Result<()> {
        self.draw()?;
        self.film.show(self.corner, 1.0)
    }

    fn button(&self, p: V2) -> Option<Act> {
        let p = p - foot(&self.what, self.size);
        self.buttons.iter().find(|b| b.has(p)).map(|b| b.act)
    }

    fn key(&self, key: u16) -> Option<Option<Act>> {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        match VIRTUAL_KEY(key) {
            VK_ESCAPE => Some(Some(Act::Cancel)),
            VK_RETURN if ctrl => Some(Some(Act::Pin)),
            VK_RETURN if self.next() => Some(None),
            VK_OEM_PLUS | VK_ADD if ctrl => Some(Some(Act::Letters(true))),
            VK_OEM_MINUS | VK_SUBTRACT if ctrl => Some(Some(Act::Letters(false))),
            VK_A if ctrl => {
                self.choose((0, self.text.len() as u32));
                Some(None)
            }
            _ => None,
        }
    }

    fn done(&mut self, act: Act) -> Result<Option<Answer>> {
        let text = String::from_utf16_lossy(&self.text).replace("\r\n", "\n").trim_end().to_owned();
        Ok(Some(match act {
            Act::Cancel => Answer::Cancel,
            Act::Remove => Answer::Remove,
            Act::Tone(tone) => {
                self.what.tone = tone;
                return Ok(None);
            }
            Act::Letters(up) => {
                let cut = self.what.cut;
                self.cut(Cut { letters: Cut::next(&Cut::LETTERS, cut.letters, up), ..cut }, false)?;
                self.roll.set(self.letter.follow(self.chosen.1, self.roll.aim()), self.letter.most());
                return Ok(None);
            }
            Act::Size(up) => {
                let cut = self.what.cut;
                self.cut(Cut { size: Cut::next(&Cut::SIZES, cut.size, up), ..cut }, true)?;
                self.back()?;
                return Ok(None);
            }
            Act::List => {
                let new = listed(&self.text);
                self.instead((0, self.text.len()), &new);
                return Ok(None);
            }
            // Nothing is on it: then there is nothing to pin.
            Act::Pin if text.encode_utf16().all(|c| is_box(c) || c <= 32) => if self.known { Answer::Remove } else { Answer::Cancel },
            Act::Pin => {
                let what = What { text, ..self.what.clone() };
                let letter = what.letter()?;
                let (picture, pin) = what.drawn(&mut self.painter, &letter, 0.0)?;
                let middle = self.corner + v(self.size.x, self.size.y - BELOW * what.scale) * 0.5;
                let at = middle - v(picture.width as f32, picture.height as f32) * 0.5 + pin;
                Answer::Pin { what, picture, pin, at }
            }
        }))
    }

    /// Until somebody is done with it. None if it was told to go.
    fn run(&mut self) -> Result<Option<Answer>> {
        let mut shown = true;
        loop {
            unsafe { MsgWaitForMultipleObjectsEx(None, if self.roll.moves() { 15 } else { self.blinks().1.as_millis() as u32 + 1 }, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
            let mut message = MSG::default();
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                // Whichever window it was for: the field would take it otherwise.
                if message.message == WM_MOUSEWHEEL {
                    let (notches, ctrl) = turned(message.wParam.0);
                    if ctrl {
                        self.turned += notches;
                        if self.turned.abs() >= 1.0 {
                            self.done(Act::Size(self.turned > 0.0))?;
                            self.turned = 0.0;
                        }
                    } else {
                        self.roll.wheel(notches, self.letter.most());
                    }
                    continue;
                }
                if message.message == WM_KEYDOWN {
                    match self.key(message.wParam.0 as u16) {
                        Some(Some(act)) => {
                            self.read()?;
                            if let Some(answer) = self.done(act)? {
                                return Ok(Some(answer));
                            }
                        }
                        Some(None) => continue,
                        None => {}
                    }
                }
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            let mut new = self.read()?;
            // However often the corner was pulled meanwhile, it is drawn once.
            let mut pull = None;
            for message in TOLD.take() {
                let p = hand() - self.corner;
                match message {
                    LEAVE => return Ok(None),
                    FRONT => self.front(),
                    WM_LBUTTONDOWN => {
                        let on = self.on(p);
                        self.hand = Some(match pulls(on, self.what.cut.half()).filter(|_| self.button(p).is_none()) {
                            Some(side) => Taken::Corner(hand(), self.what.cut, side),
                            None if self.letter.on_mark(on) => Taken::Mark(on, self.roll.now),
                            None => Taken::All(hand(), self.corner, false),
                        });
                        new = true;
                    }
                    WM_MOUSEMOVE => match &mut self.hand {
                        Some(Taken::All(from, corner, moved)) => {
                            let off = hand() - *from;
                            *moved |= off.len() > 5.0;
                            if *moved {
                                self.corner = *corner + off;
                                self.film.show(self.corner, 1.0)?;
                            }
                        }
                        Some(Taken::Corner(from, cut, side)) => {
                            let screen = under(*from).all;
                            pull = Some(pulled(*cut, hand() - *from, *side, by(&self.what), v(screen.right - screen.left, screen.bottom - screen.top)));
                        }
                        Some(Taken::Mark(from, up)) => {
                            let (from, up) = (*from, *up);
                            self.roll.to(up + self.letter.rolled(self.on(p).y - from.y), self.letter.most());
                        }
                        None => {
                            let near = self.button(p);
                            let side = pulls(self.on(p), self.what.cut.half()).filter(|_| near.is_none());
                            pointer(match (near, side) {
                                (Some(_), _) => IDC_HAND,
                                (_, Some(side)) => pulling(side),
                                _ => IDC_ARROW,
                            });
                            new |= near != self.near || side.is_some() != self.pulls;
                            (self.near, self.pulls) = (near, side.is_some());
                        }
                    },
                    WM_MOUSELEAVE => new |= self.near.take().is_some() | std::mem::take(&mut self.pulls),
                    WM_LBUTTONUP => {
                        let taken = self.hand.take();
                        if let Some(Taken::Corner(..)) = taken {
                            if let Some(cut) = pull.take() {
                                self.cut(cut, false)?;
                            }
                            self.back()?;
                            new = true;
                        }
                        if let Some(Taken::All(_, _, false)) = taken {
                            let on = self.on(p);
                            if let Some(act) = self.button(p) {
                                if let Some(answer) = self.done(act)? {
                                    return Ok(Some(answer));
                                }
                                new = true;
                            } else if let Some(n) = self.letter.box_at(&self.text, on, self.roll.now) {
                                self.instead((n, n + 1), &[other(self.text[n])]);
                            } else {
                                let at = self.letter.at(on, self.roll.now).min(self.text.len() as u32);
                                self.choose((at, at));
                            }
                            new |= self.read()?;
                        }
                    }
                    WM_CAPTURECHANGED => self.hand = None,
                    _ => {}
                }
            }
            if let Some(cut) = pull {
                self.cut(cut, false)?;
            }
            new |= self.roll.step();
            let on = self.blinks().0;
            if new || on != shown {
                self.show()?;
                shown = on;
            }
        }
    }
}

/// The other one of the two boxes.
fn other(c: u16) -> u16 {
    if c == BOX { TICK } else { BOX }
}

/// With a box before each line that has none; if all of them have one, without.
fn listed(text: &[u16]) -> Vec<u16> {
    let lines: Vec<&[u16]> = text.split_inclusive(|c| *c == 10).collect();
    let words = |l: &[u16]| l.iter().any(|c| *c > 32);
    let has = |l: &[u16]| l.first().is_some_and(|c| is_box(*c));
    if !lines.iter().any(|l| words(l)) {
        return vec![BOX, 32];
    }
    let all = lines.iter().all(|l| has(l) || !words(l));
    lines.into_iter().flat_map(|l| match (has(l), all) {
        (true, true) => l[if l.get(1) == Some(&32) { 2 } else { 1 }..].to_vec(),
        (false, false) if words(l) => [&[BOX, 32][..], l].concat(),
        _ => l.to_vec(),
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MM_OUT is the folder for the pictures.
    #[test]
    fn it_can_be_written_on_and_hung_up() {
        let mut painter = painter().unwrap();
        let out = std::env::var("MM_OUT").ok();
        let usual = Cut::default();
        let drawn = |painter: &mut Painter, text: &str, tone: Tone, cut: Cut| {
            let what = What { text: text.into(), tone, cut, arabic: true, scale: 1.5 };
            let letter = what.letter().unwrap();
            what.drawn(painter, &letter, 0.0).unwrap()
        };
        let texts = [("empty", ""), ("tasks", "☑ مراجعة الفصل الثالث\n☐ الاتصال بأحمد\n☐ دفع فاتورة الكهرباء والماء والإنترنت قبل الخميس\n☑ شراء هدية"), ("todo", "☑ Call the bank\n☐ Buy bread"), ("short", "اشترِ الخبز"), ("list", "• مراجعة الفصل الثالث\n• الاتصال بأحمد\n• دفع فاتورة الكهرباء\n• موعد الطبيب ٥ مساءً\n• شراء هدية لأمي 🎁"), ("english", "Call the bank\nbefore 3 pm"), ("mixed", "ابعت الـ PR على GitHub قبل بكرة"), ("long", &"كلمة وكلمة أخرى ثم كلمة ".repeat(9))];
        for ((name, text), tone) in texts.into_iter().zip(Tone::ALL.into_iter().cycle()) {
            let (one, pin) = drawn(&mut painter, text, tone, usual);
            assert!(one.width == 462 && pin.x > 0.0 && pin.y < one.height as f32 / 3.0, "{name}: {} {pin:?}", one.width);
            if let Some(to) = &out {
                one.save(std::path::Path::new(&format!("{to}/own-{name}.png"))).unwrap();
            }
        }
        // Longer is not larger: the pin is as far from the upper edge.
        let (_, pin) = drawn(&mut painter, "خبز", Tone::Pink, usual);
        let (long, its) = drawn(&mut painter, "خبز", Tone::Pink, Cut { high: 180.0, ..usual });
        assert!((462..475).contains(&long.width) && long.height > 600 && (pin.y - its.y).abs() < 2.0, "{} {} {pin:?} {its:?}", long.width, long.height);
        let small = drawn(&mut painter, "خبز", Tone::Pink, Cut { size: 0.5, ..usual }).0;
        assert_eq!(small.width, 231);
        let wide = pulled(usual, v(80.0, 40.0), 1.0, 1.0, v(1920.0, 1080.0));
        assert!((wide.wide - 200.0).abs() < 3.0 && (wide.high - 120.0).abs() < 3.0, "{wide:?}");
        assert!(pulled(usual, v(-80.0, 0.0), -1.0, 1.0, v(1920.0, 1080.0)).wide > 195.0);
        assert!(pulled(usual, v(9000.0, 9000.0), 1.0, 2.0, v(1000.0, 700.0)).high <= 135.0);
        for (arabic, known) in [(true, true), (false, false)] {
            let text: Vec<u16> = if arabic { "اشترِ الخبز\r\nوالحليب" } else { "Buy bread" }.encode_utf16().collect();
            let k = 1.5;
            for (n, cut) in [usual, Cut { wide: 90.0, high: 80.0, ..usual }, Cut { wide: 170.0, high: 150.0, letters: 0.8, size: 0.8 }].into_iter().enumerate() {
                let tone = if arabic { Tone::Blue } else { Tone::Yellow };
                let what = What { text: String::new(), tone, cut, arabic, scale: k };
                let long: Vec<u16> = (1..=9).map(|n| format!("☐ {} {n}", if arabic { "اشترِ الخبز" } else { "Buy bread" })).collect::<Vec<_>>().join("\r\n").encode_utf16().collect();
                let text = if n == 0 { &text } else { &long };
                let laid = Letter::new(text, arabic, &cut).unwrap();
                let end = text.len() as u32;
                let caret = Caret { from: if arabic { end } else { 4 }, to: end, on: true, up: if n == 2 { 0.0 } else { laid.most() as f32 }, grip: Some(arabic) };
                let all = buttons(arabic, known, k).unwrap();
                assert_eq!(all.len(), if known { 13 } else { 12 });
                let free = free(&what, &all);
                let mut from = v(0.0, 0.0);
                let size = letter(&mut painter, &laid, tone, caret, by(&what), free, |_| Ok(())).unwrap().0;
                let size = v(size.width as f32, size.height as f32);
                from += foot(&what, size);
                assert!(all.iter().all(|b| from.x + b.at[0] > 0.0 && from.x + b.at[2] < size.x && from.y + b.at[3] < size.y));
                let (one, _) = letter(&mut painter, &laid, tone, caret, by(&what), free, |p| {
                    all.iter().for_each(|b| b.draw(p, b.act == Act::Cancel, tone, from, b.act != Act::Size(false)));
                    Ok(())
                }).unwrap();
                if let Some(to) = &out {
                    one.save(std::path::Path::new(&format!("{to}/paper-{arabic}-{n}.png"))).unwrap();
                }
            }
        }
    }

    #[test]
    fn a_list_is_made_and_ticked_off() {
        let list = |text: &str| String::from_utf16_lossy(&listed(&text.encode_utf16().collect::<Vec<_>>()));
        assert_eq!((list(""), list("a\r\n\r\nb")), ("☐ ".into(), "☐ a\r\n\r\n☐ b".into()));
        assert_eq!((list("☑ a\r\nb"), list("☑ a\r\n☐ b")), ("☑ a\r\n☐ b".into(), "a\r\nb".into()));
        for (text, arabic) in [("☐ خبز\n☑ حليب", true), ("☐ bread\n☑ milk", false)] {
            let mut found = std::collections::BTreeMap::new();
            let what = What { text: text.into(), tone: Tone::Yellow, cut: Cut::default(), arabic, scale: 1.0 };
            for (x, y) in (0..80).flat_map(|x| (0..70).map(move |y| (x as f32 * 4.0, y as f32 * 4.0))) {
                if let Some(new) = what.ticked(on_sheet(v(x, y), HALF, what.by()), 0.0) {
                    *found.entry(new).or_insert(0) += 1;
                }
            }
            // Each box by itself, large enough to be hit, and nothing else.
            let both = [text.replace('☐', "☑"), text.replace('☑', "☐")];
            assert!(found.len() == 2 && both.iter().all(|t| found.get(t).is_some_and(|n| (40..200).contains(n))), "{found:?}");
        }
        let what = What { text: "no list".into(), tone: Tone::Yellow, cut: Cut::default(), arabic: false, scale: 1.0 };
        assert_eq!(what.ticked(v(-100.0, -20.0), 0.0), None);
    }

    #[test]
    fn a_click_finds_its_letter() {
        let laid = Letter::new(&"abc def".encode_utf16().collect::<Vec<_>>(), false, &Cut::default()).unwrap();
        assert_eq!((laid.at(v(-119.0, -20.0), 0.0), laid.at(v(119.0, -20.0), 0.0)), (0, 7));
        let laid = Letter::new(&"سطر أول\r\nثان".encode_utf16().collect::<Vec<_>>(), true, &Cut::default()).unwrap();
        assert_eq!(laid.at(v(119.0, -20.0), 0.0), 0);
        assert_eq!(laid.at(v(119.0, 12.0), 0.0), 9);
        // From the picture to the sheet: its middle is the middle.
        let half = (v(120.0, 100.0) + v(22.0, 26.0)) * 2.0;
        assert!(on_sheet(half, HALF, 2.0).len() < 0.01);
    }

    /// A new line of a list begins with a box, and an empty one ends the list.
    #[test]
    #[ignore]
    fn a_real_list_goes_on() {
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        let writer = Writer::new(What { text: "☐ خبز".into(), tone: Tone::Pink, cut: Cut::default(), arabic: true, scale: 1.0 }, false, v(700.0, 400.0), |_| {});
        nap(1200);
        let field = unsafe { GetWindow(HWND(writer.window.load(SeqCst) as _), GW_CHILD) }.unwrap();
        for now in ["☐ خبز\r\n☐ ", "☐ خبز\r\n"] {
            unsafe { PostMessageW(Some(field), WM_KEYDOWN, WPARAM(VK_RETURN.0 as usize), LPARAM(0)) }.unwrap();
            nap(300);
            let mut long = [0u16; 64];
            let n = unsafe { SendMessageW(field, WM_GETTEXT, Some(WPARAM(64)), Some(LPARAM(long.as_mut_ptr() as isize))) }.0 as usize;
            assert_eq!(String::from_utf16_lossy(&long[..n]), now);
        }
    }

    /// Both real windows: pulled at each corner, rolled, and made smaller.
    #[test]
    #[ignore]
    fn a_real_one_is_pulled_and_rolled() {
        use super::super::film::HAND;
        use super::super::pinned::{Done, Pinned};
        use windows::Win32::Foundation::RECT;
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        let rect = |w: HWND| {
            let mut r = RECT::default();
            unsafe { GetWindowRect(w, &mut r) }.unwrap();
            (v(r.left as f32, r.top as f32), v((r.right - r.left) as f32, (r.bottom - r.top) as f32))
        };
        let post = |w: HWND, m: u32, p: usize| unsafe { PostMessageW(Some(w), m, WPARAM(p), LPARAM(0)) }.unwrap();
        // Where a point of the sheet is on the desktop.
        let at = |w: HWND, p: V2, by: f32, below: f32| {
            let (corner, size) = rect(w);
            corner + v(size.x, size.y - below) * 0.5 + p.turned(ASKEW) * by
        };
        let pull = |w: HWND, from: V2, off: V2| {
            *HAND.lock().unwrap() = Some(from);
            post(w, WM_LBUTTONDOWN, 0);
            nap(80);
            for i in 1..=12 {
                *HAND.lock().unwrap() = Some(from + off * (i as f32 / 12.0));
                post(w, WM_MOUSEMOVE, 0);
                nap(25);
            }
            post(w, WM_LBUTTONUP, 0);
            nap(200);
        };
        let text = (1..=12).map(|n| format!("☐ مهمة {n}")).collect::<Vec<_>>().join("\n");
        let place = v(700.0, 500.0);
        let what = What { text, tone: Tone::Pink, cut: Cut::default(), arabic: true, scale: under(place).scale };
        let (tell, told) = std::sync::mpsc::channel();
        let writer = Writer::new(what.clone(), false, place, move |a| drop(tell.send(a)));
        nap(1500);
        let window = HWND(writer.window.load(SeqCst) as _);
        let (by, below) = (super::by(&what), BELOW * what.scale);
        let was = rect(window).1;
        pull(window, at(window, v(112.0, 92.0), by, below), v(60.0, 0.0));
        let wider = rect(window).1;
        assert!((wider.x - was.x - 120.0).abs() < 12.0 && (wider.y - was.y).abs() < 12.0, "{was:?} {wider:?}");
        let high = Cut { wide: 120.0 + 60.0 / by, ..Cut::default() };
        pull(window, at(window, v(14.0 - high.wide, 92.0), by, below), v(0.0, 100.0));
        let longer = rect(window).1;
        assert!((longer.y - wider.y - 100.0).abs() < 14.0 && (longer.x - wider.x).abs() < 14.0, "{wider:?} {longer:?}");
        // Rolled, with Ctrl a size smaller, and pinned as it is then.
        post(window, WM_MOUSEWHEEL, 120 << 16);
        nap(300);
        post(window, WM_MOUSEWHEEL, ((-120i16 as u16 as usize) << 16) | 8);
        nap(300);
        assert!(rect(window).1.y < longer.y - 20.0);
        let field = unsafe { GetWindow(window, GW_CHILD) }.unwrap();
        post(field, WM_KEYDOWN, VK_ESCAPE.0 as usize);
        assert!(matches!(told.recv_timeout(Duration::from_secs(3)).unwrap(), Answer::Cancel));

        let mut painter = painter().unwrap();
        let (picture, pin) = what.drawn(&mut painter, &what.letter().unwrap(), 0.0).unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        let hangs = Pinned::own(what.clone(), picture, pin, place, 0, move |d| tell.send(d).unwrap_or(())).unwrap();
        nap(700);
        let window = hangs.window();
        let was = rect(window);
        let begun = Instant::now();
        pull(window, at(window, v(112.0, 92.0), what.by(), 0.0), v(0.0, 90.0));
        println!("pulled in {} ms", begun.elapsed().as_millis());
        let now = rect(window);
        assert!((now.1.y - was.1.y - 90.0).abs() < 12.0 && (now.0.y - was.0.y).abs() < 4.0, "{was:?} {now:?}");
        let Done::Cut(cut, to) = told.recv_timeout(Duration::from_secs(2)).unwrap() else { panic!("it says nothing of that") };
        assert!(cut.high > 130.0 && (to - place).len() < 4.0, "{cut:?} {to:?}");
        // Two lines up: then the first box is the third one.
        let what = What { cut, ..what };
        for _ in 0..2 {
            post(window, WM_MOUSEWHEEL, (-120i16 as u16 as usize) << 16);
        }
        nap(600);
        *HAND.lock().unwrap() = Some(at(window, v(cut.wide - 19.0, 40.0 - cut.high), what.by(), 0.0));
        post(window, WM_LBUTTONDOWN, 0);
        post(window, WM_LBUTTONUP, 0);
        let Done::Clicked(p, up) = told.recv_timeout(Duration::from_secs(2)).unwrap() else { panic!("no click") };
        assert_eq!(up, 2.0);
        let new = what.ticked(p, up).expect("there is a box");
        assert!(new.lines().nth(2).unwrap().starts_with('☑'), "{new}");
        hangs.write(new);
        nap(500);
        // What draws it goes after a while, and comes again.
        nap(4300);
        post(window, WM_MOUSEWHEEL, ((-120i16 as u16 as usize) << 16) | 8);
        nap(500);
        assert!(rect(window).1.x < now.1.x - 10.0);
        *HAND.lock().unwrap() = None;
    }

    /// The real window, without the keyboard: it is typed into by messages.
    #[test]
    #[ignore]
    fn a_real_sheet() {
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        let (tell, told) = std::sync::mpsc::channel();
        for (text, key) in [("مرحبا", VK_RETURN), ("", VK_ESCAPE)] {
            let tell = tell.clone();
            let writer = Writer::new(What { text: text.into(), tone: Tone::Green, cut: Cut::default(), arabic: true, scale: 1.0 }, false, v(700.0, 400.0), move |a| drop(tell.send(a)));
            let begun = Instant::now();
            while writer.window.load(SeqCst) == 0 {
                assert!(begun.elapsed().as_secs() < 10);
                nap(10);
            }
            println!("there after {} ms", begun.elapsed().as_millis());
            let window = HWND(writer.window.load(SeqCst) as _);
            let field = unsafe { GetWindow(window, GW_CHILD) }.unwrap();
            for c in " هنا".encode_utf16() {
                unsafe { PostMessageW(Some(field), WM_CHAR, WPARAM(c as usize), LPARAM(0)) }.unwrap();
            }
            nap(400);
            if key == VK_ESCAPE {
                unsafe { PostMessageW(Some(field), WM_KEYDOWN, WPARAM(key.0 as usize), LPARAM(0)) }.unwrap();
                assert!(matches!(told.recv_timeout(Duration::from_secs(3)).unwrap(), Answer::Cancel));
            } else {
                let mut long = [0u16; 64];
                let n = unsafe { SendMessageW(field, WM_GETTEXT, Some(WPARAM(64)), Some(LPARAM(long.as_mut_ptr() as isize))) }.0 as usize;
                assert_eq!(String::from_utf16_lossy(&long[..n]), "مرحبا هنا");
                drop(writer);
                assert!(matches!(told.recv_timeout(Duration::from_secs(3)).unwrap(), Answer::Cancel));
            }
        }
    }
}
