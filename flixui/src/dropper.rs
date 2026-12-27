//! A color taken from the screen, as the browser's EyeDropper does it (Chromium's
//! components/eye_dropper): the screen as it was when it opened; a round loupe on the
//! pointer, 9 × 9 of its pixels ten times as large in a grid, the one in the middle framed;
//! the pointer hidden. Let go of a button, or Enter or Space, to take the pixel in the
//! middle; Escape, or the window left, gives up. The arrows move the loupe a pixel, ten
//! with Shift.
use skia_safe::{images, surfaces, AlphaType, Color, ColorType, Data, FilterMode, ImageInfo, MipmapMode, Paint, PaintStyle, Path, Rect, SamplingOptions};
use std::cell::RefCell;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The loupe's window, in DIPs: kEyeDropperSize; its circle (kEyeDropperRadius, which is
/// a diameter); a pixel of the screen in it (kPixelSize).
const SIZE_DIP: f32 = 100.0;
const DIAMETER: f32 = 90.0;
const PIXEL: f32 = 10.0;
/// A press as it opens is not taken: ignore_selection_time_.
const WAIT_MS: u128 = 500;

/// The screen as it was, all of its displays, in its own pixels.
pub struct Shot {
    pub left: i32,
    pub top: i32,
    pub w: i32,
    pub h: i32,
    /// Blue, green, red and a byte that means nothing, from the top row down.
    pub bgra: Vec<u8>,
}

impl Shot {
    /// What all the displays show now, layered windows with them.
    pub fn take() -> Option<Shot> {
        unsafe {
            let (left, top) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
            let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
            if w <= 0 || h <= 0 {
                return None;
            }
            let screen = GetDC(std::ptr::null_mut());
            let dc = CreateCompatibleDC(screen);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            let mut shot = None;
            if !bitmap.is_null() && !bits.is_null() {
                let was = SelectObject(dc, bitmap as _);
                if BitBlt(dc, 0, 0, w, h, screen, left, top, SRCCOPY | CAPTUREBLT) != 0 {
                    GdiFlush();
                    let bgra = std::slice::from_raw_parts(bits as *const u8, w as usize * h as usize * 4).to_vec();
                    shot = Some(Shot { left, top, w, h, bgra });
                }
                SelectObject(dc, was);
                DeleteObject(bitmap as _);
            }
            DeleteDC(dc);
            ReleaseDC(std::ptr::null_mut(), screen);
            shot
        }
    }

    /// The pixel at this point of the screen, if a display was there.
    pub fn at(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        let (x, y) = (x - self.left, y - self.top);
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let i = (y as usize * self.w as usize + x as usize) * 4;
        Some([self.bgra[i + 2], self.bgra[i + 1], self.bgra[i]])
    }
}

/// The loupe as EyeDropperContentsView::OnPaint paints it, on the pixel `(x, y)` of the screen,
/// at a display's scale: its side in pixels, and its pixels (blue, green, red, alpha; alpha
/// multiplied in), from the top row down.
pub fn loupe(shot: &Shot, (x, y): (i32, i32), scale: f32) -> (i32, Vec<u8>) {
    let n = (SIZE_DIP * scale).round().max(1.0) as i32;
    let mut out = vec![0u8; (n * n * 4) as usize];
    let Some(mut surface) = surfaces::raster_n32_premul((n, n)) else {
        return (n, out);
    };
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.scale((scale, scale));
    let pad = (SIZE_DIP - DIAMETER) / 2.0;
    // A circle, where windows can be seen through.
    canvas.clip_path(&Path::oval(Rect::from_xywh(pad, pad, DIAMETER, DIAMETER), None), None, true);
    // The pixels around the one under the pointer, each a square, not smoothed.
    let count = (DIAMETER / PIXEL) as i32;
    let mut px = vec![0u8; (count * count * 4) as usize];
    for j in 0..count {
        for i in 0..count {
            if let Some([r, g, b]) = shot.at(x - count / 2 + i, y - count / 2 + j) {
                let k = ((j * count + i) * 4) as usize;
                px[k..k + 4].copy_from_slice(&[b, g, r, 255]);
            }
        }
    }
    let info = ImageInfo::new((count, count), ColorType::BGRA8888, AlphaType::Premul, None);
    if let Some(image) = images::raster_from_data(&info, Data::new_copy(&px), (count * 4) as usize) {
        let nearest = SamplingOptions::new(FilterMode::Nearest, MipmapMode::None);
        canvas.draw_image_rect_with_sampling_options(&image, None, Rect::from_xywh(pad, pad, DIAMETER, DIAMETER), nearest, &Paint::default());
    }
    // The grid: lines at the left and top of each pixel.
    let mut paint = Paint::default();
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(1.0);
    paint.set_anti_alias(false);
    paint.set_color(Color::from_rgb(0x88, 0x88, 0x88));
    for i in 0..count {
        let at = pad + i as f32 * PIXEL;
        canvas.draw_line((at, pad), (at, SIZE_DIP - pad), &paint);
        canvas.draw_line((pad, at), (SIZE_DIP - pad, at), &paint);
    }
    // The pixel in the middle: a white ring outside a black one.
    let middle = Rect::from_xywh((SIZE_DIP - PIXEL) / 2.0, (SIZE_DIP - PIXEL) / 2.0, PIXEL, PIXEL);
    paint.set_anti_alias(true);
    paint.set_color(Color::WHITE);
    paint.set_stroke_width(2.0);
    canvas.draw_rect(middle.with_outset((0.5, 0.5)), &paint);
    paint.set_color(Color::BLACK);
    paint.set_stroke_width(1.0);
    canvas.draw_rect(middle, &paint);
    // Its edge, within the circle.
    paint.set_stroke_width(2.0);
    paint.set_color(Color::from_rgb(0x44, 0x44, 0x44));
    canvas.draw_circle((SIZE_DIP / 2.0, SIZE_DIP / 2.0), DIAMETER / 2.0, &paint);
    let info = ImageInfo::new((n, n), ColorType::BGRA8888, AlphaType::Premul, None);
    surface.read_pixels(&info, &mut out, (n * 4) as usize, (0, 0));
    (n, out)
}

type Done = Box<dyn FnOnce(Option<[u8; 3]>)>;

struct Open {
    window: HWND,
    shot: Shot,
    /// The pixel in the loupe's middle; where the pointer was last seen.
    at: (i32, i32),
    pointer: (i32, i32),
    since: std::time::Instant,
    /// The color in the middle as last painted: what is taken.
    color: Option<[u8; 3]>,
    done: Option<Done>,
}

thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

const CLASS: &str = "FlixDeskDropper";
/// How often where the pointer is is looked at: base::Hertz(60).
const LOOK: usize = 1;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn is_open() -> bool {
    OPEN.with(|o| o.try_borrow().map(|o| o.is_some()).unwrap_or(true))
}

/// Opens the loupe on the pointer, over the window `owner`; `done` is told the color taken,
/// or None.
pub fn open(owner: HWND, done: Done) {
    if is_open() {
        done(None);
        return;
    }
    let Some(shot) = Shot::take() else {
        done(None);
        return;
    };
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class = wide(CLASS);
        let mut c: WNDCLASSEXW = std::mem::zeroed();
        c.cbSize = size_of::<WNDCLASSEXW>() as u32;
        c.lpfnWndProc = Some(procedure);
        c.hInstance = instance;
        c.lpszClassName = class.as_ptr();
        RegisterClassExW(&c);
        let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, 1, 1, owner, std::ptr::null_mut(), instance, std::ptr::null());
        if window.is_null() {
            done(None);
            return;
        }
        let mut p: POINT = std::mem::zeroed();
        GetCursorPos(&mut p);
        OPEN.with(|o| *o.borrow_mut() = Some(Open { window, shot, at: (p.x, p.y), pointer: (p.x, p.y), since: std::time::Instant::now(), color: None, done: Some(done) }));
        show();
        ShowWindow(window, SW_SHOWNOACTIVATE);
        SetCapture(window);
        SetCursor(std::ptr::null_mut());
        SetTimer(window, LOOK, 16, None);
    }
}

/// The loupe painted where it is: its middle on its pixel, at the scale of that display.
fn show() {
    let Some((window, (x, y), n, px)) = OPEN.with(|o| {
        let mut o = o.try_borrow_mut().ok()?;
        let open = o.as_mut()?;
        let scale = unsafe {
            let monitor = MonitorFromPoint(POINT { x: open.at.0, y: open.at.1 }, MONITOR_DEFAULTTONEAREST);
            let (mut dx, mut dy) = (96u32, 96u32);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            dx.max(96) as f32 / 96.0
        };
        let (n, px) = loupe(&open.shot, open.at, scale);
        open.color = open.shot.at(open.at.0, open.at.1);
        // Where the widget's origin is, the pointer less half of its DIPs.
        let half = (SIZE_DIP / 2.0 * scale).round() as i32;
        Some((open.window, (open.at.0 - half, open.at.1 - half), n, px))
    }) else {
        return;
    };
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = n;
        info.bmiHeader.biHeight = -n;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(std::ptr::null_mut(), &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u8, px.len());
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let was = SelectObject(dc, bitmap as _);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let (to, size, from) = (POINT { x, y }, SIZE { cx: n, cy: n }, POINT { x: 0, y: 0 });
        UpdateLayeredWindow(window, std::ptr::null_mut(), &to, &size, dc, &from, 0, &blend, ULW_ALPHA);
        SelectObject(dc, was);
        DeleteDC(dc);
        DeleteObject(bitmap as _);
    }
}

/// The pointer moved: the loupe goes with it.
fn look() {
    let mut p: POINT = unsafe { std::mem::zeroed() };
    unsafe { GetCursorPos(&mut p) };
    let moved = OPEN.with(|o| {
        let Ok(mut o) = o.try_borrow_mut() else { return false };
        let Some(open) = o.as_mut() else { return false };
        if open.pointer == (p.x, p.y) {
            return false;
        }
        open.pointer = (p.x, p.y);
        open.at = (p.x, p.y);
        true
    });
    if moved {
        show();
        unsafe { SetCursor(std::ptr::null_mut()) };
    }
}

/// The loupe shuts; what it was opened for is told the color, or None.
fn finish(color: Option<[u8; 3]>) {
    let Some(open) = OPEN.with(|o| o.try_borrow_mut().ok().and_then(|mut o| o.take())) else {
        return;
    };
    unsafe {
        KillTimer(open.window, LOOK);
        ReleaseCapture();
        // None when the window it lies over went first, and took it along.
        DestroyWindow(open.window);
        SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_ARROW));
    }
    if let Some(done) = open.done {
        done(color);
    }
    crate::host::wake();
}

/// The color in the middle is taken, if the loupe has been open long enough.
fn take() {
    let ready = OPEN.with(|o| o.try_borrow().ok().and_then(|o| o.as_ref().map(|open| (open.since.elapsed().as_millis() > WAIT_MS, open.color))));
    match ready {
        Some((true, Some(color))) => finish(Some(color)),
        Some((true, None)) => finish(None),
        _ => {}
    }
}

/// Gives up, as when the window is left.
pub fn cancel() {
    finish(None);
}

/// A key while the loupe is open (a virtual-key code): true if it was the loupe's.
pub fn key(code: u32) -> bool {
    if !OPEN.with(|o| o.try_borrow().map(|o| o.is_some()).unwrap_or(false)) {
        return false;
    }
    let by = if crate::host::held(0x10) { 10 } else { 1 };
    let (dx, dy) = match code {
        0x1B => {
            finish(None);
            return true;
        }
        0x0D | 0x20 => {
            take();
            return true;
        }
        0x25 => (-by, 0),
        0x26 => (0, -by),
        0x27 => (by, 0),
        0x28 => (0, by),
        _ => return false,
    };
    // Kept on the display it is on, as ClampToDisplay does.
    OPEN.with(|o| {
        if let Ok(mut o) = o.try_borrow_mut() {
            if let Some(open) = o.as_mut() {
                let (x, y) = (open.at.0 + dx, open.at.1 + dy);
                let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
                info.cbSize = size_of::<MONITORINFO>() as u32;
                let monitor = unsafe { MonitorFromPoint(POINT { x: open.at.0, y: open.at.1 }, MONITOR_DEFAULTTONEAREST) };
                let r: RECT = if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 { info.rcMonitor } else { RECT { left: x, top: y, right: x + 1, bottom: y + 1 } };
                open.at = (x.clamp(r.left, r.right - 1), y.clamp(r.top, r.bottom - 1));
            }
        }
    });
    show();
    true
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_SETCURSOR => {
            SetCursor(std::ptr::null_mut());
            return 1;
        }
        WM_MOUSEMOVE => {
            look();
            return 0;
        }
        WM_TIMER if w == LOOK => {
            look();
            return 0;
        }
        // A press is the loupe's, not what is under it; letting go takes the color.
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN => return 0,
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP => {
            take();
            return 0;
        }
        // Another window took the pointer: given up.
        WM_CAPTURECHANGED if l as HWND != window => {
            finish(None);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, w, l)
}
