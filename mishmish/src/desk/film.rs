//! A small window that shows one picture, with whatever shines through that,
//! and what is under it: which screen, and how large things are there.
use crate::geom::{v, V2};
use crate::world::{rect, Rect};
use std::cell::Cell;
use std::time::Instant;
use windows::core::{Error, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, E_FAIL, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Procedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

pub struct Film {
    pub window: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    bits: *mut u8,
    size: (i32, i32),
}

impl Film {
    /// Nobody sees it yet. Without `keys` it never takes the keyboard.
    pub fn new(name: PCWSTR, told: Procedure, keys: bool, corner: V2, (wide, high): (u32, u32)) -> Result<Film> {
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let here = GetModuleHandleW(None)?.into();
            // From the second time on it is there already, and that is fine.
            RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(told), hInstance: here, lpszClassName: name, ..Default::default() });
            let size = (wide as i32, high as i32);
            let (bitmap, bits) = paper(size)?;
            let dc = CreateCompatibleDC(None);
            let before = SelectObject(dc, bitmap.into());
            let quiet = if keys { WINDOW_EX_STYLE(0) } else { WS_EX_NOACTIVATE };
            let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | quiet, name, PCWSTR::null(), WS_POPUP, corner.x as i32, corner.y as i32, size.0, size.1, None, None, Some(here), None);
            // From here on all of it is cleaned up, whatever happens.
            let film = Film { window: *window.as_ref().unwrap_or(&HWND::default()), dc, bitmap, before, bits, size };
            window?;
            Ok(film)
        }
    }

    /// Another size from now on; nothing is on it then, and it is seen with the next `show`.
    pub fn resize(&mut self, (wide, high): (u32, u32)) -> Result<()> {
        let size = (wide as i32, high as i32);
        if size == self.size {
            return Ok(());
        }
        unsafe {
            let (bitmap, bits) = paper(size)?;
            SelectObject(self.dc, bitmap.into());
            let _ = DeleteObject(self.bitmap.into());
            (self.bitmap, self.bits, self.size) = (bitmap, bits, size);
        }
        Ok(())
    }

    /// Blue, green, red and how solid, row by row from the top.
    pub fn pixels(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.size.0 * self.size.1 * 4) as usize) }
    }

    pub fn show(&self, corner: V2, alpha: f32) -> Result<()> {
        let at = POINT { x: corner.x.round() as i32, y: corner.y.round() as i32 };
        let size = SIZE { cx: self.size.0, cy: self.size.1 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(self.window, None, Some(&at), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA) }
    }
}

/// What a picture of this size is kept in.
fn paper(size: (i32, i32)) -> Result<(HBITMAP, *mut u8)> {
    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size.0, biHeight: -size.1, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
    let mut bits = std::ptr::null_mut();
    let bitmap = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)? };
    if bits.is_null() {
        let _ = unsafe { DeleteObject(bitmap.into()) };
        return Err(Error::from(E_FAIL));
    }
    Ok((bitmap, bits.cast()))
}

/// What is rolled up line by line, and how it gets there.
#[derive(Default)]
pub struct Roll {
    pub now: f32,
    to: f32,
    /// What the wheel has turned, until that is a whole line.
    turned: f32,
    since: Option<Instant>,
}

impl Roll {
    pub fn wheel(&mut self, notches: f32, most: usize) {
        self.turned -= notches;
        let whole = self.turned.trunc();
        self.turned -= whole;
        self.to(self.to + whole, most);
    }

    pub fn to(&mut self, line: f32, most: usize) {
        self.to = line.round().clamp(0.0, most as f32);
        if self.to != self.now {
            self.since.get_or_insert_with(Instant::now);
        }
    }

    /// There at once: what it is on has another size.
    pub fn set(&mut self, line: f32, most: usize) {
        self.to = line.round().clamp(0.0, most as f32);
        (self.now, self.since) = (self.to, None);
    }

    pub fn aim(&self) -> f32 {
        self.to
    }

    pub fn moves(&self) -> bool {
        self.since.is_some()
    }

    /// Whether it is elsewhere than before.
    pub fn step(&mut self) -> bool {
        let Some(since) = self.since else { return false };
        let gone = since.elapsed().as_secs_f32().min(0.05);
        self.since = Some(Instant::now());
        self.now += (self.to - self.now) * (1.0 - (-gone * 20.0).exp());
        if (self.to - self.now).abs() < 0.02 {
            (self.now, self.since) = (self.to, None);
        }
        true
    }
}

impl Drop for Film {
    fn drop(&mut self) {
        unsafe {
            if !self.window.is_invalid() {
                let _ = DestroyWindow(self.window);
            }
            SelectObject(self.dc, self.before);
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap.into());
        }
    }
}

thread_local! {
    static CURSOR: Cell<PCWSTR> = const { Cell::new(IDC_ARROW) };
}

/// How the pointer looks over the windows of this thread, from now on.
pub fn pointer(looks: PCWSTR) {
    if CURSOR.replace(looks) != looks {
        points();
    }
}

/// For WM_SETCURSOR.
pub fn points() -> LRESULT {
    if let Ok(cursor) = unsafe { LoadCursorW(None, CURSOR.get()) } {
        unsafe { SetCursor(Some(cursor)) };
    }
    LRESULT(1)
}

/// Over the corner a sheet is pulled by: -1 is the left one.
pub fn pulling(side: f32) -> PCWSTR {
    if side < 0.0 { IDC_SIZENESW } else { IDC_SIZENWSE }
}

/// How far the wheel was turned, in notches, and whether with Ctrl.
pub fn turned(w: usize) -> (f32, bool) {
    ((w >> 16) as u16 as i16 as f32 / 120.0, w & 8 != 0)
}

/// Where a test says the pointer is, so that it leaves the person's alone.
#[cfg(test)]
pub static HAND: std::sync::Mutex<Option<V2>> = std::sync::Mutex::new(None);

/// Where the pointer is.
pub fn hand() -> V2 {
    #[cfg(test)]
    if let Some(p) = *HAND.lock().unwrap() {
        return p;
    }
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    v(p.x as f32, p.y as f32)
}

/// The screen at this point, or the nearest one.
pub struct Under {
    pub name: String,
    pub all: Rect,
    /// 1 is 100%.
    pub scale: f32,
}

pub fn under(p: V2) -> Under {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: p.x as i32, y: p.y as i32 }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let _ = GetMonitorInfoW(monitor, (&raw mut info).cast());
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let r = info.monitorInfo.rcMonitor;
        let long = info.szDevice.iter().position(|c| *c == 0).unwrap_or(info.szDevice.len());
        Under { name: String::from_utf16_lossy(&info.szDevice[..long]), all: rect(r.left as f32, r.top as f32, r.right as f32, r.bottom as f32), scale: x as f32 / 96.0 }
    }
}

/// All of the sheet is on the screen; its shadow need not be.
pub fn inside(all: &Rect, corner: V2, size: V2) -> V2 {
    let off = size * 0.06;
    v(corner.x.min(all.right - size.x + off.x).max(all.left - off.x), corner.y.min(all.bottom - size.y + off.y).max(all.top - off.y))
}
