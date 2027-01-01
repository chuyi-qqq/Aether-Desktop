// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! The program: one thread that waits, hears what happened, changes the state and repaints
//! what the change touched. Between events it sleeps.
use crate::icons::FACE;
use crate::jobs::{self, Link, Loader, Msg, StatsAsk};
use crate::overlay::{in_the_middle, Overlay, Panel, Scene, Shown, Side, Slot};
use crate::state::*;
use crate::surface::{Place, Poke, LEAP};
use crate::views::topic;
use crate::win::{self, Call, Ev};
use smooth_compose::{Bitmap, Gfx};
use smooth_core::color::Color;
use smooth_core::config::{Config, DiskShows, Edge, Glass, Hide, Island, MotionSpeed, MotionStyle, Seat, Theme};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::stash::StashKind;
use smooth_core::store::{self, KeptTimer};
use smooth_core::tray_menu::{self, Foreground, MenuFocus};
use smooth_core::usage::{self, Turn};
use smooth_core::{rect, Rect};
use smooth_motion::{Motion, Speed, Style};
use smooth_platform as os;
use smooth_platform::{audio, keys, media, net, notify, power, taskbar, tray, util, wins};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Things that happen at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Lyric,
    Indicator,
    Minute,
    Second,
    ForgetTodo,
    Playback,
    Stats,
    /// Something the pill shows has run out.
    Pill,
    Windows,
    /// Is anything covering a screen?
    Look,
    Cover,
    Tip,
    Orbit,
    /// The pointer left a preview.
    Unhover,
    /// Nothing has come of what was started.
    Passing,
    /// Put what was chosen where the user was writing.
    Paste,
    /// The picture of a screenshot reaches the pill.
    Land,
    /// What is being dragged hangs straight again.
    Level,
    Reveal,
    /// Is the window on the pointer still wanted there?
    Haul,
    /// Icons of what is being started hop again.
    Hop,
    Switcher,
    Apps,
    Files,
    Towns,
    Rescan,
    Weather,
    Calendars,
    Github,
    Limits,

    Save,
    Restyle,
    WorkArea,
    Display,
    Trim,
    /// The second click of a double click on a tray icon did not come.
    TrayClick,
    /// Give a tray app time to take focus or finish exiting.
    TrayMenu,
}

struct TrayMenu {
    window: isize,
    pid: u32,
    input: isize,
    focus: MenuFocus,
}

/// After this many failures the taskbar comes back while we keep trying.
const GIVE_BACK: u32 = 3;
/// How long a login code is offered.
const CODE: Duration = Duration::from_secs(45);
/// What must be written to disk.
#[derive(Clone, Copy, Default)]
pub struct Unsaved {
    pub config: bool,
    pub todos: bool,
    pub own: bool,
    pub stash: bool,
    pub screen: bool,
    timer: bool,
}

impl Unsaved {
    fn merge(&mut self, other: Self) {
        self.config |= other.config;
        self.todos |= other.todos;
        self.own |= other.own;
        self.stash |= other.stash;
        self.screen |= other.screen;
        self.timer |= other.timer;
    }
    fn any(self) -> bool {
        self.config || self.todos || self.own || self.stash || self.screen || self.timer
    }
}

struct PendingWrite {
    id: u64,
    flags: Unsaved,
    handle: std::thread::JoinHandle<bool>,
}

fn data_error(name: &str) -> windows::core::Error {
    windows::core::Error::new(windows::Win32::Foundation::E_FAIL, format!("无法读取或保存 AetherData 中的 {name}。请检查文件格式、占用和写入权限后重试，原有数据不会用默认值替换。"))
}

/// Something is being started. Until its window comes, the keyboard stays where it was, and that may be
/// with us. Windows lets the new window have it only sometimes: not after the next key, and that is
/// already the release of Enter; and not if a program hands the work to a copy that is running, as browsers do.
struct Passing {
    /// Who had the keyboard at the start, and who gets it back if nothing comes.
    holder: isize,
    before: isize,
    /// The windows that were open then.
    known: Vec<isize>,
}

pub struct Services {
    pub indicator: crate::indicator::Service,
    pub audio: Sender<audio::Cmd>,
    pub media: Sender<media::Cmd>,
    pub net: Sender<net::Cmd>,
    /// While something needs them.
    pub notes: Option<Sender<notify::Cmd>>,
    pub light: Sender<power::Cmd>,
    pub power: Sender<power::Pick>,
    pub stats: Sender<StatsAsk>,
    pub clips: Sender<()>,
    pub loader: Loader,
}
impl Services {
    pub fn notes(&self, c: notify::Cmd) {
        if let Some(to) = &self.notes {
            let _ = to.send(c);
        }
    }
}

/// How it was started.
#[derive(Clone, Copy, Default)]
pub struct Run {
    /// Beside the Windows taskbar: no keys taken, nothing hidden.
    pub trial: bool,
    pub startup: bool,
    /// Never take the keyboard; for automatic checks.
    pub hands_off: bool,
    /// Only on these screens: the first is bit 0. None of them means whatever the settings say.
    pub screens: u32,
}

pub struct App {
    pub gfx: Rc<Gfx>,
    pub st: State,
    pub motion: Motion,
    pub run: Run,
    pub link: Link,
    rx: Receiver<Msg>,
    host: isize,
    pub to: Services,
    pub screens: Vec<Overlay>,
    pub shown: Shown,
    pub dirty: u32,
    timers: Vec<(Tick, Instant)>,
    completion_watch: Option<crate::completion::Watch>,
    pub unsaved: Unsaved,
    timer_storage: bool,
    writer: Option<PendingWrite>,
    write_id: u64,
    lister: wins::Lister,
    walls: HashMap<isize, Rc<Bitmap>>,
    /// How full each limit was at the last look: account, limit, length.
    used_up: HashMap<(String, String, i64), f32>,

    // The pointer and the keyboard.
    pub hover: Option<(isize, Slot, Option<Place>)>,
    /// Where it is, on which input window.
    pub pointer: Option<(isize, f32, f32)>,
    /// Where the last event had it, on the desktop.
    pub last: (i32, i32),
    /// Cursor position when the switcher opened; hover selection waits until it moves.
    pub switch_cursor: Option<(i32, i32)>,
    /// Parts of a wheel step not used yet.
    pub turned: i32,
    pub grab: crate::input::Grab,
    pub focus_tray: bool,
    pub focus: Option<(isize, Slot, Place)>,
    /// What the place with the focus is called.
    pub focus_name: String,
    /// The last key pressed what has the focus, so the letter it makes is not for the field.
    pub key_used: bool,
    /// The panel was opened by pointing, so it leaves with the pointer and never takes the keyboard.
    pub soft: bool,
    /// Whose keyboard it was before a panel took it.
    pub before: isize,
    active: bool,
    tray_menu: Option<TrayMenu>,
    passing: Option<Passing>,
    // The world outside.
    /// Screens covered by something that is full screen, and those where a window reaches the bar.
    pub covered: Vec<isize>,
    reached: Vec<isize>,
    /// The screen where the pointer called the bar back.
    pub revealed: Option<isize>,
    pub game: bool,
    protection: crate::gaming::Protection,
    display_on: bool,
    locked: bool,
    /// The player whose sound moves the bars.
    listening: Option<(String, bool)>,
    listen_epoch: u64,
    used: (String, i64),
    /// The last notification shown, and when.
    said: (String, Instant),
    /// How many times in a row the screens could not be set up.
    failed: u32,
    pub tray_click: Option<(usize, Instant)>,
    /// Apps being started, how many windows each had before, and how many hops are left.
    starting: Vec<(String, usize, u32)>,
    pub switch_all: Vec<isize>,
    // What was copied; see `clips`.
    pub pasting: Option<crate::clips::Pasting>,
    pub flight: Option<crate::clips::Flight>,
    pub shots: smooth_core::stash::ShotOffers,
    /// What Windows shows the volume in, and whether the pill does it instead.
    bubble: (isize, smooth_core::bubble::Bubble),
    /// The last version of a screenshot that is being drawn on.
    pub sketch: Option<u64>,
    /// What is being dragged into another program.
    pub taking: Option<crate::clips::Taking>,
    /// Bring what is selected into view after the next painting.
    pub reveal: bool,
    apps_at: Option<Instant>,
    /// How long to wait before each further look at them, the next one last.
    apps_again: Vec<u64>,
    /// The pins the order of the apps was made for.
    pins_were: Vec<String>,
    quit: bool,
}

pub fn file(name: &str) -> PathBuf {
    util::data_dir().join(name)
}

fn power_source_changed(before: Option<power::Battery>, after: Option<power::Battery>) -> bool {
    before.map(|b| (b.plugged, b.saver)) != after.map(|b| (b.plugged, b.saver))
}

// Countdown labels round up. Keep each tick tied to the original deadline,
// even if the previous frame was a few milliseconds late.
fn countdown_wake(ends: Instant, now: Instant, visible: bool) -> Instant {
    let left = ends.saturating_duration_since(now);
    if !visible || left.is_zero() {
        return ends;
    }
    let whole = left.as_secs() - u64::from(left.subsec_nanos() == 0);
    ends - Duration::from_secs(whole)
}

fn wall_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

fn keep_timer(timer: Option<&Timer>) -> KeptTimer {
    let Some(t) = timer else { return KeptTimer::default() };
    let at = wall_ms();
    KeptTimer { total: t.total, left: t.left().as_millis() as i64, at: at / 1000, fraction_ms: (at % 1000) as u16, paused: t.paused.is_some(), focus: t.focus, todo_id: t.todo_id.clone() }
}

impl App {
    pub fn new(run: Run) -> Result<App> {
        #[cfg(test)]
        let measure = Instant::now();
        let graphics = Gfx::prepare();
        let _ = std::fs::create_dir_all(util::data_dir());
        let path = file("config.toml");
        let first = !path.try_exists().map_err(|_| data_error("config.toml"))?;
        let cfg = Config::load(&path).map_err(|_| data_error("config.toml"))?;
        let todos = store::load(&file("todos.json")).map_err(|_| data_error("todos.json"))?;
        let own = store::load(&file("events.json")).map_err(|_| data_error("events.json"))?;
        let stash = store::load(&file("stash.json")).map_err(|_| data_error("stash.json"))?;
        let screen = store::load(&file("screen.json")).map_err(|_| data_error("screen.json"))?;
        if first {
            cfg.save(&path).map_err(|_| data_error("config.toml"))?;
        }
        let look = util::system_look();
        win::register()?;
        let host = win::host()?;
        win::publish_providers(host, &cfg.managers);
        let (link, rx) = Link::new(host);
        let gfx = Gfx::finish(graphics)?;
        gfx.shared.set_family(&cfg.look.font);
        let mut st = State::new(cfg, look);
        st.user = util::user_name();
        st.todos = todos;
        st.own = own;
        st.stash = stash;
        st.screen = screen;
        st.battery = power::battery();

        st.autostart = crate::install::autostart();
        let to = Services {
            indicator: crate::indicator::start(link.clone()),
            audio: audio::start(link.post(Msg::Sound)),
            media: media::start(link.post(Msg::Track), link.post(Msg::Players)),
            net: net::start(link.post(Msg::Net)),
            notes: st.cfg.reads_notifications().then(|| notify::start(link.post(Msg::Notes))),
            light: power::brightness(link.post(Msg::Screens)),
            power: power::schemes(link.post(Msg::Schemes)),
            stats: jobs::stats(&link),
            clips: jobs::clips(&link),
            loader: Loader::new(&link),
        };
        let mut a = App {
            gfx,
            st,
            motion: Motion::default(),
            run,
            link,
            rx,
            host,
            to,
            screens: vec![],
            shown: Shown::default(),
            dirty: topic::ALL,
            timers: vec![],
            completion_watch: None,
            unsaved: Unsaved::default(),
            timer_storage: false,
            writer: None,
            write_id: 0,
            lister: wins::Lister::default(),
            walls: HashMap::new(),
            used_up: HashMap::new(),

            hover: None,
            pointer: None,
            last: (0, 0),
            switch_cursor: None,
            key_used: false,
            turned: 0,
            grab: crate::input::Grab::None,
            focus_tray: false,
            focus: None,
            focus_name: String::new(),
            soft: false,
            before: 0,
            passing: None,
            active: false,
            tray_menu: None,
            covered: vec![],
            reached: vec![],
            revealed: None,
            game: false,
            protection: Default::default(),
            display_on: true,
            locked: false,
            listening: None,
            listen_epoch: 0,
            used: (String::new(), util::now()),
            said: (String::new(), Instant::now()),
            failed: 0,
            tray_click: None,
            starting: vec![],
            switch_all: vec![],
            pasting: None,
            flight: None,
            shots: Default::default(),
            bubble: Default::default(),
            sketch: None,
            taking: None,
            reveal: false,
            apps_at: None,
            apps_again: vec![],
            pins_were: vec![],
            quit: false,
        };
        a.tidy();
        if a.st.stash.forget_codes() {
            a.unsaved.stash = true;
            a.after(Tick::Save, 1000);
        }
        a.look();
        a.windows();
        a.build()?;
        // take_over reserves space after asking Explorer to hide its bar. Reserving it
        // in build would queue a strip helper per screen ahead of that request.
        a.look_around();
        // Submit the first frame before waiting on Explorer and indexing applications.
        a.settle();
        drop(a.gfx.compositor.RequestCommitAsync());
        #[cfg(test)]
        if std::env::var_os("AETHER_BENCH_ONLY").is_some() {
            eprintln!("first frame us={}", measure.elapsed().as_micros());
        }
        a.refresh_power();
        a.take_over();
        // Everything else arrives while the bar is already there.
        wins::watch(a.link.post(Msg::Windows));
        os::privacy::watch(a.link.post(Msg::InUse));
        os::apps::watch(a.link.post(|()| Msg::AppsChanged));
        a.refresh_apps();
        a.wallpaper();
        a.power();
        let now = Instant::now();
        for t in [Tick::Minute, Tick::Weather, Tick::Calendars, Tick::Github, Tick::Limits, Tick::Look] {
            a.at(t, now);
        }
        a.arrived();
        if !run.trial && !run.hands_off && !run.startup && std::env::var_os("AETHER_HOME").is_none() {
            if let Err(error) = crate::install::repair_startup() {
                a.say("登录启动", &error.message());
            }
            a.st.autostart = crate::install::autostart();
        }
        if first && !run.startup && !run.hands_off && !a.game && !a.st.background_game {
            a.open(What::Settings(Page::Desktop), None, None);
        }
        Ok(a)
    }

    // Time.

    /// Do this at `when`; an earlier appointment is kept.
    pub fn at(&mut self, t: Tick, when: Instant) {
        match self.timers.iter_mut().find(|x| x.0 == t) {
            Some(x) => x.1 = x.1.min(when),
            None => self.timers.push((t, when)),
        }
    }
    pub fn after(&mut self, t: Tick, ms: u64) {
        self.at(t, Instant::now() + Duration::from_millis(ms));
    }
    /// Do this `ms` from now, however often it was asked for before.
    pub fn later(&mut self, t: Tick, ms: u64) {
        self.cancel(t);
        self.after(t, ms);
    }
    pub fn cancel(&mut self, t: Tick) {
        self.timers.retain(|x| x.0 != t);
    }
    pub fn waiting(&self, t: Tick) -> bool {
        self.timers.iter().any(|x| x.0 == t)
    }

    pub fn main_loop(&mut self) -> Result<()> {
        while !self.quit {
            let next = self.settle();
            // The compositor sends what was changed from inside `GetMessageW`. Waiting in any
            // other way, however similar, leaves its changes lying around until something else happens.
            unsafe {
                let mut m = MSG::default();
                let due = next.is_some_and(|t| t <= Instant::now());
                if !due {
                    let ms = next.map_or(60_000, |t| t.saturating_duration_since(Instant::now()).as_millis().min(60_000) as u32 + 1);
                    SetTimer(Some(util::hwnd(self.host)), 1, ms, None);
                    if !GetMessageW(&mut m, None, 0, 0).as_bool() {
                        self.quit = true;
                    }
                    // Without this the key that wakes us up types nothing.
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.message == WM_QUIT {
                        self.quit = true;
                    }
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            while let Some(e) = win::next() {
                self.event(e);
            }
            self.link.awake();
            while let Ok(m) = self.rx.try_recv() {
                self.message(m);
            }
            let now = Instant::now();
            let due: Vec<Tick> = self.timers.iter().filter(|t| t.1 <= now).map(|t| t.0).collect();
            for t in due {
                self.cancel(t);
                self.tick(t);
            }
        }
        self.leave()
    }

    /// Repaint what changed and find out when something happens next.
    fn settle(&mut self) -> Option<Instant> {
        if self.game || !self.visible() {
            if self.dirty != 0 {
                self.dirty = 0;
                self.demand();
            }
            return self.timers.iter().map(|t| t.1).min();
        }
        if self.dirty != 0 {
            self.aside();
            let dirty = std::mem::take(&mut self.dirty);
            self.refresh(dirty);
        }
        let now = Instant::now();
        let mut next = None::<Instant>;
        for s in &mut self.screens {
            if let Some(t) = s.tick(now) {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }
        self.timers.iter().map(|t| t.1).chain(next).min()
    }

    fn refresh(&mut self, dirty: u32) {
        if dirty & (topic::VIEW | topic::APPS | topic::LIMITS | topic::NOTES | topic::NET | topic::POWER) != 0 {
            self.st.settings_index.get_mut().take();
        }
        let mut failed = false;
        for s in &mut self.screens {
            failed |= s.refresh(&self.st, self.motion, &self.shown, dirty).is_err();
        }
        // The graphics device can be taken away at any time: a driver update, a crash, sleep.
        if failed && self.gfx.recover() {
            for s in &mut self.screens {
                s.recover_thumbs();
            }
            self.restyle();
            for s in &mut self.screens {
                let _ = s.refresh(&self.st, self.motion, &self.shown, topic::ALL);
            }
        }
        let wanted: Vec<String> = self.st.wanted.borrow_mut().drain().collect();
        self.take_off();
        if std::mem::take(&mut self.reveal) {
            if let Some((n, slot)) = self.front() {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
                    let what = s.what.clone();
                    s.page.reveal(cx, &what)
                });
            }
        }
        if !wanted.is_empty() {
            self.thin_out();
        }
        for k in wanted {
            // Remember that it is on its way, or it would be asked for with every repaint.
            if k.starts_with("tray:") {
                continue;
            }
            if let std::collections::hash_map::Entry::Vacant(entry) = self.st.icons.borrow_mut().entry(k.clone()) {
                entry.insert(None);
                let window = self.st.tasks.iter().find(|t| t.id == k).and_then(|t| t.windows.first().copied());
                self.to.loader.load(k, window);
            }
        }
        self.check_focus();
        self.demand();
        crate::uia::publish(self);
    }

    /// Start and stop whatever costs something, depending on what is on show.
    fn visible(&self) -> bool {
        self.display_on && !self.locked
    }
    fn on_bar(&self, i: Island) -> bool {
        self.visible() && !self.game && self.screens.iter().any(|s| s.side == Side::Here && s.surface(Slot::Bar(i)).is_some())
    }
    fn lyric_visible(&self) -> bool {
        self.st.cfg.home.lyrics
            && self.st.cfg.home.media
            && self.visible()
            && !self.game
            && self.st.pill() == Pill::Media
            && self.screens.iter().any(|s| s.side == Side::Here && s.surface(Slot::Bar(Island::Pill)).is_some_and(|b| matches!(b.what, What::Island(Island::Pill))))
    }
    fn lyric_timer(&mut self) {
        let delay = if self.lyric_visible() { self.st.track.as_ref().and_then(|t| self.st.lyrics.delay(t, !self.motion.reduced && !self.gaming_quiet())) } else { None };
        if let Some(ms) = delay {
            self.after(Tick::Lyric, ms)
        } else {
            self.cancel(Tick::Lyric)
        }
    }
    fn input_visible(&self) -> bool {
        self.st.cfg.bar.input_indicator && self.on_bar(Island::Status) && !self.run.hands_off
    }
    pub fn input_hint(&mut self) {
        if self.input_visible() {
            self.to.indicator.request(crate::indicator::Request::Read);
            // IMM status may lag the switch event, especially during a focus handoff.
            self.after(Tick::Indicator, 48);
        }
    }
    fn demand(&mut self) {
        self.lyric_timer();
        let input = self.input_visible();
        self.to.indicator.enable(input, &self.link);
        if input {
            if !self.waiting(Tick::Indicator) {
                self.after(Tick::Indicator, 1);
            }
        } else {
            self.cancel(Tick::Indicator);
        }
        let listen = self.st.cfg.alerts.codex_done && self.visible() && !self.run.hands_off && !self.quiet();
        if listen != self.completion_watch.is_some() {
            self.completion_watch = listen.then(|| crate::completion::Watch::start(self.link.clone()));
        }
        if !listen {
            self.st.completion = None;
        }
        let widget = match self.shown.panel.as_ref().map(|p| &p.what) {
            Some(What::Widget(i)) => Some(*i),
            _ => None,
        };
        let measured = |i: &Island| matches!(i, Island::Performance | Island::Memory | Island::Cpu | Island::Disk | Island::Network);
        let stats = self.visible() && !self.game && (widget.is_some_and(|i| measured(&i)) || self.st.cfg.bar.order.iter().any(|i| measured(i) && self.on_bar(*i)));
        if stats && !self.waiting(Tick::Stats) {
            // Real numbers as soon as possible: the processor's load needs two looks.
            self.after(
                Tick::Stats,
                if self.st.cpu.len() < 2 {
                    250
                } else if widget.is_some() {
                    1000
                } else if self.on_bar(Island::Performance) {
                    self.st.cfg.managers.interval.clamp(1, 5) as u64 * 1000
                } else {
                    2000
                },
            );
        } else if !stats {
            self.cancel(Tick::Stats);
        }
        let panel = self.shown.panel.as_ref().map(|p| &p.what);
        let countdown = self.visible()
            && self.st.timer.is_some()
            && !self.game
            && (self.screens.iter().any(|s| s.surface(Slot::Orbit).is_some()) || matches!(panel, Some(What::Focus | What::Home)) || self.on_bar(Island::Pill) && self.st.pill() == Pill::Timer);
        let player = self.st.orbit_open && !self.st.orbit_tools && self.screens.iter().any(|s| s.surface(Slot::Orbit).is_some())
            || matches!(panel, Some(What::Player))
            || self.st.cfg.bar.dual() && matches!(panel, Some(What::Quick(Quick::Main)));
        let playing = self.st.track.as_ref().is_some_and(|t| t.playing);
        if self.visible()
            && !self.game
            && self.st.cfg.home.media
            && player
            && self.st.track.as_ref().is_some_and(|t| t.playing && t.duration > 0. && t.clock != media::Clock::Missing && t.now() < t.duration)
        {
            self.after(Tick::Playback, 1000);
        } else {
            self.cancel(Tick::Playback);
        }
        self.cancel(Tick::Second);
        if let Some(timer) = self.st.timer.as_ref().filter(|t| t.paused.is_none()) {
            self.at(Tick::Second, countdown_wake(timer.ends, Instant::now(), countdown));
        }
        // When does what the pill shows run out?
        let now = Instant::now();
        let ends = [self.st.completion, self.st.volume_until, self.st.toast.as_ref().map(|t| t.until), self.st.code.as_ref().map(|c| c.until), self.st.shot.map(|s| s.until)];
        if let Some(t) = ends.into_iter().flatten().filter(|t| *t > now).min() {
            self.cancel(Tick::Pill);
            self.at(Tick::Pill, t);
        }
        let dance = self.visible() && !self.gaming_quiet() && playing && !self.motion.reduced && self.screens.iter().any(|s| s.has_wave());
        // A short-lived toast can cover the pill. Stop sampling until it is visible
        // again, but keep the current track's index so it only has to be decoded once.
        let compare = self.st.cfg.home.lyrics_match
            && self.st.cfg.home.lyrics
            && self.st.cfg.home.media
            && !self.gaming_quiet()
            && !self.run.hands_off
            && self.st.track.as_ref().is_some_and(|t| t.clock != media::Clock::System && t.rate == 1.);
        let active = compare && playing && !self.st.lyrics.manual() && self.lyric_visible();
        if active {
            self.st.lyrics.request_reference(&self.link);
        } else if !compare {
            self.st.lyrics.reset_reference();
        }
        let matching = active && self.st.lyrics.reference.is_some();
        let player = self.st.track.as_ref().filter(|_| dance || matching).map(|t| (t.app.clone(), matching));
        if player != self.listening {
            self.listening = player.clone();
            self.listen_epoch += 1;
            let epoch = self.listen_epoch;
            if let Some((app, matching)) = player {
                let sync = self.st.lyrics.reference.clone().filter(|_| matching).map(|reference| {
                    let link = self.link.clone();
                    audio::reference::Sync { reference, publish: std::sync::Arc::new(move |hit| link.send(Msg::Matched(epoch, hit))) }
                });
                audio::listen(app, self.link.post(Msg::Levels), sync);
            } else {
                audio::stop_listening();
                self.st.levels = [0.0; os::audio::BANDS];
                let time = if self.motion.reduced { Duration::from_millis(1) } else { Duration::from_millis(250) };
                for s in &self.screens {
                    s.levels(&[0.0; 5], time);
                }
            }
        }
    }

    fn tick(&mut self, t: Tick) {
        if self.game
            && matches!(
                t,
                Tick::Reveal
                    | Tick::Paste
                    | Tick::Level
                    | Tick::Tip
                    | Tick::Unhover
                    | Tick::Passing
                    | Tick::Haul
                    | Tick::Hop
                    | Tick::Switcher
                    | Tick::TrayMenu
                    | Tick::TrayClick
                    | Tick::Land
                    | Tick::Stats
                    | Tick::Lyric
                    | Tick::Indicator
            )
        {
            return;
        }
        match t {
            Tick::Lyric => {
                if self.lyric_visible() {
                    // Text alone changed. Do not rebuild every island and accessibility tree per frame.
                    for s in self.screens.iter_mut().filter(|s| s.side == Side::Here) {
                        let result = s.with(&self.st, self.motion, Slot::Bar(Island::Pill), |cx, s| if matches!(s.what, What::Island(Island::Pill)) { s.redraw(cx) } else { Ok(()) });
                        if result.is_some_and(|r| r.is_err()) {
                            self.dirty |= topic::PILL;
                        }
                    }
                    self.lyric_timer();
                }
            }
            Tick::Indicator => {
                if self.input_visible() {
                    self.to.indicator.request(crate::indicator::Request::Read);
                    self.after(Tick::Indicator, 450);
                }
            }
            Tick::Minute => {
                let now = wall_ms();
                let day = self.st.today();
                self.st.now = util::to_local(now / 1000);
                if day != self.st.today() && self.panel() == Some(&What::Start) && self.st.local_results() {
                    self.refresh_search();
                    self.dirty |= topic::SEARCH;
                }
                self.dirty |= topic::CLOCK | topic::AGENDA;
                self.power();
                self.screen_time();
                self.after(Tick::Minute, (60_000 - now.rem_euclid(60_000)) as u64 + 20);
            }
            Tick::Second => {
                if self.st.timer.as_ref().is_some_and(|t| t.paused.is_none() && t.left().is_zero()) {
                    self.timer_done();
                } else if self.st.timer.as_ref().is_some_and(|t| t.paused.is_none()) {
                    self.dirty |= topic::COUNTDOWN;
                }
            }
            Tick::Playback => self.dirty |= topic::PLAYBACK,
            Tick::Stats => {
                let widget = match self.shown.panel.as_ref().map(|p| &p.what) {
                    Some(What::Widget(i)) => Some(*i),
                    _ => None,
                };
                let disk_bar = self.on_bar(Island::Disk);
                let ask = StatsAsk {
                    performance: self.on_bar(Island::Performance),
                    disks: widget == Some(Island::Disk) || disk_bar,
                    disk_activity: widget == Some(Island::Disk) || disk_bar && self.st.cfg.bar.disk == DiskShows::Activity,
                    top: match widget {
                        Some(Island::Memory) => Some(true),
                        Some(Island::Cpu) => Some(false),
                        _ => None,
                    },
                };
                let _ = self.to.stats.send(ask);
            }
            Tick::Pill => {
                let now = Instant::now();
                if self.st.completion.is_some_and(|t| t <= now) {
                    self.st.completion = None;
                }
                if self.st.toast.as_ref().is_some_and(|t| t.until <= now) {
                    self.st.toast = None;
                }
                if self.st.code.as_ref().is_some_and(|c| c.until <= now) {
                    self.st.code = None;
                    if self.soft && self.panel() == Some(&What::Code) {
                        self.close(false);
                    }
                }
                self.shot_expires();
                self.dirty |= topic::PILL | topic::NOTES;
            }
            Tick::Paste => self.go_on_pasting(),
            Tick::Land => self.land(),
            Tick::Level => self.level(),
            Tick::Windows => {
                self.windows();
                self.look_around();
            }
            Tick::Passing => {
                if let Some(p) = self.passing.take() {
                    let ours = self.screens.iter().any(|s| s.input == p.holder);
                    if ours && wins::foreground() == p.holder && self.shown.panel.is_none() && wins::exists(p.before) {
                        wins::activate(p.before);
                    }
                }
            }
            Tick::Haul => self.haul(),
            Tick::Look => {
                if !self.visible() {
                    return;
                }
                self.look_around();
                self.after(Tick::Look, 2000);
            }
            Tick::Cover => taskbar::cover_again(),
            Tick::Orbit => {
                self.st.orbit_open = false;
                self.dirty |= topic::VIEW;
            }
            Tick::Tip => self.show_tip(),
            Tick::Unhover => {
                if self.soft {
                    self.close(false);
                }
            }
            Tick::Reveal => {
                if let Some(s) = self.screens.iter().find(|s| s.side != Side::Here && !self.covered.contains(&s.m.id) && self.at_edge(s)) {
                    self.revealed = Some(s.m.id);
                    self.look_around();
                }
            }
            Tick::Hop => self.hop(),
            Tick::Switcher => self.open_switcher(),
            Tick::Apps => {
                self.apps_at = None;
                self.refresh_apps();
                if let Some(ms) = self.apps_again.pop() {
                    self.after(Tick::Apps, ms);
                }
            }
            Tick::Files => {
                let q = self.st.draft(Field::Search).trim().to_string();
                if self.panel() == Some(&What::Start) && self.st.cfg.search.files && !self.st.local_results() && q.chars().count() >= 2 {
                    jobs::files(&self.link, q);
                }
            }
            Tick::Towns => {
                let q = self.st.draft(Field::Town).trim().to_string();
                if q.chars().count() >= 2 {
                    jobs::towns(&self.link, &q);
                }
            }
            Tick::Rescan => {
                if self.game || !self.visible() {
                    return;
                }
                let wait = match self.panel() {
                    Some(What::Quick(Quick::Wifi)) => {
                        let _ = self.to.net.send(net::Cmd::Scan);
                        10000
                    }
                    Some(What::Quick(Quick::Main | Quick::Bluetooth)) => {
                        let _ = self.to.net.send(net::Cmd::Devices);
                        if matches!(self.panel(), Some(What::Quick(Quick::Main))) {
                            let _ = self.to.power.send(power::Pick::Refresh);
                            let _ = self.to.light.send(power::Cmd::Refresh);
                            4000
                        } else {
                            2500
                        }
                    }
                    Some(What::Quick(Quick::Power)) => {
                        let _ = self.to.power.send(power::Pick::Refresh);
                        3000
                    }
                    _ => return,
                };
                self.after(Tick::Rescan, wait);
            }
            Tick::Weather => {
                if let Some(t) = &self.st.cfg.weather.town {
                    jobs::weather(&self.link, t);
                    self.after(Tick::Weather, 30 * 60_000);
                }
            }
            Tick::Calendars => {
                let urls = self.st.cfg.feeds.calendars.clone();
                if !urls.is_empty() {
                    jobs::calendars(&self.link, urls);
                    self.after(Tick::Calendars, 30 * 60_000);
                }
            }
            Tick::Github => {
                if !self.st.cfg.feeds.github.is_empty() {
                    jobs::github(&self.link, &self.st.cfg.feeds.github);
                    self.after(Tick::Github, 60 * 60_000);
                }
            }
            Tick::Limits => {
                if !self.game && !self.run.hands_off {
                    self.request_quota(false);
                }
                if self.st.cfg.ai.enabled().iter().any(|v| *v) {
                    self.after(Tick::Limits, 300_000);
                }
            }
            Tick::ForgetTodo => {
                self.st.deleted_todo = None;
                self.dirty |= topic::LISTS;
            }
            Tick::Save => self.queue_save(),
            Tick::Restyle => self.restyle(),
            Tick::WorkArea => {
                self.reserve();
                self.look_around();
            }
            Tick::Display => self.rebuild(),
            Tick::Trim => {
                if self.shown.panel.is_none() {
                    self.thin_out();
                    self.gfx.trim();
                    util::give_back();
                }
            }
            Tick::TrayClick => {
                self.tray_click = None;
                let ours = self.screens.iter().any(|s| s.input == wins::foreground());
                if !ours && !self.soft && self.tray_menu.is_none() && self.panel().is_some_and(|p| matches!(p, What::Quick(_))) {
                    self.close(false);
                }
            }
            Tick::TrayMenu => self.tray_foreground(true),
        }
    }

    // What the system says.

    fn event(&mut self, e: Ev) {
        if matches!(e, Ev::Call(Call::Show) | Ev::Shell(4 | 0x8004, _) | Ev::Resumed) {
            self.check_game(wins::foreground());
        }
        if self.game
            && !matches!(
                e,
                Ev::Call(Call::Quit)
                    | Ev::Shell(..)
                    | Ev::Settings(_)
                    | Ev::Display
                    | Ev::Resumed
                    | Ev::Visible(_)
                    | Ev::Locked(_)
                    | Ev::ClockChanged
                    | Ev::Power
                    | Ev::Explorer
                    | Ev::Strip
                    | Ev::Ending
            )
        {
            return;
        }
        match e {
            Ev::Active(h, on) => {
                if !self.screens.iter().any(|s| s.input == h) {
                    return;
                }
                self.active = on;
                if !on && crate::gaming::selecting(wins::foreground()) {
                    self.after(Tick::Look, 250);
                    return;
                }
                if self.tray_menu.is_some() {
                    self.tray_foreground(false);
                    return;
                }
                // The first click on an icon may bring its program forward; the second one still needs the icon.
                if !on && self.tray_click.is_some() {
                    return;
                }
                // Clicking anywhere else closes what is open. If it is on another screen, the keyboard has only gone there.
                let here = |p: &Option<Panel>| p.as_ref().is_some_and(|p| self.screen(p.monitor).is_none_or(|s| s.input == h));
                // What is in the middle of the screen is a window of its own, and stays next to the others.
                if !on && !self.soft && here(&self.shown.panel) && !self.panel().is_some_and(in_the_middle) {
                    self.close(false);
                } else if !on {
                    if here(&self.shown.menu) {
                        self.close_menu();
                    }
                    if matches!(self.panel(), Some(What::Settings(_) | What::Welcome(_))) {
                        // What is typed now goes elsewhere.
                        self.set_field(None);
                    }
                }
            }
            Ev::Shell(code, h) => self.shell(code, h),
            Ev::Clipboard => {
                if self.st.cfg.feeds.clipboard {
                    let _ = self.to.clips.send(());
                }
            }
            Ev::Settings(what) => {
                if self.input_visible() {
                    self.to.indicator.request(crate::indicator::Request::Refresh);
                }
                // SPI_SETDESKWALLPAPER
                if what == 0x14 {
                    self.wallpaper();
                }
                let look = util::system_look();
                if look != self.st.look {
                    self.st.look = look;
                    self.look();
                    self.restyle();
                    self.wallpaper();
                }
                self.after(Tick::Display, 400);
            }
            Ev::Display => self.after(Tick::Display, 400),
            Ev::Resumed => {
                tray::resumed();
                self.after(Tick::Display, 800);
                self.after(Tick::Minute, 0);
                for t in [Tick::Weather, Tick::Calendars, Tick::Github] {
                    self.later(t, 8000);
                }
                let _ = self.to.net.send(net::Cmd::Refresh);
                self.power();
                self.refresh_power();
            }
            Ev::ClockChanged => self.after(Tick::Minute, 0),
            Ev::Visible(on) => self.visibility(on, self.locked),
            Ev::Locked(locked) => self.visibility(self.display_on, locked),
            Ev::Power => {
                if self.power() {
                    self.refresh_power();
                }
            }
            Ev::Explorer => {
                // A new taskbar knows nothing about the old one, nor about our strips.
                if !self.run.trial {
                    taskbar::cover_again();
                }
                for s in &mut self.screens {
                    s.forget_strip();
                }
                self.reserve();
                self.after(Tick::Cover, 1500);
            }
            Ev::Strip => {
                for s in &mut self.screens {
                    s.check_strip(&self.st);
                }
            }
            Ev::Ending => {
                self.screen_time();
                self.save();
            }
            Ev::Call(Call::Quit) => self.quit(),
            Ev::Call(Call::Show) => self.open(What::Settings(Page::Desktop), None, None),
            Ev::Drop(h, files, text) => self.dropped(h, files, text),
            Ev::Drag(h, at) => self.dragged(h, at),
            Ev::Ask(h, n, a) => self.asked(h, n, a),
            e => self.input(e),
        }
    }

    fn visibility(&mut self, display_on: bool, locked: bool) {
        let visible = display_on && !locked;
        let changed = self.visible() != visible;
        if changed {
            self.screen_time();
        }
        self.display_on = display_on;
        self.locked = locked;
        if !changed {
            return;
        }
        if visible {
            tray::resumed();
            self.after(Tick::Minute, 0);
            self.after(Tick::Look, 0);
            if matches!(self.panel(), Some(What::Quick(_))) {
                self.after(Tick::Rescan, 0);
            }
        } else {
            self.cancel(Tick::Look);
            self.cancel(Tick::Rescan);
        }
        self.dirty = topic::ALL;
    }

    fn shell(&mut self, code: u32, h: isize) {
        if self.game {
            self.after(Tick::Windows, 120);
            return;
        }
        if code == 8 {
            // HSHELL_LANGUAGE
            self.input_hint();
            return;
        }
        const ACTIVATED: [u32; 2] = [4, 0x8004];
        const FLASH: u32 = 0x8006;
        if code == FLASH && self.pass_to(h) {
            return;
        }
        if code == FLASH {
            if h != self.st.active && self.st.attention.insert(h) {
                self.dirty |= topic::APPS;
                if let Some(id) = self.st.owner.get(&h).cloned() {
                    self.poke(&id, Poke::Hop(LEAP));
                }
            }
            return;
        }
        if ACTIVATED.contains(&code) {
            if crate::gaming::selecting(wins::foreground()) {
                self.after(Tick::Look, 250);
                return;
            }
            self.activated();
            for s in &self.screens {
                // A tray app's own popup must be free to appear over Quick settings.
                if !self.tray_menu.as_ref().is_some_and(|menu| menu.input == s.input) {
                    s.raise();
                }
            }
        }
        self.after(Tick::Windows, 40);
    }
    /// Something is about to be started: its window is to have the keyboard.
    pub fn expect(&mut self) {
        let known = self.st.wins.iter().filter(|w| !w.minimized).map(|w| w.hwnd).collect();
        let holder = wins::foreground();
        self.passing = Some(Passing { holder, before: self.before, known });
        // Started from the bar, the keyboard is with another program, where somebody may go on typing.
        let ours = self.screens.iter().any(|s| s.input == holder);
        self.later(Tick::Passing, if ours { 15_000 } else { 5000 });
        wins::let_forward();
    }
    /// This is the window that was started, or one that wants to come forward and may not.
    fn pass_to(&mut self, h: isize) -> bool {
        let Some(p) = self.passing.take() else { return false };
        self.cancel(Tick::Passing);
        // Somebody else has the keyboard by now, most likely the right one.
        let still = wins::foreground() == p.holder && h != p.holder;
        if still {
            wins::activate(h);
        }
        still
    }
    /// Let the icon of an app feel something, wherever it can be seen.
    pub fn poke(&mut self, id: &str, p: Poke) {
        for s in self.screens.iter_mut().filter(|s| s.side == Side::Here) {
            let _ = s.with(&self.st, self.motion, Slot::Bar(Island::Apps), |cx, s| s.page.poke(cx, id, p));
        }
    }
    /// The icon hops until the app has a new window, or it takes too long.
    pub fn starts(&mut self, id: &str) {
        let had = self.open_windows(id);
        self.starting.retain(|s| s.0 != id);
        // An app that is open already may only come to the front.
        self.starting.push((id.into(), had, if had > 0 { 2 } else { 8 }));
        self.later(Tick::Hop, 0);
    }
    fn open_windows(&self, id: &str) -> usize {
        self.st.tasks.iter().find(|t| t.id == id).map_or(0, |t| t.windows.len())
    }
    fn hop(&mut self) {
        let mut list = std::mem::take(&mut self.starting);
        list.retain_mut(|(id, had, left)| {
            let on = *left > 0 && self.open_windows(id) <= *had;
            if on {
                *left -= 1;
                self.poke(id, Poke::Hop(LEAP));
            }
            on
        });
        self.starting = list;
        let time = self.motion.hop();
        if !self.starting.is_empty() && !time.is_zero() {
            self.after(Tick::Hop, time.as_millis() as u64 + 40);
        }
    }
    /// Another window came to the front.
    fn activated(&mut self) {
        let h = wins::root_owner(wins::foreground());
        if self.screens.iter().any(|s| s.input == h) || h == 0 {
            return;
        }
        if self.st.active != h {
            self.screen_time();
            self.st.active = h;
            self.st.attention.remove(&h);
            self.dirty |= topic::APPS;
        }
        self.used.0 = self.st.owner.get(&h).cloned().unwrap_or_default();
    }

    pub fn message(&mut self, m: Msg) {
        if matches!(m, Msg::Key(keys::Key::InputHint)) {
            return self.input_hint();
        }
        if matches!(m, Msg::Key(_) | Msg::Windows(wins::Change::Foreground)) {
            self.check_game(wins::foreground());
        }
        if self.game && matches!(m, Msg::Key(_) | Msg::Picked(_) | Msg::Copied(_) | Msg::Taken(_)) {
            return;
        }
        let st = &mut self.st;
        match m {
            Msg::CodexDone(id) => {
                if self.completion_watch.as_ref().is_some_and(|w| std::sync::Arc::ptr_eq(&w.id, &id)) && !self.quiet() && self.st.cfg.alerts.codex_done {
                    self.check_game(wins::foreground());
                    if !self.quiet() {
                        self.st.completion = Some(Instant::now() + Duration::from_secs(self.st.cfg.alerts.seconds as u64));
                        self.dirty |= topic::PILL;
                    }
                }
            }
            Msg::Key(k) => self.key(k),
            Msg::Players(players) => {
                st.players = players;
                self.dirty |= topic::PLAYERS;
            }
            Msg::Saved(id) => {
                if self.writer.as_ref().is_some_and(|p| p.id == id) {
                    let ok = self.finish_save();
                    if self.unsaved.any() {
                        self.after(Tick::Save, if ok { 100 } else { 30_000 });
                    }
                    if !ok {
                        self.say("保存失败", "已保留待保存的修改，稍后重试");
                    }
                }
            }
            Msg::ManagerFailed => self.say("无法打开管理器", "应用和 Windows 回退入口都未能启动，请检查安装路径"),
            Msg::Managers(status) => {
                st.integration = status;
                st.checking_managers = false;
                if matches!(self.panel(), Some(What::Settings(_))) {
                    self.dirty |= topic::VIEW;
                }
            }
            Msg::InputHint => self.input_hint(),
            Msg::InputFailed(reason) => {
                if self.input_visible() {
                    self.say("输入法", reason)
                }
            }
            Msg::Indicator(label) => {
                st.indicator = label;
                self.dirty |= topic::INPUT;
            }
            Msg::Reference(token, data) => {
                if st.lyrics.accept_reference(&token, data) {
                    self.dirty |= topic::MEDIA
                }
            }
            Msg::Matched(epoch, hit) => {
                if epoch == self.listen_epoch && st.lyrics.matched(hit) {
                    self.timers.retain(|x| x.0 != Tick::Lyric);
                    self.dirty |= topic::MEDIA;
                }
            }
            Msg::Lyrics(n, lines) => {
                if st.lyrics.accept(n, lines) {
                    self.dirty |= topic::MEDIA | topic::VIEW;
                }
            }
            Msg::Track(mut t) => {
                if self.game {
                    return;
                }
                if matches!(self.grab, crate::input::Grab::Slide(Slide::Seek, ..)) {
                    match (&st.track, &mut t) {
                        (Some(old), Some(next)) if old.scrubbing && next.can_seek && old.same_item(next) => {
                            next.position = old.position.min(next.duration);
                            next.scrubbing = true;
                        }
                        _ => {
                            self.grab = crate::input::Grab::None;
                            if !self.run.hands_off && win::captured() {
                                win::capture(None);
                            }
                        }
                    }
                }
                st.lyrics.resume();
                if st.cfg.home.lyrics && st.cfg.home.media {
                    let switched = st.track.as_ref().zip(t.as_ref()).is_some_and(|(a, b)| a.item != b.item);
                    st.lyrics.track(t.as_ref(), &self.link, switched);
                }
                self.timers.retain(|x| x.0 != Tick::Lyric);
                let new = t.as_ref().and_then(|t| t.cover.clone());
                match new {
                    Some(p) => {
                        if !st.cover.as_ref().is_some_and(|c| std::sync::Arc::ptr_eq(&c.0, &p)) {
                            let tint = smooth_core::color::accent(&p.rgba());
                            st.cover = Some((p.clone(), Bitmap::new(p.w, p.h, p.bgra.clone()), tint));
                        }
                    }
                    None => st.cover = None,
                }
                st.track = t;
                self.dirty |= topic::MEDIA;
            }
            Msg::Levels(v) => {
                let playing = st.track.as_ref().is_some_and(|t| t.playing);
                let Some(v) = active_levels(self.listening.is_some(), playing, v) else { return };
                st.levels = v;
                let flat = v == [0.0; os::audio::BANDS];
                for s in self.screens.iter().filter(|s| flat || s.has_wave()) {
                    s.levels(&v, Duration::from_millis(60));
                }
            }
            Msg::Sound(s) => {
                // While a slider is being dragged it knows better.
                let mine = matches!(&self.grab, crate::input::Grab::Slide(Slide::Volume | Slide::App(_), ..));
                if !mine && st.sound != s {
                    let turned = st.sound.device == s.device && (st.sound.volume, st.sound.muted) != (s.volume, s.muted);
                    st.sound = s;
                    self.dirty |= topic::SOUND;
                    if turned && self.bubble.1.volume(Instant::now()) {
                        self.instead_of_bubble();
                    }
                }
            }
            Msg::Net(n) => {
                if st.net != n {
                    let stale = st.wifi_ask.as_ref().is_some_and(|id| !n.asking_for(id));
                    st.net = n;
                    if stale {
                        if self.st.field == Some(Field::WifiPassword) {
                            self.set_field(None);
                        }
                        self.forget_password();
                        self.dirty |= topic::VIEW;
                    }
                    self.dirty |= topic::NET;
                }
            }
            Msg::Screens(v) => {
                if !matches!(&self.grab, crate::input::Grab::Slide(Slide::Brightness(_), ..)) {
                    st.screens = v;
                    self.dirty |= topic::SOUND;
                }
            }
            Msg::Schemes((mode, plans)) => {
                if (st.mode, &st.plans) != (mode, &plans) {
                    (st.mode, st.plans) = (mode, plans);
                    self.dirty |= topic::POWER;
                }
            }
            Msg::InUse(v) => {
                st.in_use = v;
                self.dirty |= topic::PRIVACY;
            }
            Msg::Notes(e) => self.notes(e),
            Msg::Tray(e) => self.tray(e),
            Msg::Windows(wins::Change::List) => self.after(Tick::Windows, 40),
            Msg::Windows(wins::Change::Foreground) => {
                self.input_hint();
                if !self.game {
                    self.tray_foreground(false);
                }
                self.after(Tick::Windows, 40);
            }
            Msg::Windows(wins::Change::Moved) => self.after(Tick::Look, 60),
            Msg::Windows(wins::Change::Bubble(h)) => {
                self.bubble.0 = h;
                if self.bubble.1.window(Instant::now()) {
                    self.instead_of_bubble();
                }
            }
            Msg::Windows(wins::Change::Taskbar) => {
                if !self.run.trial {
                    taskbar::cover();
                    self.after(Tick::Cover, 300);
                }
            }
            Msg::Stats(s, top, point) => {
                if let Some(sample) = point.filter(|_| !self.game && st.cfg.bar.order.contains(&Island::Performance)) {
                    sample.append(&mut st.performance);
                }
                st.cpu.push_back(s.cpu);
                st.traffic.push_back((s.down as f32, s.up as f32));
                while st.cpu.len() > 60 {
                    st.cpu.pop_front();
                }
                while st.traffic.len() > 60 {
                    st.traffic.pop_front();
                }
                st.stats = s;
                if let Some(t) = top {
                    st.top = t;
                }
                self.dirty |= topic::STATS;
            }
            Msg::Copied(c) => self.copied(c),
            Msg::Dragged => self.drag_on(),
            Msg::Taken(yes) => self.taken(yes),
            Msg::Icon(k, p) => {
                if k.starts_with("tray:") {
                    return;
                }
                // Whatever is still in use will be asked for again.
                if st.icons.borrow().len() > 500 {
                    st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
                }
                st.icons.borrow_mut().insert(k, p.map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                self.dirty |= topic::ICONS;
            }
            Msg::Apps(v) => {
                if st.apps == v {
                    return;
                }
                let gone: Vec<String> = st.apps.iter().map(|a| a.id.clone()).filter(|id| !v.iter().any(|a| a.id == *id)).collect();
                if !gone.is_empty() {
                    let mut icons = st.icons.borrow_mut();
                    for id in &gone {
                        icons.remove(id);
                    }
                    self.dirty |= topic::ICONS;
                }
                st.apps = v;
                crate::views::start::regroup(st);
                self.mend_pins();
                self.windows();
                self.refresh_search();
                self.dirty |= topic::APPS | topic::SEARCH;
            }
            Msg::AppsChanged => {
                self.apps_changed(1200);
            }
            Msg::Uninstalled(_, name, Err(e)) => self.say(&format!("{}: {name}", tr("That did not work")), &e),
            Msg::Uninstalled(id, name, Ok(())) => {
                st.apps.retain(|a| a.id != id);
                crate::views::start::regroup(st);
                st.icons.borrow_mut().remove(&id);
                let start = st.cfg.bar.start_pins.clone().filter(|v| v.contains(&id));
                let bar = Some(st.pins().to_vec()).filter(|v| v.contains(&id));
                if start.is_some() || bar.is_some() {
                    let without = |v: Vec<String>| v.into_iter().filter(|p| *p != id).collect::<Vec<_>>();
                    let (start, bar) = (start.map(without), bar.map(without));
                    self.set(|c| {
                        c.bar.start_pins = start.or(c.bar.start_pins.take());
                        c.bar.pins = bar.or(c.bar.pins.take());
                    });
                }
                self.windows();
                self.refresh_search();
                self.dirty |= topic::APPS | topic::SEARCH | topic::ICONS;
                // Its shortcut may go a moment later, so rescan once it has settled.
                self.apps_changed(2000);
                self.say(&tr("{} is uninstalled").replace("{}", &name), "");
            }
            Msg::Pins(v) => {
                st.taskbar_pins = v.iter().map(|p| p.id.clone()).collect();
                st.shortcuts = v;
                self.mend_pins();
                self.windows();
            }
            Msg::Name(exe, name) => {
                st.names.insert(exe, name);
                self.dirty |= topic::APPS | topic::STATS;
            }
            Msg::Recent(v) => {
                st.recent = v;
                self.dirty |= topic::SEARCH;
            }
            Msg::Files(q, v) => {
                if !st.local_results() && st.draft(Field::Search).trim() == q {
                    st.results.retain(|h| !matches!(h.icon, IconRef::File(_)));
                    st.results.extend(v.iter().map(crate::search::file_hit));
                    crate::search::sort(&mut st.results);
                    self.dirty |= topic::SEARCH;
                }
            }
            Msg::Weather(w) => match w {
                Some(w) => {
                    st.weather = Some(w);
                    self.dirty |= topic::WEATHER;
                }
                // Perhaps there is no network yet.
                None => self.later(Tick::Weather, 60_000),
            },
            Msg::Towns(v) => {
                st.towns = v;
                self.dirty |= topic::VIEW;
            }
            Msg::Events(v) => {
                st.events = v;
                self.dirty |= topic::AGENDA;
            }
            Msg::Github(v) => {
                st.github = v;
                self.dirty |= topic::GITHUB;
            }
            Msg::Limits(snapshot) => {
                if st.quota.receive(&st.cfg.ai, snapshot, &mut st.accounts) {
                    self.dirty |= topic::LIMITS;
                    self.limits();
                }
            }
            Msg::Wallpaper(small, accent, blurred) => {
                st.wallpaper = Some(Bitmap::new(small.w, small.h, small.bgra));
                self.walls = blurred.into_iter().map(|(id, p)| (id, Bitmap::new(p.w, p.h, p.bgra))).collect();
                let accent = accent.unwrap_or(smooth_core::color::rgb(0x7aa2f7));
                let glass = !self.walls.is_empty();
                if accent != st.accent || glass {
                    st.accent = accent;
                    self.look();
                    self.restyle();
                }
                self.dirty |= topic::WALL;
            }
            Msg::Wallpapers(v) => {
                st.wallpapers = v;
                self.dirty |= topic::WALL;
            }
            Msg::ChosenIcon(id, path) => self.set(move |c| {
                c.bar.icons.insert(id.clone(), path.clone());
            }),
            Msg::Picked(p) => self.picked(p),
        }
    }

    // The desktop around.

    /// Everything about how it looks: language, colours, motion.
    pub fn look(&mut self) {
        let (cfg, sys) = (&self.st.cfg, self.st.look);
        smooth_core::i18n::set_language(smooth_core::i18n::resolve(&cfg.general.language, sys.language));
        smooth_core::i18n::set_typed(&util::typed_languages());
        self.gfx.shared.set_locale(smooth_core::i18n::tag());
        let dark = match cfg.look.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::Auto => sys.dark,
        };
        let accent = match cfg.look.accent.as_str() {
            "windows" => sys.accent.map(|c| smooth_core::color::readable(smooth_core::color::rgb(c))),
            c => Color::parse(c),
        };
        let accent = accent.unwrap_or(self.st.accent);
        self.motion = Motion {
            style: if cfg.look.style == MotionStyle::Calm { Style::Calm } else { Style::Springy },
            speed: match cfg.look.speed {
                MotionSpeed::Relaxed => Speed::Relaxed,
                MotionSpeed::Normal => Speed::Normal,
                MotionSpeed::Snappy => Speed::Snappy,
            },
            reduced: !sys.animations,
        };
        self.st.pal = cfg.look.palette(dark, accent);
    }
    /// Without transparency in Windows there is nothing to blur.
    fn solid(&self) -> bool {
        !self.st.look.transparency || self.st.cfg.look.glass == Glass::Solid
    }
    fn wallpaper_glass(&self) -> bool {
        self.st.cfg.look.glass == Glass::Wallpaper || (self.st.cfg.look.glass == Glass::Live && !util::win11())
    }
    pub fn restyle(&mut self) {
        let solid = self.solid();
        let use_wall = self.wallpaper_glass();
        for s in &mut self.screens {
            let wall = self.walls.get(&s.m.id).filter(|_| use_wall);
            let _ = s.restyle(&self.st, self.motion, solid, wall);
        }
        self.dirty = topic::ALL;
    }
    pub fn wallpaper(&self) {
        let v = if self.wallpaper_glass() { self.screens.iter().map(|s| (s.m.id, s.m.x, s.m.y, s.m.w, s.m.h)).collect() } else { vec![] };
        let main = self.screens.first().map_or((0, 0), |s| (s.m.x + s.m.w / 2, s.m.y + s.m.h / 2));
        jobs::wallpaper(&self.link, main, v);
    }

    fn monitors(&self) -> Vec<util::Monitor> {
        let all = util::monitors();
        match self.run.screens {
            0 if self.st.cfg.bar.all_screens => all,
            0 => all.into_iter().take(1).collect(),
            bits => all.into_iter().enumerate().filter(|(n, _)| bits >> n & 1 == 1).map(|m| m.1).collect(),
        }
    }
    fn build(&mut self) -> Result<()> {
        self.screens.clear();
        for m in self.monitors() {
            self.screens.push(Overlay::new(&self.gfx, &self.st, &m)?);
        }
        for s in &self.screens {
            crate::drop::accept(s.input);
        }
        self.st.monitor = self.screens.first().map_or(0, |s| s.m.id);
        self.st.main = self.st.monitor;
        let px = if self.screens.iter().any(|s| s.scale > 1.55) { 96 } else { 64 };
        if crate::icons::SIZE.swap(px, Relaxed) != px {
            self.st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
        }
        self.restyle();
        Ok(())
    }
    /// Screens came, went or changed size.
    fn rebuild(&mut self) {
        let same = {
            let now = self.monitors();
            now.len() == self.screens.len() && now.iter().zip(&self.screens).all(|(a, b)| *a == b.m)
        };
        if same {
            if self.gfx.recover() {
                for s in &mut self.screens {
                    s.recover_thumbs();
                }
                self.restyle();
            } else {
                for s in &mut self.screens {
                    s.check_thumbs();
                }
            }
            for s in &mut self.screens {
                s.check_strip(&self.st);
            }
            return;
        }
        self.start_over();
    }
    pub fn start_over(&mut self) {
        (self.shown, self.hover, self.pointer, self.focus, self.switch_cursor) = (Shown::default(), None, None, None, None);
        if matches!(self.grab, crate::input::Grab::Slide(Slide::Seek, ..)) {
            self.let_go();
        }
        self.grab = crate::input::Grab::None;
        self.gfx.recover();
        if self.build().is_ok() {
            self.refresh_power();
            if self.failed >= GIVE_BACK {
                self.take_over();
            } else {
                self.reserve();
            }
            self.failed = 0;
        } else {
            self.after(Tick::Display, 2000);
            self.failed += 1;
            if self.failed == GIVE_BACK && !self.run.trial {
                // Nothing to show, so nobody should have to do without the real one.
                keys::stop();
                tray::stop();
                taskbar::give_back(Duration::ZERO);
            }
        }
        self.wallpaper();
        self.look_around();
    }

    /// Something other than the keys has changed the volume, and Windows is about to say so.
    fn instead_of_bubble(&mut self) {
        // Whoever leaves the volume keys to Windows wants its bubble, and in a game nothing of ours is in the way.
        if keys::VOLUME.load(Relaxed) && !self.gaming_quiet() {
            wins::hide_bubble(self.bubble.0);
            self.volume_shown();
        }
    }
    fn take_keys(&self) {
        let g = &self.st.cfg.general;
        let on = !self.run.trial && !self.game && !self.run.hands_off;
        let m = &self.st.cfg.managers;
        keys::TASKS.store(on && m.task_key, Relaxed);
        let win_only = false;
        keys::WIN_ONLY.store(win_only, Relaxed);
        keys::WIN.store(on && g.win_key, Relaxed);
        let alt_tab = on && g.alt_tab;
        keys::ALT_TAB.store(alt_tab, Relaxed);
        keys::VOLUME.store(on && g.media_keys, Relaxed);
        // The list of Windows does the job when ours has nothing to show.
        let clips = g.clips_key && self.st.cfg.feeds.clipboard;
        keys::CLIPS.store(on && clips, Relaxed);
        keys::NOTES.store(on && self.st.cfg.home.notifications, Relaxed);
        if win_only || alt_tab || on && (g.win_key || g.media_keys || clips || m.task_key) {
            keys::start(self.link.post(Msg::Key));
        } else {
            keys::stop();
        }
    }
    /// Hide the taskbar, take the keys: whatever the settings say.
    pub fn take_over(&mut self) {
        self.take_keys();
        let g = &self.st.cfg.general;
        let on = !self.run.trial;
        if on && g.replace_taskbar {
            taskbar::hide();
            self.after(Tick::Cover, 500);
            // Better before there is a tray host of ours in between, but not at any price.
            taskbar::finish(Duration::from_millis(300));
            tray::start(self.link.post(Msg::Tray));
        } else if on {
            tray::stop();
            taskbar::give_back(Duration::ZERO);
            self.st.tray.clear();
        }
        self.reserve();
    }
    /// Keep maximised windows off the bar, or keep an eye on whether they reach it.
    fn reserve(&mut self) {
        let c = &self.st.cfg;
        wins::FOLLOW.store(c.bar.hide == Hide::Covered, Relaxed);
        let on = c.bar.reserve_space && c.bar.hide == Hide::Never && c.general.replace_taskbar && !self.run.trial;
        for s in &mut self.screens {
            s.reserve(&self.st, on);
        }
    }

    pub fn refresh_apps(&mut self) {
        if self.apps_at.is_none_or(|t| t.elapsed().as_secs() > 600) {
            self.apps_at = Some(Instant::now());
            jobs::apps(&self.link);
        }
    }
    /// Look at the apps again in `ms`, and twice more: Windows takes some seconds to put a new shortcut into its own
    /// list, or to drop one, and does not say when it has.
    fn apps_changed(&mut self, ms: u64) {
        self.apps_at = None;
        self.apps_again = vec![10_000, 4000];
        self.later(Tick::Apps, ms);
    }
    fn refresh_search(&mut self) {
        if self.panel() != Some(&What::Start) {
            return;
        }
        let q = self.st.draft(Field::Search).to_string();
        if q.trim().is_empty() {
            return;
        }
        self.st.results = crate::search::refresh(&self.st, &q, &self.st.results);
        self.st.selected = self.st.selected.min(self.st.results.len().saturating_sub(1));
    }

    /// Exchange pins that cannot be started for the apps they stand for.
    fn mend_pins(&mut self) {
        let st = &mut self.st;
        let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mend = |v: &[String]| smooth_core::tasks::mend(v, &st.shortcuts, &apps);
        let (bar, start) = (st.cfg.bar.pins.as_deref().map(mend), st.cfg.bar.start_pins.as_deref().map(mend));
        st.taskbar_pins = mend(&st.taskbar_pins);
        self.set(|c| (c.bar.pins, c.bar.start_pins) = (bar, start));
    }

    /// Read the list of windows and match them with apps.
    pub fn windows(&mut self) {
        let list = self.lister.list();
        let st = &mut self.st;
        let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mut owner = HashMap::new();
        for w in &list {
            let own = smooth_core::tasks::own_shortcut(&w.aumid, &st.shortcuts, &apps).map(str::to_string);
            let app = || smooth_core::tasks::match_app(&w.aumid, &w.exe, &apps).map(|i| st.apps[i].id.clone());
            let id = own.or_else(app).unwrap_or_else(|| {
                // A pinned program that is not in the app list goes by its path.
                if !w.exe.is_empty() {
                    w.exe.clone()
                } else {
                    w.aumid.clone()
                }
            });
            owner.insert(w.hwnd, id);
        }
        let pairs: Vec<(isize, String)> = list.iter().map(|w| (w.hwnd, owner[&w.hwnd].clone())).collect();
        let pins = st.pins().to_vec();
        if st.cfg.bar.pins.is_none() && self.pins_were != pins {
            // The taskbar's pins arrive after the first look at the windows, and again with better ids. An arrangement
            // of one's own is in the settings.
            smooth_core::tasks::pins_first(&mut st.order, &pins);
            self.pins_were.clone_from(&pins);
        }
        let tasks = smooth_core::tasks::arrange(&mut st.order, &pins, &pairs, &st.cfg.bar.hidden_apps);
        for id in owner.values() {
            if id.contains(":\\") && !st.apps.iter().any(|a| a.id == *id) && !st.names.contains_key(id) {
                st.names.insert(id.clone(), util::file_stem(id));
                jobs::describe(&self.link, id.clone());
            }
        }
        for t in smooth_core::tasks::opened(&st.tasks, &tasks).filter(|t| t.id.contains(":\\") && st.icons.borrow().contains_key(&t.id)) {
            // Its picture was looked for while there was no window to ask.
            self.to.loader.load(t.id.clone(), t.windows.first().copied());
        }
        if tasks != st.tasks || list != st.wins {
            self.dirty |= topic::APPS;
        }
        st.attention.retain(|h| owner.contains_key(h));
        (st.wins, st.owner, st.tasks) = (list, owner, tasks);
        self.activated();
        // The last window of the app that is being looked at is gone, so there is nothing to look at.
        if matches!(self.panel(), Some(What::Windows(id)) if !self.st.owner.values().any(|o| o == id)) {
            self.close(!self.soft);
        }
        if let Some(p) = &self.passing {
            if let Some(h) = self.st.wins.iter().find(|w| !w.minimized && !p.known.contains(&w.hwnd)).map(|w| w.hwnd) {
                self.pass_to(h);
            }
        }
    }

    /// Step aside on screens where something covers everything; respect the Start and switcher preferences in games.
    pub fn look_around(&mut self) {
        let foreground = wins::foreground();
        // Start takes focus from the game. Keep checking the window it will return to.
        let front = foreground;
        if crate::gaming::selecting(front) {
            self.after(Tick::Look, 250);
            return;
        }
        let mut covered: Vec<isize> = vec![];
        self.reached.clear();
        for s in &self.screens {
            let reaches = |w: &wins::Win| !w.minimized && wins::reaches(w.hwnd, s.m.id, s.area(&self.st)) && !crate::gaming::selection_window(w.hwnd, &w.exe);
            if self.st.cfg.bar.hide == Hide::Covered && self.st.wins.iter().any(reaches) {
                self.reached.push(s.m.id);
            }
            // What is in front on that screen decides, not only what has the keyboard.
            let top = self.st.wins.iter().find(|w| w.monitor == s.m.id && !w.minimized).map(|w| w.hwnd);
            if [Some(front), top].into_iter().flatten().any(|h| wins::fullscreen(h) == Some(s.m.id) && !crate::gaming::selecting(h)) {
                covered.push(s.m.id);
            }
        }
        self.check_game(front);
        if self.game {
            self.covered = covered;
            return;
        }
        if let Some(m) = self.revealed {
            // Shown by the pointer at the edge; hidden again once the pointer is elsewhere.
            let near = !covered.contains(&m) && self.screens.iter().any(|s| s.m.id == m && self.near(s));
            let busy = self.shown.panel.is_some() || self.shown.menu.is_some() || !matches!(self.grab, crate::input::Grab::None) || self.in_tray_menu();
            if !near && !busy {
                self.revealed = None;
            } else {
                self.after(Tick::Look, 400);
            }
        }
        self.covered = covered;
        // The settings stay open next to other windows, but not on top of a video.
        if self.shown.panel.as_ref().is_some_and(|p| matches!(p.what, What::Settings(_)) && wins::fullscreen(front) == Some(p.monitor)) {
            self.close(false);
        }
        self.aside();
    }
    fn check_game(&mut self, front: isize) {
        let cfg = &self.st.cfg.games;
        let detected = crate::gaming::foreground(cfg, front, &self.st.wins);
        let overlay = self.game && !detected && (wins::shell_overlay(front) || crate::gaming::selecting(front));
        let now = Instant::now();
        let game = self.protection.update(cfg.step_aside, self.game, detected, overlay, now);
        let background = cfg.step_aside && cfg.background_quiet && self.st.wins.iter().any(|w| crate::gaming::matches(cfg, &w.exe));
        if background != self.st.background_game {
            self.st.background_game = background;
            if background {
                self.clear_notices();
            }
            self.dirty |= topic::VIEW | topic::PILL;
        }
        if game {
            if let Some(when) = self.protection.resume_at() {
                self.at(Tick::Look, when);
            }
        }
        self.set_game(game);
    }

    fn set_game(&mut self, game: bool) {
        if game == self.game {
            return;
        }
        self.game = game;
        self.st.orbit_open = false;
        let _ = self.to.media.send(media::Cmd::Quiet(game));
        if game {
            self.st.performance.clear();
            self.st.lyrics.suspend();
            for s in &mut self.screens {
                s.vanish(true);
            }
            self.take_keys();
            crate::pick::cancel();
            if win::captured() {
                win::capture(None);
            }
            self.let_go();
            self.close(false);
            self.clear_switch();
            self.clear_notices();
            self.taken(false);
            self.shown = Shown::default();
            self.hover = None;
            self.pointer = None;
            self.show_focus(None);
            self.focus_tray = false;
            self.revealed = None;
            self.before = 0;
            self.starting.clear();
            self.pasting = None;
            self.passing = None;
            self.tray_click = None;
            for t in [Tick::Reveal, Tick::Orbit, Tick::Tip, Tick::Haul, Tick::Switcher, Tick::Paste, Tick::Passing, Tick::TrayClick, Tick::TrayMenu, Tick::Hop, Tick::Unhover, Tick::Land, Tick::Level]
            {
                self.cancel(t);
            }
            self.demand();
        } else {
            self.clear_notices();
            self.take_keys();
        }
        self.dirty = topic::ALL;
    }

    fn clear_notices(&mut self) {
        self.st.completion = None;
        self.st.toast = None;
        self.st.code = None;
        self.st.volume_until = None;
        self.drop_shot();
        self.cancel(Tick::Pill);
    }
    pub fn gaming_quiet(&self) -> bool {
        self.game || self.st.background_game
    }

    /// Show as much of the bar on each screen as is wanted there.
    pub fn aside(&mut self) {
        if self.game {
            return;
        }
        for n in 0..self.screens.len() {
            let id = self.screens[n].m.id;
            let full = self.covered.contains(&id);
            if self.screens[n].keep_off(&self.st, full) && self.st.cfg.general.orbit && self.screens[n].m.primary {
                self.st.orbit_open = false;
                self.dirty |= topic::VIEW;
            }
            let s = &self.screens[n];
            let away = full || self.st.cfg.bar.hide == Hide::Always || self.reached.contains(&id);
            // It does not leave from under the pointer, except for something that is full screen.
            if away && !full && s.side == Side::Here && self.revealed.is_none() && self.near(s) {
                self.revealed = Some(id);
                self.after(Tick::Look, 400);
            }
            let s = &self.screens[n];
            let panel = self.shown.panel.as_ref().filter(|p| p.monitor == id).map(|p| in_the_middle(&p.what));
            let cargo = self.shown.cargo.as_ref().is_some_and(|c| s.concerns(c)) || self.taking.as_ref().is_some_and(|t| s.touches(t.size, t.at));
            let menu = self.shown.menu.as_ref().is_some_and(|p| p.monitor == id);
            // A screenshot preview can float above the pill while the other islands stay hidden.
            let shot = panel.is_some() && self.panel() == Some(&What::Shot);
            // Nor does the pill, while it is pointed at.
            let pointed = s.side == Side::Pill && matches!(self.hover, Some((w, Slot::Bar(Island::Pill), _)) if w == s.input);
            let side = Side::of(Scene {
                away,
                revealed: self.revealed == Some(id),
                used: panel == Some(false) && !shot || panel.is_none() && menu,
                middle: panel == Some(true) || cargo || self.shown.picker.as_ref().is_some_and(|p| p.monitor == id),
                news: pointed || shot || self.news(full),
            });
            if s.side != side {
                let from = self.along(&self.screens[n]);
                self.screens[n].step_aside(&self.st, self.motion, side, from);
                self.dirty |= topic::CLOCK;
            }
            if pointed {
                self.after(Tick::Look, 400);
            }
        }
    }
    /// Never wake a hidden bar over a game or a full-screen video.
    fn news(&self, full: bool) -> bool {
        if self.gaming_quiet() || full {
            return false;
        }
        let (st, now) = (&self.st, Instant::now());
        let secs = Duration::from_secs(st.cfg.alerts.seconds as u64);
        // A code is offered for longer than anyone wants the pill in the way.
        let code = st.code.as_ref().is_some_and(|c| c.until > now && (c.copied || c.until - now + secs > CODE));
        let shot = st.shot.is_some_and(|s| s.until > now);
        st.completion.is_some_and(|t| t > now) || st.volume_until.is_some_and(|t| t > now) || !full && (shot || st.toast.as_ref().is_some_and(|t| t.until > now) || code)
    }
    /// Where the pointer is on the desktop. Automatic checks only pretend to have one.
    pub fn pointer(&self) -> (i32, i32) {
        if self.run.hands_off {
            self.last
        } else {
            util::cursor()
        }
    }
    /// How far the pointer is from the edge the bar is at, if it is on that screen.
    pub fn depth(&self, s: &Overlay) -> Option<i32> {
        let (x, y) = self.pointer();
        (util::monitor_at(x, y) == s.m.id).then_some(if self.st.cfg.bar.edge == Edge::Bottom { s.m.y + s.m.h - y } else { y - s.m.y })
    }
    /// Where along the bar the pointer is, if it is on that screen.
    fn along(&self, s: &Overlay) -> Option<f32> {
        let (x, y) = self.pointer();
        (util::monitor_at(x, y) == s.m.id).then(|| s.point(x - s.m.x, 0).0)
    }
    pub fn at_edge(&self, s: &Overlay) -> bool {
        self.depth(s).is_some_and(|d| (d as f32) <= (6.0 * s.scale).max(4.0))
    }
    fn near(&self, s: &Overlay) -> bool {
        self.depth(s).is_some_and(|d| (d as f32) < (crate::layout::strip(&self.st) + 4.0) * s.scale)
    }

    fn power(&mut self) -> bool {
        let before = self.st.battery;
        let b = power::battery();
        if b != before {
            self.st.battery = b;
            self.dirty |= topic::POWER;
        }
        power_source_changed(before, b)
    }
    fn refresh_power(&mut self) {
        let _ = self.to.power.send(power::Pick::Refresh);
        let _ = self.to.light.send(power::Cmd::Refresh);
    }
    /// Give the time since the last look to the app that was in front, unless nobody was there.
    fn screen_time(&mut self) {
        if !self.st.cfg.bar.usage {
            return;
        }
        let now = util::now();
        let secs = now - self.used.1;
        self.used.1 = now;
        if self.visible() && (1..=300).contains(&secs) && util::idle_seconds() < 180 && !self.used.0.is_empty() {
            let id = self.used.0.clone();
            self.st.screen.add(self.st.today(), &id, secs);
            self.unsaved.screen = true;
            self.after(Tick::Save, 60_000);
            self.dirty |= topic::SCREEN;
        }
    }

    // Panels.

    pub fn panel(&self) -> Option<&What> {
        self.shown.panel.as_ref().map(|p| &p.what)
    }
    /// The screen to open something on when nobody said which.
    pub fn here(&self) -> isize {
        let (x, y) = util::cursor();
        let m = util::monitor_at(x, y);
        if self.screens.iter().any(|s| s.m.id == m) {
            m
        } else {
            self.st.monitor
        }
    }
    pub fn screen(&self, id: isize) -> Option<&Overlay> {
        self.screens.iter().find(|s| s.m.id == id)
    }

    /// Open a panel. `from`: what it belongs to; found out when not given.
    pub fn open(&mut self, what: What, monitor: Option<isize>, from: Option<Rect>) {
        if self.game {
            return;
        }
        self.check_game(wins::foreground());
        if self.game {
            return;
        }
        self.clear_tray_menu();
        self.close_menu();
        self.cancel(Tick::Unhover);
        // A screen that has just lost its bar cannot show anything.
        let monitor = monitor.filter(|m| self.screen(*m).is_some()).unwrap_or_else(|| match &self.shown.panel {
            Some(p) => p.monitor,
            None => self.here(),
        });
        let island = match &what {
            What::Widget(i) => *i,
            What::Calendar | What::Weather | What::Quick(_) => Island::Status,
            What::Clips | What::Focus | What::Todos if self.st.cfg.bar.order.contains(&Island::Workspace) => Island::Workspace,
            What::Home if self.st.cfg.bar.dual() => Island::Status,
            What::Start if self.st.cfg.bar.floating_panels => Island::Apps,
            What::Windows(_) => Island::Apps,
            _ => Island::Pill,
        };
        let from = from.or_else(|| {
            let s = self.screen(monitor)?;
            if !self.st.cfg.bar.floating_panels || crate::overlay::panel_owner(&what).is_none() {
                return s.island(island).or_else(|| s.island(Island::Pill));
            }
            // Keyboard shortcuts and deeper Quick settings pages use the same button as a click.
            let target = &what;
            let bar = s.surface(Slot::Bar(island)).or_else(|| s.surface(Slot::Bar(Island::Pill)))?;
            let find = |target: &What| bar.page.out.spots.iter().find(|b| matches!(&b.act, Act::Toggle(w) if w == target));
            let button = find(target).or_else(|| if matches!(what, What::Quick(_)) { find(&What::Quick(Quick::Main)) } else { None });
            Some(button.map_or(bar.rect, |b| b.r.offset(bar.rect.x, bar.rect.y)))
        });
        let fresh = self.panel() != Some(&what);
        let was = std::mem::take(&mut self.soft);
        self.shown.panel = Some(Panel { what: what.clone(), monitor, from: from.unwrap_or(rect(0.0, 0.0, 0.0, 0.0)) });
        self.passing = None;
        self.shown.tip = None;
        self.st.monitor = monitor;
        self.show_focus(None);
        self.set_field(None);
        if fresh {
            self.switch_cursor = matches!(what, What::Switcher).then(|| self.pointer());
        }
        self.reset_settings_search();
        if fresh || was {
            self.prepare(&what);
        }
        self.dirty |= topic::VIEW;
        // A game can keep recentering the pointer until it loses foreground focus.
        let switcher = what == What::Switcher;
        if !self.run.hands_off && (!switcher || wins::fullscreen(wins::foreground()).is_some() || win::cursor_confined()) {
            if let Some(h) = self.screen(monitor).map(|s| s.input) {
                let front = wins::foreground();
                if front != h {
                    if !self.screens.iter().any(|s| s.input == front) {
                        self.before = front;
                    }
                    win::focus(h);
                }
                if switcher && wins::foreground() == h {
                    win::release_cursor();
                    self.switch_cursor = Some(self.pointer());
                }
            }
        }
    }
    /// Open by pointing: no keyboard, and it leaves with the pointer.
    pub fn open_soft(&mut self, what: What, monitor: isize, from: Rect) {
        if self.game {
            return;
        }
        self.shown.panel = Some(Panel { what, monitor, from });
        self.shown.tip = None;
        self.soft = true;
        self.dirty |= topic::VIEW;
    }
    pub fn check_managers(&mut self) {
        if self.st.checking_managers || self.run.hands_off {
            return;
        }
        self.st.checking_managers = true;
        self.dirty |= topic::VIEW;
        let link = self.link.clone();
        util::thread("managers", move || {
            let status = crate::association::read();
            link.send(Msg::Managers(status));
        });
    }
    /// Have ready what a panel is going to show.
    fn prepare(&mut self, w: &What) {
        self.st.orbit_open = false;
        self.cancel(Tick::Orbit);
        self.cancel_todo_edit();
        self.st.mixer = false;
        self.st.active_audio = false;
        self.forget_password();
        let watch = matches!(w, What::Quick(Quick::Sound));
        let _ = self.to.audio.send(audio::Cmd::Watch(watch));
        match w {
            What::Start => {
                self.st.folder = None;
                self.st.more_pins = false;
                self.st.library_scroll = 0.;
                self.st.quick_tools = false;
                self.st.now = util::local_now();
                self.st.drafts.insert(Field::Search, TextBox::default());
                (self.st.results, self.st.selected) = (vec![], 0);
                self.set_field(Some(Field::Search));
                self.refresh_apps();
                if self.st.cfg.search.recent {
                    jobs::recent(&self.link);
                }
            }
            What::Clips => self.open_clips(),
            What::Calendar => {
                self.st.now = util::local_now();
                self.st.day = self.st.today();
            }
            What::Home => self.st.now = util::local_now(),
            What::Quick(q) => match q {
                Quick::Main => {
                    let _ = self.to.light.send(power::Cmd::Refresh);
                    self.after(Tick::Rescan, 0);
                }
                Quick::Wifi | Quick::Bluetooth | Quick::Power => self.after(Tick::Rescan, 0),
                Quick::Sound => {
                    if self.st.net.bluetooth == Some(true) {
                        let _ = self.to.net.send(net::Cmd::Devices);
                    }
                }
                Quick::Tray => {}
            },
            What::Widget(Island::Wallpaper) => jobs::wallpapers(&self.link),
            What::Widget(Island::Ai) => self.request_quota(false),
            What::Widget(Island::ScreenTime) => {
                self.st.screen_day = 0;
                self.screen_time();
            }
            What::Widget(Island::Memory | Island::Cpu | Island::Disk | Island::Network) => {
                self.st.top.clear();
                self.later(Tick::Stats, 0);
            }
            What::Settings(page) => {
                if matches!(page, Page::Files | Page::Tasks | Page::Performance) {
                    self.check_managers();
                }
                if *page == Page::Ai {
                    self.request_quota(false);
                }
                let c = &self.st.cfg;
                for (f, t) in [(Field::Name, &c.general.name), (Field::Font, &c.look.font), (Field::Github, &c.feeds.github)] {
                    self.st.drafts.insert(f, TextBox::new(t));
                }
                if matches!(page, Page::General | Page::Desktop) {
                    self.st.autostart = crate::install::autostart();
                }
            }
            _ => {}
        }
    }
    fn reset_settings_search(&mut self) {
        self.st.drafts.remove(&Field::SettingsSearch);
        self.st.settings_selected = 0;
        self.st.setting_target = None;
        self.st.search_return = None;
    }
    /// Close what is open. `back`: return the keyboard to whoever had it.
    pub fn close(&mut self, back: bool) {
        self.clear_tray_menu();
        self.close_menu();
        self.shown.tip = None;
        let Some(p) = self.shown.panel.take() else { return };
        self.cancel_todo_edit();
        self.reset_settings_search();
        if p.what == What::Switcher {
            self.clear_switch();
        }
        self.commit_field();
        self.set_field(None);
        self.forget_password();
        if matches!(p.what, What::Welcome(_)) && !self.st.cfg.general.welcomed {
            self.set(|c| c.general.welcomed = true);
        }
        let _ = self.to.audio.send(audio::Cmd::Watch(false));
        self.show_focus(None);
        self.soft = false;
        self.switch_cursor = None;
        self.dirty |= topic::VIEW;
        self.later(Tick::Trim, 5000);
        let mine = wins::foreground();
        if back && self.before != 0 && self.screens.iter().any(|s| s.input == mine) {
            // The window that was in front may be the one that was just closed.
            let next = Some(self.before).filter(|w| wins::exists(*w)).or_else(|| self.st.wins.iter().find(|w| !w.minimized && wins::exists(w.hwnd)).map(|w| w.hwnd));
            if let Some(w) = next {
                wins::activate(w);
            }
        }
        self.before = 0;
    }
    pub fn forget_password(&mut self) {
        self.st.wifi_ask = None;
        self.st.drafts.remove(&Field::WifiPassword);
    }
    pub fn close_menu(&mut self) {
        if let Some(menu) = self.shown.menu.take() {
            if menu.what == What::Menu(Menu::Input) && !self.run.hands_off {
                self.to.indicator.menu(false);
                let target = std::mem::take(&mut self.before);
                if !self.game && target != 0 && wins::exists(target) && self.screens.iter().any(|s| s.input == wins::foreground()) {
                    unsafe {
                        let _ = windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow(util::hwnd(target));
                    }
                }
            }
            self.show_focus(None);
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_menu(&mut self, what: What, monitor: isize, x: f32, y: f32) {
        if self.game {
            return;
        }
        self.check_game(wins::foreground());
        if self.game {
            return;
        }
        self.clear_tray_menu();
        self.shown.tip = None;
        self.cancel(Tick::Tip);
        self.show_focus(None);
        if what == What::Menu(Menu::Input) {
            if self.panel().is_some() {
                // Keep the original app as the return target when coming from another Aether panel.
                let before = self.before;
                self.close(false);
                self.before = before;
            }
            if !self.run.hands_off {
                self.to.indicator.menu(true);
                self.to.indicator.request(crate::indicator::Request::Refresh);
            }
        }
        self.shown.menu = Some(Panel { what, monitor, from: rect(x, y, 0.0, 0.0) });
        self.dirty |= topic::VIEW;
        if !self.run.hands_off {
            if let Some(h) = self.screen(monitor).map(|s| s.input) {
                let front = wins::foreground();
                if front != h {
                    if !self.screens.iter().any(|s| s.input == front) {
                        self.before = front;
                    }
                    win::focus(h);
                }
            }
        }
    }
    /// Whether this is already open, in any of its variants.
    pub fn is_open(&self, w: &What, monitor: isize) -> bool {
        self.shown.panel.as_ref().is_some_and(|p| p.monitor == monitor && (p.what == *w || matches!((&p.what, w), (What::Quick(_), What::Quick(_)))))
    }

    // Things that happen to the user.

    fn notes(&mut self, e: notify::Event) {
        if self.to.notes.is_none() {
            // Read before they were switched off.
            return;
        }
        match e {
            notify::Event::Denied => self.st.notes_denied = true,
            notify::Event::All(v, new) => {
                self.st.notes_denied = false;
                self.st.notes = v;
                // Pictures of people go when their messages do.
                let notes = &self.st.notes;
                self.st.icons.borrow_mut().retain(|k, _| k.strip_prefix(FACE).is_none_or(|p| notes.iter().any(|n| n.face.as_ref().is_some_and(|f| f.path == p))));
                let fresh: Vec<_> = self.st.notes.iter().filter(|n| new.contains(&n.id) && !self.st.cfg.alerts.muted.contains(&n.aumid)).cloned().collect();
                for n in fresh.into_iter().rev() {
                    self.toast(n);
                }
            }
        }
        self.dirty |= topic::NOTES;
    }
    pub fn quiet(&self) -> bool {
        self.gaming_quiet() || self.st.cfg.alerts.do_not_disturb || self.st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none())
    }
    /// Let the pill say something.
    pub fn toast(&mut self, n: notify::Note) {
        if self.gaming_quiet() || self.st.cfg.alerts.do_not_disturb {
            return;
        }
        // The same thing said twice: by a program and by the phone, or as a balloon that Windows
        // turns into a notification.
        let text = format!("{}\n{}", n.title, n.body);
        let again = self.said.0 == text && self.said.1.elapsed() < Duration::from_secs(4);
        self.said = (text, Instant::now());
        if again || self.told_by_shot(&n.aumid) {
            return;
        }
        let secs = Duration::from_secs(self.st.cfg.alerts.seconds as u64);
        if self.st.cfg.alerts.codes {
            if let Some(d) = smooth_core::codes::find(&format!("{}\n{}", n.title, n.body)) {
                let from = if n.title.is_empty() { n.app.clone() } else { n.title.clone() };
                self.keep(StashKind::Code { code: d.clone(), from: from.clone() });
                self.st.code = Some(Code { digits: d, from, copied: false, until: Instant::now() + CODE });
                self.dirty |= topic::PILL;
                return;
            }
        }
        if self.st.cfg.alerts.in_pill && !self.quiet() {
            self.st.toast = Some(Toast { note: n, until: Instant::now() + secs });
            self.dirty |= topic::NOTES;
        }
    }
    /// A message of our own.
    pub fn say(&mut self, title: &str, body: &str) {
        if self.gaming_quiet() || self.st.cfg.alerts.do_not_disturb {
            return;
        }
        let n = notify::Note { id: 0, app: smooth_core::APP.into(), aumid: String::new(), title: title.into(), body: body.into(), at: util::now(), face: None, link: None };
        self.st.toast = Some(Toast { note: n, until: Instant::now() + Duration::from_secs(self.st.cfg.alerts.seconds as u64) });
        crate::uia::announce(self, &format!("{title} {body}"));
        self.dirty |= topic::NOTES;
    }
    /// Whether the tray icons are shown in a panel, which has the keyboard. On the bar they leave it where it is.
    fn tray_in_panel(&self) -> bool {
        self.panel() == Some(&What::Quick(Quick::Main))
    }
    /// A tray app can only take focus for its menu if the foreground app grants it. Until the menu is gone the bar stays
    /// below it.
    pub fn begin_tray_menu(&mut self, input: isize, window: isize, pid: u32) {
        if self.game || pid == 0 || self.run.hands_off {
            return;
        }
        let panel = self.tray_in_panel();
        if panel && wins::foreground() != input {
            win::focus(input);
        }
        self.tray_menu = Some(TrayMenu { window, pid, input, focus: MenuFocus::Waiting });
        // On the bar nothing waits to be closed, so a slow program may take its time.
        self.later(Tick::TrayMenu, if panel { 500 } else { 3000 });
    }

    pub fn resume_tray_input(&mut self, input: isize) {
        if !self.run.hands_off && self.tray_in_panel() && self.tray_menu.as_ref().is_some_and(|menu| menu.input == input) && wins::foreground() != input {
            win::focus(input);
        }
    }

    /// Is the menu of a tray icon open, or about to be? The bar does not leave from under it.
    fn in_tray_menu(&self) -> bool {
        self.tray_menu.as_ref().is_some_and(|m| matches!(m.focus, MenuFocus::Waiting) || wins::menu_of(m.pid, |h| self.st.wins.iter().any(|w| w.hwnd == h)))
    }
    fn clear_tray_menu(&mut self) {
        self.tray_menu = None;
        self.cancel(Tick::TrayMenu);
    }

    fn tray_foreground(&mut self, settled: bool) {
        let Some(menu) = &mut self.tray_menu else { return };
        let front = wins::foreground();
        let foreground = if front == menu.input {
            Foreground::Panel
        } else if wins::pid(util::hwnd(front)) == menu.pid {
            Foreground::Owner
        } else {
            Foreground::Elsewhere
        };
        match menu.focus.change(foreground, settled, wins::exists(menu.window)) {
            tray_menu::Action::KeepWaiting => {}
            tray_menu::Action::TrackOwner => {
                menu.focus = MenuFocus::App;
                self.cancel(Tick::TrayMenu);
            }
            tray_menu::Action::WaitForExit => self.later(Tick::TrayMenu, 120),
            tray_menu::Action::Clear => self.clear_tray_menu(),
            tray_menu::Action::Close => self.close(false),
            tray_menu::Action::Restore => {
                let input = menu.input;
                self.clear_tray_menu();
                if self.tray_in_panel() {
                    win::focus(input);
                }
            }
        }
    }

    fn tray(&mut self, e: tray::Event) {
        match e {
            tray::Event::Icons(v) => {
                if self.st.tray == v {
                    return;
                }
                if let Some((i, _)) = self.tray_click {
                    let at = |list: &[tray::Icon]| list.get(i).map(|t| (t.hwnd, t.uid));
                    if at(&self.st.tray) != at(&v) {
                        self.tray_click = None;
                    }
                }
                let mut icons = self.st.icons.borrow_mut();
                for i in v.len()..self.st.tray.len() {
                    icons.remove(&format!("tray:{i}"));
                    icons.remove(&format!("tray-match:{i}"));
                }
                for (i, t) in v.iter().enumerate() {
                    if self.st.tray.get(i).is_none_or(|old| old.image != t.image || old.art_key != t.art_key || old.pin_key != t.pin_key) {
                        icons.remove(&format!("tray:{i}"));
                        icons.remove(&format!("tray-match:{i}"));
                    }
                }
                drop(icons);
                self.st.tray = v;
                self.dirty |= topic::TRAY;
            }
            tray::Event::Balloon { hwnd, title, body } => {
                let exe = self.st.tray.iter().find(|i| i.hwnd == hwnd).and_then(|i| util::process_path(tray::owner_pid(i))).unwrap_or_default();
                let id = self.st.apps.iter().find(|a| a.target.eq_ignore_ascii_case(&exe)).map_or(exe, |a| a.id.clone());
                if !self.st.cfg.alerts.muted.contains(&id) {
                    let app = self.st.app_name(&id);
                    self.toast(notify::Note { id: 0, app, aumid: id, title, body, at: util::now(), face: None, link: None });
                }
            }
        }
    }
    /// Say when a limit is nearly used up, and when it is back.
    fn limits(&mut self) {
        let now = util::now();
        let seats = usage::seats(&self.st.cfg.ai, &self.st.accounts);
        let mut news = vec![];
        for (p, seat) in self.st.accounts.iter().zip(seats) {
            for w in &p.windows {
                if w.expired(now) {
                    continue;
                }
                let is = w.clone();
                let was = self.used_up.insert((p.id.clone(), w.label.clone(), w.length), is.used);
                if let Some(t) = was.and_then(|was| usage::turn(was, is.used)).filter(|_| seat != Seat::Hidden) {
                    news.push((p.name.clone(), t, is));
                }
            }
        }
        if self.st.cfg.ai.warn && !self.quiet() {
            for (name, t, w) in news {
                let what = crate::views::widgets::window_name(&w);
                let limit = |used| crate::views::bar::limit(&self.st.cfg.ai, used);
                match t {
                    Turn::NearlyOut if w.resets_at > now => self.say(
                        &format!("{name}: {}", tr("limit nearly used up")),
                        &format!("{what}: {}, {}", limit(w.used), tr("resets in {}").replace("{}", &smooth_core::i18n::span(w.resets_at - now))),
                    ),
                    Turn::NearlyOut => self.say(&format!("{name}: {}", tr("limit nearly used up")), &format!("{what}: {}", limit(w.used))),
                    Turn::Fresh => self.say(&format!("{name}: {}", tr("limit is back")), &what),
                }
            }
        }
    }
    fn arrived(&mut self) {
        if !self.run.trial && !self.run.hands_off {
            self.restore_timer();
        }
        crate::install::refresh();
    }

    fn restore_timer(&mut self) {
        // Never consume a saved timer on startup. The next state change replaces it.
        let Ok(t) = store::load::<KeptTimer>(&file("timer.json")) else {
            self.timer_storage = false;
            self.say("计时记录无法读取", "已保留原文件，本次计时仅在运行期间有效");
            return;
        };
        self.timer_storage = true;
        self.st.timer = t.remaining_ms(wall_ms()).map(|ms| {
            let left = Duration::from_millis(ms as u64);
            Timer { total: t.total, ends: Instant::now() + left, paused: t.paused.then_some(left), focus: t.focus, todo_id: t.todo_id }
        });
        if self.st.focus_index().is_none() {
            if let Some(timer) = &mut self.st.timer {
                timer.todo_id = None;
            }
        }
        if self.st.timer.is_some() {
            self.dirty |= topic::TIMER;
        }
    }

    pub fn timer_changed(&mut self) {
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if self.timer_storage {
            self.unsaved.timer = true;
            self.after(Tick::Save, 150);
        }
    }

    fn timer_done(&mut self) {
        let Some(t) = self.st.timer.take() else { return };
        let focus = t.focus;
        let total = t.total;
        self.st.finished_focus = focus.then_some(t);
        self.timer_changed();
        if self.quiet() || crate::gaming::foreground(&self.st.cfg.games, wins::foreground(), &self.st.wins) {
            return;
        }
        if self.st.cfg.alerts.timer_sound {
            unsafe {
                let _ = windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK);
            }
        }
        let len = smooth_core::i18n::exact(total);
        self.say(if focus { tr("Focus is over") } else { tr("Time is up") }, &len);
    }

    // Settings and files.

    /// Change the settings and do whatever follows from the change.
    pub fn set(&mut self, f: impl FnOnce(&mut Config)) {
        let was = self.st.cfg.clone();
        f(&mut self.st.cfg);
        self.st.cfg.repair();
        let now = self.st.cfg.clone();
        if was == now {
            return;
        }
        self.unsaved.config = true;
        self.later(Tick::Save, 400);
        if was.home.lyrics != now.home.lyrics || was.home.media != now.home.media {
            let t = if now.home.lyrics && now.home.media { self.st.track.as_ref() } else { None };
            self.st.lyrics.track(t, &self.link, true);
            self.cancel(Tick::Lyric);
        }
        if was.look != now.look || was.general.language != now.general.language {
            if was.look.font != now.look.font {
                self.gfx.shared.set_family(&now.look.font);
            }
            self.look();
            if was.look.glass != now.look.glass {
                self.wallpaper();
            }
            self.later(Tick::Restyle, 25);
        }
        if was.general.size != now.general.size || was.bar.edge != now.bar.edge || was.bar.dual() != now.bar.dual() || was.bar.all_screens != now.bar.all_screens {
            let open = self.shown.panel.clone();
            self.start_over();
            // Stay in the settings while trying things out.
            if let Some(p) = open {
                self.open(p.what, Some(p.monitor), None);
            }
        }
        let g = |c: &Config| {
            let g = &c.general;
            (g.replace_taskbar, g.win_key, g.alt_tab, g.media_keys, g.clips_key && c.feeds.clipboard, c.home.notifications, c.bar.reserve_space, c.bar.hide, c.managers.task_key)
        };
        if was.managers != now.managers {
            win::publish_providers(self.host, &now.managers);
        }
        if was.games != now.games {
            self.look_around();
        }
        if !now.alerts.codex_done {
            self.st.completion = None;
        }
        if !was.alerts.do_not_disturb && now.alerts.do_not_disturb {
            self.clear_notices();
        }
        if was.general.replace_taskbar != now.general.replace_taskbar {
            self.take_over();
            self.look_around();
        } else if g(&was) != g(&now) {
            self.take_keys();
            self.reserve();
            self.look_around();
        } else if was.bar.icon_size != now.bar.icon_size {
            self.later(Tick::WorkArea, 135);
        }
        if !now.alerts.shots || !now.feeds.clipboard {
            self.drop_shot();
        }
        if was.weather.town != now.weather.town {
            self.st.weather = None;
            self.st.towns.clear();
            self.later(Tick::Weather, 0);
        }
        if was.feeds.calendars != now.feeds.calendars {
            self.st.events.clear();
            self.later(Tick::Calendars, 0);
        }
        if now.reads_notifications() != self.to.notes.is_some() {
            self.to.notes = now.reads_notifications().then(|| notify::start(self.link.post(Msg::Notes)));
            self.st.notes.clear();
            self.st.notes_denied = false;
        }
        if was.ai.enabled() != now.ai.enabled() {
            self.st.quota.reset(&now.ai, &mut self.st.accounts);
            self.used_up.clear();
            self.dirty |= topic::LIMITS;
            self.after(Tick::Limits, 0);
        }
        if was.feeds.github != now.feeds.github {
            self.st.github.clear();
            self.later(Tick::Github, 0);
        }
        if was.search.categories != now.search.categories || was.search.alphabetic != now.search.alphabetic || was.search.all_apps != now.search.all_apps {
            crate::views::start::folders(&mut self.st);
        }
        if was.bar.pins != now.bar.pins || was.bar.hidden_apps != now.bar.hidden_apps {
            self.windows();
        }
        if was.bar.pins != now.bar.pins || was.bar.start_pins != now.bar.start_pins {
            crate::search::pins_changed(&mut self.st);
        }
        if !now.bar.order.contains(&Island::Performance) {
            self.st.performance.clear();
        }
        if (was.bar.order != now.bar.order || was.bar.disk != now.bar.disk || was.managers.interval != now.managers.interval)
            && (now.bar.order.contains(&Island::Disk) || now.bar.order.contains(&Island::Performance))
        {
            self.later(Tick::Stats, 0);
        }
        if was.bar.icons != now.bar.icons || was.bar.magnify != now.bar.magnify {
            self.after(Tick::Restyle, 0);
        }
        self.dirty = topic::ALL;
    }

    fn finish_save(&mut self) -> bool {
        let Some(p) = self.writer.take() else { return true };
        if p.handle.join().unwrap_or(false) {
            return true;
        }
        self.unsaved.merge(p.flags);
        false
    }

    fn queue_save(&mut self) {
        if self.writer.is_some() || !self.unsaved.any() {
            return;
        }
        let u = std::mem::take(&mut self.unsaved);
        let st = &self.st;
        let cfg = u.config.then(|| st.cfg.clone());
        let todos = u.todos.then(|| st.todos.clone());
        let own = u.own.then(|| st.own.clone());
        let stash = u.stash.then(|| st.stash.clone());
        let screen = u.screen.then(|| st.screen.clone());
        let timer = u.timer.then(|| keep_timer(st.timer.as_ref()));
        let dir = util::data_dir();
        let link = self.link.clone();
        self.write_id = self.write_id.wrapping_add(1);
        let id = self.write_id;
        match std::thread::Builder::new().name("aether-save".into()).spawn(move || {
            let mut ok = true;
            if let Some(x) = cfg {
                ok &= x.save(&dir.join("config.toml")).is_ok();
            }
            if let Some(x) = todos {
                ok &= store::save(&dir.join("todos.json"), &x).is_ok();
            }
            if let Some(x) = own {
                ok &= store::save(&dir.join("events.json"), &x).is_ok();
            }
            if let Some(x) = stash {
                ok &= store::save(&dir.join("stash.json"), &x).is_ok();
            }
            if let Some(x) = screen {
                ok &= store::save(&dir.join("screen.json"), &x).is_ok();
            }
            if let Some(x) = timer {
                ok &= store::save(&dir.join("timer.json"), &x).is_ok();
            }
            link.send(Msg::Saved(id));
            ok
        }) {
            Ok(handle) => self.writer = Some(PendingWrite { id, flags: u, handle }),
            Err(_) => {
                self.unsaved.merge(u);
                self.later(Tick::Save, 30_000);
            }
        }
    }

    pub fn save(&mut self) -> bool {
        self.finish_save();
        self.queue_save();
        let ok = self.finish_save() && !self.unsaved.any();
        if !ok {
            self.later(Tick::Save, 30_000);
        }
        ok
    }

    pub fn quit(&mut self) {
        self.quit = true;
    }
    fn leave(&mut self) -> Result<()> {
        self.screen_time();
        let saved = self.save();
        win::clear_providers(self.host);
        audio::stop_listening();
        keys::stop();
        tray::stop();
        self.screens.clear();
        if !self.run.trial {
            taskbar::give_back(Duration::from_secs(2));
        }
        if saved {
            Ok(())
        } else {
            Err(data_error("未保存的修改"))
        }
    }

    // For the parts of the program that live in other files.

    pub fn link_host(&self) -> isize {
        self.host
    }
    /// Whose keyboard it was before a panel took it, or 0.
    pub fn before(&self) -> isize {
        self.before
    }
}

/// Start the interface and stay in it until the end.
pub fn start(run: Run) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    // Animations need it for as long as the thread runs.
    let _queue =
        unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
    // For dragging things onto the bar.
    unsafe { windows::Win32::System::Ole::OleInitialize(None)? };
    App::new(run)?.main_loop()
}

fn active_levels(listening: bool, playing: bool, incoming: [f32; os::audio::BANDS]) -> Option<[f32; os::audio::BANDS]> {
    (listening && playing).then_some(incoming)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_wakes_only_at_visible_boundaries() {
        let start = Instant::now();
        let ends = start + Duration::from_secs(60);
        for ms in [0, 1, 2, 8, 12, 300, 999, 1000, 59832, 59999, 60000, 60001] {
            let now = start + Duration::from_millis(ms);
            assert_eq!(countdown_wake(ends, now, false), ends);
            assert_eq!(countdown_wake(ends, now, true), ends.min(start + Duration::from_secs(ms / 1000 + 1)));
        }
    }

    #[test]
    fn save_retries_keep_concurrent_edits() {
        let mut flags = Unsaved { config: true, ..Default::default() };
        flags.merge(Unsaved { todos: true, screen: true, ..Default::default() });
        assert!(flags.any() && flags.config && flags.todos && flags.screen && !flags.stash);
    }
    #[test]
    fn step_aside_survives_native_start_menu_until_focus_leaves() {
        let mut p = crate::gaming::Protection::default();
        let t = Instant::now();
        assert!(p.update(true, false, true, false, t));
        assert!(p.update(true, true, false, true, t));
        assert!(p.update(true, true, false, false, t));
        assert!(!p.update(true, true, false, false, t + crate::gaming::SETTLE));
        assert!(!p.update(true, false, false, true, t));
        assert!(!p.update(false, true, true, true, t));
    }
    #[test]
    #[ignore = "hidden Windows integration run with a fresh AETHER_HOME"]
    fn aether_game_interruptions() -> Result<()> {
        assert!(std::env::var_os("AETHER_TEST").is_some());
        let home = std::env::var_os("AETHER_HOME").map(std::path::PathBuf::from).unwrap();
        assert!(!home.exists() && home == util::data_dir());
        unsafe {
            RoInitialize(RO_INIT_SINGLETHREADED)?;
        }
        let _q =
            unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
        unsafe {
            windows::Win32::System::Ole::OleInitialize(None)?;
        }
        let mut app = App::new(Run { trial: true, hands_off: true, screens: 1, startup: false })?;
        if std::env::var_os("AETHER_BENCH_ONLY").is_some() {
            assert!(!app.screens.is_empty());
            return app.leave();
        }
        app.motion.reduced = true;
        assert!(!app.screens.is_empty());
        let until = Instant::now() + Duration::from_secs(60);
        app.st.cfg.games.step_aside = false;
        app.check_game(wins::foreground());
        // Exercise both monitor states independently of what happens to be on
        // the user's desktop while these synthetic pointer events run.
        app.covered = vec![app.screens[0].m.id];
        app.reached.clear();
        app.revealed = None;
        app.aside();
        assert!(!app.screens[0].side.shows(Island::Apps));
        app.covered.clear();
        app.aside();
        assert!(app.screens[0].side.shows(Island::Apps));
        exercise_qq_tray(&mut app);
        exercise_status_controls(&mut app);
        exercise_devices(&mut app);
        exercise_drag(&mut app);
        exercise_seek(&mut app);
        app.open(What::Focus, None, None);
        app.st.timer = Some(Timer { total: 60, ends: until, paused: None, focus: false, todo_id: None });
        app.event(Ev::Visible(false));
        app.settle();
        assert_eq!(app.timers.iter().find(|x| x.0 == Tick::Second).map(|x| x.1), Some(until), "screen off only needs expiry");
        app.event(Ev::Locked(true));
        app.event(Ev::Visible(true));
        app.settle();
        assert!(!app.visible() && !app.waiting(Tick::Look) && !app.waiting(Tick::Stats));
        app.event(Ev::Visible(false));
        app.event(Ev::Locked(false));
        assert!(!app.visible());
        app.event(Ev::Visible(true));
        app.settle();
        assert!(app.visible() && app.waiting(Tick::Look));
        app.later(Tick::Minute, 30_000);
        app.event(Ev::ClockChanged);
        assert!(app.timers.iter().any(|(tick, at)| *tick == Tick::Minute && *at <= Instant::now()));
        assert!(app.timers.iter().any(|(tick, at)| *tick == Tick::Second && *at < until));
        app.st.timer = None;
        app.close(false);
        assert!(!app.timer_storage);
        app.restore_timer();
        app.act(Act::Focus, app.keyboard());
        assert!(app.save());
        app.st.timer = None;
        app.restore_timer();
        assert!(app.st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none() && !t.left().is_zero()));
        app.act(Act::TimerPause, app.keyboard());
        assert!(app.save());
        let left = app.st.timer.as_ref().unwrap().left().as_millis();
        app.st.timer = None;
        app.restore_timer();
        assert_eq!(app.st.timer.as_ref().unwrap().paused.unwrap().as_millis(), left);
        app.act(Act::Timer(300), app.keyboard());
        assert!(app.st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_some()), "a shortcut replaced the paused focus session");
        app.close(false);
        app.act(Act::TimerPause, app.keyboard());
        assert!(app.st.timer.as_ref().unwrap().paused.is_none());
        app.act(Act::TimerStop, app.keyboard());
        assert!(app.save());
        app.restore_timer();
        assert!(app.st.timer.is_none());
        app.st.drafts.insert(Field::Todo, TextBox::new("午餐 13:00"));
        app.submit(Field::Todo);
        assert_eq!(app.st.todos.last().unwrap().text, "午餐 13:00");
        assert!(app.st.own.is_empty());
        exercise_task_focus(&mut app);
        app.st.day = app.st.today().add(2);
        app.st.drafts.insert(Field::Agenda, TextBox::new("Lunch 13:00"));
        app.submit(Field::Agenda);
        assert_eq!(app.st.own[0].start, app.st.day.at(780));
        exercise_quick_tools(&mut app);
        exercise_panels(&mut app);
        exercise_finishes(&mut app);
        exercise_settings_search(&mut app);
        exercise_island(&mut app);
        app.open(What::Settings(Page::Games), None, None);
        app.refresh(topic::ALL);
        assert!(matches!(app.panel(), Some(What::Settings(Page::Games))));
        app.st.cfg.games.step_aside = true;
        app.st.cfg.alerts.codes = true;
        app.st.cfg.alerts.in_pill = true;
        app.st.volume_until = Some(until);
        app.st.completion = Some(until);
        app.st.code = Some(Code { digits: "demo".into(), from: String::new(), copied: false, until });
        app.st.toast = Some(Toast { note: notify::Note { id: 0, app: "test".into(), aumid: String::new(), title: "demo".into(), body: String::new(), at: 0, face: None, link: None }, until });
        app.after(Tick::Switcher, 90);
        app.after(Tick::Reveal, 100);
        app.after(Tick::Indicator, 50);
        app.after(Tick::Lyric, 50);
        app.st.timer = Some(Timer { total: 60, ends: until, paused: None, focus: true, todo_id: None });
        app.after(Tick::Second, 5);
        app.after(Tick::Playback, 50);
        app.set_game(true);
        assert!(!app.waiting(Tick::Lyric) && !app.waiting(Tick::Indicator) && app.listening.is_none());
        assert!(app.game && app.quiet() && app.panel().is_none());
        assert!(!app.waiting(Tick::Playback));
        assert_eq!(app.timers.iter().find(|x| x.0 == Tick::Second).map(|x| x.1), Some(until));
        assert!(app.st.completion.is_none() && app.completion_watch.is_none());
        assert!(app.st.volume_until.is_none() && app.st.toast.is_none() && app.st.code.is_none());
        assert!(!app.waiting(Tick::Reveal) && !app.waiting(Tick::Switcher));
        for key in [keys::Key::Win, keys::Key::Quick, keys::Key::Switch(false), keys::Key::SwitchDone] {
            app.key(key);
        }
        app.open(What::Settings(Page::Desktop), None, None);
        app.open_menu(What::Menu(Menu::Bar), app.st.main, 0.0, 0.0);
        app.tick(Tick::Reveal);
        app.tick(Tick::Switcher);
        app.say("demo", "test");
        app.volume_shown();
        app.st.timer = Some(Timer { total: 1, ends: Instant::now(), paused: None, focus: true, todo_id: None });
        app.tick(Tick::Second);
        assert!(app.unsaved.timer && app.save());
        app.restore_timer();
        app.settle();
        assert!(app.panel().is_none() && app.shown.menu.is_none() && app.shown.tip.is_none());
        assert!(app.st.timer.is_none() && app.st.toast.is_none() && app.st.volume_until.is_none());
        assert!(app.screens.iter().all(|s| s.is_suspended()));
        assert!(!keys::WIN.load(Relaxed) && !keys::VOLUME.load(Relaxed) && !keys::ALT_TAB.load(Relaxed));
        app.st.background_game = true;
        app.set_game(false);
        app.settle();
        app.say("background", "test");
        app.volume_shown();
        assert!(!app.game && app.quiet() && app.st.toast.is_none() && app.st.volume_until.is_none());
        assert!(app.screens.iter().all(|s| !s.is_suspended()));
        app.st.background_game = false;
        app.st.cfg.alerts.do_not_disturb = true;
        app.say("quiet", "test");
        assert!(app.st.toast.is_none());
        app.st.cfg.alerts.do_not_disturb = false;
        assert!(!app.quiet() && app.panel().is_none() && app.st.toast.is_none());
        app.event(Ev::Call(Call::Quit));
        assert!(app.quit);
        app.leave()?;
        assert!(!home.join("taskbar.txt").exists());
        Ok(())
    }

    fn exercise_devices(app: &mut App) {
        use os::{audio, net};
        use std::sync::mpsc::channel;
        // Capture every request from this hidden window. Never adjust a physical device.
        assert!(app.run.hands_off);
        let (audio_tx, rx) = channel();
        let (net_tx, nrx) = channel();
        let old_audio = std::mem::replace(&mut app.to.audio, audio_tx);
        let old_net = std::mem::replace(&mut app.to.net, net_tx);
        let demo = crate::render::demo(false, None, None);
        let saved_sound = std::mem::replace(&mut app.st.sound, demo.sound);
        let saved_net = std::mem::replace(&mut app.st.net, demo.net);
        app.st.sound.muted = true;
        app.open(What::Quick(Quick::Main), None, None);
        click(app, |a| matches!(a, Act::Open(What::Quick(Quick::Sound))));
        assert_eq!(app.panel(), Some(&What::Quick(Quick::Sound)));
        assert!(!rx.try_iter().any(|cmd| matches!(cmd, audio::Cmd::ToggleMute | audio::Cmd::Volume(_))));
        click(app, |a| matches!(a, Act::ActiveAudio));
        assert!(app.st.active_audio);
        click(app, |a| matches!(a, Act::Slide(Slide::Volume)));
        assert!((app.st.sound.volume - 0.5).abs() < 0.02 && !app.st.sound.muted);
        let cmds: Vec<_> = rx.try_iter().collect();
        assert!(cmds.iter().any(|c| matches!(c,audio::Cmd::Volume(v) if (v-0.5).abs()<0.02)));
        assert!(!cmds.iter().any(|c| matches!(c, audio::Cmd::ToggleMute)));
        let exe = app.st.sound.sessions[1].exe.clone();
        app.slide_to(&Slide::App(exe.clone()), 0.31);
        assert!(!app.st.sound.sessions[1].muted && app.st.sound.sessions[1].volume == 0.31);
        assert!(rx.try_iter().any(|c| matches!(c,audio::Cmd::Session(id,v) if id==exe && v==0.31)));
        app.open(What::Quick(Quick::Wifi), None, None);
        assert!(!app.st.active_audio);
        app.act(Act::Disconnect("stale".into()), app.keyboard());
        assert!(!nrx.try_iter().any(|cmd| matches!(cmd, net::Cmd::Disconnect(_))));
        click(app, |a| matches!(a, Act::Disconnect(_)));
        assert!(nrx.try_iter().any(|cmd| matches!(cmd,net::Cmd::Disconnect(id) if id=="Lighthouse")));
        app.act(Act::Connect("Library".into(), true), app.keyboard());
        assert_eq!(app.st.field, Some(Field::WifiPassword));
        app.st.drafts.insert(Field::WifiPassword, TextBox::new("fixture"));
        let mut offline = app.st.net.clone();
        offline.networks.clear();
        app.message(Msg::Net(offline));
        assert!(app.st.field.is_none() && app.st.wifi_ask.is_none() && !app.st.drafts.contains_key(&Field::WifiPassword));
        assert!(!nrx.try_iter().any(|cmd| matches!(cmd, net::Cmd::Connect(..))));
        app.close(false);
        app.settle();
        app.st.sound = saved_sound;
        app.st.net = saved_net;
        app.to.audio = old_audio;
        app.to.net = old_net;
    }

    fn exercise_status_controls(app: &mut App) {
        use crate::{
            indicator::{Action, Snapshot},
            ui::Role,
            win::Button,
        };
        let click = |app: &mut App, slot: Slot, label: &str| {
            let screen = &app.screens[0];
            let page = screen.surface(slot).unwrap();
            let r = page.page.out.spots.iter().find(|s| s.label == label).unwrap().r;
            let (x, y) = (screen.m.x + ((page.rect.x + r.cx()) * screen.scale).round() as i32, screen.m.y + ((page.rect.y + r.cy()) * screen.scale).round() as i32);
            let h = screen.input;
            app.input(Ev::Press(h, Button::Left, x, y));
            app.input(Ev::Release(h, Button::Left, x, y));
            app.settle();
        };
        let old = app.st.weather.take();
        app.st.weather = crate::render::demo(false, None, None).weather;
        for (name, panel) in [(smooth_core::i18n::tr("Weather"), What::Weather), ("日历与日程", What::Calendar), ("控制中心", What::Quick(Quick::Main))] {
            app.refresh(topic::ALL);
            click(app, Slot::Bar(Island::Status), name);
            assert_eq!(app.panel(), Some(&panel));
            app.close(false);
            app.settle();
        }
        app.st.weather = old;
        app.st.cfg.bar.input_indicator = true;
        app.st.indicator = Snapshot::demo();
        for (current, mode, next) in [(0, "中", 1), (1, "英", 2), (2, "EN", 0)] {
            let choices = app.st.indicator.choices.clone();
            app.st.indicator.active = Some(choices[current].id);
            app.st.indicator.mode = mode;
            app.refresh(topic::ALL);
            click(app, Slot::Bar(Island::Status), "切换输入法");
            assert_eq!(app.shown.menu.as_ref().map(|m| &m.what), Some(&What::Menu(Menu::Input)));
            let spots = &app.screens[0].surface(Slot::Menu).unwrap().page.out.spots;
            for (i, choice) in choices.iter().enumerate() {
                let row = spots.iter().find(|s| s.label == choice.name).unwrap();
                assert_eq!(row.role, Role::Radio(current == i));
                assert!(matches!(row.act, Act::Input(Action::Select(id)) if id == choice.id));
            }
            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::Input(Action::Toggle))), mode != "EN");
            click(app, Slot::Menu, &choices[next].name);
            assert!(app.shown.menu.is_none());
        }
    }

    fn click(app: &mut App, target: fn(&Act) -> bool) {
        click_where(app, |spot| target(&spot.act));
    }

    fn click_where(app: &mut App, target: impl Fn(&crate::ui::Spot) -> bool) {
        press_where(app, crate::win::Button::Left, target);
    }
    fn press_where(app: &mut App, button: crate::win::Button, target: impl Fn(&crate::ui::Spot) -> bool) {
        app.settle();
        let s = &app.screens[0];
        let (slot, page) = [Slot::Menu, Slot::Pop, Slot::Sheet, Slot::Bar(Island::Workspace), Slot::Bar(Island::Pill), Slot::Bar(Island::Apps), Slot::Bar(Island::Status)]
            .into_iter()
            .find_map(|slot| s.surface(slot).filter(|p| Some(&p.what) == app.shown.menu.as_ref().map(|m| &m.what).or_else(|| app.panel())).map(|p| (slot, &p.page)))
            .unwrap();
        let (place, r) = page
            .order()
            .into_iter()
            .find_map(|place| {
                let (spot, rect) = s.spot(slot, place)?;
                target(spot).then_some((place, rect))
            })
            .expect("panel control missing");
        assert_eq!(s.hit(&app.st, r.cx(), r.cy()), Some((slot, Some(place))));
        let (x, y) = (s.m.x + (r.cx() * s.scale).round() as i32, s.m.y + (r.cy() * s.scale).round() as i32);
        let hwnd = s.input;
        app.input(Ev::Press(hwnd, button, x, y));
        app.input(Ev::Release(hwnd, button, x, y));
    }
    fn exercise_island(app: &mut App) {
        use crate::win::Button;
        app.close(false);
        app.open(What::Settings(Page::Desktop), None, None);
        app.settle();
        let nav = &app.screens[0].surface(Slot::Sheet).unwrap().page.out.spots;
        assert!(nav.iter().any(|s| matches!(&s.act,Act::Url(url) if url=="ms-settings:")));
        assert!(nav.iter().any(|s| s.label == "应用设置"));
        assert!(!nav.iter().any(|s| matches!(s.label.as_str(), "系统设置" | "接管系统设置入口")));
        click_where(app, |s| s.label == "灵动岛");
        app.close(false);
        app.covered.clear();
        app.refresh(topic::ALL);
        let s = &app.screens[0];
        let r = s.surface(Slot::Orbit).expect("island off").rect;
        let (h, x, y) = (s.input, s.m.x + (r.cx() * s.scale).round() as i32, s.m.y + (r.cy() * s.scale).round() as i32);
        app.input(Ev::Press(h, Button::Left, x, y));
        app.input(Ev::Release(h, Button::Left, x, y));
        app.settle();
        assert!(app.st.orbit_open);
        app.point(0, None);
        assert!(app.waiting(Tick::Orbit));
        app.point(0, Some((r.cx(), r.cy())));
        assert!(!app.waiting(Tick::Orbit));
        app.point(0, None);
        app.tick(Tick::Orbit);
        app.settle();
        assert!(!app.st.orbit_open);
        app.set(|c| c.general.orbit = false);
        app.settle();
        assert!(app.screens[0].surface(Slot::Orbit).is_none());
    }
    fn exercise_panels(app: &mut App) {
        use smooth_core::stash::{Sort, StashKind};
        use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_RETURN, VK_UP};
        assert!(app.run.hands_off && app.st.todos.is_empty());
        app.open(What::Start, None, None);
        {
            use smooth_core::config::AppCategory;
            let original = std::mem::take(&mut app.st.apps);
            let bar = app.st.cfg.bar.clone();
            let search = app.st.cfg.search.clone();
            app.st.cfg.search.all_apps = true;
            app.st.cfg.search.alphabetic = false;
            app.st.cfg.bar.start_pins = Some(vec![]);
            app.st.apps = ["Bandizip", "7-Zip", "聊天"].map(|n| os::apps::App { name: n.into(), id: n.into(), ..Default::default() }).to_vec();
            crate::views::start::regroup(&mut app.st);
            app.dirty |= topic::ALL;
            click(app, |a| matches!(a, Act::StartFolder(Some(AppCategory::Files))));
            app.settle();
            assert_eq!(app.st.folder, Some(AppCategory::Files));
            app.typed('B');
            app.settle();
            assert!(app.st.searching());
            app.input(Ev::Key(VK_ESCAPE.0));
            app.settle();
            assert!(!app.st.searching() && app.st.folder == Some(AppCategory::Files));
            app.input(Ev::Key(VK_ESCAPE.0));
            app.settle();
            assert!(app.st.folder.is_none() && app.panel() == Some(&What::Start));
            click(app, |a| matches!(a, Act::StartList(true)));
            app.settle();
            assert!(app.st.cfg.search.alphabetic);
            click(app, |a| matches!(a, Act::StartList(false)));
            click(app, |a| matches!(a, Act::StartFolder(Some(AppCategory::Files))));
            click(app, |a| matches!(a, Act::StartFolder(None)));
            click(app, |a| matches!(a, Act::StartFolder(Some(AppCategory::Files))));
            press_where(app, crate::win::Button::Right, |s| matches!(&s.act,Act::Launch(id) if id=="7-Zip"));
            click(app, |a| matches!(a,Act::Open(What::Menu(Menu::Categorize(id))) if id=="7-Zip"));
            click(app, |a| matches!(a, Act::Categorize(_, Some(AppCategory::Chat))));
            app.settle();
            assert!(app.st.folders.iter().any(|(k, v)| *k == AppCategory::Chat && v == &[1]));
            click(app, |a| matches!(a, Act::StartFolder(None)));
            click(app, |a| matches!(a, Act::StartFolder(Some(AppCategory::Chat))));
            press_where(app, crate::win::Button::Right, |s| matches!(&s.act,Act::Launch(id) if id=="7-Zip"));
            click(app, |a| matches!(a, Act::Open(What::Menu(Menu::Categorize(_)))));
            click(app, |a| matches!(a, Act::Categorize(_, None)));
            app.settle();
            assert!(app.st.folder.is_none());
            assert_eq!(app.st.folders.iter().find(|(k, _)| *k == AppCategory::Files).unwrap().1.len(), 2);
            app.st.apps = original;
            app.st.cfg.search = search;
            app.st.cfg.bar = bar;
            crate::views::start::regroup(&mut app.st);
            app.dirty |= topic::ALL;
        }
        click(app, |a| matches!(a, Act::Commands));
        assert_eq!(app.st.result_count(), 14);
        app.input(Ev::Key(VK_UP.0));
        assert_eq!(app.st.selected, 13);
        app.input(Ev::Key(VK_ESCAPE.0));
        assert!(!app.st.searching());
        for c in "＞rl".chars() {
            app.typed(c);
        }
        assert!(app.st.commands() && !app.waiting(Tick::Files));
        app.message(Msg::Files("＞rl".into(), vec![os::files::Hit { name: "stale".into(), path: "old".into(), folder: false }]));
        assert_eq!(app.st.results.len(), 1);
        app.input(Ev::Key(VK_RETURN.0));
        assert_eq!(app.panel(), Some(&What::Calendar));
        let old = std::mem::take(&mut app.st.stash);
        app.st.stash.push(StashKind::Text("https://example.org/demo".into()), 1, None);
        app.st.stash.push(StashKind::Text("  Write\n  notes  ".into()), 2, None);
        app.st.stash.items[0].pinned = true;
        app.open(What::Clips, None, None);
        assert!(app.st.can_clear_clips());
        click(app, |a| matches!(a, Act::Sort(Sort::Links)));
        assert_eq!(app.st.clips.len(), 1);
        assert!(!app.st.can_clear_clips());
        app.act(Act::StashClear, app.keyboard());
        assert!(app.shown.menu.is_none() && app.st.stash.items.len() == 2);
        click(app, |a| matches!(a, Act::Sort(Sort::Kept)));
        let id = app.st.clips[0];
        assert!(app.st.stash.get(id).unwrap().pinned);
        click(app, |a| matches!(a, Act::StashTodo(_)));
        assert_eq!(app.panel(), Some(&What::Todos));
        assert_eq!(app.st.draft(Field::Todo), "Write notes");
        assert!(app.st.todos.is_empty() && app.st.todo_source(id).is_none());
        click(app, |a| matches!(a, Act::Submit(Field::Todo)));
        assert_eq!(app.st.todos.len(), 1);
        app.act(Act::TodoDelete(0), app.keyboard());
        app.cancel(Tick::ForgetTodo);
        app.tick(Tick::ForgetTodo);
        app.st.stash = old;
        app.close(false);
    }
    fn exercise_quick_tools(app: &mut App) {
        use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN};
        assert!(app.run.hands_off);
        app.open(What::Start, None, None);
        click(app, |a| matches!(a, Act::QuickTools(Some(""))));
        assert!(app.st.quick_tools && !app.waiting(Tick::Files));
        app.input(Ev::Key(VK_DOWN.0));
        app.input(Ev::Key(VK_RETURN.0));
        assert_eq!(app.st.results[0].title, "12.5 MB/s");
        assert_eq!(app.st.drafts[&Field::Search].selected(), "100");
        app.typed('8');
        assert_eq!(app.st.draft(Field::Search), "8 Mbps → MB/s");
        assert_eq!(app.st.results[0].title, "1 MB/s");
        click(app, |a| matches!(a, Act::QuickTools(Some("1 GiB → GB"))));
        assert_eq!(app.st.results[0].title, "1.073741824 GB");
        app.input(Ev::Key(VK_ESCAPE.0));
        assert_eq!(app.st.results.len(), 6);
        for c in "2028-02-28+1天".chars() {
            app.typed(c);
        }
        assert!(!app.waiting(Tick::Files));
        app.message(Msg::Files("2028-02-28+1天".into(), vec![os::files::Hit { name: "old".into(), path: "old".into(), folder: false }]));
        assert_eq!(app.st.results.len(), 1);
        click(app, |a| matches!(a, Act::Day(_)));
        assert_eq!(app.panel(), Some(&What::Calendar));
        assert_eq!(app.st.day.key(), "2028-02-29");
        app.open(What::Start, None, None);
        assert!(!app.st.quick_tools);
        for c in "=#F80".chars() {
            app.typed(c);
        }
        assert_eq!(app.st.results.len(), 3);
        click(app, |a| matches!(a, Act::Result(1)));
        assert!(app.panel().is_none());
    }
    fn exercise_task_focus(app: &mut App) {
        let before = app.st.cfg.alerts.do_not_disturb;
        app.st.cfg.alerts.do_not_disturb = true;
        app.st.drafts.insert(Field::Todo, TextBox::new("午餐 13:00"));
        app.submit(Field::Todo);
        app.open(What::Todos, None, None);
        click(app, |a| matches!(a, Act::PendingOnly(true)));
        assert!(app.st.pending_only);
        click(app, |a| matches!(a, Act::TodoFocus(1)));
        assert_eq!(app.panel(), Some(&What::Focus));
        assert_eq!(app.st.focus_index(), Some(1));
        click(app, |a| matches!(a, Act::TimerPause));
        let left = app.st.timer.as_ref().unwrap().left().as_millis();
        click(app, |a| matches!(a, Act::TimerExtend));
        app.act(Act::TodoFocus(0), app.keyboard());
        assert_eq!(app.st.focus_index(), Some(1));
        assert!(app.save());
        assert!(!std::fs::read_to_string(file("timer.json")).unwrap().contains("午餐"));
        app.st.timer = None;
        app.st.todos = store::load(&file("todos.json")).unwrap();
        app.restore_timer();
        assert_eq!(app.st.timer.as_ref().unwrap().paused.unwrap().as_millis(), left + 300_000);
        assert_eq!(app.st.focus_index(), Some(1));
        app.open(What::Todos, None, None);
        app.st.drafts.insert(Field::Todo, TextBox::new("unsent"));
        click(app, |a| matches!(a, Act::EditTodo(1)));
        assert_eq!(app.st.drafts[&Field::RenameTodo].selected(), "午餐 13:00");
        app.typed('X');
        app.input(Ev::Key(windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE.0));
        assert_eq!(app.st.todos[1].text, "午餐 13:00");
        assert_eq!(app.panel(), Some(&What::Todos));
        click(app, |a| matches!(a, Act::EditTodo(1)));
        app.typed(' ');
        app.submit(Field::RenameTodo);
        assert_eq!(app.st.editing_todo, Some(1));
        app.typed('Y');
        click(app, |a| matches!(a, Act::TodoDelete(0)));
        assert_eq!(app.st.editing_todo, Some(0));
        click(app, |a| matches!(a, Act::Submit(Field::RenameTodo)));
        assert_eq!(app.st.todos[0].text, "Y");
        assert_eq!(app.st.draft(Field::Todo), "unsent");
        app.st.drafts.remove(&Field::Todo);
        assert_eq!(app.st.focus_index(), Some(0));
        assert!(app.waiting(Tick::ForgetTodo));
        click(app, |a| matches!(a, Act::TodoUndo));
        app.act(Act::TodoUndo, app.keyboard());
        assert_eq!(app.st.focus_index(), Some(1));
        assert_eq!(app.st.todos.len(), 2);
        assert!(!app.waiting(Tick::ForgetTodo));
        app.act(Act::TodoDelete(0), app.keyboard());
        app.cancel(Tick::ForgetTodo);
        app.tick(Tick::ForgetTodo);
        app.act(Act::TodoUndo, app.keyboard());
        assert_eq!(app.st.todos.len(), 1);
        assert_eq!(app.st.focus_index(), Some(0));
        click(app, |a| matches!(a, Act::Open(What::Focus)));
        click(app, |a| matches!(a, Act::TimerPause));
        let old = app.st.todos[0].id.clone().unwrap();
        app.st.timer.as_mut().unwrap().ends = Instant::now();
        app.tick(Tick::Second);
        assert!(app.st.timer.is_none() && app.st.finished_focus.is_some() && !app.st.todos[0].done);
        click(app, |a| matches!(a, Act::TodoFocus(0)));
        app.act(Act::TodoFinish(old), app.keyboard());
        assert!(!app.st.todos[0].done && app.st.finished_focus.is_none());
        app.st.timer.as_mut().unwrap().ends = Instant::now();
        app.tick(Tick::Second);
        click(app, |a| matches!(a, Act::TodoFinish(_)));
        assert!(app.st.todos[0].done && app.st.focus_index().is_none());
        click(app, |a| matches!(a, Act::Timer(300)));
        assert!(app.st.finished_focus.is_none() && app.st.timer.as_ref().is_some_and(|t| !t.focus && t.total == 300 && t.todo_id.is_none()));
        app.act(Act::TimerStop, app.keyboard());
        app.act(Act::TodoDone(0), app.keyboard());
        app.act(Act::TodoFocus(0), app.keyboard());
        app.act(Act::TodoDelete(0), app.keyboard());
        assert!(app.st.timer.as_ref().unwrap().todo_id.is_none());
        app.act(Act::TimerStop, app.keyboard());
        app.st.cfg.alerts.do_not_disturb = before;
        app.close(false);
    }

    fn exercise_finishes(app: &mut App) {
        use smooth_core::config::Finish;
        assert!(app.run.hands_off && app.run.trial);
        let old = app.st.cfg.look.clone();
        app.open(What::Settings(Page::Look), None, None);
        app.refresh(topic::ALL);
        for (name, style) in [("Sunset", Finish::Sunset), ("Pine", Finish::Pine), ("Classic", Finish::Classic), ("Aurora", Finish::Aurora)] {
            click_where(app, |s| s.label == smooth_core::i18n::tr(name) && s.detail == smooth_core::i18n::tr("Glass style"));
            assert_eq!(app.st.cfg.look.finish, style);
            app.cancel(Tick::Restyle);
            app.tick(Tick::Restyle);
            app.motion.reduced = true;
            app.refresh(topic::ALL);
            assert_eq!(app.panel(), Some(&What::Settings(Page::Look)));
        }
        assert_eq!(old, app.st.cfg.look);
    }

    fn exercise_settings_search(app: &mut App) {
        use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP};
        app.open(What::Settings(Page::Desktop), None, None);
        app.refresh(topic::ALL);
        let field = Field::SettingsSearch;
        app.set_field(Some(field));
        app.st.drafts.insert(field, TextBox::new("底栏"));
        app.edited(field);
        app.refresh(topic::EDIT);
        let n = app.settings_results().len();
        assert!(n > 2);
        app.input(Ev::Key(VK_UP.0));
        app.refresh(topic::EDIT);
        assert_eq!(app.st.settings_selected, n - 1);
        let Act::FindSetting(page, y, _) = app.settings_results()[n - 1].action(n - 1) else { unreachable!() };
        app.input(Ev::Key(VK_RETURN.0));
        app.refresh(topic::ALL);
        assert_eq!(app.panel(), Some(&What::Settings(page)));
        assert_eq!(app.st.setting_target, Some(y));
        app.input(Ev::Key(VK_ESCAPE.0));
        app.refresh(topic::ALL);
        assert_eq!(app.panel(), Some(&What::Settings(Page::Desktop)));
        assert_eq!(app.st.draft(field), "底栏");
        assert_eq!(app.st.settings_selected, n - 1);
        app.input(Ev::Key(VK_DOWN.0));
        assert_eq!(app.st.settings_selected, 0);
        app.input(Ev::Key(VK_ESCAPE.0));
        assert!(app.st.draft(field).is_empty() && app.st.search_return.is_none());
        app.close(false);
    }
    fn exercise_qq_tray(app: &mut App) {
        let mut a = tray::Icon::default();
        a.hwnd = 101;
        a.uid = 3;
        a.pin_key = "app:qq:3".into();
        let image = |bgra: [u8; 4]| os::image::Pixels { w: 16, h: 16, bgra: bgra.repeat(256) }.into();
        a.image = Some(image([40, 40, 40, 255]));
        let mut b = a.clone();
        b.hwnd = 102;
        b.image = Some(image([12, 30, 210, 255]));
        let bar = app.st.cfg.bar.clone();
        app.st.cfg.bar.toggle_tray_pin(&a.pin_key);
        app.tray(tray::Event::Icons(vec![a.clone(), b.clone()]));
        app.refresh(topic::ALL);
        let out = &app.screens[0].surface(Slot::Bar(Island::Tray)).unwrap().page.out;
        assert_eq!(out.spots.len(), 2);
        assert_eq!(out.sprites.len(), 2);
        assert_ne!(out.sprites[0].key, out.sprites[1].key);
        for (n, s) in out.spots.iter().enumerate() {
            assert!(matches!(s.act, Act::Tray(i) if i == n));
            assert!(matches!(s.alt, Act::TrayMenu(i) if i == n));
        }
        let old = app.st.icon("tray:0").unwrap();
        let other = app.st.icon("tray:1").unwrap();
        app.tray_click = Some((0, Instant::now()));
        a.image = Some(image([150, 220, 30, 255]));
        app.tray(tray::Event::Icons(vec![a, b.clone()]));
        assert!(app.tray_click.is_some());
        app.refresh(topic::TRAY);
        assert_ne!(old.bgra, app.st.icon("tray:0").unwrap().bgra);
        assert!(std::rc::Rc::ptr_eq(&other, &app.st.icon("tray:1").unwrap()));
        app.tray(tray::Event::Icons(vec![b]));
        assert!(app.tray_click.is_none());
        assert_eq!(app.st.icon("tray:0").unwrap().bgra, other.bgra);
        assert!(app.st.icon("tray:1").is_none());
        app.tray(tray::Event::Icons(vec![]));
        app.st.cfg.bar = bar;
        app.refresh(topic::ALL);
    }
    fn exercise_seek(app: &mut App) {
        use crate::input::Grab;
        let mut sample = crate::render::demo(false, None, None).track.unwrap();
        sample.duration = 100.;
        sample.position = 10.;
        sample.playing = false;
        app.message(Msg::Track(Some(sample.clone())));
        app.grab = Grab::Slide(Slide::Seek, rect(0., 0., 100., 12.));
        app.slide_to(&Slide::Seek, 0.75);
        app.message(Msg::Track(Some(sample.clone())));
        assert_eq!(app.st.track.as_ref().unwrap().now(), 75., "a player event must not move the dragged thumb");
        sample.item += 1;
        app.message(Msg::Track(Some(sample.clone())));
        assert!(matches!(app.grab, Grab::None), "identically named items in another session must not inherit a drag");
        app.grab = Grab::Slide(Slide::Seek, rect(0., 0., 100., 12.));
        app.slide_to(&Slide::Seek, 0.75);
        sample.title = "new item".into();
        app.message(Msg::Track(Some(sample)));
        assert!(matches!(app.grab, Grab::None), "changing songs must cancel the old drag");
        assert_eq!(app.st.track.as_ref().unwrap().now(), 10.);
        app.message(Msg::Track(None));
    }
    fn exercise_drag(app: &mut App) {
        use crate::win::Button;
        app.close(false);
        let mut tray = tray::Icon::default();
        tray.pin_key = "app:example".into();
        tray.tip = "Example".into();
        tray.image = Some(os::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        app.st.cfg.bar.toggle_tray_pin(&tray.pin_key);
        app.st.tray = vec![tray];
        app.st.cfg.bar.order = vec![Island::Pill, Island::Apps, Island::Tray, Island::Status];
        let s = &app.screens[0];
        let (h, sx, sy, k) = (s.input, s.m.x, s.m.y, s.scale);
        let coord = |x: f32, y: f32| (sx + (x * k).round() as i32, sy + (y * k).round() as i32);
        app.refresh(topic::ALL);
        for i in [Island::Pill, Island::Apps, Island::Tray, Island::Status] {
            let s = &app.screens[0];
            let r = s.island(i).unwrap();
            let x = if i == Island::Apps {
                let apps = s.surface(Slot::Bar(i)).unwrap();
                r.x + apps.page.out.spots.iter().find(|s| matches!(s.act, Act::Toggle(What::Start))).expect("Start drag handle").r.cx()
            } else {
                r.cx()
            };
            let (px, py) = coord(x, r.cy());
            let (tx, ty) = coord(s.ctx.w - 12., r.cy());
            let (hx, hy) = s.desktop_point(px, py);
            assert_eq!(s.hit(&app.st, hx, hy).map(|hit| hit.0), Some(Slot::Bar(i)), "{i:?} hit test in {:?}", s.side);
            let before = app.st.cfg.bar.order.clone();
            app.input(Ev::Press(h, Button::Left, px, py));
            app.input(Ev::Move(h, tx, ty));
            assert_eq!(app.shown.held.map(|x| x.0), Some(i), "{i:?} should drag");
            app.settle();
            app.input(Ev::Release(h, Button::Left, tx, ty));
            app.settle();
            assert_ne!(app.st.cfg.bar.order, before);
            assert_eq!(app.st.cfg.bar.order.last(), Some(&i));
            assert!(app.shown.held.is_none() && app.panel().is_none());
        }
        app.open(What::Settings(Page::Desktop), None, None);
        app.refresh(topic::ALL);
        let old = app.screens[0].surface(Slot::Sheet).unwrap().rect;
        let (x, y) = coord(old.cx(), old.y + 35.);
        let (x1, y1) = coord(old.cx() + 90., old.y + 80.);
        app.input(Ev::Press(h, Button::Left, x, y));
        app.input(Ev::Move(h, x1, y1));
        app.settle();
        app.input(Ev::Release(h, Button::Left, x1, y1));
        app.settle();
        let new = app.screens[0].surface(Slot::Sheet).unwrap().rect;
        assert!(app.st.cfg.panel_at.is_some() && new != old && app.shown.sheet_drag.is_none());
        app.close(false);
        app.save();
        let saved = Config::load(&file("config.toml")).unwrap();
        assert_eq!(app.st.cfg.panel_at, saved.panel_at);
        assert_eq!(app.st.cfg.bar.order, saved.bar.order);
    }
    #[test]
    fn stale_levels_after_pause_are_ignored() {
        let live = [0.7, 0.5, 0.9, 0.4, 0.6];
        assert_eq!(active_levels(true, true, live), Some(live));
        assert_eq!(active_levels(false, false, live), None);
        assert_eq!(active_levels(true, false, live), None);
        assert_eq!(active_levels(false, true, live), None);
    }
    fn bat(percent: u8, charging: bool, plugged: bool, saver: bool, minutes: Option<u32>) -> power::Battery {
        power::Battery { percent, charging, plugged, saver, minutes }
    }

    #[test]
    fn power_source_changed_tracks_ac_saver_and_presence() {
        let dc = Some(bat(80, false, false, false, Some(240)));
        let ac = Some(bat(80, false, true, false, Some(240)));
        assert!(power_source_changed(dc, ac));
        assert!(power_source_changed(ac, dc));

        let dc_saver = Some(bat(80, false, false, true, Some(240)));
        assert!(power_source_changed(dc, dc_saver));
        assert!(power_source_changed(dc_saver, dc));

        assert!(power_source_changed(None, dc));
        assert!(power_source_changed(dc, None));
    }

    #[test]
    fn power_source_changed_ignores_level_charging_or_none() {
        let base = Some(bat(80, false, false, false, Some(240)));
        assert!(!power_source_changed(base, Some(bat(79, false, false, false, Some(240)))));
        assert!(!power_source_changed(base, Some(bat(80, false, false, false, Some(230)))));
        assert!(!power_source_changed(base, Some(bat(80, true, false, false, Some(240)))));
        assert!(!power_source_changed(base, Some(bat(81, true, false, false, None))));
        assert!(!power_source_changed(None, None));
    }
}
