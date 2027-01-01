// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Optional per-user installation and startup.
use crate::win::{call, Call};
use smooth_core::i18n::tr;
use smooth_core::APP;
use smooth_platform::{apps, taskbar, util};
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::core::{w, Error, HSTRING};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::WindowsAndMessaging::*;

type Done = windows::core::Result<()>;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const REMOVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Aether Desktop";

fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
fn wrong(m: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, m.to_string())
}

fn startup_command(path: &Path) -> String {
    format!("\"{}\" --startup", path.display())
}
fn is_startup(value: &str, path: &Path) -> bool {
    let v = value.trim();
    !path.as_os_str().is_empty() && (v.eq_ignore_ascii_case(&startup_command(path)) || v.eq_ignore_ascii_case(&format!("\"{}\"", path.display())))
}
fn startup_value() -> Option<String> {
    util::reg_text(HKEY_CURRENT_USER, RUN, APP)
}
fn blocked(bytes: Option<&[u8]>) -> bool {
    bytes.is_some_and(|b| !matches!(b.first(), Some(2 | 6)))
}
fn disabled() -> bool {
    blocked(util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).as_deref())
}
pub fn autostart() -> bool {
    !disabled() && startup_value().is_some_and(|v| is_startup(&v, &exe()))
}
fn prior_copy(value: &str) -> Option<&Path> {
    let v = value.trim();
    let name = v.strip_suffix(" --startup").unwrap_or(v).strip_prefix('"')?.strip_suffix('"')?;
    let path = Path::new(name);
    (name.as_bytes().get(1..3) == Some(b":\\") && !name.contains('"') && !name.split('\\').any(|p| p == ".." || p == ".") && path.file_name()?.eq_ignore_ascii_case("Aether.exe")).then_some(path)
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Version([u32; 3], u8, u32);
fn portable(path: &Path) -> Option<(&Path, Version)> {
    let folder = path.parent()?;
    if !path.is_absolute() || !path.file_name()?.eq_ignore_ascii_case("Aether.exe") || folder.file_name()? != "体验版" {
        return None;
    }
    let version = folder.parent()?;
    let v = version.file_name()?.to_str()?.strip_prefix('v')?;
    let number = |s: &str| s.bytes().all(|c| c.is_ascii_digit()).then(|| s.parse::<u32>().ok()).flatten();
    let (main, stage, n) = match v.split_once('-') {
        None => (v, 3, 0),
        Some((main, pre)) => {
            let (kind, n) = pre.split_once('.')?;
            (
                main,
                match kind {
                    "preview" => 0,
                    "beta" => 1,
                    "rc" => 2,
                    _ => return None,
                },
                number(n)?,
            )
        }
    };
    let mut fields = main.split('.');
    let semver = Version([number(fields.next()?)?, number(fields.next()?)?, number(fields.next()?)?], stage, n);
    fields.next().is_none().then_some((version.parent()?, semver))
}
fn sibling(old: &Path, current: &Path) -> bool {
    matches!((portable(old),portable(current)),(Some((a,x)),Some((b,y))) if a.as_os_str().eq_ignore_ascii_case(b.as_os_str()) && x < y)
}

// Never recreate a removed entry, follow a downgrade or change Task Manager's switch.
fn migrate(current: &Path, read: impl Fn() -> Option<String>, write: impl FnOnce(&str) -> Done) -> Done {
    let Some(value) = read() else { return Ok(()) };
    if !prior_copy(&value).is_some_and(|old| sibling(old, current)) || read().as_ref() != Some(&value) {
        return Ok(());
    }
    let command = startup_command(current);
    write(&command)?;
    if read().as_deref() != Some(&command) {
        return Err(wrong("未能确认登录启动项，请检查 Windows 启动应用。"));
    }
    Ok(())
}
pub fn repair_startup() -> Done {
    migrate(&exe(), || startup_value().filter(|_| !disabled()), |value| util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, value))
}

pub fn set_autostart(on: bool) -> Done {
    let path = exe();
    if std::env::var_os("AETHER_HOME").is_some() || std::env::var_os("AETHER_TEST").is_some() {
        return Err(wrong("隔离模式不会修改登录启动项。"));
    }
    if startup_value().is_some_and(|v| !is_startup(&v, &path) && !(on && prior_copy(&v).is_some_and(|old| sibling(old, &path)))) {
        return Err(wrong("其他副本已设置自启。请先在该版本中关闭自启。"));
    }
    if on {
        if disabled() {
            return Err(wrong("Windows 已禁用此启动项，请在系统的「启动应用」中启用。"));
        }
        util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &startup_command(&path))?;
    } else {
        util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
    }
    if autostart() != on {
        return Err(wrong("登录启动项未生效，请检查 Windows 启动应用。"));
    }
    Ok(())
}

fn folder(var: &str, rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_default()).join(rest)
}
fn home() -> PathBuf {
    folder("LOCALAPPDATA", r"Programs\Aether Desktop")
}
fn shortcut() -> PathBuf {
    folder("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Aether Desktop.lnk")
}

/// Ask the running copy to leave, and wait until its file is free.
fn stop(file: &Path) -> Done {
    call(Call::Quit);
    for _ in 0..60 {
        if !file.exists() || std::fs::OpenOptions::new().write(true).open(file).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(wrong(tr("Smooth is still running")))
}

/// Copy this program to the user's programs, with a shortcut and an entry in Installed apps.
pub fn install() -> Done {
    // Shortcuts are written by a COM object.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let (from, to) = (exe(), home().join("Aether.exe"));
    if from != to {
        stop(&to)?;
        std::fs::create_dir_all(home()).map_err(wrong)?;
        std::fs::copy(&from, &to).map_err(wrong)?;
    }
    let path = to.to_string_lossy();
    apps::write_link(&shortcut(), &path, "", tr("A shell for Windows 11"))?;
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    for (k, v) in [
        ("DisplayName", APP),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", env!("CARGO_PKG_AUTHORS")),
        ("DisplayIcon", &path),
        ("InstallLocation", &home().to_string_lossy()),
        ("UninstallString", &format!("\"{path}\" --uninstall")),
    ] {
        util::reg_set_text(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    for (k, v) in [("EstimatedSize", size), ("NoModify", 1), ("NoRepair", 1)] {
        util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    if from != to {
        if startup_value().is_some_and(|v| is_startup(&v, &from) || is_startup(&v, &to)) {
            util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &startup_command(&to))?;
        }
        apps::desktop_execute(&path, crate::guard::desktop_args(false), Duration::from_secs(3))?;
    }
    Ok(())
}

/// After an update: *Installed apps* in Windows should show the version that is there now.
pub fn refresh() {
    let to = home().join("Aether.exe");
    if exe() != to || util::reg_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion").is_none() {
        return;
    }
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    let _ = util::reg_set_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion", env!("CARGO_PKG_VERSION"));
    let _ = util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, "EstimatedSize", size);
}

fn installed_target(current: &Path, target: &Path, registered: Option<&str>, custom_data: bool) -> bool {
    !custom_data && current.is_absolute() && current == target && registered.is_some_and(|v| v == format!("\"{}\" --uninstall", target.display()))
}

fn confirm_uninstall(confirmed: bool, restore: impl FnOnce() -> bool) -> windows::core::Result<bool> {
    if !confirmed {
        return Ok(false);
    }
    if !restore() {
        return Err(wrong("文件关联尚未恢复。请在文件管理页检查旧版关联。"));
    }
    Ok(true)
}

fn recycle(target: &Path) -> Done {
    use windows::Win32::{
        System::Com::{CoCreateInstance, CLSCTX_ALL},
        UI::Shell::{FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName, FOFX_RECYCLEONDELETE, FOF_ALLOWUNDO, FOF_NOERRORUI, FOF_SILENT},
    };
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(target.as_os_str()), None)?;
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOperationFlags(FOFX_RECYCLEONDELETE | FOF_ALLOWUNDO | FOF_NOERRORUI | FOF_SILENT)?;
        op.DeleteItem(&item, None)?;
        op.PerformOperations()?;
        if op.GetAnyOperationsAborted()?.as_bool() || target.try_exists().unwrap_or(true) {
            return Err(wrong("未能移入回收站"));
        }
    }
    Ok(())
}

pub fn uninstall() -> Done {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let to = home().join("Aether.exe");
    let registered = util::reg_text(HKEY_CURRENT_USER, REMOVE, "UninstallString");
    if !installed_target(&exe(), &to, registered.as_deref(), std::env::var_os("AETHER_HOME").is_some()) {
        return Err(wrong("此副本不是已注册的安装版。便携版请先恢复关联并退出，再自行管理目录。"));
    }
    let ask = |text: &str, kind| unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP), kind | MB_SETFOREGROUND) };
    if !confirm_uninstall(ask("卸载 Aether Desktop 并清理本路径的旧版文件关联？", MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES, crate::association::restore_owned)? {
        return Ok(());
    }
    if let Some(pid) = call(Call::Quit) {
        if !crate::guard::ended(pid, Duration::from_secs(10)) {
            return Err(wrong("Aether 仍在退出，请稍后重试。"));
        }
    }
    if !crate::win::another_copy() {
        taskbar::restore();
    }
    if startup_value().is_some_and(|v| is_startup(&v, &to)) {
        set_autostart(false)?;
    }
    let link = shortcut();
    if apps::link_target(&link.to_string_lossy()).is_some_and(|p| Path::new(&p) == to) {
        recycle(&link)?;
    }
    let removed = recycle(&to).is_ok();
    util::reg_delete_tree(HKEY_CURRENT_USER, REMOVE);
    let message = if removed {
        "已卸载 Aether Desktop，个人设置已保留。".to_string()
    } else {
        format!("已解除注册，个人设置已保留。程序文件仍被占用，退出后可将 {} 移入回收站。", to.display())
    };
    ask(&message, MB_OK | MB_ICONINFORMATION);
    Ok(())
}

pub fn failed(e: &Error) {
    if std::env::var_os("AETHER_TEST").is_some() {
        return eprintln!("{e}");
    }
    unsafe {
        MessageBoxW(None, &HSTRING::from(e.message()), w!("Aether Desktop"), MB_OK | MB_ICONERROR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_restore_before_confirmation() {
        assert!(!confirm_uninstall(false, || panic!("must not change anything")).unwrap());
        assert!(confirm_uninstall(true, || false).is_err());
        assert!(confirm_uninstall(true, || true).unwrap());
    }
    #[test]
    fn portable_upgrade() {
        let current = Path::new(r"E:\App\v0.5.0-preview.1\体验版\Aether.exe");
        let old = Path::new(r"E:\App\v0.4.6\体验版\Aether.exe");
        assert!(sibling(old, current));
        assert!(!sibling(current, current));
        assert!(!sibling(Path::new(r"E:\Other\v0.4.6\体验版\Aether.exe"), current));
        assert_eq!(prior_copy(&startup_command(old)), Some(old));
        assert!(prior_copy(&format!("{} --x", startup_command(old))).is_none());
        assert!(prior_copy(r#""E:\Other.exe" --startup"#).is_none());
    }
    #[test]
    fn disabled_and_unrecognized_entries_stay_off() {
        assert!(!blocked(None));
        for byte in [2, 6] {
            assert!(!blocked(Some(&[byte])))
        }
        for byte in [0, 1, 3, 7, 255] {
            assert!(blocked(Some(&[byte])))
        }
        assert!(blocked(Some(&[])));
    }
    #[test]
    #[ignore = "disposable volatile test key, never accesses Run or StartupApproved"]
    fn volatile_startup_migration() -> Done {
        use windows::Win32::System::Registry::*;
        assert!(std::env::var_os("AETHER_TEST").is_some() && std::env::var_os("AETHER_HOME").is_some());
        let subkey = HSTRING::from(format!(r"Software\AetherDesktop-QA-{}", std::process::id()));
        let mut key = HKEY::default();
        let mut created = REG_CREATE_KEY_DISPOSITION::default();
        unsafe {
            RegCreateKeyExW(HKEY_CURRENT_USER, &subkey, None, None, REG_OPTION_VOLATILE, KEY_READ | KEY_WRITE, None, &mut key, Some(&mut created)).ok()?;
        }
        if created != REG_CREATED_NEW_KEY {
            unsafe { RegCloseKey(key).ok()? }
            return Err(wrong("test key already exists"));
        }
        let result = (|| -> Done {
            let current = Path::new(r"E:\App\v0.5.0-preview.1\体验版\Aether.exe");
            let old = Path::new(r"E:\App\v0.4.9-rc.1\体验版\Aether.exe");
            let read = || util::reg_text(key, "", APP).filter(|_| !blocked(util::reg_bytes(key, "", "switch").as_deref()));
            let write = |v: &str| util::reg_set_text(key, "", APP, v);
            migrate(current, read, write)?;
            if read().is_some() {
                return Err(wrong("must not invent value"));
            }
            write(&startup_command(old))?;
            for v in [3, 7, 2] {
                util::reg_set_u32(key, "", "switch", v)?;
                migrate(current, read, write)?;
                let expected = if v == 2 { current } else { old };
                if util::reg_text(key, "", APP) != Some(startup_command(expected)) || util::reg_u32(key, "", "switch") != Some(v) {
                    return Err(wrong("unexpected migration"));
                }
            }
            migrate(old, read, write)?;
            if read() != Some(startup_command(current)) {
                return Err(wrong("downgrade"));
            }
            let previous = Path::new(r"E:\App\v0.5.0-preview.2\体验版\Aether.exe");
            migrate(previous, read, write)?;
            if read() != Some(startup_command(previous)) {
                return Err(wrong("intermediate preview upgrade"));
            }
            let prior = Path::new(r"E:\App\v0.5.0-preview.3\体验版\Aether.exe");
            migrate(prior, read, write)?;
            if read() != Some(startup_command(prior)) {
                return Err(wrong("preview.3 migration"));
            }
            let next = Path::new(r"E:\App\v0.5.0-preview.4\体验版\Aether.exe");
            migrate(next, read, write)?;
            if read() != Some(startup_command(next)) {
                return Err(wrong("preview.4 migration"));
            }
            let latest = Path::new(r"E:\App\v0.5.0-preview.5\体验版\Aether.exe");
            migrate(latest, read, write)?;
            if read() != Some(startup_command(latest)) {
                return Err(wrong("preview.5 migration"));
            }
            let newest = Path::new(r"E:\App\v0.5.0-preview.6\体验版\Aether.exe");
            migrate(newest, read, write)?;
            if read() != Some(startup_command(newest)) {
                return Err(wrong("preview.6 migration"));
            }
            let release = Path::new(r"E:\App\v0.5.0-preview.7\体验版\Aether.exe");
            migrate(release, read, write)?;
            let current_preview = Path::new(r"E:\App\v0.5.0-preview.8\体验版\Aether.exe");
            migrate(current_preview, read, write)?;
            let visual = Path::new(r"E:\App\v0.5.0-preview.9\体验版\Aether.exe");
            migrate(visual, read, write)?;
            let coast = Path::new(r"E:\App\v0.5.0-preview.10\体验版\Aether.exe");
            migrate(coast, read, write)?;
            let desk = Path::new(r"E:\App\v0.5.0-preview.11\体验版\Aether.exe");
            migrate(desk, read, write)?;
            let sound = Path::new(r"E:\App\v0.5.0-preview.12\体验版\Aether.exe");
            migrate(sound, read, write)?;
            let island = Path::new(r"E:\App\v0.5.0-preview.13\体验版\Aether.exe");
            migrate(island, read, write)?;
            migrate(sound, read, write)?;
            migrate(desk, read, write)?;
            migrate(coast, read, write)?;
            migrate(visual, read, write)?;
            migrate(current_preview, read, write)?;
            migrate(release, read, write)?;
            migrate(newest, read, write)?;
            migrate(latest, read, write)?;
            migrate(next, read, write)?;
            migrate(prior, read, write)?;
            migrate(previous, read, write)?;
            migrate(current, read, write)?;
            if read() != Some(startup_command(island)) {
                return Err(wrong("preview upgrade or rollback"));
            }
            Ok(())
        })();
        unsafe {
            RegCloseKey(key).ok()?;
            RegDeleteKeyW(HKEY_CURRENT_USER, &subkey).ok()?;
        }
        result
    }
    #[test]
    fn startup_upgrade_without_overwriting_user_intent() {
        use std::cell::RefCell;
        let current = Path::new(r"E:\App\v0.5.0-rc.10\体验版\Aether.exe");
        let old = Path::new(r"E:\App\v0.5.0-rc.2\体验版\Aether.exe");
        for original in [startup_command(old), format!("\"{}\"", old.display())] {
            let slot = RefCell::new(Some(original));
            let read = || slot.borrow().clone();
            migrate(current, read, |v| {
                slot.replace(Some(v.into()));
                Ok(())
            })
            .unwrap();
            assert_eq!(read(), Some(startup_command(current)));
            migrate(current, read, |_| panic!("second launch")).unwrap();
            migrate(old, read, |_| panic!("downgrade")).unwrap();
        }
        let no = || panic!("must not write");
        for v in [
            None,
            Some(startup_command(Path::new(r"E:\App\v0.5.0\体验版\Aether.exe"))),
            Some(startup_command(Path::new(r"E:\App\v0.3.2-test\体验版\Aether.exe"))),
            Some(format!("{} --try", startup_command(old))),
        ] {
            migrate(current, || v.clone(), |_| no()).unwrap();
        }
        let first = RefCell::new(Some(startup_command(old)));
        migrate(current, || first.take(), |_| no()).unwrap();
        assert!(migrate(current, || Some(startup_command(old)), |_| Ok(())).is_err());
    }
    #[test]
    fn never_touch_a_different_copy() {
        let a = Path::new(r"C:\Example Tools\Aether.exe");
        let b = Path::new(r"D:\Portable\Aether.exe");
        let reg = Some(r#""C:\Example Tools\Aether.exe" --uninstall"#);
        assert!(installed_target(a, a, reg, false));
        assert!(!installed_target(b, a, reg, false));
        assert!(!installed_target(a, a, None, false));
        assert!(!installed_target(a, a, reg, true));
        assert!(is_startup(&startup_command(a), a));
        assert!(is_startup(r#""C:\Example Tools\Aether.exe""#, a));
        assert!(!is_startup(&startup_command(b), a));
        assert!(!is_startup(&format!("{} extra", startup_command(a)), a));
    }
}
