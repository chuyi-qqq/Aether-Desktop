// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(AppCategory { Games, Chat, Media, Creative, Office, Dev, Ai, Web, Files, Tools, System, Life, Other });
choice!(Edge { Bottom, Top });
choice!(DockAlign { Center, Left, Right });
choice!(Desktop { Minimal, Dawn, Focus });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(Finish { Aurora, Sunset, Pine, Classic });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Performance,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    Workspace,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Performance,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::Workspace,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub managers: Managers,
    pub panel_at: Option<[f32; 2]>,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Managers {
    #[serde(alias = "use_pulse")]
    pub use_arke: bool,
    pub use_argus: bool,
    pub task_key: bool,
    pub interval: u8,
}
impl Default for Managers {
    fn default() -> Self {
        Self { use_arke: true, use_argus: true, task_key: false, interval: 1 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub orbit: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub finish: Finish,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub desktop: Desktop,
    pub align: DockAlign,
    pub tools: bool,
    pub input_indicator: bool,
    pub tool_pins: Vec<String>,
    pub usage: bool,
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_workspace(&mut self) {
        if self.order.contains(&Island::Workspace) {
            self.order.retain(|i| *i != Island::Workspace);
        } else {
            let at = self.order.iter().position(|i| *i == Island::Apps).map_or(self.order.len(), |i| i + 1);
            self.order.insert(at, Island::Workspace);
        }
    }
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 40.0;
    pub fn dual(&self) -> bool {
        self.desktop == Desktop::Dawn
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub lyrics: bool,
    pub lyrics_two_lines: bool,
    pub lyrics_match: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    pub alphabetic: bool,
    pub categories: BTreeMap<String, AppCategory>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub timer_sound: bool,
    pub codex_done: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub all_fullscreen: bool,
    pub background_quiet: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    pub codex_official: bool,
    pub antigravity: bool,
    pub deepseek: bool,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            orbit: false,
            alt_tab: false,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: true,
            updates: false,
        }
    }
}
impl Look {
    pub fn palette(&self, dark: bool, accent: Color) -> crate::color::Palette {
        use crate::color::{rgb, Palette};
        let mut c = Palette::new(dark, accent, self.tint);
        let (top, bottom, ink) = match (self.finish, dark) {
            (Finish::Classic, _) => return c,
            (Finish::Aurora, false) => (0xf3faff, 0xe5edff, 0x142442),
            (Finish::Aurora, true) => (0x162644, 0x0b1226, 0xf2f7ff),
            (Finish::Sunset, false) => (0xfff8ef, 0xffebed, 0x382134),
            (Finish::Sunset, true) => (0x362039, 0x1d1328, 0xfff6f5),
            (Finish::Pine, false) => (0xf4fff4, 0xd9f1eb, 0x10342e),
            (Finish::Pine, true) => (0x123636, 0x081e25, 0xf1fff8),
        };
        c.text = rgb(ink);
        c.dim = c.text.alpha(if dark { 0.76 } else { 0.73 });
        c.faint = c.text.alpha(if dark { 0.54 } else { 0.53 });
        c.card = Color::WHITE.alpha(if dark { 0.085 } else { 0.61 });
        c.track = c.text.alpha(if dark { 0.15 } else { 0.095 });
        c.well = c.text.alpha(if dark { 0.079 } else { 0.055 });
        c.line = c.text.alpha(0.115);
        c.glow = c.accent.alpha(if dark { 0.17 } else { 0.11 });
        c.rim = Color::WHITE.alpha(if dark { 0.27 } else { 0.87 });
        c.tint = (rgb(top).alpha(c.tint.0.a), rgb(bottom).alpha(c.tint.1.a));
        c.solid = rgb(top).mix(rgb(bottom), 0.55);
        c
    }
}

impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            finish: Finish::Aurora,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            desktop: Desktop::Minimal,
            align: DockAlign::Center,
            tools: true,
            input_indicator: true,
            tool_pins: Vec::new(),
            usage: false,
            edge: Edge::Bottom,
            order: vec![Pill, Performance, Apps, Workspace, Status],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: true,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 36.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, lyrics: false, lyrics_two_lines: false, lyrics_match: false, timer: true, stash: true, todo: true, notifications: false, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true, alphabetic: false, categories: BTreeMap::new() }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, timer_sound: false, codex_done: false, in_pill: false, codes: false, seconds: 6, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, all_fullscreen: true, background_quiet: true, exes: vec!["Wow.exe".into(), "WowClassic.exe".into(), "WowT.exe".into(), "WowB.exe".into(), "WowClassicT.exe".into()] }
    }
}
impl Default for Ai {
    fn default() -> Self {
        Self { codex_official: false, antigravity: false, deepseek: false, number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: false, accounts: BTreeMap::new() }
    }
}
impl Ai {
    pub fn enabled(&self) -> [bool; 3] {
        [self.codex_official, self.antigravity, self.deepseek]
    }
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            managers: section(&t, "managers"),
            panel_at: section(&t, "panel_at"),
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn preset(&mut self, desktop: Desktop) {
        self.bar.desktop = desktop;
        self.bar.edge = Edge::Bottom;
        self.bar.floating_panels = true;
        self.bar.hide = if desktop == Desktop::Focus { Hide::Covered } else { Hide::Never };
        self.bar.reserve_space = true;
        self.bar.magnify = desktop != Desktop::Focus;
        self.bar.icon_size = if desktop == Desktop::Focus { 30.0 } else { 36.0 };
        self.look.theme = if desktop == Desktop::Dawn { Theme::Light } else { Theme::Dark };
        self.look.tint = match desktop {
            Desktop::Minimal => 0.62,
            Desktop::Dawn => 0.67,
            Desktop::Focus => 0.82,
        };
        self.look.style = if desktop == Desktop::Focus { MotionStyle::Calm } else { MotionStyle::Springy };
    }
    pub fn restore_layout(&mut self) {
        self.preset(self.bar.desktop);
        self.bar.order = Bar::default().order;
        self.bar.align = DockAlign::Center;
        self.panel_at = None;
        if !self.bar.tray_pins.is_empty() {
            let at = self.bar.order.iter().position(|i| *i == Island::Status).unwrap_or(self.bar.order.len());
            self.bar.order.insert(at, Island::Tray);
        }
    }
    pub fn repair(&mut self) {
        self.general.updates = false;
        if self.bar.dual() {
            self.bar.edge = Edge::Bottom;
            self.bar.floating_panels = true;
            self.bar.hide = Hide::Never;
        }
        // A language this version does not have, from a newer one or a typo, follows the system.
        let language = crate::i18n::find(&self.general.language).map_or(crate::i18n::AUTO, |l| l.code);
        if self.general.language != language {
            self.general.language = language.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        let mut modules = std::collections::HashSet::new();
        self.bar.tool_pins.retain(|id| matches!(id.as_str(), "files" | "tasks" | "quota") && modules.insert(id.clone()));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        if self.panel_at.is_some_and(|a| a.iter().any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))) {
            self.panel_at = None;
        }
        self.managers.interval = match self.managers.interval {
            2 | 5 => self.managers.interval,
            _ => 1,
        };
        self.ai.accounts.retain(|id, _| matches!(id.as_str(), "codex" | "antigravity" | "deepseek"));
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> std::io::Result<Config> {
        let Some(t) = crate::store::read(path)? else { return Ok(Config::default()) };
        if t.trim().is_empty() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "empty configuration"));
        }
        let mut config: Config = toml::from_str(&t).map_err(std::io::Error::other)?;
        config.repair();
        Ok(config)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_switch_preserves_custom_order_and_pins() {
        let mut cfg = Config::parse("[bar]\norder=['pill','apps','tray','status','show-desktop']\ntray_pins=['example']\n");
        let old = cfg.bar.clone();
        assert!(!old.order.contains(&Island::Workspace));
        assert!(Bar::default().order.contains(&Island::Workspace));
        cfg.bar.toggle_workspace();
        cfg.repair();
        assert_eq!(cfg.bar.order[2], Island::Workspace);
        let mut loaded = Config::parse(&toml::to_string(&cfg).unwrap());
        assert_eq!(loaded.bar, cfg.bar);
        loaded.bar.toggle_workspace();
        assert_eq!(loaded.bar, old);
    }

    #[test]
    fn full_portable_config_with_retired_keys_survives_strict_load() {
        let p = std::env::temp_dir().join(format!("aether-migration-{}-{:?}.toml", std::process::id(), std::thread::current().id()));
        let mut c = Config::default();
        c.preset(Desktop::Dawn);
        c.bar.middle_click_closes = true;
        c.ai.antigravity = true;
        c.repair();
        let old = format!("lyrics = true\n{}", toml::to_string_pretty(&c).unwrap());
        std::fs::write(&p, &old).unwrap();
        assert_eq!(Config::load(&p).unwrap(), c);
        assert_eq!(std::fs::read_to_string(&p).unwrap(), old);
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn restoring_layout_keeps_personal_choices() {
        let mut c = Config::parse("[home]\nlyrics=true\nlyrics_match=true\n[bar]\ninput_indicator=false\ntray_pins=['demo']\n");
        c.preset(Desktop::Focus);
        c.bar.align = DockAlign::Right;
        c.restore_layout();
        c.restore_layout();
        assert_eq!(c.bar.desktop, Desktop::Focus);
        assert_eq!(c.bar.align, DockAlign::Center);
        assert_eq!(c.bar.tray_pins, ["demo"]);
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
        assert!(c.home.lyrics && c.home.lyrics_match && !c.bar.input_indicator);
    }
    #[test]
    fn aether_defaults_and_presets_survive_a_restart() {
        let mut c = Config::default();
        assert!(!c.bar.usage && !c.general.updates && !c.feeds.clipboard && !c.reads_notifications());
        assert!(!c.ai.codex_official && !c.ai.antigravity && !c.ai.deepseek && c.games.step_aside);
        for &mode in Desktop::ALL {
            c.preset(mode);
            c.general.updates = true;
            c = Config::parse(&toml::to_string_pretty(&c).unwrap());
            assert_eq!(c.bar.desktop, mode);
            assert!(!c.general.updates);
            assert_eq!(c.bar.hide == Hide::Covered, mode == Desktop::Focus);
            assert_eq!(c.look.theme == Theme::Light, mode == Desktop::Dawn);
        }
    }
    #[test]
    fn file_provider_migrates_enabled_and_disabled_preferences() {
        for on in [true, false] {
            let old = format!("[managers]\nuse_pulse={on}\nuse_argus=false\nfile_key=true");
            let c: Config = toml::from_str(&old).unwrap();
            assert_eq!(c.managers.use_arke, on);
            assert!(!c.managers.use_argus);
            let saved = toml::to_string_pretty(&c).unwrap();
            assert!(saved.contains("use_arke") && !saved.contains("use_pulse") && !saved.contains("file_key"));
            assert_eq!(toml::from_str::<Config>(&saved).unwrap(), c);
            assert_eq!(Config::parse(&old).managers, c.managers);
        }
    }
    #[test]
    fn upgrades_keep_user_bindings_and_do_not_start_a_listener() {
        let c = Config::parse("[managers]\nfile_key=true\ntask_key=true\ninterval=5\ngrid=true\ntree=true\n[home]\nlyrics=true\n[bar]\ntray_pins=['app:qq:1','b','c']");
        assert!(c.managers.task_key && c.managers.use_arke && c.managers.use_argus);
        assert_eq!(c.managers.interval, 5);
        assert!(c.home.media);
        assert_eq!(c.bar.tray_pins, ["app:qq:1", "b", "c"]);
    }
    #[test]
    fn old_config_migrates_without_old_providers() {
        let mut c = Config::parse("[bar]\ntools=true\ntool_pins=['old','files','files']\ntray_pins=['x']\n[ai]\ncodex=true\nsources=['old']\n[alerts]\ncodex_done=true");
        assert_eq!(c.ai.enabled(), [false; 3]);
        assert!(c.alerts.codex_done);
        assert_eq!(c.bar.tool_pins, ["files"]);
        c.panel_at = Some([0.25, 0.78]);
        assert!(c.managers.use_arke && c.managers.use_argus);
        c.managers.use_arke = false;
        c.managers.interval = 2;
        c.bar.align = DockAlign::Right;
        let parsed = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(parsed, c);
    }
    #[test]
    fn dock_tools_opt_in_without_disturbing_existing_pins() {
        let mut c = Config::parse("[bar]\ntools = true\ntray_pins = [\"qq\",\"chat\",\"mouse\"]");
        assert!(c.bar.tools && c.bar.tool_pins.is_empty());
        for name in ["files", "tasks", "quota"] {
            c.bar.tool_pins = vec![name.to_owned()];
            c.preset(Desktop::Minimal);
            let read = Config::parse(&toml::to_string_pretty(&c).unwrap());
            assert_eq!(read.bar.tool_pins, [name]);
            assert_eq!(read.bar.tray_pins, ["qq", "chat", "mouse"]);
        }
    }
    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn mixed_case_language_codes_survive_loading() {
        let c = Config::parse("[general]\nlanguage = \"zh-CN\"\n");
        assert_eq!(c.general.language, "zh-cn");
        assert_eq!(crate::i18n::resolve("zh-TW", "en"), "zh-tw");
        assert_eq!(crate::i18n::resolve("ZH-cn", "en"), "zh-cn");
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert!(Config::load(&p).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "[look\ntint = 0.5");
    }
    #[cfg(windows)]
    #[test]
    fn exclusive_lock_cannot_supply_defaults_or_overwrite_preferences() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("aether-lock-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.toml");
        let mut cfg = Config::default();
        cfg.general.replace_taskbar = false;
        cfg.general.win_key = false;
        cfg.managers.use_argus = false;
        cfg.save(&p).unwrap();
        let expected = std::fs::read(&p).unwrap();
        let handle = std::fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap();
        assert!(Config::load(&p).is_err());
        assert!(Config::default().save(&p).is_err());
        drop(handle);
        assert_eq!(std::fs::read(&p).unwrap(), expected);
        let mut recovered = Config::load(&p).unwrap();
        recovered.managers.interval = 5;
        recovered.save(&p).unwrap();
        assert_eq!(Config::load(&p).unwrap(), recovered);
        assert!(!recovered.general.replace_taskbar && !recovered.general.win_key && !recovered.managers.use_argus);
        assert!(Config::load(&dir).is_err());
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}

#[test]
fn glass_finish_keeps_old_theme_accent_and_tint() {
    let mut c = Config::parse("[look]\ntheme='light'\ntint=0.52\naccent='1288ff'\n");
    assert_eq!(c.look.finish, Finish::Aurora);
    assert_eq!((c.look.theme, c.look.tint, c.look.accent.as_str()), (Theme::Light, 0.52, "1288ff"));
    for &finish in Finish::ALL {
        c.look.finish = finish;
        assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).look, c.look);
        for dark in [true, false] {
            let accent = crate::color::rgb(0x1288ff);
            let a = c.look.palette(dark, accent);
            let old = crate::color::Palette::new(dark, accent, 0.52);
            assert_eq!((a.tint.0.a, a.tint.1.a, a.accent), (old.tint.0.a, old.tint.1.a, old.accent));
            assert!(a.text.contrast(a.solid) > 7.);
            if finish == Finish::Classic {
                assert_eq!(a.tint, old.tint);
            }
        }
    }
}

#[cfg(test)]
mod start_tests {
    use super::*;
    #[test]
    fn start_layout_migrates_and_remembers_only_manual_choices() {
        let mut c = Config::parse("[search]\nrecent = false\n");
        assert!(!c.search.alphabetic && !c.search.recent && c.search.categories.is_empty());
        c.search.alphabetic = true;
        c.search.categories.insert(r"C:\Demo App\Launcher.exe".into(), AppCategory::Games);
        c.search.categories.insert("Microsoft.Demo_123!Start".into(), AppCategory::Office);
        assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).search, c.search);
    }
}
