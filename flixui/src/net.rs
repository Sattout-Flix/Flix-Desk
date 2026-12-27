//! What the page asks of the internet, as fetch() does: with Windows' own WinHTTP, on a
//! thread of its own, the answer handed back to be read when it comes.
use std::ffi::c_void;
use std::sync::mpsc::{channel, Receiver};
use windows_sys::Win32::Networking::WinHttp::*;

/// Closed when it goes out of sight, the later ones first.
struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Self, String> {
        if handle.is_null() { Err(error()) } else { Ok(Self(handle)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn error() -> String {
    format!("internet {}", unsafe { windows_sys::Win32::Foundation::GetLastError() })
}

fn yes(ok: i32) -> Result<(), String> {
    if ok != 0 { Ok(()) } else { Err(error()) }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// The words at an address, if it answers 200.
pub fn get_text(url: &str) -> Result<String, String> {
    let (secure, rest) = match url.split_once("://") {
        Some(("https", rest)) => (true, rest),
        Some(("http", rest)) => (false, rest),
        _ => return Err("not an address".into()),
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let port = if secure { 443 } else { 80 };
    let agent = wide(concat!("FlixDesk/", env!("CARGO_PKG_VERSION")));
    let mut out = Vec::new();
    unsafe {
        let session = Handle::new(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0))?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 15_000);
        let server = Handle::new(WinHttpConnect(session.0, wide(host).as_ptr(), port, 0))?;
        let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let request = Handle::new(WinHttpOpenRequest(server.0, wide("GET").as_ptr(), wide(&format!("/{path}")).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), flags))?;
        yes(WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0))?;
        yes(WinHttpReceiveResponse(request.0, std::ptr::null_mut()))?;
        let (mut status, mut size) = (0u32, 4u32);
        yes(WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, std::ptr::null(), (&raw mut status).cast(), &mut size, std::ptr::null_mut()))?;
        if status != 200 {
            return Err(format!("answer {status}"));
        }
        let mut buffer = vec![0u8; 1 << 15];
        loop {
            let mut n = 0;
            yes(WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut n))?;
            if n == 0 {
                break;
            }
            out.extend_from_slice(&buffer[..n as usize]);
            if out.len() > 4 << 20 {
                return Err("too long".into());
            }
        }
    }
    String::from_utf8(out).map_err(|_| "not words".into())
}

/// Asked on a thread of its own: the answer comes on the receiver, none if it failed.
pub fn ask(url: String) -> Receiver<Option<String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(get_text(&url).ok());
    });
    rx
}

/// As encodeURIComponent writes a word into an address.
pub fn escape(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
