// Aether Desktop contributors, 2026-12-31.
// User-selected local lyrics only. Never use player metadata as a path.
use crate::jobs::{Link, Msg};
use smooth_platform::{
    audio::reference::{self, Reference},
    media::{Clock, Track},
    util,
};
use std::sync::Arc;
use std::{io::Read, path::PathBuf, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Folder,
    Reload,
    Align,
    Adjust(i64),
    Reset,
}
#[derive(Default, Debug)]
pub struct Line {
    at: i64,
    pub text: String,
    translation: String,
    words: Vec<(i64, usize)>,
}

fn stamp(s: &str) -> Option<i64> {
    let (m, s) = s.split_once(':')?;
    let (s, f) = s.split_once('.').unwrap_or((s, ""));
    if f.len() > 3 || ![m, s, f].iter().all(|part| part.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let m = m.parse::<u16>().ok()?;
    let s = s.parse::<u8>().ok()?;
    if s >= 60 || m > 1440 {
        return None;
    }
    Some((i64::from(m) * 60 + i64::from(s)) * 1000 + f.parse::<i64>().unwrap_or(0) * 10i64.pow(3 - f.len() as u32))
}
pub(crate) fn parse(raw: &str) -> Vec<Line> {
    let mut result = Vec::new();
    let mut offset = 0;
    for row in raw.trim_start_matches('\u{feff}').lines().take(8192) {
        let mut rest = row.trim();
        if rest.len() > 2048 {
            continue;
        }
        if let Some(v) = rest.strip_prefix("[offset:").and_then(|s| s.strip_suffix(']')) {
            offset = v.trim().parse::<i32>().unwrap_or(0).clamp(-60000, 60000) as i64;
            continue;
        }
        let mut times = Vec::new();
        while let Some((s, tail)) = rest.strip_prefix('[').and_then(|x| x.split_once(']')) {
            let Some(ms) = stamp(s) else { break };
            times.push(ms);
            rest = tail;
            if times.len() >= 16 {
                break;
            }
        }
        if times.is_empty() {
            continue;
        }
        let mut words = Vec::new();
        let mut text = String::new();
        for (i, part) in rest.trim().split('<').enumerate() {
            if i != 0 {
                if let Some((ms, tail)) = part.split_once('>').and_then(|(ts, t)| Some((stamp(ts)?, t))) {
                    if !tail.is_empty() {
                        text.push_str(tail);
                    }
                    words.push((ms, text.len()));
                    continue;
                }
                text.push('<');
            }
            text.push_str(part);
        }
        for &ms in &times {
            let mut marks = words.clone();
            for (at, _) in &mut marks {
                *at += ms - times[0];
            }
            if marks.windows(2).any(|w| w[0].0 > w[1].0) {
                marks.clear()
            }
            result.push(Line { at: ms, text: text.clone(), words: marks, translation: String::new() });
            if result.len() >= 8192 {
                break;
            }
        }
        if result.len() >= 8192 {
            break;
        }
    }
    for l in &mut result {
        l.at -= offset;
        for (at, _) in &mut l.words {
            *at -= offset
        }
    }
    result.sort_by_key(|l| l.at);
    // Merge parallel LRC rows once, leaving one binary-search entry per timestamp.
    result.dedup_by(|other, first| {
        if first.at != other.at {
            return false;
        }
        if first.text.is_empty() {
            std::mem::swap(first, other);
        } else if other.text == first.text {
            if first.words.is_empty() {
                first.words = std::mem::take(&mut other.words);
            }
        } else if first.translation.is_empty() {
            first.translation = std::mem::take(&mut other.text);
        }
        true
    });
    result
}
pub fn folder() -> PathBuf {
    util::data_dir().join("Lyrics")
}
fn component(s: &str) -> String {
    s.chars().take(110).map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect::<String>().trim_matches([' ', '.']).to_string()
}
fn names(artist: &str, title: &str) -> Vec<String> {
    let mut result = Vec::new();
    let (a, t) = (component(artist), component(title));
    if t.is_empty() {
        return Vec::new();
    }
    for name in [format!("{a} - {t}"), t] {
        let stem = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
        if matches!(stem.as_str(), "CON" | "NUL" | "AUX" | "PRN") || stem.starts_with("LPT") || stem.starts_with("COM") && stem[3..].starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        result.push(name);
    }
    result
}
fn local(path: &std::path::Path, limit: u64) -> bool {
    use std::os::windows::fs::MetadataExt;
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.file_attributes() & 0x400 == 0 && m.len() <= limit)
}
fn local_folder() -> Option<PathBuf> {
    use std::os::windows::fs::MetadataExt;
    let dir = folder();
    (dir.is_absolute() && !dir.to_string_lossy().starts_with(r"\\") && std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x400 == 0)).then_some(dir)
}
fn load(artist: &str, title: &str) -> Vec<Line> {
    let Some(dir) = local_folder() else { return Vec::new() };
    for name in names(artist, title) {
        let path = dir.join(format!("{name}.lrc"));
        if !local(&path, 512 * 1024) {
            continue;
        }
        let Ok(f) = std::fs::File::open(path) else { continue };
        let mut raw = String::new();
        if f.take(512 * 1024).read_to_string(&mut raw).is_ok() {
            let lines = parse(&raw);
            if !lines.is_empty() {
                return lines;
            }
        }
    }
    Vec::new()
}

#[derive(Default)]
pub struct Lyrics {
    key: Option<(String, String, String)>,
    generation: u64,
    lines: Vec<Line>,
    manual: Option<(i64, Instant, bool)>,
    adjust: i64,
    loading: bool,
    attempt: Option<Arc<()>>,
    unavailable: bool,
    pub reference: Option<Arc<Reference>>,
    matched: Option<(Instant, i64, bool)>,
    suspended: bool,
}
pub struct Display<'a> {
    pub text: &'a str,
    pub next: &'a str,
    pub highlight: Option<&'a str>,
    pub before: &'a str,
    pub progress: f32,
    pub remaining_ms: i64,
    pub fade: f32,
    animating: bool,
    wait: i64,
}
impl Lyrics {
    pub fn track(&mut self, t: Option<&Track>, link: &Link, force: bool) {
        let key = t.map(|t| (t.app.clone(), t.artist.clone(), t.title.clone()));
        if !force && key == self.key {
            if let Some(t) = t {
                if t.clock == Clock::System {
                    if self.manual.take().is_some() {
                        self.adjust = 0
                    }
                    self.matched = None;
                } else if let Some((at, ms, playing)) = self.matched {
                    if playing != t.playing {
                        self.matched = Some((Instant::now(), ms + if playing { at.elapsed().as_millis() as i64 } else { 0 }, t.playing));
                    }
                } else if let Some((ms, at, playing)) = self.manual {
                    self.manual = Some((ms + if playing { (at.elapsed().as_secs_f64() * 1000. * t.rate) as i64 } else { 0 }, Instant::now(), t.playing))
                }
            }
            return;
        }
        if force && self.loading && key == self.key {
            self.reset_reference();
            self.adjust = 0;
            self.manual = None;
            return;
        }
        self.reset_reference();
        self.generation += 1;
        self.lines.clear();
        self.adjust = 0;
        self.manual = None;
        self.loading = false;
        self.key = key;
        if let Some((_, artist, title)) = self.key.clone() {
            let n = self.generation;
            let link = link.clone();
            self.loading = std::thread::Builder::new().name("local lrc".into()).spawn(move || link.send(Msg::Lyrics(n, load(&artist, &title)))).is_ok();
        }
    }
    pub fn accept(&mut self, n: u64, lines: Vec<Line>) -> bool {
        if n != self.generation {
            return false;
        }
        self.loading = false;
        self.lines = lines;
        true
    }
    pub fn reset_reference(&mut self) {
        self.attempt = None;
        self.unavailable = false;
        self.reference = None;
        self.matched = None;
    }
    pub fn suspend(&mut self) {
        self.reset_reference();
        self.manual = None;
        self.suspended = true;
    }
    pub fn request_reference(&mut self, link: &Link) {
        if self.attempt.is_some() || !self.ready() {
            return;
        }
        let Some((_, artist, title)) = self.key.clone() else { return };
        let token = Arc::new(());
        self.attempt = Some(token.clone());
        let link = link.clone();
        util::thread("local timing", move || {
            let cancelled = || Arc::strong_count(&token) == 1;
            let Some(dir) = local_folder() else {
                link.send(Msg::Reference(token, None));
                return;
            };
            for name in names(&artist, &title) {
                for ext in ["flac", "mp3", "wav"] {
                    let path = dir.join(format!("{name}.{ext}"));
                    if cancelled() {
                        return;
                    }
                    if local(&path, 128 * 1024 * 1024) {
                        if let Ok(Some(data)) = reference::read(&path, cancelled) {
                            link.send(Msg::Reference(token, Some(Arc::new(data))));
                            return;
                        }
                    }
                }
            }
            if !cancelled() {
                link.send(Msg::Reference(token, None));
            }
        })
    }
    pub fn accept_reference(&mut self, token: &Arc<()>, data: Option<Arc<Reference>>) -> bool {
        if !self.attempt.as_ref().is_some_and(|t| Arc::ptr_eq(t, token)) {
            return false;
        }
        self.unavailable = data.is_none();
        self.reference = data;
        true
    }
    pub fn matched(&mut self, hit: Option<(Instant, i64)>) -> bool {
        if self.reference.is_none() || self.manual.is_some() {
            return false;
        }
        if let (Some((at, ms, _)), Some((new, p))) = (self.matched, hit) {
            if (p - ms - new.saturating_duration_since(at).as_millis() as i64).abs() < 85 {
                return false;
            }
        }
        let hit = hit.map(|(at, p)| (at, p, true));
        if self.matched == hit {
            return false;
        }
        self.matched = hit;
        true
    }
    pub fn resume(&mut self) {
        self.suspended = false;
    }
    pub fn manual(&self) -> bool {
        self.manual.is_some()
    }
    pub fn adjusted(&self) -> bool {
        self.manual() || self.adjust != 0
    }
    pub fn automatic(&mut self) {
        self.adjust = 0;
        self.manual = None;
    }
    fn time(&self, t: &Track) -> Option<i64> {
        if self.suspended {
            return None;
        }
        let now = if t.clock == Clock::System {
            (t.now() * 1000.) as i64
        } else if let Some((ms, at, playing)) = self.manual {
            ms + if playing { (at.elapsed().as_secs_f64() * t.rate * 1000.) as i64 } else { 0 }
        } else if let Some((at, ms, running)) = self.matched {
            ms + if running { at.elapsed().as_millis() as i64 } else { 0 }
        } else if t.clock == Clock::Estimated {
            (t.now() * 1000.) as i64
        } else {
            return None;
        };
        Some(now + self.adjust)
    }
    pub fn align(&mut self, t: &Track, by: Option<i64>) {
        if let Some(v) = by {
            if self.time(t).is_some() {
                self.adjust = (self.adjust + v).clamp(-86400000, 86400000);
            }
            return;
        }
        let Some(first) = self.lines.iter().find(|l| !l.text.is_empty()) else { return };
        self.adjust = 0;
        if t.clock == Clock::System {
            self.adjust = first.at - (t.now() * 1000.) as i64
        } else {
            self.matched = None;
            self.manual = Some((first.at, Instant::now(), t.playing))
        }
    }
    pub fn status(&self, t: Option<&Track>) -> &'static str {
        if self.loading {
            "正在读取本地歌词"
        } else if t.is_none() {
            "等待播放"
        } else if self.lines.is_empty() {
            "没有匹配的本地 LRC"
        } else if self.suspended {
            "等待播放器刷新"
        } else if self.adjust != 0 {
            "已手动微调 · 可恢复自动同步"
        } else if t.is_some_and(|t| t.clock == Clock::System) {
            "Windows 系统时间轴"
        } else if self.manual.is_some() {
            "手动同步 · 拖动后需重新对齐"
        } else if self.matched.is_some() {
            "已匹配本地音频位置"
        } else if t.is_some_and(|t| t.clock == Clock::Estimated) {
            if self.unavailable {
                "切歌后估算 · 未找到可用同名音频"
            } else {
                "切歌后估算 · 拖动可能错位"
            }
        } else if self.unavailable {
            "无进度 · 未找到可用同名音频"
        } else if self.reference.is_some() {
            "正在比对本地音频"
        } else {
            "无进度 · 等待下次切歌或本地匹配"
        }
    }
    pub fn needs_alignment(&self, t: &Track) -> bool {
        self.time(t).is_none()
    }
    pub fn ready(&self) -> bool {
        !self.lines.is_empty()
    }
    fn frame(&self, ms: i64) -> Display<'_> {
        let idx = self.lines.partition_point(|l| l.at <= ms);
        let line = idx.checked_sub(1).and_then(|i| self.lines.get(i));
        let next = self.lines.get(idx);
        let mut until = next.map_or(i64::MAX, |l| l.at);
        let mut frame = Display { text: "", next: next.map_or("", |l| l.text.as_str()), highlight: None, before: "", remaining_ms: 0, progress: 0., fade: 1., animating: false, wait: i64::MAX };
        if let Some(l) = line {
            let mut end = l.at.max(l.words.last().map_or(l.at, |w| w.0)) + 10000;
            if next.is_some() {
                end = until
            }
            if ms >= end {
                return frame;
            }
            until = end;
            frame.text = &l.text;
            if !l.translation.is_empty() {
                frame.next = &l.translation;
            }
            let age = ms - l.at;
            frame.fade = 1. - (1. - (age as f32 / 180.).min(1.)).powi(3);
            frame.animating = age < 180 && !l.text.is_empty();
            let k = l.words.partition_point(|w| w.0 <= ms);
            if let Some(w) = l.words.get(k) {
                until = until.min(w.0)
            }
            if !l.words.is_empty() {
                let (at, finish) = if k == 0 { (ms, 0) } else { l.words[k - 1] };
                let start = if k < 2 { 0 } else { l.words[k - 2].1 };
                frame.before = &l.text[..start];
                frame.highlight = Some(&l.text[..finish]);
                let len = if k < l.words.len() { (until - at).clamp(1, 1800) } else { (until - at).clamp(1, 350) };
                frame.progress = ((ms - at) as f32 / len as f32).min(1.);
                frame.remaining_ms = if finish > start { (at + len - ms).max(0) } else { 0 };
                frame.animating = false;
            }
        }
        frame.wait = if until == i64::MAX { i64::MAX } else { until.saturating_sub(ms) };
        frame
    }
    pub fn display(&self, t: &Track) -> Option<Display<'_>> {
        let frame = self.frame(self.time(t)?);
        (!frame.text.is_empty()).then_some(frame)
    }
    pub fn delay(&self, t: &Track, animate: bool) -> Option<u64> {
        if t.scrubbing || !t.playing || self.lines.is_empty() || t.duration > 0. && t.now() >= t.duration {
            return None;
        }
        let frame = self.frame(self.time(t)?);
        if animate && frame.animating {
            return Some(34);
        }
        (frame.wait < i64::MAX).then_some(((frame.wait as f64 / t.rate) as u64).max(12))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_audio_attempt_is_bound_to_the_track() {
        let key = Arc::new(());
        let mut l = Lyrics { attempt: Some(key.clone()), ..Default::default() };
        assert!(!l.accept_reference(&Arc::new(()), None));
        assert!(!l.unavailable);
        assert!(l.accept_reference(&key, None));
        assert!(l.unavailable);
        l.reset_reference();
        assert!(!l.unavailable && !l.accept_reference(&key, None));
    }
    #[test]
    fn stamps_and_words() {
        let sheet = Lyrics { lines: parse("\u{feff}[offset:100]\n[00:01.20]<00:01.20>甲<00:01.60>乙\n[00:03][00:05]丙\n[00:04]\n[99999999:00]bad"), ..Default::default() };
        assert_eq!(sheet.frame(1099).wait, 1);
        assert_eq!(sheet.frame(1100).highlight, Some("甲"));
        assert_eq!(sheet.frame(1500).highlight, Some("甲乙"));
        assert_eq!(sheet.frame(2900).text, "丙");
        assert_eq!(sheet.frame(3900).text, "");
        assert_eq!(sheet.frame(4900).text, "丙");
        assert_eq!(sheet.frame(14900).text, "");
    }
    #[test]
    #[ignore = "requires isolated sample files"]
    fn local_fixture() {
        assert!(std::env::var_os("AETHER_TEST").is_some());
        assert_eq!(load("QA", "Demo")[0].text, "primary");
        assert_eq!(load("Unknown", "Demo")[0].text, "fallback");
        assert!(load("Unknown", "../Outside").is_empty());
    }
    #[test]
    fn sync_and_seek() {
        let mut l = Lyrics { lines: parse("[00:01]A\n[00:02]B"), ..Default::default() };
        let mut t = Track {
            clock: smooth_platform::media::Clock::Missing,
            rate: 1.,
            app: "demo".into(),
            title: "demo".into(),
            artist: String::new(),
            cover: None,
            playing: false,
            position: 0.,
            duration: 0.,
            at: Instant::now(),
            can_toggle: false,
            fallback: true,
            can_next: false,
            can_prev: false,
            item: 0,
            scrubbing: false,
            can_seek: false,
            sources: 1,
        };
        assert!(l.display(&t).is_none());
        l.matched = Some((Instant::now() - std::time::Duration::from_secs(60), 1500, false));
        assert_eq!(l.time(&t), Some(1500));
        l.matched = None;
        l.align(&t, None);
        assert_eq!(l.display(&t).unwrap().text, "A");
        assert!(l.delay(&t, true).is_none());
        l.align(&t, Some(1000));
        assert_eq!(l.display(&t).unwrap().text, "B");
        l.adjust = 0;
        t.duration = 60.;
        t.clock = Clock::System;
        t.position = 1.3;
        assert_eq!(l.display(&t).unwrap().text, "A");
        t.position = 2.5;
        assert_eq!(l.display(&t).unwrap().text, "B");
        t.position = 0.;
        assert!(l.display(&t).is_none());
    }
    #[test]
    fn preview5_same_time_translation_respects_word_timing() {
        let sheet = Lyrics { lines: parse("[00:01]<00:01>甲<00:02>乙\n[00:01]AB\n[00:03]丙\n[00:04]丁"), ..Default::default() };
        let a = sheet.frame(1500);
        assert_eq!((a.text, a.next, a.highlight, a.wait), ("甲乙", "AB", Some("甲"), 500));
        let b = sheet.frame(2300);
        assert_eq!((b.text, b.next, b.wait), ("甲乙", "AB", 700));
        assert_eq!(sheet.frame(3000).next, "丁");
    }
    #[test]
    fn preview5_duplicate_or_blank_at_same_time_preserves_text() {
        let sheet = Lyrics { lines: parse("[00:00]A\n[00:00]A\n[00:00]\n[00:02]\n[00:03]B\n[00:03]C"), ..Default::default() };
        let a = sheet.frame(200);
        assert_eq!((a.text, a.next, a.wait), ("A", "", 1800));
        assert_eq!(sheet.frame(2400).text, "");
        assert_eq!(sheet.frame(3000).text, "B");
    }
    #[test]
    fn smooth_and_reduced() {
        let sheet = Lyrics { lines: parse("[00:00]<00:00>甲<00:00.8>乙<00:01.2>\n[00:03]下一行"), ..Default::default() };
        let f = sheet.frame(400);
        assert_eq!((f.before, f.highlight, f.next), ("", Some("甲"), "下一行"));
        assert!((f.progress - 0.5).abs() < 0.001);
        assert_eq!(f.remaining_ms, 400);
        assert_eq!(sheet.frame(1000).before, "甲");
        assert_eq!(sheet.frame(1200).remaining_ms, 0);
        assert!(sheet.frame(3010).animating);
        assert!(!sheet.frame(3200).animating);
        assert_eq!(sheet.frame(13000).wait, i64::MAX);
        assert_eq!(sheet.frame(15000).wait, i64::MAX);
    }
    #[test]
    #[ignore = "waits up to 410s for natural CloudMusic boundary; no playback control, user metadata or file access"]
    fn live_zero_timeline() {
        use smooth_platform::media;
        use std::{sync::mpsc::channel, time::Duration};
        let sheet = Lyrics { lines: parse("[00:00]<00:00>甲<00:01>乙\n[00:02]丙\n[00:03]丁"), ..Default::default() };
        let (tx, rx) = channel();
        let _watch = media::start(
            Arc::new(move |t| {
                let _ = tx.send(t);
            }),
            Arc::new(|_| {}),
        );
        let deadline = Instant::now() + Duration::from_secs(410);
        while let Ok(t) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            let Some(t) = t.filter(|t| t.clock == Clock::Estimated && t.playing && t.now() < 0.8) else { continue };
            for (ms, expected) in [(650, "甲乙"), (1350, "甲乙"), (2350, "丙"), (3300, "丁")] {
                std::thread::sleep((t.at + Duration::from_millis(ms)).saturating_duration_since(Instant::now()));
                assert!(rx.try_iter().all(|v| v.is_some_and(|v| v.playing && v.title == t.title && v.clock == t.clock)));
                let f = sheet.display(&t).unwrap();
                assert_eq!(f.text, expected);
                if ms == 650 {
                    assert_eq!(f.highlight, Some("甲"))
                }
                if ms == 1350 {
                    assert_eq!(f.highlight, Some("甲乙"))
                }
                eprintln!("live transition, synthetic text matched at {}ms", ms);
            }
            return;
        }
        panic!("no usable natural transition during test window")
    }
    #[test]
    fn stale_result_is_ignored() {
        let mut s = Lyrics { generation: 3, ..Default::default() };
        assert!(!s.accept(2, parse("[00:00]old")));
        assert!(!s.ready());
        assert_eq!(component("../a:b\\c"), "_a_b_c");
    }
}
