// Modified by Aether Desktop contributors on 2026-12-27, based on Smooth 0.6.0.
//! What is playing, from whichever app plays it.
use crate::image::{self, Pixels};
use crate::Post;
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::*;
use windows::Storage::Streams::*;

type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;

#[derive(Clone, Debug)]
pub struct Track {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<Pixels>>,
    pub playing: bool,
    /// Seconds at the moment `at`.
    pub position: f64,
    pub duration: f64,
    pub at: Instant,
    pub can_toggle: bool,
    pub fallback: bool,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
    /// How many apps offer something to play.
    pub sources: usize,
}
impl Track {
    pub fn now(&self) -> f64 {
        let p = self.position + if self.playing { self.at.elapsed().as_secs_f64() } else { 0. };
        p.min(self.duration)
    }
}
impl PartialEq for Track {
    fn eq(&self, o: &Self) -> bool {
        let same_cover = match (&self.cover, &o.cover) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        same_cover
            && self.can_toggle == o.can_toggle
            && self.fallback == o.fallback
            && (&self.app, &self.title, &self.artist, self.playing, self.duration, self.can_next, self.can_prev, self.can_seek, self.sources)
                == (&o.app, &o.title, &o.artist, o.playing, o.duration, o.can_next, o.can_prev, o.can_seek, o.sources)
            && (self.duration == 0. || (self.now() - o.now()).abs() < 1.5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    /// Sessions came or went; look again.
    Sessions,
    /// Something about the current one changed.
    Changed,
    /// Title or cover changed.
    Song,
    Toggle,
    Next,
    Prev,
    Seek(f64),
    /// Follow the next app that has something to play.
    Other,
    Players,
    Preview(u64, Button),
    Refresh,
    Quiet(bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Previous,
    Play,
    Pause,
    Next,
}

/// Window previews need only the transport state, even for players that are not current.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub key: u64,
    pub app: String,
    pub playing: bool,
    pub can_play_pause: bool,
    pub can_prev: bool,
    pub can_next: bool,
}

struct Transport {
    key: u64,
    app: String,
    session: Session,
    token: i64,
}
impl Transport {
    fn new(key: u64, session: Session, tx: &Sender<Cmd>) -> Result<Self> {
        let app = session.SourceAppUserModelId()?.to_string();
        let tx = tx.clone();
        let token = session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            let _ = tx.send(Cmd::Players);
            Ok(())
        }))?;
        Ok(Self { key, app, session, token })
    }

    fn state(&self) -> Result<Player> {
        let info = self.session.GetPlaybackInfo()?;
        let c = info.Controls()?;
        let playing = info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
        Ok(Player {
            key: self.key,
            app: self.app.clone(),
            playing,
            can_play_pause: c.IsPlayPauseToggleEnabled()? || if playing { c.IsPauseEnabled()? } else { c.IsPlayEnabled()? },
            can_prev: c.IsPreviousEnabled()?,
            can_next: c.IsNextEnabled()?,
        })
    }

    fn press(&self, button: Button) -> Result<()> {
        let s = &self.session;
        let info = s.GetPlaybackInfo()?;
        let c = info.Controls()?;
        let playing = info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
        match button {
            Button::Previous if c.IsPreviousEnabled()? => {
                s.TrySkipPreviousAsync()?;
            }
            Button::Next if c.IsNextEnabled()? => {
                s.TrySkipNextAsync()?;
            }
            Button::Pause if playing && c.IsPauseEnabled()? => {
                s.TryPauseAsync()?;
            }
            Button::Play if !playing && c.IsPlayEnabled()? => {
                s.TryPlayAsync()?;
            }
            Button::Play | Button::Pause if playing == (button == Button::Pause) && c.IsPlayPauseToggleEnabled()? => {
                s.TryTogglePlayPauseAsync()?;
            }
            _ => {}
        }
        Ok(())
    }
}
impl Drop for Transport {
    fn drop(&mut self) {
        let _ = self.session.RemovePlaybackInfoChanged(self.token);
    }
}

const TICKS: f64 = 1e7;

fn cover(r: &IRandomAccessStreamReference) -> Option<Pixels> {
    let s = r.OpenReadAsync().ok()?.join().ok()?;
    let n = s.Size().ok()?;
    if n == 0 || n > 20_000_000 {
        return None;
    }
    let rd = DataReader::CreateDataReader(&s.GetInputStreamAt(0).ok()?).ok()?;
    rd.LoadAsync(n as u32).ok()?.join().ok()?;
    let mut b = vec![0u8; n as usize];
    rd.ReadBytes(&mut b).ok()?;
    image::decode(&b, 400).ok()
}

struct Watch {
    session: Session,
    tokens: [i64; 3],
}
impl Watch {
    fn new(session: Session, tx: &Sender<Cmd>) -> Result<Watch> {
        let send = |c: Cmd| {
            let tx = tx.clone();
            move || {
                let _ = tx.send(c);
                Ok(())
            }
        };
        let (a, b, c) = (send(Cmd::Song), send(Cmd::Changed), send(Cmd::Changed));
        let tokens = [
            session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| a()))?,
            session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| b()))?,
            session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| c()))?,
        ];
        Ok(Watch { session, tokens })
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.session.RemoveMediaPropertiesChanged(self.tokens[0]);
        let _ = self.session.RemovePlaybackInfoChanged(self.tokens[1]);
        let _ = self.session.RemoveTimelinePropertiesChanged(self.tokens[2]);
    }
}

fn read(s: &Session, song: &(String, String, Option<Arc<Pixels>>), sources: usize) -> Result<Track> {
    let i = s.GetPlaybackInfo()?;
    let c = i.Controls()?;
    let playing = i.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    // Live streams and several desktop clients legitimately have no seekable timeline.
    let t = s.GetTimelineProperties().ok();
    let clock = |v: Option<windows::Foundation::TimeSpan>| v.map_or(0., |v| v.Duration as f64 / TICKS);
    let start = clock(t.as_ref().and_then(|p| p.StartTime().ok()));
    let pos = t.as_ref().and_then(|p| p.Position().ok());
    let end = if pos.is_some() { clock(t.as_ref().and_then(|p| p.EndTime().ok())) - start } else { 0. };
    let stamp = t.as_ref().and_then(|p| p.LastUpdatedTime().ok()).map_or(0., |v| v.UniversalTime as f64 / TICKS - 11_644_473_600.0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let age = if playing && stamp > 1e9 && end > 0. { (now - stamp).clamp(0.0, 6.0 * 3600.0) } else { 0.0 };
    Ok(Track {
        app: s.SourceAppUserModelId()?.to_string(),
        title: song.0.clone(),
        artist: song.1.clone(),
        cover: song.2.clone(),
        playing,
        position: (clock(pos) - start + age).clamp(0., end.max(0.)),
        duration: end.max(0.0),
        at: Instant::now(),
        can_toggle: c.IsPlayPauseToggleEnabled().unwrap_or(false) || if playing { c.IsPauseEnabled().unwrap_or(false) } else { c.IsPlayEnabled().unwrap_or(false) },
        fallback: false,
        can_next: c.IsNextEnabled().unwrap_or(false),
        can_prev: c.IsPreviousEnabled().unwrap_or(false),
        can_seek: c.IsPlaybackPositionEnabled().unwrap_or(false) && end > 0.0,
        sources,
    })
}

fn cloud(app: &str) -> bool {
    let id = app.to_ascii_lowercase();
    id.contains("cloudmusic") || id.contains("neteasemusic") || id.contains("网易云音乐")
}
fn window_song(raw: &str) -> Option<(String, String)> {
    let s = raw.trim().trim_start_matches(['♫', '🎵', '▶', '♪', '🎶']).trim();
    let s = [" - 网易云音乐", " — 网易云音乐", " | 网易云音乐", " - NetEase Cloud Music"].into_iter().find_map(|p| s.strip_suffix(p)).unwrap_or(s);
    let (song, artist) = [" - ", " — ", " – "].into_iter().find_map(|p| s.rsplit_once(p))?;
    let (song, artist) = (song.trim(), artist.trim());
    if song.is_empty() || artist.is_empty() || song == "网易云音乐" || artist == "网易云音乐" {
        return None;
    }
    Some((song.to_owned(), artist.to_owned()))
}
fn cloud_windows(path: &str) -> Vec<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::*;
    unsafe extern "system" fn candidate(h: HWND, l: LPARAM) -> BOOL {
        let list = unsafe { &mut *(l.0 as *mut Vec<HWND>) };
        let mut class = [0; 96];
        let n = unsafe { GetClassNameW(h, &mut class) };
        if n > 0 {
            let c = String::from_utf16_lossy(&class[..n as usize]).to_ascii_lowercase();
            if c.starts_with("orpheus") || c.starts_with("cloudmusic") {
                list.push(h);
            }
        }
        true.into()
    }
    let mut windows = Vec::<HWND>::new();
    unsafe {
        let _ = EnumWindows(Some(candidate), LPARAM(&mut windows as *mut _ as isize));
    }
    windows.retain(|h| crate::util::process_path(crate::wins::pid(*h)).is_some_and(|p| p.eq_ignore_ascii_case(path)));
    windows
}
fn cloud_title(path: &str) -> Option<(String, String)> {
    for h in cloud_windows(path) {
        {
            if let Some(song) = window_song(&crate::wins::title(crate::util::id(h))) {
                return Some(song);
            }
        }
    }
    None
}
fn cloud_fallback() -> Option<Track> {
    let app = crate::audio::netease_output()?;
    let (title, artist) = cloud_title(&app).unwrap_or_else(|| ("网易云音乐".into(), "音频活动中 · 未提供曲名".into()));
    Some(Track {
        app,
        title,
        artist,
        cover: None,
        playing: true,
        position: 0.,
        duration: 0.,
        at: Instant::now(),
        can_toggle: false,
        can_next: false,
        can_prev: false,
        can_seek: false,
        fallback: true,
        sources: 1,
    })
}
fn playing(s: &Session) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|v| v == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
}
fn name(s: &Session) -> String {
    s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default()
}
fn pick(all: &[Session], picked: &mut Option<String>, current: Option<Session>) -> Option<Session> {
    if let Some(id) = picked.as_ref() {
        if let Some(session) = all.iter().find(|s| name(s) == *id) {
            return Some(session.clone());
        }
        *picked = None;
    }
    all.iter()
        .find(|s| cloud(&name(s)) && playing(s))
        .cloned()
        .or_else(|| current.clone().filter(playing))
        .or_else(|| all.iter().find(|s| playing(s)).cloned())
        .or(current)
        .or_else(|| all.first().cloned())
}
fn connect(own: &Sender<Cmd>) -> Option<Manager> {
    let m = Manager::RequestAsync().and_then(|a| a.join()).ok()?;
    let send = own.clone();
    let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = send.send(Cmd::Sessions);
        Ok(())
    }));
    let send = own.clone();
    let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| {
        let _ = send.send(Cmd::Sessions);
        Ok(())
    }));
    Some(m)
}

pub fn start(post: Post<Option<Track>>, post_players: Post<Vec<Player>>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("media", move || {
        let mut manager = connect(&own);
        let mut quiet = false;
        let mut fallback = None::<Track>;
        let mut probed = None::<Instant>;
        let mut reset = None::<Instant>;
        let mut watch: Option<Watch> = None;
        let mut picked: Option<String> = None;
        let mut song = (String::new(), String::new(), None);
        let mut last: Option<Track> = None;
        let mut cmd = Cmd::Sessions;
        let mut transports = Vec::new();
        let mut players = Vec::new();
        let mut sequence = 0;
        let mut all: Vec<Session> = vec![];
        loop {
            if let Cmd::Quiet(inactive) = cmd {
                if quiet && !inactive {
                    song = Default::default();
                    probed = None;
                    fallback = None;
                    watch = None;
                }
                quiet = inactive;
                cmd = Cmd::Refresh;
            }
            if quiet {
                let Ok(next) = rx.recv() else { break };
                cmd = next;
                continue;
            }
            if cmd == Cmd::Refresh {
                if manager.is_none() && reset.is_none_or(|t| t.elapsed() >= Duration::from_secs(20)) {
                    manager = connect(&own);
                    reset = Some(Instant::now());
                }
                if let Some(m) = &manager {
                    if let Ok(list) = m.GetSessions() {
                        let current: Vec<_> = list.into_iter().collect();
                        if current != all {
                            cmd = Cmd::Sessions;
                        }
                    } else {
                        manager = None;
                        cmd = Cmd::Sessions;
                    }
                }
            }
            if cmd == Cmd::Sessions {
                all = manager.as_ref().and_then(|m| m.GetSessions().ok()).map(|v| v.into_iter().collect()).unwrap_or_default();
                // A stale preview click must never control a replacement session.
                transports = all
                    .iter()
                    .filter_map(|s| {
                        sequence += 1;
                        Transport::new(sequence, s.clone(), &own).ok()
                    })
                    .collect();
            }
            if let Cmd::Preview(key, button) = cmd {
                if let Some(p) = transports.iter().find(|p| p.key == key) {
                    let _ = p.press(button);
                }
            }
            if matches!(cmd, Cmd::Sessions | Cmd::Players | Cmd::Refresh) {
                let next: Vec<_> = transports.iter().filter_map(|p| p.state().ok()).collect();
                if players != next {
                    players = next;
                    post_players(players.clone());
                }
            }

            if cmd == Cmd::Other && all.len() > 1 {
                let at = watch.as_ref().and_then(|w| all.iter().position(|s| name(s) == name(&w.session))).unwrap_or(0);
                picked = Some(name(&all[(at + 1) % all.len()]));
            }
            if matches!(cmd, Cmd::Sessions | Cmd::Other | Cmd::Refresh | Cmd::Changed | Cmd::Players) || watch.is_none() {
                let chosen = pick(&all, &mut picked, manager.as_ref().and_then(|m| m.GetCurrentSession().ok()));
                let same = matches!((&watch,&chosen),(Some(w),Some(c)) if w.session==*c);
                if !same {
                    song = Default::default();
                    watch = chosen.and_then(|c| Watch::new(c, &own).ok());
                    if watch.is_some() {
                        cmd = Cmd::Song;
                    }
                }
            }
            if let Some(w) = &watch {
                let s = &w.session;
                let _ = match cmd {
                    Cmd::Toggle if !last.as_ref().is_some_and(|t| t.fallback) => {
                        if s.GetPlaybackInfo().and_then(|i| i.Controls()).and_then(|c| c.IsPlayPauseToggleEnabled()).unwrap_or(false) {
                            s.TryTogglePlayPauseAsync().map(|_| ())
                        } else if playing(s) {
                            s.TryPauseAsync().map(|_| ())
                        } else {
                            s.TryPlayAsync().map(|_| ())
                        }
                    }
                    Cmd::Next => s.TrySkipNextAsync().map(|_| ()),
                    Cmd::Prev => s.TrySkipPreviousAsync().map(|_| ()),
                    Cmd::Seek(t) => s.TryChangePlaybackPositionAsync((t * TICKS) as i64).map(|_| ()),
                    _ => Ok(()),
                };
                if cmd == Cmd::Song || (cmd == Cmd::Refresh && (song.0.is_empty() || cloud(&name(s)))) {
                    if let Ok(p) = s.TryGetMediaPropertiesAsync().and_then(|a| a.join()) {
                        let title = p.Title().map(|t| t.to_string()).unwrap_or_default();
                        let artist = p.Artist().map(|t| t.to_string()).unwrap_or_default();
                        let new = if cmd == Cmd::Refresh && song.0 == title && song.1 == artist && song.2.is_some() { None } else { p.Thumbnail().ok().and_then(|t| cover(&t)) };
                        // Keep the same picture object when nothing changed, so nothing is redrawn.
                        let keep = song.0 == title && song.1 == artist && (new.is_none() || song.2.as_deref() == new.as_ref());
                        if !keep {
                            song = (title, artist, new.map(Arc::new));
                        }
                    }
                }
            } else {
                song = Default::default();
            }
            let mut now = watch.as_ref().and_then(|w| read(&w.session, &song, all.len()).ok()).filter(|t| !t.title.trim().is_empty());
            let prefer = now.as_ref().is_none_or(|t| !t.playing && picked.is_none() && !cloud(&t.app));
            if prefer {
                if probed.is_none_or(|t| t.elapsed() >= Duration::from_millis(1400)) {
                    fallback = cloud_fallback();
                    probed = Some(Instant::now());
                }
                if fallback.is_some() {
                    now = fallback.clone();
                }
            } else {
                fallback = None;
                probed = None;
            }
            let wait = if fallback.is_some() || now.is_none() { 1500 } else { 4000 };
            if now != last || matches!(cmd, Cmd::Toggle | Cmd::Seek(_)) {
                last = now.clone();
                post(now);
            }
            cmd = match rx.recv_timeout(Duration::from_millis(wait)) {
                Ok(c) => c,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Cmd::Refresh,
                Err(_) => break,
            };
            // Players announce every change several times over.
            while cmd == Cmd::Changed {
                match rx.try_recv() {
                    Ok(c) => cmd = c,
                    Err(_) => break,
                }
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_formats() {
        for name in ["网易云音乐", "网易云音乐 - 首页", "歌单 - 网易云音乐", ""] {
            assert!(window_song(name).is_none());
        }
        let sample = ("示例标题".into(), "示例作者".into());
        assert_eq!(window_song("示例标题 - 示例作者 - 网易云音乐").unwrap(), sample);
        assert_eq!(window_song("♫ 示例标题 — 示例作者").unwrap(), sample);
        assert!(cloud("Netease.CloudMusic"));
        assert!(!cloud("a browser"));
    }
    #[test]
    #[ignore = "read-only OS session diagnosis. Never log content or change playback"]
    fn media_probe() {
        let (tx, rx) = channel();
        let (sx, seen) = channel();
        let sender = start(
            Arc::new(move |t| {
                let _ = tx.send(t);
            }),
            Arc::new(move |p| {
                let _ = sx.send(p);
            }),
        );
        let (done, rx2) = channel();
        crate::util::thread("media-probe", move || {
            let active = crate::audio::netease_output();
            let title = active.as_deref().and_then(cloud_title).is_some();
            let m = Manager::RequestAsync().and_then(|a| a.join()).ok();
            let list: Vec<_> = m.as_ref().and_then(|m| m.GetSessions().ok()).map(|s| s.into_iter().collect()).unwrap_or_default();
            let _ = done.send((active.is_some(), title, m.is_some(), list.len(), list.iter().any(|s| cloud(&name(s)))));
        });
        if let Ok((active, caption, gs, count, cloud_session)) = rx2.recv_timeout(Duration::from_secs(5)) {
            eprintln!("netease_output={active} title_in_caption={caption} gsmtc={gs} session_count={count} netease_session={cloud_session}");
        }
        let mut current = rx.recv_timeout(Duration::from_secs(5)).ok().flatten();
        let _ = sender.send(Cmd::Refresh);
        std::thread::sleep(Duration::from_millis(1500));
        for value in rx.try_iter() {
            current = value;
        }
        if let Some(t) = current {
            eprintln!(
                "card=true cloud={} fallback={} title={} artist={} playing={} timeline={} artwork={} toggle={} seek={}",
                cloud(&t.app),
                t.fallback,
                !t.title.is_empty() && t.title != "网易云音乐",
                !t.artist.is_empty() && !t.artist.starts_with("音频活动"),
                t.playing,
                t.duration > 0.,
                t.cover.is_some(),
                t.can_toggle,
                t.can_seek
            );
        } else {
            eprintln!("card=false");
        }
        if let Some(players) = seen.try_iter().last() {
            eprintln!("players={} playing={}", players.len(), players.iter().filter(|p| p.playing).count());
        }
    }
}
