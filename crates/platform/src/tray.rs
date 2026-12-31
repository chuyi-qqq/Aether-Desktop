// Modified by Aether Desktop contributors on 2026-12-31, based on Smooth 0.6.0.
//! Notification-area icons. Programs send them to whatever window is called `Shell_TrayWnd`;
//! this one stands in front of Explorer's, keeps a copy, and passes every message on.
use crate::image::{self, Pixels};
use crate::util::{hwnd, id, text};
use crate::Post;
use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Icon {
    pub hwnd: isize,
    pub uid: u32,
    guid: u128,
    /// Window handles, list positions and tooltips can all change during a session.
    pub pin_key: String,
    /// Runtime-only loader key, never part of the persistent pin identity.
    pub art_key: Option<Arc<str>>,
    pub tip: String,
    pub image: Option<Arc<Pixels>>,
    qq: Option<QqFrames>,
    owner: u32,
    verify_qq: bool,
    // Keep a fingerprint, not a second copy of a potentially private frame.
    first_frame: Option<u64>,
    pub changed_frame: bool,
    pub hidden: bool,
    callback: u32,
    version: u32,
}

// A tray message has no "read" flag. QQ's square contact tile fills the
// bitmap, unlike its masked status icons. Never promote a tile to idle.
#[derive(Clone, Debug, PartialEq)]
struct QqFrames {
    idle: Option<Arc<Pixels>>,
    last: Instant,
}

const QUIET: Duration = Duration::from_secs(3);

fn qq_fallback(owner: isize) -> Option<Arc<Pixels>> {
    qq_executable_icon(owner).or_else(|| {
        // Shared Windows icon. Do not destroy it or keep a contact photo as the idle image.
        let icon = unsafe { LoadIconW(None, IDI_APPLICATION) }.ok()?;
        image::from_hicon(icon).map(Arc::new)
    })
}

fn qq_path(path: &str) -> bool {
    path.rsplit(['/', '\\']).next().is_some_and(|exe| exe.eq_ignore_ascii_case("qq.exe") || exe.eq_ignore_ascii_case("qqnt.exe"))
}

fn qq_executable_icon(owner: isize) -> Option<Arc<Pixels>> {
    let path = crate::util::process_path(window_pid(owner))?;
    if !qq_path(&path) || path.starts_with(r"\\") {
        return None;
    }
    unsafe {
        let mut small = HICON::default();
        ExtractIconExW(&HSTRING::from(path), 0, None, Some(&mut small), 1);
        if small.is_invalid() {
            return None;
        }
        let pixels = image::from_hicon(small);
        let _ = DestroyIcon(small);
        pixels.map(Arc::new)
    }
}

fn snapshot(icons: &[Icon]) -> Vec<Icon> {
    icons.iter().map(Icon::public_copy).collect()
}

impl Icon {
    fn public_copy(&self) -> Self {
        Self { qq: None, verify_qq: false, ..self.clone() }
    }

    pub fn is_qq(&self) -> bool {
        self.pin_key.starts_with("app:qq:") || self.pin_key.starts_with("app:qqnt:") || self.art_key.as_deref().and_then(|s| s.strip_prefix("tray-art:")).is_some_and(qq_path)
    }

    fn frame(&mut self, pixels: Option<Pixels>, now: Instant) {
        let Some(p) = pixels.filter(|p| p.bgra.as_chunks::<4>().0.iter().any(|px| px[3] > 12)) else {
            if let Some(q) = &mut self.qq {
                // A blank can be the interval between two avatars. Keep the
                // quiet timer running, even while displaying the old status.
                q.last = now;
                if let Some(idle) = &q.idle {
                    self.image = Some(idle.clone());
                }
            }
            return;
        };
        if self.is_qq() {
            let px = p.bgra.as_chunks::<4>().0;
            // The 16px and 32px app icons can be over 90% opaque. A single
            // masked corner is enough to trust a new status from the client.
            if px.iter().all(|v| v[3] >= 240) {
                self.qq.get_or_insert_with(|| QqFrames { idle: self.image.clone(), last: now }).last = now;
            } else {
                self.qq = None;
                // Grey is a reason to check, never evidence of presence.
                self.verify_qq = px.iter().all(|&[b, g, r, a]| a < 128 || r.max(g).max(b) - r.min(g).min(b) < 24);
            }
        }
        let changed = self.image.as_deref() != Some(&p);
        if (changed || self.first_frame.is_none()) && !self.is_qq() && self.art_key.is_some() && p.w <= 32 && p.h <= 32 {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut digest = DefaultHasher::new();
            (p.w, p.h, &p.bgra).hash(&mut digest);
            let id = digest.finish();
            self.changed_frame = *self.first_frame.get_or_insert(id) != id;
        }
        if changed {
            self.image = Some(Arc::new(p));
        }
    }

    fn settle_qq(&mut self, now: Instant, fallback: impl FnOnce(isize) -> Option<Arc<Pixels>>) -> bool {
        let Some(q) = &self.qq else { return false };
        if now.saturating_duration_since(q.last) < QUIET {
            return false;
        }
        let Some(idle) = q.idle.clone().or_else(|| fallback(self.hwnd)) else {
            // Keep the slot clickable and retry later without caching the avatar as idle.
            if let Some(pending) = &mut self.qq {
                pending.last = now;
            }
            return false;
        };
        self.qq = None;
        self.verify_qq = true;
        if self.image.as_ref() == Some(&idle) {
            return false;
        }
        self.image = Some(idle);
        !self.hidden
    }

    pub fn available(&self) -> bool {
        !self.hidden && !self.of_windows() && self.image.is_some()
    }

    /// Volume, network, battery and notifications, which Windows itself puts there.
    pub fn of_windows(&self) -> bool {
        (0x7820_AE73..=0x7820_AE76).contains(&(self.guid as u32))
    }

    fn matches(&self, guid: u128, hwnd: isize, uid: u32) -> bool {
        if guid != 0 {
            self.guid == guid
        } else {
            self.hwnd == hwnd && self.uid == uid
        }
    }
}

fn pin_key(r: &Request, by_guid: bool, path: Option<&str>) -> String {
    if by_guid {
        return format!("guid:{:032x}", r.guid);
    }
    let h = hwnd(r.hwnd);
    if let Some(path) = path {
        return format!("app:{}:{}", crate::util::file_stem(path).to_lowercase(), r.uid);
    }
    // A higher-integrity process may not allow a query for its executable.
    let mut name = [0u16; 256];
    let len = unsafe { GetClassNameW(h, &mut name) };
    format!("class:{}:{}", String::from_utf16_lossy(&name[..len as usize]), r.uid)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Icons(Vec<Icon>),
    /// An old-style balloon: icon owner, title, text.
    Balloon {
        hwnd: isize,
        title: String,
        body: String,
    },
}

/// One request to add, change or remove an icon, as it travels between processes.
#[derive(Debug, PartialEq)]
struct Request {
    what: u32,
    hwnd: isize,
    uid: u32,
    flags: u32,
    callback: u32,
    hicon: isize,
    tip: String,
    state: u32,
    mask: u32,
    info: String,
    version: u32,
    title: String,
    guid: u128,
}
fn parse(b: &[u8]) -> Option<Request> {
    let u = |at: usize| b.get(at..at + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    let s = |at: usize, n: usize| b.get(at..at + n * 2).map(|x| text(&x.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>())).unwrap_or_default();
    if u(0)? != 0x3475_3423 {
        return None;
    }
    const N: usize = 8;
    let flags = u(N + 12)?;
    let field = |flag, at, n| if flags & flag != 0 { s(N + at, n) } else { String::new() };
    Some(Request {
        what: u(4)?,
        // Handles travel as 32 bits and are sign-extended.
        hwnd: u(N + 4)? as i32 as isize,
        uid: u(N + 8)?,
        flags,
        callback: u(N + 16)?,
        hicon: u(N + 20)? as i32 as isize,
        tip: field(NIF_TIP.0, 24, 128),
        state: u(N + 280).unwrap_or(0),
        mask: u(N + 284).unwrap_or(0),
        info: field(NIF_INFO.0, 288, 256),
        version: u(N + 800).unwrap_or(0),
        title: field(NIF_INFO.0, 804, 64),
        guid: b.get(N + 936..N + 952).map_or(0, |x| u128::from_le_bytes(x.try_into().unwrap())),
    })
}

/// The icon clicked last and its place on screen.
struct Clicked {
    hwnd: isize,
    uid: u32,
    guid: u128,
    place: RECT,
}
static CLICKED: Mutex<Option<Clicked>> = Mutex::new(None);

/// A program asks where its icon is (`Shell_NotifyIconGetRect`), often to put a menu there. It asks
/// twice, for the corner and for the size. Explorer would name a place on its hidden taskbar.
/// Only the icon clicked last is known. Questions about others still go to Explorer.
fn whereabouts(b: &[u8], clicked: &Clicked) -> Option<isize> {
    let u = |at: usize| b.get(at..at + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    if u(0)? != 0x3475_3423 {
        return None;
    }
    let guid = u128::from_le_bytes(b.get(24..40)?.try_into().unwrap());
    let same = if guid != 0 { guid == clicked.guid } else { (u(16)? as i32 as isize, u(20)?) == (clicked.hwnd, clicked.uid) };
    let (x, y) = match u(4)? {
        1 => (clicked.place.left, clicked.place.top),
        2 => (clicked.place.right - clicked.place.left, clicked.place.bottom - clicked.place.top),
        _ => return None,
    };
    same.then_some(((y as i16 as i32) << 16 | x as u16 as i32) as isize)
}

const ADD: u32 = 0;
const MODIFY: u32 = 1;
const DELETE: u32 = 2;
const SETVERSION: u32 = 4;

/// Apply a request. Returns whether the list changed, or `None` if there was no such icon.
fn apply(list: &mut Vec<Icon>, r: &Request, image: impl Fn(isize) -> Option<Pixels>, removed: impl FnOnce(Icon)) -> Option<bool> {
    let by_guid = r.flags & NIF_GUID.0 != 0 && r.guid != 0;
    let guid = if by_guid { r.guid } else { 0 };
    let at = list.iter().position(|i| i.matches(guid, r.hwnd, r.uid));
    match r.what {
        DELETE => at.map(|i| {
            removed(list.remove(i));
            true
        }),
        SETVERSION => at.map(|i| {
            // Clicks are dispatched from the shell's snapshot, not the host's list.
            std::mem::replace(&mut list[i].version, r.version) != r.version
        }),
        ADD | MODIFY => {
            if r.what == MODIFY && at.is_none() {
                return None;
            }
            let i = at.unwrap_or_else(|| {
                list.push(Icon { guid, ..Default::default() });
                list.len() - 1
            });
            let before = list[i].public_copy();
            let o = &mut list[i];
            if at.is_none() || (r.hwnd != 0 && (r.what == ADD || r.hwnd != o.hwnd)) {
                let owner = window_pid(r.hwnd);
                if at.is_none() || owner != o.owner {
                    let path = crate::util::process_path(owner);
                    let pin_key = pin_key(r, by_guid, path.as_deref());
                    let art_key = path.map(|p| Arc::from(format!("tray-art:{p}")));
                    *o = Icon { guid, owner, pin_key, art_key, ..Default::default() };
                }
            }
            // A program that names its icon by GUID may omit the window on updates.
            if r.hwnd != 0 {
                (o.hwnd, o.uid) = (r.hwnd, r.uid);
            }
            if r.flags & NIF_MESSAGE.0 != 0 {
                o.callback = r.callback;
            }
            if r.flags & NIF_TIP.0 != 0 {
                o.tip = r.tip.clone();
            }
            if r.what == ADD {
                o.version = 0;
                o.first_frame = None;
                o.changed_frame = false;
            }
            if r.what == ADD && o.is_qq() {
                o.qq = None;
                o.image = None;
                o.verify_qq = true;
            }
            if r.flags & NIF_ICON.0 != 0 {
                if r.hicon == 0 {
                    o.frame(None, Instant::now());
                } else if let Some(p) = image(r.hicon) {
                    o.frame(Some(p), Instant::now());
                } else if o.is_qq() {
                    o.verify_qq = true;
                }
            }
            if r.flags & NIF_STATE.0 != 0 && r.mask & NIS_HIDDEN.0 != 0 {
                o.hidden = r.state & NIS_HIDDEN.0 != 0;
            }
            Some(before != o.public_copy() || at.is_none())
        }
        _ => Some(false),
    }
}

/// On TaskbarCreated some programs (e.g. Proton VPN) delete their icon before adding it
/// again. The delete can come to us and the add go to Explorer's new window.
#[derive(Default)]
struct Restart {
    bar: isize,
    wait: u8,
    removed: Vec<Removed>,
}
struct Removed {
    guid: u128,
    hwnd: isize,
    uid: u32,
    pid: u32,
}
impl Restart {
    fn remember(&mut self, i: &Icon, owner: impl Fn(isize) -> u32) {
        // A delete can precede the first tick of a restart. Ignore ordinary deletes
        // while the taskbar from the last tick is still alive.
        if !i.available() || (self.wait == 0 && owner(self.bar) != 0) {
            return;
        }
        let pid = owner(i.hwnd);
        if pid != 0 && pid != std::process::id() {
            self.removed.push(Removed { guid: i.guid, hwnd: i.hwnd, uid: i.uid, pid });
        }
    }

    /// Once the new taskbar has settled, ask only owners whose icons never came back.
    fn tick(&mut self, bar: isize, in_front: bool, icons: &[Icon], pid: impl Fn(isize) -> u32) -> Vec<(isize, u32)> {
        if bar != self.bar {
            self.bar = bar;
            self.wait = 2;
            return vec![];
        }
        if self.wait == 0 {
            self.removed.clear();
            return vec![];
        }
        self.wait -= 1;
        if self.wait > 0 {
            return vec![];
        }
        let mut ask = vec![];
        for r in self.removed.drain(..) {
            if bar == 0 || !in_front || icons.iter().any(|i| i.matches(r.guid, r.hwnd, r.uid)) {
                continue;
            }
            if !ask.contains(&(r.hwnd, r.pid)) && pid(r.hwnd) == r.pid {
                ask.push((r.hwnd, r.pid));
            }
        }
        ask
    }
}

// Electron can delete and re-add its icon while replying to TaskbarCreated.
// Keep the retry budget outside Icon, shared by all slots of one owner.
#[derive(Default)]
struct QqChecks(Vec<QqCheck>);

#[derive(Default)]
struct QqCheck {
    hwnd: isize,
    pid: u32,
    last: Option<Instant>,
    attempts: u8,
    focused: bool,
}

impl QqChecks {
    fn tick(&mut self, icons: &[Icon], now: Instant, foreground: u32, recovered: bool, ask: &mut Vec<(isize, u32)>) {
        self.0.retain(|c| icons.iter().any(|i| i.hwnd == c.hwnd && i.owner == c.pid && i.is_qq()));
        for icon in icons.iter().filter(|i| i.is_qq() && i.owner != 0 && !i.hidden) {
            if !self.0.iter().any(|c| c.hwnd == icon.hwnd && c.pid == icon.owner) {
                self.0.push(QqCheck { hwnd: icon.hwnd, pid: icon.owner, ..Default::default() });
            }
        }
        for c in &mut self.0 {
            let owned = || icons.iter().filter(|i| i.hwnd == c.hwnd && i.owner == c.pid && i.is_qq() && !i.hidden);
            let focused = foreground == c.pid;
            let activated = focused && !c.focused;
            c.focused = focused;
            if owned().any(|i| i.qq.is_some()) {
                continue;
            }
            if !owned().any(|i| i.verify_qq) {
                c.attempts = 0;
                continue;
            }
            // Do not keep rearming a genuinely offline client when Explorer
            // frequently raises its taskbar. A new foreground visit gets one check.
            if c.attempts >= 3 && (activated || (recovered && c.last.is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_secs(120)))) {
                c.attempts = 2;
            }
            let interval = match c.attempts {
                0 | 1 => Duration::from_secs(12),
                2 => Duration::from_secs(45),
                _ => continue,
            };
            if c.last.is_some_and(|t| now.saturating_duration_since(t) < interval) {
                continue;
            }
            c.last = Some(now);
            c.attempts += 1;
            if !ask.contains(&(c.hwnd, c.pid)) {
                ask.push((c.hwnd, c.pid));
            }
        }
    }
}

// During logon Explorer can receive NIM_ADD before our window reaches the front.
// Never manufacture a tray callback from a partial MODIFY. Ask tray-icon owners
// for a complete registration once the shell has settled.
#[derive(Default)]
struct TrayRecovery {
    scan: bool,
    recent: Vec<(isize, u32, Instant)>,
}

impl TrayRecovery {
    fn missing(&mut self, window: isize, pid: u32, icons: &[Icon], now: Instant) -> bool {
        if window == 0 || pid == 0 || pid == std::process::id() || icons.iter().any(|i| i.hwnd == window && (i.owner == 0 || i.owner == pid) && (i.hidden || i.available())) {
            return false;
        }
        self.recent.retain(|(_, _, t)| now.saturating_duration_since(*t) < Duration::from_secs(60));
        if self.recent.len() >= 64 || self.recent.iter().any(|(h, p, _)| (*h, *p) == (window, pid)) {
            return false;
        }
        self.recent.push((window, pid, now));
        true
    }
    fn collect(&mut self, icons: &[Icon], now: Instant, ask: &mut Vec<(isize, u32)>) {
        if !std::mem::take(&mut self.scan) {
            return;
        }
        let mut after = None;
        for _ in 0..128 {
            let Ok(h) = (unsafe { FindWindowExW(None, after, w!("tray_icon_app"), None) }) else { break };
            after = Some(h);
            let owner = id(h);
            let pid = window_pid(owner);
            if self.missing(owner, pid, icons, now) && !ask.contains(&(owner, pid)) {
                ask.push((owner, pid));
            }
        }
    }
}

fn tray_window(owner: isize) -> bool {
    if owner == 0 {
        return false;
    }
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(hwnd(owner), &mut name) } as usize;
    name[..n].iter().copied().eq("tray_icon_app".encode_utf16())
}

fn tray_reply(local: LRESULT, explorer: LRESULT) -> LRESULT {
    if local.0 == 0 {
        explorer
    } else {
        local
    }
}

struct Host {
    icons: Vec<Icon>,
    post: Post<Event>,
    restart: Restart,
    checks: QqChecks,
    recovery: TrayRecovery,
    interrupted: bool,
}
thread_local!(static HOST: RefCell<Option<Host>> = const { RefCell::new(None) });
static WINDOW: AtomicIsize = AtomicIsize::new(0);

static RESUMED: AtomicBool = AtomicBool::new(false);

pub fn resumed() {
    RESUMED.store(true, Relaxed);
}

fn explorer() -> Option<HWND> {
    crate::taskbar::explorer_bars().into_iter().next()
}
/// Explorer sends this to whichever window is called `Shell_TrayWnd` while it starts its taskbar.
/// Forwarded with `SendMessage`, Explorer runs the startup inside our synchronous send and
/// aborts; posted, Explorer handles it in its own loop, as it expects.
const START_TASKBAR: u32 = 0x574;
fn forward(m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let Some(h) = explorer() else { return LRESULT(0) };
    if m == START_TASKBAR {
        let _ = unsafe { PostMessageW(Some(h), m, w, l) };
        return LRESULT(0);
    }
    let mut out = 0usize;
    unsafe {
        SendMessageTimeoutW(h, m, w, l, SMTO_ABORTIFHUNG | SMTO_NOTIMEOUTIFNOTHUNG, 1500, Some(&mut out));
    }
    LRESULT(out as isize)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AppBarDataV2 {
    size: u32,
    hwnd: u32,
    callback: u32,
    edge: u32,
    rect: RECT,
    param: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct AppBarMsg {
    data: AppBarDataV2,
    message: u32,
    _pad0: u32,
    shared: i64,
    source_pid: u32,
    _pad1: u32,
}

type FarProc = unsafe extern "system" fn() -> isize;
type ShAllocSharedFn = unsafe extern "system" fn(*const c_void, u32, u32) -> *mut c_void;
type ShLockSharedFn = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
type ShUnlockSharedFn = unsafe extern "system" fn(*mut c_void) -> BOOL;
type ShFreeSharedFn = unsafe extern "system" fn(*mut c_void, u32) -> BOOL;

struct ShShared {
    alloc: ShAllocSharedFn,
    lock: ShLockSharedFn,
    unlock: ShUnlockSharedFn,
    free: ShFreeSharedFn,
}

fn sh_shared() -> Option<&'static ShShared> {
    static API: OnceLock<Option<ShShared>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let m = LoadLibraryExW(w!("shlwapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let alloc = std::mem::transmute::<FarProc, ShAllocSharedFn>(GetProcAddress(m, s!("SHAllocShared"))?);
        let lock = std::mem::transmute::<FarProc, ShLockSharedFn>(GetProcAddress(m, s!("SHLockShared"))?);
        let unlock = std::mem::transmute::<FarProc, ShUnlockSharedFn>(GetProcAddress(m, s!("SHUnlockShared"))?);
        let free = std::mem::transmute::<FarProc, ShFreeSharedFn>(GetProcAddress(m, s!("SHFreeShared"))?);
        Some(ShShared { alloc, lock, unlock, free })
    })
    .as_ref()
}

fn appbar_needs_remarshal(cb_data: u32, msg: &AppBarMsg) -> bool {
    cb_data as usize == size_of::<AppBarMsg>() && msg.data.size as usize == size_of::<AppBarDataV2>() && msg.shared != 0 && msg.source_pid != 0
}

/// `SHAppBarMessage` allocates its shared `APPBARDATA` block for whichever process owns the
/// topmost `Shell_TrayWnd` (us). Re-allocate it for Explorer's process before forwarding so
/// in-process, elevated, and third-party AppBar calls (`ABM_QUERYPOS`, `ABM_SETPOS`, etc.) all
/// succeed and receive Explorer's updated rectangle back.
unsafe fn forward_appbar(w: WPARAM, c: &COPYDATASTRUCT) -> LRESULT {
    let raw = || forward(WM_COPYDATA, w, LPARAM(c as *const _ as isize));
    if c.lpData.is_null() || c.cbData as usize != size_of::<AppBarMsg>() {
        return raw();
    }
    let mut msg = unsafe { std::ptr::read_unaligned(c.lpData as *const AppBarMsg) };
    if !appbar_needs_remarshal(c.cbData, &msg) {
        return raw();
    }
    let (Some(eh), Some(sh)) = (explorer(), sh_shared()) else {
        return raw();
    };
    let mut explorer_pid = 0u32;
    unsafe { GetWindowThreadProcessId(eh, Some(&mut explorer_pid)) };
    if explorer_pid == 0 {
        return raw();
    }
    let old = unsafe { (sh.lock)(msg.shared as *mut c_void, msg.source_pid) };
    if old.is_null() {
        return raw();
    }
    let new_h = unsafe { (sh.alloc)(old, size_of::<AppBarDataV2>() as u32, explorer_pid) };
    if new_h.is_null() {
        unsafe {
            let _ = (sh.unlock)(old);
        }
        return raw();
    }
    msg.shared = new_h as isize as i64;
    msg.source_pid = explorer_pid;
    let fwd = COPYDATASTRUCT { dwData: c.dwData, cbData: size_of::<AppBarMsg>() as u32, lpData: &mut msg as *mut _ as *mut c_void };
    let mut out = 0usize;
    let sent = unsafe { SendMessageTimeoutW(eh, WM_COPYDATA, w, LPARAM(&fwd as *const _ as isize), SMTO_ABORTIFHUNG | SMTO_NOTIMEOUTIFNOTHUNG, 1500, Some(&mut out)) };
    if sent.0 != 0 {
        let back = unsafe { (sh.lock)(new_h, explorer_pid) };
        if !back.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(back as *const u8, old as *mut u8, size_of::<AppBarDataV2>());
                let _ = (sh.unlock)(back);
            }
        }
    }
    unsafe {
        let _ = (sh.free)(new_h, explorer_pid);
        let _ = (sh.unlock)(old);
    }
    LRESULT(out as isize)
}

/// Programs look on the first taskbar for the window that keeps the list of tasks. Without it `ITaskbarList` refuses to
/// work at all, which some programs do not survive. Explorer still has one, and a new one whenever it starts again.
unsafe fn lend_tasks(h: HWND) -> isize {
    const NAME: PCWSTR = w!("TaskbandHWND");
    unsafe {
        let bar = explorer();
        let real = bar.map(|e| GetPropW(e, NAME)).unwrap_or_default();
        if real != GetPropW(h, NAME) {
            let _ = if real.is_invalid() { RemovePropW(h, NAME).map(|_| ()) } else { SetPropW(h, NAME, Some(real)) };
        }
        bar.map_or(0, id)
    }
}

fn request_icon(owner: isize, pid: u32) {
    if pid != 0 && pid != std::process::id() && window_pid(owner) == pid {
        unsafe {
            let msg = RegisterWindowMessageW(w!("TaskbarCreated"));
            if msg != 0 {
                let _ = PostMessageW(Some(hwnd(owner)), msg, WPARAM(0), LPARAM(0));
            }
        }
    }
}

const RAISE: usize = 1;

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_COPYDATA => {
                let c = &*(l.0 as *const COPYDATASTRUCT);
                if c.dwData == 3 && !c.lpData.is_null() {
                    let bytes = std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize);
                    if let Some(at) = CLICKED.lock().unwrap().as_ref().and_then(|i| whereabouts(bytes, i)) {
                        return LRESULT(at);
                    }
                }
                if c.dwData != 1 || c.lpData.is_null() {
                    return if c.dwData == 0 { forward_appbar(w, c) } else { forward(m, w, l) };
                }
                let bytes = std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize);
                let Some(r) = parse(bytes) else { return forward(m, w, l) };
                let mut ok = LRESULT(0);
                let mut events = vec![];
                HOST.with_borrow_mut(|host| {
                    let Some(host) = host else { return };
                    if let Some(changed) = apply(&mut host.icons, &r, |i| image::from_hicon(HICON(i as _)), |i| host.restart.remember(&i, window_pid)) {
                        ok = LRESULT(1);
                        if changed {
                            events.push((host.post.clone(), Event::Icons(snapshot(&host.icons))));
                        }
                    }
                    if r.what <= MODIFY && r.flags & NIF_INFO.0 != 0 && !r.info.is_empty() {
                        events.push((host.post.clone(), Event::Balloon { hwnd: r.hwnd, title: r.title.clone(), body: r.info.clone() }));
                    }
                });
                for (p, e) in events {
                    p(e);
                }
                // Sending to Explorer can re-enter this window with a NEWER frame.
                // Commit and queue this request first, outside the borrow when forwarding.
                let shell = forward(m, w, l);
                if ok.0 == 0 && r.what == MODIFY && tray_window(r.hwnd) && !(r.flags & NIF_STATE.0 != 0 && r.mask & r.state & NIS_HIDDEN.0 != 0) {
                    HOST.with_borrow_mut(|host| {
                        if let Some(host) = host {
                            host.recovery.scan = true;
                        }
                    });
                }
                tray_reply(ok, shell)
            }
            WM_TIMER => {
                let bar = lend_tasks(h);
                // Explorer raises its own window now and then; whoever is in front gets the icons.
                let mut first = FindWindowW(w!("Shell_TrayWnd"), None).ok();
                let displaced = first != Some(h);
                if displaced {
                    let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    first = FindWindowW(w!("Shell_TrayWnd"), None).ok();
                }
                let mut ask = vec![];
                let dead = HOST.with_borrow_mut(|host| {
                    let host = host.as_mut()?;
                    let n = host.icons.len();
                    host.icons.retain(|i| if i.owner != 0 { window_pid(i.hwnd) == i.owner } else { IsWindow(Some(hwnd(i.hwnd))).as_bool() });
                    host.interrupted |= RESUMED.swap(false, Relaxed) || displaced || host.restart.bar != bar;
                    ask = host.restart.tick(bar, first == Some(h), &host.icons, window_pid);
                    let now = Instant::now();
                    let mut changed = n != host.icons.len();
                    for icon in &mut host.icons {
                        changed |= icon.settle_qq(now, qq_fallback);
                    }
                    if bar != 0 && first == Some(h) && host.restart.wait == 0 {
                        let foreground = if host.icons.iter().any(|i| i.verify_qq) { window_pid(id(GetForegroundWindow())) } else { 0 };
                        host.recovery.scan |= host.interrupted;
                        host.recovery.collect(&host.icons, now, &mut ask);
                        host.checks.tick(&host.icons, now, foreground, std::mem::take(&mut host.interrupted), &mut ask);
                    }
                    changed.then(|| (host.post.clone(), snapshot(&host.icons)))
                });
                if let Some((p, i)) = dead {
                    p(Event::Icons(i));
                }
                for (owner, pid) in ask {
                    request_icon(owner, pid);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(h);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = RemovePropW(h, w!("TaskbandHWND"));
                PostQuitMessage(0);
                LRESULT(0)
            }
            // Everything else that programs ask of the taskbar goes to the real one.
            _ if m >= WM_USER => forward(m, w, l),
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

/// Start collecting icons. Programs are asked to send theirs again.
pub fn start(post: Post<Event>) {
    if WINDOW.load(Relaxed) != 0 {
        return;
    }
    crate::util::thread("tray", move || unsafe {
        let Ok(hi) = GetModuleHandleW(None) else { return };
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi.into(), lpszClassName: w!("Shell_TrayWnd"), ..Default::default() };
        RegisterClassW(&wc);
        HOST.set(Some(Host { icons: vec![], post, restart: Restart::default(), checks: QqChecks::default(), recovery: TrayRecovery { scan: true, ..Default::default() }, interrupted: false }));
        let Ok(h) = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("Shell_TrayWnd"), None, WS_POPUP, 0, 0, 0, 0, None, None, Some(hi.into()), None) else { return };
        // Programs look for the notification area inside.
        let _ = CreateWindowExW(Default::default(), w!("Static"), None, WS_CHILD, 0, 0, 0, 0, Some(h), None, Some(hi.into()), None);
        // Programs running as administrator are allowed to talk to us, and so are the ones below.
        let _ = ChangeWindowMessageFilterEx(h, WM_COPYDATA, MSGFLT_ALLOW, None);
        let bar = lend_tasks(h);
        HOST.with_borrow_mut(|host| {
            if let Some(host) = host {
                host.restart.bar = bar;
            }
        });
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        WINDOW.store(id(h), Relaxed);
        SetTimer(Some(h), RAISE, 2000, None);
        let _ = SendNotifyMessageW(HWND_BROADCAST, RegisterWindowMessageW(w!("TaskbarCreated")), WPARAM(0), LPARAM(0));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
        WINDOW.store(0, Relaxed);
        let _ = UnregisterClassW(w!("Shell_TrayWnd"), Some(hi.into()));
    });
}
pub fn stop() {
    let h = WINDOW.load(Relaxed);
    if h != 0 {
        unsafe {
            let _ = PostMessageW(Some(hwnd(h)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        for _ in 0..100 {
            if WINDOW.load(Relaxed) == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Click {
    Left,
    /// The second click; the first was already sent.
    Double,
    Right,
    Middle,
}

/// Tell the icon's owner it was clicked at a point on screen. `place`: where the icon itself is.
pub fn click(i: &Icon, c: Click, x: i32, y: i32, place: RECT) {
    unsafe {
        if i.callback == 0 || !IsWindow(Some(hwnd(i.hwnd))).as_bool() || (i.owner != 0 && window_pid(i.hwnd) != i.owner) {
            return;
        }
        *CLICKED.lock().unwrap() = Some(Clicked { hwnd: i.hwnd, uid: i.uid, guid: i.guid, place });
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd(i.hwnd), Some(&mut pid));
        let _ = AllowSetForegroundWindow(pid);
        let modern = i.version >= 4;
        let send = |msg: u32| {
            let (w, l) = if modern { (((y as u16 as usize) << 16) | x as u16 as usize, ((i.uid << 16) | msg) as isize) } else { (i.uid as usize, msg as isize) };
            let _ = SendNotifyMessageW(hwnd(i.hwnd), i.callback, WPARAM(w), LPARAM(l));
        };
        send(WM_MOUSEMOVE);
        match c {
            Click::Left => {
                send(WM_LBUTTONDOWN);
                send(WM_LBUTTONUP);
                if i.version >= 3 {
                    send(NIN_SELECT);
                }
            }
            Click::Double => {
                send(WM_LBUTTONDBLCLK);
                send(WM_LBUTTONUP);
            }
            Click::Right => {
                send(WM_RBUTTONDOWN);
                send(WM_RBUTTONUP);
                if i.version >= 3 {
                    send(WM_CONTEXTMENU);
                }
            }
            Click::Middle => {
                send(WM_MBUTTONDOWN);
                send(WM_MBUTTONUP);
            }
        }
    }
}
fn window_pid(w: isize) -> u32 {
    crate::wins::pid(hwnd(w))
}
pub fn owner_pid(i: &Icon) -> u32 {
    window_pid(i.hwnd)
}
pub fn double_click_time() -> std::time::Duration {
    std::time::Duration::from_millis(unsafe { GetDoubleClickTime() } as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wire(what: u32, uid: u32, flags: u32, tip: &str) -> Vec<u8> {
        let mut b = vec![0u8; 8 + 956];
        let mut put = |at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        put(0, 0x3475_3423);
        put(4, what);
        put(8 + 4, 0xFFFF_FF00);
        put(8 + 8, uid);
        put(8 + 12, flags);
        put(8 + 16, 1234);
        for (i, u) in tip.encode_utf16().enumerate() {
            b[8 + 24 + i * 2..][..2].copy_from_slice(&u.to_le_bytes());
        }
        b
    }
    #[test]
    fn transparent_flash_is_not_an_icon_or_a_delete() {
        let mut list = vec![];
        let send = |list: &mut Vec<Icon>, op, alpha| {
            let mut req = parse(&wire(op, 7, NIF_ICON.0, "")).unwrap();
            req.hicon = 1;
            apply(list, &req, |_| Some(Pixels { w: 1, h: 1, bgra: vec![0, 0, 0, alpha] }), drop)
        };
        send(&mut list, ADD, 0);
        assert!(!list[0].available());
        send(&mut list, MODIFY, 255);
        assert!(list[0].available());
        assert_eq!(send(&mut list, MODIFY, 0), Some(false));
        assert_eq!(list[0].image.as_ref().unwrap().bgra[3], 255);
        assert_eq!(send(&mut list, MODIFY, 210), Some(true));
        send(&mut list, DELETE, 0);
        assert!(list.is_empty());
    }

    fn pixel(n: u8) -> Option<Pixels> {
        let mut bgra = [n, n, n, if n == 0 { 0 } else { 255 }].repeat(16);
        if n == 1 || n == 4 {
            bgra[..16].fill(0);
        }
        Some(Pixels { w: 4, h: 4, bgra })
    }

    #[test]
    fn live_frame_returns_to_original_without_retaining_extra_pixels() {
        let mut i = Icon { art_key: Some(Arc::from("tray-art:demo")), ..Default::default() };
        let t = Instant::now();
        i.frame(pixel(1), t);
        assert!(!i.changed_frame);
        i.first_frame = None;
        i.frame(pixel(1), t);
        assert!(i.first_frame.is_some());
        i.frame(pixel(3), t);
        assert!(i.changed_frame);
        i.frame(pixel(0), t);
        assert!(i.changed_frame);
        i.frame(pixel(1), t);
        assert!(!i.changed_frame);
    }
    fn qq() -> Icon {
        Icon { pin_key: "app:qq:3".into(), hwnd: 101, uid: 3, ..Default::default() }
    }

    fn status(online: bool) -> Pixels {
        let mut bgra = [44, 44, 44, 255].repeat(24 * 24);
        bgra[..48].fill(0);
        if online {
            bgra[1200..1204].copy_from_slice(&[10, 40, 210, 255]);
            bgra[1852..1856].copy_from_slice(&[150, 220, 30, 255]);
        }
        Pixels { w: 24, h: 24, bgra }
    }

    fn pending(checks: &mut QqChecks, icons: &[Icon], time: Instant) -> Vec<(isize, u32)> {
        let mut ask = vec![];
        checks.tick(icons, time, 0, false, &mut ask);
        ask
    }

    #[test]
    fn qq_gray_registration_recovers_from_client_only() {
        let mut i = Icon { owner: 77, ..qq() };
        let mut checks = QqChecks::default();
        let t = Instant::now();
        i.frame(Some(status(false)), t);
        assert_eq!(pending(&mut checks, std::slice::from_ref(&i), t), [(101, 77)]);
        assert_eq!(i.image.as_deref(), Some(&status(false)), "a request must not paint a green badge");
        i.frame(Some(status(true)), t);
        assert_eq!(i.public_copy().image.as_deref(), Some(&status(true)));
        assert!(pending(&mut checks, &[i], t + Duration::from_secs(500)).is_empty());
    }

    #[test]
    fn qq_repeated_gray_readds_do_not_loop_and_new_activity_is_bounded() {
        let mut checks = QqChecks::default();
        let t = Instant::now();
        let mut asks = vec![];
        let mut i = Icon { owner: 77, ..qq() };
        for secs in (0..=300).step_by(2) {
            let now = t + Duration::from_secs(secs);
            i.frame(Some(status(false)), now);
            if !pending(&mut checks, std::slice::from_ref(&i), now).is_empty() {
                asks.push(secs);
                i = Icon { owner: 77, ..qq() };
            }
        }
        assert_eq!(asks, [0, 12, 58]);
        let mut ask = vec![];
        checks.tick(std::slice::from_ref(&i), t + Duration::from_secs(302), 77, true, &mut ask);
        assert_eq!(ask, [(101, 77)]);
        ask.clear();
        checks.tick(&[i], t + Duration::from_secs(362), 77, false, &mut ask);
        assert!(ask.is_empty());
    }

    #[test]
    fn qq_check_waits_for_quiet_even_between_avatar_flashes() {
        let t = Instant::now();
        let mut i = Icon { owner: 77, ..qq() };
        let mut checks = QqChecks::default();
        i.frame(Some(status(false)), t);
        for dt in [0, 2, 4, 6] {
            let now = t + Duration::from_secs(dt);
            i.frame(pixel(2), now);
            i.frame(None, now);
            assert!(!i.settle_qq(now, |_| panic!()));
            assert!(pending(&mut checks, std::slice::from_ref(&i), now).is_empty());
            assert_eq!(i.image.as_deref(), Some(&status(false)));
        }
        let now = t + Duration::from_secs(10);
        assert!(!i.settle_qq(now, |_| panic!()));
        assert_eq!(pending(&mut checks, &[i], now), [(101, 77)]);
    }

    #[test]
    fn qq_restored_colored_idle_is_also_checked_after_missing_status() {
        let t = Instant::now();
        let mut i = Icon { owner: 77, ..qq() };
        let mut checks = QqChecks::default();
        i.frame(Some(status(true)), t);
        i.frame(pixel(2), t);
        assert!(i.settle_qq(t + QUIET, |_| panic!()));
        assert_eq!(pending(&mut checks, std::slice::from_ref(&i), t + QUIET), [(101, 77)]);
        i.frame(Some(status(true)), t + QUIET);
        assert!(pending(&mut checks, &[i], t + Duration::from_secs(90)).is_empty());
    }

    #[test]
    fn qq_checks_are_per_owner_and_exclude_hidden_unrelated_and_removed_icons() {
        let t = Instant::now();
        let mut checks = QqChecks::default();
        let mut a = Icon { owner: 77, ..qq() };
        a.frame(Some(status(false)), t);
        let b = Icon { uid: 4, ..a.clone() };
        let mut c = Icon { hwnd: 102, owner: 78, pin_key: "guid:key".into(), art_key: Some(Arc::from(r"tray-art:C:\x\QQnt.Exe")), ..a.clone() };
        c.frame(Some(status(false)), t);
        let hidden = Icon { hidden: true, hwnd: 103, ..a.clone() };
        let unrelated = Icon { hwnd: 104, pin_key: "app:notqq:3".into(), art_key: Some(Arc::from(r"tray-art:C:\x\NotQQ.exe")), ..a.clone() };
        let unknown = Icon { owner: 0, hwnd: 105, ..a.clone() };
        assert_eq!(pending(&mut checks, &[a.clone(), b, c, hidden, unrelated, unknown], t), [(101, 77), (102, 78)]);
        let replacement = Icon { owner: 86, ..a };
        assert_eq!(pending(&mut checks, &[replacement], t), [(101, 86)]);
        assert!(pending(&mut checks, &[], t).is_empty());
        assert!(checks.0.is_empty());
    }

    #[test]
    fn qq_read_and_missed_final_icon() {
        let mut i = qq();
        let t = Instant::now();
        i.frame(pixel(1), t);
        i.frame(pixel(2), t);
        i.frame(pixel(0), t);
        assert_eq!(i.image.as_deref(), pixel(1).as_ref());
        assert!(i.available());
        i.frame(pixel(2), t);
        i.frame(pixel(3), t + Duration::from_secs(2));
        assert!(!i.settle_qq(t + QUIET, |_| None));
        assert_eq!(i.image.as_deref(), pixel(3).as_ref());
        assert!(i.settle_qq(t + QUIET * 2, |_| None));
        assert_eq!(i.image.as_deref(), pixel(1).as_ref());
        assert!(!i.settle_qq(t + QUIET * 3, |_| None));
        i.frame(None, t);
        i.frame(pixel(2), t);
        i.frame(pixel(1), t);
        assert!(!i.settle_qq(t + QUIET, |_| None));
        assert_eq!(i.image.as_deref(), pixel(1).as_ref());
    }

    #[test]
    fn qq_temporary_windows_icons_are_snapshotted_before_release() {
        let mut list = vec![qq()];
        let mut r = parse(&wire(MODIFY, 3, NIF_ICON.0, "")).unwrap();
        r.hwnd = 101;
        for n in [42u8, 160, 0, 160, 42] {
            let mask = [if n == 0 { 255 } else { 0 }; 32];
            let mut rgba = [n, n, n, if n == 0 { 0 } else { 255 }].repeat(16 * 16);
            if n == 42 {
                rgba[128..384].fill(0);
            }
            let h = unsafe { CreateIcon(None, 16, 16, 1, 32, mask.as_ptr(), rgba.as_ptr()) }.unwrap();
            r.hicon = h.0 as isize;
            let changed = apply(&mut list, &r, |i| image::from_hicon(HICON(i as _)), drop);
            unsafe { DestroyIcon(h) }.unwrap();
            assert_eq!(changed, Some(true));
            assert_eq!(list[0].image.as_ref().unwrap().bgra[0], if n == 0 { 42 } else { n });
        }
    }

    #[test]
    fn qq_status_and_other_clients_are_independent() {
        let t = Instant::now();
        let mut a = qq();
        let mut b = qq();
        let mut c = Icon { pin_key: "app:other:3".into(), ..Default::default() };
        for i in [&mut a, &mut b, &mut c] {
            i.frame(pixel(1), t);
            i.frame(pixel(2), t);
        }
        a.frame(None, t);
        a.frame(pixel(4), t);
        assert!(!a.settle_qq(t + QUIET, |_| None));
        for i in [&mut a, &mut b, &mut c] {
            i.frame(pixel(0), t + QUIET);
        }
        assert_eq!(a.image.as_deref(), pixel(4).as_ref());
        assert_eq!(b.image.as_deref(), pixel(1).as_ref());
        assert_eq!(c.image.as_deref(), pixel(2).as_ref());
    }

    #[test]
    fn qq_almost_opaque_status_after_a_flash_is_authoritative() {
        let mut i = qq();
        let t = Instant::now();
        i.frame(pixel(1), t);
        i.frame(pixel(2), t);
        let mut masked = pixel(3).unwrap();
        masked.bgra[3] = 0;
        i.frame(Some(masked.clone()), t);
        assert!(!i.settle_qq(t + QUIET, |_| None));
        assert_eq!(i.image.as_deref(), Some(&masked));
        i.frame(pixel(2), t + QUIET);
        i.frame(None, t + QUIET);
        assert_eq!(i.image.as_deref(), Some(&masked));
    }

    #[test]
    fn qq_first_avatar_no_fallback_preserves_slot_until_retry_or_restore() {
        let t = Instant::now();
        for hidden in [false, true] {
            let mut i = qq();
            i.frame(pixel(2), t);
            i.hidden = hidden;
            assert!(!i.settle_qq(t + QUIET, |_| None));
            assert_eq!(i.image.as_deref(), pixel(2).as_ref());
            assert_eq!(i.available(), !hidden);
            assert!(!i.settle_qq(t + QUIET, |_| panic!("busy retry")));
            i.frame(pixel(3), t + QUIET);
            assert!(i.qq.as_ref().unwrap().idle.is_none());
            assert_eq!(i.settle_qq(t + QUIET * 2, |_| pixel(1).map(Arc::new)), !hidden);
            i.hidden = false;
            assert!(i.available());
            assert_eq!(i.image.as_deref(), pixel(1).as_ref());
            i.frame(pixel(4), t + QUIET * 3);
            assert!(!i.settle_qq(t + QUIET * 4, |_| panic!("stale timer")));
            assert_eq!(i.image.as_deref(), pixel(4).as_ref());
        }
    }

    #[test]
    fn qq_unknown_owner_uses_shared_windows_icon() {
        let mut i = qq();
        i.hwnd = 0;
        let t = Instant::now();
        i.frame(pixel(2), t);
        assert!(i.settle_qq(t + QUIET, qq_fallback));
        assert!(i.available());
        assert_ne!(i.image.as_deref(), pixel(2).as_ref());
        assert!(i.qq.is_none());
    }

    #[test]
    fn qq_missing_blank_first_avatar_hidden_and_duplicate_add() {
        let t = Instant::now();
        let mut i = qq();
        i.frame(pixel(2), t);
        assert!(snapshot(&[i.clone()])[0].qq.is_none());
        assert!(i.settle_qq(t + QUIET, |_| pixel(1).map(Arc::new)));
        assert_eq!(i.image.as_deref(), pixel(1).as_ref());
        i.frame(pixel(2), t);
        assert!(i.settle_qq(t + QUIET, |_| panic!("already have the idle icon")));
        assert_eq!(i.image.as_deref(), pixel(1).as_ref());
        i.hidden = true;
        i.frame(pixel(2), t);
        assert!(!i.settle_qq(t + QUIET, |_| None));
        assert_eq!(i.image.as_deref(), pixel(1).as_ref());
        i.hidden = false;
        i.frame(pixel(2), t);
        let mut icons = vec![i];
        let mut r = parse(&wire(ADD, 3, NIF_TIP.0, "new")).unwrap();
        r.hwnd = 101;
        assert_eq!(apply(&mut icons, &r, |_| None, drop), Some(true));
        assert!(icons[0].qq.is_none() && icons[0].image.is_none());
        assert_eq!(icons.len(), 1);
    }

    #[test]
    fn qq_wire_null_invalid_hide_delete_and_readd() {
        let mut icons = vec![qq()];
        let mut r = parse(&wire(MODIFY, 3, NIF_ICON.0, "")).unwrap();
        r.hwnd = 101;
        let mut send = |r: &Request| apply(&mut icons, r, |n| if n == 9 { None } else { pixel(n as u8) }, drop);
        r.hicon = 1;
        assert_eq!(send(&r), Some(true));
        r.hicon = 2;
        assert_eq!(send(&r), Some(true));
        assert_eq!(send(&r), Some(false));
        r.hicon = 9;
        assert_eq!(send(&r), Some(false));
        r.hicon = 0;
        assert_eq!(send(&r), Some(true));
        r.flags = NIF_STATE.0;
        r.mask = NIS_HIDDEN.0;
        r.state = NIS_HIDDEN.0;
        assert_eq!(send(&r), Some(true));
        assert!(!icons[0].available());
        r.what = DELETE;
        apply(&mut icons, &r, |_| None, drop);
        assert!(icons.is_empty());
        icons.push(qq());
        r.what = ADD;
        r.flags = NIF_ICON.0;
        r.hicon = 4;
        apply(&mut icons, &r, |_| pixel(4), drop);
        icons[0].frame(None, Instant::now());
        assert_eq!(icons[0].image.as_deref(), pixel(4).as_ref());
    }

    #[test]
    fn explorer_can_accept_an_update_we_missed() {
        let mut icons = vec![];
        let r = parse(&wire(MODIFY, 2, NIF_TIP.0, "temporary")).unwrap();
        assert_eq!(apply(&mut icons, &r, |_| None, drop), None);
        assert!(icons.is_empty());
        for (local, shell, result) in [(0, 0, 0), (0, 1, 1), (1, 0, 1), (1, 1, 1)] {
            assert_eq!(tray_reply(LRESULT(local), LRESULT(shell)), LRESULT(result));
        }
    }
    #[test]
    fn tray_recovery_is_bounded_and_respects_hidden_and_reused_windows() {
        let mut recovery = TrayRecovery::default();
        let now = Instant::now();
        let h = 42;
        let pid = std::process::id() + 1;
        let mut icon = Icon { hwnd: h, owner: pid, hidden: true, ..Default::default() };
        assert!(!recovery.missing(h, pid, std::slice::from_ref(&icon), now));
        icon.hidden = false;
        icon.image = pixel(50).map(Arc::new);
        assert!(!recovery.missing(h, pid, std::slice::from_ref(&icon), now));
        assert!(!recovery.missing(h, 0, &[], now));
        assert!(recovery.missing(h, pid, &[], now));
        assert!(!recovery.missing(h, pid, &[], now + Duration::from_secs(59)));
        assert!(recovery.missing(h, pid + 1, &[icon], now + Duration::from_secs(59)));
        assert!(recovery.missing(h, pid, &[], now + Duration::from_secs(61)));
    }
    #[test]
    fn preview5_tray_protocol_changes_reach_the_click_target() {
        let mut list = vec![];
        let add = parse(&wire(ADD, 7, NIF_MESSAGE.0, "")).unwrap();
        let mut set = parse(&wire(SETVERSION, 7, 0, "")).unwrap();
        set.version = 4;
        apply(&mut list, &add, |_| None, drop);
        assert_eq!(apply(&mut list, &set, |_| None, drop), Some(true));
        assert_eq!(snapshot(&list)[0].version, 4);
        assert_eq!(apply(&mut list, &set, |_| None, drop), Some(false));
        assert_eq!(apply(&mut list, &add, |_| None, drop), Some(true));
        assert_eq!(snapshot(&list)[0].version, 0);
    }
    #[test]
    fn preview5_ignore_unused_tray_text() {
        let mut bytes = wire(MODIFY, 7, NIF_ICON.0, "unused");
        bytes[8 + 288] = 65;
        bytes[8 + 804] = 66;
        let r = parse(&bytes).unwrap();
        assert!(r.tip.is_empty() && r.info.is_empty() && r.title.is_empty());
        bytes[8 + 12..8 + 16].copy_from_slice(&(NIF_TIP.0 | NIF_INFO.0).to_le_bytes());
        let r = parse(&bytes).unwrap();
        assert_eq!((r.tip.as_str(), r.info.as_str(), r.title.as_str()), ("unused", "A", "B"));
    }
    #[test]
    fn life_of_an_icon() {
        let mut l = vec![];
        let go = |l: &mut Vec<Icon>, b: Vec<u8>| apply(l, &parse(&b).unwrap(), |_| None, drop);
        assert_eq!(go(&mut l, wire(MODIFY, 7, 5, "x")), None, "changing an unknown icon fails");
        assert_eq!(go(&mut l, wire(ADD, 7, 5, "Zażółć")), Some(true));
        assert_eq!((l[0].tip.as_str(), l[0].hwnd, l[0].callback), ("Zażółć", -256, 1234));
        assert_eq!(go(&mut l, wire(MODIFY, 7, 4, "Zażółć")), Some(false), "same tip, nothing to redraw");
        assert_eq!(go(&mut l, wire(DELETE, 7, 0, "")), Some(true));
        assert!(l.is_empty());
    }
    /// As Proton VPN does it: the window comes with the icon and is left out afterwards.
    #[test]
    fn an_icon_named_by_guid_keeps_its_window() {
        let named = |what: u32, window: u32, state: u32| {
            let mut b = wire(what, 0, NIF_GUID.0 | NIF_STATE.0, "");
            let mut put = |at: usize, v: u32| b[8 + at..][..4].copy_from_slice(&v.to_le_bytes());
            put(4, window);
            put(280, state);
            put(284, NIS_HIDDEN.0);
            put(936, 0x5048_7227);
            b
        };
        let mut l = vec![];
        let go = |l: &mut Vec<Icon>, b: Vec<u8>| apply(l, &parse(&b).unwrap(), |_| None, drop);
        assert_eq!(go(&mut l, named(ADD, 67296, NIS_HIDDEN.0)), Some(true));
        let key = l[0].pin_key.clone();
        assert_eq!(go(&mut l, named(MODIFY, 0, 0)), Some(true), "it comes out of hiding");
        assert_eq!((l.len(), l[0].hwnd, l[0].hidden), (1, 67296, false));
        go(&mut l, named(DELETE, 67296, 0));
        go(&mut l, named(ADD, 72951, 0));
        assert_eq!(l[0].pin_key, key);
    }
    #[test]
    fn ask_once_for_an_icon_that_went_to_explorer() {
        let mut restart = Restart { bar: 10, ..Default::default() };
        let owner = |h| if h == 42 { 7 } else { 0 };
        let icon = Icon { hwnd: 42, guid: 123, image: Some(Pixels { w: 1, h: 1, bgra: vec![0; 4] }.into()), ..Default::default() };
        let mut list = vec![icon.clone()];
        let mut delete = parse(&wire(DELETE, 0, NIF_GUID.0, "")).unwrap();
        delete.hwnd = 0;
        delete.guid = 123;
        // The old bar is gone, but we haven't had a timer tick yet.
        assert_eq!(apply(&mut list, &delete, |_| None, |i| restart.remember(&i, owner)), Some(true));
        assert!(list.is_empty());
        assert_eq!(restart.removed.len(), 1);
        assert!(restart.tick(0, true, &list, owner).is_empty());
        assert!(restart.tick(0, true, &list, owner).is_empty());
        assert!(restart.tick(11, false, &list, owner).is_empty());
        restart.remember(&Icon { guid: 456, ..icon }, owner);
        assert!(restart.tick(12, false, &list, owner).is_empty());
        assert!(restart.tick(12, true, &list, owner).is_empty());
        assert_eq!(restart.tick(12, true, &list, owner), [(42, 7)], "one message even for two icons");
        assert!(restart.tick(12, true, &list, owner).is_empty());
    }
    #[test]
    fn skip_normal_deletes_returned_icons_and_reused_windows() {
        let mut restart = Restart { bar: 10, ..Default::default() };
        let icon = Icon { hwnd: 42, guid: 123, image: Some(Pixels { w: 1, h: 1, bgra: vec![0; 4] }.into()), ..Default::default() };
        restart.remember(&icon, |_| 7);
        assert!(restart.removed.is_empty(), "old taskbar still alive");
        let owner = |h| if h == 10 { 0 } else { 7 };
        restart.remember(&icon, owner);
        restart.remember(&Icon { hwnd: 43, guid: 0, ..icon.clone() }, owner);
        assert_eq!(restart.removed.len(), 2);
        let list = [Icon { hwnd: 44, ..icon }];
        for _ in 0..3 {
            assert!(restart.tick(11, true, &list, |h| if h == 43 { 8 } else { 7 }).is_empty());
        }
        assert!(restart.removed.is_empty());
    }
    #[test]
    fn a_program_learns_where_its_icon_was_clicked() {
        let ask = |what: u32, window: u32, uid: u32, guid: u128| {
            let mut b: Vec<u8> = [0x3475_3423, what, 40, 0, window, uid].iter().flat_map(|v: &u32| v.to_le_bytes()).collect();
            b.extend(guid.to_le_bytes());
            b
        };
        // On a screen to the left of the main one.
        let mut i = Clicked { hwnd: -256, uid: 7, guid: 0, place: RECT { left: -300, top: 1030, right: -268, bottom: 1062 } };
        let pair = |v: Option<isize>| v.map(|v| (v as i16, (v >> 16) as i16));
        assert_eq!(pair(whereabouts(&ask(1, 0xFFFF_FF00, 7, 0), &i)), Some((-300, 1030)));
        assert_eq!(pair(whereabouts(&ask(2, 0xFFFF_FF00, 7, 0), &i)), Some((32, 32)), "the size and not the other corner");
        assert_eq!(whereabouts(&ask(1, 0xFFFF_FF00, 8, 0), &i), None, "another icon");
        assert_eq!(whereabouts(&ask(1, 0, 0, 5), &i), None);
        i.guid = 5;
        assert_eq!(pair(whereabouts(&ask(1, 0, 0, 5), &i)), Some((-300, 1030)));
        assert_eq!(whereabouts(&ask(1, 0, 0, 5)[..30], &i), None);
        assert_eq!(whereabouts(&[], &i), None);
    }
    #[test]
    fn rubbish_is_refused() {
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&[1; 40]), None);
        assert!(parse(&wire(ADD, 1, 0, "a")[..40]).is_some_and(|r| r.tip.is_empty()));
    }
    #[test]
    fn appbar_wire_layout_matches_windows() {
        assert_eq!(size_of::<AppBarDataV2>(), 40);
        assert_eq!(size_of::<AppBarMsg>(), 64);
        assert_eq!(std::mem::offset_of!(AppBarDataV2, rect), 16);
        assert_eq!(std::mem::offset_of!(AppBarMsg, message), 40);
        assert_eq!(std::mem::offset_of!(AppBarMsg, shared), 48);
        assert_eq!(std::mem::offset_of!(AppBarMsg, source_pid), 56);
        let mut msg =
            AppBarMsg { data: AppBarDataV2 { size: 40, hwnd: 1, callback: 0, edge: 3, rect: RECT::default(), param: 0 }, message: ABM_SETPOS, _pad0: 0, shared: 0x1234, source_pid: 42, _pad1: 0 };
        assert!(appbar_needs_remarshal(64, &msg));
        assert!(!appbar_needs_remarshal(32, &msg));
        msg.shared = 0;
        assert!(!appbar_needs_remarshal(64, &msg));
        msg.shared = 0x1234;
        msg.data.size = 48;
        assert!(!appbar_needs_remarshal(64, &msg));
    }
}
