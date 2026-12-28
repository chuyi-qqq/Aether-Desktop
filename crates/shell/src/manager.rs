//! Hand off to independently installed managers. Never install, update or elevate one.
pub(crate) use crate::dockstats::{Performance, Reading, COLORS, METRICS};
use smooth_core::config::Config;
use smooth_platform::util;
use std::{
    path::{Component, Path, PathBuf, Prefix},
    process::Command,
};
use windows::Win32::System::{
    Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
    SystemInformation::GetWindowsDirectoryW,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Files,
    Tasks,
}

fn local(p: &Path) -> bool {
    p.is_absolute()
        && matches!(p.components().next(),Some(Component::Prefix(v)) if matches!(v.kind(),Prefix::Disk(_)))
        && !p.components().any(|x| matches!(x, Component::ParentDir))
        && p.to_str().is_some_and(|s| !s[2..].chars().any(|c| c.is_control() || "<>\"|:*?".contains(c)))
}
fn share(p: &Path) -> bool {
    let Some(Component::Prefix(prefix)) = p.components().next() else { return false };
    let Prefix::UNC(host, folder) = prefix.kind() else { return false };
    [host, folder].iter().all(|part| !part.is_empty() && *part != "." && *part != "..")
        && !p.components().any(|c| matches!(c, Component::ParentDir))
        && p.to_str().is_some_and(|s| s.starts_with(r"\\") && !s.chars().any(|c| c.is_control() || "<>\"|:*?/".contains(c)))
}

pub fn installed(kind: Kind) -> Option<PathBuf> {
    let roots: &[HKEY] = match kind {
        Kind::Files => &[HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE],
        Kind::Tasks => &[HKEY_LOCAL_MACHINE],
    };
    roots.iter().find_map(|&root| registered(kind, root))
}
fn registered(kind: Kind, root: HKEY) -> Option<PathBuf> {
    let (key, name, exe) = match kind {
        Kind::Files => ("{3593FF9D-559F-4CAF-98F5-21A310C846D4}_is1", "Arke", "arke.exe"),
        Kind::Tasks => ("Argus", "Argus", "argus.exe"),
    };
    let base = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{key}");
    let read = |n| util::reg_text(root, &base, n);
    if read("DisplayName")?.split_whitespace().next()? != name {
        return None;
    }
    let location = read("InstallLocation")?;
    let dir = Path::new(location.trim_matches('"'));
    if !local(dir) || dir.parent().is_none() {
        return None;
    }
    let p = dir.join(exe);
    (p.is_file() && !p.is_symlink()).then_some(p)
}
fn system(kind: Kind) -> Option<PathBuf> {
    let mut buf = [0u16; 260];
    let n = unsafe { GetWindowsDirectoryW(Some(&mut buf)) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    let root = PathBuf::from(String::from_utf16(&buf[..n]).ok()?);
    Some(root.join(if kind == Kind::Files { "explorer.exe" } else { r"System32\taskmgr.exe" }))
}
fn plan(exe: &Path, kind: Kind, third_party: bool, dir: Option<&Path>, performance: bool) -> Option<Command> {
    let mut c = Command::new(exe);
    c.current_dir(exe.parent()?);
    match (kind, dir) {
        (Kind::Files, Some(p)) if local(p) => {
            let canonical_parts: PathBuf = p.components().collect();
            c.arg(canonical_parts);
        }
        (Kind::Files, Some(p)) if !third_party && share(p) => {
            c.arg(p);
        }
        (Kind::Files, None) => {
            // Arke 0.15 uses its own startup preference when launched without a path.
            if !third_party {
                c.arg("shell:MyComputerFolder");
            }
        }
        (Kind::Tasks, None) => {
            if third_party && performance {
                c.args(["--page", "performance"]);
            }
        }
        _ => return None,
    }
    Some(c)
}
fn preferred(kind: Kind, live: Option<(bool, bool)>, stored: impl FnOnce() -> (bool, bool)) -> bool {
    let (files, tasks) = live.unwrap_or_else(stored);
    match kind {
        Kind::Files => files,
        Kind::Tasks => tasks,
    }
}
pub fn dispatch(kind: Kind, dir: Option<&Path>, performance: bool) -> bool {
    let prefer = preferred(kind, crate::win::providers(), || Config::load(&util::data_dir().join("config.toml")).map(|cfg| (cfg.managers.use_arke, cfg.managers.use_argus)).unwrap_or_default());
    launch(kind, dir, performance, prefer)
}
fn fallback(prefer: bool, mut run: impl FnMut(bool) -> bool) -> bool {
    (prefer && run(true)) || run(false)
}
pub fn launch(kind: Kind, dir: Option<&Path>, performance: bool, prefer: bool) -> bool {
    if std::env::var_os("AETHER_TEST").is_some() {
        return false;
    }
    let prefer = match dir {
        Some(p) if share(p) => false,
        Some(p) if !local(p) || !p.is_dir() => return false,
        _ => prefer,
    };
    fallback(prefer, |ext| {
        let path = if ext { installed(kind) } else { system(kind) };
        path.and_then(|p| plan(&p, kind, ext, dir, performance)).is_some_and(|mut c| c.spawn().is_ok())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_preference_precedes_deferred_save() {
        for files in [false, true] {
            for tasks in [false, true] {
                for (kind, value) in [(Kind::Files, files), (Kind::Tasks, tasks)] {
                    assert_eq!(preferred(kind, Some((files, tasks)), || unreachable!()), value);
                    assert_eq!(preferred(kind, None, || (files, tasks)), value);
                }
            }
        }
    }
    #[test]
    fn unc_goes_only_to_windows() {
        let exe = Path::new(r"C:\Windows\explorer.exe");
        for s in [r"\\host\shared", r"\\host\资料\foo & bar"] {
            let c = plan(exe, Kind::Files, false, Some(Path::new(s)), false).unwrap();
            assert_eq!(c.get_args().collect::<Vec<_>>(), [s]);
            assert!(plan(exe, Kind::Files, true, Some(Path::new(s)), false).is_none());
        }
        for s in [r"\\host", r"\\host\share\..\foo", r"\\?\C:\foo", r"\\.\pipe\abc", r"\\host\..", r"\\host\share:stream", r"//host/share"] {
            assert!(plan(exe, Kind::Files, false, Some(Path::new(s)), false).is_none());
        }
    }
    #[test]
    fn fallback_reports_when_both_launches_fail() {
        for (prefer, first, second, want, calls) in
            [(true, true, false, true, vec![true]), (true, false, true, true, vec![true, false]), (true, false, false, false, vec![true, false]), (false, true, false, false, vec![false])]
        {
            let mut seen = vec![];
            assert_eq!(
                fallback(prefer, |ext| {
                    seen.push(ext);
                    if ext {
                        first
                    } else {
                        second
                    }
                }),
                want
            );
            assert_eq!(seen, calls);
        }
    }
    #[test]
    fn opens_only_local_folders_as_single_arguments() {
        let exe = Path::new(r"C:\Tools\arke.exe");
        for s in [r"\\server\share", r"C:relative", r"C:\a\..\b", r"--activate", "https://example.invalid", r"C:\a:b"] {
            assert!(plan(exe, Kind::Files, true, Some(Path::new(s)), false).is_none());
        }
        for (s, expected) in [(r"D:\.", r"D:\"), (r"D:\工作 & 资料\.", r"D:\工作 & 资料")] {
            let cmd = plan(exe, Kind::Files, true, Some(Path::new(s)), false).unwrap();
            assert_eq!(cmd.get_args().collect::<Vec<_>>(), [expected]);
        }
    }
    #[test]
    fn launch_arguments_are_provider_specific() {
        for (kind, ext, perf, args) in [
            (Kind::Files, true, false, vec![]),
            (Kind::Files, false, false, vec!["shell:MyComputerFolder"]),
            (Kind::Tasks, true, false, vec![]),
            (Kind::Tasks, true, true, vec!["--page", "performance"]),
            (Kind::Tasks, false, true, vec![]),
        ] {
            let cmd = plan(Path::new(r"C:\Tools\app.exe"), kind, ext, None, perf).unwrap();
            assert_eq!(cmd.get_args().collect::<Vec<_>>(), args);
        }
    }
    #[test]
    #[ignore = "read-only inspection of installed launch targets"]
    fn providers() {
        for kind in [Kind::Files, Kind::Tasks] {
            let p = installed(kind);
            eprintln!("{kind:?} official={} fallback={}", p.is_some(), system(kind).is_some_and(|p| p.is_file()));
            assert!(system(kind).unwrap().is_file());
        }
    }
}
