// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Draws any view into a file, without touching the screen: `smooth --render home out.png`.
//! Used to look at the interface while working on it, and for the pictures in the docs.
use crate::state::*;
use crate::ui::*;
use crate::{layout, views};
use smooth_compose::{Bitmap, Gfx, Painter};
use smooth_core::color::{rgb, Color};
use smooth_core::config::{Config, Island};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Hour, Sky, Town, Weather};
use smooth_core::ics::Event;
use smooth_core::removal::{Entry, Remove};
use smooth_core::stash::{Picture, Sort, StashKind};
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::{Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;

/// `what out.png [light] [en|pl|ru|…] [scale=1.5] [wall=picture.jpg] [accent=#rrggbb]`
/// With an accent the picture is used as it is, so that several views can be put back into one scene.
pub fn run(args: &[String]) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let has = |f: &str| args.iter().any(|a| a == f);
        let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
        smooth_core::i18n::set_language(args.iter().find(|a| smooth_core::i18n::find(a).is_some()).map_or("en", |a| a.as_str()));
        let gfx = Gfx::new()?;
        gfx.shared.set_locale(smooth_core::i18n::tag());
        let scale: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let mut st = demo(!has("light"), val("wall"), val("accent").and_then(Color::parse));
        if let Some(style) = val("finish") {
            use smooth_core::config::Finish;
            st.cfg.look.finish = match style {
                "classic" => Finish::Classic,
                "sunset" => Finish::Sunset,
                "pine" => Finish::Pine,
                _ => Finish::Aurora,
            };
            st.pal = st.cfg.look.palette(st.pal.dark, st.accent);
        }
        if args.first().is_some_and(|name| name == "desktop") {
            st.code = None;
            st.weather = None;
        }
        if let Some(query) = val("settings-query") {
            st.drafts.insert(Field::SettingsSearch, TextBox::new(query));
        }
        if has("lrc-demo") {
            st.cfg.home.media = true;
            st.cfg.home.lyrics = true;
            st.cfg.home.lyrics_two_lines = !has("single");
            st.indicator = crate::indicator::Snapshot::demo();
            st.lyrics.accept(0, crate::lyrics::parse("[00:00]<00:00>当前歌词<00:25> · 逐字预览\n[00:30]下一句 · 双行显示"));
            if let Some(t) = &mut st.track {
                t.position = 1.;
                t.duration = 60.;
                t.at = Instant::now();
            }
        }
        if has("dual") {
            st.cfg.preset(smooth_core::config::Desktop::Dawn);
            st.pal = st.cfg.look.palette(false, st.accent);
            if !has("playing") {
                st.track = None;
            }
            st.events.clear();
            st.own.clear();
        }
        if has("focus") {
            st.cfg.preset(smooth_core::config::Desktop::Focus);
        }
        st.cfg.alerts.codex_done = has("done");
        if has("sample") {
            pick(&mut st, "tray-pins");
            if !has("pins") {
                st.cfg.bar.tray_pins.clear();
                st.cfg.bar.order = smooth_core::config::Bar::default().order;
            }
            st.weather = None;
            st.code = None;
            st.battery = None;
            st.own.clear();
            st.events.clear();
            st.tasks.retain(|t| !matches!(t.id.as_str(), "Notes" | "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App") && !t.id.contains("immersivecontrolpanel"));
            if has("idle") {
                st.track = None;
            }
            if has("done") {
                st.completion = Some(Instant::now() + Duration::from_secs(6));
            }
        }
        let name = args.first().map_or("bar", |s| s.as_str());
        if matches!(name, "start" | "start-az" | "start-folder") && smooth_core::i18n::tag().starts_with("zh") {
            for (a, new) in st.apps.iter_mut().zip(["文件资源管理器", "记事本", "计算器", "画图", "终端", "Microsoft Edge", "便笺", "设置"]) {
                a.name = new.into();
            }
        }
        if matches!(name, "start" | "start-az" | "start-folder") {
            let zh = smooth_core::i18n::tag().starts_with("zh");
            let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
            for (exe, en, cn, category) in [
                ("taskmgr", "Task Manager", "任务管理器", 5),
                ("cleanmgr", "Disk Cleanup", "磁盘清理", 5),
                ("regedit", "Registry Editor", "注册表编辑器", 5),
                ("magnify", "Magnifier", "放大镜", 1),
                ("control", "Control Panel", "控制面板", 5),
                ("charmap", "Character Map", "字符映射表", 9),
                ("mstsc", "Remote Desktop", "远程桌面连接", 9),
                ("cmd", "Command Prompt", "命令提示符", 15),
                ("sndvol", "Volume Mixer", "音量合成器", 16),
                ("wmplayer", "Media Player", "媒体播放器", 16),
                ("osk", "On-Screen Keyboard", "屏幕键盘", 1),
            ] {
                let id = match exe {
                    "regedit" => format!(r"{windows}\regedit.exe"),
                    "wmplayer" => "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic".into(),
                    _ => format!(r"{windows}\System32\{exe}.exe"),
                };
                st.apps.push(os::apps::App { id, name: if zh { cn } else { en }.into(), category: Some(category), ..Default::default() });
            }
            crate::views::start::regroup(&mut st);
        }
        if name == "layers" {
            let dir = std::path::PathBuf::from(args.get(1).map_or(".", |s| s.as_str()));
            let names: Vec<_> = args[2.min(args.len())..].iter().filter(|a| *a != "light" && smooth_core::i18n::find(a).is_none() && !a.contains('=')).collect();
            // Sharp enough to be seen from up close.
            crate::icons::SIZE.store(256, std::sync::atomic::Ordering::Relaxed);
            let picture = |f: &str| val(f).and_then(|p| os::image::load(p, 512).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            let mut icons = std::collections::HashMap::from([("Notes".to_string(), picture("icon"))]);
            icons.insert(format!("{}{}", crate::icons::FACE, val("face").unwrap_or("")), picture("face"));
            let staged = || {
                let mut st = demo(!has("light"), None, val("accent").and_then(Color::parse));
                st.notes[0].face = val("face").map(|f| smooth_core::toast::Face { path: f.into(), round: true });
                if let Some(p) = val("cover").and_then(|p| os::image::load(p, 640).ok()) {
                    let tint = smooth_core::color::accent(&p.rgba());
                    st.cover = Some((Arc::new(p.clone()), Bitmap::new(p.w, p.h, p.bgra), tint));
                }
                st
            };
            return layers(&gfx, staged, icons, &dir, &names, scale);
        }
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            std::process::exit(2);
        };
        if name == "start-folder" {
            st.folder = Some(smooth_core::config::AppCategory::System);
        }
        let out = args.get(1).cloned().unwrap_or("out.png".into());
        // The first pass finds out which pictures are needed.
        for _ in 0..2 {
            gfx.shared.cut();
            let (w, h, px) = paint(&gfx, &st, &list, scale)?;
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
            os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
        }
        for s in gfx.shared.cut() {
            eprintln!("does not fit: {s}");
        }
        Ok(())
    }
}

fn pick(st: &mut State, name: &str) -> Option<Vec<What>> {
    let page = |s: &str| Page::ALL.into_iter().find(|p| format!("{p:?}").to_lowercase() == s);
    let island = |s: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}").to_lowercase() == s);
    Some(vec![match name {
        "bar" | "desktop" => return Some(vec![]),
        "home" => What::Home,
        "month" | "calendar" | "week" => {
            st.month = name != "week";
            What::Calendar
        }
        "player" => What::Player,
        "player-blank" | "player-live" => {
            let t = st.track.as_mut()?;
            t.cover = None;
            st.cover = None;
            t.artist.clear();
            t.playing = name == "player-live";
            t.can_seek = false;
            t.can_next = false;
            t.can_prev = false;
            t.duration = if t.playing { 0. } else { 214. };
            t.clock = os::media::Clock::Missing;
            t.position = 0.;
            What::Player
        }
        "workspace" => What::Island(Island::Workspace),
        "focus" => What::Focus,
        "focus-task" | "focus-paused" | "focus-end" | "todos-active" => {
            st.todos[0].id = Some("sample".into());
            let left = Duration::from_secs(1112);
            let timer = Timer { total: 1500, ends: Instant::now() + left, paused: (name == "focus-paused").then_some(left), focus: true, todo_id: st.todos[0].id.clone() };
            if name == "focus-end" {
                st.finished_focus = Some(timer);
            } else {
                st.timer = Some(timer);
            }
            if name == "todos-active" {
                What::Todos
            } else {
                What::Focus
            }
        }
        "todos-undo" => {
            st.deleted_todo = Some((1, st.todos.remove(1)));
            What::Todos
        }
        "todos-pending" => {
            st.todos.swap(0, 2);
            st.pending_only = true;
            What::Todos
        }
        "todos-edit" => {
            st.editing_todo = Some(0);
            st.drafts.insert(Field::RenameTodo, TextBox::new(&st.todos[0].text));
            st.field = Some(Field::RenameTodo);
            What::Todos
        }
        "todos" => What::Todos,
        "notes" => {
            st.tab = Tab::Notes;
            What::Home
        }
        "commands" | "commands-filter" | "commands-empty" => {
            let q = match name {
                "commands-filter" => "＞日历",
                "commands-empty" => ">xyz",
                _ => ">",
            };
            st.quick_tools = false;
            st.drafts.insert(Field::Search, TextBox::new(q));
            st.field = Some(Field::Search);
            st.selected = 0;
            st.results = crate::search::results(st, q);
            What::Start
        }
        "start" => What::Start,
        "start-az" => {
            st.folder = None;
            st.cfg.search.alphabetic = true;
            What::Start
        }
        "start-folder" => {
            st.folder = Some(smooth_core::config::AppCategory::Office);
            What::Start
        }
        "menu-category" => What::Menu(Menu::Categorize("Notes".into())),
        "tools" | "tools-rate" | "tools-day" | "tools-interval" | "tools-colour" | "tools-invalid" => {
            let query = match name {
                "tools-rate" => "100 Mbps → MB/s",
                "tools-day" => "2028-01-31 + 1 month",
                "tools-interval" => "2027-01-01 → 2027-02-01",
                "tools-colour" => "#5683FF",
                "tools-invalid" => "5 kg → m",
                _ => "",
            };
            st.quick_tools = true;
            st.drafts.insert(Field::Search, TextBox::new(query));
            st.field = Some(Field::Search);
            st.selected = 0;
            st.results = crate::search::results(st, query);
            What::Start
        }
        "search" => {
            st.quick_tools = false;
            st.selected = 0;
            st.drafts.insert(Field::Search, TextBox::new("no"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "no");
            What::Start
        }
        "code" => What::Code,
        "clips" | "clips-kept" | "clips-links" | "clips-pictures" | "clips-search" | "clips-empty" | "shot" | "pill-shot" => {
            copy(st);
            if name.ends_with("kept") {
                st.sort = Sort::Kept;
            }
            if name.ends_with("links") {
                st.sort = Sort::Links;
            }
            if name.ends_with("pictures") {
                st.sort = Sort::Pictures;
            }
            if name.ends_with("search") {
                st.drafts.insert(Field::Clips, TextBox::new("the"));
            }
            if name.ends_with("empty") {
                st.stash = Default::default();
            }
            st.field = Some(Field::Clips);
            st.clips = st.stash.find(st.draft(Field::Clips), st.sort);
            st.selected = st.newest();
            match name {
                "shot" => What::Shot,
                "pill-shot" => {
                    (st.track, st.code) = (None, None);
                    What::Island(Island::Pill)
                }
                _ => What::Clips,
            }
        }
        "about" => What::Settings(Page::About),
        "switcher" => What::Switcher,
        "windows" => What::Windows("Notes".into()),
        "media-preview" | "media-paused" => {
            let id = "MSEdge";
            st.players.push(os::media::Player { key: 1, app: id.into(), playing: name == "media-preview", can_play_pause: true, can_prev: true, can_next: true });
            st.owner.insert(401, id.into());
            st.wins.push(os::wins::Win { hwnd: 401, title: "Northern Lights – The Quiet Hours".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: true, monitor: 1 });
            What::Windows(id.into())
        }
        "carried" => What::Carried(61),
        "orbit" | "orbit-open" | "orbit-idle" | "orbit-volume" | "orbit-timer" | "orbit-tools" | "orbit-paused" => {
            st.cfg.home.media = true;
            st.timer = None;
            if name == "orbit-idle" {
                st.track = None;
            }
            if name == "orbit-volume" {
                st.volume_until = Some(Instant::now() + Duration::from_secs(20));
            }
            if name == "orbit-timer" {
                st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1176), paused: None, focus: true, todo_id: None });
            }
            if name == "orbit-paused" {
                st.track.as_mut()?.playing = false;
            }
            st.orbit_tools = name == "orbit-tools";
            What::Orbit(matches!(name, "orbit-open" | "orbit-tools" | "orbit-paused"))
        }
        "media-icon" => {
            st.cfg.home.media = true;
            st.cfg.home.lyrics = false;
            st.code = None;
            st.toast = None;
            st.shot = None;
            st.timer = None;
            st.cover = None;
            let t = st.track.as_mut()?;
            t.cover = None;
            t.title = "抖音旗下优质视频平台 · 一段很长的中文测试标题".into();
            t.artist.clear();
            if let Some(p) = crate::icons::load("MSEdge", None) {
                st.icons.borrow_mut().insert(t.app.clone(), Some(Bitmap::new(p.w, p.h, p.bgra)));
            }
            What::Island(Island::Pill)
        }
        "quick" => What::Quick(Quick::Main),
        "tray-quick" | "tray-pins" | "tray-bar" => {
            for (id, label) in [
                ("Microsoft.Windows.Explorer", "Explorer"),
                (r"C:\Windows\System32\notepad.exe", "Notepad"),
                (r"C:\Windows\System32\Taskmgr.exe", "Task Manager"),
                ("MSEdge", "Microsoft Edge"),
                (r"C:\Windows\System32\SnippingTool.exe", "Snipping Tool"),
                (r"C:\Windows\System32\mstsc.exe", "Remote Desktop"),
            ] {
                let Some(p) = crate::icons::load(id, None) else { continue };
                let i = st.tray.len();
                st.icons.borrow_mut().insert(format!("tray:{i}"), Some(Bitmap::new(p.w, p.h, p.bgra.clone())));
                let mut icon = os::tray::Icon::default();
                icon.tip = label.into();
                icon.pin_key = id.into();
                icon.image = Some(Arc::new(p));
                st.tray.push(icon);
                if matches!(i, 0 | 2 | 3) {
                    st.cfg.bar.toggle_tray_pin(id);
                }
            }
            match name {
                "tray-bar" => {
                    st.cfg.bar.order.retain(|i| !matches!(i, Island::Wallpaper | Island::Github | Island::Ai));
                    st.tasks.retain(|t| matches!(t.id.as_str(), "Microsoft.Windows.Explorer" | "MSEdge" | "Notes"));
                    st.code = None;
                    return Some(vec![]);
                }
                "tray-quick" => What::Quick(Quick::Main),
                _ => What::Quick(Quick::Tray),
            }
        }
        "wifi" | "wifi-refreshing" => {
            st.net.scanning = name == "wifi-refreshing";
            What::Quick(Quick::Wifi)
        }
        "bluetooth" => What::Quick(Quick::Bluetooth),
        "menu-device" => What::Menu(Menu::Control(Control::Device(st.net.devices[0].clone()))),
        "menu-sound" => What::Menu(Menu::Control(Control::Quick(Quick::Sound))),
        "menu-perf" => What::Menu(Menu::Control(Control::Performance)),
        "mixer" | "mixer-empty" => {
            st.mixer = true;
            if name == "mixer-empty" {
                st.sound.sessions.clear();
            }
            What::Quick(Quick::Main)
        }
        "sound" => What::Quick(Quick::Sound),
        "sound-muted" => {
            st.sound.muted = true;
            st.sound.device = st.sound.devices[1].id.clone();
            What::Quick(Quick::Sound)
        }
        "sound-empty" => {
            st.sound = Default::default();
            What::Quick(Quick::Sound)
        }
        "sound-active" => {
            st.active_audio = true;
            st.sound.sessions[1].playing = false;
            What::Quick(Quick::Sound)
        }
        "wifi-blocked" => {
            st.net.blocked = true;
            What::Quick(Quick::Wifi)
        }
        "bluetooth-low" => {
            st.net.devices[0].battery = Some(9);
            What::Quick(Quick::Bluetooth)
        }
        "power" => What::Quick(Quick::Power),
        "weather" => What::Weather,
        "weather-clear" | "weather-moon" | "weather-fog" | "weather-snow" | "weather-storm" | "weather-rain" | "weather-cloudy" | "weather-empty" => {
            let w = st.weather.as_mut()?;
            w.day = !matches!(name, "weather-moon" | "weather-storm");
            w.sky = match name {
                "weather-fog" => Sky::Fog,
                "weather-rain" => Sky::Rain,
                "weather-cloudy" => Sky::Cloudy,
                "weather-storm" => Sky::Storm,
                "weather-snow" => {
                    w.temp = -11.;
                    w.feels = -15.;
                    Sky::Snow
                }
                "weather-empty" => {
                    w.days.clear();
                    w.hours.clear();
                    Sky::Cloudy
                }
                _ => Sky::Clear,
            };
            for (i, (_, lo, hi, sky)) in w.days.iter_mut().enumerate() {
                *lo = w.temp - 6. + (i % 4) as f32;
                *hi = w.temp + 2. + (i % 3) as f32;
                if i == 0 || name == "weather-snow" {
                    *sky = w.sky;
                }
            }
            let kinds = [Sky::Clear, Sky::Partly, Sky::Cloudy, Sky::Fog, Sky::Rain, Sky::Snow, Sky::Storm];
            for (i, h) in w.hours.iter_mut().step_by(2).enumerate().take(7) {
                h.sky = if i == 0 { w.sky } else { kinds[i] };
                h.temp = w.temp + [0., 1., 0., -2., -5., -4., -5.][i];
                if !w.day {
                    h.day = false;
                }
            }
            What::Weather
        }
        "menu" => What::Menu(Menu::App("Notes".into())),
        "menu-start" => What::Menu(Menu::StartApp("Notes".into())),
        "menu-input" => {
            st.indicator = crate::indicator::Snapshot::demo();
            What::Menu(Menu::Input)
        }
        "menu-language" => What::Menu(Menu::Language),
        "menu-uninstall" => What::Menu(Menu::Uninstall("Notes".into())),
        "tip" => What::Tip("Visual Studio Code".into()),
        "welcome0" => What::Welcome(0),
        "welcome1" => What::Welcome(1),
        "welcome2" => What::Welcome(2),
        _ => match name.split_once('-') {
            Some(("settings", p)) => What::Settings(page(p)?),
            Some(("widget", i)) => What::Widget(island(i)?),
            Some(("pill", mode)) => {
                if mode != "music" {
                    st.track = None;
                }
                let soon = Instant::now() + Duration::from_secs(60);
                match mode {
                    "toast" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon }),
                    "code" => {}
                    "volume" => st.volume_until = Some(soon),
                    "timer" => st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true, todo_id: None }),
                    _ => {}
                }
                if mode != "code" {
                    st.code = None;
                }
                if mode == "next" {
                    st.events[0].start = st.now + 720;
                }
                What::Island(Island::Pill)
            }
            _ => return None,
        },
    }])
}

/// Somebody has been copying for a while; the pictures are the ones Windows comes with.
fn copy(st: &mut State) {
    let utc = os::util::now();
    let mut put = |k, ago, p| {
        st.stash.push(k, utc - ago, p);
    };
    let mut at = 86400 * 3;
    for (i, name) in [
        "Screen\\img105",
        "Wallpaper\\ThemeB\\img25",
        "Wallpaper\\ThemeC\\img30",
        "Screen\\img104",
        "Wallpaper\\ThemeD\\img33",
        "Wallpaper\\ThemeA\\img21",
        "Wallpaper\\Windows\\img19",
        "Screen\\img101",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("C:\\Windows\\Web\\{name}.jpg");
        if let Ok(Pixels { w, h, .. }) = os::image::load(&path, 4096) {
            let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
            put(StashKind::Image(path), at, Some(Picture { w, h, bytes, shot: i % 2 == 1 }));
            at /= 3;
        }
    }
    put(StashKind::Text("#2f7cf6".into()), 400, None);
    put(
        StashKind::Text("The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\n\nThe boat leaves from the second pier.".into()),
        200,
        None,
    );
    put(StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), r"C:\Windows\win.ini".into()]), 120, None);
    put(StashKind::Text("https://www.rust-lang.org/learn".into()), 50, None);
    if let Some(i) = st.stash.items.iter().find(|i| i.shot()) {
        st.shot = Some(Shot { id: i.id, until: Instant::now() + Duration::from_secs(60), away: false });
    }
}

/// The parts of views, each in a file of its own and without the glass, for putting them together elsewhere.
/// `layers.json` says where everything goes. A view can have a value: `pill-volume:0.4`, `search:timer 10`.
fn layers(gfx: &Rc<Gfx>, demo: impl Fn() -> State, mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>>, dir: &std::path::Path, names: &[&String], scale: f32) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sh = &gfx.shared;
    let four = |r: Rect| serde_json::json!([r.x, r.y, r.w, r.h]);
    let hex = |c: Color| serde_json::json!([c.r, c.g, c.b, c.a]);
    let mut all = serde_json::Map::new();
    for (n, full) in names.iter().enumerate() {
        let (name, value) = full.split_once(':').unwrap_or((full, ""));
        let mut st = demo();
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            continue;
        };
        let number = value.parse::<f32>().ok();
        match (name, number) {
            ("pill-volume", Some(v)) => st.sound.volume = v,
            ("pill-timer", Some(v)) => {
                st.timer = Some(Timer { total: 600, ends: Instant::now(), paused: None, focus: false, todo_id: None }).map(|t| Timer { ends: t.ends + Duration::from_secs_f32(v), ..t })
            }
            ("switcher", Some(v)) => {
                st.selected = v as usize;
                st.switch.truncate(6);
            }
            ("search", _) if !value.is_empty() => {
                st.drafts.insert(Field::Search, TextBox::new(value));
                st.results = crate::search::results(&st, value);
                st.selected = 0;
            }
            _ => {}
        }
        let mut ctx = Ctx { tools: false, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let whole = list.is_empty();
        let parts: Vec<(What, Rect)> = if whole {
            layout::islands(&st, sh, &mut ctx, None).into_iter().map(|(i, r)| (What::Island(i), r)).collect()
        } else {
            let s = views::size(&st, sh, ctx, &list[0]);
            vec![(list[0].clone(), rect(0.0, 0.0, s.0, s.1))]
        };
        for (what, r) in parts {
            let key = match &what {
                What::Island(i) if whole => format!("{full}/{}", format!("{i:?}").to_lowercase()),
                _ => full.to_string(),
            };
            let file = |k: &str| format!("{n}{}{k}.png", if whole { key.rsplit('/').next().unwrap_or("") } else { "" });
            let mut out = Out::default();
            // Twice: the first time finds out which pictures are needed.
            for _ in 0..2 {
                st.icons.borrow_mut().extend(icons.clone());
                let (w, h) = ((r.w * scale).ceil() as u32, (r.h * scale).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale, |p| {
                    p.inner(rect(0.0, 0.0, r.w, r.h), |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &what);
                        out = ui.out;
                    });
                    if let Some((a, h)) = out.body {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::body(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                })?;
                os::image::save_png(&dir.join(file("")), &Pixels { w, h, bgra })?;
                for k in st.wanted.borrow_mut().drain() {
                    icons.entry(k.clone()).or_insert_with(|| crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                }
            }
            let mut sprites = vec![];
            for (i, s) in out.sprites.iter().enumerate() {
                let (w, h) = ((s.r.w * scale * 1.5).ceil() as u32, (s.r.h * scale * 1.5).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale * 1.5, |p| draw_sprite(p, &st.pal, &s.draw, p.area()))?;
                let name = file(&format!("-{i}"));
                os::image::save_png(&dir.join(&name), &Pixels { w, h, bgra })?;
                sprites.push(serde_json::json!({ "key": s.key, "at": four(s.r), "file": name }));
            }
            let view = serde_json::json!({
                "file": file(""), "at": four(r), "radius": views::radius(&what, r.h), "sprites": sprites,
                "ring": out.ring.map(|(r, q)| serde_json::json!([r.x, r.y, r.w, r.h, q])),
                "wave": out.wave.map(|(r, c)| serde_json::json!({ "at": four(r), "colour": hex(c) })),
                "caret": out.caret.map(four),
                "windows": out.thumbs.iter().map(|(h, r)| serde_json::json!({ "id": h, "at": four(*r) })).collect::<Vec<_>>(),
                "spots": out.spots.iter().map(|s| serde_json::json!({ "name": s.label, "at": four(s.r) })).collect::<Vec<_>>(),
            });
            all.insert(key, view);
        }
        let p = &st.pal;
        all.insert("palette".into(), serde_json::json!({ "accent": hex(p.accent), "text": hex(p.text), "dim": hex(p.dim), "rim": hex(p.rim), "top": hex(p.tint.0), "bottom": hex(p.tint.1) }));
    }
    let _ = std::fs::write(dir.join("layers.json"), serde_json::Value::Object(all).to_string());
    Ok(())
}

fn glass(p: &mut Painter, st: &State, r: Rect, radius: f32) {
    for i in (1..=14).rev() {
        let g = i as f32 * 1.3;
        p.fill(rect(r.x - g, r.y - g + 5.0, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, Color::BLACK.alpha(if st.pal.dark { 0.0105 } else { 0.0042 }));
    }
    p.fill_gradient(r, radius, &[(0.0, st.pal.tint.0), (1.0, st.pal.tint.1)], false);
    p.rim(r, radius, smooth_compose::glass::rim_width(p.scale, st.pal.dark) / p.scale, st.pal.rim);
}

/// One view the way the compositor would show it.
pub fn view(p: &mut Painter, st: &State, ctx: Ctx, w: &What, r: Rect) -> Out {
    let mut out = Out::default();
    p.inner(r, |p| {
        let mut ui = Ui::new(p, st, ctx);
        views::draw(&mut ui, w);
        out = ui.out;
        if let Some((r, q)) = out.ring {
            p.stroke(r, q, 2.0, st.pal.accent);
        }
        for s in &out.sprites {
            draw_sprite(p, &st.pal, &s.draw, s.r);
        }
        if let Some((r, c)) = out.wave {
            for i in 0..5 {
                let h = r.h * [0.45, 0.8, 1.0, 0.6, 0.3][i];
                p.fill(rect(r.x + i as f32 * 5.6, r.cy() - h / 2.0, 3.4, h), 1.7, c);
            }
        }
        if let Some((r, t, s)) = &out.marquee {
            p.text(t, *r, *s);
        }
        if let Some(r) = out.caret {
            p.fill(r, 0.8, st.pal.accent);
        }
        for (_, r) in &out.thumbs {
            p.fill_gradient(*r, 9.0, &[(0.0, rgb(0x2b3350)), (1.0, rgb(0x10131f))], false);
        }
        if let Some((r, h)) = out.body {
            p.clip(r);
            p.inner(rect(r.x, r.y, r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                ui.out.settings_hits.clone_from(&out.settings_hits);
                views::body(&mut ui, w);
                let o = ui.out;
                if let Some((r, q)) = o.ring {
                    p.stroke(r, q, 2.0, st.pal.accent);
                }
                if let Some(c) = o.caret {
                    p.fill(c, 0.8, st.pal.accent);
                }
            });
            p.unclip();
        }
    });
    out
}
fn paint(gfx: &Rc<Gfx>, st: &State, list: &[What], scale: f32) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { tools: false, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    let (w, h) = match list.first() {
        None if !st.cfg.bar.dual() && !st.tray.is_empty() => (1120.0, if st.completion.is_some() { 220.0 } else { 122.0 }),
        None if st.cfg.bar.dual() => (1360.0, 768.0),
        None => (1920.0, 130.0),
        Some(x) => {
            let s = views::size(st, sh, ctx, x);
            (s.0 + 80.0, s.1 + 80.0)
        }
    };
    let (pw, ph) = ((w * scale) as u32, (h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        match &st.wallpaper {
            Some(b) if h < 300.0 => {
                let wh = w * b.h as f32 / b.w as f32;
                p.image(b, rect(0.0, h - wh, w, wh), 0.0, 1.0);
            }
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x3a4a7a)), (1.0, rgb(0xb0688c))], true),
        }
        match list.first() {
            None => {
                ctx.w = w;
                ctx.h = h;
                let all = layout::islands(st, sh, &mut ctx, None);
                if let Some((_, dock)) = all.iter().find(|t| t.0 == Island::Apps && st.completion.is_some()) {
                    let what = What::CodexDone;
                    let r = layout::notice(st, ctx, *dock, views::size(st, sh, ctx, &what));
                    glass(p, st, r, views::radius(&what, r.h));
                    view(p, st, ctx, &what, r);
                }
                let from = all.iter().find(|t| t.0 == Island::Status).map(|t| t.1);
                for (i, r) in all {
                    let what = What::Island(i);
                    glass(p, st, r, views::radius(&what, r.h));
                    view(p, st, ctx, &what, r);
                }
                if let Some(from) = from.filter(|_| st.cfg.bar.dual()) {
                    let what = What::Quick(Quick::Main);
                    let r = layout::popover(st, ctx, rect(from.right() - 192.0, from.y, 24.0, from.h), views::size(st, sh, ctx, &what));
                    glass(p, st, r, views::radius(&what, r.h));
                    view(p, st, ctx, &what, r);
                }
            }
            Some(x) => {
                let r = rect(40.0, 40.0, w - 80.0, h - 80.0);
                glass(p, st, r, views::radius(x, r.h));
                view(p, st, ctx, x, r);
            }
        }
    })?;
    Ok((pw, ph, px))
}

/// A made-up day, so that every view has something to show.
pub(crate) fn demo(dark: bool, wall: Option<&str>, accent: Option<Color>) -> State {
    let mut cfg = Config::default();
    cfg.look.theme = if dark { smooth_core::config::Theme::Dark } else { smooth_core::config::Theme::Light };
    cfg.general.name = "Ada".into();
    cfg.bar.order = smooth_core::config::Bar::default().order;
    cfg.weather.town = Some(Town { name: "Kraków".into(), region: "Małopolskie, Polska".into(), lat: 50.0, lon: 20.0 });
    cfg.feeds.github = "ada".into();
    cfg.bar.hidden_apps = vec!["Hidden".into()];
    let mut st = State::new(cfg, os::util::SystemLook { dark, transparency: true, animations: true, h24: true, language: "en", accent: None });
    let day = Date::new(2026, 5, 14);
    (st.now, st.day) = (day.at(16 * 60 + 29), day);
    st.user = "Ada Nowak".into();
    let picture = match wall {
        Some(f) => os::image::load(f, if accent.is_some() { 4096 } else { 480 }).ok(),
        None => None,
    };
    if let (None, Some(a)) = (&picture, accent) {
        st.accent = a;
        st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
    }
    if let Some(mut p) = picture {
        match accent {
            Some(a) => {
                st.accent = a;
                st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
            }
            None => {
                st.accent = smooth_core::color::accent(&p.rgba()).unwrap_or(st.accent);
                p.blur(9);
            }
        }
        st.wallpaper = Some(Bitmap::new(p.w, p.h, p.bgra));
    }
    st.pal = st.cfg.look.palette(dark, st.accent);
    let app = |id: &str, name: &str, t: &str| os::apps::App { id: id.into(), name: name.into(), target: t.into(), ..Default::default() };
    st.apps = vec![
        app("Microsoft.Windows.Explorer", "Explorer", ""),
        app("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Notepad", ""),
        app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", ""),
        app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint", ""),
        app("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Terminal", ""),
        app("MSEdge", "Microsoft Edge", ""),
        app("Notes", "Notes", ""),
        app("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Settings", ""),
    ];
    crate::views::start::regroup(&mut st);
    let notes = &mut st.apps[6];
    (notes.target, notes.remove) = (r"C:\Program Files\Notes\notes.exe".into(), Remove::Entry(Entry { name: "Notes".into(), ..Default::default() }));
    let ids: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
    st.taskbar_pins = ids[..5].to_vec();
    st.tasks = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Task { id: id.clone(), windows: if i % 2 == 0 { (0..1 + i as isize / 3).map(|k| (i * 10) as isize + k + 1).collect() } else { vec![] }, pinned: i < 5 })
        .collect();
    for t in &st.tasks {
        for w in &t.windows {
            st.owner.insert(*w, t.id.clone());
            let title = match w {
                1 => "Pictures",
                21 => "Calculator",
                41 => "cargo build",
                42 => "~/projects",
                61 => "Packing list",
                62 => "Recipes",
                _ => "Ideas for the garden",
            };
            st.wins.push(os::wins::Win { hwnd: *w, title: title.into(), aumid: t.id.clone(), exe: String::new(), pid: 1, minimized: w % 4 == 3, monitor: 1 });
        }
    }
    st.active = 21;
    st.attention.insert(61);
    st.switch = st.wins.iter().map(|w| w.hwnd).collect();
    st.selected = 1;
    let mut cover = vec![];
    for y in 0..96u32 {
        for x in 0..96u32 {
            // Synthetic album art: evening light over three mountain ridges.
            let (u, v) = (x as f32 / 95., y as f32 / 95.);
            let mut color = rgb(0x19175b).mix(rgb(0xe66199), (v * 1.95).min(1.)).mix(rgb(0xffbe80), ((v - 0.32) * 3.).clamp(0., 1.));
            let halo = (u - 0.65).hypot(v - 0.43);
            color = color.mix(rgb(0xfff7c2), if halo < 0.125 { 1. } else { (0.32 - halo).max(0.) * 1.35 });
            if v < 0.3 && (x * 761 + y * 101) % 137 == 9 {
                color = rgb(0xffe8cb);
            }
            for (height, phase, ink) in [(0.57, 3., 0x73559c), (0.68, 0.5, 0x423274), (0.82, -2., 0x14173b)] {
                if v > height + (u * 6. + phase).sin() * 0.1 + (u * 16. + phase).cos() * 0.038 + (u * 59.).sin() * 0.012 {
                    color = rgb(ink);
                }
            }
            cover.extend_from_slice(&[(color.b * 255.) as u8, (color.g * 255.) as u8, (color.r * 255.) as u8, 255]);
        }
    }
    let cover = Arc::new(Pixels { w: 96, h: 96, bgra: cover });
    let tint = smooth_core::color::accent(&cover.rgba());
    st.cover = Some((cover.clone(), Bitmap::new(96, 96, cover.bgra.clone()), tint));
    st.track = Some(os::media::Track {
        clock: os::media::Clock::System,
        rate: 1.,
        app: "MSEdge".into(),
        can_toggle: true,
        fallback: false,
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: Some(cover),
        playing: true,
        position: 83.0,
        duration: 214.0,
        at: Instant::now(),
        can_next: true,
        can_prev: true,
        item: 0,
        scrubbing: false,
        can_seek: true,
        sources: 2,
    });
    let dev = |id: &str, name: &str, h| os::audio::Device { container: None, id: id.into(), name: name.into(), headphones: h };
    let ses = |exe: &str, volume, muted| os::audio::Session { exe: exe.into(), volume, muted, playing: true };
    st.sound = os::audio::Sound {
        volume: 0.62,
        muted: false,
        device: "a".into(),
        devices: vec![dev("a", "Headphones", true), dev("b", "Desk speakers", false)],
        sessions: vec![ses(r"C:\Windows\explorer.exe", 0.8, false), ses(r"C:\Windows\notepad.exe", 0.4, true), ses("", 0.5, false)],
    };
    let wifi = |s: &str, signal, secure, known, connected| os::net::Wifi { ssid: s.into(), signal, secure, known, connected, profile: String::new() };
    let bt = |n: &str, connected, battery| os::net::Bluetooth { container: None, name: n.into(), connected, battery };
    st.net = os::net::Net {
        online: true,
        name: "Lighthouse".into(),
        wireless: true,
        bars: 3,
        wifi: Some(true),
        scanning: false,
        bluetooth: Some(true),
        networks: vec![wifi("Lighthouse", 90, true, true, true), wifi("Harbour Guest", 70, false, false, false), wifi("Library", 40, true, false, false)],
        blocked: false,
        failed: Some("Harbour Guest".into()),
        devices: vec![bt("无线耳机", true, Some(80)), bt("书房音箱", false, None)],
    };
    let container = Some(windows::core::GUID::from_u128(7));
    st.net.devices[0].container = container;
    st.sound.devices[0].container = container;
    st.sound.devices[0].id = "{0.0.0.00000000}.{aaaaaaaa-0000-1111-2222-bbbbbbbbbbbb}".into();
    st.sound.device = st.sound.devices[0].id.clone();
    st.wifi_ask = Some("Library".into());
    st.battery = Some(os::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    st.screens = vec![os::power::Screen { monitor: 1, level: 0.7 }];
    st.mode = Some(os::power::Mode::Balanced);
    st.plans = vec![os::power::Plan { id: 1, name: "Balanced".into(), active: true }, os::power::Plan { id: 2, name: "High performance".into(), active: false }];
    const GB: u64 = 1 << 30;
    let disk = |letter, label: &str, free, total, busy| os::stats::Disk { letter, label: label.into(), free: free * GB, total: total * GB, busy };
    st.stats = os::stats::Stats { cpu: 0.41, mem_used: 27 * GB, mem_total: 32 * GB, disks: vec![disk('C', "", 296, 953, 0.23), disk('D', "Games", 120, 1862, 0.04)], down: 1.4e6, up: 9.2e4 };
    for j in 0..60 {
        let y = j as f32;
        crate::manager::Reading {
            t: st.now - 59 + j,
            v: [
                Some(16. + (y * 0.27).sin().abs() * 22. + if j % 7 == 1 { 33. } else { 0. }),
                Some(46. + (y * 0.24).sin() * 3.),
                Some(453000.),
                Some(76000.),
                Some(8. + (y * 0.44).sin().abs() * 12. + if j % 9 == 2 { 20. } else { 0. }),
            ],
        }
        .append(&mut st.performance);
    }
    st.cpu = (0..60).map(|i| 0.25 + 0.2 * (i as f32 * 0.35).sin().abs() + if i % 13 == 0 { 0.25 } else { 0.0 }).collect();
    st.traffic = (0..60).map(|i| (6e5 + 5e5 * (i as f32 * 0.3).sin(), 1e5 + 8e4 * (i as f32 * 0.5).cos())).collect();
    st.top = [("explorer", 0.12, 900), ("notepad", 0.06, 420), ("regedit", 0.02, 300), ("write", 0.01, 210), ("hh", 0.01, 120), ("splwow64", 0.0, 80)]
        .iter()
        .map(|p| os::stats::Process { exe: format!(r"C:\Windows\{}.exe", p.0), cpu: p.1, memory: p.2 << 20 })
        .collect();
    let utc = os::util::now();
    let note = |id, app: &str, aumid: &str, title: &str, body: &str, ago| os::notify::Note {
        id,
        app: app.into(),
        aumid: aumid.into(),
        title: title.into(),
        body: body.into(),
        at: utc - ago,
        face: None,
        link: None,
    };
    st.notes = vec![
        note(1, "Mail", "MSEdge", "Olek Kowal", "Are we still on for tomorrow? I can bring the prints.", 240),
        note(2, "Calendar", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Design review", "Starts in 15 minutes in the small room", 3000),
    ];
    st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: Instant::now() + Duration::from_secs(60) });
    for (t, k) in [
        (500, StashKind::Text("https://www.rust-lang.org/learn".into())),
        (90, StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), "b".into()])),
        (40, StashKind::Text("Meet at the north entrance, 13:00".into())),
        (5, StashKind::Code { code: "482913".into(), from: "Messages".into() }),
    ] {
        st.stash.push(k, utc - t, None);
    }
    st.stash.items[1].pinned = true;
    let tasks = if smooth_core::i18n::tag().starts_with("zh") {
        ["整理周末徒步路线", "给阳台的薄荷浇水", "预订返程车票"]
    } else {
        ["Send the invoice", "Water the plants", "Book train tickets"]
    };
    st.todos = tasks.into_iter().enumerate().map(|(i, text)| Todo { id: None, text: text.into(), done: i == 2, day }).collect();
    let ev = |t: &str, place: &str, d: i64, m: i64, len: i64| Event { title: t.into(), place: place.into(), start: day.add(d).at(m), end: day.add(d).at(m + len), all_day: false };
    st.events = vec![ev("Design review", "Small room", 0, 990, 45), ev("Dinner with Ola", "", 0, 1140, 90), ev("Dentist", "", 2, 600, 30), ev("Release day", "", 4, 540, 60)];
    st.own = vec![OwnEvent { title: "Call the bank".into(), start: day.at(17 * 60 + 30) }];
    st.weather = Some(Weather {
        today: day,
        temp: 17.0,
        feels: 15.4,
        wind: 14.0,
        humidity: 62.0,
        sky: Sky::Partly,
        day: true,
        hours: (0..24)
            .map(|i| {
                let hour = ((16 + i) % 24) as u8;
                Hour { hour, temp: 17. - i as f32 * 0.4, sky: if i % 5 == 3 { Sky::Rain } else { Sky::Partly }, rain: i as f32 * 7. % 60., day: (6..21).contains(&hour) }
            })
            .collect(),
        days: (0..7).map(|i| (day.add(i), 6.0 + i as f32, 15.0 + (i % 3) as f32 * 2.0, [Sky::Partly, Sky::Rain, Sky::Clear][i as usize % 3])).collect(),
    });
    let win = |label: &str, used, left, length| Window { label: label.into(), used, resets_at: utc + left, length };
    let plan = |id: &str, name: &str, maker: &str, windows, ago| Plan { id: id.into(), name: name.into(), maker: maker.into(), windows, seen: utc - ago, balance: None };
    st.accounts = vec![
        plan("codex", "Codex", "Codex", vec![win("5 小时", 38.0, 9000, 18000), win("每周", 21.0, 2 * 86400, 7 * 86400)], 60),
        plan("antigravity", "Antigravity", "Antigravity", vec![win("Gemini · 5 小时", 56.0, 7200, 18000), win("Gemini · 每周", 34.0, 4 * 86400, 7 * 86400)], 120),
        Plan { id: "deepseek".into(), maker: "DeepSeek".into(), name: "DSH".into(), seen: utc - 60, balance: Some("CNY 28.40".into()), ..Default::default() },
    ];
    st.cfg.ai.codex_official = true;
    st.cfg.ai.antigravity = true;
    st.cfg.ai.deepseek = true;
    st.github = (0..200).map(|i| (day.add(i - 199), [0, 2, 1, 3, 4, 0, 1][(i * i) as usize % 7], (i * i) as u32 % 7 * 2)).map(|(d, l, n)| (d, l, if l == 0 { 0 } else { n.max(1) })).collect();
    for d in 0..7 {
        for (i, a) in ids.iter().enumerate().take(5) {
            st.screen.add(day.add(-d), a, 900 * (5 - i as i64) + d * 700);
        }
    }
    st.recent = vec![("notepad.exe".into(), r"C:\Windows\notepad.exe".into()), ("win.ini".into(), r"C:\Windows\win.ini".into())];
    st.wallpapers.clear();
    st.towns = vec![];
    st
}

#[cfg(test)]
mod control_tests {
    use super::*;
    fn constrained_panels(gfx: &Rc<Gfx>) {
        let mut count = 0;
        for (w, h) in [(1366., 768.), (1280., 720.), (1093., 614.), (1024., 576.), (911., 512.), (960., 540.), (853., 480.), (768., 432.), (640., 360.)] {
            let ctx = Ctx { tools: true, apps: 4, monitor: 1, w, h };
            for name in [
                "start",
                "start-folder",
                "start-az",
                "menu-category",
                "commands",
                "commands-filter",
                "commands-empty",
                "clips-kept",
                "clips-links",
                "clips-search",
                "todos-edit",
                "search",
                "tools",
                "tools-rate",
                "tools-day",
                "tools-interval",
                "tools-colour",
                "tools-invalid",
                "month",
                "week",
                "player",
                "player-blank",
                "player-live",
                "focus",
                "focus-task",
                "focus-paused",
                "focus-end",
                "todos",
                "todos-active",
                "todos-pending",
                "todos-undo",
                "home",
                "wifi",
                "sound",
                "sound-muted",
                "sound-empty",
                "sound-active",
                "wifi-blocked",
                "bluetooth-low",
                "bluetooth",
                "quick",
                "mixer",
                "tray",
                "power",
                "clips",
                "settings",
                "settings-look",
                "weather",
                "weather-empty",
            ] {
                let mut st = demo(true, None, None);
                st.cfg.bar = Default::default();
                st.cfg.home = Default::default();
                let v = match name {
                    "settings" => What::Settings(Page::Desktop),
                    "settings-look" => What::Settings(Page::Look),
                    "wifi" => What::Quick(Quick::Wifi),
                    "sound" => What::Quick(Quick::Sound),
                    "bluetooth" => What::Quick(Quick::Bluetooth),
                    "quick" | "mixer" => {
                        st.mixer = name == "mixer";
                        What::Quick(Quick::Main)
                    }
                    "tray" => What::Quick(Quick::Tray),
                    "power" => What::Quick(Quick::Power),
                    _ => pick(&mut st, name).unwrap().remove(0),
                };
                if matches!(name, "month" | "week") {
                    st.own = (0..9).map(|i| OwnEvent { title: i.to_string(), start: st.day.at(600 + i) }).collect();
                }
                if name == "search" {
                    st.results = vec![st.results[0].clone(); 7];
                    st.selected = 6;
                }
                let size = views::size(&st, &gfx.shared, ctx, &v);
                let r = if matches!(v, What::Settings(_)) { layout::sheet(ctx, size, None) } else { layout::popover(&st, ctx, rect(w * 0.5, h - 40., 1., 1.), size) };
                let check = |a: Rect, width: f32, height: f32| {
                    assert!(a.x >= -1. && a.y >= -1. && a.w > 0. && a.h > 0. && a.right() <= width + 1. && a.bottom() <= height + 1., "{w}x{h} {name} {a:?} in {width}x{height}");
                };
                gfx.offscreen(r.w.ceil() as u32, r.h.ceil() as u32, 1., |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    views::draw(&mut ui, &v);
                    for spot in &ui.out.spots {
                        check(spot.r, r.w, r.h);
                    }
                    let spots = &ui.out.spots;
                    match name {
                        "start" => {
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Commands)));
                            assert_eq!(spots.iter().filter(|s| matches!(s.act, Act::Open(What::Calendar | What::Todos | What::Focus))).count(), if h >= 530. { 3 } else { 0 });
                        }
                        "commands" | "commands-filter" | "commands-empty" => {
                            assert!(st.commands() && st.local_results());
                            assert_eq!(ui.out.body.is_some(), name != "commands-empty");
                            assert!(spots.iter().any(|s| matches!(s.act, Act::QuickTools(None))));
                        }
                        "clips-kept" | "clips-links" | "clips-search" => {
                            assert!(!spots.iter().any(|s| matches!(s.act, Act::StashClear)));
                            assert_eq!(spots.iter().filter(|s| matches!(s.act, Act::Sort(_))).count(), Sort::ALL.len());
                        }
                        "todos-edit" => {
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Field(Field::RenameTodo))));
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Submit(Field::RenameTodo))));
                        }
                        "sound" | "sound-muted" | "sound-empty" | "sound-active" => {
                            assert_eq!(ui.out.body.is_none(), name == "sound-empty");
                            let master = spots.iter().find(|s| matches!(s.act, Act::Slide(Slide::Volume)));
                            assert_eq!(master.is_some(), name != "sound-empty");
                            if let Some(s) = master {
                                assert_eq!(s.value, 0.62);
                                assert!(s.r.h > 26.);
                                assert!(spots.iter().any(|s| matches!(s.act, Act::Mute) && s.role == Role::Toggle(name == "sound-muted")));
                            }
                            for s in spots {
                                assert_eq!(spots.iter().filter(|other| other.r.contains(s.r.cx(), s.r.cy())).count(), 1);
                            }
                        }
                        "wifi-blocked" => assert!(ui.out.body.is_none()),
                        "quick" | "mixer" => assert!(!spots.iter().any(|s| matches!(s.act, Act::Wifi(_) | Act::Bluetooth(_)))),
                        "search" => assert!(ui.out.body.is_some()),
                        "weather" | "weather-empty" => {
                            assert!(r.h <= h - 24.);
                            if name == "weather-empty" {
                                assert!(ui.out.body.is_none() && r.h <= 204.);
                            } else if r.h < 489.5 {
                                assert!(ui.out.body.is_some_and(|(a, height)| height > a.h && height >= 454.));
                            }
                        }
                        "tools" => assert_eq!(spots.iter().filter(|s| matches!(s.act, Act::QuickTools(Some(_)))).count(), 6),
                        name if name.starts_with("tools-") => {
                            let copies = spots.iter().filter(|s| matches!(s.act, Act::Result(_))).count();
                            assert_eq!(
                                copies,
                                match name {
                                    "tools-invalid" => 0,
                                    "tools-colour" => 3,
                                    _ => 1,
                                }
                            );
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::Day(_))), matches!(name, "tools-interval" | "tools-day"));
                            for spot in spots {
                                assert_eq!(spots.iter().filter(|s| s.r.contains(spot.r.cx(), spot.r.cy())).count(), 1);
                            }
                        }
                        "month" | "week" => {
                            let days = spots.iter().filter(|s| matches!(s.act, Act::Day(_))).count();
                            assert!(days >= 7 && (name != "week" || days < 14));
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Field(Field::Agenda))));
                            assert!(ui.out.body.is_some_and(|(a, total)| total >= 360. && a.h >= 39. && a.h <= 161.));
                            assert!(!spots.iter().any(|s| matches!(s.act, Act::Media(_) | Act::Tab(_) | Act::Timer(_) | Act::TimerPause)));
                        }
                        "player" | "player-blank" | "player-live" => {
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::Slide(Slide::Seek))), name == "player");
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::Media(os::media::Cmd::Next))), name == "player");
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Media(os::media::Cmd::Toggle))));
                            assert!(!spots.iter().any(|s| matches!(s.act, Act::Day(_) | Act::Tab(_) | Act::Timer(_) | Act::TimerPause)));
                        }
                        "todos" | "todos-active" | "todos-pending" | "todos-undo" => {
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::TodoUndo)), name == "todos-undo");
                            assert!(spots.iter().any(|s| matches!(s.act, Act::PendingOnly(true))));
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Field(Field::Todo))));
                            assert!(ui.out.body.is_some());
                        }
                        "focus-task" | "focus-paused" | "focus-end" => {
                            assert!(spots.iter().any(|s| matches!(s.act, Act::TodoFinish(_))));
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::TimerPause)), name != "focus-end");
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::TimerExtend)), name != "focus-end");
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::Timer(300))), name == "focus-end");
                            assert_eq!(spots.iter().any(|s| matches!(s.act, Act::TodoFocus(0))), name == "focus-end");
                        }
                        "focus" => {
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Open(What::Todos))));
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Focus | Act::TimerPause)));
                            assert!(!spots.iter().any(|s| matches!(s.act, Act::Tab(_) | Act::Day(_))));
                        }
                        "home" => {
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Open(What::Calendar))));
                            assert!(spots.iter().any(|s| matches!(s.act, Act::Tab(Tab::Todo))));
                            assert!(!spots.iter().any(|s| matches!(s.act, Act::Day(_) | Act::Media(_))));
                        }
                        _ => {}
                    }
                    if let Some((a, total)) = ui.out.body {
                        check(a, r.w, r.h);
                        p.inner(rect(a.x, a.y, a.w, total), |p| {
                            let mut body = Ui::new(p, &st, ctx);
                            views::body(&mut body, &v);
                            for spot in &body.out.spots {
                                check(spot.r, a.w, total);
                            }
                            if name.starts_with("start") {
                                let hits = &body.out.spots;
                                for s in hits {
                                    assert_eq!(hits.iter().filter(|other| other.r.contains(s.r.cx(), s.r.cy())).count(), 1);
                                }
                                let folders = hits.iter().filter(|s| matches!(s.act, Act::StartFolder(Some(_)))).count();
                                assert_eq!(folders, if name == "start" { st.folders.len() } else { 0 });
                                if name == "start-folder" {
                                    assert_eq!(hits.len(), 2);
                                    assert!(hits.iter().all(|s| matches!((&s.act,&s.alt),(Act::Launch(id),Act::Open(What::Menu(Menu::StartApp(menu)))) if id==menu)));
                                }
                            }
                            if name.starts_with("sound") || name == "wifi" || name.starts_with("bluetooth") {
                                let hits = &body.out.spots;
                                for s in hits {
                                    assert_eq!(hits.iter().filter(|other| other.r.contains(s.r.cx(), s.r.cy())).count(), 1);
                                }
                                if name == "wifi" {
                                    let disconnect = hits.iter().find(|s| matches!(&s.act,Act::Disconnect(ssid) if ssid=="Lighthouse")).unwrap();
                                    assert!(disconnect.r.x > a.w / 2. && disconnect.r.w < 0.5 * a.w);
                                    assert_eq!(hits.iter().filter(|s| matches!(s.act, Act::Connect(..))).count(), 2);
                                }
                                if name.starts_with("sound") {
                                    let count = match name {
                                        "sound-empty" => 0,
                                        "sound-active" => 2,
                                        _ => 3,
                                    };
                                    assert_eq!(hits.iter().filter(|s| matches!(s.act, Act::Slide(Slide::App(_))) && s.r.h > 26.).count(), count);
                                    assert_eq!(hits.iter().filter(|s| matches!(s.act, Act::MuteApp(..))).count(), count);
                                    if count == 3 {
                                        assert!(hits.iter().any(|s| matches!(&s.act,Act::Slide(Slide::App(app)) if app.ends_with("notepad.exe")) && s.value == 0.4));
                                    }
                                }
                            }
                            if name == "settings-look" {
                                let cards: Vec<_> = body.out.spots.iter().filter(|s| s.detail == smooth_core::i18n::tr("Glass style") && matches!(s.role, Role::Radio(_))).collect();
                                assert_eq!(cards.len(), smooth_core::config::Finish::ALL.len());
                                assert_eq!(cards.iter().filter(|s| matches!(s.role, Role::Radio(true))).count(), 1);
                                assert!(cards.iter().all(|s| s.r.w >= 80. && s.r.h >= 56. && s.r.bottom() <= a.h));
                                assert!(cards.windows(2).all(|pair| pair[0].r.right() < pair[1].r.x));
                            }
                            if name.starts_with("todos") {
                                let hits = &body.out.spots;
                                let targets: Vec<_> = hits
                                    .iter()
                                    .filter_map(|s| match s.act {
                                        Act::TodoFocus(i) => Some(i),
                                        _ => None,
                                    })
                                    .collect();
                                let expected: &[usize] = match name {
                                    "todos-active" => &[],
                                    "todos-pending" => &[1, 2],
                                    "todos-undo" => &[0],
                                    _ => &[0, 1],
                                };
                                assert_eq!(targets, expected);
                                assert_eq!(hits.iter().any(|s| matches!(s.act, Act::Open(What::Focus))), name == "todos-active");
                                for target in hits {
                                    assert_eq!(hits.iter().filter(|s| s.r.contains(target.r.cx(), target.r.cy())).count(), 1);
                                }
                            }
                            if matches!(name, "month" | "week") {
                                assert_eq!(body.out.spots.iter().filter(|s| matches!(s.act, Act::EventDelete(_))).count(), 9);
                            }
                            if name == "search" {
                                assert_eq!(body.out.spots.iter().filter(|s| matches!(s.act, Act::Result(_)) && s.r.h >= 40.).count(), 7);
                                assert!(body.out.ring.unwrap().0.y >= 300.);
                            }
                        });
                    }
                })
                .unwrap();
                count += 1;
            }
        }
        eprintln!("offscreen compact panels={count}");
    }
    fn search_and_media(gfx: &Rc<Gfx>) {
        {
            let ctx = Ctx { tools: true, apps: 4, monitor: 1, w: 1366., h: 768. };
            let mut st = demo(true, None, None);
            st.selected = 0;
            st.drafts.insert(Field::Search, TextBox::new("2+2"));
            st.results = crate::search::results(&st, "2+2");
            assert!(matches!(&st.results[0].act, Act::Copy(v) if v == "4"));
            gfx.offscreen(670, 320, 1., |p| {
                let mut ui = Ui::new(p, &st, ctx);
                views::draw(&mut ui, &What::Start);
                let primary = ui.out.spots.iter().find(|s| matches!(s.act, Act::Result(0))).unwrap();
                assert_eq!(primary.label, smooth_core::i18n::tr("Copy"), "calculator action label");
            })
            .unwrap();
            let start = Instant::now();
            for (q, page) in [
                ("媒体中心", Some(Page::Home)),
                ("松岚", Some(Page::Look)),
                ("灵动岛", Some(Page::Desktop)),
                ("接管系统设置入口", None),
                ("系统设置", None),
                ("布局预设", None),
                ("网易云", Some(Page::Home)),
                ("同步歌词", Some(Page::Home)),
                ("lrc", Some(Page::Home)),
                ("微信输入法", Some(Page::Bar)),
                ("中英切换", Some(Page::Bar)),
                ("开机自启动", Some(Page::General)),
                ("勿扰", Some(Page::Games)),
                ("ArKe", Some(Page::Files)),
                ("Win+E", Some(Page::Files)),
                ("pulse", None),
                ("ARGUS", Some(Page::Tasks)),
                ("反重力", Some(Page::Connections)),
                ("ctrl shift esc", Some(Page::Tasks)),
                ("不存在的关键词", None),
            ] {
                st.drafts.insert(Field::SettingsSearch, TextBox::new(q));
                let mut seen = Vec::new();
                gfx.offscreen(936, 650, 1., |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    views::settings::draw(&mut ui, Page::General);
                    let mut body = Ui::new(ui.p, &st, ctx);
                    body.out.settings_hits = ui.out.settings_hits;
                    views::settings::body(&mut body, Page::General);
                    for spot in body.out.spots {
                        if let Act::FindSetting(p, y, _) = spot.act {
                            assert!(y >= 0.);
                            seen.push(p);
                        }
                    }
                })
                .unwrap();
                assert_eq!(seen.first().copied(), page, "query {q}");
            }
            for media in [true, false] {
                st.cfg.home.media = media;
                st.cfg.home.lyrics = false;
                st.settings_index.get_mut().take();
                st.drafts.insert(Field::SettingsSearch, TextBox::new("逐字"));
                gfx.offscreen(936, 650, 1., |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    views::settings::draw(&mut ui, Page::General);
                    let mut body = Ui::new(ui.p, &st, ctx);
                    body.out.settings_hits = ui.out.settings_hits;
                    views::settings::body(&mut body, Page::General);
                    assert_eq!(body.out.spots[0].label, if media { "Dock 歌词" } else { "媒体中心" });
                })
                .unwrap();
            }
            eprintln!("offscreen searches {:?}", start.elapsed());
            pick(&mut st, "pill-music");
            st.cfg.home.media = true;
            st.timer = None;
            st.events.clear();
            let t = st.track.as_mut().unwrap();
            t.position = 1.;
            t.title = "正在播放的媒体标题".repeat(8);
            t.playing = true;
            t.at = Instant::now();
            let w = What::Island(Island::Pill);
            let (width, height) = views::size(&st, &gfx.shared, ctx, &w);
            for (playing, quiet) in [(true, false), (false, false), (true, true), (true, false)] {
                st.look.animations = true;
                st.background_game = quiet;
                st.track.as_mut().unwrap().playing = playing;
                assert!(matches!(st.pill(), Pill::Media));
                assert_eq!(views::size(&st, &gfx.shared, ctx, &w), (width, height));
                gfx.offscreen(width as u32, height as u32, 1., |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    views::draw(&mut ui, &w);
                    let hit = |x| &ui.out.spots.iter().rev().find(|s| s.r.contains(x, height / 2.)).unwrap().act;
                    assert!(matches!(hit(width / 2.), Act::Toggle(What::Player)));
                    let play = ui.out.spots.iter().find(|s| matches!(s.act, Act::Media(os::media::Cmd::Toggle))).unwrap();
                    assert!(matches!(hit(play.r.cx()), Act::Media(os::media::Cmd::Toggle)));
                    assert_eq!(ui.out.wave.is_some(), playing && !quiet);
                    if playing && !quiet {
                        let text = ui.out.marquee.as_ref().unwrap().0;
                        assert!(text.x - smooth_compose::parts::MARQUEE_FEATHER >= 10. + 30. + 8.);
                        assert!(text.right() <= play.r.x);
                    }
                    if quiet {
                        assert!(ui.out.marquee.is_none() && ui.out.sweep.is_none());
                    }
                })
                .unwrap();
            }
        }
    }
    #[test]
    #[ignore = "offscreen checks of all desktop islands and settings; synthetic state only"]
    fn component_matrix() {
        unsafe {
            RoInitialize(RO_INIT_SINGLETHREADED).unwrap();
            let _q = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })
                .unwrap();
            smooth_core::i18n::set_language("zh-cn");
            let gfx = Gfx::new().unwrap();
            gfx.shared.set_locale(smooth_core::i18n::tag());
            let draw = |x, color| {
                gfx.offscreen(160, 48, 1., |p| {
                    p.text("测试 Aa 123", rect(x, 0., 100., 40.), smooth_compose::TextStyle { size: 14., weight: 400, align: smooth_compose::Align::Left, color, wrap: false });
                    p.icon('\u{E700}', rect(x + 100., 0., 24., 40.), 14., color);
                })
                .unwrap()
            };
            let original = draw(0., Color::BLACK);
            assert!(original != draw(0., rgb(0xff3300)));
            assert!(original != draw(8., Color::BLACK));
            assert!(original == draw(0., Color::BLACK));
            gfx.shared.set_locale("en-US");
            gfx.shared.set_family("");
            gfx.shared.set_locale(smooth_core::i18n::tag());
            assert!(original == draw(0., Color::BLACK));
            search_and_media(&gfx);
            constrained_panels(&gfx);
            quick_surfaces(&gfx);
            let mut pages = 0;
            let mut total = 0;
            let mut menus = 0;
            let mut problems = Vec::new();
            for (w, h, scale, dark) in [(1920., 1080., 1., true), (1366., 768., 1.25, false), (1024., 640., 1.5, true), (1100., 720., 1.75, false), (960., 540., 2., true)] {
                let ctx = Ctx { tools: true, apps: 4, monitor: 1, w, h };
                let mut st = demo(dark, None, None);
                pick(&mut st, "tray-pins");
                st.performance.back_mut().unwrap().v = [Some(100.); 5];
                assert!(gfx.shared.measure("100%", 11.8, 650, None).0 <= 38.);
                st.cfg.bar.tool_pins = vec!["files".into(), "tasks".into(), "quota".into()];
                st.cfg.bar.tools = true;
                st.cfg.home.notifications = true;
                st.wallpapers = vec![r"D:\Demo\Lake.jpg".into(), r"D:\Demo\River.jpg".into()];
                let mut cases = Island::ALL.iter().copied().map(What::Island).collect::<Vec<_>>();
                cases.extend(Page::ALL.map(What::Settings));
                cases.extend([What::Orbit(false), What::Orbit(true)]);
                cases.extend([Island::Ai, Island::Github, Island::ScreenTime, Island::Wallpaper, Island::Apps, Island::Memory, Island::Cpu, Island::Disk, Island::Network].map(What::Widget));
                cases.push(What::CodexDone);
                let states = [
                    "start",
                    "start-folder",
                    "start-az",
                    "menu-category",
                    "commands",
                    "commands-filter",
                    "commands-empty",
                    "todos-edit",
                    "clips-kept",
                    "clips-links",
                    "home",
                    "month",
                    "week",
                    "player",
                    "focus",
                    "focus-task",
                    "focus-paused",
                    "focus-end",
                    "todos-active",
                    "todos-pending",
                    "todos-undo",
                    "todos",
                    "notes",
                    "switcher",
                    "windows",
                    "media-preview",
                    "weather",
                    "weather-moon",
                    "weather-cloudy",
                    "weather-rain",
                    "weather-snow",
                    "weather-fog",
                    "weather-storm",
                    "weather-clear",
                    "weather-empty",
                    "pill-code",
                    "pill-volume",
                    "pill-timer",
                    "pill-toast",
                    "pill-next",
                    "pill-music",
                    "search",
                    "tools",
                    "tools-rate",
                    "tools-day",
                    "tools-interval",
                    "tools-colour",
                    "tools-invalid",
                    "clips",
                    "shot",
                    "pill-shot",
                ];
                for idx in 0..cases.len() + states.len() {
                    let v = if idx < cases.len() {
                        cases[idx].clone()
                    } else {
                        let name = states[idx - cases.len()];
                        if name.starts_with("weather-")
                            || name.starts_with("tools")
                            || name.starts_with("pill-")
                            || name.starts_with("focus")
                            || name.starts_with("todos")
                            || name.starts_with("commands")
                            || name.starts_with("clips")
                            || name == "home"
                            || name == "month"
                            || name == "notes"
                            || name == "search"
                        {
                            st = demo(dark, None, None);
                            st.cfg.home.notifications = true;
                        }
                        pick(&mut st, name).unwrap().remove(0)
                    };
                    let (width, height) = views::size(&st, &gfx.shared, ctx, &v);
                    let height = if matches!(v, What::Home | What::Calendar | What::Player) { layout::popover(&st, ctx, rect(w * 0.5, h - 40., 1., 1.), (width, height)).h } else { height };
                    if width <= 0. || height <= 0. {
                        problems.push(format!("empty {v:?}"));
                        continue;
                    }
                    let mut points = 0;
                    let mut validate = |spot: &Spot, area: Rect| {
                        let r = spot.r;
                        if r.x < -1. || r.y < -1. || r.w <= 0. || r.h <= 0. || r.right() > area.w + 1. || r.bottom() > area.h + 1. {
                            problems.push(format!("bounds {v:?} {} {r:?}/{area:?}", spot.label));
                        }
                        if matches!(spot.act, Act::None | Act::Field(_) | Act::Close) {
                            return;
                        }
                        points += 1;
                        if let What::Menu(Menu::Categorize(id)) = &v {
                            assert!(matches!(&spot.act,Act::Categorize(app,_) if app==id));
                            assert!(matches!(spot.role, Role::Radio(_)) && matches!(spot.alt, Act::None));
                            return;
                        }
                        match &spot.alt {
                            Act::Open(menu @ What::Menu(_)) => {
                                let (mw, mh) = views::size(&st, &gfx.shared, ctx, menu);
                                if mw <= 0. || mh < 30. || mw > w || mh > h {
                                    problems.push(format!("menu {v:?} {} {mw}x{mh}", spot.label));
                                }
                                menus += 1;
                            }
                            Act::Url(url) if url.starts_with("ms-settings:") => {}
                            Act::DeviceOptions(_) | Act::TrayMenu(_) => {}
                            _ => problems.push(format!("secondary {v:?} {}", spot.label)),
                        }
                    };
                    gfx.offscreen((width * scale).ceil() as u32, (height * scale).ceil() as u32, scale, |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &v);
                        if v == What::Island(Island::Workspace) {
                            let spots = &ui.out.spots;
                            assert_eq!(spots.len(), 3);
                            for (index, target) in [What::Clips, What::Focus, What::Todos].into_iter().enumerate() {
                                let spot = &spots[index];
                                assert!(matches!(&spot.act, Act::Toggle(panel) if *panel == target));
                                assert!(spot.r.w >= 32. && spot.r.h >= 32.);
                                assert!(index == 0 || spots[index - 1].r.right() <= spot.r.x);
                            }
                        }
                        if v == What::Island(Island::Status) {
                            let spots = &ui.out.spots;
                            let clock = spots.iter().find(|s| matches!(s.alt, Act::Open(What::Menu(Menu::Control(Control::Date))))).unwrap();
                            for y in [clock.r.cy() - 7., clock.r.cy() + 7.] {
                                let hit = spots.iter().rev().find(|s| s.r.contains(clock.r.cx(), y)).unwrap();
                                assert!(matches!(hit.act, Act::Toggle(What::Calendar)));
                            }
                        }
                        for s in &ui.out.spots {
                            validate(s, ui.p.area());
                        }
                        if let Some((a, content)) = ui.out.body {
                            if content > 0. {
                                p.inner(rect(a.x, a.y, a.w, content), |p| {
                                    let mut ui = Ui::new(p, &st, ctx);
                                    views::body(&mut ui, &v);
                                    for s in &ui.out.spots {
                                        validate(s, ui.p.area());
                                    }
                                });
                            }
                        }
                    })
                    .unwrap();
                    if matches!(v, What::Island(_) | What::Settings(_)) && points == 0 {
                        problems.push(format!("unreachable {v:?}"));
                    }
                    total += points;
                    pages += 1;
                }
            }
            eprintln!(
                "islands={} groups={} pages={} rendered={} actions={} menus={} problems={}",
                Island::ALL.len(),
                crate::aether::GROUPS.len(),
                Page::ALL.len(),
                pages,
                total,
                menus,
                problems.len()
            );
            assert!(problems.is_empty(), "{:#?}", &problems[..problems.len().min(22)]);
        }
    }

    fn quick_surfaces(gfx: &Rc<Gfx>) {
        {
            let mut total = 0;
            for (width, height, scale) in [(1920., 1080., 1.5), (1280., 720., 1.), (1024., 640., 1.25)] {
                let mut st = demo(true, None, None);
                pick(&mut st, "tray-quick");
                st.in_use.microphone.push("example".into());
                st.in_use.camera.push("camera".into());
                let ctx = Ctx { tools: false, apps: 6, monitor: 1, w: width, h: height };
                for v in [
                    What::Quick(Quick::Main),
                    What::Quick(Quick::Bluetooth),
                    What::Quick(Quick::Wifi),
                    What::Quick(Quick::Sound),
                    What::Quick(Quick::Power),
                    What::Quick(Quick::Tray),
                    What::Island(Island::Status),
                    What::Island(Island::Performance),
                    What::Island(Island::Tray),
                    What::Quick(Quick::Main),
                ] {
                    let (w, h) = views::size(&st, &gfx.shared, ctx, &v);
                    if w == 0. || h == 0. {
                        continue;
                    }
                    let check = |spot: &Spot| {
                        if matches!(spot.act, Act::None | Act::Field(_)) {
                            return;
                        }
                        assert!(!matches!(spot.alt, Act::None), "missing secondary action on {v:?} - {}", spot.label);
                        assert!(matches!(spot.alt, Act::Open(What::Menu(_)) | Act::Url(_) | Act::TrayMenu(_) | Act::DeviceOptions(_)), "right click must not toggle");
                        assert!(spot.r.w > 0. && spot.r.h > 0. && spot.r.x >= -1. && spot.r.right() <= w + 1., "{v:?} {} {:?}", spot.label, spot.r);
                    };
                    gfx.offscreen((w * scale).ceil() as u32, (h * scale).ceil() as u32, scale, |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &v);
                        for spot in &ui.out.spots {
                            check(spot);
                            total += 1;
                            assert!(spot.r.bottom() <= h + 1., "{v:?} {} {} > {h}", spot.label, spot.r.bottom());
                        }
                        if let Some((a, size)) = ui.out.body {
                            p.inner(rect(a.x, a.y, a.w, size), |p| {
                                let mut ui = Ui::new(p, &st, ctx);
                                views::body(&mut ui, &v);
                                for spot in &ui.out.spots {
                                    check(spot);
                                    total += 1;
                                }
                                if v == What::Quick(Quick::Bluetooth) {
                                    assert_eq!(ui.out.spots.len(), 2);
                                    assert!(matches!(ui.out.spots[0].alt, Act::DeviceOptions(_)));
                                    assert!(matches!(ui.out.spots[1].alt, Act::Open(What::Menu(Menu::Control(Control::Device(_))))));
                                }
                            });
                        }
                    })
                    .unwrap();
                    if v == What::Quick(Quick::Main) {
                        st.mixer = true;
                    }
                }
            }
            assert!(total > 100);
            eprintln!("offscreen secondary hit targets checked={total}");
        }
    }
}
