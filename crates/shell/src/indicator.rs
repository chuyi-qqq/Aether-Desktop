// Aether Desktop contributors, 2026-12-29.
use crate::jobs::{Link, Msg};
use std::{
    sync::{
        mpsc::{sync_channel, SyncSender},
        Arc,
    },
    time::Duration,
};
use windows::core::{Interface, GUID};
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    Globalization::{GetLocaleInfoW, LOCALE_SLOCALIZEDDISPLAYNAME},
    System::Com::*,
    UI::{
        Input::{
            Ime::ImmGetDefaultIMEWnd,
            KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList, HKL},
        },
        TextServices::*,
        WindowsAndMessaging::*,
    },
};

fn label(lang: u16, mode: Option<bool>) -> &'static str {
    match lang & 0x3ff {
        4 => match mode {
            Some(true) => "中",
            Some(false) => "英",
            None if matches!(lang, 0x0404 | 0x0c04 | 0x1404) => "繁",
            None => "简",
        },
        9 => "EN",
        17 => "日",
        18 => "한",
        7 => "DE",
        12 => "FR",
        10 => "ES",
        25 => "RU",
        _ => "⌨",
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Target {
    front: isize,
    focus: isize,
    thread: u32,
    layout: usize,
}
impl Target {
    fn current() -> Option<Self> {
        unsafe {
            let front = GetForegroundWindow();
            let mut pid = 0;
            let tid = GetWindowThreadProcessId(front, Some(&mut pid));
            if tid == 0 || pid == std::process::id() {
                return None;
            }
            let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let focus = if GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndFocus.is_invalid() { info.hwndFocus } else { front };
            let thread = GetWindowThreadProcessId(focus, Some(&mut pid));
            if thread == 0 || pid == std::process::id() {
                return None;
            }
            let layout = GetKeyboardLayout(thread).0 as usize;
            (layout != 0 && GetForegroundWindow() == front).then_some(Self { front: front.0 as _, focus: focus.0 as _, thread, layout })
        }
    }
    fn lang(self) -> u16 {
        self.layout as u16
    }
    fn ime(self) -> Option<Ime> {
        if self.lang() & 0x3ff != 4 {
            return None;
        }
        let hwnd = unsafe { ImmGetDefaultIMEWnd(windows::Win32::Foundation::HWND(self.focus as _)) };
        (!hwnd.is_invalid()).then_some(Ime(hwnd))
    }
}
struct Ime(windows::Win32::Foundation::HWND);
#[derive(Clone, Copy)]
struct Mode {
    open: bool,
    flags: usize,
}
impl Mode {
    fn chinese(self) -> bool {
        self.open && self.flags & 1 != 0
    }
    fn flipped(self) -> usize {
        if self.chinese() {
            self.flags & !1
        } else {
            self.flags | 1
        }
    }
}
impl Ime {
    // IMC_GET/SETCONVERSIONMODE and IMC_GET/SETOPENSTATUS, never composition text.
    fn control(&self, cmd: usize, data: usize) -> Option<usize> {
        let mut value = 0;
        let ok = unsafe { SendMessageTimeoutW(self.0, WM_IME_CONTROL, WPARAM(cmd), LPARAM(data as _), SMTO_ABORTIFHUNG | SMTO_BLOCK | SMTO_ERRORONEXIT, 25, Some(&mut value)) };
        (ok.0 != 0 && value != usize::MAX).then_some(value)
    }
    fn mode(&self) -> Option<Mode> {
        let open = match self.control(5, 0)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let flags = self.control(1, 0)?;
        (flags <= 0xffff).then_some(Mode { open, flags })
    }
    fn toggle(&self, valid: impl Fn() -> bool) -> Option<()> {
        let mode = self.mode()?;
        if !valid() {
            return None;
        }
        if !mode.open {
            self.control(6, 1)?;
            if !valid() {
                return None;
            }
        }
        self.control(2, mode.flipped())?;
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(40));
            if !valid() {
                return None;
            }
            if self.mode().is_some_and(|m| m.chinese() != mode.chinese()) {
                return Some(());
            }
        }
        None
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileId {
    Tip(u16, GUID, GUID),
    Layout(u16, usize),
}
impl ProfileId {
    fn from_row(row: &TF_INPUTPROCESSORPROFILE) -> Option<Self> {
        match row.dwProfileType {
            TF_PROFILETYPE_INPUTPROCESSOR if row.catid == GUID_TFCAT_TIP_KEYBOARD => Some(Self::Tip(row.langid, row.clsid, row.guidProfile)),
            TF_PROFILETYPE_KEYBOARDLAYOUT if !row.hkl.0.is_null() && row.dwFlags & TF_IPP_FLAG_SUBSTITUTEDBYINPUTPROCESSOR == 0 => Some(Self::Layout(row.langid, row.hkl.0 as usize)),
            _ => None,
        }
    }
    #[cfg(test)]
    fn lang(self) -> u16 {
        match self {
            Self::Tip(lang, ..) | Self::Layout(lang, _) => lang,
        }
    }
    fn matches_layout(self, hkl: usize) -> bool {
        match self {
            Self::Tip(lang, ..) => lang == hkl as u16,
            Self::Layout(_, id) => id == hkl,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: ProfileId,
    pub name: String,
    pub short: String,
}

fn keyboard_name(lang: u16) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetLocaleInfoW(lang.into(), LOCALE_SLOCALIZEDDISPLAYNAME, Some(&mut buf)) };
    if n > 1 {
        String::from_utf16_lossy(&buf[..n as usize - 1])
    } else {
        format!("键盘 {lang:04X}")
    }
}
fn choice(id: ProfileId, name: String) -> Choice {
    let key = name.to_lowercase();
    let (name, short) = match id {
        ProfileId::Tip(_, _, p) if key.contains("微信") || key.contains("wetype") || key.contains("wechat") || p == GUID::from_u128(0x607fdf85_fcc8_4dbd_a365_41296f980c9c) => {
            ("微信输入法".into(), "微信".into())
        }
        ProfileId::Tip(_, _, p) if key.contains("微软拼音") || key.contains("microsoft pinyin") || p == GUID::from_u128(0xfa550b04_5ad7_411f_a5ac_ca038ec515d7) => {
            ("微软拼音".into(), "微软".into())
        }
        ProfileId::Layout(0x409, 0x04090409) => ("英语（美国） · 美式键盘".into(), "美式".into()),
        _ => {
            let short = name.chars().filter(|c| c.is_alphanumeric()).take(2).collect();
            (name, short)
        }
    };
    Choice { id, name, short }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub mode: &'static str,
    pub active: Option<ProfileId>,
    pub choices: Arc<[Choice]>,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self { mode: "⌨", active: None, choices: Arc::default() }
    }
}
impl Snapshot {
    pub fn selected(&self) -> Option<&Choice> {
        self.choices.iter().find(|p| Some(p.id) == self.active)
    }
    pub fn demo() -> Self {
        let wx = choice(ProfileId::Tip(0x804, GUID::zeroed(), GUID::from_u128(1)), "微信输入法".into());
        let ms = choice(ProfileId::Tip(0x804, GUID::zeroed(), GUID::from_u128(2)), "微软拼音".into());
        let us = choice(ProfileId::Layout(0x409, 0x04090409), String::new());
        Self { mode: "中", active: Some(wx.id), choices: Arc::from([wx, ms, us]) }
    }
}

type Manager = ITfInputProcessorProfileMgr;
fn manager() -> windows::core::Result<Manager> {
    unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER) }
}
fn profiles(mgr: &Manager) -> windows::core::Result<Vec<Choice>> {
    let mut choices: Vec<Choice> = Vec::new();
    unsafe {
        let desc: ITfInputProcessorProfiles = mgr.cast()?;
        let list = mgr.EnumProfiles(0)?;
        let mut slot = [TF_INPUTPROCESSORPROFILE::default()];
        let mut n = 0;
        while list.Next(&mut slot, &mut n).is_ok() && n == 1 {
            let row = slot[0];
            let Some(id) = ProfileId::from_row(&row) else { continue };
            if row.dwFlags & TF_IPP_FLAG_ENABLED == 0 || choices.iter().any(|c| c.id == id) {
                continue;
            }
            let name = match id {
                ProfileId::Tip(lang, clsid, guid) => {
                    desc.GetLanguageProfileDescription(&clsid, lang, &guid).ok().map(|v| v.to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| keyboard_name(lang))
                }
                ProfileId::Layout(lang, _) => keyboard_name(lang),
            };
            choices.push(choice(id, name));
        }
    }
    Ok(choices)
}
fn active(mgr: &Manager) -> Option<ProfileId> {
    let mut row = TF_INPUTPROCESSORPROFILE::default();
    unsafe { mgr.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut row).ok()? };
    ProfileId::from_row(&row)
}

// TSF may still report a TIP from the previous language after a layout change.
// A loaded HKL identifies a plain keyboard, never one of several same-language TIPs.
fn resolve_profile(layout: usize, reported: Option<ProfileId>, choices: &[Choice]) -> Option<ProfileId> {
    reported.filter(|id| id.matches_layout(layout)).or_else(|| choices.iter().map(|item| item.id).find(|id| matches!(id, ProfileId::Layout(_, hkl) if *hkl == layout)))
}

// Only choose profiles Windows already enabled. Never set a new default or install a language.
fn activate(mgr: &Manager, id: ProfileId, scope: u32) -> windows::core::Result<()> {
    unsafe {
        match id {
            ProfileId::Tip(lang, clsid, guid) => mgr.ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR, lang, &clsid, &guid, HKL::default(), scope),
            ProfileId::Layout(lang, hkl) => mgr.ActivateProfile(TF_PROFILETYPE_KEYBOARDLAYOUT, lang, &GUID::zeroed(), &GUID::zeroed(), HKL(hkl as _), scope),
        }
    }
}

fn pump() {
    let mut msg = MSG::default();
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
}

fn select(mgr: &Manager, id: ProfileId, scope: u32, valid: impl Fn() -> Option<Target>) -> Option<()> {
    let choices = profiles(mgr).ok()?;
    if !choices.iter().any(|p| p.id == id) {
        return None;
    }
    let current = valid()?;
    if !id.matches_layout(current.layout) {
        // Ask the original window for the loaded Windows keyboard before selecting a TIP in that language.
        let layout = match id {
            ProfileId::Layout(_, hkl) => hkl,
            ProfileId::Tip(lang, ..) => {
                let mut all = [HKL::default(); 128];
                let n = unsafe { GetKeyboardLayoutList(Some(&mut all)) };
                all[..n.max(0) as usize].iter().map(|h| h.0 as usize).find(|h| *h as u16 == lang)?
            }
        };
        valid()?;
        unsafe {
            PostMessageW(Some(HWND(current.focus as _)), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(layout as _)).ok()?;
        }
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(20));
            pump();
            if id.matches_layout(valid()?.layout) {
                break;
            }
        }
    }
    if !id.matches_layout(valid()?.layout) {
        return None;
    }
    activate(mgr, id, scope | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE).ok()?;
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(30));
        pump();
        if resolve_profile(valid()?.layout, active(mgr), &choices) == Some(id) {
            return Some(());
        }
    }
    None
}

#[derive(Clone, Copy)]
pub enum Action {
    Select(ProfileId),
    Toggle,
    Next,
}
pub enum Request {
    Read,
    Refresh,
    Apply(isize, Action),
}

fn apply(mgr: Option<&Manager>, front: isize, action: Action) -> Option<()> {
    // The input menu temporarily held focus. Never act on a different application.
    for _ in 0..12 {
        if let Some(target) = Target::current() {
            if target.front != front {
                return None;
            }
            if !smooth_platform::keys::busy() {
                return match action {
                    Action::Select(id) => select(mgr?, id, TF_IPPMF_FORSESSION, || {
                        Target::current().filter(|t| t.front == target.front && t.thread == target.thread && t.focus == target.focus && !smooth_platform::keys::busy())
                    }),
                    Action::Toggle => target.ime()?.toggle(|| Target::current() == Some(target) && !smooth_platform::keys::busy()),
                    Action::Next => smooth_platform::keys::next_input().then_some(()),
                };
            }
        }
        std::thread::sleep(Duration::from_millis(20));
        pump();
    }
    None
}

fn observe(mgr: Option<&Manager>, last: &Snapshot, refresh: bool) -> Snapshot {
    let mut next = last.clone();
    let target = Target::current();
    let reported = mgr.and_then(active);
    let changed = reported != last.active && reported.is_some_and(|id| target.is_some_and(|t| id.matches_layout(t.layout)) && !last.choices.iter().any(|item| item.id == id));
    if refresh || changed {
        if let Some(choices) = mgr.and_then(|m| profiles(m).ok()) {
            next.choices = choices.into();
        }
    }
    if let Some(target) = target {
        let mode = target.ime().and_then(|ime| ime.mode()).map(Mode::chinese);
        if Target::current() == Some(target) {
            next.active = resolve_profile(target.layout, reported, &next.choices);
            next.mode = label(target.lang(), mode);
        }
    }
    next
}

pub fn start(link: Link) -> SyncSender<Request> {
    let (tx, rx) = sync_channel(3);
    std::thread::spawn(move || {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() };
        let mut mgr = None;
        let mut last = Snapshot::default();
        let mut first = true;
        while let Ok(request) = rx.recv() {
            let refresh = first || matches!(request, Request::Refresh);
            first = false;
            if refresh && com && mgr.is_none() {
                mgr = manager().ok()
            }
            pump();
            if let Request::Apply(front, action) = request {
                if apply(mgr.as_ref(), front, action).is_none() {
                    link.send(Msg::InputFailed(match action {
                        Action::Toggle => "无法确认中英切换，请使用输入法自身的切换键。",
                        Action::Next => "未能轮换输入法，请松开组合键后重试。",
                        Action::Select(_) => "未能确认选中的输入法，请按 Win + 空格切换。",
                    }))
                }
            }
            let next = observe(mgr.as_ref(), &last, refresh);
            if next != last {
                last = next.clone();
                link.send(Msg::Indicator(next));
            }
        }
        drop(mgr);
        if com {
            unsafe { CoUninitialize() }
        }
    });
    tx
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "isolated hidden Edit, never sends input to the foreground application"]
    fn hidden_edit_roundtrip() {
        use windows::core::w;
        use windows::Win32::UI::Input::Ime::*;
        assert!(std::env::var_os("AETHER_TEST").is_some());
        unsafe {
            let window = CreateWindowExW(WS_EX_NOACTIVATE, w!("EDIT"), None, WS_POPUP, 0, 0, 32, 32, None, None, None, None).unwrap();
            let context = ImmCreateContext();
            assert!(!context.0.is_null());
            let prev = ImmAssociateContext(window, context);
            let ime = Ime(ImmGetDefaultIMEWnd(window));
            let valid = || GetForegroundWindow() != window && !ime.0.is_invalid() && GetWindowThreadProcessId(ime.0, None) == windows::Win32::System::Threading::GetCurrentThreadId();
            let read = || ime.mode().map(Mode::chinese);
            let start = read();
            let first = ime.toggle(valid);
            let after = read();
            let second = ime.toggle(valid);
            let restored = read();
            ImmAssociateContext(window, prev);
            let _ = ImmDestroyContext(context);
            let _ = DestroyWindow(window);
            eprintln!("hidden IME readback: {start:?} -> {after:?} -> {restored:?}");
            assert!(first.is_some() && second.is_some() && start != after && start == restored);
        }
    }
    #[test]
    #[ignore = "switch already enabled TSF profiles within this test process only"]
    fn installed_profiles() -> windows::core::Result<()> {
        assert!(std::env::var_os("AETHER_TEST").is_some());
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let window = CreateWindowExW(WS_EX_NOACTIVATE, windows::core::w!("EDIT"), None, WS_POPUP, 0, 0, 32, 32, None, None, None, None)?;
            let thread = windows::Win32::System::Threading::GetCurrentThreadId();
            let front = window.0 as isize;
            let target = move || {
                let hwnd = HWND(front as _);
                (GetForegroundWindow() != hwnd && GetWindowThreadProcessId(hwnd, None) == thread).then(|| Target { front, focus: front, thread, layout: GetKeyboardLayout(thread).0 as usize })
            };
            let mgr = manager()?;
            let choices = profiles(&mgr)?;
            let named: Vec<_> = choices.iter().filter(|p| matches!(p.name.as_str(), "微信输入法" | "微软拼音")).collect();
            let us = choices.iter().find(|p| matches!(p.id, ProfileId::Layout(0x409, 0x04090409)));
            assert!(!named.is_empty(), "no enabled WeType or Microsoft Pinyin profile was identified");
            // The Dock's COM worker and the target edit control live on different threads.
            let (tx, rx) = sync_channel::<(ProfileId, SyncSender<Option<()>>)>(1);
            let worker = std::thread::spawn(move || {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
                let m = manager().unwrap();
                while let Ok((id, done)) = rx.recv() {
                    pump();
                    let ok = select(&m, id, TF_IPPMF_FORPROCESS, target);
                    done.send(ok).unwrap();
                }
                drop(m);
                CoUninitialize();
            });
            for profile in named.iter().copied().chain(us).chain(named.first().copied()) {
                let (done, result) = sync_channel(1);
                tx.send((profile.id, done)).unwrap();
                let start = std::time::Instant::now();
                let result = loop {
                    assert!(start.elapsed() < Duration::from_secs(4), "input worker timed out");
                    pump();
                    match result.recv_timeout(Duration::from_millis(5)) {
                        Ok(ok) => break ok,
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(_) => panic!("profile worker exited"),
                    }
                };
                pump();
                let current = target().unwrap();
                let actual = resolve_profile(current.layout, active(&mgr), &choices);
                eprintln!("requested={} lang={:x} readback_layout={:x} exact_id={} worker_ok={}", profile.name, profile.id.lang(), current.layout, actual == Some(profile.id), result.is_some());
                assert_eq!(actual, Some(profile.id));
                assert_eq!(current.lang(), profile.id.lang());
                assert!(result.is_some());
                if current.lang() == 0x804 {
                    hidden_edit_roundtrip();
                }
            }
            drop(tx);
            worker.join().unwrap();
            drop(mgr);
            DestroyWindow(window)?;
            CoUninitialize();
        }
        Ok(())
    }

    #[test]
    fn stale_tip_cannot_mask_an_exact_keyboard_layout() {
        let snapshot = Snapshot::demo();
        let us = snapshot.choices[2].id;
        assert_eq!(resolve_profile(0x04090409, snapshot.active, &snapshot.choices), Some(us));
        assert_eq!(resolve_profile(0x08040804, Some(us), &snapshot.choices), None);
        assert_eq!(resolve_profile(0x08040804, None, &snapshot.choices), None);
    }

    #[test]
    fn same_language_profiles_are_distinct() {
        let mut snapshot = Snapshot::demo();
        let wechat = snapshot.choices[0].id;
        let pinyin = snapshot.choices[1].id;
        assert!(wechat.matches_layout(0x08040804) && pinyin.matches_layout(0x08040804));
        assert_ne!(wechat, pinyin);
        assert_eq!(snapshot.selected().unwrap().short, "微信");
        snapshot.active = Some(pinyin);
        assert_eq!(snapshot.selected().unwrap().short, "微软");
        snapshot.active = None;
        assert!(snapshot.selected().is_none());
        assert!(!snapshot.choices[2].id.matches_layout(0x08040804));
    }

    #[test]
    fn excludes_non_keyboard_services_and_substituted_layouts() {
        let mut row = TF_INPUTPROCESSORPROFILE { dwProfileType: TF_PROFILETYPE_INPUTPROCESSOR, langid: 0x804, ..Default::default() };
        assert!(ProfileId::from_row(&row).is_none());
        row.catid = GUID_TFCAT_TIP_KEYBOARD;
        assert!(matches!(ProfileId::from_row(&row), Some(ProfileId::Tip(..))));
        row.dwProfileType = TF_PROFILETYPE_KEYBOARDLAYOUT;
        row.hkl = HKL(0x08040804usize as _);
        row.dwFlags = TF_IPP_FLAG_SUBSTITUTEDBYINPUTPROCESSOR;
        assert!(ProfileId::from_row(&row).is_none());
    }
    #[test]
    fn preserves_width_and_punctuation() {
        for flags in [0, 1, 0x400, 0x401, 0x409] {
            let m = Mode { open: true, flags };
            assert_eq!(m.flipped() ^ flags, 1);
            assert_eq!(m.chinese(), flags & 1 == 1);
            let closed = Mode { open: false, flags };
            assert!(!closed.chinese());
            assert_eq!(closed.flipped(), flags | 1);
        }
    }
    #[test]
    fn labels() {
        assert_eq!(label(0x804, Some(true)), "中");
        assert_eq!(label(0x804, Some(false)), "英");
        assert_eq!(label(0x804, None), "简");
        assert_eq!(label(0x409, None), "EN");
    }
    #[test]
    #[ignore = "reads only the foreground keyboard state"]
    fn probe_indicator() {
        assert!(std::env::var_os("AETHER_TEST").is_some());
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() };
        let mgr = manager().unwrap();
        let state = observe(Some(&mgr), &Snapshot::default(), true);
        eprintln!("keyboard count={} mode={} recognized={}", state.choices.len(), state.mode, state.selected().is_some());
        assert!(!state.choices.is_empty() && state.mode != "⌨");
        drop(mgr);
        unsafe { CoUninitialize() };
    }
}
