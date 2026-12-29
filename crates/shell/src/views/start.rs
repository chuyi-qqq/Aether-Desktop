// Modified by Aether Desktop contributors on 2026-12-27, based on Smooth 0.6.0.
//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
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
    ui.p.fill(r, 14., c.text.alpha(0.043));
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
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let pins = pinned(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if !show_apps(st) { 0.0 } else { 48.0 + 5.2 * ITEM };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (670.0f32.min(ctx.w - 24.), (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let mut list = 30. + pinned(st).len().div_ceil(COLS).max(1) as f32 * TILE + if recent(st) > 0 { 34. + recent(st).div_ceil(2) as f32 * 48. } else { 0. };
    if show_apps(st) {
        list += 42.;
        index(ui, &mut a, list);
        list += st.app_groups.iter().map(|(_, items)| section_size(items.len())).sum::<f32>();
    }
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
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
    let spot = ui.spot(q, &name, 13., Act::Launch(id.into()));
    spot.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    spot.tip = Some(name.clone());
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.p.text(&name, rect(q.x + 1., q.bottom() - 31., q.w - 2., 30.), smooth_compose::TextStyle { size: 11.8, weight: 450, color: ui.c.text, align: smooth_compose::Align::Center, wrap: true });
}

pub fn body(ui: &mut Ui) {
    if searching(ui.st) {
        return result_rows(ui);
    }
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, id);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    if !show_apps(st) {
        return;
    }
    let mut top = a.cut_top(42.).inset(6., 0.);
    ui.right(&format!("{} 个应用", st.app_groups.iter().map(|(_, items)| items.len()).sum::<usize>()), top.cut_right(100.), 12., 450, c.dim);
    ui.text(tr("All apps"), top, 13., 600, c.dim);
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
fn result_rows(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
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
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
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
