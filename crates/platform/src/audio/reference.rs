// Aether Desktop contributors, 2026-12-29.
// Optional local comparison with the same five bands used for the Dock meter.
// Neither the decoded stream nor a recording is retained.
use super::{bands, BANDS, N};
use crate::Post;
use std::{
    collections::VecDeque,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use windows::{
    core::{Result, HSTRING},
    Win32::{
        Media::MediaFoundation::*,
        System::Com::{STGM_READ, STGM_SHARE_DENY_WRITE},
        UI::Shell::SHCreateStreamOnFileEx,
    },
};

const HOP: usize = 25;
const MAX_SECONDS: usize = 720;
type Bands = [f32; BANDS];
pub struct Reference(Vec<Bands>);
pub struct Sync {
    pub reference: Arc<Reference>,
    pub publish: Post<Option<(Instant, i64)>>,
}
struct Foundation;
impl Drop for Foundation {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
        }
    }
}

pub fn read(path: &Path, cancelled: impl Fn() -> bool) -> Result<Option<Reference>> {
    let start = Instant::now();
    unsafe {
        MFStartup(MF_VERSION, MFSTARTUP_LITE)?;
        let _guard = Foundation;
        // Only an already selected local stream; never pass a song title as a URL.
        let file = SHCreateStreamOnFileEx(&HSTRING::from(path.as_os_str()), (STGM_READ | STGM_SHARE_DENY_WRITE).0, 0, false, None)?;
        let stream = MFCreateMFByteStreamOnStreamEx(&file)?;
        let reader = MFCreateSourceReaderFromByteStream(&stream, None)?;
        let ix = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        let pcm = MFCreateMediaType()?;
        pcm.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        pcm.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        pcm.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        reader.SetCurrentMediaType(ix, None, &pcm)?;
        let fmt = reader.GetCurrentMediaType(ix)?;
        let channels = fmt.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as usize;
        let rate = fmt.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)? as usize;
        if !(1..=2).contains(&channels) || !(22050..=96000).contains(&rate) || fmt.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE)? != 16 {
            return Ok(None);
        }
        let mut ring = [0.; N];
        let mut frames = Vec::new();
        let mut count = 0;
        let mut next = rate * HOP / 1000;
        loop {
            if cancelled() || start.elapsed() > Duration::from_secs(6) || count > rate * MAX_SECONDS {
                return Ok(None);
            }
            let (mut flags, mut sample) = (0, None);
            reader.ReadSample(ix, 0, None, Some(&mut flags), None, Some(&mut sample))?;
            if flags & !(MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                return Ok(None);
            }
            if let Some(sample) = sample {
                let buffer = sample.ConvertToContiguousBuffer()?;
                let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
                buffer.Lock(&mut ptr, None, Some(&mut len))?;
                if ptr.is_null() || len > 4 * 1024 * 1024 {
                    buffer.Unlock()?;
                    return Ok(None);
                }
                for frame in std::slice::from_raw_parts(ptr, len as usize).chunks_exact(channels * 2) {
                    let v = frame.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b) as f32).sum::<f32>();
                    ring[count % N] = v / (32768. * channels as f32);
                    count += 1;
                    if count == next {
                        frames.push(bands(&ring, count % N, rate as f32));
                        next = (frames.len() + 1) * rate * HOP / 1000;
                    }
                }
                buffer.Unlock()?;
            }
            if flags != 0 {
                break;
            }
        }
        Ok((frames.len() >= 160).then_some(Reference(frames)))
    }
}

fn difference(a: Bands, b: Bands) -> Bands {
    std::array::from_fn(|i| (a[i].max(-88.) - b[i].max(-88.)).clamp(-15., 15.))
}
fn dot(a: Bands, b: Bands) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Reference {
    // Compare changes, not absolute level. Reject silence, repeated choruses and weak matches.
    fn locate(&self, live: &VecDeque<(Instant, Bands)>) -> Option<i64> {
        let newest = live.back()?.0;
        let mut samples = Vec::with_capacity(36);
        let mut last = 0;
        for &(at, db) in live.iter().rev() {
            let ago = (newest.duration_since(at).as_millis() as usize + HOP / 2) / HOP;
            if ago >= last && db.iter().any(|v| *v > -80.) {
                samples.push((ago, db));
                last = ago + 3;
            }
        }
        if samples.len() < 24 || samples.last()?.0 < 108 {
            return None;
        }
        let mut changes = Vec::with_capacity(samples.len());
        for w in samples.windows(2) {
            let [(a, x), (b, y)] = [w[0], w[1]];
            if b - a < 7 {
                changes.push((a, b, difference(x, y)))
            }
        }
        let power = changes.iter().map(|c| dot(c.2, c.2)).sum::<f32>();
        if changes.len() < 22 || power < changes.len() as f32 * 14. {
            return None;
        }
        let mut best = (0., 0);
        let mut runner = 0f32;
        for i in samples.last()?.0..self.0.len() {
            let (mut cross, mut energy) = (0., 0.);
            for &(a, b, x) in &changes {
                let y = difference(self.0[i - a], self.0[i - b]);
                cross += dot(x, y);
                energy += dot(y, y);
            }
            let score = cross / (power * energy).max(1.).sqrt();
            if score > best.0 {
                if i - best.1 > 12 {
                    runner = runner.max(best.0)
                }
                best = (score, i);
            } else if i - best.1 > 12 {
                runner = runner.max(score)
            }
        }
        (best.0 >= 0.60 && best.0 - runner >= 0.08).then_some(((best.1 + 1) * HOP) as i64)
    }
}
#[derive(Default)]
pub(super) struct Matcher {
    live: VecDeque<(Instant, Bands)>,
    polled: Option<Instant>,
    candidate: Option<(Instant, i64)>,
    confirmed: Option<Instant>,
}
impl Matcher {
    pub(super) fn push(&mut self, sync: &Sync, db: Bands, now: Instant) {
        self.live.push_back((now, db));
        while self.live.front().is_some_and(|v| now.duration_since(v.0) > Duration::from_millis(3450)) {
            self.live.pop_front();
        }
        if self.polled.is_some_and(|t| now.duration_since(t) < Duration::from_millis(900)) {
            return;
        }
        self.polled = Some(now);
        let hit = sync.reference.locate(&self.live);
        if let (Some(p), Some((t, prev))) = (hit, self.candidate) {
            if (p - prev - now.duration_since(t).as_millis() as i64).abs() < 125 {
                self.confirmed = Some(now);
                (sync.publish)(Some((now, p)));
            }
        }
        self.candidate = hit.map(|v| (now, v));
        if self.confirmed.is_some_and(|t| now.duration_since(t) > Duration::from_secs(4)) {
            self.confirmed = None;
            (sync.publish)(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(mut x: u32) -> f32 {
        x = x.wrapping_mul(0x9e3779b9);
        x ^= x >> 16;
        x = x.wrapping_mul(0x85ebca6b);
        x ^= x >> 13;
        x as i32 as f32 / i32::MAX as f32
    }
    // Nonmusical, amplitude-modulated noise. No speaker, microphone or desktop audio.
    fn noise(n: usize) -> f32 {
        sample(n as u32) * 0.5 * 10f32.powf(0.75 * sample((n / 4000) as u32 + 3123) - 0.8)
    }
    #[test]
    fn ambiguous_and_quiet() {
        let now = Instant::now();
        let track: Vec<_> = (0..400).map(|i| [sample(i) * 13. - 30.; 5]).collect();
        let mut live = VecDeque::new();
        for (i, db) in track.iter().enumerate().take(132) {
            live.push_back((now + Duration::from_millis((i * HOP) as u64), *db));
        }
        assert_eq!(Reference(track.clone()).locate(&live), Some(3300));
        assert_eq!(Reference(track.repeat(2)).locate(&live), None);
        for (_, v) in &mut live {
            *v = [-120.; 5]
        }
        assert_eq!(Reference(track).locate(&live), None);
    }
    #[test]
    #[ignore = "isolated generated WAV, requires Windows Media Foundation"]
    fn reference_seek() {
        use windows::Win32::System::Com::*;
        assert!(std::env::var_os("AETHER_TEST").is_some());
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap() }
        use std::io::{BufWriter, Write};
        assert!(std::env::var_os("AETHER_HOME").is_some());
        let root = crate::util::data_dir();
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join(format!("timing-noise-{}.wav", std::process::id()));
        let frames = 120 * 48000u32;
        let mut file = BufWriter::new(std::fs::File::create_new(&path).unwrap());
        file.write_all(b"RIFF").unwrap();
        file.write_all(&(frames * 2 + 36).to_le_bytes()).unwrap();
        file.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0").unwrap();
        file.write_all(&48000u32.to_le_bytes()).unwrap();
        file.write_all(&96000u32.to_le_bytes()).unwrap();
        file.write_all(b"\x02\0\x10\0data").unwrap();
        file.write_all(&(frames * 2).to_le_bytes()).unwrap();
        for i in 0..frames {
            file.write_all(&((noise(i as usize) * 32767.) as i16).to_le_bytes()).unwrap()
        }
        file.flush().unwrap();
        drop(file);
        let start = Instant::now();
        let decoded = read(&path, || false);
        if std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.len() == (frames * 2 + 44) as u64) {
            std::fs::remove_file(&path).unwrap()
        }
        verify_seek(decoded.unwrap().unwrap(), start);
        // Optional local encodings of the same generated 120 s noise, never user songs.
        if std::env::var_os("AETHER_TEST_CODECS").is_some() {
            for ext in ["flac", "mp3"] {
                let start = Instant::now();
                let codec = read(&root.join(format!("synthetic-check.{ext}")), || false);
                eprintln!("encoding={ext}");
                verify_seek(codec.unwrap().unwrap(), start);
            }
        }
        unsafe { CoUninitialize() };
    }
    fn verify_seek(reference: Reference, start: Instant) {
        use std::sync::Mutex;
        let reference = Arc::new(reference);
        eprintln!("index frames={} elapsed={:?} bytes={}", reference.0.len(), start.elapsed(), reference.0.capacity() * size_of::<Bands>());
        let out = Arc::new(Mutex::new(None));
        let copy = out.clone();
        let sync = Sync { reference, publish: Arc::new(move |v| *copy.lock().unwrap() = v) };
        let mut matcher = Matcher::default();
        let mut timing = Vec::new();
        for (pass, offset) in [11531, 84526, 29381].into_iter().enumerate() {
            for step in 0..185 {
                let t = step * 34 + step % 5;
                let end = (offset + t) * 48;
                let samples: [f32; N] = std::array::from_fn(|k| noise(end - N + k) * 0.23);
                let db = bands(&samples, 0, 48000.);
                let then = start + Duration::from_millis((t + pass * 6300) as u64);
                let begin = Instant::now();
                matcher.push(&sync, db, then);
                if begin.elapsed() > Duration::from_micros(20) {
                    timing.push(begin.elapsed())
                }
            }
            let (at, pos) = out.lock().unwrap().expect("expected two agreeing matches");
            let error = pos - (offset as i64 + at.duration_since(start).as_millis() as i64 - pass as i64 * 6300);
            eprintln!("pass={pass} error_ms={error}");
            assert!(error.abs() <= 75);
        }
        timing.sort();
        eprintln!("scan p50={:?} max={:?}", timing.get(timing.len() / 2), timing.last());
        for n in 0..240 {
            matcher.push(&sync, [-120.; 5], start + Duration::from_millis(18900 + n * 34))
        }
        assert!(out.lock().unwrap().is_none());
    }
}
