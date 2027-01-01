//! Built-in destinations shared by Dock, settings and Start.
use crate::state::{Act, Page, What};
pub fn target(p: Page) -> Act {
    match p {
        Page::Files => Act::Manager(crate::manager::Kind::Files),
        Page::Tasks => Act::Manager(crate::manager::Kind::Tasks),
        _ => Act::Open(What::Settings(p)),
    }
}
use crate::ui::g;

pub const TOOLS: [(&str, &str, Page, char); 3] = [("files", "文件管理", Page::Files, g::FOLDER), ("tasks", "任务管理", Page::Tasks, g::CPU), ("quota", "AI 额度", Page::Ai, g::BOLT)];

pub const GROUPS: [(&str, char, &[Page]); 7] = [
    ("桌面美化", g::BRUSH, &[Page::Desktop, Page::Look, Page::Bar]),
    ("文件管理", g::FOLDER, &[Page::Files]),
    ("任务管理", g::CPU, &[Page::Tasks, Page::Performance]),
    ("AI 额度", g::BOLT, &[Page::Ai, Page::Connections]),
    ("游戏与提醒", '\u{E7FC}', &[Page::Games, Page::GameList, Page::Alerts]),
    ("效率工具", g::APPS, &[Page::Home, Page::Search, Page::Feeds]),
    ("应用设置", g::SETTINGS, &[Page::General, Page::Keys, Page::Privacy, Page::About]),
];

pub const SHORTCUTS: [(&str, char, Page, &str); 4] = [
    ("Dock 歌词", g::HEADPHONES, Page::Home, "Dock歌词 同步歌词 逐字 双行 单行 歌词校时 音频校时 本地歌词目录 LRC lyrics"),
    ("输入法指示器", g::KEYBOARD, Page::Bar, "输入法 微信输入法 微软拼音 搜狗 百度 讯飞 小狼毫 切换输入法 键盘布局 中英文 中英切换 IME"),
    ("游戏免打扰", '\u{E7FC}', Page::Games, "免打扰 勿扰 游戏模式 全屏游戏 游戏保护"),
    ("开机自启", g::POWER, Page::General, "开机启动 自启动 开机自启动 登录启动 启动项 自启 autostart startup"),
];

pub fn aliases(page: Page) -> &'static str {
    SHORTCUTS.iter().find(|s| s.2 == page).map_or("", |s| s.3)
}

pub fn adjacent(page: Page, reverse: bool) -> Page {
    for (_, _, pages) in GROUPS {
        if let Some(i) = pages.iter().position(|p| *p == page) {
            return pages[(i + if reverse { pages.len() - 1 } else { 1 }) % pages.len()];
        }
    }
    page
}

pub fn section(p: Page) -> &'static str {
    match p {
        Page::Desktop => "布局",
        Page::Look => "颜色与动效",
        Page::Bar => "底栏与托盘",
        Page::Files => "启动与系统入口",
        Page::Tasks => "接管与启动",
        Page::Performance => "底栏监控",
        Page::Ai => "用量总览",
        Page::Connections => "接入管理",
        Page::Games => "免打扰",
        Page::GameList => "游戏名单",
        Page::Alerts => "通知",
        Page::Home => "媒体与主页",
        Page::Search => "开始与搜索",
        Page::Feeds => "天气与日历",
        Page::General => "常规",
        Page::Keys => "快捷键",
        Page::Privacy => "隐私",
        Page::About => "关于与致谢",
    }
}

#[test]
fn every_page_has_one_parent() {
    for page in Page::ALL {
        assert_eq!(GROUPS.iter().filter(|g| g.2.contains(&page)).count(), 1);
        assert!(!section(page).is_empty());
        assert_eq!(adjacent(adjacent(page, false), true), page);
    }
    assert_eq!(GROUPS.iter().map(|g| g.2.len()).sum::<usize>(), Page::ALL.len());
}
