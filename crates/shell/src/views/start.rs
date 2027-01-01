// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Start and search are one panel: typing turns the first into the second.
use super::finish::Tone;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::AppCategory;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 5;
const TILE: f32 = 91.0;
const GROUP: f32 = 33.;
const ITEM: f32 = 45.;
const ALPHA: &str = "#ABCDEFGHIJKLMNOPQRSTUVWXYZ";

// Keep the full catalog for explicit searches, window matching and user pins.
fn is_action(app: &smooth_platform::apps::App) -> bool {
    if app.action_only {
        return true;
    }
    let name = app.name.trim().to_lowercase();
    let file = app.target.rsplit(['/', '\\']).next().unwrap_or("").to_ascii_lowercase();
    let exe = file.strip_suffix(".exe").unwrap_or(&file);
    let uninstaller = matches!(exe, "uninstall" | "uninst" | "uninstaller" | "unwise") || exe.strip_prefix("unins").is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()));
    if uninstaller
        || name.is_empty()
        || name.starts_with("卸载")
        || name.ends_with("卸载")
        || name.starts_with("解除安装")
        || name == "uninstall"
        || name.starts_with("uninstall ")
        || name.ends_with(" uninstall")
    {
        return true;
    }
    let compact = name.split_whitespace().collect::<String>();
    matches!(
        compact.as_str(),
        "新建文档"
            | "新建文字文档"
            | "新建表格"
            | "新建电子表格"
            | "新建幻灯片"
            | "新建演示文稿"
            | "新建演示"
            | "新建pdf"
            | "新建pdf文档"
            | "newdocument"
            | "newspreadsheet"
            | "newpresentation"
            | "newpdf"
            | "newpdfdocument"
            | "readme"
            | "releasenotes"
            | "使用说明"
            | "官方网站"
            | "用户手册"
            | "用户指南"
    ) || name.ends_with(" official website")
        || name.ends_with("官方网站")
}

pub fn groups(apps: &[smooth_platform::apps::App]) -> Vec<(char, Vec<usize>)> {
    use windows::{core::HSTRING, Globalization::Collation::CharacterGroupings};
    // ASCII initials are already known and do not need the WinRT collation service.
    let collator = std::cell::LazyCell::new(|| CharacterGroupings::Create(&HSTRING::from("zh-Hans-CN")).or_else(|_| CharacterGroupings::new()).ok());
    let mut groups = std::collections::BTreeMap::<char, Vec<usize>>::new();
    let mut seen = std::collections::HashSet::new();
    for (i, app) in apps.iter().enumerate() {
        if is_action(app) {
            continue;
        }
        let name = app.name.trim();
        let identity = if app.target.is_empty() { &app.id } else { &app.target };
        if !identity.is_empty() && !seen.insert((name.to_lowercase(), identity.to_lowercase())) {
            continue;
        }
        let ch = name.chars().next().unwrap_or('#');
        let group = if ch.is_ascii_alphabetic() {
            ch.to_ascii_uppercase()
        } else if ch.is_ascii() {
            '#'
        } else {
            collator.as_ref().and_then(|c| c.Lookup(&HSTRING::from(name)).ok()).and_then(|s| s.to_string_lossy().chars().find(char::is_ascii_alphabetic)).map(|x| x.to_ascii_uppercase()).unwrap_or('#')
        };
        groups.entry(group).or_default().push(i);
    }
    for row in groups.values_mut() {
        row.sort_by_cached_key(|i| apps[*i].name.to_lowercase());
    }
    groups.into_iter().collect()
}
pub fn regroup(st: &mut State) {
    st.app_groups = groups(&st.apps);
    folders(st);
}

pub fn folders(st: &mut State) {
    st.folders = AppCategory::ALL.iter().map(|&k| (k, Vec::new())).collect();
    for &i in st.app_groups.iter().flat_map(|(_, v)| v) {
        let a = &st.apps[i];
        let category = st.cfg.search.categories.get(&a.id).copied().unwrap_or_else(|| crate::catalog::automatic(a));
        if let Some((_, items)) = st.folders.iter_mut().find(|(k, _)| *k == category) {
            items.push(i)
        }
    }
    st.folders.retain(|(_, v)| !v.is_empty());
    if st.cfg.search.alphabetic || !show_apps(st) || current(st).is_none() {
        st.folder = None
    }
}
pub fn category_name(category: AppCategory) -> &'static str {
    use AppCategory::*;
    match category {
        Games => tr("Gaming"),
        Chat => tr("Social"),
        Media => tr("Music & video"),
        Creative => tr("Creative"),
        Office => tr("Productivity"),
        Dev => tr("Development"),
        Ai => tr("AI assistants"),
        Web => tr("Browsers"),
        Files => tr("File tools"),
        Tools => tr("Utilities"),
        System => tr("System tools"),
        Life => tr("Lifestyle"),
        Other => tr("Other apps"),
    }
}
fn current(st: &State) -> Option<(AppCategory, &[usize])> {
    let key = st.folder?;
    st.folders.iter().find(|(k, _)| *k == key).map(|(_, v)| (key, v.as_slice()))
}

const FOLDER_ROW: f32 = 94.;
const FOLDER_GAP: f32 = 10.;
fn folder_columns(w: f32) -> usize {
    if w >= 555. {
        3
    } else if w >= 350. {
        2
    } else {
        1
    }
}
fn grid_columns(w: f32) -> usize {
    ((w / 93.) as usize).clamp(2, 6)
}
fn pin_count(st: &State) -> usize {
    let n = st.cfg.bar.start_pins.as_ref().map_or_else(|| st.pins().len(), Vec::len);
    if show_apps(st) && !st.more_pins {
        n.min(COLS)
    } else {
        n
    }
}
fn pin_height(st: &State) -> f32 {
    let n = pin_count(st);
    if n == 0 && show_apps(st) {
        0.
    } else {
        30. + n.div_ceil(COLS).max(1) as f32 * TILE
    }
}
fn recent_height(st: &State) -> f32 {
    if recent(st) > 0 {
        34. + recent(st).div_ceil(2) as f32 * 48.
    } else {
        0.
    }
}

fn inside_height(count: usize, width: f32) -> f32 {
    if count <= 4 {
        count.div_ceil(2) as f32 * 64. + 8.
    } else {
        TILE * count.div_ceil(grid_columns(width)) as f32 + 8.
    }
}
fn library(ui: &mut Ui, a: &mut Rect) -> f32 {
    let st = ui.st;
    let mut row = a.cut_top(48.).inset(2., 6.);
    let total: usize = st.folders.iter().map(|(_, v)| v.len()).sum();
    if let Some((cat, items)) = current(st) {
        ui.button(row.cut_left(102.), Some(g::BACK), tr("Back"), Kind::Normal, Act::StartFolder(None));
        row.cut_left(14.);
        ui.text(&format!("{}   ·   {}", category_name(cat), items.len()), row, 16., 650, ui.c.text);
        return inside_height(items.len(), a.w);
    }
    let alpha = st.cfg.search.alphabetic;
    let tabs = row.cut_right(174.0f32.min(row.w * 0.52));
    ui.segments(tabs, &[(tr("Categories").into(), !alpha, Act::StartList(false)), ("A–Z".into(), alpha, Act::StartList(true))]);
    ui.text(&format!("{}   ·   {total}", tr("App library")), row.inset(4., 0.), 16., 650, ui.c.text);
    let top = pin_height(st);
    if alpha {
        let first = top + recent_height(st) + 8.;
        index(ui, a, first);
        first + st.app_groups.iter().map(|(_, items)| section_size(items.len())).sum::<f32>()
    } else {
        top + 8. + FOLDER_ROW * st.folders.len().div_ceil(folder_columns(a.w)) as f32 + recent_height(st)
    }
}

fn folder_card(ui: &mut Ui, r: Rect, cat: AppCategory, items: &[usize]) {
    use AppCategory::*;
    let c = ui.c;
    let tone = match cat {
        Games | Dev | Life => Tone::Iris,
        Chat | Files | Tools => Tone::Mint,
        Media | Creative => Tone::Rose,
        System | Web | Other => Tone::Ocean,
        Office | Ai => Tone::Amber,
    };
    let ink = ui.ink(tone);
    let name = category_name(cat);
    let label = format!("{name} · {}", items.len());
    let spot = ui.spot(r, &label, 16., Act::StartFolder(Some(cat)));
    spot.tip = Some(label);
    if !ui.p.sees(r) {
        return;
    }
    ui.slab(r, 16., c.card);
    if ui.translucent() && ui.styled() {
        ui.p.fill_gradient(r, 16., &[(0., ink.alpha(0.135)), (1., ink.alpha(0.015))], true);
    }
    let mut inner = r.inset(11., 0.);
    let cover = inner.cut_left(64.).center(64., 64.);
    let base = rect(cover.x, cover.y + 6., cover.w, 58.);
    ui.p.fill(rect(cover.x, cover.y, 30., 18.), 6., ink.alpha(0.65));
    ui.p.fill(base, 12., ink.alpha(0.58));
    ui.p.fill(base.inset(4., 2.), 9., c.raised);
    let face = rect(base.x, base.y + 5., base.w, base.h - 4.);
    ui.p.fill(face, 11., c.raised);
    ui.p.fill_gradient(face, 11., &[(0., ink.alpha(0.14)), (1., ink.alpha(0.31))], false);
    ui.p.stroke(face, 11., 1. / ui.p.scale, smooth_core::color::Color::WHITE.alpha(if c.dark { 0.21 } else { 0.68 }));
    for (n, &i) in items.iter().take(4).enumerate() {
        let Some(app) = ui.st.apps.get(i) else { continue };
        let id = ui.st.cfg.bar.icons.get(&app.id).unwrap_or(&app.id);
        let pic = match items.len() {
            1 => face.center(33., 33.),
            2 => rect(face.x + 6. + n as f32 * 28., face.cy() - 12., 24., 24.),
            _ => rect(face.x + 9. + (n % 2) as f32 * 26., face.y + 4.5 + (n / 2) as f32 * 24., 20., 20.),
        };
        ui.picture(&IconRef::App(id.clone()), pic)
    }
    inner.cut_left(12.);
    let size = if ui.p.measure(name, 14., 650) > inner.w { 12. } else { 14. };
    ui.text(name, rect(inner.x, r.cy() - 23., inner.w, 24.), size, 650, c.text);
    let mut line = rect(inner.x, r.cy() + 4., inner.w, 20.);
    ui.p.icon(g::RIGHT, line.cut_right(14.), 11., c.dim);
    let count = match smooth_core::i18n::language_code() {
        "zh-cn" => format!("{} 个应用", items.len()),
        "zh-tw" => format!("{} 個應用程式", items.len()),
        _ => format!("{} {}", items.len(), if items.len() == 1 { tr("App") } else { tr("Apps") }),
    };
    ui.text(&count, line, 12., 500, c.dim);
}

fn category_rows(ui: &mut Ui, a: &mut Rect) {
    a.cut_top(8.);
    let cols = folder_columns(a.w);
    for chunk in ui.st.folders.chunks(cols) {
        let row = a.cut_top(FOLDER_ROW);
        for ((k, items), mut r) in chunk.iter().zip(row.columns(cols, FOLDER_GAP)) {
            r.cut_bottom(FOLDER_GAP);
            folder_card(ui, r, *k, items);
        }
    }
}
fn section_size(n: usize) -> f32 {
    GROUP + ITEM * n.div_ceil(2) as f32 + 6.
}
fn index_grid(height: f32) -> (usize, usize, f32) {
    let n = ALPHA.len() + 1;
    let cols = (2..=4).find(|cols| height >= n.div_ceil(*cols) as f32 * 23.).unwrap_or(4);
    let rows = n.div_ceil(cols);
    (cols, rows, (height / rows as f32).min(28.))
}

#[test]
fn index_cells_fit_short_and_tall_panels() {
    for height in [168., 200., 270., 320., 350., 492.] {
        let (cols, rows, h) = index_grid(height);
        assert!(cols * rows > ALPHA.len() && h >= 23. && h * rows as f32 <= height + 0.01);
    }
}

fn index(ui: &mut Ui, area: &mut Rect, top: f32) {
    let c = ui.c;
    let (cols, rows, h) = index_grid(area.h);
    let mut r = area.cut_right(4. + cols as f32 * 27.);
    area.cut_right(10.);
    r.h = h * rows as f32;
    if ui.styled() {
        ui.slab(r, 14., c.card);
    } else {
        ui.p.fill(r, 14., c.text.alpha(0.043));
    }
    let cell = |i: usize| rect(r.x + 2. + (i % cols) as f32 * 27., r.y + (i / cols) as f32 * h, 27., h);
    let up = cell(0);
    ui.p.icon(g::UP, up, 12., c.accent);
    ui.spot(up, "回到顶部", 8., Act::JumpStart(0.)).tip = Some("回到顶部".into());
    let mut y = top;
    for (i, ch) in ALPHA.chars().enumerate() {
        let q = cell(i + 1);
        let title = ch.to_string();
        let group = ui.st.app_groups.iter().find(|a| a.0 == ch);
        if let Some((_, items)) = group {
            if ui.styled() {
                ui.p.fill(q.inset(2., 2.), 7., c.accent.alpha(0.14));
            }
            ui.spot(q, &title, 8., Act::JumpStart(y)).tip = Some(format!("{ch} · {} 个应用", items.len()));
            y += section_size(items.len());
        }
        ui.center(&title, q, 12., 600, if group.is_some() { c.text } else { c.text.alpha(0.25) });
    }
}
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn show_apps(st: &State) -> bool {
    st.cfg.search.all_apps && !st.app_groups.is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if st.commands() {
        return (534.0f32.min(ctx.w - 24.), (2. * PAD + 48. + 12. + ROW * st.results.len().max(3) as f32 + 30.).min(ctx.h - 24.));
    }
    if st.local_results() {
        return (670.0f32.min(ctx.w - 24.), 308.0f32.min(ctx.h - 24.));
    }
    if st.searching() {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), (PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD).min(ctx.h - 24.));
    }
    let width = 670.0f32.min(ctx.w - 24.) - PAD * 2.;
    let list = shortcuts_height(st, ctx)
        + if let Some((_, items)) = current(st) {
            48. + inside_height(items.len(), width)
        } else if show_apps(st) {
            let folders = FOLDER_ROW * st.folders.len().div_ceil(folder_columns(width)) as f32;
            let content = if st.cfg.search.alphabetic { FOLDER_ROW * 4. } else { (folders + recent_height(st)).min(4. * FOLDER_ROW) };
            48. + content + 8. + pin_height(st).min(TILE + 30.)
        } else {
            pin_height(st).min(3. * TILE + 30.) + recent_height(st)
        };
    (670.0f32.min(ctx.w - 24.), (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

fn shortcuts_height(st: &State, ctx: Ctx) -> f32 {
    if st.cfg.look.finish != smooth_core::config::Finish::Classic && ctx.w >= 620. && ctx.h >= 530. {
        76.
    } else {
        0.
    }
}

fn shortcuts(ui: &mut Ui, strip: Rect) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let pending = st.todos.iter().filter(|todo| !todo.done).count();
    let timer = match &st.timer {
        Some(t) if t.paused.is_some() => tr("Paused").into(),
        Some(t) => format!("{} {}", t.left().as_secs().div_ceil(60).max(1), tr("min")),
        None if st.finished_focus.is_some() => tr("Finished").into(),
        None => format!("{} {}", st.cfg.home.focus_minutes, tr("min")),
    };
    let items = [
        (g::CALENDAR, Tone::Ocean, tr("Calendar"), smooth_core::i18n::weekday_short(today.weekday()).to_string(), Act::Open(What::Calendar)),
        (g::TODO, Tone::Mint, tr("To do"), format!("{}  {pending}", tr("Pending")), Act::Open(What::Todos)),
        (g::FOCUS, Tone::Iris, if st.timer.as_ref().is_some_and(|t| !t.focus) { tr("Timer") } else { tr("Focus") }, timer, Act::Open(What::Focus)),
        (g::APPS, Tone::Amber, tr("Command"), ">".into(), Act::Commands),
    ];
    for (q, (icon, tone, title, sub, act)) in strip.columns(4, 8.).into_iter().zip(items) {
        let ink = ui.ink(tone);
        ui.slab(q, 15., c.card);
        if ui.translucent() {
            ui.p.fill_gradient(q, 15., &[(0., ink.alpha(0.16)), (1., ink.alpha(0.025))], true);
        }
        let mut line = q.inset(11., 0.);
        let tile = line.cut_left(38.).center(36., 36.);
        ui.slab(tile, 11., c.raised);
        if icon == g::CALENDAR {
            ui.p.fill(rect(tile.x + 6., tile.y + 6., 24., 6.), 2., ink);
            ui.center(&today.d.to_string(), rect(tile.x, tile.y + 11., tile.w, 21.), 15., 700, ink);
        } else if icon == g::APPS {
            for j in 0..4 {
                ui.p.fill(rect(tile.x + 7. + (j % 2) as f32 * 12., tile.y + 7. + (j / 2) as f32 * 12., 9.5, 9.5), 3., ink.alpha(if j == 1 { 0.55 } else { 1. }));
            }
        } else {
            let g = tile.center(29., 29.);
            ui.p.scaled(g, g.w / 30., |p| super::bar::tool_icon(p, icon, ink));
        }
        line.cut_left(9.);
        let font = if ui.p.measure(title, 14., 650) > line.w { 12. } else { 14. };
        ui.text(title, rect(line.x, q.cy() - 20., line.w, 21.), font, 650, c.text);
        if icon == g::APPS {
            let key = rect(line.x, q.cy() + 3., 23., 16.);
            ui.p.fill(key, 5., ink.alpha(0.12));
            ui.center(">", key, 12., 700, ink);
            ui.text(tr("Search"), rect(key.right() + 5., key.y, line.w - 28., 16.), 11.5, 500, c.dim);
        } else {
            ui.text(&sub, rect(line.x, q.cy() + 1., line.w, 20.), 11.5, 500, c.dim);
        }
        let label = format!("{title} · {sub}");
        let spot = ui.spot(q, &label, 15., act);
        spot.tip = Some(label);
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut top = a.cut_top(48.0);
    a.cut_top(12.0);
    if st.commands() {
        ui.icon_button(top.cut_left(42.), g::BACK, tr("Back"), Act::QuickTools(None)).tip = Some(tr("Back").into());
        top.cut_left(6.);
        ui.field(top, Field::Search, tr("Command"), Some(g::SEARCH), 15.);
        let mut footer = a.cut_bottom(24.);
        if !st.results.is_empty() {
            ui.right(&format!("{} / {}", st.selected + 1, st.results.len()), footer.cut_right(58.), 11.5, 550, c.dim);
        }
        a.cut_bottom(6.);
        ui.text(&format!("↑ ↓   {}       Enter   {}       Esc   {}", tr("Choose"), tr("Open"), tr("Back")), footer, 11.5, 450, c.dim);
        if st.results.is_empty() {
            ui.empty(a, g::SEARCH, tr("Nothing found"), tr("Command"));
        } else {
            ui.out.body = Some((a, st.results.len() as f32 * ROW));
        }
        return;
    }
    if st.local_results() {
        ui.icon_button(top.cut_left(42.), g::BACK, tr("Back"), Act::QuickTools(None)).tip = Some(tr("Search").into());
        top.cut_left(6.);
        if !matches!(st.results.first().map(|h| &h.act), Some(Act::QuickTools(_))) {
            ui.button(top.cut_right(112.), None, tr("Examples"), Kind::Normal, Act::QuickTools(Some("")));
            top.cut_right(10.);
        }
        ui.field(top, Field::Search, tr("Quick tools"), Some(g::CALC), 15.);
        return tools(ui, a);
    }
    if !st.searching() {
        if shortcuts_height(st, ui.ctx) == 0. {
            let key = top.cut_right(44.);
            ui.slab(key, 12., c.card);
            ui.center(">", key, 18., 600, c.text);
            ui.spot(key, tr("Command"), 12., Act::Commands).tip = Some(tr("Command").to_owned());
            top.cut_right(8.);
        }
        ui.button(top.cut_right(140.), Some(g::CALC), tr("Quick tools"), if ui.styled() { Kind::Primary } else { Kind::Normal }, Act::QuickTools(Some(""))).tip =
            Some(format!("{}  ·  =", tr("Quick tools")));
        top.cut_right(10.);
    }
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    if st.searching() {
        return results(ui, a);
    }
    if shortcuts_height(st, ui.ctx) > 0. {
        shortcuts(ui, a.cut_top(66.));
        a.cut_top(10.);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let list = if show_apps(st) { library(ui, &mut a) } else { pin_height(st) + recent_height(st) };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0f32.min(foot.w - 128.));
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    if ui.styled() {
        ui.slab(q, 13., ui.c.card);
    }
    let spot = ui.spot(q, &name, 13., Act::Launch(id.into()));
    spot.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    spot.tip = Some(name.clone());
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + if ui.styled() { 8. } else { 12. }, 40.0, 40.0));
    ui.p.text(&name, rect(q.x + 1., q.bottom() - 31., q.w - 2., 30.), smooth_compose::TextStyle { size: 11.8, weight: 450, color: ui.c.text, align: smooth_compose::Align::Center, wrap: true });
}

fn section(ui: &Ui, mut r: Rect, glyph: char, title: &str) {
    if ui.styled() {
        ui.p.icon(glyph, r.cut_left(17.), 14., ui.ink(Tone::Ocean));
        r.cut_left(6.);
        ui.text(title, r, 13.5, 650, ui.c.text);
    } else {
        ui.text(title, r, 13., 600, ui.c.dim);
    }
}

pub fn body(ui: &mut Ui) {
    if ui.st.searching() {
        return result_rows(ui);
    }
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if let Some((_, items)) = current(st) {
        a.cut_top(8.);
        if items.len() <= 4 {
            let columns = items.len().min(2);
            for row in items.chunks(columns) {
                for (&i, mut r) in row.iter().zip(a.cut_top(64.).columns(columns, 8.)) {
                    let app = &st.apps[i];
                    r.cut_bottom(6.);
                    ui.slab(r, 14., c.card);
                    let hit = ui.spot(r, &app.name, 14., Act::Launch(app.id.clone()));
                    hit.alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
                    hit.tip = Some(app.name.clone());
                    let key = st.cfg.bar.icons.get(&app.id).unwrap_or(&app.id);
                    ui.picture(&IconRef::App(key.clone()), r.cut_left(60.).center(34., 34.));
                    r.cut_right(10.);
                    ui.text(&app.name, r, 14., 550, c.text);
                }
            }
            return;
        }
        let columns = grid_columns(a.w);
        for row in items.chunks(columns) {
            for (&i, r) in row.iter().zip(a.cut_top(TILE).columns(columns, 0.)) {
                if let Some(app) = st.apps.get(i) {
                    tile(ui, r, &app.id);
                }
            }
        }
        return;
    }
    let pins = pinned(st);
    if pin_height(st) > 0. {
        let mut head = a.cut_top(30.).inset(6., 0.);
        if pins.len() > COLS && show_apps(st) {
            let key = head.cut_right(114.);
            let glyph = if st.more_pins { g::UP } else { g::DOWN };
            let label = if st.more_pins { tr("Show less").into() } else { format!("{}  +{}", tr("more"), pins.len() - COLS) };
            ui.p.icon(glyph, rect(key.right() - 16., key.y, 16., key.h), 11., c.dim);
            ui.right(&label, rect(key.x, key.y, key.w - 22., key.h), 12., 550, c.dim);
            ui.spot(key, &label, 10., Act::StartMorePins);
        }
        section(ui, head, g::PIN, tr("Pinned"));
        if pins.is_empty() {
            ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
        }
        for row in pins[..pin_count(st)].chunks(COLS) {
            for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
                tile(ui, r, id);
            }
        }
    }
    if show_apps(st) && !st.cfg.search.alphabetic {
        category_rows(ui, &mut a)
    }
    if recent(st) > 0 {
        section(ui, a.cut_top(34.).inset(6., 0.), g::CLOCK, tr("Recent"));
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                if ui.styled() {
                    ui.slab(r, 12., c.card);
                }
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    if !show_apps(st) || !st.cfg.search.alphabetic {
        return;
    }
    a.cut_top(8.);
    for (letter, items) in &st.app_groups {
        let mut band = a.cut_top(GROUP).inset(6., 0.);
        let badge = band.cut_left(25.).center(24., 24.);
        ui.p.fill(badge, 7., c.accent.alpha(0.16));
        ui.center(&letter.to_string(), badge, 13., 650, c.accent);
        band.cut_left(9.);
        ui.p.fill(band.center(band.w, 1.), 0., c.line);
        for row in items.chunks(2) {
            for (i, r) in row.iter().zip(a.cut_top(ITEM).columns(2, 8.)) {
                let Some(app) = st.apps.get(*i) else { continue };
                let title = &app.name;
                let id = &app.id;
                let mut q = r.inset(1., 1.5);
                let item = ui.spot(q, title, 10., Act::Launch(id.clone()));
                item.alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
                item.tip = Some(title.clone());
                q.cut_left(7.);
                let key = st.cfg.bar.icons.get(id).unwrap_or(id);
                ui.picture(&IconRef::App(key.clone()), q.cut_left(31.).center(28., 28.));
                q.cut_left(10.);
                ui.text(title, q, 13., 500, c.text);
            }
        }
        a.cut_top(6.);
    }
}
fn conversions(ui: &mut Ui, area: &mut Rect) {
    if area.h < 142. {
        return;
    }
    let presets = ["1 GiB → GB", "25 °C → °F", "60 kg → lb", "90 km/h → m/s"];
    let row = area.cut_bottom(34.);
    area.cut_bottom(10.);
    for (r, q) in row.columns(presets.len(), 8.).into_iter().zip(presets) {
        ui.button(r, None, q, Kind::Normal, Act::QuickTools(Some(q)));
    }
}

fn tools(ui: &mut Ui, mut area: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(first) = st.results.first() else {
        conversions(ui, &mut area);
        ui.card(area);
        ui.center(tr("Check the expression"), area, 15., 550, c.dim);
        return;
    };
    if matches!(first.act, Act::QuickTools(_)) {
        let gap = 8.;
        let h = (area.h - gap * 2.) / 3.;
        for (row, pair) in st.results.chunks(2).enumerate() {
            for (col, (item, r)) in pair.iter().zip(area.cut_top(h).columns(2, gap)).enumerate() {
                let on = row * 2 + col == st.selected;
                if ui.styled() {
                    ui.slab(r, 14., c.card);
                    if on {
                        ui.p.fill(r, 14., c.accent.alpha(0.095));
                        ui.p.stroke(r, 14., 1.5, c.accent);
                    }
                } else {
                    ui.p.fill(r, 14., if on { c.accent.alpha(0.17) } else { c.card });
                }
                let mut label = r.inset(12., 0.);
                let icon = label.cut_left(34.).center(34., 34.);
                let tone = match row * 2 + col {
                    1 => Tone::Mint,
                    2 => Tone::Amber,
                    3 => Tone::Iris,
                    4 => Tone::Rose,
                    _ => Tone::Ocean,
                };
                let ink = if ui.styled() { ui.ink(tone) } else { c.text };
                ui.p.fill(
                    icon,
                    11.,
                    if on {
                        c.accent
                    } else if ui.styled() {
                        ink.alpha(0.14)
                    } else {
                        c.track
                    },
                );
                if let IconRef::Glyph(gl) = item.icon {
                    ui.p.icon(gl, icon, 17., if on { c.on_accent } else { ink });
                }
                label.cut_left(11.);
                ui.p.icon(g::RIGHT, label.cut_right(16.), 11., c.faint);
                ui.text(&item.title, rect(label.x, r.cy() - 20., label.w, 21.), 14., 600, c.text);
                ui.text(&item.sub, rect(label.x, r.cy() + 1., label.w, 19.), 12., 400, c.dim);
                ui.spot(r, &format!("{} · {}", item.title, item.sub), 14., item.act.clone()).role = Role::Radio(on);
            }
            area.cut_top(gap);
        }
        return;
    }
    if let IconRef::Swatch(colour) = first.icon {
        use smooth_core::color::Color;
        let sample = area.cut_left(area.w * 0.33);
        ui.p.fill(sample, 16., colour);
        ui.p.stroke(sample, 16., 1., c.text.alpha(0.14));
        let ink = if colour.contrast(Color::WHITE) > colour.contrast(Color::BLACK) { Color::WHITE } else { Color::BLACK };
        ui.center("Aa", sample, 42., 650, ink);
        area.cut_left(12.);
        let h = (area.h - 16.) / 3.;
        for (i, item) in st.results.iter().enumerate() {
            let r = area.cut_top(h);
            let active = i == st.selected;
            ui.p.fill(r, 14., if active { c.accent.alpha(0.17) } else { c.card });
            let mut text = r.inset(14., 0.);
            ui.text(item.kind, text.cut_left(54.), 12., 600, c.dim);
            ui.p.icon(g::COPY, text.cut_right(24.), 15., c.dim);
            ui.text(&item.title, text, 15., 600, c.text);
            ui.spot(r, &format!("{} {}", tr("Copy"), item.title), 14., Act::Result(i)).role = Role::Radio(active);
            area.cut_top(8.);
        }
        return;
    }
    if matches!(first.icon, IconRef::Glyph(g::REFRESH | g::SPEED)) {
        conversions(ui, &mut area);
    }
    let buttons = area.cut_bottom(44.);
    area.cut_bottom(12.);
    ui.p.fill(area, 16., c.accent.alpha(0.12));
    let mut content = area.inset(20., 0.);
    let badge = content.cut_left(50.).center(50., 50.);
    ui.p.fill(badge, 15., c.accent);
    if let IconRef::Glyph(gl) = first.icon {
        ui.p.icon(gl, badge, 23., c.on_accent);
    }
    content.cut_left(18.);
    let label = if first.sub.is_empty() { first.kind.to_owned() } else { format!("{}  ·  {}", first.kind, first.sub) };
    ui.text(&label, rect(content.x, area.cy() - 36., content.w, 22.), 14., 500, c.dim);
    let size = if ui.p.measure(&first.title, 32., 650) > content.w { 20. } else { 32. };
    ui.text(&first.title, rect(content.x, area.cy() - 13., content.w, 48.), size, 650, c.text);
    let mut cells = buttons.columns(1 + first.more.len(), 10.).into_iter();
    ui.button(cells.next().unwrap(), Some(g::COPY), tr("Copy"), Kind::Primary, Act::Result(0));
    for ((icon, label, action), cell) in first.more.iter().zip(cells) {
        let alt = ui.button(cell, Some(*icon), label, Kind::Normal, action.clone());
        if *label == first.more[0].1 {
            alt.tip = Some(format!("{label}  ·  Ctrl + Enter"));
        }
    }
}

fn result_rows(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let commands = st.commands();
    for (i, h) in st.results.iter().take(st.result_count()).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        if commands {
            let tone = match h.act {
                Act::Open(What::Todos | What::Quick(_)) => Tone::Mint,
                Act::Open(What::Player | What::Focus) => Tone::Iris,
                Act::Open(What::Weather | What::Home) => Tone::Amber,
                _ => Tone::Ocean,
            };
            let ink = ui.ink(tone);
            if i == st.selected {
                ui.p.fill(q, 13., ink.alpha(0.12));
            }
            let tile = r.cut_left(35.).center(34., 34.);
            ui.p.fill(tile, 10., ink.alpha(0.14));
            if let IconRef::Glyph(gl) = h.icon {
                ui.p.icon(gl, tile, 17., ink);
            }
            r.cut_left(12.);
            if i == st.selected {
                let cap = r.cut_right(52.).center(50., 22.);
                ui.p.fill(cap, 6., ink.alpha(0.13));
                ui.center("Enter", cap, 11.5, 550, ink);
            } else {
                ui.p.icon(g::RIGHT, r.cut_right(52.).center(24., 24.), 11., c.dim);
            }
            r.cut_right(10.);
            ui.right(&h.sub, r.cut_right(92.), 12., 500, c.dim);
            ui.text(&h.title, r, 14., 600, c.text);
            continue;
        }
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
}
fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    let admin = st.results.get(st.selected).is_some_and(|h| h.more.iter().any(|m| matches!(m.2, Act::Admin(_))));
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Back"))] {
        if key == "Ctrl + Enter" && !admin {
            continue;
        }
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    ui.out.body = Some((a, ROW * st.results.len().min(ROWS) as f32));
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    if side.h < CARD - 32. + if file { 14. } else { 0. } {
        let button = side.cut_bottom(36.);
        ui.center(&h.title, side.cut_top(24.), 14., 600, c.text);
        if side.h >= 24. {
            ui.center(h.kind, side.cut_top(20.), 12., 400, c.dim);
        }
        ui.button(button, None, tr("Open"), Kind::Primary, Act::Result(st.selected));
        return;
    }
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

#[cfg(test)]
mod group_tests {
    use super::*;
    #[test]
    fn category_view_is_a_partition_and_respects_overrides() {
        use AppCategory::*;
        let mut st = State::new(Default::default(), smooth_platform::util::SystemLook { dark: false, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.apps = ["ChatGPT", "Bandizip", "Uninstall", "Calculator"].map(|name| smooth_platform::apps::App { name: name.into(), id: name.into(), ..Default::default() }).to_vec();
        st.apps[0].category = Some(3);
        regroup(&mut st);
        assert_eq!(st.folders, [(Games, vec![0]), (Files, vec![1]), (Tools, vec![3])]);
        st.folder = Some(Games);
        st.cfg.search.categories.insert("ChatGPT".into(), Files);
        folders(&mut st);
        assert_eq!(st.folder, None);
        assert_eq!(st.folders, [(Files, vec![1, 0]), (Tools, vec![3])]);
        st.cfg.search.categories.clear();
        st.apps.remove(1);
        regroup(&mut st);
        assert_eq!(st.folders, [(Games, vec![0]), (Tools, vec![2])]);
    }

    #[test]
    fn drawer_skips_actions_without_renumbering_real_apps() {
        let names =
            ["卸载", "卸载音乐", "WeGame卸载", "Uninstall", "新建 PDF", "新建幻灯片", "新建文档", "新建表格", "New Presentation", "ONLYOFFICE", "Xbox", "新手盒子BETA", "性能监视器", "Windows 设置"];
        let apps = names.map(|name| smooth_platform::apps::App { name: name.into(), ..Default::default() });
        let mut visible: Vec<_> = groups(&apps).into_iter().flat_map(|(_, v)| v).collect();
        visible.sort_unstable();
        assert_eq!(visible, (9..names.len()).collect::<Vec<_>>());
        assert_eq!(apps[0].name, "卸载");
        assert!(groups(&apps[..9]).is_empty());
    }

    #[test]
    fn auxiliary_links_stay_searchable_but_do_not_get_a_letter() {
        let apps = ["Transfer", "Voice", "Keyboard"].map(|name| smooth_platform::apps::App { name: name.into(), action_only: name != "Keyboard", ..Default::default() });
        assert_eq!(groups(&apps), vec![('K', vec![2])]);
        assert_eq!(apps[0].name, "Transfer");
    }

    #[test]
    fn distinguish_shared_launchers_and_duplicate_links() {
        let apps = [("Editor", "app.exe"), ("editor ", "APP.EXE"), ("Recorder", "app.exe"), ("Editor", "other.exe"), ("Remove", "unins000.exe"), ("Uninstaller Pro", "pro.exe")]
            .map(|(name, target)| smooth_platform::apps::App { name: name.into(), target: target.into(), ..Default::default() });
        let mut visible: Vec<_> = groups(&apps).into_iter().flat_map(|(_, v)| v).collect();
        visible.sort_unstable();
        assert_eq!(visible, [0, 2, 3, 5]);
    }

    #[test]
    #[ignore = "read-only check of the current Windows app catalog"]
    fn local_drawer_inventory() {
        use windows::Win32::System::WinRT::*;
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED).unwrap() };
        let apps = smooth_platform::apps::installed();
        let visible: Vec<_> = groups(&apps).into_iter().flat_map(|(_, v)| v).collect();
        assert!(!visible.is_empty());
        assert!(visible.iter().all(|&i| !is_action(&apps[i])));
        for app in apps.iter().filter(|a| !is_action(a)) {
            assert!(visible.iter().any(|&i| apps[i].name.trim().to_lowercase() == app.name.trim().to_lowercase()));
        }
        let uninstall = apps.iter().filter(|a| a.name.contains("卸载") || a.name.to_ascii_lowercase().starts_with("uninstall")).count();
        let create = apps.iter().filter(|a| a.name.starts_with("新建") && is_action(a)).count();
        println!("catalog={} visible={} uninstall={} create={}", apps.len(), visible.len(), uninstall, create);
        unsafe { RoUninitialize() };
    }

    #[test]
    fn index_partitions_apps_without_duplicates() {
        let apps = ["7-zip", "Alpaca", "beta", "aZ", " 中文", "!App"].map(|s| smooth_platform::apps::App { name: s.into(), ..Default::default() });
        let g = groups(&apps);
        assert_eq!(g.iter().find(|a| a.0 == 'A').unwrap().1, vec![1, 3]);
        assert_eq!(g.iter().map(|a| a.1.len()).sum::<usize>(), apps.len());
        assert!(g.iter().all(|(c, _)| ALPHA.contains(*c)));
    }
    #[test]
    #[ignore = "requires Windows Chinese collation"]
    fn pinyin() {
        use windows::Win32::System::WinRT::*;
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED).unwrap() };
        let apps = ["中文", "浏览器", "设置", "微信", "计算器"].map(|s| smooth_platform::apps::App { name: s.into(), ..Default::default() });
        let g = groups(&apps);
        assert_eq!(g.iter().map(|a| a.0).collect::<String>(), "JLSWZ");
        unsafe { RoUninitialize() };
    }
}
