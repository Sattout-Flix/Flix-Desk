//! The sheet it has pinned to the glass. That hangs there without it, in a
//! small window with a thread of its own that sleeps nearly all the time: a
//! click takes it down, and it can be moved. One that the person wrote says
//! what is done to it instead, and stays until it is told to go.
use super::film::{hand, inside, pointer, points, pulling, turned, under, Film, Roll};
use super::writer::{pulled, What};
use crate::draw::note::{on_sheet, painter, pulls, Cut, Letter};
use crate::draw::painter::Painter;
use crate::draw::picture::Picture;
use crate::geom::{mix, smooth, v, V2};
use crate::world::Screen;
use std::cell::RefCell;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::INFINITE;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

/// It should go; and how many seconds it stays, in `wParam`.
const LEAVE: u32 = WM_APP + 1;
const STAYS: u32 = WM_APP + 2;
/// Whether anybody sees it, in `wParam`.
const SEEN: u32 = WM_APP + 3;
/// There is another picture of it.
const ANEW: u32 = WM_APP + 4;
/// How long it takes to come and to go.
const COMES: f32 = 0.30;
const GOES: f32 = 0.55;
/// How long what draws it is kept after it was needed.
const KEPT: Duration = Duration::from_secs(4);

/// What is done to a sheet that the person wrote.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Done {
    /// Where on the sheet, and how many lines that was rolled up.
    Clicked(V2, f32),
    /// With the right button.
    Asked,
    /// Where its pin is now.
    Moved(V2),
    /// It has another size, and its pin is there.
    Cut(Cut, V2),
    /// Its time is over.
    Over,
}
type Tell = Box<dyn Fn(Done) + Send>;

/// It goes when this does, softly, and nobody waits for that.
pub struct Pinned {
    window: isize,
    pub screen: String,
    anew: Arc<Mutex<Option<String>>>,
}

impl Pinned {
    /// `pin` is where in the picture that is, `at` the middle of the picture
    /// on the desktop when it is `from` as large as it will be.
    pub fn new(picture: Picture, pin: V2, at: V2, from: f32, screen: &Screen, stays: u32) -> Option<Pinned> {
        let size = v(picture.width as f32, picture.height as f32);
        // The pin stays where it went in.
        let corner = at + (pin - size * 0.5) * from - pin;
        Self::hang(picture, pin, inside(&screen.all, corner, size), from, stays, None, screen.name.clone())
    }

    /// One that the person wrote, with its pin at this point of the desktop.
    pub fn own(what: What, picture: Picture, pin: V2, at: V2, stays: u32, tell: impl Fn(Done) + Send + 'static) -> Option<Pinned> {
        Self::hang(picture, pin, at - pin, 0.72, stays, Some((what, Box::new(tell))), under(at).name)
    }

    fn hang(picture: Picture, pin: V2, corner: V2, from: f32, stays: u32, own: Option<(What, Tell)>, screen: String) -> Option<Pinned> {
        let (tell, told) = channel();
        let anew = Arc::new(Mutex::new(None));
        let its = anew.clone();
        let run = move || match Sheet::new(picture, pin, corner, from, stays, own, its) {
            Ok(mut sheet) => {
                let _ = tell.send(Some(sheet.film.window.0 as isize));
                sheet.run();
            }
            Err(_) => {
                let _ = tell.send(None);
            }
        };
        std::thread::Builder::new().name("mishmish-note".into()).spawn(run).ok()?;
        Some(Pinned { window: told.recv().ok()??, screen, anew })
    }

    fn tell(&self, message: u32, w: usize) {
        // It may be gone already, and then nobody hears this.
        let _ = unsafe { PostMessageW(Some(HWND(self.window as _)), message, WPARAM(w), LPARAM(0)) };
    }

    /// The same sheet with something else on it; it stays where it is.
    pub fn write(&self, text: String) {
        *self.anew.lock().unwrap_or_else(|e| e.into_inner()) = Some(text);
        self.tell(ANEW, 0);
    }

    #[cfg(test)]
    pub fn window(&self) -> HWND {
        HWND(self.window as _)
    }

    pub fn seen(&self, on: bool) {
        self.tell(SEEN, on as usize);
    }

    /// Counted from when it was pinned; 0 is until somebody takes it down.
    pub fn stays(&self, secs: u32) {
        self.tell(STAYS, secs as usize);
    }
}

impl Drop for Pinned {
    fn drop(&mut self) {
        self.tell(LEAVE, 0);
    }
}

thread_local! {
    static TOLD: RefCell<Vec<(u32, usize)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn told(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            SetCapture(window);
        }
        WM_LBUTTONUP => {
            // Before the capture ends: that is told as well.
            TOLD.with_borrow_mut(|all| all.push((message, w.0)));
            let _ = ReleaseCapture();
            return LRESULT(0);
        }
        WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_RBUTTONUP | WM_DISPLAYCHANGE | WM_MOUSEWHEEL | LEAVE | STAYS | SEEN | ANEW => {}
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => return points(),
        WM_DPICHANGED | WM_ERASEBKGND => return LRESULT(0),
        _ => return DefWindowProcW(window, message, w, l),
    }
    TOLD.with_borrow_mut(|all| all.push((message, w.0)));
    LRESULT(0)
}

/// One that the person wrote. It can be drawn again here, for rolling and
/// pulling it; what that needs is there only as long.
struct Own {
    what: What,
    tell: Tell,
    letter: Letter,
    roll: Roll,
    turned: f32,
    painter: Option<(Painter, Instant)>,
}

/// What the hand has taken: all of it, a corner, or the mark at its side.
enum Taken {
    /// Where it was taken, where its corner was then, and whether it moved.
    All(V2, V2, bool),
    Corner(V2, Cut, f32),
    Mark(V2, f32),
}

struct Sheet {
    film: Film,
    picture: Picture,
    pin: V2,
    corner: V2,
    /// Where it was put, whatever screens there are just now.
    home: V2,
    from: f32,
    stays: u32,
    own: Option<Own>,
    anew: Arc<Mutex<Option<String>>>,
    begun: Instant,
    /// Since when it goes.
    goes: Option<Instant>,
    hand: Option<Taken>,
}

impl Sheet {
    fn new(picture: Picture, pin: V2, corner: V2, from: f32, stays: u32, own: Option<(What, Tell)>, anew: Arc<Mutex<Option<String>>>) -> Result<Sheet> {
        pointer(IDC_HAND);
        let own = match own {
            Some((what, tell)) => Some(Own { letter: what.letter()?, what, tell, roll: Roll::default(), turned: 0.0, painter: None }),
            None => None,
        };
        let film = Film::new(w!("Mishmish.Note"), told, false, corner, (picture.width, picture.height))?;
        let mut sheet = Sheet { film, picture, pin, corner, home: corner, from, stays, own, anew, begun: Instant::now(), goes: None, hand: None };
        sheet.fit();
        sheet.paint(from);
        sheet.show(1.0, 0.0)?;
        let _ = unsafe { ShowWindow(sheet.film.window, SW_SHOWNOACTIVATE) };
        Ok(sheet)
    }

    /// One of the person's is never lost with a screen.
    fn fit(&mut self) {
        if self.own.is_some() {
            self.corner = inside(&under(self.home + self.pin).all, self.home, v(self.picture.width as f32, self.picture.height as f32));
        }
    }

    /// `by` as large, about the pin.
    fn paint(&mut self, by: f32) {
        let (wide, high) = (self.picture.width as usize, self.picture.height as usize);
        let to = self.film.pixels();
        if (by - 1.0).abs() < 1e-3 {
            to.copy_from_slice(&self.picture.pixels);
            return;
        }
        let from = &self.picture.pixels;
        let one = |x: i32, y: i32, c: usize| if x < 0 || y < 0 || x >= wide as i32 || y >= high as i32 { 0.0 } else { from[(y as usize * wide + x as usize) * 4 + c] as f32 };
        for (i, pixel) in to.chunks_exact_mut(4).enumerate() {
            let at = self.pin + (v((i % wide) as f32 + 0.5, (i / wide) as f32 + 0.5) - self.pin) * (1.0 / by) - v(0.5, 0.5);
            let (x, y) = (at.x.floor(), at.y.floor());
            let (a, b, x, y) = (at.x - x, at.y - y, x as i32, y as i32);
            for (c, value) in pixel.iter_mut().enumerate() {
                *value = mix(mix(one(x, y, c), one(x + 1, y, c), a), mix(one(x, y + 1, c), one(x + 1, y + 1, c), a), b).round() as u8;
            }
        }
    }

    fn show(&self, alpha: f32, down: f32) -> Result<()> {
        self.film.show(self.corner + v(0.0, down), alpha)
    }

    fn tell(&self, done: Done) {
        if let Some(own) = &self.own {
            (own.tell)(done);
        }
    }

    /// From where the pointer is to the point of the sheet.
    fn on(&self, p: V2) -> V2 {
        self.own.as_ref().map_or(p, |own| on_sheet(p - self.corner, own.what.cut.half(), own.what.by()))
    }

    /// Drawn again; the pin stays where it is.
    fn anew(&mut self) -> Result<()> {
        let Some(own) = &mut self.own else { return Ok(()) };
        let mut painter = match own.painter.take() {
            Some((painter, _)) => painter,
            None => painter()?,
        };
        let (picture, pin) = own.what.drawn(&mut painter, &own.letter, own.roll.now)?;
        own.painter = Some((painter, Instant::now()));
        self.film.resize((picture.width, picture.height))?;
        self.corner += self.pin - pin;
        (self.picture, self.pin) = (picture, pin);
        self.paint(1.0);
        self.show(1.0, 0.0)
    }

    fn cut(&mut self, cut: Cut) -> Result<()> {
        let Some(own) = &mut self.own else { return Ok(()) };
        if cut == own.what.cut {
            return Ok(());
        }
        own.what.cut = cut;
        own.letter = own.what.letter()?;
        own.roll.set(own.roll.aim(), own.letter.most());
        self.anew()
    }

    /// It has its size: all of it is on the screen, and that is kept.
    fn settled(&mut self) {
        self.home = self.corner;
        self.fit();
        self.home = self.corner;
        let _ = self.show(1.0, 0.0);
        if let Some(own) = &self.own {
            self.tell(Done::Cut(own.what.cut, self.corner + self.pin));
        }
    }

    /// Until it has gone. It goes upwards: what is on it isn't thrown to the
    /// ground.
    fn run(&mut self) {
        let mut grown = (self.from - 1.0).abs() < 0.01;
        if grown {
            self.paint(1.0);
            let _ = self.show(1.0, 0.0);
        }
        // Something else is on it than what is seen.
        let mut new = false;
        loop {
            let left = if self.stays == 0 { f32::INFINITY } else { self.stays as f32 - self.begun.elapsed().as_secs_f32() };
            let kept = self.own.as_ref().and_then(|o| o.painter.as_ref()).map(|(_, since)| KEPT.saturating_sub(since.elapsed()));
            let rolls = self.own.as_ref().is_some_and(|o| o.roll.moves());
            let wait = if !grown || self.goes.is_some() || rolls { 15 } else if let (Some(kept), None) = (kept, &self.hand) { (kept.as_millis() as u32 + 1).min((left.clamp(0.0, 60.0) * 1000.0) as u32 + 1) } else if self.hand.is_some() || left > 86_400.0 * 20.0 { INFINITE } else { (left.max(0.0) * 1000.0).ceil() as u32 };
            unsafe {
                MsgWaitForMultipleObjectsEx(None, wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            if let (Some(own), true, None) = (&mut self.own, kept.is_some_and(|k| k.is_zero()), &self.hand) {
                own.painter = None;
            }
            let mut pull = None;
            let mut leaves = left <= 0.0 && self.hand.is_none() && self.goes.is_none();
            if leaves {
                self.tell(Done::Over);
            }
            for (message, w) in TOLD.take() {
                match message {
                    WM_LBUTTONDOWN => {
                        let on = self.on(hand());
                        let own = self.own.as_ref().filter(|_| grown && self.goes.is_none());
                        self.hand = Some(match own.and_then(|o| pulls(on, o.what.cut.half())) {
                            Some(side) => Taken::Corner(hand(), own.map(|o| o.what.cut).unwrap_or_default(), side),
                            None => match own.filter(|o| o.letter.on_mark(on)) {
                                Some(own) => Taken::Mark(on, own.roll.now),
                                None => Taken::All(hand(), self.corner, false),
                            },
                        });
                    }
                    WM_MOUSEMOVE => match &mut self.hand {
                        Some(Taken::All(from, corner, moved)) => {
                            let off = hand() - *from;
                            *moved |= off.len() > 5.0;
                            if *moved && self.goes.is_none() {
                                self.corner = *corner + off;
                                let _ = self.show(1.0, 0.0);
                            }
                        }
                        Some(Taken::Corner(from, cut, side)) => {
                            let (screen, by) = (under(*from).all, self.own.as_ref().map_or(1.0, |o| o.what.by()));
                            pull = Some(pulled(*cut, hand() - *from, *side, by, v(screen.right - screen.left, screen.bottom - screen.top)));
                        }
                        Some(Taken::Mark(from, up)) => {
                            let (from, up, on) = (*from, *up, self.on(hand()));
                            if let Some(own) = &mut self.own {
                                own.roll.to(up + own.letter.rolled(on.y - from.y), own.letter.most());
                            }
                        }
                        None => {
                            let side = self.own.as_ref().and_then(|o| pulls(self.on(hand()), o.what.cut.half()));
                            pointer(side.map_or(IDC_HAND, pulling));
                        }
                    },
                    WM_MOUSEWHEEL if grown && self.goes.is_none() => {
                        let (notches, ctrl) = turned(w);
                        if let Some(own) = &mut self.own {
                            if ctrl {
                                own.turned += notches;
                                if own.turned.abs() >= 1.0 {
                                    let cut = own.what.cut;
                                    let next = Cut { size: Cut::next(&Cut::SIZES, cut.size, own.turned > 0.0), ..cut };
                                    own.turned = 0.0;
                                    if next != cut && self.cut(next).is_ok() {
                                        self.settled();
                                    }
                                }
                            } else {
                                own.roll.wheel(notches, own.letter.most());
                            }
                        }
                    }
                    WM_MOUSEWHEEL => {}
                    WM_LBUTTONUP => match self.hand.take() {
                        Some(Taken::Corner(from, cut, _)) => {
                            if let Some(cut) = pull.take() {
                                let _ = self.cut(cut);
                            }
                            // Only clicked there: that is a click like any other.
                            if self.own.as_ref().is_some_and(|o| o.what.cut != cut) {
                                self.settled();
                            } else {
                                self.tell(Done::Clicked(self.on(from), 0.0));
                            }
                        }
                        Some(Taken::All(.., true)) if self.own.is_some() => {
                            self.home = self.corner;
                            self.tell(Done::Moved(self.corner + self.pin));
                        }
                        Some(Taken::All(from, _, false)) if self.own.is_some() => {
                            let up = self.own.as_ref().map_or(0.0, |o| o.roll.now);
                            self.tell(Done::Clicked(self.on(from), up));
                        }
                        // A click, and no way.
                        taken => leaves |= matches!(taken, Some(Taken::All(.., false))),
                    },
                    WM_CAPTURECHANGED => self.hand = None,
                    STAYS => self.stays = w as u32,
                    ANEW => {
                        let text = self.anew.lock().unwrap_or_else(|e| e.into_inner()).take();
                        if let (Some(own), Some(text)) = (&mut self.own, text) {
                            own.what.text = text;
                            if let Ok(letter) = own.what.letter() {
                                own.letter = letter;
                            }
                            new = true;
                        }
                    }
                    SEEN => drop(unsafe { ShowWindow(self.film.window, if w == 0 { SW_HIDE } else { SW_SHOWNOACTIVATE }) }),
                    WM_RBUTTONUP if self.own.is_some() => self.tell(Done::Asked),
                    WM_DISPLAYCHANGE if self.own.is_some() => {
                        self.fit();
                        let _ = self.show(1.0, 0.0);
                    }
                    _ => leaves = true,
                }
            }
            if let Some(cut) = pull {
                let _ = self.cut(cut);
            }
            new |= self.own.as_mut().is_some_and(|o| o.roll.step());
            if new && grown && self.goes.is_none() {
                let _ = self.anew();
                new = false;
            }
            if leaves && self.goes.is_none() {
                self.goes = Some(Instant::now());
            }
            if let Some(since) = self.goes {
                let t = since.elapsed().as_secs_f32() / GOES;
                if t >= 1.0 || self.show(1.0 - smooth(0.15, 1.0, t), -22.0 * t * t).is_err() {
                    return;
                }
            } else if !grown {
                let t = self.begun.elapsed().as_secs_f32() / COMES;
                grown = t >= 1.0;
                self.paint(mix(self.from, 1.0, smooth(0.0, 1.0, t)));
                let _ = self.show(1.0, 0.0);
            }
        }
    }
}

/// On the desktop itself: it writes one, and that hangs there without it. The
/// first is taken down by a click, the second goes by itself.
#[cfg(test)]
#[test]
#[ignore]
fn it_hangs_on_the_real_glass() {
    use crate::settings::{Notes, Settings};
    use crate::Event;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::RECT;
    let nap = |secs: f32| std::thread::sleep(Duration::from_secs_f32(secs));
    let find = || unsafe { FindWindowW(w!("Mishmish.Note"), PCWSTR::null()) }.ok().filter(|w| !w.is_invalid());
    let its = crate::start(Settings { size: 180, notes: Notes { stays: 6, ..Notes::default() }, ..Settings::default() }, None).unwrap();
    nap(9.0);
    for click in [true, false] {
        its.event(Event::Note);
        let since = Instant::now();
        let window = loop {
            assert!(since.elapsed().as_secs() < 40, "it never came: {:?}", its.state());
            nap(0.1);
            if let Some(w) = find() {
                break w;
            }
        };
        nap(1.6);
        let mut at = RECT::default();
        unsafe { GetWindowRect(window, &mut at) }.unwrap();
        println!("HANGS {} {} {} {} after {:.1}", at.left, at.top, at.right, at.bottom, since.elapsed().as_secs_f32());
        nap(2.0);
        assert!(find().is_some());
        if click {
            for message in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
                unsafe { PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)) }.unwrap();
            }
            nap(1.0);
        } else {
            nap(3.6);
        }
        assert!(find().is_none(), "it is still there");
    }
    its.stop();
}
