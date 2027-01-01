// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! The controls. A view is a function that draws itself and says what can be clicked;
//! anything that has to move is declared here and carried out by the compositor.
use crate::state::*;
use smooth_compose::{Align, Bitmap, Painter, TextStyle};
use smooth_core::color::{Color, Palette};
use smooth_core::{rect, Rect};
use std::rc::Rc;

fn control_hit(styled: bool, slide: &Slide, mut r: Rect) -> Option<Rect> {
    if !styled || !matches!(slide, Slide::Brightness(_) | Slide::Volume) || r.w < 180. || r.h < 28. {
        return None;
    }
    // The icon and percentage are readouts. Clicking either must never set a device to 0 or 100%.
    r.cut_left(32.);
    r.cut_right(51.);
    Some(r)
}

pub fn drag_track(r: Rect, thick: bool) -> Rect {
    if thick {
        r.inset(r.h / 2., 0.)
    } else {
        r
    }
}

#[test]
fn track_matches_thumb_at_fractional_scales() {
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        for w in [308., 352.] {
            let r = rect(16., 23., w, 38.);
            for slide in [Slide::Brightness(1), Slide::Volume] {
                let hit = control_hit(true, &slide, r).unwrap();
                assert!(!hit.contains(r.x + 21., r.cy()) && !hit.contains(r.right() - 30., r.cy()));
                let rail = drag_track(hit, true);
                let screen = rect(-120. + hit.x * scale, 340., hit.w * scale, hit.h * scale);
                let track = drag_track(screen, true);
                for v in [0., 0.25, 0.5, 0.9, 1.] {
                    let x = -120. + (rail.x + rail.w * v) * scale;
                    assert!(((x - track.x) / track.w - v).abs() < 0.00001);
                }
                assert_eq!(control_hit(false, &slide, r), None);
                assert_eq!(drag_track(r, true).w, r.w - r.h);
            }
            assert_eq!(drag_track(r, false), r);
        }
    }
}

pub fn widget_menu(i: smooth_core::config::Island) -> Act {
    use smooth_core::config::Island as I;
    match i {
        I::Ai => Control::Module(Page::Ai),
        I::Memory | I::Cpu | I::Network | I::Disk | I::Performance => Control::Performance,
        I::Github => Control::Feeds(true),
        I::ScreenTime => Control::TimeUsed,
        I::ShowDesktop => Control::Desktop,
        I::Wallpaper => Control::Wallpaper(None),
        I::Status => Control::Quick(Quick::Main),
        I::Tray => Control::Quick(Quick::Tray),
        I::Pill => Control::Module(Page::Home),
        I::Apps | I::Workspace => Control::Module(Page::Bar),
    }
    .menu()
}

pub fn background_menu(what: &What) -> Act {
    match what {
        What::Widget(i) => widget_menu(*i),
        What::Quick(q) => Control::Quick(*q).menu(),
        What::Weather => Control::Feeds(false).menu(),
        What::Home => Control::Module(Page::Home).menu(),
        What::Calendar => Control::Date.menu(),
        What::Player => Control::Media.menu(),
        What::Focus => Control::Clock.menu(),
        What::Todos => Control::Module(Page::Home).menu(),
        What::Start => Control::Start.menu(),
        What::Settings(p) => Control::Module(*p).menu(),
        What::Clips | What::Shot => Control::Clipboard.menu(),
        What::Windows(id) => Act::Open(What::Menu(Menu::App(id.clone()))),
        What::Switcher => Control::Module(Page::Keys).menu(),
        What::CodexDone | What::Code => Control::Notifications.menu(),
        _ => Act::None,
    }
}

fn secondary(act: &Act) -> Act {
    match act {
        Act::Open(What::Quick(q)) | Act::Toggle(What::Quick(q)) => Control::Quick(*q),
        Act::Bluetooth(_) | Act::RefreshBluetooth => Control::Quick(Quick::Bluetooth),
        Act::RefreshWifi | Act::Wifi(_) | Act::Connect(..) | Act::Disconnect(_) | Act::Submit(Field::WifiPassword) => Control::Quick(Quick::Wifi),
        Act::Mute | Act::Slide(Slide::Volume) => Control::Quick(Quick::Sound),
        Act::Slide(Slide::App(_)) | Act::MuteApp(..) | Act::Mixer | Act::ActiveAudio => Control::Mixer,
        Act::Output(id) => Control::Output(id.clone()),
        Act::Mode(_) | Act::Plan(_) | Act::Open(What::Menu(Menu::Power)) => Control::Quick(Quick::Power),
        Act::Performance(_) => Control::Performance,
        Act::Open(What::Player) | Act::Toggle(What::Player) | Act::Lyrics(_) | Act::Media(_) | Act::Slide(Slide::Seek) => Control::Media,
        Act::Slide(Slide::Brightness(_)) => Control::Display,
        Act::Open(What::Settings(Page::Desktop)) => Control::Theme,
        Act::Open(What::Settings(Page::Games)) => Control::Notifications,
        Act::Toggle(What::Widget(i)) | Act::Open(What::Widget(i)) => return widget_menu(*i),
        Act::Toggle(What::Start) | Act::Open(What::Start) | Act::Commands | Act::QuickTools(_) | Act::JumpStart(_) => Control::Start,
        Act::Toggle(What::Home) | Act::Open(What::Home) => Control::Module(Page::Home),
        Act::Toggle(What::Switcher) | Act::Open(What::Switcher) => Control::Module(Page::Keys),
        Act::Toggle(What::Weather) | Act::Open(What::Weather) | Act::Town(_) => Control::Feeds(false),
        Act::ShowDesktop => Control::Desktop,
        Act::RefreshQuota => Control::Module(Page::Ai),
        Act::ViewCodex | Act::CopyCode | Act::NotesClear | Act::Tab(Tab::Notes) => Control::Notifications,
        Act::NoteOpen(id) | Act::NoteDismiss(id) => Control::Note(*id),
        Act::Open(What::Focus) | Act::Toggle(What::Focus) | Act::Timer(_) | Act::TimerStop | Act::TimerPause | Act::TimerExtend | Act::Focus => Control::Clock,
        Act::EditTodo(n) | Act::TodoDone(n) | Act::TodoFocus(n) | Act::TodoDelete(n) => Control::Todo(*n),
        Act::TodoFinish(_) | Act::TodoUndo | Act::PendingOnly(_) | Act::Open(What::Todos) | Act::Toggle(What::Todos) | Act::Tab(Tab::Todo) => Control::Module(Page::Home),
        Act::Open(What::Calendar) | Act::Toggle(What::Calendar) | Act::Day(_) | Act::Month | Act::EventDelete(_) => Control::Date,
        Act::ScreenDay(_) => Control::TimeUsed,
        Act::Wallpaper(path) => Control::Wallpaper(Some(path.clone())),
        Act::Manager(crate::manager::Kind::Files) => Control::Module(Page::Files),
        Act::Manager(crate::manager::Kind::Tasks) => Control::Module(Page::Tasks),
        Act::Window(h) | Act::CloseWindow(h) => Control::Window(*h),
        Act::App(id) => return Act::Open(What::Menu(Menu::App(id.clone()))),
        Act::Launch(id) => return Act::Open(What::Menu(Menu::StartApp(id.clone()))),
        Act::Tab(Tab::Stash) | Act::Open(What::Clips) | Act::Toggle(What::Clips) | Act::StashClear | Act::Sort(_) => Control::Clipboard,
        Act::StashTodo(id) | Act::StashPin(id) | Act::StashCopy(id) | Act::StashDelete(id) | Act::Paste(id) => return Act::Open(What::Menu(Menu::Stash(*id))),
        Act::Edit(p) | Act::Reveal(p) if crate::device::local_file(p) => return Act::Open(What::Menu(Menu::File(p.clone()))),
        Act::Copy(_) => Control::Clipboard,
        Act::Slide(Slide::Tint) => Control::Theme,
        Act::Slide(Slide::IconSize) => Control::Module(Page::Bar),
        Act::Open(What::Settings(page)) | Act::FindSetting(page, ..) => Control::Module(*page),
        Act::ClearSettingsSearch | Act::BackToSearch => Control::Theme,
        Act::Orbit(_) | Act::OrbitTools(_) => Control::Module(Page::Desktop),
        Act::Autostart(_) => Control::Module(Page::General),
        Act::Open(What::Menu(Menu::Language)) => return Act::Url("ms-settings:regionlanguage".into()),
        Act::Session(Session::Lock) => return Act::Url("ms-settings:lockscreen".into()),
        Act::Url(u) => match u.as_str() {
            "ms-settings:network-status" => Control::Network,
            "ms-settings:" => Control::Quick(Quick::Main),
            "ms-settings:yourinfo" => Control::Start,
            "ms-settings:privacy-notifications" => Control::Notifications,
            "ms-settings:personalization-background" => Control::Wallpaper(None),
            "ms-settings:storagesense" => Control::Performance,
            url if url.starts_with("https://github.com/") => Control::Feeds(true),
            path if crate::device::local_file(path) => return Act::Open(What::Menu(Menu::File(path.into()))),
            "ms-settings:network-wifi" | "ms-settings:privacy-location" => Control::Quick(Quick::Wifi),
            "ms-settings:bluetooth" | "ms-settings:connecteddevices" => Control::Quick(Quick::Bluetooth),
            "ms-settings:powersleep" => Control::Quick(Quick::Power),
            "ms-settings:sound" => Control::Quick(Quick::Sound),
            "ms-settings:nightlight" | "ms-settings-connectabledevices:devicediscovery" => Control::Display,
            "ms-screenclip:" => return Act::Url("ms-settings:easeofaccess-keyboard".into()),
            "ms-settings:easeofaccess-display" => Control::Accessibility,
            _ => return Act::None,
        },
        _ => return Act::None,
    }
    .menu()
}

pub mod g {
    //! Glyphs of Segoe Fluent Icons.
    pub const SETTINGS: char = '\u{E713}';
    pub const SEARCH: char = '\u{E721}';
    pub const REFRESH: char = '\u{E72C}';
    pub const WIFI: [char; 5] = ['\u{EB5E}', '\u{E872}', '\u{E873}', '\u{E874}', '\u{E701}'];
    pub const ETHERNET: char = '\u{E839}';
    pub const OFFLINE: char = '\u{F384}';
    pub const BLUETOOTH: char = '\u{E702}';
    pub const VOLUME: [char; 4] = ['\u{E992}', '\u{E993}', '\u{E994}', '\u{E995}'];
    pub const MUTE: char = '\u{E74F}';
    pub const POWER: char = '\u{E7E8}';
    pub const LOCK: char = '\u{E72E}';
    pub const MOON: char = '\u{E708}';
    pub const RESTART: char = '\u{E777}';
    pub const SIGN_OUT: char = '\u{F3B1}';
    pub const PLAY: char = '\u{F5B0}';
    pub const PAUSE: char = '\u{F8AE}';
    pub const NEXT: char = '\u{F8AD}';
    pub const PREV: char = '\u{F8AC}';
    pub const BELL: char = '\u{EA8F}';
    pub const CALENDAR: char = '\u{E787}';
    pub const ADD: char = '\u{E710}';
    pub const DELETE: char = '\u{E74D}';
    pub const PIN: char = '\u{E718}';
    pub const UNPIN: char = '\u{E77A}';
    pub const CLOSE: char = '\u{E711}';
    pub const CHECK: char = '\u{E73E}';
    pub const RIGHT: char = '\u{E76C}';
    pub const LEFT: char = '\u{E76B}';
    pub const DOWN: char = '\u{E70D}';
    pub const UP: char = '\u{E70E}';
    pub const UNDO: char = '\u{E7A7}';
    pub const BACK: char = '\u{E72B}';
    pub const FOLDER: char = '\u{E8B7}';
    pub const FILE: char = '\u{E8A5}';
    pub const GLOBE: char = '\u{E774}';
    pub const CALC: char = '\u{E8EF}';
    pub const COPY: char = '\u{E8C8}';
    pub const PASTE: char = '\u{E77F}';
    pub const CAMERA: char = '\u{E722}';
    pub const MIC: char = '\u{E720}';
    pub const SUN: char = '\u{E706}';
    pub const NIGHT: char = '\u{F08C}';
    pub const TIMER: char = '\u{E916}';
    pub const CLOCK: char = '\u{E823}';
    pub const CPU: char = '\u{E950}';
    pub const MEMORY: char = '\u{EEA0}';
    pub const DISK: char = '\u{EDA2}';
    pub const NETWORK: char = '\u{E968}';
    pub const HEADPHONES: char = '\u{E7F6}';
    pub const SPEAKER: char = '\u{E7F5}';
    pub const KEYBOARD: char = '\u{E765}';
    pub const PERSON: char = '\u{E77B}';
    pub const BRUSH: char = '\u{E771}';
    pub const APPS: char = '\u{E71D}';
    pub const INFO: char = '\u{E946}';
    pub const LINK: char = '\u{E71B}';
    pub const SHIELD: char = '\u{EA18}';
    pub const PICTURE: char = '\u{E8B9}';
    pub const TEXT: char = '\u{E8D2}';
    pub const MORE: char = '\u{E712}';
    pub const LEAF: char = '\u{EC0A}';
    pub const SPEED: char = '\u{EC4A}';
    pub const CODE: char = '\u{E943}';
    pub const HOME: char = '\u{E80F}';
    pub const HIDE: char = '\u{ED1A}';
    pub const WINDOW: char = '\u{E8A7}';
    pub const FOCUS: char = '\u{F272}';
    pub const TODO: char = '\u{E9D5}';
    pub const STASH: char = '\u{F0E3}';
    pub const BOLT: char = '\u{E945}';
    pub const SCREEN: char = '\u{E7F4}';
    pub const PLACE: char = '\u{E707}';
    pub const CAST: char = '\u{EC15}';
    pub const PICKER: char = '\u{EF3C}';
    pub const ACCESS: char = '\u{E776}';
    pub const EDIT: char = '\u{E70F}';
    pub const KEY: char = '\u{E8D7}';
    pub const STOP: char = '\u{E71A}';
    pub const BATTERY: [char; 11] = ['\u{E850}', '\u{E851}', '\u{E852}', '\u{E853}', '\u{E854}', '\u{E855}', '\u{E856}', '\u{E857}', '\u{E858}', '\u{E859}', '\u{E83F}'];
    pub const CHARGING: [char; 11] = ['\u{E85A}', '\u{E85B}', '\u{E85C}', '\u{E85D}', '\u{E85E}', '\u{E85F}', '\u{E860}', '\u{E861}', '\u{E862}', '\u{E83E}', '\u{EA93}'];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Toggle(bool),
    Radio(bool),
    Slider,
    Field,
}

#[derive(Clone)]
pub struct Spot {
    pub r: Rect,
    pub act: Act,
    /// Right click.
    pub alt: Act,
    /// For screen readers.
    pub label: String,
    /// What it shows at the moment, also for them; may change while the button is held.
    pub detail: String,
    pub role: Role,
    /// Corner radius of the hover highlight; `None`: no highlight.
    pub glow: Option<f32>,
    /// A slider's value.
    pub value: f32,
    /// Shown in a bubble while hovering.
    pub tip: Option<String>,
    /// Can be dragged along the bar.
    pub drag: Option<String>,
    /// Something of the stash that can be dragged into other programs.
    pub take: Option<u64>,
    /// The sprite that gives way when this is pressed.
    pub pic: Option<String>,
}

/// A picture that keeps its identity between redraws, so it can glide to its new place.
#[derive(Clone)]
pub struct Sprite {
    pub key: String,
    pub r: Rect,
    pub draw: Drawn,
    /// Grows when the pointer comes near.
    pub magnify: bool,
}
#[derive(Clone)]
pub enum Drawn {
    Album(Rc<Bitmap>),
    Icon(Rc<Bitmap>, f32),
    Tray(Rc<Bitmap>, Option<u32>, bool),
    /// Name to take a letter from while there is no icon.
    Letter(String),
    Dot(Color),
    /// The mark of Start.
    Start,
    Module(char),
    Settings,
}
impl PartialEq for Drawn {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Drawn::Album(a), Drawn::Album(b)) => Rc::ptr_eq(a, b),
            (Drawn::Icon(a, x), Drawn::Icon(b, y)) => Rc::ptr_eq(a, b) && x == y,
            (Drawn::Tray(a, x, d), Drawn::Tray(b, y, e)) => Rc::ptr_eq(a, b) && x == y && d == e,
            (Drawn::Letter(a), Drawn::Letter(b)) => a == b,
            (Drawn::Dot(a), Drawn::Dot(b)) => a == b,
            (Drawn::Module(a), Drawn::Module(b)) => a == b,
            (Drawn::Start, Drawn::Start) | (Drawn::Settings, Drawn::Settings) => true,
            _ => false,
        }
    }
}

/// Everything a view declares besides what it paints.
#[derive(Default, Clone)]
pub struct Out {
    pub spots: Vec<Spot>,
    /// Where the scrolled part goes and how tall it is.
    pub body: Option<(Rect, f32)>,
    pub caret: Option<Rect>,
    /// The selection frame; it glides between places.
    pub ring: Option<(Rect, f32)>,
    pub markers: [Option<Rect>; 2],
    pub sprites: Vec<Sprite>,
    pub wave: Option<(Rect, Color)>,
    pub thumbs: Vec<(isize, Rect)>,
    /// Text too long for its place: it scrolls by.
    pub settings_hits: Option<std::rc::Rc<Vec<crate::views::settings::Hit>>>,
    pub marquee: Option<(Rect, String, TextStyle)>,
    pub sweep: Option<crate::surface::Sweep>,
    /// Text fields: where the text starts, how wide it is, its size.
    pub edits: Vec<(Field, Rect, f32)>,
}

pub struct Ui<'a, 'p> {
    pub p: &'a mut Painter<'p>,
    pub composite: bool,
    pub st: &'a State,
    pub c: Palette,
    pub out: Out,
    pub ctx: Ctx,
}

/// What depends on the screen the view is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ctx {
    /// How many app buttons fit in the bar.
    pub apps: usize,
    pub tools: bool,
    pub monitor: isize,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Normal,
    Quiet,
}

impl<'a, 'p> Ui<'a, 'p> {
    pub fn new(p: &'a mut Painter<'p>, st: &'a State, ctx: Ctx) -> Self {
        Ui { p, st, composite: false, c: st.pal, out: Out::default(), ctx }
    }
    pub fn marker(&mut self, i: usize, r: Rect) {
        if self.composite {
            self.out.markers[i] = Some(r);
        } else {
            self.p.fill(r, 1.5, self.c.accent);
        }
    }
    pub fn style(size: f32, weight: u16, color: Color, align: Align) -> TextStyle {
        TextStyle { size, weight, align, color, wrap: false }
    }
    pub fn text(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Left));
    }
    pub fn center(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Center));
    }
    pub fn right(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Right));
    }
    /// Wrapped text. Returns its height.
    pub fn para(&self, s: &str, r: Rect, size: f32, color: Color) -> f32 {
        let h = self.p.shared().measure(s, size, 400, Some(r.w)).1;
        self.p.text(s, rect(r.x, r.y, r.w, h.min(r.h) + 1.0), TextStyle { size, weight: 400, align: Align::Left, color, wrap: true });
        h
    }
    pub fn card(&self, r: Rect) {
        self.slab(r, 16., self.c.card);
    }
    /// Make an area clickable.
    pub fn spot(&mut self, r: Rect, label: &str, glow: f32, act: Act) -> &mut Spot {
        self.out.spots.push(Spot {
            r,
            alt: secondary(&act),
            act,
            label: label.into(),
            detail: String::new(),
            role: Role::Button,
            glow: Some(glow),
            value: 0.0,
            tip: None,
            drag: None,
            take: None,
            pic: None,
        });
        self.out.spots.last_mut().unwrap()
    }
    pub fn icon_button(&mut self, r: Rect, glyph: char, label: &str, act: Act) -> &mut Spot {
        self.p.icon(glyph, r, 15.0, self.c.dim);
        self.spot(r, label, r.h / 2.0, act)
    }
    pub fn button(&mut self, r: Rect, glyph: Option<char>, label: &str, kind: Kind, act: Act) -> &mut Spot {
        let (bg, fg) = match kind {
            Kind::Primary => (self.c.accent, self.c.on_accent),
            Kind::Normal => (self.c.track, self.c.text),
            Kind::Quiet => (Color::BLACK.alpha(0.0), self.c.dim),
        };
        let q = (r.h / 2.0).min(14.0);
        match kind {
            Kind::Primary => self.accent_tile(r, q),
            Kind::Normal if self.styled() => self.slab(r, q, self.c.card),
            _ => self.p.fill(r, q, bg),
        }
        match glyph {
            Some(gl) if label.is_empty() => self.p.icon(gl, r, 14.0, fg),
            Some(gl) => {
                let w = self.p.measure(label, 13.0, 600) + 22.0;
                let mut row = r.center(w.min(r.w - 12.0), r.h);
                self.p.icon(gl, row.cut_left(16.0), 14.0, fg);
                row.cut_left(6.0);
                self.text(label, row, 13.0, 600, fg);
            }
            None => self.center(label, r.inset(8.0, 0.0), 13.0, 600, fg),
        }
        self.spot(r, label, q, act)
    }
    /// The whole row is interactive. Padding positions only the switch itself.
    pub fn toggle(&mut self, r: Rect, pad: f32, radius: f32, on: bool, label: &str, act: Act) {
        self.draw_toggle(r, pad, on);
        self.spot(r, label, radius, act).role = Role::Toggle(on);
    }
    fn draw_toggle(&self, r: Rect, pad: f32, on: bool) {
        let t = rect(r.right() - pad - 42.0, r.cy() - 12.0, 42.0, 24.0);
        self.p.fill(t, 12.0, if on { self.c.accent } else { self.c.track });
        let x = if on { t.right() - 12.0 } else { t.x + 12.0 };
        self.p.circle(x, t.cy(), 8.5, if on { self.c.on_accent } else { self.c.dim });
    }
    /// Keep a full-height hit area even on the narrow track.
    pub fn slider(&mut self, r: Rect, value: f32, glyph: Option<char>, label: &str, slide: Slide) {
        let v = value.clamp(0.0, 1.0);
        let q = r.h / 2.0;
        let x = r.x + q + (r.w - r.h) * v;
        let mut hit = r;
        if let (Some(gl), Some(target)) = (glyph, control_hit(self.styled(), &slide, r)) {
            hit = target;
            let track = drag_track(hit, true);
            let rail = track.center(track.w, 7.);
            let c = self.c;
            self.slab(r, 14., c.card);
            let lit = matches!(slide, Slide::Brightness(_));
            let ink = if lit { smooth_core::color::rgb(if c.dark { 0xffc56f } else { 0xae5400 }) } else { c.accent };
            self.p.icon(gl, rect(r.x + 6., r.y, 30., r.h), 17., ink);
            self.right(&crate::views::bar::percent(v), rect(r.right() - 55., r.y, 44., r.h), 12.5, 650, c.text);
            let center = rail.x + rail.w * v;
            self.p.fill(rail, rail.h / 2., c.track);
            if v > 0. {
                let fill = rect(rail.x, rail.y, rail.w * v, rail.h);
                let ink = if lit && !c.dark { smooth_core::color::rgb(0xed7a11) } else { ink };
                let start = if lit { smooth_core::color::rgb(0xffbd46) } else { c.accent.mix(smooth_core::color::rgb(0x26bddb), 0.59) };
                if self.translucent() {
                    self.p.fill_gradient(fill, fill.h / 2., &[(0., start), (1., ink)], true);
                } else {
                    self.p.fill(fill, fill.h / 2., ink);
                }
            }
            self.p.circle(center, r.cy() + 1., 9.5, Color::BLACK.alpha(0.13));
            self.p.circle(center, r.cy(), 8.5, Color::WHITE);
            self.p.circle(center, r.cy(), 5.0, ink);
        } else if let Some(gl) = glyph {
            self.p.fill(r, q, self.c.track);
            let fill = rect(r.x, r.y, x - r.x + q, r.h);
            self.p.fill(fill, q, self.c.accent);
            self.p.icon(gl, rect(r.x, r.y, r.h, r.h), (r.h * 0.44).min(17.0), self.c.on_accent);
            if r.w >= r.h + 82. {
                let value = crate::views::bar::percent(v);
                let label = rect(r.right() - 68., r.y, 54., r.h);
                self.right(&value, label, 12.5, 600, self.c.text);
                if fill.right() > label.x {
                    self.p.clip(fill);
                    self.right(&value, label, 12.5, 600, self.c.on_accent);
                    self.p.unclip();
                }
            }
        } else {
            let rail = rect(r.x + q, r.cy() - 2.5, r.w - r.h, 5.);
            self.p.fill(rail, 2.5, self.c.track);
            self.p.fill(rect(rail.x, rail.y, rail.w * v, rail.h), 2.5, self.c.accent);
            self.p.circle(x, r.cy(), 8., self.c.accent);
            self.p.circle(x, r.cy(), 3., self.c.on_accent);
        }
        let s = self.spot(hit, label, q, Act::Slide(slide));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
    pub fn segments(&mut self, r: Rect, items: &[(String, bool, Act)]) {
        self.p.fill(r, 12.0, self.c.well);
        let cells = r.inset(3.0, 3.0).columns(items.len(), 3.0);
        for ((label, on, act), cell) in items.iter().zip(cells) {
            if *on {
                self.p.fill(cell, 9.5, self.c.raised);
            }
            self.center(label, cell.inset(4.0, 0.0), 12.5, if *on { 600 } else { 400 }, if *on { self.c.text } else { self.c.dim });
            let s = self.spot(cell, label, 9.5, act.clone());
            s.role = Role::Radio(*on);
        }
    }
    pub fn field(&mut self, r: Rect, f: Field, placeholder: &str, glyph: Option<char>, size: f32) {
        let on = self.st.field == Some(f);
        let radius = (r.h / 2.).min(14.);
        let bg = if on {
            self.c.raised
        } else if self.styled() {
            self.c.card
        } else {
            self.c.well
        };
        self.slab(r, radius, bg);
        if on && self.styled() {
            self.p.stroke(r, radius, 1.3, self.c.accent.alpha(0.68));
        }
        let mut a = r.inset(14.0, 0.0);
        if let Some(gl) = glyph {
            self.p.icon(gl, a.cut_left(18.0), 15.0, self.c.dim);
            a.cut_left(8.0);
        }
        let s = self.spot(r, placeholder, 14.0, Act::Field(f));
        s.role = Role::Field;
        s.glow = None;
        self.edit(a, f, placeholder, size);
    }
    /// The text of a field, its selection, inline IME composition and caret.
    pub fn edit(&mut self, a: Rect, f: Field, placeholder: &str, size: f32) {
        let empty = Default::default();
        let t = self.st.drafts.get(&f).unwrap_or(&empty);
        let on = self.st.field == Some(f);
        let secret = f == Field::WifiPassword;
        let mask = |s: String| if secret { "•".repeat(s.chars().count()) } else { s };
        let shown = mask(if on { t.display_text() } else { t.text.clone() });
        if shown.is_empty() {
            self.text(placeholder, a, size, 400, self.c.faint);
        }
        let x = |at: usize| {
            let prefix: String = shown.chars().take(at).collect();
            self.p.measure(&prefix, size, 400)
        };
        let caret = x(if on { t.display_caret() } else { t.caret });
        let preedit = on.then(|| t.preedit_range()).flatten().map(|(l, r)| (x(l), x(r)));
        let marked = if preedit.is_some() {
            None
        } else {
            let m = t.selection();
            (m.0 != m.1).then(|| (x(m.0), x(m.1)))
        };
        // Keep the caret in view.
        let shift = (caret - a.w + 4.0).max(0.0);
        self.out.edits.push((f, rect(a.x - shift, a.y, a.w + shift, a.h), size));
        self.p.clip(a.inset(-1.0, 0.0));
        if let Some((l, r)) = marked.filter(|_| on) {
            self.p.fill(rect(a.x + l - shift, a.cy() - size * 0.75, r - l, size * 1.5), 4.0, self.c.accent.alpha(0.35));
        }
        if !shown.is_empty() {
            self.text(&shown, rect(a.x - shift, a.y, a.w + shift + 1000.0, a.h), size, 400, self.c.text);
        }
        if let Some((l, r)) = preedit {
            let y = a.cy() + size * 0.65;
            self.p.fill(rect(a.x + l - shift, y, (r - l).max(2.0), 1.5), 0.75, self.c.accent.alpha(0.85));
        }
        self.p.unclip();
        if on {
            self.out.caret = Some(rect(a.x + caret - shift, a.cy() - size * 0.7, 1.6, size * 1.4));
        }
    }
    /// Draw an app or file picture, or its first letter until it arrives.
    pub fn picture(&self, i: &IconRef, r: Rect) {
        // Out of sight there is no need to load anything either.
        if !self.p.sees(r) {
            return;
        }
        match i {
            IconRef::Glyph(gl) => self.p.icon(*gl, r, r.h * 0.56, self.c.text),
            IconRef::Swatch(colour) => {
                self.p.fill(r, 9., *colour);
                self.p.stroke(r, 9., 1., self.c.text.alpha(0.14));
            }
            IconRef::App(k) | IconRef::File(k) => match self.st.icon(k) {
                Some(b) if matches!(i, IconRef::App(_)) => app_image(self.p, &self.c, &b, r, 1.0),
                Some(b) => self.p.image_fit(&b, r, 1.0),
                None => letter(self.p, &self.c, &self.st.app_name(k), r),
            },
        }
    }
    /// Who a notification is from: their picture with the app in the corner, or just the app.
    pub fn sender(&self, n: &smooth_platform::notify::Note, r: Rect) {
        let app = if n.aumid.is_empty() { IconRef::Glyph(g::BELL) } else { IconRef::App(self.st.sender(n)) };
        match n.face.as_ref().filter(|_| self.p.sees(r)).and_then(|f| Some((self.st.icon(&format!("{}{}", crate::icons::FACE, f.path))?, f.round))) {
            Some((b, round)) => {
                self.p.image(&b, r, if round { r.h / 2.0 } else { r.h * 0.26 }, 1.0);
                if !n.aumid.is_empty() {
                    let s = (r.h * 0.5).round();
                    self.picture(&app, rect(r.right() - s + 3.0, r.bottom() - s + 3.0, s, s));
                }
            }
            None => self.picture(&app, r),
        }
    }
    pub fn empty(&self, r: Rect, glyph: char, title: &str, sub: &str) {
        if r.h < 78. {
            self.center(title, r, 12.5, 500, self.c.dim);
            return;
        }
        let a = r.center(r.w - 40.0, 78.0);
        self.p.icon(glyph, rect(a.x, a.y, a.w, 26.0), 22.0, self.c.faint);
        self.center(title, rect(a.x, a.y + 32.0, a.w, 20.0), 13.0, 600, self.c.dim);
        self.center(sub, rect(a.x, a.y + 52.0, a.w, 18.0), 12.0, 400, self.c.faint);
    }
}

pub fn letter(p: &Painter, c: &Palette, name: &str, r: Rect) {
    p.fill(r, r.h * 0.26, c.track);
    let l: String = name.chars().next().unwrap_or('?').to_uppercase().collect();
    p.text(&l, r, Ui::style(r.h * 0.5, 600, c.dim, Align::Center));
}

/// Only add backing to transparent monochrome marks, never to full-colour tiles.
fn app_image(p: &Painter, c: &Palette, b: &Bitmap, r: Rect, opacity: f32) {
    if b.needs_backing(c.dark) {
        let col = if c.dark { Color::WHITE } else { smooth_core::color::rgb(0x243049) };
        p.fill(r, r.w * 0.26, col.alpha(0.96 * opacity));
        p.image_fit(b, r.inset(r.w * 0.10, r.h * 0.10), opacity);
    } else {
        p.image_fit(b, r, opacity);
    }
}

#[test]
fn dock_backs_only_low_contrast_marks() {
    let low_contrast = |px: &[u8], dark| Bitmap::new(2, 1, px.to_vec()).needs_backing(dark);
    let black = [0, 0, 0, 255, 0, 0, 0, 0];
    let white = [255, 255, 255, 255, 0, 0, 0, 0];
    assert!(low_contrast(&black, true) && !low_contrast(&black, false));
    assert!(low_contrast(&white, false) && !low_contrast(&white, true));
    assert!(!low_contrast(&[0, 80, 233, 255, 0, 0, 0, 0], true));
    let logo = Bitmap::new(2, 1, black.to_vec());
    for dark in [true, false, true, false] {
        assert_eq!(logo.needs_backing(dark), dark);
    }
    assert!(!Bitmap::new(1, 1, vec![0, 0, 0, 255]).needs_backing(true));
}

pub fn draw_sprite(p: &Painter, c: &Palette, d: &Drawn, r: Rect) {
    match d {
        Drawn::Tray(icon, badge, dark) => {
            app_image(p, c, icon, r, 1.);
            if let Some(tint) = badge {
                use smooth_core::color::rgb;
                let radius = (r.w * 0.27 * p.scale).round() * 0.5 / p.scale;
                let x = r.right() - radius;
                let y = r.bottom() - radius;
                p.circle(x, y, radius + 0.9, rgb(if *dark { 0x172134 } else { 0xffffff }).alpha(0.85));
                p.circle(x, y, radius, rgb(*tint));
            }
        }
        Drawn::Album(b) => {
            let radius = r.w * 0.235;
            p.image(b, r, radius, 1.);
            p.rim(r.inset(0.5, 0.5), radius - 0.5, 1. / p.scale, Color::WHITE.alpha(0.36));
        }
        Drawn::Icon(b, o) => app_image(p, c, b, r, *o),
        Drawn::Letter(n) => letter(p, c, n, r),
        Drawn::Dot(col) => p.fill(r, r.h / 2.0, *col),
        Drawn::Start => {
            use smooth_core::color::rgb;
            let size = (r.w.min(r.h) * 0.92 * p.scale).round();
            let gap = (size * 0.057).round().max(1.0);
            let pane = ((size - gap) * 0.5).round();
            let step = (pane + gap) / p.scale;
            let x = (r.cx() * p.scale - pane - gap * 0.5).round() / p.scale;
            let y = (r.cy() * p.scale - pane - gap * 0.5).round() / p.scale;
            for (dx, dy, a, b) in [(0., 0., 0x63d9ff, 0x22a4fa), (step, 0., 0x39bafb, 0x0b94f6), (0., step, 0x199dfe, 0x0075f0), (step, step, 0x0e87fa, 0x0055df)] {
                p.fill_gradient(rect(x + dx, y + dy, pane / p.scale, pane / p.scale), 0.65, &[(0.0, rgb(a)), (1.0, rgb(b))], false);
            }
        }
        Drawn::Module(icon) => {
            use smooth_core::color::rgb;
            let (top, bottom) = match *icon {
                g::FOLDER => (0xffbc51, 0xec7625),
                g::CPU => (0x54d6c9, 0x167fa8),
                _ => (0xb38bff, 0x6551df),
            };
            p.fill_gradient(r, r.w * 0.26, &[(0.0, rgb(top)), (1.0, rgb(bottom))], false);
            p.icon(*icon, r, r.w * 0.61, Color::WHITE);
        }
        Drawn::Settings => {
            p.fill_gradient(r, r.w * 0.26, &[(0.0, smooth_core::color::rgb(0xf2f5ff)), (1.0, smooth_core::color::rgb(0x95a3bb))], false);
            p.icon(g::SETTINGS, r, r.w * 0.72, smooth_core::color::rgb(0x283346));
        }
    }
}

pub fn mark(p: &Painter, r: Rect) {
    if let Some(b) = p.shared().asset("mark", || Some(Bitmap::new(128, 128, include_bytes!(concat!(env!("OUT_DIR"), "/mark.bgra")).to_vec()))) {
        p.image_fit(&b, r, 1.0);
    }
}

/// `1,5 GB` style, short.
pub fn bytes(n: u64) -> String {
    let n = n as f64;
    let (v, u) = match n {
        n if n >= 1e12 => (n / 1099511627776.0, "TB"),
        n if n >= 1e9 => (n / 1073741824.0, "GB"),
        n if n >= 1e6 => (n / 1048576.0, "MB"),
        _ => (n / 1024.0, "KB"),
    };
    let s = if v >= 100.0 || u == "KB" { format!("{v:.0}") } else { format!("{v:.1}") };
    format!("{} {}", if smooth_core::i18n::decimal_comma() { s.replace('.', ",") } else { s }, smooth_core::i18n::tr(u))
}
