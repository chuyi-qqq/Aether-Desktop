//! Aggregate-only Dock sampling. No process inventory or privileged service.
use smooth_platform::{self as os, util};
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::System::Performance::*,
};
pub(crate) const METRICS: [&str; 5] = ["CPU", "内存", "磁盘", "网络", "GPU"];
pub(crate) const COLORS: [u32; 5] = [0x178cc6, 0x7561d4, 0xc3871f, 0x199868, 0xdc517e];
const HISTORY: usize = 60;
struct Counters {
    query: PDH_HQUERY,
    read: Option<PDH_HCOUNTER>,
    write: Option<PDH_HCOUNTER>,
    gpu: Option<PDH_HCOUNTER>,
}
impl Drop for Counters {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}
impl Counters {
    fn new() -> Option<Self> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            let add = |s: &str| {
                let mut c = PDH_HCOUNTER::default();
                (PdhAddEnglishCounterW(query, &HSTRING::from(s), 0, &mut c) == 0).then_some(c)
            };
            let out =
                Self { query, read: add(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec"), write: add(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec"), gpu: add(r"\GPU Engine(*)\Utilization Percentage") };
            PdhCollectQueryData(query);
            Some(out)
        }
    }
    fn get(&self, s: &mut Sample) {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return;
            }
            let number = |c: Option<PDH_HCOUNTER>| -> Option<u64> {
                let mut v = PDH_FMT_COUNTERVALUE::default();
                if PdhGetFormattedCounterValue(c?, PDH_FMT_DOUBLE, None, &mut v) != 0 || v.CStatus > 1 {
                    return None;
                }
                let n = v.Anonymous.doubleValue;
                (n.is_finite() && n >= 0.).then_some(n as u64)
            };
            s.rd = number(self.read);
            s.wr = number(self.write);
            let Some(counter) = self.gpu else { return };
            let (mut len, mut n) = (0, 0);
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut len, &mut n, None) != PDH_MORE_DATA || len > 16 * 1024 * 1024 {
                return;
            }
            let mut store = vec![0u64; (len as usize).div_ceil(8)];
            let p = store.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut len, &mut n, Some(p)) != 0 || n as usize > store.len() * 8 / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() {
                return;
            }
            let mut engines = HashMap::<String, f32>::new();
            for row in std::slice::from_raw_parts(p, n as usize) {
                if row.FmtValue.CStatus > 1 || row.szName.is_null() {
                    continue;
                }
                let v = row.FmtValue.Anonymous.doubleValue as f32;
                if !v.is_finite() || v < 0. {
                    continue;
                }
                let Ok(name) = row.szName.to_string() else { continue };
                let Some((pid, id)) = name.strip_prefix("pid_").and_then(|s| s.split_once('_')) else { continue };
                let Ok(_) = pid.parse::<u32>() else { continue };
                *engines.entry(id.into()).or_default() += v;
            }
            s.gpu = engines.values().copied().reduce(f32::max).map(|v| v.clamp(0., 100.));
        }
    }
}

#[derive(Default)]
pub(crate) struct Sample {
    pub info: os::stats::Stats,
    gpu: Option<f32>,
    rd: Option<u64>,
    wr: Option<u64>,
    timestamp: i64,
    ready: bool,
}
impl Sample {
    pub fn values(&self) -> [Option<f32>; 5] {
        let i = &self.info;
        [
            self.ready.then_some(i.cpu * 100.),
            (i.mem_total > 0).then_some(i.mem_used as f32 / i.mem_total.max(1) as f32 * 100.),
            self.rd.zip(self.wr).filter(|_| self.ready).map(|(r, w)| r.saturating_add(w) as f32),
            self.ready.then_some((i.down + i.up) as f32),
            self.gpu.filter(|_| self.ready),
        ]
    }
}
#[derive(Default)]
pub(crate) struct Performance {
    pub stats: os::stats::Sampler,
    counters: Option<Counters>,
    prev: Option<Instant>,
    retry: Option<Instant>,
}
impl Performance {
    pub fn read(&mut self, disks: bool, activity: bool) -> Sample {
        let now = Instant::now();
        let ready = self.prev.is_some_and(|t| now.duration_since(t) < Duration::from_secs(12));
        self.prev = Some(now);
        if self.counters.is_none() && self.retry.is_none_or(|t| now >= t) {
            self.counters = Counters::new();
            self.retry = Some(now + Duration::from_secs(60));
        }
        let mut s = Sample { info: self.stats.sample(disks, activity), timestamp: util::now(), ready, ..Default::default() };
        if let Some(c) = &self.counters {
            c.get(&mut s)
        }

        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    pub t: i64,
    pub v: [Option<f32>; 5],
}
impl Reading {
    pub fn of(s: &Sample) -> Self {
        Self { t: s.timestamp, v: s.values() }
    }
    pub fn append(self, history: &mut VecDeque<Self>) {
        if history.back().is_some_and(|p| self.t < p.t || self.t.saturating_sub(p.t) >= 12) {
            history.clear();
        }
        if history.len() >= HISTORY {
            history.pop_front();
        }
        history.push_back(self);
    }
}

#[test]
fn discard_old_samples_after_suspend() {
    let mut h = VecDeque::new();
    for t in 0..100 {
        Reading { t, v: [None; 5] }.append(&mut h);
    }
    assert_eq!(h.len(), HISTORY);
    Reading { t: 135, v: [None; 5] }.append(&mut h);
    assert_eq!(h.len(), 1);
}
#[test]
#[ignore = "read-only Windows counters, no process enumeration"]
fn dock_readings() {
    let mut e = Performance::default();
    let start = Instant::now();
    let first = e.read(false, false);
    let init = start.elapsed();
    assert!(!first.ready && first.info.disks.is_empty());
    std::thread::sleep(Duration::from_millis(1100));
    let mut timings = vec![];
    for _ in 0..12 {
        let now = Instant::now();
        let s = e.read(false, false);
        timings.push(now.elapsed().as_micros());
        assert!(s.ready && s.info.mem_total > 0 && s.info.disks.is_empty());
        assert!(s.values()[0].is_some_and(|v| (0.0..=100.0).contains(&v)));
        std::thread::sleep(Duration::from_millis(150));
    }
    timings.sort_unstable();
    eprintln!("Dock sampler warmup {:?}, 12 samples median {} us, max {} us", init, timings[6], timings[11]);
}
