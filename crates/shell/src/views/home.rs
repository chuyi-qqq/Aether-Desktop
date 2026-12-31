// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Home tools, the calendar and the media player have separate Dock entry points.
use super::bar::{greeting, music_color};
use super::finish::Tone;
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::date::{clock, countdown, minutes};
use smooth_core::i18n::{capital, long_date, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};

const W: f32 = 456.0;
const PAD: f32 = 18.0;
const LIST: f32 = 186.0;

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    [(h.stash, Tab::Stash), (h.todo, Tab::Todo), (h.notifications, Tab::Notes)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    let t = tabs(st);
    t.iter().copied().find(|x| *x == st.tab).or(t.first().copied())
}
fn weeks(st: &State) -> usize {
    if !st.month {
        return 1;
    }
    let first = smooth_core::date::Date::new(st.day.y, st.day.m, 1);
    let start = first.week_start(st.cfg.general.week_starts_monday);
    ((first.days() - start.days()) as usize + first.month_len() as usize).div_ceil(7)
}
fn agenda_height(st: &State) -> f32 {
    st.agenda_items(st.day).take(4).count().max(1) as f32 * 40.
}

const SCENERY_EXTRA: f32 = 78.;

fn calendar_inner(st: &State) -> f32 {
    34. + 22. + weeks(st) as f32 * 40. + 8. + agenda_height(st) + 8. + 40.
}

fn scenic(st: &State) -> bool {
    use smooth_core::config::{Finish, Glass};
    st.cfg.look.finish != Finish::Classic && st.look.transparency && st.cfg.look.glass != Glass::Solid
}

pub fn calendar_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h = 2. * PAD + calendar_inner(st);
    let mut height = h;
    if scenic(st) {
        let proposed = (376., h + SCENERY_EXTRA);
        let room = crate::layout::popover(st, ctx, rect(0., 0., 1., 1.), proposed);
        if room.h >= proposed.1 && room.w >= proposed.0 {
            height = proposed.1;
        }
    }
    (376., height.min(ctx.h - 24.))
}

pub fn draw_calendar(ui: &mut Ui) {
    let a = ui.p.area().inset(PAD, PAD);
    let full_month = ui.st.month && a.h >= 152. + weeks(ui.st) as f32 * 21.;
    calendar(ui, a, full_month);
}

pub fn player(ui: &mut Ui) {
    let a = ui.p.area();
    if ui.st.track.is_some() && ui.st.cfg.home.media {
        media(ui, a);
    } else {
        ui.empty(a, g::HEADPHONES, "暂无播放", "播放媒体后，控制按钮会出现在这里");
    }
}

fn list_height(st: &State, on: Tab) -> f32 {
    if rows(st, on) > 0 {
        LIST
    } else {
        match on {
            Tab::Todo => 132.,
            Tab::Notes if st.notes_denied => 144.,
            _ => 90.,
        }
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let mut h = 2. * PAD + if st.cfg.home.calendar { 50. } else { 36. };
    if st.cfg.home.timer || st.timer.is_some() {
        h += 62.;
    }
    if let Some(on) = tab(st) {
        h += 56. + list_height(st, on);
    }
    (W, h.min(ctx.h - 24.))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(if st.cfg.home.calendar { 50. } else { 36. });
    let set = head.cut_right(36.);
    ui.icon_button(set.center(34., 34.), g::SETTINGS, "媒体与主页设置", Act::Open(What::Settings(Page::Home)));
    if st.cfg.home.calendar {
        let time = st.clock(minutes(st.now));
        let w = ui.p.measure(&time, 30., 600) + 6.;
        let clock = head.cut_right(w);
        ui.right(&time, clock, 30., 600, c.text);
        ui.spot(clock, "日历与日程", 10., Act::Open(What::Calendar));
        head.cut_right(10.);
        let date = head.cut_bottom(22.);
        ui.text(&capital(&long_date(st.today())), date, 12.5, 400, c.dim);
        ui.spot(date, tr("Calendar"), 6., Act::Open(What::Calendar));
    }
    ui.text(&greeting(st), head, 19., 600, c.text);
    if (st.cfg.home.timer || st.timer.is_some()) && a.h >= 62. {
        a.cut_top(10.);
        timer(ui, a.cut_top(52.));
    }
    if let Some(on) = tab(st).filter(|_| a.h >= 100.) {
        a.cut_top(10.);
        let items: Vec<_> = tabs(st)
            .into_iter()
            .map(|t| {
                let (name, n) = match t {
                    Tab::Stash => (tr("Stash"), 0),
                    Tab::Todo => (tr("To do"), st.todos.iter().filter(|t| !t.done).count()),
                    Tab::Notes => (tr("Notifications"), st.unread()),
                };
                (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
            })
            .collect();
        ui.segments(a.cut_top(36.0), &items);
        a.cut_top(10.0);
        let mut list = a;
        if on == Tab::Todo {
            todo_entry(ui, list.cut_bottom(36.));
            list.cut_bottom(6.0);
        }
        let rows = rows(st, on);
        if rows == 0 {
            match on {
                Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
                Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
                Tab::Notes if st.notes_denied => {
                    ui.empty(rect(list.x, list.y, list.w, list.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
                    let b = rect(list.cx() - 80.0, list.bottom() - 44.0, 160.0, 32.0);
                    ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
                }
                Tab::Notes => ui.empty(list, g::BELL, tr("No notifications"), tr("Enjoy the quiet")),
            }
        } else {
            let extra = if on == Tab::Todo { 0.0 } else { 34.0 };
            ui.out.body = Some((list, rows as f32 * row_height(on) + extra));
        }
    }
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::match_app(source, source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

fn vinyl(ui: &Ui, sleeve: Rect, tint: smooth_core::color::Color) {
    use smooth_core::color::{rgb, Color};
    let (x, y) = (sleeve.cx() + 31., sleeve.cy());
    ui.p.circle(x, y + 3., 61., Color::BLACK.alpha(0.14));
    ui.p.circle(x, y, 61., rgb(0x141421));
    for radius in [29., 34., 39., 44., 49., 54., 59.] {
        ui.p.arc(x, y, radius, 0.8, 0., 1., Color::WHITE.alpha(0.125));
        for start in [0.135, 0.32] {
            ui.p.arc(x, y, radius, 4., start, start + 0.063, Color::WHITE.alpha(0.085));
        }
    }
    ui.p.circle(x, y, 25., tint);
}

fn sleeve_art(ui: &mut Ui, cover: Rect, app: &str, tint: smooth_core::color::Color) {
    use smooth_core::color::Color;
    ui.p.fill_gradient(cover, 13., &[(0., tint.mix(Color::WHITE, 0.52)), (1., tint.mix(Color::BLACK, 0.37))], false);
    for rad in [36., 43., 50., 57.] {
        ui.p.arc(cover.cx(), cover.cy(), rad, 2., 0., 1., Color::WHITE.alpha(0.22));
    }
    let icon = cover.center(62., 62.);
    ui.p.fill(icon, 31., Color::WHITE.alpha(0.88));
    ui.picture(&IconRef::App(app.to_owned()), icon.center(39., 39.));
}

pub(super) fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let open = player_target(st, &t.app);
    let radius = if ui.styled() && r == ui.p.area() { super::radius(&What::Player, r.h) } else { 18. };
    ui.p.fill_gradient(r, radius, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.07))], true);
    let album = ui.styled() && r == ui.p.area() && r.h >= 162. && r.w >= 462.;
    let mut a = if album { r.inset(16., 16.) } else { r.inset(12., 12.) };
    if r.h < 100. {
        let cover = a.cut_left(38.);
        if let Some((_, b, _)) = &st.cover {
            ui.p.image(b, cover, 9., 1.);
        } else {
            ui.picture(&IconRef::App(t.app.clone()), cover);
        }
        if let Some(act) = open {
            ui.spot(cover, tr("Open"), 9., act).alt = Control::Media.menu();
        }
        a.cut_left(10.);
        if t.fallback {
            ui.icon_button(a.cut_right(34.), g::SETTINGS, "媒体设置", Act::Open(What::Settings(Page::Home)));
        } else {
            use smooth_platform::media::Cmd;
            transport_keys(ui, a.cut_right(130.), t.playing, t.can_prev.then_some(Cmd::Prev), t.can_toggle.then_some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
        }
        ui.text(&t.title, a.cut_top(20.), 13.5, 600, c.text);
        ui.text(&t.artist, a, 12., 450, c.dim);
        return;
    }
    let artwork = a.cut_left(if album { 162. } else { 92. });
    let mut cover = artwork;
    if album {
        cover.cut_right(30.);
        vinyl(ui, cover, tint);
    }
    if ui.styled() {
        ui.p.fill(cover.offset(0., 3.), 14., c.text.alpha(0.085));
        ui.p.stroke(cover.inset(-1., -1.), 14., 1., smooth_core::color::Color::WHITE.alpha(0.4));
    }
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None if album => sleeve_art(ui, cover, &t.app, tint),
        None => {
            ui.p.fill(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    if let Some(act) = &open {
        let s = ui.spot(artwork, tr("Open"), 13.0, act.clone());
        s.alt = Control::Media.menu();
        s.detail = t.title.clone();
    }
    a.cut_left(14.0);
    let mut top = a.cut_top(if album { 50. } else { 40. });
    if t.sources > 1 {
        let b = top.cut_right(30.0);
        ui.icon_button(rect(b.x, b.y, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    let (ht, main, sub) = if album { (26., 17.5, 13.) } else { (20., 14.5, 12.5) };
    ui.text(&t.title, rect(top.x, top.y, top.w, ht + 1.), main, 600, c.text);
    let secondary = rect(top.x, top.y + ht, top.w, 18.);
    ui.text(artist, secondary, sub, 400, c.dim);
    if let Some(act) = open {
        let tw = ui.p.measure(&t.title, main, 600).max(ui.p.measure(artist, sub, 400));
        let hit = rect(top.x - 4.0, top.y, (tw + 8.0).min(top.w + 4.0), top.h);
        let s = ui.spot(hit, tr("Open"), 8.0, act);
        s.alt = Control::Media.menu();
        s.detail = t.title.clone();
    }
    let mut keys = a.cut_bottom(if album { 42. } else { 32. });
    let now = t.now();
    if t.duration > 0.0 {
        let line = if album { a.center(a.w, 22.) } else { rect(a.x, a.y + 3.0, a.w, 14.0) };
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = ((now / t.duration) as f32).clamp(0., 1.);
        ui.p.fill(bar, 2.0, c.track);
        let progress = rect(bar.x, bar.y, (bar.w * v).max(4.), bar.h);
        if album {
            if v > 0. {
                ui.p.fill_gradient(progress, 2., &[(0., c.accent), (1., tint)], true);
            }
        } else {
            ui.p.fill(progress, 2., tint);
        }
        if t.can_seek {
            if ui.styled() {
                ui.p.circle(bar.x + bar.w * v, bar.cy(), 6.5, smooth_core::color::Color::WHITE);
            }
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
        let w = if keys.w < 224.0 { 42.0 } else { 56.0 };
        let elapsed = match t.clock {
            _ if t.scrubbing => countdown(now as i64),
            smooth_platform::media::Clock::System => countdown(now as i64),
            smooth_platform::media::Clock::Estimated => format!("≈{}", countdown(now as i64)),
            smooth_platform::media::Clock::Missing => "–:––".to_owned(),
        };
        ui.text(&elapsed, keys.cut_left(w), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), keys.cut_right(w), 11.5, 400, c.dim);
    } else if st.cfg.home.lyrics {
        let status = st.lyrics.status(Some(t));
        ui.text(status, a, 11.5, 500, c.dim);
        ui.spot(a, status, 6., Act::Open(What::Settings(Page::Home))).alt = Control::Media.menu();
    }
    if t.fallback {
        let hint = "网易云 · 系统媒体信息有限";
        ui.icon_button(keys.cut_right(34.), g::SETTINGS, "媒体设置", Act::Open(What::Settings(Page::Home)));
        ui.text(hint, keys, 12., 500, c.dim);
        return;
    }
    use smooth_platform::media::Cmd;
    transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), t.can_toggle.then_some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let large = ui.styled() && keys.h >= 42. && keys.w >= 140.;
    let m = keys.center(if large { 140. } else { 128. }, 32.);
    let p = rect(m.x, m.y, 32., 32.);
    let n = rect(m.right() - 32., m.y, 32., 32.);
    let d = if large { 40. } else { 32. };
    let k = keys.center(d, d);
    if large {
        for (key, cmd) in [(p, &prev), (n, &next)] {
            if cmd.is_some() {
                ui.slab(key, 16., c.card);
            }
        }
    }
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), d * 0.5, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, if large { 17. } else { 14. }, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, d * 0.5, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

pub fn focus(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(32.);
    a.cut_top(10.);
    let ended = st.finished_focus.is_some();
    if ended {
        ui.icon_button(head.cut_right(32.), g::CLOSE, tr("Dismiss"), Act::TimerStop);
    } else {
        ui.icon_button(head.cut_right(32.), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Home)));
    }
    let Some(t) = st.timer.as_ref().or(st.finished_focus.as_ref()) else {
        ui.text(tr("Timer and focus"), head, 16., 600, c.text);
        let roomy = ui.styled() && a.h >= 151.;
        let mut start = a.cut_top(if roomy { 84. } else { 56. });
        let pick = start.cut_right(154.);
        start.cut_right(10.);
        let m = st.cfg.home.focus_minutes;
        let label = format!("{}  ·  {m} {}", tr("Focus"), tr("min"));
        if roomy && scenic(st) {
            let scale = start.w / 340.;
            let view = start.center(start.w, 104. * scale);
            ui.p.scaled(view, scale, |p| super::finish::panorama(p, p.area(), st.cfg.look.finish, c.dark, true));
            let base = rect(view.x, view.y, view.w * 0.76, view.h);
            ui.p.fill_gradient(base, 12., &[(0., c.solid), (0.46, c.solid.alpha(0.94)), (1., c.solid.alpha(0.))], true);
            let mut line = base.inset(12., 0.);
            let play = line.cut_left(34.).center(34., 34.);
            ui.p.fill(play, 17., c.accent);
            ui.p.icon(g::PLAY, play, 14., c.on_accent);
            line.cut_left(10.);
            ui.text(tr("Focus"), rect(line.x, line.cy() - 23., line.w, 20.), 13., 600, c.dim);
            ui.text(&format!("{m} {}", tr("min")), rect(line.x, line.cy() - 3., line.w, 27.), 18., 600, c.text);
            ui.spot(view, &label, 12., Act::Focus);
        } else {
            ui.button(start, Some(g::FOCUS), &label, Kind::Primary, Act::Focus);
        }
        ui.button(pick, Some(g::TODO), tr("Pick a task"), Kind::Normal, Act::Open(What::Todos));
        a.cut_top(16.);
        for n in [15, 5] {
            let s = format!("{n} {}", tr("min"));
            ui.button(a.cut_right(82.), None, &s, Kind::Normal, Act::Timer(n * 60)).label = format!("{} {s}", tr("Timer"));
            a.cut_right(8.);
        }
        ui.field(a, Field::Timer, tr("Timer: 1h 30…"), Some(g::TIMER), 13.);
        return;
    };

    let linked = st.focus_index();
    let paused = t.paused.is_some();
    let status = if ended {
        tr("Focus is over")
    } else if paused {
        tr("Paused")
    } else if t.focus {
        tr("Focus: alerts are quiet")
    } else {
        tr("Timer")
    };
    ui.text(status, head, 16., 600, c.text);
    let mut actions = a.cut_bottom(36.);
    a.cut_bottom(12.);
    let wide = ui.styled() && a.h >= 103.;
    let ink = if ui.styled() {
        ui.ink(if paused {
            Tone::Amber
        } else if ended {
            Tone::Mint
        } else {
            Tone::Iris
        })
    } else {
        c.accent
    };
    if wide && scenic(st) {
        let scene = rect(a.right() - 340., a.y, 340., 104.);
        super::finish::landscape(ui, scene);
        ui.p.fill_gradient(a, 16., &[(0., c.solid), (0.43, c.solid), (0.67, c.solid.alpha(0.))], true);
        ui.p.stroke(a, 16., 1. / ui.p.scale, c.rim);
    } else if ui.styled() {
        ui.slab(a, 16., c.card);
        ui.p.fill(a, 16., ink.alpha(0.08));
    } else {
        ui.p.fill(a, 16., c.accent.alpha(0.11));
    }
    let mut info = a.inset(14., 0.);
    let icon = info.cut_left(if wide { 70. } else { 46. });
    let left = t.left().as_secs_f32();
    if ended {
        ui.p.circle(icon.cx(), icon.cy(), if wide { 29. } else { 21. }, ink);
        ui.p.icon(g::CHECK, icon, if wide { 26. } else { 20. }, if wide { c.solid } else { c.on_accent });
    } else {
        if wide {
            ui.p.circle(icon.cx(), icon.cy(), 29., ink.alpha(0.07));
        }
        ui.p.ring(icon.cx(), icon.cy(), if wide { 29. } else { 19. }, if wide { 5. } else { 4. }, left / t.total.max(1) as f32, ink, c.track);
        ui.p.icon(
            if paused {
                g::PAUSE
            } else if t.focus {
                g::FOCUS
            } else {
                g::TIMER
            },
            icon,
            if wide { 22. } else { 15. },
            ink,
        );
    }
    info.cut_left(12.);
    let time = if ended { format!("{} {}", t.total / 60, tr("min")) } else { countdown(left.ceil() as i64) };
    if wide {
        let subtitle = linked.map(|i| st.todos[i].text.as_str());
        let y = info.cy() - if ended && subtitle.is_none() { 21. } else { 33. };
        ui.text(&time, rect(info.x, y, 171., 42.), if ended { 26. } else { 32. }, 600, c.text);
        let line = rect(info.x, y + 42., 154., 21.);
        if let Some(task) = subtitle {
            ui.text(task, line, 13.5, 550, c.text);
        } else if !ended {
            ui.text(&smooth_core::i18n::exact(t.total), line, 13., 500, c.dim);
        }
    } else {
        let size = if ended { 22. } else { 28. };
        let w = (ui.p.measure(&time, size, 600) + 8.).min(164.);
        ui.text(&time, info.cut_left(w), size, 600, c.text);
        info.cut_left(8.);
        if let Some(i) = linked {
            ui.text(&st.todos[i].text, info, 14., 550, c.text);
        } else if !ended {
            ui.right(&smooth_core::i18n::exact(t.total), info, 14., 500, c.dim);
        }
    }
    if let Some(id) = t.todo_id.as_ref().filter(|_| linked.is_some()) {
        ui.button(actions.cut_right(112.), Some(g::CHECK), tr("Mark done"), if ended { Kind::Primary } else { Kind::Normal }, Act::TodoFinish(id.clone()));
        actions.cut_right(8.);
    }
    if ended {
        let [again, rest] = actions.columns(2, 8.)[..] else { return };
        ui.button(again, None, tr("Another round"), Kind::Normal, linked.map_or(Act::Focus, Act::TodoFocus));
        ui.button(rest, None, tr("5 min break"), if linked.is_none() { Kind::Primary } else { Kind::Normal }, Act::Timer(300));
    } else {
        ui.button(actions.cut_right(78.), None, tr("End"), Kind::Normal, Act::TimerStop);
        actions.cut_right(8.);
        if t.can_extend() {
            ui.button(actions.cut_right(92.), None, &format!("+5 {}", tr("min")), Kind::Normal, Act::TimerExtend);
            actions.cut_right(8.);
        }
        let (gl, label) = if paused { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.button(actions, Some(gl), label, Kind::Primary, Act::TimerPause);
    }
}

fn todo_entry(ui: &mut Ui, mut row: Rect) {
    if ui.st.editing_todo.is_some() {
        let save = row.cut_right(36.);
        let cancel = row.cut_right(36.);
        if ui.st.deleted_todo.is_some() {
            ui.icon_button(row.cut_right(36.).center(32., 32.), g::UNDO, tr("Undo delete"), Act::TodoUndo).tip = Some(tr("Undo delete").into());
        }
        row.cut_right(6.);
        ui.field(row, Field::RenameTodo, tr("Edit task"), Some(g::EDIT), 13.);
        ui.icon_button(cancel.center(32., 32.), g::CLOSE, tr("Cancel"), Act::CancelEdit).tip = Some(tr("Cancel").into());
        if !ui.st.draft(Field::RenameTodo).trim().is_empty() {
            let q = save.center(32., 32.);
            ui.accent_tile(q, 10.);
            ui.p.icon(g::CHECK, q, 15., ui.c.on_accent);
            ui.spot(q, tr("Save"), 10., Act::Submit(Field::RenameTodo)).tip = Some(tr("Save").into());
        } else {
            ui.p.icon(g::CHECK, save, 15., ui.c.faint);
        }
        return;
    }
    if ui.st.deleted_todo.is_some() {
        ui.button(row.cut_right(116.), None, tr("Undo delete"), Kind::Normal, Act::TodoUndo);
        row.cut_right(8.);
    }
    if !ui.st.draft(Field::Todo).trim().is_empty() {
        let q = row.cut_right(36.).center(32., 32.);
        row.cut_right(6.);
        ui.accent_tile(q, 10.);
        ui.p.icon(g::ADD, q, 15., ui.c.on_accent);
        ui.spot(q, tr("Add a to-do"), 10., Act::Submit(Field::Todo)).tip = Some(tr("Add a to-do").into());
    }
    ui.field(row, Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.);
}

fn progress_header(st: &State, ctx: Ctx) -> bool {
    st.cfg.look.finish != smooth_core::config::Finish::Classic && ctx.h >= 390. && !st.todos.is_empty()
}

fn task_progress(ui: &Ui, r: Rect, pending: usize) {
    let total = ui.st.todos.len();
    let done = total - pending;
    let ink = ui.ink(if pending == 0 { Tone::Mint } else { Tone::Ocean });
    let c = ui.c;
    ui.slab(r, 15., c.card);
    if ui.translucent() {
        ui.p.fill_gradient(r, 15., &[(0., ink.alpha(0.08)), (1., ui.ink(Tone::Mint).alpha(0.22))], true);
        let x = r.right() - 44.;
        let y = r.cy() - 3.;
        for i in 0..14 {
            let t = i as f32 / 13.;
            ui.p.circle(x - 78. + t * 64., y + 12. + (t * 5.6).sin() * 6., 1.35, ink.alpha(0.28 + 0.39 * t));
        }
        let white = smooth_core::color::Color::WHITE;
        ui.p.polygon((x, y), &[(-20., 0.), (23., -17.), (8., 19.), (-5., 7.)], ink);
        ui.p.polygon((x, y), &[(-20., 0.), (23., -17.), (-6., 5.)], white.alpha(0.94));
        ui.p.polygon((x, y), &[(-6., 5.), (-7., 16.), (0., 11.), (23., -17.)], ink);
        ui.p.polygon((x, y), &[(-3., 8.), (23., -17.), (8., 19.)], white.alpha(0.55));
    }
    let mut left = r.inset(14., 9.);
    if ui.translucent() {
        left.cut_right(120.);
    }
    let bar = left.cut_bottom(6.);
    left.cut_bottom(5.);
    let ratio = format!("{done} / {total}");
    let number = left.cut_right((ui.p.measure(&ratio, 16., 650) + 4.).min(left.w * 0.6));
    ui.text(if pending == 0 { tr("All done") } else { tr("Finished") }, left, 13., 550, c.text);
    ui.right(&ratio, number, 16., 650, ink);
    ui.p.fill(bar, 3., c.track);
    if done > 0 {
        ui.p.fill(rect(bar.x, bar.y, (bar.w * done as f32 / total as f32).max(6.), bar.h), 3., ink);
    }
}

pub fn todos_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let list = (st.visible_todos() as f32 * row_height(Tab::Todo)).clamp(90., 288.);
    let extra = if progress_header(st, ctx) { 68. } else { 0. };
    (384., (2. * PAD + 32. + 10. + list + 10. + 36. + extra).min(ctx.h - 24.))
}

pub fn todos(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(32.);
    let st = ui.st;
    let n = st.todos.iter().filter(|t| !t.done).count();
    let switch = head.cut_right(222.);
    ui.p.fill(switch, 11., ui.c.well);
    let mut tabs = switch.inset(3., 3.);
    let all = tabs.cut_left(82.);
    for (rect, pending, title) in [(all, false, tr("All").into()), (tabs, true, format!("{}  {n}", tr("Pending")))] {
        let on = st.pending_only == pending;
        if on {
            ui.p.fill(rect, 9., ui.c.raised);
        }
        ui.center(&title, rect, 12.5, if on { 600 } else { 400 }, if on { ui.c.text } else { ui.c.dim });
        ui.spot(rect, &title, 9., Act::PendingOnly(pending)).role = Role::Toggle(on);
    }
    if progress_header(st, ui.ctx) {
        a.cut_top(8.);
        task_progress(ui, a.cut_top(60.), n);
    } else if ui.styled() && !st.todos.is_empty() && ui.p.measure(tr("To do"), 16., 600) + 38. < head.w {
        let meter = head.cut_left(28.);
        let done = st.todos.len() - n;
        ui.p.ring(meter.cx(), meter.cy(), 10., 3., done as f32 / st.todos.len() as f32, ui.ink(Tone::Mint), ui.c.track);
        if n == 0 {
            ui.p.icon(g::CHECK, meter, 11., ui.ink(Tone::Mint));
        }
        head.cut_left(5.);
    }
    ui.text(tr("To do"), head, 16., 600, ui.c.text);
    a.cut_top(10.);
    todo_entry(ui, a.cut_bottom(36.));
    a.cut_bottom(10.);
    let visible = st.visible_todos();
    if visible == 0 {
        ui.empty(a, g::TODO, if st.todos.is_empty() { tr("Nothing here yet") } else { tr("All done") }, tr("Write down what you must not forget"));
    } else {
        ui.out.body = Some((a, visible as f32 * row_height(Tab::Todo)));
    }
}

fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, left / t.total.max(1) as f32, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&countdown(left.ceil() as i64), a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        ui.text(
            if t.paused.is_some() {
                tr("Paused")
            } else if t.focus {
                tr("Focus")
            } else {
                tr("Timer")
            },
            a,
            12.5,
            400,
            c.dim,
        );
        return;
    }
    let focus = a.cut_right(118.0);
    let m = st.cfg.home.focus_minutes;
    ui.button(focus, Some(g::FOCUS), &format!("{} {m}", tr("Focus")), Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    for n in [15, 5] {
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} {}", tr("min")), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} {}", tr("Timer"), tr("min"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => st.todos.len(),
        Tab::Notes => st.notes.len(),
    }
}
fn row_height(t: Tab) -> f32 {
    match t {
        Tab::Stash => 46.0,
        Tab::Todo => 36.0,
        Tab::Notes => 62.0,
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

pub fn body(ui: &mut Ui, list: Option<Tab>) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = list.or_else(|| tab(st)) else { return };
    let mut a = ui.p.area();
    let h = row_height(t);
    match t {
        Tab::Stash => {
            for i in &st.stash.items {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &format!("{}: {title}", tr("Copy")), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.text(&title, r, 13.0, 400, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text);
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            let [more, clear] = a.center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] else { return };
            ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
            ui.button(clear, None, tr("Clear unpinned"), Kind::Quiet, Act::StashClear);
        }
        Tab::Todo => {
            let pending = list == Some(Tab::Todo) && st.pending_only;
            let active = st.timer.as_ref().and_then(|_| st.focus_index());
            for (i, t) in st.todos.iter().enumerate().filter(|(_, t)| !pending || !t.done) {
                let mut r = a.cut_top(h);
                if ui.styled() && !t.done {
                    let row = r.inset(0., 2.);
                    ui.slab(row, 11., c.card);
                    if active == Some(i) {
                        ui.p.fill(row, 11., ui.ink(Tone::Iris).alpha(0.115));
                    }
                }
                let delete = r.cut_right(32.).center(28., 28.);
                let target = (!t.done && (st.timer.is_none() || active == Some(i))).then(|| r.cut_right(36.).center(32., 30.));
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let editing = st.editing_todo == Some(i);
                if editing {
                    ui.p.stroke(hit, 10., 1.3, c.accent);
                }
                if ui.styled() {
                    let mut text_hit = hit;
                    let check = text_hit.cut_left(36.);
                    ui.spot(check, &t.text, 9., Act::TodoDone(i)).role = Role::Toggle(t.done);
                    let label = format!("{} · {}", tr("Edit task"), t.text);
                    let edit = ui.spot(text_hit, &label, 9., Act::EditTodo(i));
                    edit.tip = Some(label);
                    ui.p.icon(g::EDIT, r.cut_right(26.), 13., if editing { c.accent } else { c.dim });
                } else {
                    ui.spot(hit, &t.text, 10., Act::TodoDone(i)).role = Role::Toggle(t.done);
                }
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                if let Some(target) = target {
                    let (label, act) = if active == Some(i) {
                        ui.p.fill(target, 10., c.accent.alpha(0.16));
                        (tr("Timer and focus").to_owned(), Act::Open(What::Focus))
                    } else {
                        (format!("{} · {} {}", tr("Focus"), st.cfg.home.focus_minutes, tr("min")), Act::TodoFocus(i))
                    };
                    ui.p.icon(g::FOCUS, target, 16., c.accent);
                    let spot = ui.spot(target, &label, 10., act);
                    spot.tip = Some(label);
                }
                ui.icon_button(delete, g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                let ink = if t.done {
                    if ui.styled() {
                        c.dim
                    } else {
                        c.faint
                    }
                } else {
                    c.text
                };
                ui.text(&t.text, r, 13., 400, ink);
                if ui.styled() && t.done && ui.p.sees(r) {
                    let width = ui.p.measure(&t.text, 13., 400).min(r.w);
                    ui.p.fill(rect(r.x, r.cy(), width, 1.), 0.5, c.dim);
                }
            }
        }
        Tab::Notes => {
            for n in &st.notes {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                ui.spot(hit, &format!("{}: {}. {}", n.app, n.title, n.body), 12.0, Act::NoteOpen(n.id));
                r.cut_left(8.0);
                ui.sender(n, r.cut_left(34.0).center(32.0, 32.0));
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
                ui.right(&ago(st, n.at), rect(r.right() - 60.0, r.y + 8.0, 56.0, 16.0), 11.5, 400, c.faint);
                ui.text(&n.title, rect(r.x, r.y + 6.0, r.w - 64.0, 20.0), 13.0, 600, c.text);
                let body = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " ") };
                ui.p.text(&body, rect(r.x, r.y + 25.0, r.w, 32.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
            }
            ui.button(a.center(170.0, 28.0), None, tr("Clear everything"), Kind::Quiet, Act::NotesClear);
        }
    }
}

fn calendar(ui: &mut Ui, mut a: Rect, full_month: bool) {
    let (st, c) = (ui.st, ui.c);
    let monday = st.cfg.general.week_starts_monday;
    let today = st.today();
    let framed = scenic(st) && a.h + 0.01 >= calendar_inner(st) + SCENERY_EXTRA && (a.w - 340.).abs() < 0.1;
    let mut head = if framed {
        let mut banner = a.cut_top(104.);
        super::finish::landscape(ui, banner);
        a.cut_top(8.);
        banner = banner.inset(12., 6.);
        let mut controls = banner.cut_top(34.);
        let arrows = if today == st.day { 60. } else { 128. };
        ui.slab(rect(controls.right() - arrows, controls.y + 2., arrows, 30.), 13., c.card);
        banner.cut_left(2.);
        let day = st.day.d.to_string();
        let w = (ui.p.measure(&day, 34., 650) + 8.).ceil();
        ui.text(&day, banner.cut_left(w), 34., 650, c.text);
        ui.text(weekday_short(st.day.weekday()), banner.cut_left(52.), 14., 600, c.text);
        controls.cut_left(2.);
        controls
    } else {
        a.cut_top(34.)
    };
    let step = |n: i64| Act::Day(if full_month { st.day.add_months(n as i32) } else { st.day.add(n * 7) });
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = smooth_core::i18n::month_year(st.day);
    let w = (ui.p.measure(&title, 16., 600) + 30.).min(head.w - 4.);
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(full_month);
    ui.p.icon(if full_month { g::UP } else { g::DOWN }, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 16., 600, c.text);

    let first = if full_month { smooth_core::date::Date::new(st.day.y, st.day.m, 1) } else { st.day }.week_start(monday);
    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        let weekday = first.add(i as i64).weekday();
        let ink = if !ui.styled() {
            c.faint
        } else if weekday >= 5 {
            ui.ink(Tone::Rose)
        } else {
            c.dim
        };
        ui.center(weekday_short(weekday).trim_end_matches('.'), r, 11.5, if ui.styled() { 550 } else { 400 }, ink);
    }
    let entry = a.cut_bottom(40.);
    a.cut_bottom(8.);
    let count = if full_month { weeks(st) } else { 1 };
    let dots = st.agenda_dots(first, count * 7);
    let step = ((a.h - 8. - 40.) / count as f32).clamp(21., 40.);
    for week in 0..count {
        for (i, r) in a.cut_top(step).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let q = r.center(36., r.h.min(36.));
            if on {
                ui.accent_tile(q, 12.);
            } else if d == today {
                ui.p.stroke(q, 12.0, 1.5, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if full_month && d.m != st.day.m {
                c.faint
            } else if ui.styled() && d.weekday() >= 5 {
                ui.ink(Tone::Rose)
            } else {
                c.text
            };
            ui.center(&d.d.to_string(), rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 13.5, 600, col);
            let markers = dots[week * 7 + i];
            for k in 0..markers {
                let n = markers as f32;
                ui.p.circle(q.cx() + (k as f32 - (n - 1.0) / 2.0) * 5.0, q.bottom() - 6.5, 1.7, if on { c.on_accent } else { c.accent });
            }
            ui.spot(q, &long_date(d), 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    let rows = st.agenda_items(st.day).count();
    if rows == 0 {
        ui.text(tr("Nothing planned"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.dim);
    } else if a.h > 0. {
        ui.out.body = Some((a, rows as f32 * 40.));
    }
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(entry, Field::Agenda, hint, Some(g::ADD), 13.0);
}

pub fn agenda(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let mut a = ui.p.area();
    for (start, end, title, place, own) in &st.agenda(st.day) {
        let mut r = a.cut_top(40.0).inset(0.0, 2.0);
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
}

#[cfg(test)]
mod calendar_tests {
    use super::*;
    use smooth_core::config::{Finish, Glass};

    #[test]
    fn banner_never_takes_space_from_the_agenda() {
        let mut st = crate::render::demo(false, None, None);
        st.month = true;
        let large = Ctx { w: 1600., h: 950., tools: true, apps: 5, monitor: 1 };
        let base = 2. * PAD + calendar_inner(&st);
        assert_eq!(calendar_size(&st, large).1, base + SCENERY_EXTRA);
        let small = Ctx { h: base + SCENERY_EXTRA + 24., ..large };
        assert_eq!(calendar_size(&st, small).1, base);
        assert_eq!(calendar_size(&st, Ctx { w: 355., ..large }).1, base);
        st.cfg.look.finish = Finish::Sunset;
        assert_eq!(calendar_size(&st, large).1, base + SCENERY_EXTRA);
        st.look.transparency = false;
        assert_eq!(calendar_size(&st, large).1, base);
        st.look.transparency = true;
        st.cfg.look.glass = Glass::Solid;
        assert_eq!(calendar_size(&st, large).1, base);
        st.cfg.look.glass = Glass::Live;
        st.cfg.look.finish = Finish::Classic;
        assert_eq!(calendar_size(&st, large).1, base);
    }
}
