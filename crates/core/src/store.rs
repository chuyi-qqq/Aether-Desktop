// Modified by Aether Desktop contributors on 2026-12-31, based on Smooth 0.6.0.
//! Things the user keeps: to-dos, own events, screen time. Plain JSON files, written atomically.
use crate::date::Date;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// Only a missing file can initialize empty data. Never move or replace an unreadable file.
pub fn read(path: &Path) -> std::io::Result<Option<String>> {
    use std::io::{Error, ErrorKind};
    for wait in [0, 40, 120, 240] {
        if wait > 0 {
            std::thread::sleep(std::time::Duration::from_millis(wait));
        }
        match std::fs::read(path) {
            Ok(b) => {
                let invalid = || Error::new(ErrorKind::InvalidData, "invalid text encoding");
                let text = if let Some(bytes) = b.strip_prefix(&[0xff, 0xfe]) {
                    let (words, tail) = bytes.as_chunks::<2>();
                    if !tail.is_empty() {
                        return Err(invalid());
                    }
                    String::from_utf16(&words.iter().copied().map(u16::from_le_bytes).collect::<Vec<_>>()).map_err(|_| invalid())?
                } else {
                    std::str::from_utf8(b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&b)).map_err(|_| invalid())?.to_owned()
                };
                return Ok(Some(text));
            }
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) if wait == 240 || !matches!(e.raw_os_error(), Some(32 | 33)) => return Err(e),
            Err(_) => {}
        }
    }
    unreachable!()
}

pub fn load<T: DeserializeOwned + Default>(path: &Path) -> std::io::Result<T> {
    match read(path)? {
        None => Ok(T::default()),
        Some(text) => serde_json::from_str(&text).map_err(std::io::Error::other),
    }
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    write_atomic(path, serde_json::to_string_pretty(value)?.as_bytes())
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    // Or a power cut could leave the new name with nothing behind it.
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

/// A timer that outlives a restart of the program.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeptTimer {
    pub total: i64,
    /// Milliseconds that were left when it was written down.
    pub left: i64,
    /// That moment, in seconds since 1970.
    pub at: i64,
    pub fraction_ms: u16,
    pub paused: bool,
    pub focus: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todo_id: Option<String>,
}
impl KeptTimer {
    /// Milliseconds left now, if it still runs.
    pub fn now(&self, utc: i64) -> Option<i64> {
        self.remaining_ms(utc.saturating_mul(1000))
    }

    pub fn remaining_ms(&self, utc_ms: i64) -> Option<i64> {
        if !(1..=86_400).contains(&self.total) || !(1..=self.total * 1000).contains(&self.left) || self.fraction_ms >= 1000 {
            return None;
        }
        let saved = self.at.saturating_mul(1000).saturating_add(i64::from(self.fraction_ms));
        let gone = if self.paused { 0 } else { utc_ms.saturating_sub(saved).max(0) };
        Some(self.left - gone).filter(|l| *l > 0)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Todo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub text: String,
    pub done: bool,
    pub day: Date,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnEvent {
    pub title: String,
    pub start: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScreenTime {
    /// Day → app → seconds.
    pub days: BTreeMap<String, BTreeMap<String, i64>>,
}

impl ScreenTime {
    pub fn add(&mut self, day: Date, app: &str, secs: i64) {
        *self.days.entry(day.key()).or_default().entry(app.to_string()).or_default() += secs;
        let oldest = day.add(-60).key();
        self.days.retain(|k, _| *k >= oldest);
    }
    pub fn total(&self, day: Date) -> i64 {
        self.days.get(&day.key()).map_or(0, |d| d.values().sum())
    }
    pub fn top(&self, day: Date, n: usize) -> Vec<(String, i64)> {
        let mut v: Vec<_> = self.days.get(&day.key()).into_iter().flatten().map(|(a, s)| (a.clone(), *s)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_todos_and_timers_need_no_rewrite() {
        let old = r#"{"text":"same","done":false,"day":{"y":2026,"m":12,"d":31}}"#;
        let todo: Todo = serde_json::from_str(old).unwrap();
        assert_eq!(todo.id, None);
        assert_eq!(serde_json::to_string(&todo).unwrap(), old);
        let mut timer: KeptTimer = serde_json::from_str(r#"{"focus":true,"paused":true,"total":30,"left":9000}"#).unwrap();
        assert_eq!(timer.todo_id, None);
        timer.todo_id = Some("unique".into());
        let encoded = serde_json::to_string(&timer).unwrap();
        assert_eq!(serde_json::from_str::<KeptTimer>(&encoded).unwrap(), timer);
    }
    #[test]
    fn a_timer_goes_on() {
        let t = KeptTimer { total: 600, left: 90_000, at: 1000, fraction_ms: 0, paused: false, focus: true, todo_id: None };
        assert_eq!((t.now(1002), t.now(990), t.now(1090)), (Some(88_000), Some(90_000), None));
        assert_eq!(KeptTimer { paused: true, ..t }.now(5000), Some(90_000));
        assert_eq!(KeptTimer::default().now(0), None);
    }
    #[test]
    fn kept_timer_uses_subsecond_wall_time_and_accepts_legacy_records() {
        let mut t: KeptTimer = serde_json::from_str(r#"{"total":60,"left":2400,"at":4}"#).unwrap();
        assert_eq!(t.remaining_ms(4100), Some(2300));
        t.fraction_ms = 980;
        assert_eq!(t.remaining_ms(5020), Some(2360));
        assert_eq!(t.remaining_ms(7380), None);
        t.paused = true;
        assert_eq!(t.remaining_ms(90000), Some(2400));
        t.left = i64::MAX;
        assert_eq!(t.remaining_ms(90000), None);
        t.total = i64::MAX;
        assert_eq!(t.remaining_ms(i64::MIN), None);
    }
    #[test]
    fn blocked_temp_output_preserves_previous_json() {
        let dir = std::env::temp_dir().join(format!("aether-blocked-{}-{:?}", std::process::id(), std::thread::current().id()));
        let p = dir.join("todos.json");
        save(&p, &vec![1, 2]).unwrap();
        let expected = std::fs::read(&p).unwrap();
        std::fs::create_dir_all(p.with_extension("tmp")).unwrap();
        assert!(save(&p, &vec![3]).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), expected);
        assert_eq!(load::<Vec<u32>>(&p).unwrap(), [1, 2]);
    }
    #[cfg(windows)]
    #[test]
    fn busy_json_is_not_an_empty_list() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = std::env::temp_dir().join(format!("aether-busy-{}-{:?}.json", std::process::id(), std::thread::current().id()));
        save(&p, &vec![7]).unwrap();
        let expected = std::fs::read(&p).unwrap();
        let lock = std::fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap();
        assert!(load::<Vec<u32>>(&p).is_err());
        drop(lock);
        assert_eq!(std::fs::read(&p).unwrap(), expected);
        assert_eq!(load::<Vec<u32>>(&p).unwrap(), [7]);
    }
    #[test]
    fn broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-test-{}.json", std::process::id()));
        std::fs::write(&p, "{oops").unwrap();
        assert!(load::<Vec<Todo>>(&p).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "{oops");
    }
    #[test]
    fn reads_what_editors_write() {
        let p = std::env::temp_dir().join(format!("aether-read-{}.txt", std::process::id()));
        for (bytes, text) in [(&b"\xef\xbb\xbf\xc5\xbb"[..], "Ż"), (b"\xff\xfe\x7b\x01a\0", "Ża")] {
            std::fs::write(&p, bytes).unwrap();
            assert_eq!(read(&p).unwrap().as_deref(), Some(text));
        }
        for bytes in [&b"a = \xaf"[..], b"\xff\xfe\x7b"] {
            std::fs::write(&p, bytes).unwrap();
            assert!(read(&p).is_err());
            assert_eq!(std::fs::read(&p).unwrap(), bytes);
        }
    }
    #[test]
    fn screen_time() {
        let mut s = ScreenTime::default();
        let d = Date::new(2026, 12, 24);
        s.add(d.add(-100), "Old", 5);
        s.add(d, "Edge", 60);
        s.add(d, "Notepad", 90);
        s.add(d, "Edge", 60);
        assert_eq!((s.total(d), s.top(d, 1)), (210, vec![("Edge".into(), 120)]));
        assert_eq!(s.days.len(), 1);
    }
}
