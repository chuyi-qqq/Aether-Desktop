// Aether Desktop contributors, 2026-12-31.
use crate::jobs::{Link, Msg};
use std::{
    sync::{
        mpsc::{sync_channel, SyncSender, TrySendError},
        Arc, Mutex,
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
            Ime::{ImmGetDefaultIMEWnd, ImmGetDescriptionW, ImmIsIME},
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
            let tid = GetWindowThreadProcessId(front, None);
            if tid == 0 {
                return None;
            }
            let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let focus = if GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndFocus.is_invalid() { info.hwndFocus } else { front };
            let thread = GetWindowThreadProcessId(focus, None);
            if thread == 0 {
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
        for ms in [0, 8, 16, 32, 64] {
            if ms != 0 {
                std::thread::sleep(Duration::from_millis(ms));
            }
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
    substitute: Option<usize>,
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
        ProfileId::Tip(_, _, p) if matches!(key.as_str(), "微信输入法" | "wetype" | "wechat input") || p == GUID::from_u128(0x607fdf85_fcc8_4dbd_a365_41296f980c9c) => {
            ("微信输入法".into(), "微信".into())
        }
        ProfileId::Tip(_, _, p) if matches!(key.as_str(), "微软拼音" | "microsoft pinyin") || p == GUID::from_u128(0xfa550b04_5ad7_411f_a5ac_ca038ec515d7) => ("微软拼音".into(), "微软".into()),
        ProfileId::Layout(0x409, 0x04090409) => ("英语（美国） · 美式键盘".into(), "美式".into()),
        _ => {
            let short = name.chars().filter(|c| c.is_alphanumeric()).take(2).collect();
            (name, short)
        }
    };
    Choice { id, name, short, substitute: None }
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
fn loaded_layouts() -> Vec<usize> {
    unsafe {
        let count = GetKeyboardLayoutList(None);
        let mut layouts = vec![HKL::default(); count.max(0) as usize];
        let n = GetKeyboardLayoutList(Some(&mut layouts));
        layouts.into_iter().take(n.max(0) as usize).map(|h| h.0 as usize).filter(|h| *h != 0).collect()
    }
}

fn ime_description(layout: usize) -> Option<String> {
    let mut text = [0u16; 256];
    let n = unsafe { ImmGetDescriptionW(HKL(layout as _), Some(&mut text)) } as usize;
    (n > 0 && n <= text.len()).then(|| String::from_utf16_lossy(&text[..n]))
}
fn layout_choice(lang: u16, layout: usize) -> Choice {
    let id = ProfileId::Layout(lang, layout);
    if let Some(name) = ime_description(layout) {
        return choice(id, name);
    }
    // Standard HKLs repeat the language ID. Legacy IMEs use a full E0xx KLID.
    let klid = if (layout >> 16) as u16 == lang { u32::from(lang) } else { layout as u32 };
    let path = format!(r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts\{klid:08X}");
    let text = smooth_platform::util::reg_text(windows::Win32::System::Registry::HKEY_LOCAL_MACHINE, &path, "Layout Text");
    let name = keyboard_name(lang);
    let full = match text.filter(|s| !s.is_empty() && !s.starts_with('@') && s != &name) {
        Some(s) => format!("{name} · {s}"),
        None => name,
    };
    choice(id, full)
}

fn add_layout(choices: &mut Vec<Choice>, layout: usize, legacy: bool) {
    let lang = layout as u16;
    if layout == 0
        || choices.iter().any(|p| match p.id {
            ProfileId::Layout(_, hkl) => hkl == layout,
            ProfileId::Tip(l, ..) => p.substitute == Some(layout) || (!legacy && l == lang && layout as u32 == u32::from(lang) * 0x10001),
        })
    {
        return;
    }
    choices.push(layout_choice(lang, layout));
}

fn distinguish(choices: &mut [Choice]) {
    for i in 0..choices.len() {
        let (head, tail) = choices.split_at_mut(i);
        let c = &mut tail[0];
        let original = c.name.clone();
        let short = c.short.clone();
        let mut n = 1;
        while head.iter().any(|p| p.name == c.name || p.short == c.short) {
            n += 1;
            if head.iter().any(|p| p.name == c.name) {
                c.name = format!("{original} ({n})");
            }
            c.short = format!("{}{n}", short.chars().next().unwrap_or('⌨'));
        }
    }
}

fn profiles(mgr: Option<&Manager>) -> Vec<Choice> {
    let mut choices: Vec<Choice> = Vec::new();
    let mut excluded = Vec::new();
    unsafe {
        if let Some((mgr, list)) = mgr.and_then(|m| m.EnumProfiles(0).ok().map(|list| (m, list))) {
            let desc = mgr.cast::<ITfInputProcessorProfiles>().ok();
            let mut slot = [TF_INPUTPROCESSORPROFILE::default()];
            let mut n = 0;
            while list.Next(&mut slot, &mut n).is_ok() && n == 1 {
                let row = slot[0];
                if row.dwProfileType == TF_PROFILETYPE_KEYBOARDLAYOUT && row.dwFlags & (TF_IPP_FLAG_ENABLED | TF_IPP_FLAG_SUBSTITUTEDBYINPUTPROCESSOR) != TF_IPP_FLAG_ENABLED {
                    excluded.push(row.hkl.0 as usize);
                    continue;
                }
                let Some(id) = ProfileId::from_row(&row) else { continue };
                if row.dwFlags & TF_IPP_FLAG_ENABLED == 0 || choices.iter().any(|c| c.id == id) {
                    continue;
                }
                let item = match id {
                    ProfileId::Tip(lang, clsid, guid) => {
                        let substitute = (!row.hklSubstitute.0.is_null()).then_some(row.hklSubstitute.0 as usize);
                        let name = desc
                            .as_ref()
                            .and_then(|d| d.GetLanguageProfileDescription(&clsid, lang, &guid).ok())
                            .map(|s| s.to_string())
                            .filter(|s| !s.trim().is_empty())
                            .or_else(|| substitute.and_then(ime_description))
                            .unwrap_or_else(|| keyboard_name(lang));
                        let mut c = choice(id, name);
                        c.substitute = substitute;
                        c
                    }
                    ProfileId::Layout(lang, hkl) => layout_choice(lang, hkl),
                };
                choices.push(item);
            }
        }
        // Some legacy IMM input methods expose an HKL but no TSF profile.
        for layout in loaded_layouts() {
            if !excluded.contains(&layout) {
                add_layout(&mut choices, layout, ImmIsIME(HKL(layout as _)).as_bool());
            }
        }
    }
    distinguish(&mut choices);
    choices
}
fn active(mgr: &Manager) -> Option<ProfileId> {
    let mut row = TF_INPUTPROCESSORPROFILE::default();
    unsafe { mgr.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut row).ok()? };
    ProfileId::from_row(&row)
}

// TSF may still report a TIP from the previous language after a layout change.
// A loaded HKL identifies a plain keyboard, never one of several same-language TIPs.
fn resolve_profile(layout: usize, reported: Option<ProfileId>, choices: &[Choice]) -> Option<ProfileId> {
    let exact = choices.iter().find(|p| matches!(p.id,ProfileId::Layout(_,hkl) if hkl==layout)).map(|p| p.id);
    // A legacy IME has its own HKL even when several IMEs share the same LANGID.
    let mut substitutes = choices.iter().filter(|p| p.substitute == Some(layout));
    let unique = substitutes.next().filter(|_| substitutes.next().is_none()).map(|p| p.id);
    if (layout >> 28) & 15 == 14 && (exact.is_some() || unique.is_some()) {
        return exact.or(unique);
    }
    reported.filter(|id| id.matches_layout(layout) && choices.iter().any(|item| item.id == *id)).or(exact).or(unique)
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

fn select(mgr: Option<&Manager>, id: ProfileId, scope: u32, valid: impl Fn() -> Option<Target>) -> Option<()> {
    let choices = profiles(mgr);
    let requested = choices.iter().find(|p| p.id == id)?;
    let current = valid()?;
    if !id.matches_layout(current.layout) {
        let layout = match id {
            ProfileId::Layout(_, hkl) => hkl,
            ProfileId::Tip(lang, ..) => {
                let all = loaded_layouts();
                requested
                    .substitute
                    .filter(|h| all.contains(h))
                    .or_else(|| all.iter().copied().find(|h| *h as u32 == u32::from(lang) * 0x10001))
                    .or_else(|| all.into_iter().find(|h| *h as u16 == lang))?
            }
        };
        valid()?;
        unsafe {
            PostMessageW(Some(HWND(current.focus as _)), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(layout as _)).ok()?;
        }
        for ms in [4, 8, 12, 20, 30, 50, 75] {
            pump();
            if id.matches_layout(valid()?.layout) {
                break;
            }
            std::thread::sleep(Duration::from_millis(ms));
        }
    }
    if !id.matches_layout(valid()?.layout) {
        return None;
    }
    if let Some(mgr) = mgr {
        let result = activate(mgr, id, scope | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
        if matches!(id, ProfileId::Tip(..)) {
            result.ok()?;
        }
    } else if matches!(id, ProfileId::Tip(..)) {
        return None;
    }
    for ms in [0, 5, 10, 15, 25, 40, 80, 125] {
        if ms != 0 {
            std::thread::sleep(Duration::from_millis(ms));
        }
        pump();
        if resolve_profile(valid()?.layout, mgr.and_then(active), &choices) == Some(id) {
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
    for ms in [0, 4, 8, 12, 20, 30, 40, 50, 70] {
        if ms != 0 {
            std::thread::sleep(Duration::from_millis(ms));
            pump();
        }
        if let Some(target) = Target::current() {
            if target.front != front {
                if smooth_platform::wins::pid(HWND(target.front as _)) == std::process::id() {
                    continue;
                }
                return None;
            }
            if !smooth_platform::keys::busy() {
                return match action {
                    Action::Select(id) => select(mgr, id, TF_IPPMF_FORSESSION, || {
                        Target::current().filter(|t| t.front == target.front && t.thread == target.thread && t.focus == target.focus && !smooth_platform::keys::busy())
                    }),
                    Action::Toggle => target.ime()?.toggle(|| Target::current() == Some(target) && !smooth_platform::keys::busy()),
                    Action::Next => smooth_platform::keys::next_input().then_some(()),
                };
            }
        }
    }
    None
}

fn observe(mgr: Option<&Manager>, last: &Snapshot, refresh: bool) -> Snapshot {
    let mut next = last.clone();
    let target = Target::current();
    let reported = mgr.and_then(active);
    let changed = reported != last.active && reported.is_some_and(|id| target.is_some_and(|t| id.matches_layout(t.layout)) && !last.choices.iter().any(|item| item.id == id));
    if refresh || changed {
        next.choices = profiles(mgr).into();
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

// Receive profile changes on the existing UI message pump. Never call back into
// TSF from OnActivated while the system is still changing the input profile.
#[windows::core::implement(ITfInputProcessorProfileActivationSink)]
struct ActivationSink(Link);
impl ITfInputProcessorProfileActivationSink_Impl for ActivationSink_Impl {
    fn OnActivated(&self, kind: u32, _: u16, _: *const GUID, cat: *const GUID, _: *const GUID, _: HKL, flags: u32) -> windows::core::Result<()> {
        if flags & TF_IPSINK_FLAG_ACTIVE != 0 && (kind == TF_PROFILETYPE_KEYBOARDLAYOUT || unsafe { cat.as_ref() } == Some(&GUID_TFCAT_TIP_KEYBOARD)) {
            self.0.send(Msg::InputHint);
        }
        Ok(())
    }
}

struct Watch {
    thread: ITfThreadMgr,
    source: ITfSource,
    cookie: u32,
}
impl Watch {
    fn new(link: Link) -> windows::core::Result<Self> {
        unsafe {
            let thread: ITfThreadMgr = CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
            let source: ITfSource = thread.cast()?;
            let sink: ITfInputProcessorProfileActivationSink = ActivationSink(link).into();
            thread.Activate()?;
            match source.AdviseSink(&ITfInputProcessorProfileActivationSink::IID, &sink) {
                Ok(cookie) => Ok(Self { thread, source, cookie }),
                Err(e) => {
                    let _ = thread.Deactivate();
                    Err(e)
                }
            }
        }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = self.source.UnadviseSink(self.cookie);
            let _ = self.thread.Deactivate();
        }
    }
}

// A burst of reads consumes only one wake-up. It can't evict a user selection.
#[derive(Default)]
struct Pending {
    read: bool,
    refresh: bool,
    command: Option<(isize, Action)>,
}
impl Pending {
    fn queue(&mut self, req: Request) {
        self.read = true;
        match req {
            Request::Read => {}
            Request::Refresh => self.refresh = true,
            Request::Apply(front, action) => self.command = Some((front, action)),
        }
    }
}
pub struct Service {
    pending: Arc<Mutex<Pending>>,
    wake: SyncSender<()>,
    watch: Option<Watch>,
    enabled: bool,
    menu: Arc<std::sync::atomic::AtomicBool>,
}
impl Service {
    pub fn enable(&mut self, on: bool, link: &Link) {
        if on == self.enabled {
            return;
        }
        self.enabled = on;
        smooth_platform::keys::INPUT_HINTS.store(on, std::sync::atomic::Ordering::Relaxed);
        self.watch = if on { Watch::new(link.clone()).ok() } else { None };
        if !on {
            *self.pending.lock().unwrap() = Pending::default();
        }
    }
    pub fn menu(&self, open: bool) {
        self.menu.store(open, std::sync::atomic::Ordering::Release);
    }
    pub fn request(&self, r: Request) -> bool {
        self.pending.lock().unwrap().queue(r);
        !matches!(self.wake.try_send(()), Err(TrySendError::Disconnected(_)))
    }
}

pub fn start(link: Link) -> Service {
    let (wake, rx) = sync_channel(1);
    let pending = Arc::new(Mutex::new(Pending::default()));
    let worker = pending.clone();
    let menu = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let held = menu.clone();
    std::thread::spawn(move || {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() };
        let mut mgr = None;
        let mut last = Snapshot::default();
        let mut first = true;
        while rx.recv().is_ok() {
            let request = std::mem::take(&mut *worker.lock().unwrap());
            if !request.read {
                continue;
            }
            let refresh = first || request.refresh;
            first = false;
            if refresh && com && mgr.is_none() {
                mgr = manager().ok()
            }
            pump();
            if let Some((front, action)) = request.command {
                if apply(mgr.as_ref(), front, action).is_none() && worker.lock().unwrap().command.is_none() {
                    link.send(Msg::InputFailed(match action {
                        Action::Toggle => "无法确认中英切换，请使用输入法自身的切换键。",
                        Action::Next => "未能轮换输入法，请松开组合键后重试。",
                        Action::Select(_) => "未能确认选中的输入法，请按 Win + 空格切换。",
                    }))
                }
            }
            // The selector has keyboard focus while open. Keep the caller's mode and
            // checkmark instead of showing the state of the menu's own HWND.
            let mut next = observe(mgr.as_ref(), &last, refresh);
            if held.load(std::sync::atomic::Ordering::Acquire) && last.mode != "⌨" {
                next.mode = last.mode;
                next.active = last.active;
            }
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
    Service { pending, wake, watch: None, enabled: false, menu }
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
            let choices = profiles(Some(&mgr));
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
                    let ok = select(Some(&m), id, TF_IPPMF_FORPROCESS, target);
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
    fn arbitrary_input_methods_are_keyed_by_identity_not_name() {
        let mut v = Vec::new();
        for (i, name) in ["搜狗输入法", "讯飞输入法", "小狼毫", "百度输入法", "自定义方案", "自定义方案", "微信扩展方案", "Mozc"].iter().enumerate() {
            let lang = if *name == "Mozc" { 0x411 } else { 0x804 };
            let id = ProfileId::Tip(lang, GUID::from_u128(i as u128 + 1), GUID::from_u128(42));
            v.push(choice(id, name.to_string()));
        }
        distinguish(&mut v);
        for (i, c) in v.iter().enumerate() {
            assert_eq!(resolve_profile(c.id.lang() as usize, Some(c.id), &v), Some(c.id));
            assert!(!v[..i].iter().any(|p| p.id == c.id || p.name == c.name || p.short == c.short));
        }
        assert_eq!(v[0].short, "搜狗");
        assert_eq!(v[6].name, "微信扩展方案");
    }

    #[test]
    fn preview5_shared_substitute_cannot_identify_an_ime() {
        let mut c = Snapshot::demo().choices.to_vec();
        let hkl = 0x08040804;
        c[0].substitute = Some(hkl);
        c[1].substitute = Some(hkl);
        assert_eq!(resolve_profile(hkl, None, &c), None);
        assert_eq!(resolve_profile(hkl, Some(c[1].id), &c), Some(c[1].id));
    }

    #[test]
    fn preview5_distinct_legacy_substitute_beats_stale_profile() {
        let mut c = Snapshot::demo().choices.to_vec();
        c[0].substitute = Some(0xe0010804);
        c[1].substitute = Some(0xe0020804);
        assert_eq!(resolve_profile(0xe0020804, Some(c[0].id), &c), Some(c[1].id));
    }

    #[test]
    fn legacy_layout_is_not_shadowed_by_stale_same_language_profile() {
        let mut choices = Snapshot::demo().choices.to_vec();
        let tip = choices[0].id;
        let old = 0xe0010804usize;
        add_layout(&mut choices, 0x08040804, false);
        add_layout(&mut choices, 0x04090409, false);
        assert_eq!(choices.len(), 3);
        choices[0].substitute = Some(old);
        add_layout(&mut choices, old, true);
        assert_eq!(choices.len(), 3);
        assert_eq!(resolve_profile(old, None, &choices), Some(tip));
        choices[0].substitute = None;
        choices.push(choice(ProfileId::Layout(0x804, old), "传统输入法".into()));
        assert_eq!(resolve_profile(old, Some(tip), &choices), Some(ProfileId::Layout(0x804, old)));
    }

    #[test]
    fn refresh_bursts_do_not_drop_selection() {
        let mut p = Pending::default();
        let state = Snapshot::demo();
        let pick = state.choices[1].id;
        p.queue(Request::Apply(123, Action::Select(pick)));
        for _ in 0..100 {
            p.queue(Request::Read);
            p.queue(Request::Refresh);
        }
        assert!(p.refresh && p.read);
        assert!(matches!(p.command, Some((123,Action::Select(x))) if x==pick));
        p.queue(Request::Apply(456, Action::Select(state.choices[0].id)));
        assert!(matches!(p.command, Some((456,Action::Select(x))) if x==state.choices[0].id));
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
