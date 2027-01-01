// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! The bar: the islands and the pill at rest.
use super::finish::Tone;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, Count, Detail, DiskShows, Island};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{plural, span, tr};
use smooth_core::{rect, Rect};

pub const HEADER: f32 = 38.0;
pub const PAD: f32 = 7.0;
/// One resting height for every section of the dock.
pub fn height(st: &State) -> f32 {
    (st.cfg.bar.icon_size + 16.0).max(42.0)
}
pub fn slot(st: &State) -> f32 {
    (app_size(st) + 11.0).max(36.0)
}
fn app_size(st: &State) -> f32 {
    (st.cfg.bar.icon_size * 0.89).round().max(22.0)
}
fn tray_size(st: &State) -> f32 {
    (app_size(st) * 0.84).round().clamp(19.0, 34.0)
}
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let h = if i == Island::Status && st.cfg.bar.dual() { HEADER } else { height(st) };
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i, true);
    (f.x.ceil(), h)
}
pub fn completion(ui: &mut Ui) {
    let mut r = ui.p.area();
    let c = ui.c;
    ui.spot(r, "Codex 任务已完成，查看", 19.0, Act::ViewCodex);
    let link = r.cut_right(49.0);
    ui.p.fill(rect(link.x, 8.0, 1.0, link.h - 16.0), 0.5, c.line);
    ui.center("查看", link.offset(-2.0, 0.0), 12.5, 600, c.text);
    ui.p.icon(g::CHECK, r.cut_left(35.0).offset(2.0, 0.0), 14.0, c.good);
    ui.text("Codex 任务已完成", r, 13.0, 550, c.text);
}

pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    let sh = ui.p.shared();
    if !ui.styled() && !(i == Island::Status && st.cfg.bar.dual()) {
        let a = ui.p.area();
        let sheen = if c.dark { smooth_core::color::rgb(0xc6dcff) } else { Color::WHITE };
        let top = if c.dark { 0.085 } else { 0.15 };
        ui.p.fill_gradient(a, super::radius(&What::Island(i), a.h), &[(0., sheen.alpha(top)), (0.46, sheen.alpha(top * 0.46)), (1., sheen.alpha(top * 0.25))], false);
    }
    if i == Island::Pill && st.pill() == Pill::Media {
        let a = ui.p.area();
        let accent = music_color(st);
        let strength = if ui.styled() { 0.24 } else { 0.10 };
        ui.p.fill_gradient(a, super::radius(&What::Island(i), a.h), &[(0., accent.alpha(strength)), (0.6, accent.alpha(0.03)), (1., accent.alpha(0.0))], true);
    }
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        if i == Island::Pill {
            s.alt = match st.pill() {
                Pill::Idle => Control::Module(Page::Home).menu(),
                Pill::Media => Control::Media.menu(),
                Pill::Timer => Control::Clock.menu(),
                Pill::Volume => Control::Quick(Quick::Sound).menu(),
                Pill::Code | Pill::Toast => Control::Notifications.menu(),
                Pill::Next(..) => Control::Date.menu(),
                Pill::Shot => st.shot.map_or_else(|| Control::Clipboard.menu(), |shot| Act::Open(What::Menu(Menu::Stash(shot.id)))),
            };
        } else {
            s.alt = widget_menu(i);
        }
        s.detail = detail(st, i);
        s.take = st.shot.map(|s| s.id).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        // Without words on it, it says them when pointed at.
        s.tip = match i {
            Island::Ai if st.cfg.ai.detail == Detail::Rings => Some(s.detail.clone()),
            Island::ShowDesktop => Some(s.label.clone()),
            _ => None,
        };
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i, true);
}

/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Disk => s.disks.first().map_or(String::new(), |d| match st.cfg.bar.disk {
            DiskShows::Free => format!("{}: {}", d.letter, tr("{} free").replace("{}", &bytes(d.free))),
            DiskShows::Activity => format!("{}: {}", d.letter, tr("{} active").replace("{}", &percent(d.busy))),
        }),
        Island::Network => format!("{} {}, {} {}", tr("Download"), speed(s.down), tr("Upload"), speed(s.up)),
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(p, w)| format!("{} {}", p.name, percent(st.cfg.ai.shown(w.used / 100.0)))).collect();
            let what = if st.cfg.ai.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
            what + &all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (format!("{}: {}. {}", t.note.app, t.note.title, t.note.body), Act::NoteOpen(t.note.id))
            }
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(What::Player)),
            Pill::Next(start, title) => (title, Act::Day(Date::of(start))),
            Pill::Volume => ("音量".into(), Act::Toggle(What::Quick(Quick::Sound))),
            Pill::Timer => (tr("Timer").into(), Act::Toggle(What::Focus)),
            Pill::Idle => (tr("Home").into(), Act::Toggle(What::Home)),
        }),
        Island::Memory => Some((tr("Memory").into(), Act::Performance(1))),
        Island::Cpu => Some((tr("Processor").into(), Act::Performance(0))),
        Island::Disk => Some((tr("Disks").into(), Act::Performance(2))),
        Island::Network => Some((tr("Network").into(), Act::Performance(3))),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::ShowDesktop => Some((super::settings::island_name(i).into(), Act::ShowDesktop)),
        Island::Status | Island::Apps | Island::Tray | Island::Performance | Island::Workspace => None,
    }
}

/// The AI accounts on the bar, each with the limit that stands for it.
fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

pub fn percent(v: f32) -> String {
    smooth_core::i18n::percent((v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}{}", bytes(v as u64), tr("/s"))
}

fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    let s = &st.sound;
    match (s.volume * 100.0) as u32 {
        _ if s.muted => g::MUTE,
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

fn pinned_tray(st: &State) -> impl Iterator<Item = usize> + '_ {
    st.cfg.bar.tray_pins.iter().flat_map(|key| {
        // QQ instances can share the same executable and numeric icon ID.
        // Keep one persistent pin but route each visible button to its own window.
        let limit = if key.starts_with("app:qq:") || key.starts_with("app:qqnt:") { usize::MAX } else { 1 };
        st.tray.iter().enumerate().filter_map(move |(i, t)| (t.available() && t.pin_key == *key).then_some(i)).take(limit)
    })
}

#[test]
fn one_qq_pin_keeps_each_visible_account_with_its_own_target() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    for (index, key) in ["app:qq:3", "app:other:3", "app:qq:3", "app:other:3"].into_iter().enumerate() {
        let mut icon = smooth_platform::tray::Icon::default();
        icon.hwnd = index as isize + 1;
        icon.pin_key = key.into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
    }
    st.cfg.bar.tray_pins = vec!["app:qq:3".into(), "app:other:3".into()];
    assert_eq!(pinned_tray(&st).collect::<Vec<_>>(), [0, 2, 1]);
    st.tray[0].hidden = true;
    assert_eq!(pinned_tray(&st).collect::<Vec<_>>(), [2, 1]);
}

fn tray(f: &mut Flow, st: &State, ctx: Ctx) {
    let pins: Vec<_> = pinned_tray(st).collect();
    if pins.is_empty() {
        return;
    }
    let size = tray_size(st);
    let cell = size + 11.0;
    let slots = ((ctx.w * 0.18 / cell) as usize).max(2);
    let visible = if pins.len() > slots { slots - 1 } else { pins.len() };
    f.gap(7.0);
    for &i in &pins[..visible] {
        f.add(cell, |ui, r| super::quick::tray_icon(ui, i, r.center(cell, cell), size, true));
    }
    if visible < pins.len() {
        f.add(36.0, |ui, r| {
            ui.center(&format!("+{}", pins.len() - visible), r, 12.0, 600, ui.c.dim);
            ui.spot(r, tr("In the background"), 11.0, Act::Toggle(What::Quick(Quick::Tray)));
        });
    }
    f.gap(7.0);
}

pub(super) fn tool_icon(p: &smooth_compose::Painter, icon: char, ink: Color) {
    match icon {
        g::STASH => {
            p.fill(rect(6., 5., 18., 21.), 4., ink);
            p.fill(rect(8., 8., 14., 15.5), 2., Color::WHITE.alpha(0.91));
            p.fill(rect(10., 3., 10., 6.), 2., ink);
            p.fill(rect(12., 5., 6., 1.5), 0.75, Color::WHITE);
            for (y, w) in [(12., 10.), (15.5, 10.), (19., 6.)] {
                p.fill(rect(10., y, w, 1.55), 0.75, ink.mix(Color::BLACK, 0.19));
            }
        }
        g::FOCUS => {
            p.circle(15., 15., 11., ink.alpha(0.14));
            for (rad, width) in [(10., 2.2), (5.6, 1.8)] {
                p.arc(15., 15., rad, width, 0.2, 1., ink);
            }
            p.circle(15., 15., 2.6, ink);
            p.polygon((15., 15.), &[(-1., -0.5), (4.8, -6.3), (5.2, -9.8), (9., -13.), (9., -9.), (12.8, -9.), (9.5, -5.), (6.3, -4.8), (0.4, 1.)], ink);
        }
        _ => {
            for (i, y) in [8., 15., 22.].into_iter().enumerate() {
                p.fill(rect(12., y - 1., if i == 2 { 10. } else { 13. }, 2.2), 1.1, ink);
                if i == 0 {
                    p.circle(6.5, y, 4., ink);
                    p.polygon((6.5, y), &[(-2.8, 0.), (-1.8, -1.), (-0.6, 0.35), (1.9, -2.), (2.8, -1.), (-0.6, 2.35)], Color::WHITE);
                } else {
                    p.arc(6.5, y, 2.2, 1.6, 0., 1., ink);
                }
            }
        }
    }
}

fn workspace(f: &mut Flow, st: &State) {
    let cell = (f.h - 10.).clamp(32., 42.);
    f.gap(6.);
    for (icon, title, panel) in [(g::STASH, "剪贴板历史", What::Clips), (g::FOCUS, "专注计时", What::Focus), (g::TODO, "待办", What::Todos)] {
        f.add(cell, |ui, r| {
            let active = panel == What::Focus && st.timer.is_some();
            let paused = active && st.timer.as_ref().is_some_and(|t| t.paused.is_some());
            let ended = panel == What::Focus && st.finished_focus.is_some();
            let pending = if panel == What::Todos { st.todos.iter().filter(|t| !t.done).count() } else { 0 };
            let count = pending > 0;
            let c = ui.c;
            let hit = r.center(cell, cell);
            let styled = ui.styled();
            let ink = if styled {
                let tone = match panel {
                    What::Clips => Tone::Ocean,
                    What::Focus => Tone::Iris,
                    _ => Tone::Mint,
                };
                let fg = ui.ink(tone);
                let tile = hit.inset(4., 4.);
                let radius = tile.h * 0.31;
                if active {
                    ui.enamel(tile, radius, if paused { ui.ink(Tone::Amber) } else { fg });
                    c.solid
                } else {
                    ui.slab(tile, radius, c.card);
                    ui.p.fill_gradient(tile, radius, &[(0., fg.alpha(0.025)), (1., fg.alpha(0.19))], false);
                    fg
                }
            } else if active {
                ui.p.fill(hit.inset(2., 2.), 12., c.accent.alpha(0.16));
                c.accent
            } else {
                c.text
            };
            if styled && !active {
                let tile = hit.center(cell * 0.72, cell * 0.72);
                ui.p.scaled(tile, tile.w / 30., |p| tool_icon(p, icon, ink));
            } else {
                ui.p.icon(icon, hit, cell * 0.5, ink);
            }
            if ended || paused {
                let badge = rect(hit.right() - 15., hit.y, 15., 15.);
                ui.p.circle(badge.cx(), badge.cy(), 7.5, c.accent);
                ui.p.icon(if ended { g::CHECK } else { g::PAUSE }, badge, 9., c.on_accent);
            }
            if count {
                if styled {
                    ui.p.circle(hit.right() - 6., hit.y + 6., 4.7, c.solid);
                }
                ui.p.circle(hit.right() - 6., hit.y + 6., 3.2, c.accent);
            }
            let s = ui.spot(hit, title, 10., Act::Toggle(panel));
            s.tip = Some(if count {
                format!("待办 · {pending} 项未完成")
            } else if ended {
                tr("Focus is over").into()
            } else if paused {
                tr("Paused").into()
            } else {
                title.into()
            });
        });
    }
    f.gap(6.);
}

fn performance(f: &mut Flow, st: &State) {
    use crate::manager::{COLORS, METRICS};
    let c = f.c;
    f.gap(5.);
    for (i, light) in [(0, 0x76daff), (1, 0xbfaaff), (4, 0xff96bb)] {
        f.add(77., |ui, r| {
            let label = METRICS[i];
            let now = st.performance.back().and_then(|s| s.v[i]).filter(|v| v.is_finite());
            let v = now.map_or_else(|| "—".to_owned(), |n| format!("{:.0}%", n.clamp(0., 100.)));
            let text = format!("{label} {v}  ·  打开性能监控");
            let spot = ui.spot(r.inset(0., 3.), label, 10., Act::Performance(i));
            spot.detail = v.clone();
            spot.tip = Some(text);
            if ui.styled() {
                let color = ui.ink(match i {
                    0 => Tone::Ocean,
                    1 => Tone::Iris,
                    _ => Tone::Rose,
                });
                let plate = r.inset(1.5, 4.);
                ui.p.fill(plate, 10., c.card);
                ui.p.fill_gradient(plate, 10., &[(0., color.alpha(0.018)), (1., color.alpha(if c.dark { 0.14 } else { 0.095 }))], false);
            } else if i != 0 {
                ui.p.fill(rect(r.x, r.cy() - 10., 1., 20.), 0.5, c.text.alpha(0.16));
            }
            let tint = smooth_core::color::rgb(if c.dark { light } else { COLORS[i] });
            let mut a = r.inset(6., (r.h * 0.14).round());
            let mut label_area = a.cut_top(17.);
            let ink = if ui.styled() {
                ui.ink(match i {
                    0 => Tone::Ocean,
                    1 => Tone::Iris,
                    _ => Tone::Rose,
                })
            } else {
                c.text.alpha(0.83)
            };
            ui.text(label, label_area.cut_left(27.), 10.7, 600, ink);
            ui.right(&v, label_area, 11.8, 650, c.text);
            a.cut_top(2.);
            if ui.styled() {
                a = a.inset(2., 1.);
            }
            let mut chart = [0.; 24];
            let mut count = 0;
            for (slot, sample) in chart.iter_mut().rev().zip(st.performance.iter().rev()) {
                let Some(value) = sample.v[i].filter(|v| v.is_finite()) else { break };
                *slot = (value / 100.).clamp(0., 1.);
                count += 1;
            }
            match count {
                0 => ui.p.fill(rect(a.x, a.cy(), a.w, 1.), 0.5, c.line),
                1 => ui.p.circle(a.right() - 1., a.bottom() - chart[23] * a.h, 1.45, tint),
                _ => {
                    let left = (24 - count) as f32 * a.w / 23.;
                    a.cut_left(left);
                    ui.p.chart(a, &chart[24 - count..], 1.5, tint, ui.styled() || i != 1);
                    if ui.styled() {
                        let y = a.bottom() - chart[23] * a.h;
                        ui.p.circle(a.right(), y, 3.2, c.solid);
                        ui.p.circle(a.right(), y, 2.25, tint);
                    }
                }
            }
        });
    }
    f.gap(5.);
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island, header: bool) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st, ctx),
        Island::Performance => return performance(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Tray => return tray(f, st, ctx),
        Island::Workspace => return workspace(f, st),
        Island::ShowDesktop => return f.add(height(st), |ui, r| ui.p.icon(g::SCREEN, r, 18.0, c.text)),
        Island::Status => {
            f.gap(6.0);
            let chunk = |f: &mut Flow, label: &str, detail: String, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(9.0);
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.detail = detail;
                }
            };
            if header && st.cfg.bar.dual() {
                let mut tail = Flow { ui: None, sh: f.sh, c: f.c, x: 0.0, h: f.h };
                island(&mut tail, st, ctx, i, false);
                let left = ctx.w - 2.0 * crate::layout::MARGIN - tail.x + 6.0;
                if left > 120.0 {
                    chunk(f, "桌面外观", String::new(), Act::Open(What::Settings(Page::Desktop)), &mut |f| {
                        f.add(24.0, |ui, r| crate::ui::mark(ui.p, r.center(21.0, 21.0)));
                        f.gap(7.0);
                        f.text("Aether", 14.0, 650, c.text);
                    });
                }
                for (name, act) in [("桌面", Act::ShowDesktop), ("开始", Act::Toggle(What::Start)), ("主页", Act::Toggle(What::Home)), ("窗口", Act::Toggle(What::Switcher))] {
                    if f.x + 55.0 <= left {
                        chunk(f, name, String::new(), act, &mut |f| f.text(name, 13.0, 500, c.text));
                    }
                }
                for (_, name, page, _) in dock_tools(st).filter(|_| st.cfg.bar.tools) {
                    if f.x + 86.0 <= left {
                        chunk(f, name, String::new(), crate::aether::target(page), &mut |f| f.text(name, 13.0, 500, c.text));
                    }
                }
                f.x = f.x.max(left);
            }
            if let Some(w) = &st.weather {
                chunk(f, tr("Weather"), degrees(st, w.temp), Act::Toggle(What::Weather), &mut |f| {
                    if st.cfg.look.finish != smooth_core::config::Finish::Classic {
                        f.add(23., |ui, r| super::forecast::symbol(ui, r.center(22., 22.), w.sky, w.day));
                    } else {
                        f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
                    }
                    f.gap(5.0);
                    f.text(&degrees(st, w.temp), 13.0, 600, c.text);
                });
            }
            let compact = ctx.w < 920.0;
            let glyph = if st.cfg.bar.dual() || compact { 17.0 } else { (app_size(st) * 0.69).round().clamp(17.0, 24.0) };
            let cell = glyph + 9.0;
            let scale = glyph / 16.0;
            f.add(cell, |ui, r| {
                ui.p.icon(g::UP, r, glyph * 0.78, c.text);
                let s = ui.spot(r, "系统托盘", 10.0, Act::Toggle(What::Quick(Quick::Tray)));
                s.tip = Some("系统托盘 · 右键设置".into());
            });
            if st.cfg.bar.input_indicator {
                let input = &st.indicator;
                let selected = input.selected();
                let narrow = ctx.w < 920.;
                f.add(if narrow { 43. } else { 76. }, |ui, r| {
                    let mut a = r.inset(2., 0.);
                    let arrow = a.cut_right(14.);
                    ui.p.icon(g::DOWN, arrow, 9., c.dim);
                    if !narrow {
                        let name = selected.map_or("键盘", |p| p.short.as_str());
                        ui.center(name, a.cut_left(32.), 12., 550, c.text);
                    }
                    let badge = a.center(23., 21.);
                    ui.p.fill(badge, 6., if ui.styled() { c.accent.alpha(0.145) } else { c.text.alpha(0.105) });
                    ui.center(input.mode, badge, if input.mode.len() == 2 { 11. } else { 13. }, 600, if ui.styled() { ui.ink(Tone::Ocean) } else { c.text });
                    let s = ui.spot(r, "切换输入法", 9., Act::Open(What::Menu(Menu::Input)));
                    s.detail = format!("{} · {}", selected.map_or("Windows 输入法", |p| p.name.as_str()), input.mode);
                    s.tip = Some(format!("{} · 单击选择输入法或中英文 · 中键轮换 · 右键设置", s.detail));
                    s.alt = Act::Url("ms-settings:regionlanguage".into());
                });
            }
            for (apps, icon, tint, label, uri, control) in [
                (&st.in_use.microphone, g::MIC, c.warn, "麦克风正在使用", "ms-settings:privacy-microphone", Control::Microphone),
                (&st.in_use.camera, g::CAMERA, c.good, "相机正在使用", "ms-settings:privacy-webcam", Control::Camera),
            ] {
                if !apps.is_empty() {
                    f.add(cell, |ui, r| {
                        ui.p.icon(icon, r, glyph * 0.87, tint);
                        let s = ui.spot(r, label, 10., Act::Url(uri.into()));
                        s.detail = apps.iter().take(4).map(|x| st.app_name(x)).collect::<Vec<_>>().join("、");
                        s.tip = Some(format!("{label} · {}", s.detail));
                        s.alt = control.menu();
                    });
                }
            }
            if !compact {
                f.add(cell, |ui, r| {
                    ui.p.icon(net_glyph(st), r, glyph, if st.net.online { c.text } else { c.dim });
                    let target = if st.net.wifi.is_some() && (st.net.wireless || st.net.name.is_empty()) { Quick::Wifi } else { Quick::Main };
                    let s = ui.spot(r, tr("Network"), 10.0, Act::Toggle(What::Quick(target)));
                    s.detail = st.net.name.clone();
                    s.alt = Control::Network.menu();
                });
            }
            f.add(cell, |ui, r| {
                ui.p.icon(volume_glyph(st), r, glyph, if st.sound.muted { c.dim } else { c.text });
                let s = ui.spot(r, "音量", 10.0, Act::Toggle(What::Quick(Quick::Sound)));
                s.detail = if st.sound.muted { format!("{} · {}", tr("Muted"), percent(st.sound.volume)) } else { percent(st.sound.volume) };
                s.tip = Some(format!("{} · {}", tr("Volume"), s.detail));
            });
            if let Some(b) = &st.battery {
                f.add(cell, |ui, r| {
                    ui.p.icon(battery_glyph(b), r, glyph + 2.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
                    ui.spot(r, "电源", 10.0, Act::Toggle(What::Quick(Quick::Power))).tip = Some(smooth_core::i18n::percent(b.percent));
                });
            }
            f.add(cell, |ui, r| {
                for (dy, dx) in [(-4.0, 3.0), (4.0, -3.0)] {
                    let y = r.cy() + dy * scale;
                    ui.p.fill(rect(r.cx() - 7.0 * scale, y - 0.6 * scale, 14.0 * scale, 1.2 * scale), 0.6, c.text);
                    ui.p.circle(r.cx() + dx * scale, y, 2.0 * scale, c.text);
                }
                let s = ui.spot(r, "控制中心", 10.0, Act::Toggle(What::Quick(Quick::Main)));
                s.tip = Some("控制中心 · 右键查看系统选项".into());
            });
            if !st.cfg.bar.tools || st.cfg.bar.dual() || compact {
                f.add(cell, |ui, r| {
                    ui.p.icon(g::SETTINGS, r, glyph, c.text);
                    ui.spot(r, "桌面外观", 10.0, Act::Open(What::Settings(Page::Desktop)));
                });
            }
            f.add(9.0, |ui, r| ui.p.fill(r.center(1.0, 20.0), 0.5, c.text.alpha(0.16)));
            let clock = st.clock(minutes(st.now));
            let date = format!("{}月{}日", day.m, day.d);
            let dw = f.sh.measure(&date, 11.0, 450, None).0;
            let tw = f.sh.measure(&clock, 13.0, 650, None).0;
            let sheet = !st.cfg.bar.dual() && ctx.w >= 1280. && st.cfg.look.finish != smooth_core::config::Finish::Classic && smooth_core::i18n::tag().starts_with("zh");
            let width = if sheet { tw.ceil().max(46.) + 42. } else { (tw.max(dw).ceil() + 10.).max(62.) };
            f.add(width, |ui, r| {
                if ui.styled() {
                    ui.slab(r.center(r.w, (r.h - 10.).clamp(34., 44.)), 11., c.card);
                }
                let mut line = r;
                if sheet {
                    let leaf = line.cut_left(36.).center(26., 30.);
                    ui.p.fill(leaf.offset(0., 1.), 6., Color::BLACK.alpha(0.11));
                    ui.p.fill(leaf, 6., Color::WHITE);
                    let top = rect(leaf.x, leaf.y, leaf.w, 12.);
                    let ink = smooth_core::color::rgb(if day.weekday() >= 5 { 0xc63159 } else { 0x375cc5 });
                    ui.p.fill(top, 5., ink);
                    ui.p.fill(rect(top.x, top.y + 6., top.w, 6.), 0., ink);
                    ui.center(&format!("{}月", day.m), top, 9., 650, Color::WHITE);
                    ui.center(&day.d.to_string(), rect(leaf.x, leaf.y + 11., leaf.w, 18.5), 13., 700, smooth_core::color::rgb(0x152340));
                    line.cut_right(4.);
                }
                ui.center(&clock, rect(line.x, line.cy() - 16.5, line.w, 18.0), 13.0, 650, c.text);
                ui.center(if sheet { smooth_core::i18n::weekday(day.weekday()) } else { &date }, rect(line.x, line.cy() + 0.5, line.w, 16.0), 11.0, 450, c.dim);
                let s = ui.spot(r, "日历与日程", 11.0, Act::Toggle(What::Calendar));
                s.detail = smooth_core::i18n::long_date(day);
                s.alt = Control::Date.menu();
            });
            f.gap(6.0);
            return;
        }
        _ => {}
    }
    f.gap(10.0);
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            gauge(f, v, g::MEMORY);
            f.gap(8.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            f.gap(6.0);
            f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
        }
        Island::Cpu => {
            let v = st.stats.cpu;
            f.icon(g::CPU, 15.0, c.dim);
            f.gap(7.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            f.gap(8.0);
            f.add(52.0, |ui, r| {
                let mut h: Vec<f32> = st.cpu.iter().copied().collect();
                while h.len() < 30 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(rect(r.x, 11.0, r.w, r.h - 22.0), &h[h.len() - 30..], 1.6, load_color(&c, v), true);
            });
        }
        Island::Disk => {
            let d = st.stats.disks.first().cloned().unwrap_or_default();
            match st.cfg.bar.disk {
                DiskShows::Free => {
                    let v = if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 };
                    gauge(f, v, g::DISK);
                    f.gap(8.0);
                    f.text(&bytes(d.free), 13.0, 600, c.text);
                    f.gap(5.0);
                    f.text(tr("free"), 12.5, 400, c.dim);
                }
                DiskShows::Activity => {
                    gauge(f, d.busy, g::DISK);
                    f.gap(8.0);
                    f.sized(&percent(d.busy), "88%", 13.0, 600, c.text);
                }
            }
        }
        Island::Network => {
            for (glyph, v) in [('↓', st.stats.down), ('↑', st.stats.up)] {
                f.text(&glyph.to_string(), 13.0, 600, c.accent);
                f.gap(4.0);
                f.sized(&speed(v), "88.8 MB/s", 12.5, 400, c.text);
                f.gap(if glyph == '↓' { 8.0 } else { 0.0 });
            }
        }
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            if cfg.detail == Detail::Rings && on_bar(st).next().is_some() {
                // One small thing, quiet until a limit is nearly used up. The rest is a click away.
                f.x = (f.h - 24.0) / 2.0;
                f.add(24.0, |ui, r| {
                    for (i, (_, w)) in on_bar(st).take(3).enumerate() {
                        let v = w.used / 100.0;
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
                    }
                });
                f.x += (f.h - 24.0) / 2.0;
                return;
            }
            for (p, w) in on_bar(st) {
                let v = w.used / 100.0;
                let shown = cfg.shown(v);
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, load_color(&c, v), load_track(&c, v)));
                f.gap(7.0);
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), "88%", 13.0, 600, c.text);
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or_else(|| "—".to_string(), |d| d.2.to_string());
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today, 13.0, 600, c.text);
            f.gap(5.0);
            f.text(tr("today"), 12.5, 400, c.dim);
            f.gap(9.0);
            for i in (0..7).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, 3) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&if st.cfg.bar.usage { span(st.screen.total(day)) } else { "记录未开启".into() }, 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(14.0);
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

fn dock_tools(st: &State) -> impl Iterator<Item = (&'static str, &'static str, Page, char)> + '_ {
    crate::aether::TOOLS.into_iter().filter(|(key, _, _, _)| st.cfg.bar.tool_pins.iter().any(|p| p == key))
}
pub fn tools_width(st: &State) -> f32 {
    if !st.cfg.bar.tools {
        return 0.0;
    }
    let count = dock_tools(st).count() + 1;
    9.0 + slot(st) * count as f32
}
fn running_mark(slot: Rect, scale: f32, active: bool, multiple: bool) -> Rect {
    let h = (3.5 * scale).round();
    let w = if active {
        (11. * scale).round()
    } else if multiple {
        (7. * scale).round()
    } else {
        h
    };
    let x = (slot.cx() * scale - 0.5 * w).round();
    let y = ((slot.bottom() - 4.5) * scale - 0.5 * h).round();
    rect(x / scale, y / scale, w / scale, h / scale)
}

#[test]
fn running_marks_align_on_fractional_displays() {
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        for size in [22., 32., 43., 56.] {
            let slot = rect(3.2, 0., size + 11., size + 16.);
            let dot = running_mark(slot, scale, false, false);
            let group = running_mark(slot, scale, false, true);
            let active = running_mark(slot, scale, true, true);
            assert!(dot.w == dot.h && dot.w < group.w && group.w < active.w);
            for mark in [dot, group, active] {
                assert!((mark.cx() - slot.cx()).abs() * scale <= 0.501);
                assert!(mark.y >= slot.cy() + size * 0.5 && mark.bottom() < slot.bottom());
                for value in [mark.x, mark.y, mark.w, mark.h] {
                    assert!((value * scale - (value * scale).round()).abs() < 0.001);
                }
            }
        }
    }
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let icon = app_size(st);
    let cell = slot(st);
    let image = |r: Rect, scale: f32| super::quick::icon_target(r.offset(0., -1.), icon, scale);
    f.gap(PAD);
    f.add(cell, |ui, r| {
        ui.out.sprites.push(Sprite { key: START.into(), r: image(r, ui.p.scale), draw: Drawn::Start, magnify: true });
        let s = ui.spot(r, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Control::Start.menu();
        s.pic = Some(START.into());
        s.tip = Some(tr("Start").into());
    });
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(cell, |ui, r| {
            let name = st.app_name(&t.id);
            let on = t.windows.contains(&st.active);
            let alert = st.alert(t);
            if ui.styled() && (on || alert) {
                let plate = r.inset(1., 4.);
                ui.slab(plate, 12., c.card);
                let accent = if alert { c.warn } else { c.accent };
                ui.p.fill_gradient(plate, 12., &[(0., accent.alpha(0.02)), (1., accent.alpha(if alert { 0.37 } else { 0.22 }))], false);
                ui.p.stroke(plate, 12., 1. / ui.p.scale, accent.alpha(0.29));
            }
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows")) };
            let s = ui.spot(r, &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
            s.tip = Some(name.clone());
            s.drag = Some(t.id.clone());
            s.pic = s.drag.clone();
            let icon = image(r, ui.p.scale);
            let key = st.cfg.bar.icons.get(&t.id).unwrap_or(&t.id);
            let draw = match ui.st.icon(key) {
                Some(b) => Drawn::Icon(b, 1.0),
                None => Drawn::Letter(name),
            };
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if !t.windows.is_empty() {
                let mark = running_mark(r, ui.p.scale, on, alert || t.windows.len() > 1);
                let col = if alert {
                    c.warn
                } else if on {
                    if c.dark {
                        c.accent.mix(Color::WHITE, 0.32)
                    } else {
                        c.accent
                    }
                } else {
                    c.text.alpha(if c.dark { 0.76 } else { 0.62 })
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: mark, draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() {
        f.add(cell, |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r, tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    if ctx.tools {
        f.add(9.0, |ui, r| ui.p.fill(r.center(1.0, r.h * 0.5), 0.5, c.text.alpha(0.22)));
        for (id, name, page, glyph) in dock_tools(st) {
            f.add(cell, |ui, r| {
                let key = format!("tool:{id}");
                ui.out.sprites.push(Sprite { key: key.clone(), r: image(r, ui.p.scale), draw: Drawn::Module(glyph), magnify: true });
                let s = ui.spot(r, name, 11.0, crate::aether::target(page));
                s.pic = Some(key);
                s.tip = Some(name.into());
                s.alt = Control::Module(page).menu();
            });
        }
        f.add(cell, |ui, r| {
            ui.out.sprites.push(Sprite { key: "tool:settings".into(), r: image(r, ui.p.scale), draw: Drawn::Settings, magnify: true });
            let s = ui.spot(r, "桌面设置", 11.0, Act::Open(What::Settings(Page::Desktop)));
            s.pic = Some("tool:settings".into());
            s.tip = Some("桌面设置".into());
            s.alt = Act::Open(What::Menu(Menu::Bar));
        });
    }
    f.gap(PAD);
}

pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let w = (SHOT_H * p.w as f32 / p.h.max(1) as f32).clamp(SHOT_H, 64.0).round();
    Some(rect(SHOT_GAP, (height(st) - SHOT_H) / 2.0, w, SHOT_H))
}

// Includes room for the composited marquee's leading feather.
const MEDIA_GAP: f32 = 8. + smooth_compose::parts::MARQUEE_FEATHER;

fn pill(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    match st.pill() {
        Pill::Idle => {
            f.gap(8.0);
            let badge = app_size(st).clamp(24.0, 32.0);
            f.add(badge, |ui, r| {
                let a = r.center(badge, badge);
                ui.p.fill_gradient(a, 9.0, &[(0.0, smooth_core::color::rgb(0x9984ff)), (1.0, smooth_core::color::rgb(0x3978e8))], false);
                ui.p.icon(g::HOME, a, 15.0, Color::WHITE);
            });
            f.gap(9.0);
            f.text("Aether 主页", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(10.);
            f.add(30., |ui, r| {
                let art = r.center(30., 30.);
                if let Some((_, cover, _)) = &st.cover {
                    ui.p.image(cover, art, 9., 1.);
                    ui.p.stroke(art, 9., 1., c.text.alpha(0.12));
                } else {
                    // Application icons have their own silhouette. No album backing or record.
                    ui.picture(&IconRef::App(t.app.clone()), art);
                }
            });
            f.gap(MEDIA_GAP);
            let motion = st.look.animations && !st.background_game;
            let animate = motion && t.playing;
            let lyrics = st.cfg.home.lyrics && st.lyrics.ready();
            let shown = if lyrics {
                if ctx.w < 1000. {
                    126.
                } else {
                    190.
                }
            } else {
                let w = f.sh.measure(&t.title, 13., 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.;
                w.clamp(78.0, if f.h < 43. { 126.0 } else { 152.0 })
            };
            f.add(shown, |ui, r| {
                if lyrics {
                    if let Some(frame) = st.lyrics.display(t) {
                        let two = st.cfg.home.lyrics_two_lines;
                        let mut a = if two { rect(r.x, r.cy() - 17., r.w, 18.) } else { r };
                        let fade = if animate && frame.highlight.is_none() { frame.fade } else { 1. };
                        a.y += (1. - fade) * 2.;
                        let style = Ui::style(13., 600, c.dim.mix(c.text, fade), Align::Left);
                        if let Some(prefix) = frame.highlight {
                            let finish = ui.p.measure(prefix, 13., 600);
                            let width = if motion {
                                let start = ui.p.measure(frame.before, 13., 600);
                                start + (finish - start) * frame.progress
                            } else {
                                finish
                            };
                            let full = ui.p.measure(frame.text, 13., 600);
                            if ui.composite && animate && full < 2600. {
                                ui.out.sweep = Some(crate::surface::Sweep {
                                    area: a,
                                    text: frame.text.into(),
                                    full: full + 4.,
                                    width,
                                    finish,
                                    ms: (frame.remaining_ms as f64 / t.rate) as u64,
                                    style,
                                    dim: c.dim,
                                    fade: frame.fade,
                                });
                            } else {
                                let shift = (width - a.w * 0.8).clamp(0., (full - a.w + 2.).max(0.));
                                let row = rect(a.x - shift, a.y, full + 4., a.h);
                                ui.p.clip(a);
                                ui.text(frame.text, row, 13., 600, c.dim);
                                if width > 0. {
                                    ui.p.clip(rect(row.x, row.y, width, row.h));
                                    ui.p.text(frame.text, row, style);
                                    ui.p.unclip();
                                }
                                ui.p.unclip();
                            }
                        } else if ui.p.measure(frame.text, 13., 600) > a.w && st.cfg.look.marquee && animate {
                            ui.out.marquee = Some((a, frame.text.to_owned(), style));
                        } else {
                            ui.p.text(frame.text, a, style);
                        }
                        if two {
                            ui.text(frame.next, rect(r.x, r.cy() + 1., r.w, 16.), 11.5, 400, c.dim);
                        }
                        return;
                    }
                }
                let full = ui.p.measure(&t.title, 13.0, 600);
                let sub = if lyrics && st.lyrics.needs_alignment(t) { "等待切歌或本地校时" } else { t.artist.as_str() };
                let (title, artist) = if sub.is_empty() { (r, None) } else { (rect(r.x, r.cy() - 17.0, r.w, 18.0), Some(rect(r.x, r.cy() + 1.0, r.w, 16.0))) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && animate {
                    ui.out.marquee = Some((title, t.title.clone(), style));
                } else {
                    ui.p.text(&t.title, title, style);
                }
                if let Some(a) = artist {
                    ui.text(sub, a, 11.5, 400, c.dim);
                }
            });
            f.gap(6.0);
            f.add(36.0, |ui, r| {
                if ui.styled() && t.can_toggle {
                    let d = (r.h - 8.).min(34.);
                    ui.slab(r.center(d, d), d * 0.5, c.card);
                }
                if animate {
                    let tint = music_color(st);
                    ui.out.wave = Some((r.center(26.0, 20.0), if ui.styled() { tint.mix(c.text, 0.25) } else { tint }));
                } else if t.can_toggle {
                    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, r, 14.0, c.text);
                }
                if !t.can_toggle {
                    return;
                }
                let label = if t.playing { tr("Pause") } else { tr("Play") };
                let spot = ui.spot(r, label, 12.0, Act::Media(smooth_platform::media::Cmd::Toggle));
                spot.tip = Some(label.into());
            });
            f.gap(7.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                let ink = if ui.styled() { ui.ink(if t.paused.is_some() { Tone::Amber } else { Tone::Iris }) } else { c.accent };
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, ink, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, if ui.styled() { ink } else { c.dim });
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                if ui.styled() {
                    ui.slab(r, 15., c.card);
                }
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            f.gap(16.0);
            f.add(32.0, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
                Some(picked) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
                None => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(13.0);
            let body = n.body.replace('\n', " · ");
            let w = f.sh.measure(&n.title, 13.5, 600, None).0.max(f.sh.measure(&body, 12.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(if n.title.is_empty() { &n.app } else { &n.title }, rect(r.x, r.cy() - 19.0, r.w, 20.0), 13.5, 600, c.text);
                ui.text(if body.is_empty() { &n.app } else { &body }, rect(r.x, r.cy() + 1.0, r.w, 18.0), 12.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(title, rect(r.x, r.cy() - 17.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(sub, rect(r.x, r.cy() + 1.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                if ui.styled() {
                    let end = ui.ink(Tone::Mint);
                    let v = v.clamp(0., 1.) * 22.;
                    for i in 0..22 {
                        let x = i as f32;
                        let part = (v - x).clamp(0., 1.);
                        let bar = rect(r.x + x * 6., r.cy() - 7., 4., 14.);
                        ui.p.fill(bar, 2., c.track);
                        if part > 0. {
                            ui.p.fill(bar, 2., c.accent.mix(end, x / 21.).alpha(part));
                        }
                    }
                    return;
                }
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Next(start, title) => {
            let min = (start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { tr("in {}").replace("{}", &format!("{min} {}", tr("min"))) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&tr("Code from {}").replace("{}", &k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn show_desktop_is_a_button_without_a_panel() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let st = State::new(Default::default(), look);
        assert!(matches!(whole(&st, Island::ShowDesktop), Some((_, Act::ShowDesktop))));
    }

    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
