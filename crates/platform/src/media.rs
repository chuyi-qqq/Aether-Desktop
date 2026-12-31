// Modified by Aether Desktop contributors on 2026-12-31, based on Smooth 0.6.0.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    Missing,
    System,
    Estimated,
}

#[derive(Clone, Debug)]
pub struct Track {
    /// Changes when the active session or its item changes, even for identical titles.
    pub item: u64,
    pub scrubbing: bool,
    pub clock: Clock,
    pub rate: f64,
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
    /// How many sessions offer something to play.
    pub sources: usize,
}
impl Track {
    fn at_time(&self, at: Instant) -> f64 {
        let p = self.position + if self.playing { at.saturating_duration_since(self.at).as_secs_f64() * self.rate } else { 0. };
        if self.clock == Clock::Missing {
            0.
        } else if self.duration > 0. {
            p.min(self.duration)
        } else {
            p
        }
    }
    pub fn now(&self) -> f64 {
        if self.scrubbing {
            self.position
        } else {
            self.at_time(Instant::now())
        }
    }

    pub fn same_item(&self, other: &Self) -> bool {
        self.item == other.item && self.app == other.app && self.title == other.title && self.artist == other.artist && self.fallback == other.fallback
    }

    // A real metadata transition is an approximate origin. Attaching to an existing
    // session, reloading art and returning from a game are not song starts.
    fn follow(&mut self, previous: Option<&Track>, event: Instant, boundary: Option<Instant>) {
        if self.clock != Clock::Missing || !cloud(&self.app) || self.fallback {
            return;
        }
        let Some(old) = previous.filter(|old| old.app == self.app && !old.fallback) else { return };
        if self.title != old.title {
            if !self.playing || !old.playing {
                return;
            }
            // A song event timestamps the boundary. Otherwise only two closely
            // spaced successful metadata samples can bound a missed change.
            let Some(gap) = boundary.and_then(|p| event.checked_duration_since(p)).filter(|d| *d <= Duration::from_millis(2500)) else { return };
            self.position = gap.as_secs_f64() * self.rate / 2.;
        } else if old.clock != Clock::Missing && self.artist == old.artist {
            // A reported zero after a real position may be a seek to the start.
            if self.duration > 0. && old.clock == Clock::System {
                return;
            }
            self.position = old.at_time(event);
        } else {
            return;
        }
        self.clock = Clock::Estimated;
        self.at = event;
    }

    // Adjacent active-output observations bound the change to one polling interval.
    // Keep 'at' at probe time so sleep, interruption and missing titles break continuity.
    fn follow_output(&mut self, previous: Option<&Track>) {
        let Some(old) = previous else { return };
        let named = |t: &Track| t.fallback && t.playing && !t.title.is_empty() && t.title != "网易云音乐" && !t.artist.is_empty();
        if self.app != old.app || !named(self) || !named(old) {
            return;
        }
        let Some(gap) = self.at.checked_duration_since(old.at).filter(|d| *d <= Duration::from_millis(2500)) else { return };
        if self.title != old.title {
            self.position = gap.as_secs_f64() / 2.;
        } else if self.artist == old.artist && old.clock == Clock::Estimated {
            self.position = old.at_time(self.at);
        } else {
            return;
        }
        self.clock = Clock::Estimated;
    }
}
impl PartialEq for Track {
    fn eq(&self, o: &Self) -> bool {
        let same_cover = match (&self.cover, &o.cover) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        same_cover
            && self.item == o.item
            && self.clock == o.clock
            && self.rate == o.rate
            && self.can_toggle == o.can_toggle
            && self.fallback == o.fallback
            && (&self.app, &self.title, &self.artist, self.playing, self.duration, self.can_next, self.can_prev, self.can_seek, self.sources)
                == (&o.app, &o.title, &o.artist, o.playing, o.duration, o.can_next, o.can_prev, o.can_seek, o.sources)
            && (self.clock == Clock::Missing || (self.now() - o.now()).abs() < 0.20)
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
    Seek(u64, f64),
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
    tokens: [Option<i64>; 3],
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
        let mut w = Watch { session, tokens: [None; 3] };
        w.tokens[0] = Some(w.session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| a()))?);
        w.tokens[1] = Some(w.session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| b()))?);
        w.tokens[2] = Some(w.session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| c()))?);
        Ok(w)
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(token) = self.tokens[0] {
            let _ = self.session.RemoveMediaPropertiesChanged(token);
        }
        if let Some(token) = self.tokens[1] {
            let _ = self.session.RemovePlaybackInfoChanged(token);
        }
        if let Some(token) = self.tokens[2] {
            let _ = self.session.RemoveTimelinePropertiesChanged(token);
        }
    }
}

// A duration alone does not prove that NetEase exports a working playhead.
fn usable_position(app: &str, raw: f64, duration: f64) -> bool {
    raw >= 0. && (duration == 0. || raw <= duration) && (raw > 0. || duration > 0. && !cloud(app))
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
    let max = clock(t.as_ref().and_then(|p| p.MaxSeekTime().ok()));
    let end = clock(t.as_ref().and_then(|p| p.EndTime().ok()));
    let raw = clock(pos) - start;
    let duration = if pos.is_some() { (if end > start { end } else { max } - start).max(0.) } else { 0. };
    let app = s.SourceAppUserModelId()?.to_string();
    let valid = pos.is_some() && usable_position(&app, raw, duration);
    let bounded = pos.is_some() && duration > 0. && (0.0..=duration).contains(&raw);
    let rate = i.PlaybackRate().and_then(|r| r.Value()).ok().filter(|r| r.is_finite() && (0.1..=8.).contains(r)).unwrap_or(1.);
    let stamp = t.as_ref().and_then(|p| p.LastUpdatedTime().ok()).map_or(0., |v| v.UniversalTime as f64 / TICKS - 11_644_473_600.0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let age = if playing && valid && (0.0..=21600.0).contains(&(now - stamp)) { (now - stamp) * rate } else { 0.0 };
    Ok(Track {
        clock: if valid { Clock::System } else { Clock::Missing },
        rate,
        app,
        title: song.0.clone(),
        artist: song.1.clone(),
        cover: song.2.clone(),
        playing,
        position: if valid { raw + age } else { 0. },
        duration: if bounded { duration } else { 0. },
        at: Instant::now(),
        can_toggle: c.IsPlayPauseToggleEnabled().unwrap_or(false) || if playing { c.IsPauseEnabled().unwrap_or(false) } else { c.IsPlayEnabled().unwrap_or(false) },
        fallback: false,
        can_next: c.IsNextEnabled().unwrap_or(false),
        can_prev: c.IsPreviousEnabled().unwrap_or(false),
        item: 0,
        scrubbing: false,
        can_seek: c.IsPlaybackPositionEnabled().unwrap_or(false) && bounded && start == 0.,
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
        clock: Clock::Missing,
        rate: 1.,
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
        item: 0,
        scrubbing: false,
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
fn cycle_session<'a, T: PartialEq>(all: &'a [T], current: Option<&T>) -> Option<&'a T> {
    let next = current.and_then(|active| all.iter().position(|s| s == active)).map_or(0, |i| i + 1);
    all.get(next).or_else(|| all.first())
}
fn pick(all: &[Session], picked: &mut Option<Session>, current: Option<Session>) -> Option<Session> {
    if let Some(s) = picked.as_ref() {
        if all.contains(s) {
            return Some(s.clone());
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
struct Connection {
    manager: Manager,
    current: Option<i64>,
    sessions: Option<i64>,
}
impl Drop for Connection {
    fn drop(&mut self) {
        if let Some(token) = self.current {
            let _ = self.manager.RemoveCurrentSessionChanged(token);
        }
        if let Some(token) = self.sessions {
            let _ = self.manager.RemoveSessionsChanged(token);
        }
    }
}

fn connect(own: &Sender<Cmd>) -> Option<Connection> {
    let manager = Manager::RequestAsync().and_then(|a| a.join()).ok()?;
    let send = own.clone();
    let current = manager
        .CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(Cmd::Sessions);
            Ok(())
        }))
        .ok();
    let send = own.clone();
    let sessions = manager
        .SessionsChanged(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(Cmd::Sessions);
            Ok(())
        }))
        .ok();
    Some(Connection { manager, current, sessions })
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
        let mut picked: Option<Session> = None;
        let mut song = (String::new(), String::new(), None);
        let mut last: Option<Track> = None;
        let mut item = 0;
        let mut sampled = None;
        let mut refresh_at = Instant::now() + Duration::from_secs(4);
        let mut cmd = Cmd::Sessions;
        let mut transports = Vec::new();
        let mut players = Vec::new();
        let mut sequence = 0;
        let mut all: Vec<Session> = vec![];
        loop {
            let event = Instant::now();
            let mut continuous = watch.is_some();
            if let Cmd::Quiet(inactive) = cmd {
                if inactive && !quiet {
                    // Drop subscriptions while a game owns the screen. Ignoring
                    // callbacks alone would still wake this thread on every update.
                    watch = None;
                    transports.clear();
                    all.clear();
                    manager = None;
                    reset = None;
                    song = Default::default();
                    probed = None;
                    sampled = None;
                    fallback = None;
                    last = None;
                } else if quiet && !inactive {
                    continuous = false;
                    post(None);
                }
                quiet = inactive;
                cmd = Cmd::Refresh;
            }
            if quiet {
                let Ok(next) = rx.recv() else { break };
                cmd = next;
                continue;
            }
            let refresh = cmd == Cmd::Refresh;
            if refresh && manager.is_none() && reset.is_none_or(|t| t.elapsed() >= Duration::from_secs(20)) {
                manager = connect(&own);
                reset = Some(Instant::now());
            }
            if matches!(cmd, Cmd::Refresh | Cmd::Sessions) {
                let sessions: Vec<_> = match manager.as_ref().map(|m| m.manager.GetSessions()) {
                    Some(Ok(list)) => list.into_iter().collect(),
                    _ => {
                        manager = None;
                        Vec::new()
                    }
                };
                // CurrentSessionChanged can fire without a membership change.
                // Keep valid subscriptions and their preview button identities.
                if sessions != all || transports.len() != sessions.len() {
                    all = sessions;
                    transports = all
                        .iter()
                        .filter_map(|s| {
                            sequence += 1;
                            Transport::new(sequence, s.clone(), &own).ok()
                        })
                        .collect();
                }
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
                picked = cycle_session(&all, watch.as_ref().map(|w| &w.session)).cloned();
            }
            if matches!(cmd, Cmd::Sessions | Cmd::Other | Cmd::Refresh | Cmd::Changed | Cmd::Players) || watch.is_none() {
                let chosen = pick(&all, &mut picked, manager.as_ref().and_then(|m| m.manager.GetCurrentSession().ok()));
                let same = matches!((&watch,&chosen),(Some(w),Some(c)) if w.session==*c);
                if !same {
                    continuous = false;
                    song = Default::default();
                    watch = chosen.and_then(|c| Watch::new(c, &own).ok());
                    if watch.is_some() {
                        cmd = Cmd::Song;
                    }
                }
            }
            let mut got_metadata = false;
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
                    Cmd::Seek(key, t) if last.as_ref().is_some_and(|l| l.item == key && l.can_seek && (0.0..=l.duration).contains(&t)) => {
                        s.TryChangePlaybackPositionAsync((t * TICKS) as i64).map(|_| ())
                    }
                    _ => Ok(()),
                };
                if cmd == Cmd::Song || (cmd == Cmd::Refresh && (song.0.is_empty() || cloud(&name(s)))) {
                    if let Ok(p) = s.TryGetMediaPropertiesAsync().and_then(|a| a.join()) {
                        got_metadata = true;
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
            if !continuous || !now.as_ref().is_some_and(|t| t.playing && cloud(&t.app)) {
                sampled = None;
            }
            if let Some(t) = &mut now {
                if continuous {
                    let since = if cmd == Cmd::Song {
                        Some(event)
                    } else if got_metadata {
                        sampled
                    } else {
                        None
                    };
                    t.follow(last.as_ref(), event, since);
                }
                if got_metadata && t.playing && cloud(&t.app) {
                    sampled = Some(event);
                }
            }
            let prefer = now.as_ref().is_none_or(|t| !t.playing && picked.is_none() && !cloud(&t.app));
            if prefer {
                if probed.is_none_or(|t| t.elapsed() >= Duration::from_millis(1400)) {
                    let mut next = cloud_fallback();
                    if let Some(t) = &mut next {
                        t.follow_output(fallback.as_ref());
                    }
                    fallback = next;
                    probed = Some(Instant::now());
                }
                if fallback.is_some() {
                    now = fallback.clone();
                }
            } else {
                fallback = None;
                probed = None;
            }
            if let Some(t) = &mut now {
                t.item = item;
                if (!continuous && !t.fallback) || !last.as_ref().is_some_and(|old| t.same_item(old)) {
                    item += 1;
                    t.item = item;
                }
            }
            // An event stream must not postpone the fallback poll indefinitely.
            let fast = now.as_ref().is_none_or(|t| t.fallback || (t.playing && t.clock != Clock::System && cloud(&t.app)));
            let deadline = Instant::now() + Duration::from_millis(if fast { 1500 } else { 4000 });
            refresh_at = if refresh { deadline } else { refresh_at.min(deadline) };
            if now != last || matches!(cmd, Cmd::Toggle | Cmd::Seek(..)) {
                last = now.clone();
                post(now);
            }
            if refresh_at <= Instant::now() {
                cmd = Cmd::Refresh;
                continue;
            }
            cmd = match rx.recv_timeout(refresh_at.saturating_duration_since(Instant::now())) {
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
    #[ignore = "read-only progress control enumeration for CloudMusic, no window text"]
    fn cloud_controls() -> Result<()> {
        use windows::Win32::{
            System::{Com::*, Variant::VARIANT},
            UI::{Accessibility::*, WindowsAndMessaging::*},
        };
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            let api: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            api.SetConnectionTimeout(300)?;
            api.SetTransactionTimeout(300)?;
            let path = crate::audio::netease_output().expect("active player");
            for hwnd in cloud_windows(&path) {
                if !IsIconic(hwnd).as_bool() && !IsWindowVisible(hwnd).as_bool() {
                    continue;
                }
                let mut child = hwnd;
                for class in [w!("CefBrowserWindow"), w!("Chrome_WidgetWin_0")] {
                    if let Ok(c) = FindWindowExW(Some(child), None, class, None) {
                        child = c
                    }
                }
                for i in 0..3 {
                    if i > 0 {
                        std::thread::sleep(Duration::from_millis(1400))
                    }
                    for win in [hwnd, child] {
                        let start = Instant::now();
                        let mut ptr = std::ptr::null_mut();
                        if AccessibleObjectFromWindow(win, OBJID_CLIENT.0 as u32, &IAccessible::IID, &mut ptr).is_ok() && !ptr.is_null() {
                            let msaa = IAccessible::from_raw(ptr);
                            eprintln!("MSAA children={:?}", msaa.accChildCount());
                        }
                        let root = api.ElementFromHandle(win)?;
                        let mut result = Vec::new();
                        for id in [UIA_SliderControlTypeId, UIA_ProgressBarControlTypeId, UIA_TextControlTypeId] {
                            let c = api.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(id.0))?;
                            let a = root.FindAll(TreeScope_Descendants, &c)?;
                            result.push(a.Length()?);
                        }
                        eprintln!("is_child={} sliders/bars/labels={result:?} elapsed={:?}", win != hwnd, start.elapsed());
                    }
                }
            }
        }
        Ok(())
    }
    #[test]
    #[ignore = "read-only, follows live NetEase song boundaries without logging content"]
    fn cloud_transition() {
        let (tx, rx) = channel();
        let _watch = start(
            Arc::new(move |t| {
                let _ = tx.send(t);
            }),
            Arc::new(|_| {}),
        );
        let deadline = Instant::now() + Duration::from_secs(410);
        let mut initial = None;
        while let Ok(Some(t)) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            if !cloud(&t.app) {
                break;
            }
            let changed = initial.as_ref().is_some_and(|v| v != &t.title);
            eprintln!("playing={} source={:?} changed={changed}", t.playing, t.clock);
            if initial.is_none() {
                initial = Some(t.title.clone())
            }
            if changed && t.playing && t.clock != Clock::Missing {
                let p = t.now();
                std::thread::sleep(Duration::from_millis(1300));
                let q = t.now();
                eprintln!("advance_ms={:.0} first_sample_ms={:.0}", (q - p) * 1000., p * 1000.);
                assert!(q > p);
                return;
            }
        }
        panic!("No timed song transition observed within probe window")
    }
    #[test]
    fn another_player_selects_the_session_not_its_app() {
        let sessions = [("browser", 1), ("browser", 2), ("other", 3)];
        for (i, current) in sessions.iter().enumerate() {
            assert_eq!(cycle_session(&sessions, Some(current)), Some(&sessions[(i + 1) % sessions.len()]));
        }
        assert_eq!(cycle_session(&sessions, Some(&("closed", 0))), sessions.first());
        assert_eq!(cycle_session::<u8>(&[], None), None);
    }

    #[test]
    fn zero_timeline_is_not_a_cloud_clock() {
        assert!(!usable_position("CloudMusic", 0., 0.));
        assert!(!usable_position("CloudMusic", 0., 300.));
        assert!(usable_position("CloudMusic", 12., 300.));
        assert!(usable_position("CloudMusic", 12., 0.));
        assert!(usable_position("browser", 0., 300.));
        assert!(!usable_position("browser", -1., 300.));
        assert!(!usable_position("browser", 301., 300.));
    }

    #[test]
    fn track_clock() {
        let at = Instant::now();
        let song = Track {
            clock: Clock::Missing,
            rate: 1.,
            app: "CloudMusic".into(),
            artist: "test".into(),
            title: "a".into(),
            cover: None,
            playing: true,
            position: 0.,
            duration: 0.,
            at,
            can_toggle: false,
            fallback: false,
            can_next: false,
            can_prev: false,
            item: 0,
            scrubbing: false,
            can_seek: false,
            sources: 1,
        };
        let zero = Track { duration: 300., ..song.clone() };
        assert_eq!(zero.at_time(at + Duration::from_secs(9)), 0.);
        let prior = Track { clock: Clock::System, position: 87., ..zero.clone() };
        let mut reset = zero.clone();
        reset.follow(Some(&prior), at, None);
        assert_eq!(reset.clock, Clock::Missing);
        let first = Track { fallback: true, ..song.clone() };
        let second = Track { title: "b".into(), at: at + Duration::from_millis(1500), ..first.clone() };
        for last in [
            None,
            Some(Track { title: "网易云音乐".into(), ..first.clone() }),
            Some(Track { playing: false, ..first.clone() }),
            Some(Track { app: "different".into(), ..first.clone() }),
            Some(Track { at: at - Duration::from_secs(20), ..first.clone() }),
        ] {
            let mut sample = second.clone();
            sample.follow_output(last.as_ref());
            assert_eq!(sample.clock, Clock::Missing);
        }
        let mut observed = second;
        observed.follow_output(Some(&first));
        assert_eq!(observed.clock, Clock::Estimated);
        assert_eq!(observed.position, 0.75);
        let mut later = Track { clock: Clock::Missing, position: 0., at: at + Duration::from_secs(3), ..observed.clone() };
        later.follow_output(Some(&observed));
        assert_eq!(later.position, 2.25);
        let mut next = song.clone();
        next.follow(Some(&song), at, Some(at));
        assert_eq!(next.clock, Clock::Missing);
        next.title = "b".into();
        next.follow(Some(&song), at, None);
        assert_eq!(next.clock, Clock::Missing);
        next.follow(Some(&song), at, Some(at));
        assert_eq!(next.clock, Clock::Estimated);
        let blank = Track { title: "b".into(), ..song.clone() };
        let mut paused = Track { playing: false, ..blank.clone() };
        paused.follow(Some(&next), at + Duration::from_secs(3), None);
        assert_eq!(paused.at_time(at + Duration::from_secs(30)), 3.);
        let mut resumed = blank.clone();
        resumed.follow(Some(&paused), at + Duration::from_secs(30), None);
        assert_eq!(resumed.at_time(at + Duration::from_secs(32)), 5.);
        let mut exact = Track { clock: Clock::System, position: 34., duration: 60., rate: 1.5, ..blank.clone() };
        exact.follow(Some(&resumed), at, None);
        assert_eq!(exact.at_time(at + Duration::from_secs(2)), 37.);
        let mut fresh = blank;
        fresh.follow(None, at, Some(at));
        assert_eq!(fresh.clock, Clock::Missing);
        let mut polled = Track { title: "B".into(), at: at + Duration::from_millis(1600), ..song.clone() };
        polled.follow(Some(&song), polled.at, Some(at));
        assert_eq!(polled.clock, Clock::Estimated, "adjacent metadata polls without an event");
        assert!((polled.position - 0.8).abs() < 0.01);
        let mut late = Track { title: "C".into(), at: at + Duration::from_secs(10), ..song.clone() };
        late.follow(Some(&song), late.at, Some(at));
        assert_eq!(late.clock, Clock::Missing);
    }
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
            for session in list.iter().filter(|s| cloud(&name(s))) {
                if let Ok(t) = session.GetTimelineProperties() {
                    let fields = [t.StartTime(), t.Position(), t.EndTime(), t.MinSeekTime(), t.MaxSeekTime()].map(|v| v.ok().map(|t| t.Duration / 10_000));
                    let age = t.LastUpdatedTime().ok().and_then(|v| {
                        let stamp = v.UniversalTime / 10_000 - 11_644_473_600_000;
                        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as i64;
                        (stamp > 0).then_some(now - stamp)
                    });
                    eprintln!("cloud timeline ms={fields:?} update_age_ms={age:?}");
                }
                let windows = crate::audio::netease_output().as_deref().map(cloud_windows).unwrap_or_default();
                let iconic = windows.iter().any(|w| unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(*w).as_bool() });
                eprintln!("cloud windows={} minimized={iconic}", windows.len());
            }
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
        sender.send(Cmd::Quiet(true)).unwrap();
        sender.send(Cmd::Quiet(false)).unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while rx.recv_timeout(until.saturating_duration_since(Instant::now())).expect("media worker did not resume").is_some() {}
        eprintln!("media worker resumed after quiet mode");
    }
}
