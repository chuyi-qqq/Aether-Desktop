// Modified by Aether Desktop contributors on 2026-12-31, based on Smooth 0.6.0.
//! A second, tiny process that waits for the first one to end. However that happens, the
//! Windows taskbar comes back.
use smooth_platform::{apps, taskbar, util, wins};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::Duration;
use windows::core::HSTRING;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;

/// What a program that has panicked ends with.
pub const PANIC: u32 = 101;

// An isolated run depends on its private environment. Passing it through
// Explorer would lose those variables and could take over the real desktop.
pub fn needs_desktop(trial: bool, via_desktop: bool, is_set: impl Fn(&str) -> bool, by_shell: impl FnOnce() -> bool) -> bool {
    !trial && !via_desktop && !["AETHER_HOME", "AETHER_TEST", "AETHER_SCREEN"].into_iter().any(is_set) && !by_shell()
}

pub fn from_desktop() -> bool {
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::UI::WindowsAndMessaging::GetShellWindow;
    unsafe {
        let shell = wins::pid(GetShellWindow());
        if shell == 0 {
            return false;
        }
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more && entry.th32ProcessID != std::process::id() {
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        more && entry.th32ParentProcessID == shell
    }
}

pub fn desktop_args(startup: bool) -> &'static str {
    if startup {
        "--startup --via-desktop"
    } else {
        "--via-desktop"
    }
}

pub fn launch_from_desktop(startup: bool) -> windows::core::Result<()> {
    use windows::core::Error;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    let exe = std::env::current_exe()?;
    let target = exe.to_str().ok_or_else(|| Error::new(E_INVALIDARG, "无法读取 Aether 程序路径。"))?;
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let wait = Duration::from_secs(if startup { 12 } else { 3 });
    let result = apps::desktop_execute(target, desktop_args(startup), wait);
    unsafe { CoUninitialize() };
    result.map_err(|e| Error::new(e.code(), "Windows 桌面未能启动 Aether。请等待资源管理器就绪，再从桌面快捷方式启动。"))
}

fn spawn(how: &str, pid: u32) {
    if let Ok(exe) = std::env::current_exe() {
        // Console isolation only. The main window already belongs to the desktop.
        let _ = Command::new(exe).args([how, &pid.to_string()]).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn();
    }
}
pub fn start() {
    spawn("--guard", std::process::id());
}
/// A short-lived helper starts the taskbar recovery watcher.
pub fn detach(pid: u32) {
    spawn("--watch", pid);
}

/// The guard itself.
pub fn watch(pid: u32) {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return taskbar::restore();
        };
        // Holds almost nothing in memory while it waits.
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);

        WaitForSingleObject(p, INFINITE);
        let _ = CloseHandle(p);
    };
    // The next copy may be there already. It looks after the taskbar itself.
    if !running() {
        taskbar::restore();
    }
    let second = Duration::from_secs(1);
    std::thread::sleep(second * 2);
    taskbar::settle();
    // Never relaunch a shell over an active application after a crash.
    // Explorer itself may be down, or just starting. Wait until there is a taskbar to give back,
    // unless another copy has taken over.
    for _ in 0..600 {
        if !taskbar::hidden() || running() {
            break;
        }
        std::thread::sleep(second);
        taskbar::restore();
        if !taskbar::hidden() {
            std::thread::sleep(second * 2);
            taskbar::settle();
        }
    }
}

/// Each data folder has its own instance.
fn name() -> HSTRING {
    let id = util::data_dir().to_string_lossy().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    HSTRING::from(format!("Local\\AetherShell-{id:016x}"))
}
fn running() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name()).map(|m| CloseHandle(m)).is_ok() }
}
/// `true` when this is the only instance using this data folder.
pub fn alone() -> bool {
    unsafe {
        let Ok(m) = CreateMutexW(None, false, &name()) else { return false };
        // Kept open until the process ends, but not if it belongs to somebody else: it would outlive them.
        let ours = GetLastError() != ERROR_ALREADY_EXISTS;
        if !ours {
            let _ = CloseHandle(m);
        }
        ours
    }
}
/// Wait for a process to end, but not for longer than that.
pub fn ended(pid: u32, time: Duration) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return true };
        let gone = WaitForSingleObject(p, time.as_millis() as u32) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_off_only_the_first_external_launch() {
        assert!(needs_desktop(false, false, |_| false, || false));
        assert!(!needs_desktop(false, false, |_| false, || true));
        assert!(!needs_desktop(false, true, |_| false, || panic!("would relaunch recursively")));
        assert_eq!(desktop_args(true), "--startup --via-desktop");
        assert_eq!(desktop_args(false), "--via-desktop");
    }

    #[test]
    fn isolated_runs_never_lose_their_private_environment() {
        for k in ["AETHER_HOME", "AETHER_TEST", "AETHER_SCREEN"] {
            assert!(!needs_desktop(false, false, |key| key == k, || panic!("isolated launch")));
        }
        assert!(!needs_desktop(true, false, |_| false, || panic!("trial launch")));
    }
}
