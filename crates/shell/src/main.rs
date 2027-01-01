// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acts;
mod aether;
mod app;
mod association;
mod catalog;
mod clips;
mod completion;
mod device;
mod dockstats;
mod drop;
mod gaming;
mod guard;
mod icons;
mod indicator;
mod input;
mod install;
mod jobs;
mod layout;
mod lyrics;
mod manager;
mod overlay;
mod pick;
mod quota;
mod render;
mod search;
mod state;
mod surface;
mod take;
mod ui;
mod uia;
mod views;
mod win;

use smooth_platform::{taskbar, util};
use std::time::{Duration, Instant};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;

const HELP: &str = "Aether [option]
  (nothing)     start, or open the settings of the running copy
  --try         start beside the Windows taskbar: nothing is hidden, no keys are taken
  --system-settings  open Windows Settings
  --files [dir] open the file manager
  --tasks       open the task manager
  --performance  open the performance view when supported
  --folder-status show current folder and Task Manager associations
  --restore-folders restore folder associations owned by this copy
  --quit        end the running copy
  --restore     bring the Windows taskbar back
  --install     copy to your programs, with a shortcut
  --uninstall   remove that copy
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if matches!(first, "--render" | "--folder-status" | "--help" | "-h" | "/?" | "--version") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let end = |r: windows::core::Result<()>| {
        if let Err(e) = r {
            if !gaming::busy_at_launch() && std::env::var_os("AETHER_TEST").is_none() {
                install::failed(&e);
            }
            std::process::exit(1);
        }
    };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    smooth_core::i18n::set_language(smooth_core::i18n::detect(&util::ui_language()));
    match first {
        "" | "--try" | "--startup" | "--via-desktop" => run(first == "--try", first == "--startup", first == "--via-desktop" || arg(1) == "--via-desktop"),
        "--system-settings" => {
            if !util::open("ms-settings:") {
                std::process::exit(1);
            }
        }
        "--file-options" => device::show_files(arg(1), arg(2)),
        "--device-options" => device::show(arg(1), arg(2)),
        "--files" | "--folder" | "--tasks" | "--performance" => {
            let kind = if matches!(first, "--tasks" | "--performance") { manager::Kind::Tasks } else { manager::Kind::Files };
            let path = (kind == manager::Kind::Files && !arg(1).is_empty()).then(|| std::path::Path::new(arg(1)));
            let ok = manager::dispatch(kind, path, first == "--performance");
            if !ok {
                std::process::exit(1)
            }
        }
        "--folder-status" => {
            let state = association::read();
            println!("{}\n{}\n{}", state.arke_status, state.detail, state.task);
            std::process::exit(state.exit_code());
        }
        "--restore-folders" => {
            if !association::restore() {
                std::process::exit(1);
            }
        }
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),
        "--restore" => taskbar::restore(),
        "--quit" => {
            // Come back only when it is gone, so that whatever follows can start a new one.
            if let Some(pid) = win::call(win::Call::Quit) {
                guard::ended(pid, Duration::from_secs(10));
            }
        }
        "--install" => end(install::install()),
        "--uninstall" => end(install::uninstall()),
        "--version" => println!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION")),
        "--help" | "-h" | "/?" => println!("{HELP}"),
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

fn run(trial: bool, startup: bool, via_desktop: bool) {
    if !trial && gaming::busy_at_launch() {
        return;
    }
    if win::another_copy() {
        return;
    }
    if startup && (win::smooth_running() || win::there()) {
        return;
    }
    if !trial && win::smooth_running() {
        unsafe {
            use windows::{core::w, Win32::UI::WindowsAndMessaging::*};
            MessageBoxW(None, w!("Smooth 正在运行。请先从 Smooth 设置中退出，避免两套任务栏同时接管桌面。"), w!("Aether Desktop"), MB_OK | MB_ICONINFORMATION);
        }
        return;
    }
    if guard::needs_desktop(trial, via_desktop, |k| std::env::var_os(k).is_some(), guard::from_desktop) {
        // Running copies answer directly. Otherwise only the desktop copy
        // may take the mutex, replace the taskbar or start the watcher.
        if !startup && win::there() && win::call(win::Call::Show).is_some() {
            return;
        }
        if let Err(error) = guard::launch_from_desktop(startup) {
            if !startup {
                install::failed(&error);
            }
            std::process::exit(1);
        }
        return;
    }
    let since = Instant::now();
    while !guard::alone() {
        if startup {
            return;
        }
        // The other copy may be about to end. Then this one takes its place.
        match win::call(win::Call::Show) {
            Some(pid) if !guard::ended(pid, Duration::from_millis(1500)) => return,
            _ if since.elapsed() > Duration::from_secs(5) => return,
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    let var = |k: &str| std::env::var(k).ok();
    let screens = var("AETHER_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    let how = app::Run { trial, startup, hands_off: var("AETHER_TEST").is_some(), screens };
    if !trial {
        // A copy that did not end properly may have left the taskbar hidden.
        taskbar::give_back(PATIENCE);
        guard::start();
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
    }));
    match std::panic::catch_unwind(|| app::start(how)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            taskbar::give_back(PATIENCE);
            if !startup && !gaming::busy_at_launch() && std::env::var_os("AETHER_TEST").is_none() {
                install::failed(&e);
            }
            std::process::exit(1);
        }
        Err(_) => {
            taskbar::give_back(PATIENCE);
            std::process::exit(guard::PANIC as i32);
        }
    }
}
