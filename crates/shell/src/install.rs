// Modified by Aether Desktop contributors on 2026-12-27, based on Smooth 0.6.0.
//! Optional per-user installation and startup.
use crate::win::{call, Call};
use smooth_core::i18n::tr;
use smooth_core::APP;
use smooth_platform::{apps, taskbar, util};
use std::path::{Path, PathBuf};
use std::process::Command;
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
pub fn autostart() -> bool {
    let off = util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).is_some_and(|b| b.first().is_some_and(|b| b & 1 != 0));
    !off && startup_value().is_some_and(|v| is_startup(&v, &exe()))
}
pub fn set_autostart(on: bool) -> Done {
    let path = exe();
    if startup_value().is_some_and(|v| !is_startup(&v, &path)) {
        return Err(wrong("其他副本已设置自启。请先在该版本中关闭自启。"));
    }
    if on {
        util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &startup_command(&path))?;
    } else {
        util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
    }
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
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
        Command::new(&to).spawn().map_err(wrong)?;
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
        return Err(wrong("文件关联尚未恢复。请在文件管理页检查当前接管状态。"));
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
    if !confirm_uninstall(ask("卸载 Aether Desktop 并恢复此副本接管的文件关联？", MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES, crate::association::restore_owned)? {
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
