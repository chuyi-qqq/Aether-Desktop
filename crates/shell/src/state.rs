// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{AppCategory, AppsOn, Config, Island};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    CodexDone,
    Orbit(bool),
    Home,
    Calendar,
    Player,
    Focus,
    Todos,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    Categorize(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    Control(Control),
    Confirm(Confirm),
    Power,
    /// The languages to choose from.
    Language,
    Input,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Confirm {
    RestoreLayout,
    Power(Session),
    EndTask(String),
    TrayProcess(u32, String),
    Clipboard,
    Notes,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Quick(Quick),
    Device(os::net::Bluetooth),
    Network,
    Output(String),
    Mixer,
    Display,
    Accessibility,
    Date,
    Microphone,
    Camera,
    Notifications,
    Focus,
    Theme,
    Performance,
    Media,
    Module(Page),
    Desktop,
    Start,
    Clipboard,
    Clock,
    Note(u32),
    Todo(usize),
    Wallpaper(Option<String>),
    Feeds(bool),
    TimeUsed,
    Window(isize),
}

impl Control {
    pub fn menu(self) -> Act {
        Act::Open(What::Menu(Menu::Control(self)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Files,
    Tasks,
    Performance,
    Connections,
    GameList,
    Desktop,
    Games,
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 18] = [
        Page::Files,
        Page::Tasks,
        Page::Performance,
        Page::Connections,
        Page::GameList,
        Page::Desktop,
        Page::Games,
        Page::General,
        Page::Look,
        Page::Bar,
        Page::Home,
        Page::Search,
        Page::Alerts,
        Page::Keys,
        Page::Ai,
        Page::Feeds,
        Page::Privacy,
        Page::About,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    SettingsSearch,
    Search,
    Todo,
    RenameTodo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    Name,
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    IconSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    JumpStart(f32),
    StartList(bool),
    StartFolder(Option<AppCategory>),
    StartMorePins,
    Categorize(String, Option<AppCategory>),
    FindSetting(Page, f32, usize),
    BackToSearch,
    ClearSettingsSearch,
    ViewCodex,
    Orbit(bool),
    OrbitTools(bool),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    Minimize(isize, u32),
    ShellFile(String),
    Lyrics(crate::lyrics::Command),
    Input(crate::indicator::Action),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerExtend,
    TodoFocus(usize),
    TodoFinish(String),
    PendingOnly(bool),
    TimerStop,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashTodo(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    EditTodo(usize),
    CancelEdit,
    TodoDone(usize),
    TodoDelete(usize),
    TodoUndo,
    NoteOpen(u32),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Commands,
    QuickTools(Option<&'static str>),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    RefreshBluetooth,
    DeviceOptions(windows::core::GUID),
    Connect(String, bool),
    Disconnect(String),
    Output(String),
    Mixer,
    ActiveAudio,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    Manager(crate::manager::Kind),
    Performance(usize),
    InspectManagers,
    RefreshQuota,
    ColorPicker,
    Quit,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    Swatch(Color),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
    pub todo_id: Option<String>,
}
impl Timer {
    pub fn can_extend(&self) -> bool {
        self.total <= smooth_core::date::DAY - 300 && !self.left().is_zero()
    }
    pub fn extend_five(&mut self) -> bool {
        if !self.can_extend() {
            return false;
        }
        let extra = Duration::from_secs(300);
        self.total += 300;
        if let Some(left) = &mut self.paused {
            *left += extra;
        } else {
            self.ends += extra;
        }
        true
    }
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub background_game: bool,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub lyrics: crate::lyrics::Lyrics,
    pub indicator: crate::indicator::Snapshot,
    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub active_audio: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub performance: VecDeque<crate::manager::Reading>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    pub orbit_tools: bool,
    pub orbit_open: bool,
    pub completion: Option<Instant>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub editing_todo: Option<usize>,
    pub deleted_todo: Option<(usize, Todo)>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub quota: crate::quota::Monitor,
    pub github: Vec<(Date, u8, u32)>,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,
    pub finished_focus: Option<Timer>,
    pub pending_only: bool,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub setting_target: Option<f32>,
    pub settings_selected: usize,
    pub search_return: Option<(Page, String, usize)>,
    pub settings_index: RefCell<Option<crate::views::settings::Catalog>>,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    pub quick_tools: bool,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub app_groups: Vec<(char, Vec<usize>)>,
    pub folders: Vec<(AppCategory, Vec<usize>)>,
    pub folder: Option<AppCategory>,
    pub more_pins: bool,
    pub library_scroll: f32,
    pub checking_managers: bool,
    pub integration: crate::association::Status,
    pub autostart: bool,
}

// Reconstruct small live tray frames once per bitmap, before Direct2D scales
// them to the monitor. Keep each colour inside its local range to avoid halos.
fn tray_pixels(p: Pixels) -> Pixels {
    let (w, h) = (p.w as usize, p.h as usize);
    if w.min(h) < 2 || w.max(h) > 32 {
        return p;
    }
    fn pass(src: &[u8], width: usize, height: usize) -> Vec<u8> {
        let mut dst = vec![0; src.len() * 3];
        for (y, row) in src.chunks_exact(width * 4).enumerate() {
            let px = row.as_chunks::<4>().0;
            for x in 0..width {
                // Transpose so the same kernel can be used vertically.
                let at = |i: usize| ((x * 3 + i) * height + y) * 4;
                dst[at(1)..at(1) + 4].copy_from_slice(&px[x]);
                for (slot, prev, next, far) in [(0, (x + 1).min(width - 1), x.saturating_sub(1), x.saturating_sub(2)), (2, x.saturating_sub(1), (x + 1).min(width - 1), (x + 2).min(width - 1))] {
                    let out = &mut dst[at(slot)..at(slot) + 4];
                    for c in 0..4 {
                        let (a, b) = (px[x][c] as i32, px[next][c] as i32);
                        let v = (22 * a + 10 * b - 3 * px[prev][c] as i32 - 2 * px[far][c] as i32 + 13) / 27;
                        out[c] = v.clamp(a.min(b), a.max(b)) as u8;
                    }
                    let alpha = out[3];
                    for channel in &mut out[..3] {
                        *channel = (*channel).min(alpha);
                    }
                }
            }
        }
        dst
    }
    let horizontal = pass(&p.bgra, w, h);
    Pixels { w: p.w * 3, h: p.h * 3, bgra: pass(&horizontal, h, w * 3) }
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: cfg.look.palette(true, accent),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            lyrics: Default::default(),
            indicator: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            background_game: false,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            active_audio: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            performance: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            orbit_tools: false,
            orbit_open: false,
            completion: None,
            code: None,
            shot: None,
            volume_until: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            editing_todo: None,
            deleted_todo: None,
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            quota: Default::default(),
            github: vec![],
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            timer: None,
            finished_focus: None,
            pending_only: false,
            tab: Tab::Stash,
            day: Date::of(now),
            month: true,
            setting_target: None,
            settings_selected: 0,
            search_return: None,
            settings_index: Default::default(),
            drafts: Default::default(),
            field: None,
            results: vec![],
            quick_tools: false,
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            app_groups: vec![],
            folders: vec![],
            folder: None,
            more_pins: false,
            library_scroll: 0.,
            checking_managers: false,
            integration: Default::default(),
            autostart: false,
        }
    }
    pub fn focus_index(&self) -> Option<usize> {
        let session = self.timer.as_ref().or(self.finished_focus.as_ref())?;
        let id = session.todo_id.as_deref().filter(|id| session.focus && !id.is_empty())?;
        let mut hits = self.todos.iter().enumerate().filter(|(_, t)| t.id.as_deref() == Some(id));
        let (i, todo) = hits.next()?;
        (!todo.done && hits.next().is_none()).then_some(i)
    }
    pub fn visible_todos(&self) -> usize {
        if self.pending_only {
            self.todos.iter().filter(|t| !t.done).count()
        } else {
            self.todos.len()
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn searching(&self) -> bool {
        self.quick_tools || !self.draft(Field::Search).trim().is_empty()
    }
    pub fn commands(&self) -> bool {
        !self.quick_tools && self.draft(Field::Search).trim_start().starts_with(['>', '＞'])
    }
    pub fn result_count(&self) -> usize {
        if self.commands() {
            self.results.len()
        } else {
            self.results.len().min(crate::views::start::ROWS)
        }
    }
    pub fn local_results(&self) -> bool {
        crate::search::local(self.quick_tools, self.draft(Field::Search), &self.results)
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// A menu can stay open while history changes. Recheck the item and draft at activation.
    pub fn todo_source(&self, id: u64) -> Option<&str> {
        if self.editing_todo.is_some() || !self.draft(Field::Todo).is_empty() {
            return None;
        }
        let smooth_core::stash::StashKind::Text(text) = &self.stash.get(id)?.kind else {
            return None;
        };
        let text = text.trim();
        (!text.is_empty() && text.chars().take(241).count() <= 240).then_some(text)
    }
    pub fn can_clear_clips(&self) -> bool {
        self.sort == Sort::All && self.draft(Field::Clips).trim().is_empty() && self.stash.items.iter().any(|i| !i.pinned)
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        if let Some(index) = key.strip_prefix("tray:") {
            let icon = self.tray.get(index.parse::<usize>().ok()?)?;
            let mut icons = self.icons.borrow_mut();
            if let Some(Some(old)) = icons.get(key) {
                return Some(old.clone());
            }
            let p = tray_pixels(os::image::trim(icon.image.as_deref()?.clone()));
            let bitmap = Bitmap::new(p.w, p.h, p.bgra);
            icons.insert(key.to_owned(), Some(bitmap.clone()));
            return Some(bitmap);
        }
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> std::borrow::Cow<'_, [Task]> {
        if !self.own_only(monitor) {
            return std::borrow::Cow::Borrowed(&self.tasks);
        }
        std::borrow::Cow::Owned(smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor)))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if self.cfg.home.media && self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if self.cfg.home.media && self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w))
    }
    /// The first event starting within the hour, own ones included.
    fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    // Count the date markers in one pass, without cloning or sorting any titles.
    pub fn agenda_dots(&self, first: Date, days: usize) -> [u8; 42] {
        let mut dots = [0u8; 42];
        let base = first.at(0);
        let limit = days.min(dots.len());
        let index = |t: i64| t.saturating_sub(base).div_euclid(86400).clamp(-1, limit as i64);
        let events = self.events.iter().map(|e| (e.start, e.end.saturating_sub(1).max(e.start)));
        for (a, b) in events.chain(self.own.iter().map(|e| (e.start, e.start))) {
            let start = index(a).max(0) as usize;
            let end = ((index(b) + 1) as usize).min(limit);
            for dot in &mut dots[start..end] {
                *dot = (*dot + 1).min(3);
            }
        }
        dots
    }
    pub fn agenda_items(&self, day: Date) -> impl Iterator<Item = (i64, i64, &str, &str, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let events = self
            .events
            .iter()
            .filter(move |e| e.start < b && (e.end > a || e.start >= a))
            .map(move |e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.as_str(), e.place.as_str(), None));
        let own = self.own.iter().enumerate().filter(move |(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.as_str(), "", Some(i)));
        events.chain(own)
    }
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, &str, &str, Option<usize>)> {
        let mut v: Vec<_> = self.agenda_items(day).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extending_a_round_preserves_pause_and_the_day_limit() {
        let until = Instant::now() + Duration::from_secs(100);
        let mut timer = Timer { total: 85_800, ends: until, paused: None, focus: true, todo_id: None };
        assert!(timer.extend_five());
        assert_eq!(timer.ends, until + Duration::from_secs(300));
        timer.paused = Some(Duration::from_millis(500));
        assert!(timer.extend_five());
        assert_eq!(timer.left(), Duration::from_millis(300_500));
        assert_eq!(timer.total, 86_400);
        assert!(!timer.extend_five());
        timer.total = 60;
        timer.paused = None;
        timer.ends = Instant::now();
        assert!(!timer.extend_five());
    }

    #[test]
    fn clipboard_drafts_require_short_plain_text_and_never_replace_input() {
        use smooth_core::stash::StashKind;
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.stash.push(StashKind::Text("字".repeat(240)), 1, None);
        st.stash.push(StashKind::Text("字".repeat(241)), 2, None);
        st.stash.push(StashKind::Code { code: "123456".into(), from: "demo".into() }, 3, None);
        st.stash.push(StashKind::Text("   ".into()), 4, None);
        assert!(st.todo_source(1).is_some());
        for id in [2, 3, 4, 999] {
            assert!(st.todo_source(id).is_none());
        }
        st.drafts.insert(Field::Todo, TextBox::new("draft"));
        assert!(st.todo_source(1).is_none());
        assert!(st.can_clear_clips());
        st.drafts.insert(Field::Clips, TextBox::new("filter"));
        assert!(!st.can_clear_clips());
        st.drafts.clear();
        for sort in Sort::ALL.into_iter().skip(1) {
            st.sort = sort;
            assert!(!st.can_clear_clips());
        }
    }

    #[test]
    fn only_a_unique_unfinished_todo_links_to_focus() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.todos = vec![Todo { id: Some("a".into()), text: "Same".into(), done: false, day: st.today() }; 2];
        st.timer = Some(Timer { total: 60, ends: Instant::now(), paused: None, focus: true, todo_id: Some("a".into()) });
        assert!(st.focus_index().is_none());
        st.todos[0].id = None;
        assert_eq!(st.focus_index(), Some(1));
        st.todos.swap(0, 1);
        assert_eq!(st.focus_index(), Some(0));
        st.todos[0].done = true;
        assert!(st.focus_index().is_none());
        assert_eq!(st.visible_todos(), 2);
        st.pending_only = true;
        assert_eq!(st.visible_todos(), 1);
        st.todos.remove(0);
        assert!(st.focus_index().is_none());
    }

    #[test]
    fn small_tray_art_preserves_samples_and_premultiplied_edges() {
        let src = Pixels { w: 3, h: 2, bgra: vec![0, 0, 0, 0, 10, 80, 160, 160, 255, 255, 255, 255, 15, 25, 35, 255, 0, 0, 0, 0, 0, 90, 0, 90] };
        let p = tray_pixels(src.clone());
        assert_eq!((p.w, p.h), (9, 6));
        for y in 0..2 {
            for x in 0..3 {
                let i = 4 * (y * 3 + x);
                let j = 4 * ((3 * y + 1) * 9 + 3 * x + 1);
                assert_eq!(src.bgra[i..i + 4], p.bgra[j..j + 4]);
            }
        }
        assert!(p.bgra.as_chunks::<4>().0.iter().all(|q| q[..3].iter().all(|&c| c <= q[3])));
        let hd = Pixels { w: 48, h: 48, bgra: vec![255; 48 * 48 * 4] };
        assert_eq!(tray_pixels(hd.clone()), hd);
    }

    #[test]
    fn tray_images_recover_without_the_file_loader() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let mut icon = os::tray::Icon::default();
        icon.image = Some(os::image::Pixels { w: 1, h: 1, bgra: vec![9, 9, 9, 255] }.into());
        st.tray.push(icon);
        st.icons.borrow_mut().insert("tray:0".into(), None);
        assert!(st.icon("tray:0").is_some());
        st.tray.clear();
        assert!(st.icon("tray:0").is_none());
        assert!(st.wanted.borrow().is_empty());
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn calendar_dots_match_sorted_rows_across_month_boundary() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 28);
        for (a, b) in [(-2, 0), (-3, 2), (0, 1), (3, 3), (4, 7), (5, 99), (41, 43), (42, 44)] {
            st.events.push(Event { title: "Event".into(), place: String::new(), start: d.add(a).at(0), end: d.add(b).at(0), all_day: a != b });
        }
        for n in 0..10 {
            st.own.push(OwnEvent { title: n.to_string(), start: d.add(5).at(600 - n) });
        }
        for len in [7, 35, 42] {
            for (i, n) in st.agenda_dots(d, len).into_iter().enumerate() {
                assert_eq!(n as usize, if i < len { st.agenda(d.add(i as i64)).len().min(3) } else { 0 });
            }
        }
        let rows = st.agenda(d.add(5));
        assert_eq!(rows.len(), 12);
        assert_eq!(rows.last().unwrap().4, Some(0));
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
