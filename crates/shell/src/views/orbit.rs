// Aether Desktop contributors, 2027-01-01. GPL-3.0-only.
//! Primary-monitor activity surface. Artwork and the spectrum travel with its frame.
use crate::state::*;
use crate::ui::*;
use smooth_core::{
    color::{rgb, Color},
    date::{countdown, minutes},
    rect, Rect,
};
use smooth_platform::media::{Clock, Cmd, Track};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Media,
    Volume,
    Timer,
    Clock,
}

fn mode(st: &State, open: bool) -> Mode {
    if !open && st.volume_until.is_some_and(|end| end > Instant::now()) {
        Mode::Volume
    } else if !open && st.timer.is_some() {
        Mode::Timer
    } else if !(open && st.orbit_tools) && st.cfg.home.media && st.track.is_some() {
        Mode::Media
    } else if st.timer.is_some() {
        Mode::Timer
    } else {
        Mode::Clock
    }
}
pub(super) fn key(st: &State, open: bool) -> String {
    format!("orbit-{open}-{:?}", mode(st, open))
}
pub fn size(st: &State, open: bool, width: f32) -> (f32, f32) {
    if open {
        return (382f32.min(width - 16.), if mode(st, true) == Mode::Media { 184. } else { 168. });
    }
    (
        match mode(st, false) {
            Mode::Media => 232.,
            Mode::Volume => 212.,
            Mode::Timer => 164.,
            Mode::Clock => 170.,
        },
        40.,
    )
}
fn ink(st: &State, m: Mode) -> Color {
    match m {
        Mode::Media => st.cover.as_ref().and_then(|c| c.2).map(|v| v.mix(Color::WHITE, 0.36)).unwrap_or(rgb(0x86eadc)),
        Mode::Volume => rgb(0x91baff),
        Mode::Timer => rgb(0xffb477),
        Mode::Clock => rgb(0xbcb1ff),
    }
}
fn shell(ui: &Ui, r: Rect, accent: Color, open: bool) {
    let q = if open { 32. } else { r.h / 2. };
    let black = rgb(0x08090c);
    ui.p.fill_gradient(r, q, &[(0., black.mix(accent, if open { 0.23 } else { 0.12 })), (0.52, black.mix(accent, 0.035)), (1., rgb(0x0a0b10))], true);
    ui.p.fill_gradient(r, q, &[(0., Color::WHITE.alpha(0.046)), (0.34, Color::BLACK.alpha(0.0)), (1., Color::BLACK.alpha(0.58))], false);
    ui.p.rim(r.inset(0.55, 0.55), q - 0.55, 1. / ui.p.scale, Color::WHITE.alpha(0.24));
}
fn signal(ui: &Ui, r: Rect, ink: Color) {
    for (i, h) in [6., 14., 21., 11., 7.].into_iter().enumerate() {
        ui.p.fill(rect(r.cx() - 13. + i as f32 * 5.5, r.cy() - h * 0.5, 3.5, h), 1.75, ink);
    }
}
pub(super) fn preview(ui: &Ui, r: Rect) {
    shell(ui, r, rgb(0x9cdfff), false);
    signal(ui, rect(r.right() - 42., r.y, 32., r.h), rgb(0x6dead4));
    let a = rect(r.x + 7., r.cy() - 11., 22., 22.);
    ui.p.fill_gradient(a, 6., &[(0., rgb(0xffb084)), (0.58, rgb(0xb875ef)), (1., rgb(0x3a498a))], false);
    ui.p.circle(a.cx() + 2., a.cy() - 2., 4., Color::WHITE.alpha(0.89));
    ui.center("Aether", r.offset(-4., 0.), 13., 650, Color::WHITE);
}
fn button(ui: &mut Ui, r: Rect, glyph: char, text: &str, act: Act, ink: Color, size: f32) {
    ui.p.icon(glyph, r, size, ink);
    ui.spot(r, text, r.h * 0.5, act).tip = Some(text.into());
}
fn album(ui: &mut Ui, t: &Track, r: Rect) {
    let draw = if let Some((_, art, _)) = &ui.st.cover {
        Drawn::Album(art.clone())
    } else if let Some(icon) = ui.st.icon(&t.app) {
        Drawn::Icon(icon, 1.)
    } else {
        ui.p.fill(r, r.h * 0.25, Color::WHITE.alpha(0.12));
        ui.p.icon(g::HEADPHONES, r, r.h * 0.54, Color::WHITE);
        return;
    };
    ui.out.sprites.push(Sprite { key: "orbit-art".into(), draw, r, magnify: false });
}
fn music(ui: &mut Ui, t: &Track, open: bool, accent: Color) {
    let a = ui.p.area();
    let white = Color::WHITE;
    let dim = white.alpha(0.68);
    let mut top = if open { rect(20., 20., a.w - 40., 62.) } else { a.inset(7., 6.) };
    let art = top.cut_left(top.h);
    album(ui, t, art);
    top.cut_left(if open { 15. } else { 10. });
    let right = top.cut_right(if open { 43. } else { 38. });
    let wave = right.center(27., if open { 25. } else { 20. });
    if t.playing && ui.st.look.animations && !ui.st.background_game {
        ui.out.wave = Some((wave, accent));
    } else if t.playing {
        signal(ui, wave, accent)
    } else {
        ui.p.icon(g::PAUSE, wave, 14., accent);
    }
    top.cut_right(5.);
    if !open {
        ui.text(&t.title, top, 13., 600, white);
        return;
    }
    ui.spot(art, "打开播放器", 14., Act::Open(What::Player));
    ui.text(&t.title, rect(top.x, top.y + 6., top.w, 27.), 17., 650, white);
    ui.text(if t.artist.is_empty() { "媒体播放" } else { &t.artist }, rect(top.x, top.y + 34., top.w, 20.), 13., 450, dim);
    let mut line = rect(22., 90., a.w - 44., 25.);
    if t.duration.is_finite() && t.duration > 0. {
        let now = t.now();
        let known = t.clock != Clock::Missing || t.scrubbing;
        let spent = match t.clock {
            Clock::Missing if !t.scrubbing => "–:––".to_owned(),
            Clock::Estimated if !t.scrubbing => format!("≈{}", countdown(now as i64)),
            _ => countdown(now as i64),
        };
        let end = countdown(t.duration as i64);
        let w = ui.p.measure(&end, 11.5, 500).max(ui.p.measure(&spent, 11.5, 500)).ceil() + 10.;
        ui.text(&spent, line.cut_left(w), 11.5, 500, dim);
        ui.right(&end, line.cut_right(w), 11.5, 500, dim);
        let v = if known { (now / t.duration).clamp(0., 1.) as f32 } else { 0. };
        let rail = line.center(line.w, 4.);
        ui.p.fill(rail, 2., white.alpha(0.17));
        if v > 0. {
            ui.p.fill_gradient(rect(rail.x, rail.y, rail.w * v, 4.), 2., &[(0., accent), (1., white)], true);
        }
        if t.can_seek && known {
            ui.p.circle(rail.x + rail.w * v, rail.cy(), if t.scrubbing { 6. } else { 3.5 }, white);
            let s = ui.spot(line, "播放进度", 0., Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
    } else {
        ui.p.fill(line.center(line.w, 1.), 0.5, white.alpha(0.12));
    }
    let mid = rect(19., 121., a.w - 38., 46.);
    button(ui, rect(mid.x, mid.y, 40., 46.), g::APPS, "快捷工具", Act::OrbitTools(true), dim, 17.);
    button(ui, rect(mid.right() - 40., mid.y, 40., 46.), super::bar::volume_glyph(ui.st), "声音", Act::Open(What::Quick(Quick::Sound)), dim, 18.);
    for (dx, enabled, icon, label, cmd) in [
        (-62., t.can_prev, g::PREV, "上一首", Cmd::Prev),
        (0., t.can_toggle, if t.playing { g::PAUSE } else { g::PLAY }, if t.playing { "暂停" } else { "播放" }, Cmd::Toggle),
        (62., t.can_next, g::NEXT, "下一首", Cmd::Next),
    ] {
        let r = mid.center(46., 46.).offset(dx, 0.);
        let main = dx == 0. && enabled;
        if main {
            ui.p.circle(r.cx(), r.cy(), 23., white);
            ui.p.fill_gradient(r, 23., &[(0., white), (1., accent.mix(white, 0.65))], false);
        }
        if enabled {
            button(ui, r, icon, label, Act::Media(cmd), if main { rgb(0x101116) } else { white }, if main { 20. } else { 18. });
        } else {
            ui.p.icon(icon, r, 17., white.alpha(0.23));
        }
    }
}
fn clock_or_timer(ui: &mut Ui, open: bool, accent: Color) {
    let st = ui.st;
    let a = ui.p.area();
    let white = Color::WHITE;
    let mut row = if open { rect(22., 18., a.w - 44., 52.) } else { a.inset(11., 0.) };
    let badge = row.cut_left(if open { 50. } else { 24. });
    let now = st.clock(minutes(st.now));
    let date = st.today();
    let d = if open { format!("{}月{}日", date.m, date.d) } else { format!("{}/{}", date.m, date.d) };
    let q = if open { 21. } else { 10. };
    let (label, sub, progress, icon) = if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        (
            countdown(left.ceil() as i64),
            if t.paused.is_some() {
                "已暂停"
            } else if t.focus {
                "专注"
            } else {
                "计时"
            }
            .to_string(),
            left / t.total.max(1) as f32,
            if t.paused.is_some() { g::PAUSE } else { g::FOCUS },
        )
    } else {
        (now, d, minutes(st.now) as f32 / 1440., g::CLOCK)
    };
    ui.p.ring(badge.cx(), badge.cy(), q, if open { 3. } else { 2. }, progress.clamp(0., 1.), accent, accent.alpha(0.22));
    ui.p.icon(icon, badge, q, accent);
    row.cut_left(if open { 12. } else { 9. });
    if open {
        if st.cfg.home.media && st.track.is_some() {
            button(ui, row.cut_right(44.).center(42., 42.), g::HEADPHONES, "返回音乐", Act::OrbitTools(false), accent, 20.);
        }
        ui.text(&label, row.cut_top(30.), 22., 650, white);
        ui.text(&sub, row, 13., 500, accent);
        if let Some(t) = st.timer.as_ref() {
            let paused = t.paused.is_some();
            button(ui, rect(row.right() - 44., badge.cy() - 22., 44., 44.), if paused { g::PLAY } else { g::PAUSE }, if paused { "继续" } else { "暂停" }, Act::TimerPause, white, 18.);
        }
        let count = st.todos.iter().filter(|t| !t.done).count();
        let w = (a.w - 32.) / 4.;
        for (i, (glyph, name, action)) in
            [(g::CALENDAR, "日历", What::Calendar), (g::FOCUS, "专注", What::Focus), (g::TODO, "待办", What::Todos), (g::STASH, "暂存", What::Clips)].into_iter().enumerate()
        {
            let r = rect(16. + i as f32 * w, 83., w, 69.);
            let icon = r.center(42., 42.).offset(0., -11.);
            ui.p.fill(icon, 21., white.alpha(0.08));
            ui.p.icon(glyph, icon, 18., accent.mix(white, 0.4));
            if i == 2 && count > 0 {
                ui.p.circle(icon.right() - 4., icon.y + 4., 3.5, accent);
            }
            ui.center(name, rect(r.x, r.bottom() - 21., r.w, 20.), 12., 500, white.alpha(0.78));
            ui.spot(r, name, 18., Act::Open(action));
        }
    } else {
        ui.right(&sub, row.cut_right(47.), 12.5, 500, accent);
        ui.text(&label, row, 14., 600, white);
    }
}
pub fn draw(ui: &mut Ui, open: bool) {
    let a = ui.p.area();
    let m = mode(ui.st, open);
    let accent = ink(ui.st, m);
    shell(ui, a, accent, open);
    let hit = ui.spot(a, if open { "收起灵动岛" } else { "展开灵动岛" }, if open { 32. } else { 20. }, Act::Orbit(!open));
    hit.alt = Control::Module(Page::Desktop).menu();
    if open {
        hit.glow = None;
    }
    match m {
        Mode::Media => {
            if let Some(t) = ui.st.track.as_ref() {
                music(ui, t, open, accent);
            }
        }
        Mode::Clock | Mode::Timer => clock_or_timer(ui, open, accent),
        Mode::Volume => {
            let st = ui.st;
            let v = if st.sound.muted { 0. } else { st.sound.volume.clamp(0., 1.) };
            let mut row = a.inset(13., 0.);
            ui.p.icon(super::bar::volume_glyph(st), row.cut_left(25.), 16., accent);
            ui.right(&super::bar::percent(v), row.cut_right(44.), 13., 600, Color::WHITE);
            let track = row.center(row.w - 12., 6.);
            ui.p.fill(track, 3., Color::WHITE.alpha(0.18));
            if v > 0. {
                ui.p.fill_gradient(rect(track.x, track.y, track.w * v, 6.), 3., &[(0., accent), (1., Color::WHITE)], true);
            }
        }
    }
    if open {
        ui.p.fill(rect(a.cx() - 16., a.bottom() - 9., 32., 3.), 1.5, Color::WHITE.alpha(0.25));
    }
}
