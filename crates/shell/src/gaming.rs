//! Game detection is observational only. No hooks into other processes or changes to system notification settings.
use smooth_core::config::{Config, Games};
use smooth_platform::{util, wins};
use std::time::{Duration, Instant};

pub const SETTLE: Duration = Duration::from_millis(1100);

pub fn name(exe: &str) -> &str {
    exe.rsplit(['\\', '/']).next().unwrap_or("")
}
pub fn matches(cfg: &Games, exe: &str) -> bool {
    !name(exe).is_empty()
        && cfg.exes.iter().any(|s| {
            let rule = s.trim();
            if rule.contains(['\\', '/']) {
                rule.eq_ignore_ascii_case(exe)
            } else {
                rule.eq_ignore_ascii_case(name(exe))
            }
        })
}

fn capture_program(exe: &str, overlay: impl FnOnce() -> bool) -> bool {
    match name(exe).to_ascii_lowercase().as_str() {
        "wechat.exe" | "weixin.exe" | "wechatappex.exe" | "weixinappex.exe" | "wechatplayer.exe" | "qq.exe" | "qqkit.exe" | "qqnt.exe" | "tim.exe" => overlay(),
        "qqscreenshot.exe"
        | "qqcapture.exe"
        | "screenshot.exe"
        | "weixincapture.exe"
        | "qqscreenshots.exe"
        | "txscreenshot.exe"
        | "wxscreenshot.exe"
        | "wxscreencapture.exe"
        | "wxsnapshot.exe"
        | "weixinscreenshot.exe" => true,
        _ => smooth_core::stash::is_shot(exe, None),
    }
}
pub fn selection_window(front: isize, exe: &str) -> bool {
    capture_program(exe, || wins::selection_style(front)) && wins::fullscreen(front).is_some()
}
pub fn selecting(front: isize) -> bool {
    wins::fullscreen(front).is_some() && util::process_path(wins::pid(util::hwnd(front))).is_some_and(|path| capture_program(&path, || wins::selection_style(front)))
}

fn protected(cfg: &Games, exe: &str, fullscreen: bool, d3d: bool, listed: impl FnOnce() -> bool) -> bool {
    cfg.step_aside && (matches(cfg, exe) || d3d || (fullscreen && (cfg.all_fullscreen || exe.to_ascii_lowercase().contains("\\steamapps\\common\\") || listed())))
}

pub fn foreground(cfg: &Games, front: isize, windows: &[wins::Win]) -> bool {
    if !cfg.step_aside {
        return false;
    }
    let pid = wins::pid(util::hwnd(front));
    if pid == std::process::id() {
        return false;
    }
    let current = windows.iter().find(|w| w.hwnd == front && w.pid == pid && !w.exe.is_empty());
    let fallback = if current.is_none() && pid != 0 { util::process_path(pid) } else { None };
    let exe = current.map(|w| w.exe.as_str()).or(fallback.as_deref()).unwrap_or("");
    if capture_program(exe, || wins::selection_style(front)) {
        return matches(cfg, exe);
    }
    protected(cfg, exe, wins::fullscreen(front).is_some(), wins::game_running(), || wins::listed_game(&exe.to_lowercase()))
}

pub fn busy_at_launch() -> bool {
    let cfg = std::fs::read_to_string(util::data_dir().join("config.toml")).ok().map(|s| Config::parse(&s)).unwrap_or_default();
    foreground(&cfg.games, wins::foreground(), &[])
}

#[derive(Default)]
pub struct Protection {
    // A brief foreground change (e.g. an overlay or an exclusive mode reset) must not flash the dock.
    returning: Option<Instant>,
    pub background: bool,
}
impl Protection {
    pub fn update(&mut self, enabled: bool, active: bool, detected: bool, shell: bool, now: Instant) -> bool {
        if !enabled || detected || !active || shell {
            self.returning = None;
            return enabled && (detected || active && shell);
        }
        let due = *self.returning.get_or_insert(now + SETTLE);
        now < due
    }
    pub fn resume_at(&self) -> Option<Instant> {
        self.returning
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windowed_wow_and_exact_names() {
        let cfg = Games::default();
        for path in [r"D:\Games\_retail_\Wow.exe", "WOWCLASSIC.EXE", "WowT.exe", "WowB.exe", "WowClassicT.exe"] {
            assert!(protected(&cfg, path, false, false, || false));
        }
        for path in ["NotWow.exe", "Wow.exe.bak", "WowLauncher.exe", "Battle.net.exe", ""] {
            assert!(!protected(&cfg, path, false, false, || false));
        }
    }
    #[test]
    fn fullscreen_fallback_and_manual_disable() {
        let mut cfg = Games::default();
        assert!(protected(&cfg, "", true, false, || false));
        cfg.all_fullscreen = false;
        assert!(!protected(&cfg, "browser.exe", true, false, || false));
        assert!(protected(&cfg, "", false, true, || false));
        assert!(protected(&cfg, "game.exe", true, false, || true));
        assert!(protected(&cfg, r"D:\SteamApps\common\Game\game.exe", true, false, || false));
        cfg.step_aside = false;
        assert!(!protected(&cfg, "Wow.exe", true, true, || true));
    }
    #[test]
    fn capture_overlay_preserves_desktop_protection() {
        let cfg = Games::default();
        for p in
            ["Weixin.exe", r"C:\WX\WeChat.exe", "QQ.exe", r"C:\QQ\QQKit.exe", "qqkit.EXE", "QQNT.exe", "QQScreenshot.exe", "SnippingTool.exe", "ScreenClippingHost.exe", "Snipaste.exe", "PixPin.exe"]
        {
            assert!(capture_program(p, || true), "{p}");
        }
        for p in ["QQ.exe", "QQKit.exe", "Weixin.exe", "WeChatPlayer.exe"] {
            assert!(!capture_program(p, || false));
            assert!(protected(&cfg, p, true, false, || false));
        }
        for p in ["Wow.exe", "sim.exe", "NotQQ.exe", "NotQQKit.exe", "browser.exe"] {
            assert!(protected(&cfg, p, true, false, || false), "{p}");
        }
    }
    #[test]
    fn qqkit_keeps_the_previous_game_state() {
        let mut p = Protection::default();
        let t = Instant::now();
        let exe = r"D:\QQ\QQKit.exe";
        let overlay = capture_program(exe, || true);
        let detected = !overlay && protected(&Games::default(), exe, true, true, || true);
        assert!(!p.update(true, false, detected, overlay, t));
        assert!(p.update(true, true, detected, overlay, t + SETTLE * 3));
        assert!(p.resume_at().is_none());
    }
    #[test]
    fn focus_bounce_restarts_delay() {
        let now = Instant::now();
        let mut gate = Protection::default();
        assert!(gate.update(true, false, true, false, now));
        assert!(gate.update(true, true, false, false, now));
        assert!(gate.update(true, true, true, false, now + SETTLE / 2));
        assert!(gate.update(true, true, false, true, now + SETTLE));
        assert!(gate.update(true, true, false, false, now + SETTLE * 2));
        assert!(!gate.update(true, true, false, false, now + SETTLE * 3));
        assert!(!gate.update(false, true, true, true, now));
    }
}
