//! Optional local notification for completed Codex turns.
use crate::jobs::{codex_home, Link, Msg};
use smooth_core::completion::Recent;
use smooth_platform::util;
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
    time::Duration,
};
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
        Storage::FileSystem::{
            FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
            FILE_NOTIFY_CHANGE_SIZE,
        },
        System::Threading::WaitForSingleObject,
    },
};

pub struct Watch {
    pub id: Arc<()>,
    _cancel: mpsc::Sender<()>,
}
impl Watch {
    pub fn start(link: Link) -> Self {
        let (tx, rx) = mpsc::channel();
        let id = Arc::new(());
        let token = id.clone();
        util::thread("completion", move || {
            let Some(home) = codex_home() else { return };
            let root = home.join("sessions");
            let mut reader = Reader::default();
            let since = util::now();
            loop {
                if reader.poll(&root, since, util::now()) {
                    link.send(Msg::CodexDone(token.clone()));
                }
                if !matches!(rx.recv_timeout(Duration::from_secs(2)), Err(mpsc::RecvTimeoutError::Timeout)) {
                    break;
                }
            }
        });
        Self { id, _cancel: tx }
    }
}

// One notification per month avoids repeatedly opening every archived conversation.
struct Changes(HANDLE);
impl Changes {
    fn start(dir: &Path) -> Option<Self> {
        let h = unsafe {
            FindFirstChangeNotificationW(&HSTRING::from(dir.as_os_str()), true, FILE_NOTIFY_CHANGE_SIZE | FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME)
        }
        .ok()?;
        if h.is_invalid() {
            None
        } else {
            Some(Self(h))
        }
    }
    fn changed(&self) -> Option<bool> {
        unsafe {
            match WaitForSingleObject(self.0, 0) {
                WAIT_TIMEOUT => Some(false),
                WAIT_OBJECT_0 => FindNextChangeNotification(self.0).ok().map(|_| true),
                _ => None,
            }
        }
    }
}
impl Drop for Changes {
    fn drop(&mut self) {
        unsafe {
            let _ = FindCloseChangeNotification(self.0);
        }
    }
}

#[derive(Default)]
struct Reader {
    watches: HashMap<PathBuf, Changes>,
    offsets: HashMap<PathBuf, u64>,
    recent: Recent,
    started: bool,
}

fn newest(dir: &Path, digits: usize) -> Vec<PathBuf> {
    let mut list: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|x| x.file_name().to_str().is_some_and(|s| s.len() == digits && s.bytes().all(|c| c.is_ascii_digit())) && x.file_type().is_ok_and(|t| t.is_dir()))
        .map(|x| x.path())
        .collect();
    list.sort_unstable_by(|a, b| b.cmp(a));
    list
}
impl Reader {
    fn poll(&mut self, root: &Path, since: i64, now: i64) -> bool {
        let mut done = false;
        let mut watches = HashMap::new();
        let mut days = Vec::new();
        for (i, month) in newest(root, 4).into_iter().flat_map(|y| newest(&y, 2)).enumerate() {
            let watch = self.watches.remove(&month);
            let changed = watch.as_ref().and_then(Changes::changed);
            let watch = if changed.is_none() { Changes::start(&month) } else { watch };
            if changed != Some(false) || i == 0 {
                let limit = if changed == Some(false) { 2 } else { usize::MAX };
                days.extend(newest(&month, 2).into_iter().take(limit));
            }
            if let Some(w) = watch {
                watches.insert(month, w);
            }
        }
        self.watches = watches;
        if !self.started || self.offsets.len() > 100_000 {
            self.offsets.retain(|p, _| p.is_file());
        }
        for day in days {
            for entry in std::fs::read_dir(day).into_iter().flatten().flatten() {
                if !entry.file_name().to_str().is_some_and(|s| s.starts_with("rollout-") && s.ends_with(".jsonl")) || !entry.file_type().is_ok_and(|t| t.is_file()) {
                    continue;
                }
                let path = entry.path();
                // Windows directory entries can report the previous length until the writer closes.
                let Ok(meta) = std::fs::metadata(&path) else { continue };
                let end = meta.len();
                let offset = self.offsets.get(&path).copied().unwrap_or(if self.started { 0 } else { end });
                let read = if offset < end { self.appended(&path, offset, end, since, now, &mut done).unwrap_or(offset) } else { end };
                self.offsets.insert(path, read);
            }
        }
        self.started = true;
        done
    }
    fn appended(&mut self, path: &Path, offset: u64, end: u64, since: i64, now: i64, done: &mut bool) -> Option<u64> {
        let mut f = File::open(path).ok()?;
        let start = offset.max(end.saturating_sub(512 * 1024));
        f.seek(SeekFrom::Start(start)).ok()?;
        let mut bytes = Vec::new();
        f.take(end - start).read_to_end(&mut bytes).ok()?;
        // Leave a partially written last row until its newline arrives.
        let Some(last) = bytes.iter().rposition(|b| *b == b'\n') else { return Some(start) };
        for row in bytes[..=last].split(|b| *b == b'\n') {
            *done |= self.recent.accept(row, since, now);
        }
        Some(start + last as u64 + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_session_is_observed_without_replaying_history() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("aether-long-{}-{}", std::process::id(), util::now()));
        for day in 1..=12 {
            std::fs::create_dir_all(dir.join(format!("2026/10/{day:02}"))).unwrap();
        }
        std::fs::create_dir_all(dir.join("2026/11/01")).unwrap();
        let path = dir.join("2026/10/01/rollout-fixture.jsonl");
        let line = r#"{"timestamp":100,"type":"event_msg","payload":{"type":"task_complete","turn_id":"archived"}}"#;
        std::fs::write(&path, format!("{}\n", line.replace("archived", "old"))).unwrap();
        let mut reader = Reader::default();
        assert!(!reader.poll(&dir, 99, 100));
        let mut f = std::fs::OpenOptions::new().append(true).open(path).unwrap();
        writeln!(f, "{line}").unwrap();
        drop(f);
        assert!((0..20).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            reader.poll(&dir, 99, 102)
        }));
        assert!(!reader.poll(&dir, 99, 103));
    }

    #[test]
    fn append_partial_and_duplicate() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("aether-fixture-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let day = dir.join("2026/12/01");
        std::fs::create_dir_all(&day).unwrap();
        let mut f = File::create_new(day.join("rollout-example.jsonl")).unwrap();
        let line = r#"{"timestamp":100,"type":"event_msg","payload":{"type":"task_complete","turn_id":"ok"}}"#;
        writeln!(f, "{}", line.replace("ok", "earlier")).unwrap();
        let mut r = Reader::default();
        assert!(!r.poll(&dir, 99, 100));
        write!(f, "{line}").unwrap();
        assert!(!r.poll(&dir, 99, 101));
        writeln!(f).unwrap();
        assert!(r.poll(&dir, 99, 102));
        writeln!(f, "{line}").unwrap();
        assert!(!r.poll(&dir, 99, 103));
    }
}
