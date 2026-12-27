//! Whole surahs as their reciters recorded them, for "keep reciting": the
//! verses join as the reciter joined them, instead of being cut apart, and the
//! time each verse begins at says which one is being heard. From mp3quran.net,
//! as monQuran does it.
use crate::net;
use serde_json::Value;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// A reciter of ui/desk/looks.js, its number at mp3quran.net and its folder
/// there. The others are heard verse by verse.
const SOURCES: &[(&str, u32, &str)] = &[
    ("ar.alafasy", 123, "mishary-alafasy/r1"),
    ("ar.abdulbasitmurattal", 53, "abdulbasit-abdulsamad/r3"),
    ("ar.abdulsamad", 51, "abdulbasit-abdulsamad/r1"),
    ("ar.husary", 118, "mahmoud-husary/r1"),
    ("ar.husarymujawwad", 119, "mahmoud-husary/r2"),
    ("ar.minshawi", 112, "muhammad-minshawi/r1"),
    ("ar.mahermuaiqly", 133, "maher-muaiqly/r3"),
    ("ar.abdurrahmaansudais", 54, "abdulrahman-sudais/r1"),
    ("ar.saoodshuraym", 31, "saud-shuraim/r1"),
    ("ar.shaatree", 4, "abubakr-shatri/r1"),
    ("ar.ahmedajamy", 5, "ahmad-ajmi/r1"),
    ("ar.muhammadayyoub", 109, "muhammad-ayyub/r1"),
    ("ar.abdullahbasfar", 60, "abdullah-basfar/r1"),
    ("ar.hanirifai", 89, "hani-rifai/r1"),
    ("ar.aymanswoaid", 10925, "ayman-rushdi-swaid/r1"),
    ("ar.ibrahimakhbar", 1, "ibrahim-akhdar/r1"),
    ("ea.ghamadi_40kbps", 30, "saad-ghamdi/r1"),
    ("ea.yasser_ad-dussary_128kbps", 92, "yasser-dosari/r1"),
    ("ea.nasser_alqatami_128kbps", 86, "nasser-qatami/r1"),
    ("ea.fares_abbad_64kbps", 81, "fares-abbad/r1"),
    ("ea.abdullaah_3awwaad_al-juhaynee_128kbps", 62, "abdullah-juhani/r1"),
    ("ea.salah_al_budair_128kbps", 43, "salah-budair/r1"),
    ("ea.khaalid_abdullaah_al-qahtaanee_192kbps", 21, "khalid-qahtani/r1"),
    ("ea.muhsin_al_qasim_192kbps", 67, "abdulmohsen-qasim/r1"),
    ("ea.abdullah_matroud_128kbps", 59, "abdullah-matrood/r1"),
    ("ea.ali_jaber_64kbps", 76, "ali-jaber/r1"),
    ("ea.salaah_abdulrahman_bukhatir_128kbps", 46, "salah-bukhatir/r1"),
    ("ea.akram_alalaqimy_128kbps", 10, "akram-alaqmi/r1"),
    ("ea.sahl_yassin_128kbps", 32, "sahl-yassin/r1"),
    ("ea.ali_hajjaj_alsuesy_128kbps", 77, "ali-souissi/r1"),
    ("ea.mohammad_al_tablaway_128kbps", 106, "muhammad-tablawi/r1"),
    ("ea.mahmoud_ali_al_banna_32kbps", 122, "mahmoud-banna/r2"),
    ("ea.ahmed_neana_128kbps", 9, "ahmad-naina/r1"),
    ("ea.muhammad_abdulkareem_128kbps", 115, "muhammad-abdulkareem/r1"),
    ("ea.khalefa_al_tunaiji_64kbps", 24, "khalifa-tunaiji/r1"),
];

/// Where a reciter's whole surahs are: its number and its folder.
pub fn source(reciter: &str) -> Option<(u32, &'static str)> {
    SOURCES.iter().find(|s| s.0 == reciter).map(|s| (s.1, s.2))
}

/// The recording of surah `s`, from 0.
pub fn url(folder: &str, s: usize) -> String {
    format!("https://cdn.mp3quran.net/audio/{folder}/{:03}.mp3", s + 1)
}

/// The second each verse of surah `s` (from 0) begins at in that recording. It
/// stays on the computer after the first time; a list without every verse, or
/// out of order, is no use.
pub fn times(dir: &Path, read: u32, s: usize, verses: usize) -> Option<Vec<f64>> {
    let file = dir.join("audio").join("times").join(format!("{read}-{:03}.json", s + 1));
    if let Some(at) = std::fs::read_to_string(&file).ok().and_then(|text| parse(&text, verses)) {
        return Some(at);
    }
    let mut bytes = Vec::new();
    net::get(&format!("https://www.mp3quran.net/api/v3/ayat_timing?surah={}&read={read}", s + 1), |piece| {
        bytes.extend_from_slice(piece);
        if bytes.len() > 8 << 20 { Err("too much".into()) } else { Ok(()) }
    })
    .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let at = parse(&text, verses)?;
    if std::fs::create_dir_all(file.parent()?).is_ok() {
        let _ = std::fs::write(&file, text);
    }
    Some(at)
}

fn parse(text: &str, verses: usize) -> Option<Vec<f64>> {
    let all: Value = serde_json::from_str(text).ok()?;
    let mut at = vec![-1.0; verses];
    for one in all.as_array()? {
        let n = one["ayah"].as_u64()? as usize;
        if (1..=verses).contains(&n) {
            at[n - 1] = one["start_time"].as_f64()? / 1000.0;
        }
    }
    (verses > 0 && at.iter().all(|t| *t >= 0.0) && at.windows(2).all(|w| w[0] <= w[1])).then_some(at)
}

/// The most that one read gets.
const PIECE: usize = 256 << 10;
/// How far ahead of the player it fetches: some minutes of recitation.
const AHEAD: u64 = 3 << 20;
/// How much stays behind the player, for a decoder that looks back a little.
const BEHIND: u64 = 1 << 20;
/// A place this far past what is here is waited for, not fetched anew.
const NEAR: u64 = 512 << 10;

/// A recording on the internet, heard while it arrives, from any place in it.
/// Only some minutes of it are in memory at once, and nothing is kept on disk.
pub struct Remote {
    url: String,
    state: Arc<(Mutex<State>, Condvar)>,
}

#[derive(Default)]
struct State {
    /// The length of the whole, once the server has said it.
    size: u64,
    /// `bytes` begin at this place.
    start: u64,
    bytes: Vec<u8>,
    /// Which fetch is the one that counts.
    run: u64,
    /// That fetch has ended, at the end of the file or broken off.
    over: bool,
    /// Where the player read last.
    read: u64,
    /// When a fetch last ended without a byte: the next waits a little.
    failed: Option<Instant>,
}

impl Remote {
    pub fn new(url: String) -> Self {
        Self { url, state: Arc::default() }
    }

    /// The bytes from `at` on, as many as are here, and the length of the whole.
    pub fn read(&self, at: u64) -> Option<(Vec<u8>, u64)> {
        let (lock, wake) = &*self.state;
        let mut s = lock.lock().unwrap();
        let until = Instant::now() + Duration::from_secs(25);
        loop {
            if s.size > 0 && at >= s.size {
                return None;
            }
            let end = s.start + s.bytes.len() as u64;
            if s.run == 0 || at < s.start || at > end + NEAR {
                // A jump: from here on.
                (s.start, s.over, s.read) = (at, false, at);
                s.bytes.clear();
                self.fetch(&mut s, at);
            } else if s.over && (s.size == 0 || end < s.size) && end.saturating_sub(at) < AHEAD / 2 && s.failed.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
                // The connection broke off: on where it was, before it runs out.
                s.over = false;
                self.fetch(&mut s, end);
            }
            // After a jump the bytes begin elsewhere: what is here now counts.
            let end = s.start + s.bytes.len() as u64;
            if at >= s.start && at < end {
                s.read = at;
                let i = (at - s.start) as usize;
                let piece = s.bytes[i..(i + PIECE).min(s.bytes.len())].to_vec();
                let size = s.size;
                // What is far behind goes.
                if at - s.start > 2 * BEHIND {
                    let gone = (at - s.start - BEHIND) as usize;
                    s.bytes.drain(..gone);
                    s.start += gone as u64;
                }
                wake.notify_all();
                return Some((piece, size));
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            s = wake.wait_timeout(s, left.min(Duration::from_millis(500))).unwrap().0;
        }
    }

    /// From `from` on, appended to what is here; any other fetch stops.
    fn fetch(&self, s: &mut State, from: u64) {
        s.run += 1;
        let (run, state, url) = (s.run, self.state.clone(), self.url.clone());
        std::thread::spawn(move || {
            let (lock, wake) = &*state;
            let mut any = false;
            let _ = net::ask(&url, &format!("Range: bytes={from}-"), |bytes, whole| {
                let mut s = lock.lock().unwrap();
                loop {
                    if s.run != run {
                        return Err("another".into());
                    }
                    // Not too far ahead of the player.
                    if s.start + s.bytes.len() as u64 <= s.read + AHEAD {
                        break;
                    }
                    s = wake.wait_timeout(s, Duration::from_secs(1)).unwrap().0;
                }
                s.size = whole;
                s.bytes.extend_from_slice(bytes);
                any = true;
                wake.notify_all();
                Ok(())
            });
            let mut s = lock.lock().unwrap();
            if s.run == run {
                s.over = true;
                s.failed = (!any).then(Instant::now);
                wake.notify_all();
            }
        });
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        // The fetch sees it and stops.
        self.state.0.lock().unwrap().run += 1;
        self.state.1.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn every_source_is_a_reciter_of_the_page() {
        let page = include_str!("../ui/desk/looks.js");
        let list = page.split_once("RECITERS = [").unwrap().1.split_once("];").unwrap().0;
        for (key, read, folder) in SOURCES {
            assert!(list.contains(&format!("[\"{key}\"")), "{key}");
            assert!(*read > 0 && folder.contains('/') && !folder.contains(".."), "{key}");
        }
        assert_eq!(source("ar.alafasy"), Some((123, "mishary-alafasy/r1")));
        assert_eq!(source("nobody"), None);
        assert_eq!(url("mishary-alafasy/r1", 1), "https://cdn.mp3quran.net/audio/mishary-alafasy/r1/002.mp3");
    }

    #[test]
    fn times_come_in_seconds_and_in_order() {
        let text = r#"[{"ayah":1,"start_time":0,"end_time":12268},{"ayah":2,"start_time":12268,"end_time":17749},{"ayah":3,"start_time":17920}]"#;
        assert_eq!(parse(text, 3), Some(vec![0.0, 12.268, 17.92]));
        // One missing, out of order, or not a list: of no use.
        assert_eq!(parse(text, 4), None);
        assert_eq!(parse(r#"[{"ayah":1,"start_time":5000},{"ayah":2,"start_time":1000}]"#, 2), None);
        assert_eq!(parse("<html>", 1), None);
        // What is before the first verse doesn't count.
        assert_eq!(parse(r#"[{"ayah":0,"start_time":0},{"ayah":1,"start_time":6050}]"#, 1), Some(vec![6.05]));
    }

    /// A server of one file that answers ranges, and counts what was asked.
    fn serve(all: Vec<u8>) -> (String, Arc<Mutex<Vec<u64>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/a.mp3", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = asked.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let (mut stream, all, seen) = (stream.unwrap(), all.clone(), seen.clone());
                std::thread::spawn(move || {
                    let mut head = Vec::new();
                    let mut byte = [0u8; 1];
                    while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap_or(0) == 1 {
                        head.push(byte[0]);
                    }
                    let head = String::from_utf8_lossy(&head).to_lowercase();
                    let from: u64 = head.split_once("range: bytes=").and_then(|r| r.1.split_once('-')).and_then(|r| r.0.parse().ok()).unwrap_or(0);
                    seen.lock().unwrap().push(from);
                    let rest = &all[from as usize..];
                    let top = format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}\r\nConnection: close\r\n\r\n", rest.len(), all.len() - 1, all.len());
                    let _ = stream.write_all(top.as_bytes());
                    for part in rest.chunks(64 << 10) {
                        if stream.write_all(part).is_err() {
                            return;
                        }
                    }
                });
            }
        });
        (url, asked)
    }

    #[test]
    fn it_reads_on_and_jumps() {
        let all: Vec<u8> = (0..12u64 << 20).map(|i| (i * 7 % 251) as u8).collect();
        let (url, asked) = serve(all.clone());
        let remote = Remote::new(url);
        // On from the start, as a player reads: all of it the same as the file.
        let mut at = 0u64;
        while at < 5 << 20 {
            let (bytes, size) = remote.read(at).unwrap();
            assert!(!bytes.is_empty(), "nothing at {at}");
            assert_eq!(size, all.len() as u64);
            assert_eq!(bytes, all[at as usize..at as usize + bytes.len()]);
            at += bytes.len() as u64;
        }
        // A jump far ahead, and one back: each from where it is.
        for to in [10u64 << 20, 1 << 20] {
            let (bytes, _) = remote.read(to).unwrap();
            assert!(!bytes.is_empty(), "nothing at {to}");
            assert_eq!(bytes, all[to as usize..to as usize + bytes.len()]);
        }
        // Past the end there is nothing.
        assert!(remote.read(all.len() as u64).is_none());
        // Reading on asked for one range only; each jump for one more.
        let asked = asked.lock().unwrap().clone();
        assert_eq!(asked.iter().filter(|a| **a == 0).count(), 1, "{asked:?}");
        assert!(asked.contains(&(10 << 20)) && asked.contains(&(1 << 20)), "{asked:?}");
    }

    /// The real ones: the times of al-Fatiha, and the start of its recording.
    #[test]
    #[ignore]
    fn al_fatiha_is_there() {
        let dir = std::env::temp_dir().join("flix-desk-surahs");
        let at = times(&dir, 123, 0, 7).unwrap();
        assert!(at[0] < 1.0 && at[6] > 20.0, "{at:?}");
        let remote = Remote::new(url("mishary-alafasy/r1", 0));
        let (bytes, size) = remote.read(0).unwrap();
        assert!(size > 100_000 && (bytes.starts_with(b"ID3") || bytes[0] == 0xff));
    }
}
