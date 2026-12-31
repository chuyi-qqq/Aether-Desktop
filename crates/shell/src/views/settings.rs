// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Settings. Each page is a list of rows; every change applies at once.
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 936.0;
pub const H: f32 = 650.0;
const NAV: f32 = 198.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

pub fn draw(ui: &mut Ui, p: Page) {
    use crate::aether::{section, GROUPS};
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(if a.w < 790.0 { 160.0 } else { NAV }).inset(13.0, 17.0);
    let mut top = nav.cut_top(45.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(32.0).center(31.0, 31.0));
    top.cut_left(10.0);
    ui.text("Aether", top.cut_top(26.0), 18.0, 650, c.text);
    ui.text(concat!("v", env!("CARGO_PKG_VERSION")), top, 11.0, 450, c.dim);
    nav.cut_top(18.0);
    let foot = nav.cut_bottom(38.0);
    ui.button(foot, Some(g::POWER), "退出并恢复", Kind::Quiet, Act::Quit).detail = "退出 Aether 并恢复 Windows 任务栏".into();
    let row_h = ((nav.h - 12.0) / GROUPS.len() as f32).min(54.0);
    let mut active = GROUPS[0];
    for (i, (name, gl, pages)) in GROUPS.into_iter().enumerate() {
        if i == 1 || i == 4 {
            nav.cut_top(6.0);
        }
        let r = nav.cut_top(row_h).inset(0.0, 3.0);
        let on = pages.contains(&p);
        if on {
            active = (name, gl, pages);
            ui.p.fill(r, 13., c.accent.alpha(0.12));
            ui.p.fill(rect(r.x + 4.0, r.cy() - 9.0, 3.0, 18.0), 1.5, c.accent);
        }
        ui.spot(r, name, 13.0, Act::Open(What::Settings(pages[0]))).role = Role::Radio(on);
        let mut q = r.inset(14.0, 0.0);
        ui.p.icon(gl, q.cut_left(22.0), 17.5, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 14.0, if on { 650 } else { 450 }, c.text);
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(if a.w < 600.0 { 14.0 } else { 25.0 }, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    let query = ui.st.draft(Field::SettingsSearch).trim();
    let mut search = head.cut_right((head.w * 0.58).clamp(160., 310.)).inset(5., 4.);
    if !query.is_empty() {
        ui.icon_button(search.cut_right(32.), g::CLOSE, "清空搜索", Act::ClearSettingsSearch);
    }
    ui.field(search, Field::SettingsSearch, "搜索设置   Ctrl+F", Some(g::SEARCH), 13.);
    if !query.is_empty() {
        let hits = find(ui, a.w, query);
        ui.text("搜索结果", head, 20., 650, c.text);
        let mut summary = a.cut_top(40.).inset(3., 0.);
        if summary.w >= 296. {
            ui.right("↑ ↓ 选择    Enter 定位    Esc 清空", summary.cut_right(196.), 12., 400, c.dim);
        }
        let count = hits.len();
        let current = (ui.st.settings_selected + 1).min(count);
        ui.text(&format!("{current} / {count} 项设置"), summary, 13., 500, c.dim);
        a.cut_top(12.);
        ui.out.body = Some((a, (hits.len() as f32 * 62. + 12.).max(140.)));
        ui.out.settings_hits = Some(Rc::new(hits));
        return;
    }
    if ui.st.search_return.is_some() {
        ui.icon_button(head.cut_left(38.).center(32., 32.), g::BACK, "返回搜索结果   Esc", Act::BackToSearch);
    }
    ui.text(active.0, head, 21.0, 650, c.text);
    let mut tabs = a.cut_top(40.0);
    ui.p.fill(rect(tabs.x, tabs.bottom() - 1.0, tabs.w, 1.0), 0.0, c.line);
    let max = tabs.w / active.2.len() as f32;
    for &item in active.2 {
        let label = section(item);
        let w = ui.p.measure(label, 13.5, 600);
        let r = tabs.cut_left((w + 32.0).min(max));
        let selected = p == item;
        ui.center(label, r, 13.5, if selected { 650 } else { 450 }, if selected { c.text } else { c.dim });
        if selected {
            ui.p.fill(rect(r.cx() - w / 2.0, r.bottom() - 2.5, w, 2.5), 1.25, c.accent);
        }
        ui.spot(r.inset(1.0, 2.0), label, 10.0, Act::Open(What::Settings(item))).role = Role::Radio(selected);
    }
    a.cut_top(12.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true, index: None };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    if let Some(hits) = ui.out.settings_hits.clone() {
        if hits.is_empty() {
            ui.empty(a, g::SEARCH, "没有匹配的设置", "试试「媒体中心」「托盘」或「快捷键」");
        }
        for (i, hit) in hits.iter().enumerate() {
            let row = rect(a.x, a.y + 62. * i as f32 + 3., a.w, 56.);
            let c = ui.c;
            let selected = i == ui.st.settings_selected.min(hits.len() - 1);
            ui.p.fill(row, ROW_RADIUS, if selected { c.card.mix(c.accent, 0.13) } else { c.card });
            if selected {
                ui.out.ring = Some((row.inset(1., 1.), ROW_RADIUS));
            }
            let mut line = row.inset(15., 7.);
            ui.p.icon(hit.glyph, line.cut_left(22.), 17., if selected { c.accent } else { c.dim });
            line.cut_left(12.);
            ui.p.icon(g::RIGHT, line.cut_right(22.), 12., c.dim);
            if let Some(on) = hit.on {
                ui.center(if on { "已开启" } else { "已关闭" }, line.cut_right(60.), 12., 500, if on { c.accent } else { c.dim });
            }
            ui.text(&hit.title, line.cut_top(23.), 14., 600, c.text);
            ui.text(&hit.path, line, 12., 400, c.dim);
            ui.spot(row, &hit.title, ROW_RADIUS, hit.action(i)).detail = match hit.on {
                Some(on) => format!("{} · {}", hit.path, if on { "已开启" } else { "已关闭" }),
                None => hit.path.clone(),
            };
        }
        return;
    }
    rows(&mut List { ui, a, dry: false, index: None }, p);
}

#[derive(Clone)]
pub struct Hit {
    title: String,
    path: String,
    page: Page,
    y: f32,
    rank: u8,
    glyph: char,
    on: Option<bool>,
}
impl Hit {
    pub fn action(&self, index: usize) -> Act {
        Act::FindSetting(self.page, self.y, index)
    }
}

fn compact(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn rank(words: &[String], title: &str, context: &str) -> Option<u8> {
    if words.is_empty() {
        return None;
    }

    let mut score = 0;
    for w in words {
        if title == *w {
            continue;
        }
        if title.contains(w) {
            score += 1;
        } else if context.contains(w) {
            score += 3;
        } else {
            return None;
        }
    }
    Some(score)
}

struct Candidate {
    hit: Hit,
    title: String,
    context: String,
    fallback: bool,
}
pub struct Catalog {
    width: f32,
    pages: Vec<Vec<Candidate>>,
}
struct Index {
    page: Page,
    group: &'static str,
    glyph: char,
    section: String,
    candidates: Vec<Candidate>,
}
impl Index {
    fn push(&mut self, title: &str, sub: &str, y: f32) {
        let tab = crate::aether::section(self.page);
        let path = if self.section == tab { format!("{}  ›  {tab}", self.group) } else { format!("{}  ›  {tab}  ›  {}", self.group, self.section) };
        let alias = match title {
            t if t == tr("Start with Windows") => crate::aether::aliases(Page::General),
            "游戏免打扰" => crate::aether::aliases(Page::Games),
            "输入法指示器" => crate::aether::aliases(Page::Bar),
            "Dock 歌词" => crate::aether::aliases(Page::Home),
            "媒体中心" => "网易云 音乐 播放器 music media",
            "Antigravity" => "反重力",
            "显示工具区" => "文件管理 任务管理 AI 额度 图标 固定",
            "布局预设" => "极简 晨光 双栏 专注 恢复预设",
            "底栏尺寸" => "dock 大小 图标 缩放",
            "优先使用 Arke" => "资源管理器 文件夹 文件管理 Win+E 系统入口",
            "优先使用 Argus" => "任务管理器 taskmgr 进程",
            "底栏性能监控" => "cpu gpu 内存 磁盘 网络",
            _ => "",
        };
        self.candidates.push(Candidate {
            hit: Hit { title: title.to_owned(), path: path.clone(), page: self.page, y, rank: 0, glyph: self.glyph, on: None },
            title: compact(title),
            context: compact(&format!("{path} {sub} {alias}")),
            fallback: false,
        });
    }
}
fn build_index(ui: &mut Ui, width: f32) -> Catalog {
    let mut catalog = Catalog { width, pages: Vec::new() };
    for (group, glyph, pages) in crate::aether::GROUPS {
        for &page in pages {
            let tab = crate::aether::section(page);
            let index = Index { page, group, glyph, section: tab.into(), candidates: Vec::new() };
            let mut l = List { ui, a: rect(0., 0., width, 1e5), dry: true, index: Some(index) };
            rows(&mut l, page);
            let mut index = l.index.unwrap();
            index.section = "打开页面".into();
            index.push(tab, if page == Page::Ai { "Codex 反重力 Antigravity DSH" } else { "" }, 0.);
            index.candidates.last_mut().unwrap().fallback = page != Page::Ai;
            catalog.pages.push(index.candidates);
        }
    }
    catalog
}
fn find(ui: &mut Ui, width: f32, query: &str) -> Vec<Hit> {
    let words: Vec<_> = query.split_whitespace().map(compact).filter(|w| !w.is_empty()).take(12).collect();
    if words.is_empty() {
        return vec![];
    }
    if ui.st.settings_index.borrow().as_ref().is_none_or(|c| c.width != width) {
        let catalog = build_index(ui, width);
        ui.st.settings_index.replace(Some(catalog));
    }
    let mut hits = Vec::new();
    for page in &ui.st.settings_index.borrow().as_ref().unwrap().pages {
        let first = hits.len();
        for c in page {
            if c.fallback && first != hits.len() {
                continue;
            }
            if let Some(rank) = rank(&words, &c.title, &c.context) {
                hits.push(Hit { rank, ..c.hit.clone() });
            }
        }
    }
    hits.sort_by_key(|v| (v.rank, v.page == Page::Ai || v.page == Page::About));
    hits
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    index: Option<Index>,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        if let Some(index) = &mut self.index {
            index.section = s.to_owned();
            if s == "布局预设" {
                index.push(s, "", self.a.y);
            }
        }
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        if let Some(index) = &mut self.index {
            index.push(title, sub, self.a.y);
        }
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        if self.ui.st.setting_target.is_some_and(|y| (r.y - 3. - y).abs() < 1.) {
            self.ui.p.stroke(r.inset(1., 1.), ROW_RADIUS, 1.5, c.accent);
        }
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.dim);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        } else if let Some(item) = self.index.as_mut().and_then(|index| index.candidates.last_mut()) {
            item.hit.on = Some(on);
            if title == "媒体中心" && !on {
                item.context.push_str(&compact(crate::aether::aliases(Page::Home)));
            }
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        if self.dry {
            self.row(title, sub, 0.);
            return;
        }
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        if self.dry {
            self.row(title, sub, 0.);
            return;
        }
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

#[path = "modules.rs"]
mod modules;

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Performance => "性能监控",
        Island::Workspace => "工具 Dock",
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn thumbnail(ui: &mut Ui, r: Rect, i: usize) {
    use smooth_core::color::{rgb, Color};
    let (top, base) = [(0x5486e6, 0x151d4e), (0xfbc89d, 0x917cc7), (0x246866, 0x13243a)][i];
    ui.p.fill_gradient(r, 10.0, &[(0.0, rgb(top)), (1.0, rgb(base))], true);
    let w = r.w;
    let sky = Color::WHITE.alpha(0.36);
    if i == 1 {
        ui.p.fill(rect(r.x + 6.0, r.y + 6.0, w - 12.0, 8.0), 4.0, sky);
    }
    let a = rect(r.x + w * 0.13, r.y + 22.0, w * 0.48, 44.0);
    ui.p.fill(a, 6.0, Color::WHITE.alpha(0.22));
    let b = a.offset(w * 0.24, 6.0);
    ui.p.fill(b, 6.0, Color::BLACK.alpha(0.41));
    for j in 0..3 {
        ui.p.circle(b.x + 7.0 + 5.0 * j as f32, b.y + 7.0, 1.45, sky);
        ui.p.fill(rect(b.x + 7.0, b.y + 17.0 + 7.0 * j as f32, b.w * (0.65 - j as f32 * 0.10), 2.0), 1.0, sky);
    }
    let width = if i == 2 { 44.0 } else { w * 0.45 };
    let dock = rect(r.cx() - width / 2.0, r.bottom() - 18.0, width, 12.0);
    ui.p.fill(dock, 5.0, Color::WHITE.alpha(0.4));
    if i == 0 && w > 112.0 {
        for x in [dock.x - w * 0.19, dock.right() + 3.0] {
            ui.p.fill(rect(x, dock.y, w * 0.19 - 3.0, 12.0), 5.0, sky);
        }
    }
    let n = if i == 2 { 3 } else { 5 };
    for j in 0..n {
        let x = dock.cx() + (j - n / 2) as f32 * (width / n as f32).min(11.0);
        ui.p.fill(rect(x - 3.5, dock.cy() - 3.5, 7.0, 7.0), 2.2, rgb([0x739cff, 0xffbf56, 0x79dddc, 0xff828c, 0xf6f7ff][j as usize]));
    }
}

fn shortcuts(l: &mut List) {
    let columns = if l.a.w < 572. { 2 } else { 4 };
    let area = l.a.cut_top(74. * (4 / columns) as f32);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    let (st, c) = (ui.st, ui.c);
    let cfg = &st.cfg;
    let width = (area.w + 8.) / columns as f32 - 8.;
    for (i, (title, glyph, page, _)) in crate::aether::SHORTCUTS.into_iter().enumerate() {
        let row = rect(area.x + (i % columns) as f32 * (width + 8.), area.y + (i / columns) as f32 * 74. + 3., width, 66.);
        let (on, status) = match page {
            Page::Home if !cfg.home.media => (false, "媒体已关闭"),
            Page::Home if cfg.home.lyrics => (true, if cfg.home.lyrics_two_lines { "双行" } else { "单行" }),
            Page::Bar => (cfg.bar.input_indicator, "已开启"),
            Page::Games => (cfg.games.step_aside, "已开启"),
            Page::General => (st.autostart, "已开启"),
            _ => (false, "已关闭"),
        };
        let status = if !on && page != Page::Home { "已关闭" } else { status };
        ui.p.fill(row, ROW_RADIUS, c.card);
        let mut a = row.inset(12., 10.);
        if a.w >= 108. {
            ui.p.icon(glyph, a.cut_left(20.), 17., if on { c.accent } else { c.dim });
            a.cut_left(9.);
        }
        if a.w >= 93. {
            ui.p.icon(g::RIGHT, a.cut_right(12.), 10., c.dim);
        }
        ui.text(title, a.cut_top(23.), 13., 600, c.text);
        ui.text(status, a, 12., 450, if on { c.accent } else { c.dim });
        ui.spot(row, title, ROW_RADIUS, Act::Open(What::Settings(page))).detail = format!("{status} · 打开{}", crate::aether::section(page));
    }
}

fn desktop(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let current = cfg.bar.desktop;
    shortcuts(l);
    l.section("布局预设");
    let area = l.a.cut_top(146.0);
    if !l.dry {
        let ui = &mut l.ui;
        let c = ui.c;
        let width = (area.w - 24.0) / 3.0;
        for (i, (mode, name)) in [(Desktop::Minimal, "极简底栏"), (Desktop::Dawn, "晨光双栏"), (Desktop::Focus, "专注工作")].into_iter().enumerate() {
            let mut r = rect(area.x + i as f32 * (width + 12.0), area.y + 2.0, width, 136.0);
            let on = mode == current;
            ui.p.fill(r, 15.0, c.card);
            ui.p.stroke(r, 15.0, if on { 2.0 } else { 1.0 }, if on { c.accent } else { c.line });
            ui.spot(
                r,
                name,
                15.0,
                Act::Set(Rc::new(move |cfg| {
                    if cfg.bar.desktop != mode {
                        cfg.preset(mode);
                    }
                })),
            )
            .role = Role::Radio(on);
            let title = r.cut_bottom(33.0);
            thumbnail(ui, r.inset(6.0, 5.0), i);
            if on {
                let badge = rect(r.right() - 34., r.y + 11., 22., 22.);
                ui.p.circle(badge.cx(), badge.cy(), 11., smooth_core::color::Color::BLACK.alpha(0.62));
                ui.p.icon(g::CHECK, badge, 12., smooth_core::color::Color::WHITE);
            }
            ui.center(name, title, 13.5, 600, if on { c.accent } else { c.text });
        }
    }
    l.section("位置与比例");
    l.pick("整体对齐", "", picks!(cfg.bar.align,bar.align;"靠左"=>DockAlign::Left,"居中"=>DockAlign::Center,"靠右"=>DockAlign::Right));
    if let Some(q) = l.row("底栏尺寸", "", 250.0) {
        let size = cfg.bar.icon_size;
        let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
        let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
        l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, "底栏尺寸", Slide::IconSize);
        let color = l.ui.c.text;
        l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
    }

    l.note("拖动空白处或按住 Alt 拖图标可重排各段。更改立即生效，退出时恢复 Windows 任务栏。");
    let mut actions = l.a.cut_top(62.0).inset(0.0, 13.0);
    if !l.dry {
        l.ui.button(actions.cut_right(86.0), None, "完成", Kind::Primary, Act::Close);
        l.ui.button(actions.cut_left(132.), None, "恢复预设布局…", Kind::Quiet, Act::Open(What::Menu(Menu::Confirm(Confirm::RestoreLayout)))).detail =
            "恢复当前预设、底栏顺序与设置窗口位置，保留固定项".into();
    }
}

fn games(l: &mut List) {
    let st = l.ui.st;
    let games = &st.cfg.games;
    l.section("自动保护");
    l.toggle("游戏免打扰", "游戏在前台时隐藏所有界面，暂停音效与快捷键接管", games.step_aside, |c| c.games.step_aside ^= true);
    if games.step_aside {
        l.toggle("保护所有全屏应用", "覆盖未识别的全屏游戏，也适用于全屏视频和演示", games.all_fullscreen, |c| c.games.all_fullscreen ^= true);
        l.toggle("切出游戏后继续静音", "名单中的游戏窗口还在时，桌面照常使用，提醒不补发", games.background_quiet, |c| c.games.background_quiet ^= true);
    }
    l.section("后台静音");
    l.toggle("始终勿扰", "仅影响 Aether 的通知和计时音效", st.cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
    l.toggle("计时结束提示音", "保护和勿扰期间保持静音", st.cfg.alerts.timer_sound, |c| c.alerts.timer_sound ^= true);
    l.note("进入截图选区时保留原来的保护状态。切出游戏后不会补发提醒。");
}
fn game_list(l: &mut List) {
    let st = l.ui.st;
    let games = &st.cfg.games;
    l.section("游戏名单  ·  窗口模式和无边框模式同样生效");
    for exe in &games.exes {
        let to_remove = exe.clone();
        let running = st.wins.iter().any(|w| crate::gaming::name(&w.exe).eq_ignore_ascii_case(exe));
        let label = if running { format!("{exe}    ·    运行中") } else { exe.clone() };
        l.button(&label, "", "移除", Act::Set(Rc::new(move |c| c.games.exes.retain(|e| e != &to_remove))));
    }
    l.section("从已打开的应用添加  ·  按程序名精确匹配");
    let mut apps = std::collections::BTreeMap::new();
    for w in &st.wins {
        let name = crate::gaming::name(&w.exe);
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".exe") && !matches!(lower.as_str(), "explorer.exe" | "aether.exe" | "shellexperiencehost.exe" | "startmenuexperiencehost.exe") && !crate::gaming::matches(games, &w.exe) {
            apps.insert(lower, name.to_owned());
        }
    }
    for name in apps.into_values() {
        let add = name.clone();
        l.button(
            &name,
            "",
            "添加",
            Act::Set(Rc::new(move |c| {
                if !crate::gaming::matches(&c.games, &add) {
                    c.games.exes.push(add.clone());
                }
            })),
        );
    }
    l.note("只控制 Aether。游戏自带提示、Windows 通知及其他软件仍由各自设置决定。");
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::Desktop => desktop(l),
        Page::Games => games(l),
        Page::GameList => game_list(l),
        Page::Tasks | Page::Performance | Page::Files | Page::Ai | Page::Connections => modules::rows(l, p),
        Page::General => {
            l.section("Windows");
            l.switch(tr("Start with Windows"), "同目录升级自动接续，尊重 Windows 启动应用开关", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.section(tr("Basics"));
            let all = smooth_core::i18n::locales();
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
        }
        Page::Look => {
            l.section(tr("Glass style"));
            finishes(l);
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.note("拖动空白处或按住 Alt 拖图标可移动整段。直接拖应用图标排序，按住 Ctrl 拖托盘图标排序。拖标题栏可移动设置窗口。");
            l.section("Dock 快捷入口");
            l.toggle("工具 Dock", "独立显示剪贴板历史、专注计时与待办，可沿底栏拖动排序", cfg.bar.order.contains(&Island::Workspace), |c| c.bar.toggle_workspace());
            l.toggle("输入法指示器", "单击选择 Windows 已启用的输入法或键盘，支持单独切换中英", cfg.bar.input_indicator, |c| c.bar.input_indicator ^= true);
            if cfg.bar.input_indicator {
                l.button("Windows 语言设置", "中键轮换输入法，右键打开语言设置 · EN 表示英文键盘", "打开", Act::Url("ms-settings:regionlanguage".into()));
            }
            l.toggle("显示工具区", "分隔线右侧默认保留设置", cfg.bar.tools, |c| c.bar.tools ^= true);
            if cfg.bar.tools {
                for (name, label, _, _) in crate::aether::TOOLS {
                    let on = cfg.bar.tool_pins.iter().any(|s| s == name);
                    l.switch(
                        label,
                        "",
                        on,
                        Act::Set(Rc::new(move |c| {
                            c.bar.tool_pins.retain(|s| s != name);
                            if !on {
                                c.bar.tool_pins.push(name.into());
                            }
                        })),
                    );
                }
            }
            l.section(tr("Position"));
            if cfg.bar.dual() {
                l.note("晨光双栏将状态栏固定在上方，Dock 固定在下方。");
            } else {
                l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            }
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            if !cfg.bar.dual() {
                l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
                l.pick(
                    tr("Hide by itself"),
                    tr("Touch the screen edge to bring it back"),
                    picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
                );
            }
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| {
                !i.fixed()
                    && !matches!(i, Island::Tray | Island::Performance | Island::Workspace)
                    && (!matches!(i, Island::Memory | Island::Cpu | Island::Disk | Island::Network) || cfg.bar.order.contains(i))
            }) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle("媒体中心", if cfg.home.media { "优先显示正在播放的网易云音乐" } else { "开启后可配置 Dock 歌词、逐字高亮与自动校时" }, cfg.home.media, |c| {
                c.home.media ^= true
            });
            if cfg.home.media {
                use crate::lyrics::Command;
                l.toggle("Dock 歌词", "本地 LRC · 有逐字时间戳时自动高亮", cfg.home.lyrics, |c| c.home.lyrics ^= true);
                if cfg.home.lyrics {
                    l.toggle("双行歌词", "在当前句下方预览下一句", cfg.home.lyrics_two_lines, |c| c.home.lyrics_two_lines ^= true);
                    l.toggle("本地音频校时", "无系统进度时，比对本机输出频谱和同名音频", cfg.home.lyrics_match, |c| c.home.lyrics_match ^= true);
                    if cfg.home.lyrics_match {
                        l.note("请把有权使用的同版 MP3、FLAC 或 WAV 和 LRC 放在同一目录。仅在本机比对，不保存录音。");
                    }
                    l.button("本地歌词目录", "UTF-8 · 歌手 - 歌名.lrc 或 歌名.lrc", "打开", Act::Lyrics(Command::Folder));
                    l.button("同步状态", st.lyrics.status(st.track.as_ref()), "重新读取", Act::Lyrics(Command::Reload));
                    if st.lyrics.adjusted() {
                        l.button("手动校准", "清除当前曲目的人工偏移，重新跟随播放器", "恢复自动同步", Act::Lyrics(Command::Reset));
                    } else if st.lyrics.ready() {
                        l.button("手动校准", "也可以右键 Dock 媒体胶囊调整", "对齐首句", Act::Lyrics(Command::Align));
                    }
                }
            }
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle("主页日期入口", "在主页显示可点击的日期和时间。底栏时钟始终打开日历。", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle("Codex 完成提醒", "在本机识别新增完成事件，游戏和勿扰期间不显示", cfg.alerts.codex_done, |c| c.alerts.codex_done ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note("Arke 和 Argus 独立保存偏好。启用 Codex 完成提醒后，仅读取本机新增会话事件以识别完成状态，不上传或另存对话。");
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.toggle("记录应用使用时长", "仅保存在此电脑上", cfg.bar.usage, |c| c.bar.usage ^= true);
            l.section(tr("What goes online"));
            l.note("天气、日历和 GitHub 贡献按需联网。AI 额度仅向你启用的平台查询，网页搜索会打开浏览器。");
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section("Aether Desktop");
            l.note(concat!("Windows 11  ·  Rust  ·  ", env!("CARGO_PKG_VERSION"), "\n基于 Smooth 0.6.0 修改，遵循 GPL-3.0-only。Aether 由独立贡献者维护。"));
            l.section("源码与致谢");
            for (name, why, repo) in [
                ("fursonek / Smooth  ·  0.6.0", "沿用并修改了桌面、合成、交互、系统采样和配置代码", "fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f"),
                ("Koimsurai / Arke", "独立文件管理器，使用原应用的偏好与更新", "Koimsurai/Arke"),
                ("Ray-lea / Argus", "独立任务管理器，支持性能视图入口", "Ray-lea/Argus"),
                ("liburce0412-alt / PrismGlass", "媒体胶囊、切换动效与减少动态效果设计参考", "liburce0412-alt/prismglass-desktop"),
                ("Yourkaikai / Melos", "歌词布局、切歌和逐字显示的交互参考", "Yourkaikai/Melos"),
                ("ChissaQAQ / TaskbarLyrics", "轻量任务栏歌词与时间轴处理参考", "ChissaQAQ/TaskbarLyrics"),
                ("TixXin / Fuyu", "网易云时间轴同步与暂停处理参考", "TixXin/Fuyu"),
                ("apoint123 / InfLink-rs", "网易云媒体会话与进度桥接", "apoint123/inflink-rs"),
                ("amnweb / YASB", "状态栏组件与配色参考", "amnweb/yasb"),
                ("Flow Launcher", "启动器搜索和结果布局参考", "Flow-Launcher/Flow.Launcher"),
                ("eythaann / Seelen UI", "桌面组件独立配置的设计参考", "eythaann/Seelen-UI"),
                ("Breezy Weather", "天气图表、天气图标与预报布局参考", "breezy-weather/breezy-weather"),
                ("exelban / Stats", "系统负载与状态栏读数参考", "exelban/stats"),
                ("Alexays / Waybar", "状态区分组与明暗样式参考", "Alexays/Waybar"),
                ("FelixKratz / SketchyBar", "状态栏反馈与图标动效设计参考", "FelixKratz/SketchyBar"),
                ("ModernFlyouts Community / ModernFlyouts", "音量与媒体浮层交互参考", "ModernFlyouts-Community/ModernFlyouts"),
                ("zhongyang219 / MusicPlayer2", "迷你播放器与封面配色参考", "zhongyang219/MusicPlayer2"),
                ("leemadov / OpenDock", "Dock 分组、图标与悬停交互参考", "leemadov/OpenDock"),
            ] {
                l.button(name, why, "项目主页", Act::Url(format!("https://github.com/{repo}")));
            }
            l.note("完整作者、依赖、设计参考与接口文档见发行包中的 CREDITS.md。");
        }
    }
}

fn finishes(l: &mut List) {
    use smooth_core::color::{rgb, Color};
    let label = tr("Glass style");
    let items = [(Finish::Aurora, tr("Aurora")), (Finish::Sunset, tr("Sunset")), (Finish::Pine, tr("Pine")), (Finish::Classic, tr("Classic"))];
    if let Some(index) = &mut l.index {
        index.push(label, &items.iter().map(|e| e.1).collect::<Vec<_>>().join(" "), l.a.y);
    }
    let width = (l.a.w - 24.) / 4. - 12.;
    let scale = width / 340.;
    let strip = l.a.cut_top(104. * scale + 49.).inset(0., 3.);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    let c = ui.c;
    for ((style, name), r) in items.into_iter().zip(strip.columns(4, 8.)) {
        let on = ui.st.cfg.look.finish == style;
        if ui.p.sees(r) {
            ui.p.fill(r, 12., if on { c.raised } else { c.card });
            if on {
                ui.p.stroke(r.inset(0.75, 0.75), 11., 1.5, c.accent);
            }
            let picture = rect(r.x + 6., r.y + 6., width, 104. * scale);
            ui.p.scaled(picture, scale, |p| {
                let view = rect(0., 0., 340., 104.);
                if style != Finish::Classic {
                    super::finish::panorama(p, view, style, c.dark, false);
                } else {
                    let [a, b] = if c.dark { [0x151929, 0x505970] } else { [0xd0e0f3, 0x8397b6] };
                    p.fill_gradient(view, 16., &[(0., rgb(a)), (1., rgb(b))], true);
                    let dock = view.center(156., 53.);
                    p.fill(dock, 19., Color::WHITE.alpha(if c.dark { 0.25 } else { 0.6 }));
                    for (slot, col) in dock.inset(12., 0.).columns(4, 8.).into_iter().zip([0x3876dc, 0xf1b756, 0x38b2a3, 0x957cde]) {
                        p.fill(slot.center(27., 27.), 8., rgb(col));
                    }
                }
            });
            let mut line = rect(r.x + 10., picture.bottom(), r.w - 20., r.bottom() - picture.bottom());
            if on {
                let badge = line.cut_right(18.).center(16., 16.);
                ui.p.fill(badge, 8., c.accent);
                ui.p.icon(g::CHECK, badge, 10., c.on_accent);
                line.cut_right(4.);
            }
            ui.text(name, line, 13., if on { 600 } else { 450 }, c.text);
        }
        let s = ui.spot(r, name, 12., Act::Set(Rc::new(move |cfg| cfg.look.finish = style)));
        s.role = Role::Radio(on);
        s.detail = label.into();
        s.tip = Some(name.into());
    }
}

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_ignores_case_and_shortcut_spacing() {
        assert_eq!(rank(&[compact("ctrl+shift+esc")], &compact("接管 Ctrl + Shift + Esc"), ""), Some(1));
        assert_eq!(rank(&[compact("arke")], &compact("Arke"), ""), Some(0));
        assert_eq!(rank(&[compact("网易云")], "媒体中心", "优先显示正在播放的网易云音乐"), Some(3));
    }
}
