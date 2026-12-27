//! The sheets the person has written: they are kept in a file, and hang where
//! they were put until their time is over or somebody takes them down. The
//! creature gives the paper, and has nothing more to do with them.
use super::film::under;
use super::pinned::{Done, Pinned};
use super::writer::{Answer, What, Writer};
use crate::draw::note::{painter, Cut, Tone};
use crate::draw::picture::Picture;
use crate::geom::{v, V2};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "notes.json";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Kept {
    text: String,
    #[serde(default)]
    tone: Tone,
    #[serde(default, skip_serializing_if = "Cut::usual")]
    cut: Cut,
    /// Where its pin is on the desktop, in pixels.
    at: [i32; 2],
    /// When it goes, in seconds since 1970; without that somebody takes it down.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<i64>,
}

struct One {
    id: u32,
    kept: Kept,
    hangs: Option<Pinned>,
}

/// What comes back from the sheets, each of which has a thread of its own.
pub enum Word {
    /// With this on it: that may be another by now.
    Drawn { id: u32, text: String, picture: Picture, pin: V2 },
    Done(u32, Done),
    Answer(u32, Answer),
}
type Tell = Arc<dyn Fn(Word) + Send + Sync>;

pub struct Notes {
    folder: Option<PathBuf>,
    tell: Tell,
    all: Vec<One>,
    /// The one that is written on, and its number.
    writer: Option<(u32, Writer)>,
    next: u32,
    /// The screen a game or a film has for itself.
    away: Option<String>,
    arabic: bool,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}

/// One that can't be read takes no other along.
fn read(folder: &Path) -> Vec<Kept> {
    let text = std::fs::read_to_string(folder.join(FILE)).unwrap_or_default();
    serde_json::from_str::<Vec<serde_json::Value>>(&text).unwrap_or_default().into_iter().filter_map(|one| serde_json::from_value::<Kept>(one).ok()).map(|one| Kept { cut: one.cut.fit(), ..one }).collect()
}

/// First beside it, as with how it is.
fn write(folder: &Path, all: &[&Kept]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let new = folder.join("notes.json.new");
    std::fs::write(&new, serde_json::to_string_pretty(all)?)?;
    std::fs::rename(new, folder.join(FILE))
}

fn place(at: [i32; 2]) -> V2 {
    v(at[0] as f32, at[1] as f32)
}

impl Notes {
    pub fn new(folder: Option<PathBuf>, arabic: bool, tell: impl Fn(Word) + Send + Sync + 'static) -> Notes {
        let all: Vec<One> = folder.as_deref().map(read).unwrap_or_default().into_iter().zip(1..).map(|(kept, id)| One { id, kept, hangs: None }).collect();
        let mut notes = Notes { folder, tell: Arc::new(tell), next: all.len() as u32 + 1, all, writer: None, away: None, arabic };
        if notes.all.iter().any(|o| o.kept.until.is_some_and(|t| t <= now())) {
            notes.all.retain(|o| o.kept.until.is_none_or(|t| t > now()));
            notes.save();
        }
        notes.draw(notes.all.iter().map(|o| o.id).collect());
        notes
    }

    pub fn arabic(&mut self, on: bool) {
        self.arabic = on;
    }

    fn what(&self, kept: &Kept) -> What {
        What { text: kept.text.clone(), tone: kept.tone, cut: kept.cut, arabic: self.arabic, scale: under(place(kept.at)).scale }
    }

    fn save(&self) {
        if let Some(folder) = &self.folder {
            let _ = write(folder, &self.all.iter().map(|o| &o.kept).collect::<Vec<_>>());
        }
    }

    /// What is needed to draw takes a moment, and nobody waits for that.
    fn draw(&self, ids: Vec<u32>) {
        let some: Vec<(u32, What)> = self.all.iter().filter(|o| ids.contains(&o.id)).map(|o| (o.id, self.what(&o.kept))).collect();
        if some.is_empty() {
            return;
        }
        let tell = self.tell.clone();
        let run = move || {
            let Ok(mut painter) = painter() else { return };
            for (id, what) in some {
                if let Ok((picture, pin)) = what.letter().and_then(|letter| what.drawn(&mut painter, &letter, 0.0)) {
                    tell(Word::Drawn { id, text: what.text, picture, pin });
                }
            }
        };
        let _ = std::thread::Builder::new().name("mishmish-notes".into()).spawn(run);
    }

    /// Takes a new sheet, with its middle there. There is only one at a time.
    pub fn write(&mut self, at: V2) {
        if let Some((_, writer)) = &self.writer {
            return writer.front();
        }
        let id = self.next;
        self.next += 1;
        // Of the same color as the last one, as large, and with such letters.
        let (tone, cut) = self.all.last().map(|o| (o.kept.tone, Cut { letters: o.kept.cut.letters, size: o.kept.cut.size, ..Cut::default() })).unwrap_or_default();
        self.open(id, What { text: String::new(), tone, cut, arabic: self.arabic, scale: 1.0 }, false, at);
    }

    fn open(&mut self, id: u32, what: What, known: bool, at: V2) {
        let tell = self.tell.clone();
        self.writer = Some((id, Writer::new(what, known, at, move |answer| tell(Word::Answer(id, answer)))));
    }

    /// `stays` is for how many seconds a sheet hangs that is pinned now.
    pub fn hear(&mut self, word: Word, stays: u32) {
        match word {
            Word::Drawn { id, text, picture, pin } => match self.all.iter().find(|o| o.id == id) {
                Some(one) if one.kept.text != text => {}
                Some(One { hangs: Some(_), .. }) => {}
                _ => self.hang(id, picture, pin),
            },
            Word::Done(id, Done::Clicked(p, up)) => {
                let Some(what) = self.all.iter().find(|o| o.id == id).map(|o| self.what(&o.kept)) else { return };
                let Some(text) = what.ticked(p, up) else {
                    return self.hear(Word::Done(id, Done::Asked), stays);
                };
                if let Some(one) = self.all.iter_mut().find(|o| o.id == id) {
                    one.kept.text = text.clone();
                    if let Some(hangs) = &one.hangs {
                        hangs.write(text);
                    }
                }
                self.save();
            }
            Word::Done(id, Done::Cut(cut, to)) => {
                if let Some(one) = self.all.iter_mut().find(|o| o.id == id) {
                    one.kept.cut = cut;
                    one.kept.at = [to.x.round() as i32, to.y.round() as i32];
                    self.save();
                }
            }
            Word::Done(id, Done::Asked) => {
                if let Some((_, writer)) = &self.writer {
                    return writer.front();
                }
                let Some(one) = self.all.iter_mut().find(|o| o.id == id) else { return };
                one.hangs = None;
                let Some((what, at)) = self.all.iter().find(|o| o.id == id).map(|o| (self.what(&o.kept), place(o.kept.at))) else { return };
                // The pin is near the upper edge, and the sheet below that.
                let middle = at + what.below();
                self.open(id, what, true, middle);
            }
            Word::Done(id, Done::Moved(to)) => {
                if let Some(one) = self.all.iter_mut().find(|o| o.id == id) {
                    one.kept.at = [to.x.round() as i32, to.y.round() as i32];
                    self.save();
                }
            }
            Word::Done(id, Done::Over) | Word::Answer(id, Answer::Remove) => {
                self.closed(id);
                self.all.retain(|o| o.id != id);
                self.save();
            }
            Word::Answer(id, Answer::Cancel) => {
                if self.closed(id) {
                    self.draw(vec![id]);
                }
            }
            Word::Answer(id, Answer::Pin { what: What { text, tone, cut, .. }, picture, pin, at }) => {
                self.closed(id);
                let kept = Kept { text, tone, cut, at: [at.x.round() as i32, at.y.round() as i32], until: (stays > 0).then(|| now() + stays as i64) };
                match self.all.iter_mut().find(|o| o.id == id) {
                    Some(one) => one.kept = kept,
                    None => self.all.push(One { id, kept, hangs: None }),
                }
                self.save();
                self.hang(id, picture, pin);
            }
        }
    }

    /// Whether that was the one that is written on.
    fn closed(&mut self, id: u32) -> bool {
        self.writer.take_if(|(now, _)| *now == id).is_some()
    }

    fn hang(&mut self, id: u32, picture: Picture, pin: V2) {
        let (tell, away) = (self.tell.clone(), self.away.clone());
        let Some(what) = self.all.iter().find(|o| o.id == id).map(|o| self.what(&o.kept)) else { return };
        let Some(one) = self.all.iter_mut().find(|o| o.id == id) else { return };
        // A moment at least: one whose time is over says so itself.
        let left = one.kept.until.map_or(0, |t| (t - now()).clamp(1, u32::MAX as i64) as u32);
        one.hangs = Pinned::own(what, picture, pin, place(one.kept.at), left, move |done| tell(Word::Done(id, done)));
        if let (Some(hangs), true) = (&one.hangs, away.is_some_and(|name| name == under(place(one.kept.at)).name)) {
            hangs.seen(false);
        }
    }

    /// Not over a game or a film; afterwards they are there again.
    pub fn away(&mut self, screen: Option<&str>) {
        if self.away.as_deref() == screen {
            return;
        }
        self.away = screen.map(String::from);
        for one in &self.all {
            if let Some(hangs) = &one.hangs {
                hangs.seen(screen.is_none_or(|name| name != under(place(one.kept.at)).name));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn picture() -> Picture {
        Picture { width: 4, height: 4, pixels: vec![0; 64] }
    }

    #[test]
    fn what_was_written_is_there_the_next_time() {
        let folder = std::env::temp_dir().join(format!("mishmish-notes-{}", std::process::id()));
        assert!(read(&folder).is_empty());
        let start = || Notes::new(Some(folder.clone()), true, |_| {});
        let mut notes = start();
        let pin = |text: &str, x: f32| Answer::Pin { what: What { text: text.into(), tone: Tone::Pink, cut: Cut::default(), arabic: true, scale: 1.0 }, picture: picture(), pin: v(2.0, 1.0), at: v(x, 90.0) };
        notes.hear(Word::Answer(1, pin("خبز\nوحليب", 300.0)), 0);
        notes.hear(Word::Answer(2, pin("later", 700.0)), 3600);
        let kept = read(&folder);
        assert_eq!((kept[0].text.as_str(), kept[0].tone, kept[0].at, kept[0].until), ("خبز\nوحليب", Tone::Pink, [300, 90], None));
        // One from before there were colors.
        assert_eq!(serde_json::from_str::<Kept>(r#"{ "text": "a", "at": [1, 2] }"#).unwrap().tone, Tone::Yellow);
        assert!(kept[1].until.is_some_and(|t| (3598..=3600).contains(&(t - now()))));
        // Moved, and written anew: it is still the same one.
        notes.hear(Word::Done(1, Done::Moved(v(310.4, 95.0))), 0);
        notes.hear(Word::Answer(1, pin("خبز", 310.0)), 0);
        assert_eq!((read(&folder).len(), read(&folder)[0].text.as_str()), (2, "خبز"));
        // Pulled longer: that is kept, and one of the usual size says nothing of it.
        assert!(!std::fs::read_to_string(folder.join(FILE)).unwrap().contains("cut"));
        let cut = Cut { high: 160.0, letters: 0.8, ..Cut::default() };
        notes.hear(Word::Done(1, Done::Cut(cut, v(310.0, 95.0))), 0);
        assert_eq!((read(&folder)[0].cut, read(&folder)[1].cut), (cut, Cut::default()));
        assert_eq!(serde_json::from_str::<Kept>(r#"{ "text": "a", "at": [1, 2], "cut": { "wide": 200 } }"#).unwrap().cut, Cut { wide: 200.0, ..Cut::default() });
        drop(notes);
        // One is too old by now, and one can't be read.
        let mut old = kept.clone();
        old[1].until = Some(now() - 5);
        write(&folder, &old.iter().collect::<Vec<_>>()).unwrap();
        let text = std::fs::read_to_string(folder.join(FILE)).unwrap().replacen('[', "[ { \"text\": 7 },", 1);
        std::fs::write(folder.join(FILE), text).unwrap();
        let mut notes = start();
        assert_eq!((notes.all.len(), read(&folder)), (1, vec![kept[0].clone()]));
        notes.hear(Word::Answer(1, Answer::Remove), 0);
        assert!(read(&folder).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// On the desktop itself, for some seconds: it hangs, is hidden for a game,
    /// and goes by itself.
    #[test]
    #[ignore]
    fn it_hangs_there_and_goes() {
        use windows::core::{w, PCWSTR};
        use windows::Win32::System::Threading::GetCurrentProcessId;
        use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId, IsWindowVisible};
        let nap = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
        let words = Arc::new(Mutex::new(Vec::new()));
        let to = words.clone();
        let mut notes = Notes::new(None, true, move |word| to.lock().unwrap().push(word));
        let what = What { text: "☐ اشترِ الخبز".into(), tone: Tone::Yellow, cut: Cut::default(), arabic: true, scale: under(v(500.0, 300.0)).scale };
        let (one, pin) = what.drawn(&mut painter().unwrap(), &what.letter().unwrap(), 0.0).unwrap();
        notes.hear(Word::Answer(1, Answer::Pin { what: what.clone(), picture: one, pin, at: v(500.0, 300.0) }), 3);
        nap(800);
        // Not one that the person has on the desktop.
        let mut window = None;
        loop {
            window = Some(unsafe { FindWindowExW(None, window, w!("Mishmish.Note"), PCWSTR::null()) }.unwrap());
            let mut whose = 0;
            unsafe { GetWindowThreadProcessId(window.unwrap(), Some(&mut whose)) };
            if whose == unsafe { GetCurrentProcessId() } {
                break;
            }
        }
        let window = window.unwrap();
        let seen = || unsafe { IsWindowVisible(window) }.as_bool();
        assert!(seen());
        // Ticked off, it is the same window.
        let hit = (-120..120).flat_map(|x| (-100..100).step_by(4).map(move |y| v(x as f32, y as f32))).find(|p| what.ticked(*p, 0.0).is_some());
        notes.hear(Word::Done(1, Done::Clicked(hit.expect("there is a box"), 0.0)), 3);
        assert_eq!(notes.all[0].kept.text, "☑ اشترِ الخبز");
        nap(400);
        assert!(seen() && notes.writer.is_none() && words.lock().unwrap().is_empty());
        let screen = under(v(500.0, 300.0)).name;
        notes.away(Some(&screen));
        nap(200);
        assert!(!seen());
        notes.away(None);
        nap(200);
        assert!(seen());
        nap(2300);
        assert!(!seen());
        assert!(matches!(words.lock().unwrap()[..], [Word::Done(1, Done::Over)]));
    }
}
