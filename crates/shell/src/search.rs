// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{quick_tools, quickadd, search};

/// Pages of Windows settings people look for, with words they might type.
const PAGES: &[(&str, &str, char)] = &[
    ("Display", "ms-settings:display", g::SCREEN),
    ("Sound", "ms-settings:sound", g::SPEAKER),
    ("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH),
    ("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4]),
    ("Network and internet", "ms-settings:network-status", g::NETWORK),
    ("Wallpaper", "ms-settings:personalization-background", g::PICTURE),
    ("Colours", "ms-settings:personalization-colors", g::BRUSH),
    ("Installed apps", "ms-settings:appsfeatures", g::APPS),
    ("Default apps", "ms-settings:defaultapps", g::APPS),
    ("Startup apps", "ms-settings:startupapps", g::APPS),
    ("Windows Update", "ms-settings:windowsupdate", g::RESTART),
    ("Power and sleep", "ms-settings:powersleep", g::POWER),
    ("Storage", "ms-settings:storagesense", g::DISK),
    ("Mouse", "ms-settings:mousetouchpad", g::SETTINGS),
    ("Keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD),
    ("Language and region", "ms-settings:regionlanguage", g::GLOBE),
    ("Date and time", "ms-settings:dateandtime", g::CLOCK),
    ("Printers and scanners", "ms-settings:printers", g::FILE),
    ("Accounts", "ms-settings:yourinfo", g::PERSON),
    ("Privacy and security", "ms-settings:privacy", g::SHIELD),
    ("Windows Security", "windowsdefender:", g::SHIELD),
    ("Night light", "ms-settings:nightlight", g::NIGHT),
    ("Taskbar", "ms-settings:taskbar", g::APPS),
    ("About this PC", "ms-settings:about", g::INFO),
];

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = crate::views::start::pinned(st).iter().any(|p| p == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), if f.folder { tr("Folder") } else { tr("File") }, Act::Url(f.path.clone()), 60);
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone()))];
    h
}

pub fn local(tools: bool, query: &str, hits: &[Hit]) -> bool {
    tools || query.trim_start().starts_with(['=', '＝', '>', '＞']) || hits.first().is_some_and(|h| matches!(h.act, Act::Copy(_)))
}

pub fn sample_draft(sample: &str) -> smooth_core::edit::TextBox {
    let mut draft = smooth_core::edit::TextBox::new(sample);
    // Select the part people normally change and leave the units in place.
    if sample.starts_with('#') {
        draft.select_all();
    } else {
        let start = sample.chars().take_while(|c| !c.is_ascii_digit()).count();
        let length = sample.chars().skip(start).take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).count();
        draft.place(start, false);
        draft.place(start + length, true);
    }
    draft
}

fn examples() -> Vec<Hit> {
    let zh = smooth_core::i18n::language_code().starts_with("zh");
    [
        (tr("Units"), g::REFRESH, if zh { "1.5 公里 转 米" } else { "1.5 km to m" }),
        (tr("Data rate"), g::SPEED, "100 Mbps → MB/s"),
        (tr("Date offset"), g::CALENDAR, if zh { "今天 + 30 天" } else { "today + 30 days" }),
        (tr("Day count"), g::CLOCK, "2027-01-01 → 2027-02-01"),
        (tr("Colours"), g::BRUSH, "#5683FF"),
        (tr("Calculate"), g::CALC, "128 × (1 - 15%)"),
    ]
    .into_iter()
    .map(|(title, gl, q)| hit(title, q, IconRef::Glyph(gl), tr("Examples"), Act::QuickTools(Some(q)), 1000))
    .collect()
}

fn answers(value: quick_tools::Answer) -> Vec<Hit> {
    use quick_tools::Answer;
    let answer = |text: &str, kind, icon| hit(text, "", icon, kind, Act::Copy(text.to_owned()), 1000);
    let h = match value {
        Answer::Number(n) => answer(&n, tr("Result"), IconRef::Glyph(g::CALC)),
        Answer::Quantity(n, u) => {
            let rate = u.ends_with("bps") || u.ends_with("B/s");
            let (label, gl) = if rate { (tr("Data rate"), g::SPEED) } else { (tr("Units"), g::REFRESH) };
            let mut h = answer(&format!("{n} {u}"), label, IconRef::Glyph(gl));
            h.more.push((g::COPY, tr("Copy number"), Act::Copy(n)));
            h
        }
        Answer::Day(day) => {
            let mut h = answer(&day.key(), tr("Date offset"), IconRef::Glyph(g::CALENDAR));
            h.sub = smooth_core::i18n::weekday(day.weekday()).into();
            h.more.push((g::CALENDAR, tr("Calendar"), Act::Day(day)));
            h
        }
        Answer::Interval(days, end) => {
            let count = smooth_core::i18n::plural(days.unsigned_abs(), "day", "days");
            let title = if days < 0 { format!("-{count}") } else { count };
            let mut h = answer(&title, tr("Day count"), IconRef::Glyph(g::CLOCK));
            h.sub = end.key();
            h.more.push((g::COPY, tr("Copy number"), Act::Copy(days.to_string())));
            h.more.push((g::CALENDAR, tr("Calendar"), Act::Day(end)));
            h
        }
        Answer::Colour(c) => {
            let hex = c.hex().to_ascii_uppercase();
            let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
            let rgb = format!("rgb({}, {}, {})", byte(c.r), byte(c.g), byte(c.b));
            let (h, s, l) = c.hsl();
            let round = |v: f32| (v * 100.).round() / 100.;
            let hsl = format!("hsl({}, {}%, {}%)", round(h), round(s * 100.), round(l * 100.));
            return vec![answer(&hex, "HEX", IconRef::Swatch(c)), answer(&rgb, "RGB", IconRef::Swatch(c)), answer(&hsl, "HSL", IconRef::Swatch(c))];
        }
    };
    vec![h]
}

// Only built-in panels belong here. Even an empty or unrecognised command stays local.
fn panels(query: &str) -> Vec<Hit> {
    let actions = [
        (tr("Calendar"), "calendar date agenda 日历 日期 日程 rili rl", g::CALENDAR, What::Calendar),
        (tr("To do"), "todo task 待办 任务 清单 daiban db", g::TODO, What::Todos),
        (tr("Focus"), "focus timer 专注 计时 番茄 zhuanzhu zz", g::FOCUS, What::Focus),
        (tr("Clipboard"), "clipboard copy paste 剪切板 剪贴板 复制 粘贴 jiantieban jtb", g::STASH, What::Clips),
        (tr("Weather"), "weather forecast 天气 预报 tianqi tq", g::SUN, What::Weather),
        (tr("Music"), "music media player 音乐 播放器 媒体 yinyue yy", g::HEADPHONES, What::Player),
        (tr("Quick settings"), "quick control center 控制中心 快捷设置 kz", g::SETTINGS, What::Quick(Quick::Main)),
        (tr("Home"), "home 主页 暂存区 zhuye zy", g::HOME, What::Home),
        (tr("Settings"), "settings theme 设置 桌面美化 shezhi sz", g::BRUSH, What::Settings(Page::Desktop)),
        (tr("Sound"), "sound volume mixer audio 声音 音量 混音器 耳机 扬声器 shengyin sy", g::SPEAKER, What::Quick(Quick::Sound)),
        (tr("Wi-Fi"), "wifi wi-fi wireless 无线 网络 wlan wifi", g::WIFI[4], What::Quick(Quick::Wifi)),
        (tr("Bluetooth"), "bluetooth bt 蓝牙 lanya ly", g::BLUETOOTH, What::Quick(Quick::Bluetooth)),
        (tr("Power"), "power battery 电源 电池 dianyuan dy", g::POWER, What::Quick(Quick::Power)),
        (tr("In the background"), "tray background 托盘 后台 图标 tuopan tp", g::UP, What::Quick(Quick::Tray)),
    ];
    let lower = query.to_lowercase();
    let chinese = smooth_core::i18n::tag().starts_with("zh");
    let mut out = Vec::new();
    for (label, aliases, glyph, panel) in actions {
        let name = label.to_lowercase();
        if lower.split_whitespace().all(|w| name.contains(w) || aliases.contains(w)) {
            let exact = name == lower || aliases.split_whitespace().any(|a| a == lower);
            // The first keyword is the English shortcut, the last is the pinyin abbreviation.
            let mut words = aliases.split_whitespace();
            let key = if chinese { words.next_back() } else { words.next() }.unwrap_or(label);
            out.push(hit(label, &format!(">{key}"), IconRef::Glyph(glyph), tr("Command"), Act::Open(panel), i32::from(exact)));
        }
    }
    out.sort_by_key(|h| std::cmp::Reverse(h.score));
    out
}

/// Everything that can be answered at once. File matches arrive later.
pub fn results(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if !st.quick_tools {
        if let Some(filter) = q.strip_prefix(['>', '＞']) {
            return panels(filter.trim());
        }
    }
    let tools = st.quick_tools || q.starts_with(['=', '＝']);
    let input = q.strip_prefix(['=', '＝']).unwrap_or(q).trim();
    if input.is_empty() {
        return if tools { examples() } else { vec![] };
    }
    if let Some(value) = quick_tools::evaluate(input, st.today(), smooth_platform::util::decimal_comma()) {
        if tools || !st.apps.iter().any(|app| app.name.eq_ignore_ascii_case(q)) {
            return answers(value);
        }
    }
    if tools {
        return vec![];
    }
    let mut v = vec![];
    let words: Vec<&str> = q.split_whitespace().collect();
    if let Some(s) = quickadd::timer(q) {
        v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
    }
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&format!("{}: {}", name, words[1..].join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950));
    }
    for a in &st.apps {
        if let Some(s) = search::score(q, &a.name) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, &a.id, s + known));
        }
    }
    let commands: [(&'static str, char, Act); 12] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::Desktop))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Weather", g::SUN, Act::Open(What::Weather)),
    ];
    for (keyword, name, page, glyph) in crate::aether::TOOLS {
        let alias = if keyword == "tasks" {
            "任务管理器 Task Manager"
        } else if keyword == "files" {
            "文件管理器 Files"
        } else {
            "Codex Antigravity DSH"
        };
        if let Some(s) = search::score(q, name).max(search::score(q, keyword)).max(search::score(q, alias)) {
            v.push(hit(name, smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), crate::aether::target(page), s + 25));
        }
    }
    for (name, glyph, page, aliases) in crate::aether::SHORTCUTS {
        if let Some(score) = search::score(q, name).or_else(|| aliases.split_whitespace().any(|word| word.eq_ignore_ascii_case(q)).then_some(95)) {
            v.push(hit(name, smooth_core::APP, IconRef::Glyph(glyph), tr("Settings"), Act::Open(What::Settings(page)), score));
        }
    }
    for (name, glyph, act) in commands {
        if name == "Weather" && st.weather.is_none() {
            continue;
        }
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
            v.push(hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 30));
        }
    }
    for (name, url, glyph) in PAGES {
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
            v.push(hit(tr(name), tr("Windows settings"), IconRef::Glyph(*glyph), tr("Settings"), Act::Url(url.to_string()), s - 45));
        }
    }
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score(q, &w.title).filter(|s| *s > 100) {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                v.push(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 70));
            }
        }
    }
    if let Some(u) = search::as_url(q) {
        v.push(hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u), 940));
    }
    let e = st.cfg.search.engine;
    v.push(hit(q, &tr("Search with {}").replace("{}", e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(q)), 40));
    sort(&mut v);
    v
}
pub fn sort(v: &mut [Hit]) {
    v.sort_by(|a, b| b.score.cmp(&a.score).then(a.title.len().cmp(&b.title.len())));
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    if !v.is_empty() && !local(st.quick_tools, query, &v) {
        v.extend(previous.iter().filter(|h| matches!(h.icon, IconRef::File(_))).cloned());
        sort(&mut v);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    #[test]
    fn every_displayed_shortcut_opens_the_panel_it_labels() {
        for item in panels("") {
            let target = panels(&item.sub[1..]);
            assert!(matches!((&item.act, &target[0].act), (Act::Open(a),Act::Open(b)) if a==b));
        }
        for key in ["rl", "db", "zz", "jtb", "tq", "yy", "kz", "zy", "sz"] {
            assert_eq!(panels(key).len(), 1);
        }
    }
    #[test]
    fn panel_commands_are_local_and_never_run_system_actions() {
        let mut st = state();
        let previous = [file_hit(&smooth_platform::files::Hit { name: "old".into(), path: "old".into(), folder: false })];
        for q in [">", "  ＞ 日历", ">FOCUS", ">jtb", ">todo", ">shutdown", ">2+2"] {
            let hits = refresh(&st, q, &previous);
            assert!(local(false, q, &hits));
            assert!(hits.iter().all(|v| matches!(v.act, Act::Open(_))));
            assert_eq!(
                hits.len(),
                match q {
                    ">" => 14,
                    ">shutdown" | ">2+2" => 0,
                    _ => 1,
                }
            );
        }
        for (q, k) in [(">sy", Quick::Sound), ("＞混音器", Quick::Sound), (">wifi", Quick::Wifi), (">ly", Quick::Bluetooth), (">dy", Quick::Power), (">tp", Quick::Tray)] {
            assert!(matches!(results(&st,q)[0].act, Act::Open(What::Quick(panel)) if panel==k), "{q}");
        }
        assert!(matches!(results(&st, ">sz")[0].act, Act::Open(What::Settings(Page::Desktop))));
        assert!(matches!(results(&st, ">zz")[0].act, Act::Open(What::Focus)));
        st.quick_tools = true;
        assert!(results(&st, ">todo").is_empty());
    }
    #[test]
    fn tools_keep_invalid_queries_local_and_offer_copy_variants() {
        let mut st = state();
        let previous = [file_hit(&smooth_platform::files::Hit { name: "test".into(), path: "test".into(), folder: false })];
        let converted = refresh(&st, "100Mbps 转 MB/s", &previous);
        assert_eq!(converted.len(), 1);
        assert!(matches!(&converted[0].act,Act::Copy(t) if t=="12.5 MB/s"));
        assert!(matches!(&converted[0].more[0].2,Act::Copy(t) if t=="12.5"));
        assert!(results(&st, "=abc").is_empty());
        assert!(results(&st, "＝abc").is_empty());
        assert_eq!(sample_draft("今天 + 30 天").selected(), "30");
        assert_eq!(sample_draft("1.5 公里 转 米").selected(), "1.5");
        assert_eq!(sample_draft("2027-01-01 → 2027-02-01").selected(), "2027-01-01");
        assert_eq!(sample_draft("#5683FF").selected(), "#5683FF");
        st.apps[0].name = "Today".into();
        assert!(matches!(results(&st, "Today")[0].act, Act::Launch(_)));
        assert_eq!(results(&st, "=").len(), 6);
        st.quick_tools = true;
        for q in ["notepad", "1 kg to m", "timer 10", "yt songs", "1+", "https://example.com"] {
            assert!(refresh(&st, q, &previous).is_empty(), "{q}");
        }
        for h in results(&st, "") {
            let Act::QuickTools(Some(sample)) = h.act else { panic!() };
            assert!(matches!(results(&st, sample)[0].act, Act::Copy(_)), "{sample}");
        }
        let colours = results(&st, "#0f0");
        assert_eq!(colours.iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["#00FF00", "rgb(0, 255, 0)", "hsl(120, 100%, 50%)"]);
        let d = results(&st, "2028-02-28+1天");
        assert!(matches!(d[0].more[0].2,Act::Day(day) if day.key()=="2028-02-29"));
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(vec!["notepad".into()]);
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
    }
    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    out.extend(s.split("tr(\"").skip(1).filter_map(|t| Some(t[..t.find("\")")?].to_string())));
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.0.to_string()).collect();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn local_settings_shortcuts_open_panels_without_changing_settings() {
        let st = state();
        for (q, expected) in [("lrc", Page::Home), ("微信输入法", Page::Bar), ("游戏免打扰", Page::Games), ("开机自启动", Page::General)] {
            assert!(results(&st, q).iter().any(|h| matches!(h.act, Act::Open(What::Settings(p)) if p == expected)), "{q}");
        }
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }
}
