// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Right-click menus.
use crate::search;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';
/// Leaves the place of the icon empty.
const NONE: char = '\0';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn controls(st: &State, control: &Control) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let sys = |glyph, label: &str, target: &str| i(glyph, label, Act::Url(format!("ms-settings:{target}")));
    let pane = |glyph, label: &str, q| i(glyph, label, Act::Open(What::Quick(q)));
    let pref = |glyph, label: &str, page| i(glyph, label, Act::Open(What::Settings(page)));
    let audio = || sys(g::SPEAKER, "声音设置", "sound");
    let mixer = || sys(g::VOLUME[2], "音量合成器", "apps-volume");
    let bt = || sys(g::BLUETOOTH, "Windows 蓝牙设置", "bluetooth");
    let tray = || sys(g::APPS, "Windows 任务栏设置", "taskbar");
    let notification = || sys(g::BELL, "Windows 通知与勿扰", "notifications");
    let sound = |id: &str| crate::device::sound_properties(id).and_then(|url| i(g::HEADPHONES, "此设备的声音属性", Act::Url(url)));
    match control {
        Control::Module(page) => {
            use crate::aether::{section, GROUPS};
            let mut v = vec![];
            match page {
                Page::Files => v.push(i(g::FOLDER, "打开文件管理器", crate::aether::target(Page::Files))),
                Page::Tasks | Page::Performance => v.push(i(g::CPU, "打开任务管理器", crate::aether::target(Page::Tasks))),
                Page::Ai | Page::Connections if st.cfg.ai.enabled().iter().any(|&on| on) => v.push(i(g::REFRESH, "刷新已开启的额度", Act::RefreshQuota)),
                _ => {}
            }
            if let Some((_, icon, pages)) = GROUPS.iter().find(|(_, _, pages)| pages.contains(page)) {
                for p in *pages {
                    v.push(pref(*icon, section(*p), *p));
                }
            }
            let extra = match page {
                Page::Files => sys(g::DISK, "Windows 存储设置", "storagesense"),
                Page::Tasks | Page::Performance => sys(g::APPS, "Windows 启动应用", "startupapps"),
                Page::Alerts => notification(),
                Page::Games | Page::GameList => sys(g::SPEED, "Windows 游戏模式", "gaming-gamemode"),
                Page::Look => sys(g::BRUSH, "Windows 颜色", "personalization-colors"),
                Page::Desktop | Page::Bar => tray(),
                Page::Home => sys(g::PASTE, "Windows 剪贴板", "clipboard"),
                Page::Search => sys(g::SEARCH, "Windows 搜索权限", "search-permissions"),
                Page::Privacy => sys(g::LOCK, "Windows 隐私设置", "privacy"),
                Page::Keys => sys(g::KEYBOARD, "Windows 键盘设置", "easeofaccess-keyboard"),
                Page::General | Page::About => sys(g::INFO, "关于这台电脑", "about"),
                Page::Feeds => sys(g::CLOCK, "日期和时间", "dateandtime"),
                _ => None,
            };
            if extra.is_some() {
                v.extend([None, extra]);
            }
            v
        }
        Control::Desktop => {
            vec![i(g::SCREEN, "显示桌面", Act::ShowDesktop), sys(g::SCREEN, "显示设置", "display"), sys(g::BRUSH, "个性化", "personalization"), None, pref(g::APPS, "底栏组件", Page::Bar)]
        }
        Control::Start => vec![
            pref(g::SEARCH, "开始与搜索", Page::Search),
            sys(g::APPS, "已安装的应用", "appsfeatures"),
            sys(g::SETTINGS, "Windows 设置", ""),
            sys(g::PIN, "Windows 开始菜单", "personalization-start"),
            None,
            i(g::FOLDER, "文件管理", crate::aether::target(Page::Files)),
            i(g::CPU, "任务管理", crate::aether::target(Page::Tasks)),
            None,
            pref(g::HOME, "Aether 设置", Page::Desktop),
            pref(g::APPS, "底栏与托盘", Page::Bar),
            i(g::CLOSE, "退出 Aether", Act::Quit),
        ],
        Control::Clipboard => vec![i(g::STASH, "剪贴板历史", Act::Open(What::Clips)), sys(g::PASTE, "Windows 剪贴板", "clipboard"), None, pref(g::LOCK, "Aether 隐私设置", Page::Privacy)],
        Control::Clock => {
            let mut v = vec![];
            if let Some(t) = &st.timer {
                v.push(i(if t.paused.is_some() { g::PLAY } else { g::PAUSE }, if t.paused.is_some() { "继续计时" } else { "暂停计时" }, Act::TimerPause));
                v.push(i(g::STOP, "结束计时", Act::TimerStop));
            } else {
                v.push(i(g::FOCUS, "开始专注", Act::Focus));
                v.push(i(g::TIMER, "计时 5 分钟", Act::Timer(300)));
            }
            v.extend([None, sys(g::FOCUS, "Windows 专注助手", "quiethours"), pref(g::HOME, "计时与主页", Page::Home)]);
            v
        }
        Control::Note(id) => {
            let mut v = vec![];
            if st.notes.iter().any(|n| n.id == *id) {
                v.extend([i(g::WINDOW, "打开通知", Act::NoteOpen(*id)), i(g::CLOSE, "忽略此通知", Act::NoteDismiss(*id)), None]);
            }
            v.extend([notification(), pref(g::BELL, "Aether 通知", Page::Alerts)]);
            v
        }
        Control::Todo(index) => {
            let mut v = vec![];
            if let Some(t) = st.todos.get(*index) {
                v.push(i(g::EDIT, tr("Edit task"), Act::EditTodo(*index)));
                if !t.done && st.timer.is_none() {
                    v.push(i(g::FOCUS, tr("Focus"), Act::TodoFocus(*index)));
                }
                v.extend([i(g::CHECK, if t.done { "标为未完成" } else { "标为完成" }, Act::TodoDone(*index)), i(g::COPY, "复制待办内容", Act::Copy(t.text.clone())), None]);
            }
            v.push(pref(g::HOME, "待办与主页", Page::Home));
            v
        }
        Control::Wallpaper(path) => {
            let mut v = vec![];
            if let Some(path) = path.as_ref().filter(|p| crate::device::local_file(p)) {
                v.extend([i(g::FOLDER, "打开图片位置", Act::Reveal(path.clone())), i(g::MORE, "显示 Windows 菜单…", Act::ShellFile(path.clone())), None]);
            }
            v.extend([sys(g::PICTURE, "桌面背景", "personalization-background"), sys(g::BRUSH, "Windows 颜色", "personalization-colors"), pref(g::HOME, "桌面布局", Page::Desktop)]);
            v
        }
        Control::Feeds(github) => {
            let mut v = vec![];
            let name = &st.cfg.feeds.github;
            if *github && !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                v.push(i(g::CODE, "在浏览器打开 GitHub 主页", Act::Url(format!("https://github.com/{name}"))));
            }
            v.extend([pref(g::GLOBE, if *github { "GitHub 账号设置" } else { "天气与日历" }, Page::Feeds), pref(g::APPS, "底栏组件", Page::Bar), pref(g::LOCK, "联网与隐私", Page::Privacy)]);
            v
        }
        Control::TimeUsed => vec![i(g::CALENDAR, "回到今天", Act::ScreenDay(0)), pref(g::CLOCK, "应用使用时长设置", Page::Privacy), sys(g::CLOCK, "日期和时间", "dateandtime")],
        Control::Window(h) => {
            let Some(win) = st.wins.iter().find(|w| w.hwnd == *h) else { return vec![pref(g::APPS, "窗口与切换快捷键", Page::Keys)] };
            let mut v = vec![i(g::WINDOW, if win.minimized { "还原并切换" } else { "切换到窗口" }, Act::Window(*h))];
            if !win.minimized {
                v.push(i(g::DOWN, "最小化", Act::Minimize(*h, win.pid)));
            }
            if crate::device::local_file(&win.exe) {
                v.push(i(g::FOLDER, "打开文件所在位置", Act::Reveal(win.exe.clone())));
                v.push(i(g::MORE, "显示 Windows 文件菜单…", Act::ShellFile(win.exe.clone())));
            }
            v.extend([None, i(g::CLOSE, "关闭此窗口", Act::CloseWindow(*h))]);
            v
        }
        Control::Device(request) => {
            // A paired device can disappear or disconnect while the menu is open.
            let d = st.net.devices.iter().find(|d| match request.container {
                Some(id) => d.container == Some(id),
                None => d == &request,
            });
            let mut v = vec![i(QUESTION, d.map_or("设备不可用", |d| d.name.as_str()), Act::None)];
            if let Some(id) = d.and_then(|d| d.container) {
                if let Some(endpoint) = st.sound.devices.iter().filter(|s| s.container == Some(id)).min_by_key(|e| e.id != st.sound.device) {
                    if endpoint.id != st.sound.device {
                        v.push(i(g::SPEAKER, "设为声音输出", Act::Output(endpoint.id.clone())));
                    }
                    if let Some(item) = sound(&endpoint.id) {
                        v.push(Some(item));
                    }
                }
                v.push(i(g::MORE, "Windows 设备菜单…", Act::DeviceOptions(id)));
                v.push(None);
            }
            v.extend([bt(), audio(), i(g::REFRESH, "刷新设备", Act::RefreshBluetooth)]);
            v
        }
        Control::Quick(Quick::Bluetooth) => vec![bt(), sys(g::ADD, "添加或管理设备", "connecteddevices"), None, i(g::REFRESH, "刷新配对设备", Act::RefreshBluetooth)],
        Control::Quick(Quick::Wifi) | Control::Network => {
            let mut v = vec![sys(g::NETWORK, "网络和 Internet 设置", "network-status")];
            if !st.net.wireless {
                v.push(sys(g::ETHERNET, "以太网", "network-ethernet"));
            }
            if st.net.wifi.is_some() {
                v.extend([sys(g::WIFI[4], "Wi-Fi 设置", "network-wifi"), sys(g::LINK, "管理已知网络", "network-wifisettings")]);
                if st.net.blocked {
                    v.push(sys(g::PLACE, "位置访问权限", "privacy-location"));
                }
            }
            v.extend([None, sys(g::SETTINGS, "高级网络设置", "network-advancedsettings")]);
            v
        }
        Control::Quick(Quick::Sound) | Control::Output(_) | Control::Mixer => {
            let mut v = vec![];
            if let Control::Output(id) = control {
                if st.sound.devices.iter().any(|e| e.id == *id) {
                    if let Some(p) = sound(id) {
                        v.push(Some(p));
                    }
                }
            }
            v.extend([mixer(), audio(), sys(g::HEADPHONES, "管理声音设备", "sound-devices")]);
            if !matches!(control, Control::Output(_)) && !st.sound.device.is_empty() {
                v.push(sys(g::INFO, "默认输出设备属性", "sound-defaultoutputproperties"));
            }
            v
        }
        Control::Quick(Quick::Power) => vec![sys(g::POWER, "电源与电池", "powersleep"), sys(g::SCREEN, "显示设置", "display")],
        Control::Accessibility => vec![
            sys(g::ACCESS, "文本大小与显示", "easeofaccess-display"),
            sys(g::BRUSH, "视觉效果与动画", "easeofaccess-visualeffects"),
            sys(g::SEARCH, "放大镜", "easeofaccess-magnifier"),
            sys(g::PICKER, "鼠标指针与触控", "easeofaccess-mousepointer"),
            sys(g::KEYBOARD, "键盘辅助功能", "easeofaccess-keyboard"),
            sys(g::SPEAKER, "音频辅助功能", "easeofaccess-audio"),
        ],
        Control::Display => {
            vec![sys(g::SCREEN, "显示设置", "display"), sys(g::NIGHT, "夜间模式", "nightlight"), sys(g::SETTINGS, "高级显示设置", "display-advanced"), sys(g::CAST, "投影到此电脑", "project")]
        }
        Control::Quick(Quick::Tray) => vec![tray(), pref(g::PIN, "底栏与托盘图标", Page::Bar)],
        Control::Quick(Quick::Main) => vec![sys(g::SETTINGS, "Windows 设置", ""), tray(), notification(), None, pref(g::HOME, "Aether 设置", Page::Desktop), pref(g::APPS, "底栏组件", Page::Bar)],
        Control::Microphone => vec![sys(g::MIC, "麦克风隐私设置", "privacy-microphone"), sys(g::INFO, "默认输入设备属性", "sound-defaultinputproperties"), audio()],
        Control::Camera => vec![sys(g::CAMERA, "相机隐私设置", "privacy-webcam"), sys(g::SETTINGS, "管理相机", "camera")],
        Control::Date => vec![sys(g::CLOCK, "调整日期和时间", "dateandtime"), notification(), None, i(g::HOME, "打开主页", Act::Open(What::Home)), pref(g::SETTINGS, "主页设置", Page::Home)],
        Control::Notifications => vec![notification(), pref(g::BELL, "Aether 提醒", Page::Alerts), pref(g::SHIELD, "游戏免打扰", Page::Games)],
        Control::Focus => vec![sys(g::FOCUS, "Windows 专注助手", "quiethours"), notification(), None, pref(g::TIMER, "Aether 主页", Page::Home)],
        Control::Theme => vec![sys(g::BRUSH, "Windows 颜色", "personalization-colors"), sys(g::PICTURE, "桌面背景", "personalization-background"), None, pref(g::HOME, "Aether 外观", Page::Desktop)],
        Control::Performance => {
            vec![i(g::SPEED, "打开性能监控", Act::Performance(0)), i(g::CPU, "打开任务管理器", crate::aether::target(Page::Tasks)), None, pref(g::SETTINGS, "底栏监控设置", Page::Performance)]
        }
        Control::Media => {
            use crate::lyrics::Command;
            let mut items = vec![pane(g::SPEAKER, "声音输出", Quick::Sound), mixer(), audio(), None];
            if st.cfg.home.lyrics && st.cfg.home.media {
                items.push(i(g::FOLDER, "打开歌词目录", Act::Lyrics(Command::Folder)));
                items.push(i(g::MORE, "重新读取本地歌词", Act::Lyrics(Command::Reload)));
                if st.lyrics.ready() {
                    items.extend([
                        i(g::CLOCK, "恢复自动同步", Act::Lyrics(Command::Reset)),
                        i(g::CLOCK, "现在对齐第一句", Act::Lyrics(Command::Align)),
                        i(g::UP, "歌词提前 0.5 秒", Act::Lyrics(Command::Adjust(500))),
                        i(g::DOWN, "歌词延后 0.5 秒", Act::Lyrics(Command::Adjust(-500))),
                    ]);
                }
                items.push(None);
            }
            items.push(i(g::HOME, "打开主页", Act::Open(What::Home)));
            items.push(pref(g::SETTINGS, "媒体与主页设置", Page::Home));
            items
        }
    }
}

fn items(st: &State, monitor: isize, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true });
    let file_context = |id: &str| {
        let path = st.app(id).map(|a| a.target.as_str()).filter(|p| crate::device::local_file(p)).unwrap_or(id);
        crate::device::local_file(path).then(|| i(g::MORE, "显示 Windows 文件菜单…", Act::ShellFile(path.into())))
    };
    match m {
        Menu::Control(c) => controls(st, c),
        Menu::Confirm(which) => {
            let (label, act) = match which {
                Confirm::EndTask(id) => ("结束应用可能丢失未保存的内容", Act::EndTask(id.clone())),
                Confirm::TrayProcess(pid, key) => {
                    let current = st.tray.iter().any(|t| t.pin_key == *key && smooth_platform::tray::owner_pid(t) == *pid);
                    if !current {
                        return vec![i(g::CLOSE, "进程已变化，取消", Act::None)];
                    }
                    ("结束进程可能丢失未保存的内容", Act::EndProcess(*pid))
                }
                Confirm::RestoreLayout => ("恢复当前预设、排序和窗口位置？", Act::Set(std::rc::Rc::new(smooth_core::config::Config::restore_layout))),
                Confirm::Clipboard => (tr("Clear all unpinned items?"), Act::StashClear),
                Confirm::Notes => ("清除当前通知？", Act::NotesClear),
                Confirm::Power(s) => (
                    match s {
                        Session::SignOut => "确认注销并关闭应用？",
                        Session::Restart => "确认重启这台电脑？",
                        Session::ShutDown => "确认关闭这台电脑？",
                        Session::Sleep => "确认让电脑进入睡眠？",
                        Session::Lock => "确认锁定电脑？",
                    },
                    Act::Session(*s),
                ),
            };
            vec![i(QUESTION, label, Act::None), None, i(g::CLOSE, "取消", Act::None), bad(g::CHECK, "确认执行", act)]
        }
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            v.extend(file_context(id));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            if open {
                v.push(None);
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::Open(What::Menu(Menu::Confirm(Confirm::EndTask(id.clone()))))));
                }
            }
            v
        }
        Menu::Categorize(id) => {
            let Some(a) = st.app(id) else { return vec![i(g::BACK, tr("Back"), Act::None)] };
            let selected = st.cfg.search.categories.get(id);
            let auto = crate::catalog::automatic(a);
            let source = if a.category.and_then(crate::catalog::native).is_some() { "Windows" } else { tr("Auto") };
            let label = format!("{} · {}", source, super::start::category_name(auto));
            let mut v = vec![i(if selected.is_none() { g::CHECK } else { g::RESTART }, &label, Act::Categorize(id.clone(), None)), None];
            for &cat in smooth_core::config::AppCategory::ALL {
                v.push(i(if selected == Some(&cat) { g::CHECK } else { g::FOLDER }, super::start::category_name(cat), Act::Categorize(id.clone(), Some(cat))));
            }
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.extend(file_context(id));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if st.cfg.search.all_apps && st.folders.iter().any(|(_, list)| list.iter().any(|&index| st.apps[index].id == *id)) {
                v.push(i(g::FOLDER, tr("Move to category…"), Act::Open(What::Menu(Menu::Categorize(id.clone())))));
            }
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))];
            if crate::device::local_file(path) {
                v.push(i(g::MORE, "显示 Windows 菜单…", Act::ShellFile(path.clone())));
            }
            v
        }
        Menu::Bar => {
            let pref = |glyph, label: &str, page| i(glyph, label, Act::Open(What::Settings(page)));
            let mut v = vec![];
            v.extend([
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Desktop))),
                pref(g::APPS, "底栏与输入法", Page::Bar),
                pref(g::HEADPHONES, "媒体与歌词", Page::Home),
                pref(g::SHIELD, "游戏免打扰", Page::Games),
                None,
                i(g::FOLDER, "文件管理", crate::aether::target(Page::Files)),
                i(g::CPU, "任务管理", crate::aether::target(Page::Tasks)),
                i(g::BOLT, "AI 额度", Act::Open(What::Settings(Page::Ai))),
                i(g::SETTINGS, "Windows 任务栏设置", Act::Url("ms-settings:taskbar".into())),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            v
        }
        Menu::Input => {
            use crate::indicator::Action;
            let input = &st.indicator;
            let mut rows = vec![i(QUESTION, "切换输入法", Act::None)];
            for choice in input.choices.iter() {
                let on = Some(choice.id) == input.active;
                rows.push(i(if on { g::CHECK } else { g::KEYBOARD }, &choice.name, Act::Input(Action::Select(choice.id))));
            }
            if !input.choices.is_empty() {
                rows.push(None)
            }
            if matches!(input.mode, "中" | "英" | "简" | "繁") {
                let label = match input.mode {
                    "中" => "切换为英文输入",
                    "英" => "切换为中文输入",
                    _ => "切换中英文",
                };
                rows.push(i(g::GLOBE, label, Act::Input(Action::Toggle)));
            }
            rows.push(i(g::RIGHT, "下一输入法    Win + 空格", Act::Input(Action::Next)));
            rows.push(i(g::SETTINGS, "Windows 语言设置", Act::Url("ms-settings:regionlanguage".into())));
            rows
        }
        Menu::Language => {
            let now = st.cfg.general.language.as_str();
            let line = |code: &str, label: &str| {
                let chosen = code.to_string();
                let act = Act::Set(std::rc::Rc::new(move |c: &mut smooth_core::config::Config| c.general.language = chosen.clone()));
                i(if now == code { g::CHECK } else { NONE }, label, act)
            };
            let mut v = vec![line(smooth_core::i18n::AUTO, tr("Auto"))];
            v.extend(smooth_core::i18n::locales().iter().map(|l| line(l.code, l.name())));
            v
        }
        Menu::Power => vec![
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![i(glyph, label, super::quick::toggle_pin(key.clone()))];
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::Open(What::Menu(Menu::Confirm(Confirm::TrayProcess(*pid, key.clone()))))));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            if st.todo_source(*id).is_some() {
                v.push(i(g::TODO, tr("Add a to-do"), Act::StashTodo(*id)));
            }
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.extend(file_context(f));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend(file_context(p));
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    let v = items(st, ctx.monitor, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    let height = rows_height(&v) + 14.;
    (w.ceil() + 68., if matches!(m, Menu::Input | Menu::StartApp(_) | Menu::Categorize(_)) { height.min((ctx.h - 32.).max(80.)) } else { height })
}
fn rows_height(v: &[Option<Item>]) -> f32 {
    v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum()
}
pub fn draw(ui: &mut Ui, m: &Menu) {
    let a = ui.p.area().inset(7., 7.);
    let rows = items(ui.st, ui.ctx.monitor, m);
    if matches!(m, Menu::Input | Menu::StartApp(_) | Menu::Categorize(_)) && rows_height(&rows) > a.h + 0.5 {
        ui.out.body = Some((a, rows_height(&rows)));
        return;
    }
    draw_rows(ui, a, rows);
}
pub fn body(ui: &mut Ui, m: &Menu) {
    draw_rows(ui, ui.p.area(), items(ui.st, ui.ctx.monitor, m))
}
fn draw_rows(ui: &mut Ui, mut a: smooth_core::Rect, rows: Vec<Option<Item>>) {
    let c = ui.c;
    for i in rows {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        let profile = matches!(i.act, Act::Input(crate::indicator::Action::Select(_)) | Act::Categorize(..));
        let on = profile && i.glyph == g::CHECK;
        if on {
            ui.p.fill(r, 11., c.accent.alpha(0.14));
        }
        let spot = ui.spot(r, &i.label, 11., i.act);
        spot.alt = Act::None;
        if profile {
            spot.role = Role::Radio(on)
        }
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad {
            c.bad
        } else if on {
            c.accent
        } else {
            c.text
        };
        let place = q.cut_left(16.0);
        if i.glyph != NONE {
            ui.p.icon(i.glyph, place, 14.0, if i.bad || on { col } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}
