// Aether Desktop contributors, 2027-01-02. GPL-3.0-only.
//! Windows Start's optional local catalog. Keep only answers for installed applications.
use serde::Deserialize;
use smooth_core::config::AppCategory;
use smooth_platform::apps::App;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use windows::Win32::Storage::Compression::*;

const MAX_BYTES: usize = 16 * 1024 * 1024;

fn unpack(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return None;
    }
    let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    if json.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        return Some(json.to_vec());
    }
    if !bytes.starts_with(&[10, 81, 229, 192]) {
        return None;
    }
    let mut handle = DECOMPRESSOR_HANDLE::default();
    let mut size = 0;
    // Use buffer mode, including its size query, and cap the output before allocating.
    unsafe {
        CreateDecompressor(COMPRESS_ALGORITHM_LZMS, None, &mut handle).ok()?;
        let _ = Decompress(handle, Some(bytes.as_ptr().cast()), bytes.len(), None, 0, Some(&mut size));
        let result = if (1..=MAX_BYTES).contains(&size) {
            let mut data = vec![0u8; size];
            let ok = Decompress(handle, Some(bytes.as_ptr().cast()), bytes.len(), Some(data.as_mut_ptr().cast()), data.len(), Some(&mut size));
            (ok.is_ok() && size == data.len()).then_some(data)
        } else {
            None
        };
        let _ = CloseDecompressor(handle);
        result
    }
}

fn windows_dir() -> Option<String> {
    let mut buf = [0u16; 512];
    let n = unsafe { windows::Win32::System::SystemInformation::GetWindowsDirectoryW(Some(&mut buf)) } as usize;
    (n > 0 && n < buf.len()).then(|| String::from_utf16_lossy(&buf[..n]).to_lowercase())
}

fn local_data(root: &str) -> Option<Vec<u8>> {
    use std::io::Read;
    let file = std::path::Path::new(root).join(r"SystemApps\MicrosoftWindows.Client.Core_cw5n1h2txyewy\StartMenu\Assets\AllAppCategoryMappings");
    [file.clone(), file.with_extension("json")].into_iter().find_map(|path| {
        let mut bytes = Vec::new();
        std::fs::File::open(path).ok()?.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes).ok()?;
        unpack(&bytes)
    })
}

#[derive(Deserialize)]
struct Identifier<'a>(#[serde(borrow)] Cow<'a, str>);

type Matches = HashMap<String, Option<u8>>;
fn read_map(data: &[u8], wanted: &mut Matches) -> Option<()> {
    let map: BTreeMap<&str, Vec<Identifier<'_>>> = serde_json::from_slice(data).ok()?;
    // These identifiers are version dependent. Ignore unfamiliar layouts.
    if !map.get("2")?.iter().any(|s| s.0.eq_ignore_ascii_case("msedge")) || map.get("3")?.is_empty() {
        return None;
    }
    for (key, ids) in map {
        let Ok(cat) = key.parse::<u8>() else { continue };
        for id in ids {
            let id = id.0.trim().trim_matches('"');
            if id.is_empty() {
                continue;
            }
            if let Some(entry) = wanted.get_mut(id) {
                *entry = Some(cat)
            }
        }
    }
    Some(())
}

fn keys(a: &App, root: &str) -> [String; 6] {
    let id = a.id.to_lowercase();
    let model = a.model.to_lowercase();
    let family = id.split_once('!').or_else(|| model.split_once('!')).map(|(pf, _)| pf.to_owned()).unwrap_or_default();
    let target = a.target.to_lowercase();
    let relative = target
        .strip_prefix(root)
        .filter(|v| v.starts_with('\\'))
        .or_else(|| target.get(2..)?.strip_prefix(r"\program files (x86)"))
        .or_else(|| target.get(2..)?.strip_prefix(r"\program files"))
        .unwrap_or("")
        .to_owned();
    let exe = target.rsplit(['\\', '/']).next().and_then(|s| s.strip_suffix(".exe")).unwrap_or("").to_owned();
    [id, model, family, a.tool.clone(), relative, exe]
}

pub fn annotate(apps: &mut [App]) {
    static CACHE: Mutex<Option<Matches>> = Mutex::new(None);
    let Some(root) = windows_dir() else { return };
    let Ok(mut lock) = CACHE.lock() else { return };
    let keys: Vec<_> = apps.iter().map(|a| keys(a, &root)).collect();
    let mut wanted: Matches = keys.iter().flatten().filter(|s| !s.is_empty()).map(|s| (s.clone(), None)).collect();
    if let Some(cached) = lock.as_ref().filter(|old| wanted.keys().all(|s| old.contains_key(s))) {
        for (k, v) in &mut wanted {
            *v = cached[k]
        }
    } else if let Some(data) = local_data(&root) {
        read_map(&data, &mut wanted);
    }
    for (a, ids) in apps.iter_mut().zip(keys) {
        a.category = ids.iter().find_map(|k| wanted.get(k).copied().flatten());
    }
    *lock = Some(wanted)
}

// The OS decides first. Only entries it doesn't cover use the local fallback.
pub fn native(id: u8) -> Option<AppCategory> {
    use AppCategory::*;
    Some(match id {
        2 => Web,
        3 => Games,
        8 => Chat,
        15 => Dev,
        7 | 23 => Creative,
        16 | 17 => Media,
        13 | 14 | 19 | 20 | 24 => Office,
        1 | 5 | 30 => System,
        6 | 9 => Tools,
        4 | 10..=12 | 18 | 21 | 25..=29 => Life,
        _ => return None,
    })
}

pub fn automatic(a: &App) -> AppCategory {
    use AppCategory::*;
    if let Some(cat) = a.category.and_then(native) {
        return cat;
    }
    if a.id.starts_with("steam:") || a.id.starts_with("Valve.Steam.") {
        return Games;
    }
    let n = a.name.trim().to_lowercase();
    let exe = a.target.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_lowercase();
    let file = exe.strip_suffix(".exe").unwrap_or(&exe);
    // Match whole product names or executable basenames. Avoid short substring matches.
    for key in [n.as_str(), file] {
        match key {
            "steam" | "xbox" | "wegame" | "curseforge" | "playnite" | "gog galaxy" | "ubisoft connect" | "ea app" | "battle.net" | "战网" | "暴雪战网" | "epic games launcher" => return Games,
            "chatgpt" | "claude" | "copilot" | "deepseek" | "deepseek harness" | "豆包" | "元宝" | "gemini" | "ollama" | "lm studio" | "千问" | "kimi" | "腾讯元宝" => return Ai,
            "qq" | "tim" | "wechat" | "weixin" | "discord" | "telegram" | "signal" | "slack" | "zoom" | "teams" | "skype" | "微信" | "钉钉" | "飞书" | "企业微信" | "腾讯会议" | "whatsapp"
            | "outlook" | "thunderbird" => return Chat,
            "google chrome" | "microsoft edge" | "chrome" | "msedge" | "brave" | "opera" | "firefox" | "vivaldi" | "arc" | "safari" => return Web,
            "code" | "git" | "node" | "cursor" | "codex" | "antigravity" | "python" | "t3 code" | "dev home" | "terminal" | "cmd" | "powershell" | "pwsh" | "docker" | "godot" | "unity"
            | "postman" | "android studio" | "windows terminal" | "终端" | "命令提示符" => return Dev,
            "vlc" | "spotify" | "foobar2000" | "potplayer" | "mpv" | "cloudmusic" | "itunes" | "media player" | "audacity" | "哔哩哔哩" | "抖音" | "youtube" | "bilibili" | "netflix" => {
                return Media
            }
            "paint" | "mspaint" | "figma" | "obs" | "photos" | "camera" | "blender" | "krita" | "gimp" | "canva" | "inkscape" | "画图" | "相机" | "照片" | "截图工具" | "剪映" | "capcut" => {
                return Creative
            }
            "excel" | "powerpnt" | "winword" | "onenote" | "notion" | "obsidian" | "notepad" | "notes" | "word" | "powerpoint" | "便笺" | "日历" | "记事本" | "写字板" => return Office,
            "onedrive" | "explorer" | "bandizip" | "7zfm" | "winrar" | "arke" | "everything" | "dropbox" | "files" | "文件资源管理器" | "资源管理器" | "迅雷" | "qbittorrent" => {
                return Files
            }
            "settings"
            | "设置"
            | "windows 设置"
            | "control panel"
            | "控制面板"
            | "task manager"
            | "任务管理器"
            | "argus"
            | "运行"
            | "本地安全策略"
            | "步骤记录器"
            | "磁盘清理"
            | "性能监视器"
            | "local security policy"
            | "disk cleanup"
            | "steps recorder" => return System,
            "calculator" | "clock" | "计算器" | "时钟" | "powertoys" | "snipaste" | "sharex" | "rustdesk" | "anydesk" | "teamviewer" | "clash verge" | "clash-verge" | "v2rayn" | "aether desktop" => {
                return Tools
            }
            _ => {}
        }
    }
    for (cat, terms) in [
        (Dev, &["visual studio", "jetbrains", "python ", "git bash", "node.js", "powershell", "docker desktop", "开发工具", "pycharm", "intellij", "android studio", "sublime text"][..]),
        (Games, &["battle.net", "游戏", "魔兽世界", "minecraft", "epic games", "steamvr"]),
        (Web, &["浏览器", "firefox", "chromium"]),
        (Chat, &["telegram desktop", "邮件", "microsoft teams", "微信"]),
        (Files, &["网盘", "云盘", "压缩", "7-zip", "bandizip", "winrar", "google drive"]),
        (Creative, &["photoshop", "illustrator", "obs studio", "premiere", "录屏", "截图", "绘图"]),
        (Office, &["wps", "office", "pdf", "笔记", "文档"]),
        (Media, &["音乐", "视频", "影音", "播放器", "media player"]),
        (Tools, &["输入法", "clash ", "vpn", "翻译", "加速器", "壁纸", "powertoys"]),
        (System, &["磁盘", "系统", "管理工具", "设备管理器", "事件查看器", "控制面板", "任务计划", "注册表", "防火墙", "辅助功能", "windows security"]),
    ] {
        if terms.iter().any(|term| n.contains(term)) {
            return cat;
        }
    }
    if !a.tool.is_empty() || windows_dir_match(&a.target) {
        System
    } else {
        Other
    }
}

fn windows_dir_match(target: &str) -> bool {
    let target = target.to_ascii_lowercase();
    target.contains(r"\windows\system32\") || target.contains(r"\windows\syswow64\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use AppCategory::*;
    fn app(id: &str, name: &str) -> App {
        App { id: id.to_string(), name: name.to_string(), ..Default::default() }
    }
    #[test]
    fn native_category_beats_a_misleading_title_and_unknown_versions_fall_back() {
        let mut a = app("demo", "ChatGPT");
        a.category = Some(3);
        assert_eq!(automatic(&a), Games);
        a.category = Some(255);
        assert_eq!(automatic(&a), Ai);
        assert_eq!(automatic(&app("steam:123", "Unknown")), Games);
        assert_eq!(automatic(&app("new", "A program")), Other);
    }
    #[test]
    fn built_in_map_matches_family_appid_and_windows_paths() {
        let src = br#"{"2":["msedge"],"3":["sample_123"],"7":["sample_123!photo"],"9":["\\system32\\perfmon.exe"],"20":[" \"demo.app\""]}"#;
        let mut apps = [app("Sample_123!Photo", ""), app("Sample_123!other", ""), app("demo.App", ""), app("other", "")];
        apps[3].target = r"C:\WINDOWS\System32\PerfMon.exe".into();
        let ids = apps.each_ref().map(|a| keys(a, r"c:\windows"));
        let mut found = ids.iter().flatten().map(|s| (s.clone(), None)).collect();
        read_map(&unpack(src).unwrap(), &mut found).unwrap();
        assert_eq!(ids.map(|row| row.iter().find_map(|id| found[id])), [Some(7), Some(3), Some(20), Some(9)]);
        assert!(unpack(b"broken").is_none());
        assert!(read_map(b"{}", &mut found).is_none());
    }
    #[test]
    fn desktop_fallback_covers_common_apps() {
        for (name, cat) in [
            ("Bandizip", Files),
            ("暴雪战网", Games),
            ("步骤记录器", System),
            ("本地安全策略", System),
            ("百度网盘", Files),
            ("Clash Verge", Tools),
            ("磁盘清理", System),
            ("CurseForge", Games),
            ("Dev Home", Dev),
            ("DeepSeek Harness", Ai),
        ] {
            assert_eq!(automatic(&app("", name)), cat, "{name}")
        }
    }
    #[test]
    #[ignore = "reads local Start catalog; emits only counts"]
    fn installed_coverage() {
        use std::time::Instant;
        use windows::Win32::System::WinRT::*;
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED).unwrap() };
        let mut apps = smooth_platform::apps::installed();
        let visible: Vec<_> = crate::views::start::groups(&apps).into_iter().flat_map(|(_, v)| v).collect();
        let start = Instant::now();
        annotate(&mut apps);
        let cold = start.elapsed();
        let hits = visible.iter().filter(|&&i| apps[i].category.and_then(native).is_some()).count();
        let mut assigned = HashMap::new();
        for &i in &visible {
            *assigned.entry(format!("{:?}", automatic(&apps[i]))).or_insert(0usize) += 1;
        }
        let expected: Vec<_> = apps.iter().map(automatic).collect();
        let start = Instant::now();
        annotate(&mut apps);
        let warm = start.elapsed();
        assert!(expected.into_iter().eq(apps.iter().map(automatic)));
        eprintln!("visible={} native={hits} cold={cold:?} warm={warm:?} totals={assigned:?}", visible.len());
        assert!(!visible.is_empty() && hits > 0);
        unsafe { RoUninitialize() };
    }
}
