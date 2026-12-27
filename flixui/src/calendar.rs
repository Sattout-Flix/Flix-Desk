//! Days, months and hours in the words of a language, also by the calendar of
//! Umm al-Qura, for any time zone. Windows brings the ICU library for it.
use std::collections::HashMap;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::Globalization::*;
use windows_sys::Win32::System::Time::*;

/// A moment, in milliseconds since 1970.
pub type Moment = f64;

pub fn now() -> Moment {
    // A moment to show instead, to compare pictures with the browser's: FLIX_NOW, as 2026-12-26T08:47:00Z.
    if let Some(fixed) = std::env::var("FLIX_NOW").ok().and_then(|t| iso(&t)) {
        return fixed;
    }
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

/// A moment written as 2026-12-26T08:47:00Z.
fn iso(t: &str) -> Option<Moment> {
    let n: Vec<i64> = t.trim_end_matches('Z').split(['-', 'T', ':']).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d, hh, mm, ss] = n[..] else { return None };
    // Days since 1970, by the civil calendar.
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * m2 + 2) / 5 + d - 1;
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    Some(((days * 86400 + hh * 3600 + mm * 60 + ss) * 1000) as f64)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// The calendar of most programs.
    Common,
    /// Umm al-Qura.
    Hijri,
}

/// What the clock and the calendar on the wall say.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Day {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    /// 0 is Sunday
    pub weekday: i32,
    pub hour: i32,
    pub minute: i32,
}

const HIJRI: &[u8] = b"en@calendar=islamic-umalqura\0";

/// Windows' own rules for a zone. They come with its updates, unlike those of
/// ICU, which here don't know that Egypt has summer time again.
fn rules(name: &str) -> Option<DYNAMIC_TIME_ZONE_INFORMATION> {
    static KNOWN: Mutex<Option<HashMap<String, Option<DYNAMIC_TIME_ZONE_INFORMATION>>>> = Mutex::new(None);
    *KNOWN.lock().unwrap().get_or_insert_default().entry(name.into()).or_insert_with(|| unsafe {
        let (mut id, mut e) = ([0u16; 128], 0);
        let n = ucal_getWindowsTimeZoneID(wide(name).as_ptr(), -1, id.as_mut_ptr(), 128, &mut e);
        let mut i = 0;
        let mut info: DYNAMIC_TIME_ZONE_INFORMATION = std::mem::zeroed();
        while n > 0 && EnumDynamicTimeZoneInformation(i, &mut info) == 0 {
            if info.TimeZoneKeyName[..n as usize + 1] == id[..n as usize + 1] {
                return Some(info);
            }
            i += 1;
        }
        None
    })
}

/// How far the zone is ahead of Greenwich then, in milliseconds. Without a
/// name it is the computer's own.
pub fn ahead(tz: Option<&str>, at: Moment) -> f64 {
    const EPOCH: f64 = 11_644_473_600e3;
    let rules = tz.and_then(rules);
    if tz.is_some() && rules.is_none() {
        return with(tz, Kind::Common, at, |c, e| unsafe { (ucal_get(c.cast(), UCAL_ZONE_OFFSET, e) + ucal_get(c.cast(), UCAL_DST_OFFSET, e)) as f64 }).unwrap_or(0.0);
    }
    unsafe {
        // Whole seconds: the parts below one would be lost on the way.
        let since = ((at / 1e3).floor() * 1e3 + EPOCH) as u64 * 10_000;
        let (mut there, mut utc, mut local): (FILETIME, SYSTEMTIME, SYSTEMTIME) = std::mem::zeroed();
        FileTimeToSystemTime(&FILETIME { dwLowDateTime: since as u32, dwHighDateTime: (since >> 32) as u32 }, &mut utc);
        if SystemTimeToTzSpecificLocalTimeEx(rules.as_ref().map_or(std::ptr::null(), |r| r), &utc, &mut local) == 0 || SystemTimeToFileTime(&local, &mut there) == 0 {
            return 0.0;
        }
        (((there.dwHighDateTime as u64) << 32 | there.dwLowDateTime as u64) as f64 - since as f64) / 1e4
    }
}

/// A calendar at that moment. The zone is one of ICU, or none for Greenwich.
fn with<T>(tz: Option<&str>, kind: Kind, at: Moment, what: impl FnOnce(*const *const core::ffi::c_void, &mut UErrorCode) -> T) -> Option<T> {
    let (name, locale) = (wide(tz.unwrap_or("UTC")), if kind == Kind::Hijri { HIJRI } else { b"en\0" });
    unsafe {
        let mut e: UErrorCode = 0;
        let c = ucal_open(name.as_ptr(), -1, locale.as_ptr(), if kind == Kind::Hijri { UCAL_DEFAULT } else { UCAL_GREGORIAN }, &mut e);
        if e > 0 || c.is_null() {
            return None;
        }
        ucal_setMillis(c, at, &mut e);
        let out = what(c.cast(), &mut e);
        ucal_close(c);
        (e <= 0).then_some(out)
    }
}

pub fn day(tz: Option<&str>, kind: Kind, at: Moment) -> Day {
    with(None, kind, at + ahead(tz, at), |c, e| {
        let mut get = |field| unsafe { ucal_get(c.cast(), field, e) };
        Day { year: get(UCAL_YEAR), month: get(UCAL_MONTH) + 1, day: get(UCAL_DATE), weekday: get(UCAL_DAY_OF_WEEK) - 1, hour: get(UCAL_HOUR_OF_DAY), minute: get(UCAL_MINUTE) }
    })
    .unwrap_or(Day { year: 1970, month: 1, day: 1, weekday: 4, hour: 0, minute: 0 })
}

/// The name of the computer's own time zone, as `Asia/Riyadh`.
pub fn own_zone() -> String {
    let mut name = [0u16; 64];
    let mut e = 0;
    let n = unsafe { ucal_getDefaultTimeZone(name.as_mut_ptr(), 64, &mut e) };
    String::from_utf16_lossy(&name[..n.clamp(0, 63) as usize])
}

/// A moment in words. `parts` names what is wanted, as `EEEEdMMMMy`; the
/// language decides the order. The digits are always 0 to 9.
pub fn say(english: bool, kind: Kind, parts: &str, tz: Option<&str>, at: Moment) -> String {
    let locale: &[u8] = match (english, kind) {
        (true, Kind::Common) if parts.contains('h') => b"en_US\0",
        (true, Kind::Common) => b"en_GB\0",
        (true, Kind::Hijri) => HIJRI,
        (false, Kind::Common) => b"ar@numbers=latn\0",
        (false, Kind::Hijri) => b"ar_SA@calendar=islamic-umalqura;numbers=latn\0",
    };
    unsafe {
        let (mut e, mut pattern, mut text) = (0, [0u16; 128], [0u16; 256]);
        let best = udatpg_open(locale.as_ptr(), &mut e);
        let skeleton: Vec<u16> = parts.encode_utf16().collect();
        let n = udatpg_getBestPatternWithOptions(best, skeleton.as_ptr(), skeleton.len() as i32, UDATPG_MATCH_HOUR_FIELD_LENGTH, pattern.as_mut_ptr(), 128, &mut e);
        udatpg_close(best);
        let f = udat_open(UDAT_PATTERN, UDAT_PATTERN, locale.as_ptr(), wide("UTC").as_ptr(), -1, pattern.as_ptr(), n, &mut e);
        if e > 0 || f.is_null() {
            return String::new();
        }
        let n = udat_format(f.cast(), at + ahead(tz, at), text.as_mut_ptr(), 256, std::ptr::null_mut(), &mut e);
        udat_close(f);
        String::from_utf16_lossy(&text[..n.clamp(0, 255) as usize])
    }
}

/// Two words in the order of the alphabet of a language, as Intl.Collator has them.
pub fn compare(english: bool, a: &str, b: &str) -> std::cmp::Ordering {
    thread_local! {
        static COLLATORS: std::cell::RefCell<[Option<usize>; 2]> = const { std::cell::RefCell::new([None, None]) };
    }
    let c = COLLATORS.with(|all| {
        let mut all = all.borrow_mut();
        *all[english as usize].get_or_insert_with(|| unsafe {
            let mut e = 0;
            ucol_open(if english { b"en\0".as_ptr() } else { b"ar\0".as_ptr() }, &mut e) as usize
        })
    });
    if c == 0 {
        return a.cmp(b);
    }
    let (x, y): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
    match unsafe { ucol_strcoll(c as *const _, x.as_ptr(), x.len() as i32, y.as_ptr(), y.len() as i32) } {
        UCOL_LESS => std::cmp::Ordering::Less,
        UCOL_GREATER => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    }
}

/// `٠` to `٩` for 0 to 9.
pub fn arabic(text: &str) -> String {
    text.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32(0x660 + d)).unwrap_or(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_read() {
        assert_eq!(iso("1970-01-02T00:00:00Z"), Some(86_400_000.0));
        assert_eq!(iso("2026-12-26T08:47:00Z"), Some(1_798_274_820_000.0));
    }
}

#[cfg(test)]
mod say_tests {
    use super::*;

    /// The words of the panel's dates, to set beside the browser's (run with --nocapture).
    #[test]
    fn dates_in_words() {
        let at = now();
        for en in [false, true] {
            for (kind, parts) in [(Kind::Common, "EEEEdMMMMy"), (Kind::Hijri, "dMMMMy"), (Kind::Common, "EEEE"), (Kind::Common, "MMMMy"), (Kind::Hijri, "d"), (Kind::Hijri, "MMMMy")] {
                println!("SAY {en} {parts} [{}]", say(en, kind, parts, None, at));
            }
        }
    }
}
