//! Windows device menu hosted in a separate STA. No shell extension runs on the Dock thread.
use std::{cell::RefCell, process::Command};
use windows::{
    core::*,
    Win32::{
        Devices::Properties::DEVPKEY_Device_ContainerId,
        Foundation::*,
        System::{
            LibraryLoader::GetModuleHandleW,
            Ole::{OleInitialize, OleUninitialize},
        },
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

fn in_folder() -> Result<Vec<(GUID, IShellItem2)>> {
    unsafe {
        let folder: IShellItem = SHCreateItemFromParsingName(w!("shell:::{A8A91A66-3A7D-4424-8D24-04E180695C7A}"), None)?;
        let all: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let key = PROPERTYKEY { fmtid: DEVPKEY_Device_ContainerId.fmtid, pid: DEVPKEY_Device_ContainerId.pid };
        let mut out = vec![];
        for _ in 0..1024 {
            let mut cell = [None];
            let mut n = 0;
            all.Next(&mut cell, Some(&mut n))?;
            if n == 0 {
                break;
            }
            let Some(item) = cell[0].take().and_then(|s| s.cast::<IShellItem2>().ok()) else { continue };
            if let Ok(id) = item.GetCLSID(&key) {
                if id != GUID::zeroed() {
                    out.push((id, item));
                }
            }
        }
        Ok(out)
    }
}
struct Popup(HMENU);
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.0);
        }
    }
}
fn system_menu(item: &IShellItem2) -> Result<(IContextMenu, Popup)> {
    unsafe {
        let menu: IContextMenu = item.BindToHandler(None, &BHID_SFUIObject)?;
        query(menu)
    }
}
fn query(menu: IContextMenu) -> Result<(IContextMenu, Popup)> {
    unsafe {
        let popup = Popup(CreatePopupMenu()?);
        menu.QueryContextMenu(popup.0, 0, 1, 0x6000, CMF_NORMAL).ok()?;
        if GetMenuItemCount(Some(popup.0)) < 1 {
            return Err(E_FAIL.into());
        }
        Ok((menu, popup))
    }
}

// Don't put equipment identifiers in command lines, files, or logs.
const DEVICE: &str = "AETHER_MENU_CONTAINER";
const ENDPOINT: &str = "AETHER_MENU_ENDPOINT";
pub fn launch(id: GUID, endpoint: Option<&str>, x: i32, y: i32) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let Ok(child) = Command::new(exe).args(["--device-options", &x.to_string(), &y.to_string()]).env(DEVICE, format!("{:032x}", id.to_u128())).env(ENDPOINT, endpoint.unwrap_or("")).spawn() else {
        return false;
    };
    unsafe {
        let _ = AllowSetForegroundWindow(child.id());
    }
    true
}

// Shell endpoint IDs of the form {0.0.0.00000000}.{GUID} only.
pub fn sound_properties(id: &str) -> Option<String> {
    let guid = id.strip_prefix("{0.0.0.00000000}.{")?.strip_suffix('}')?;
    if guid.len() != 36 || !guid.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() }) {
        return None;
    }
    Some(format!("ms-settings:sound-properties?endpointId={id}"))
}

thread_local! {static HANDLER: RefCell<Option<IContextMenu>> = const { RefCell::new(None) };}

unsafe extern "system" fn owner(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if matches!(msg, WM_DRAWITEM | WM_MEASUREITEM | WM_INITMENUPOPUP | WM_MENUCHAR) {
            if let Some(menu) = HANDLER.with(|m| m.borrow().clone()) {
                let mut result = LRESULT(0);
                if let Ok(m) = menu.cast::<IContextMenu3>() {
                    if m.HandleMenuMsg2(msg, w, l, Some(&mut result)).is_ok() {
                        return result;
                    }
                } else if let Ok(m) = menu.cast::<IContextMenu2>() {
                    if m.HandleMenuMsg(msg, w, l).is_ok() {
                        return LRESULT(1);
                    }
                }
            }
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}

const BLUETOOTH: i32 = 0x6501;
const SOUND: i32 = 0x6502;
const PROPERTIES: i32 = 0x6503;
fn options(id: GUID, sound: bool) -> Result<(Option<IContextMenu>, Popup)> {
    let native = in_folder().ok().and_then(|all| all.into_iter().find(|(k, _)| *k == id)).and_then(|(_, item)| system_menu(&item).ok());
    unsafe {
        let (menu, popup) = match native {
            Some((menu, p)) => {
                AppendMenuW(p.0, MF_SEPARATOR, 0, None)?;
                (Some(menu), p)
            }
            None => (None, Popup(CreatePopupMenu()?)),
        };
        if sound {
            AppendMenuW(popup.0, MF_STRING, PROPERTIES as usize, w!("此设备的声音属性"))?;
        }
        AppendMenuW(popup.0, MF_STRING, BLUETOOTH as usize, w!("管理蓝牙设备…"))?;
        AppendMenuW(popup.0, MF_STRING, SOUND as usize, w!("声音设置…"))?;
        Ok((menu, popup))
    }
}

const FILES: &str = "AETHER_MENU_FILES";
pub fn local_file(path: &str) -> bool {
    let p = std::path::Path::new(path);
    p.is_absolute()
        && matches!(p.components().next(),Some(std::path::Component::Prefix(x)) if matches!(x.kind(),std::path::Prefix::Disk(_)))
        && !path.contains(['\n', '\r', '\0'])
        && !path[2..].contains(':')
        && !p.components().any(|c| c == std::path::Component::ParentDir)
}

pub fn file_targets(paths: &[std::path::PathBuf]) -> Option<String> {
    let first = paths.first()?;
    if paths.len() > 64 || paths.iter().any(|p| p.parent() != first.parent() || p.to_str().is_none_or(|s| !local_file(s))) {
        return None;
    }
    let joined = paths.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join("\n");
    (joined.encode_utf16().count() <= 24_000).then_some(joined)
}

pub fn file_menu(paths: &[std::path::PathBuf]) -> bool {
    let Some(target) = file_targets(paths) else { return false };
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut point = POINT::default();
    if unsafe { GetCursorPos(&mut point) }.is_err() {
        return false;
    }
    let Ok(child) = Command::new(exe).args(["--file-options", &point.x.to_string(), &point.y.to_string()]).env(FILES, target).spawn() else { return false };
    unsafe {
        let _ = AllowSetForegroundWindow(child.id());
    }
    true
}

struct ItemId(*mut Common::ITEMIDLIST);
impl Drop for ItemId {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Com::CoTaskMemFree(Some(self.0.cast()));
        }
    }
}
fn shell_files(input: &str) -> Result<(IContextMenu, Popup)> {
    let paths: Vec<std::path::PathBuf> = input.split('\n').map(Into::into).collect();
    if file_targets(&paths).as_deref() != Some(input) || paths.iter().any(|p| !p.exists()) {
        return Err(E_INVALIDARG.into());
    }
    unsafe {
        if paths.len() == 1 {
            let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(paths[0].as_os_str()), None)?;
            return system_menu(&item);
        }
        let mut items = vec![];
        for p in paths {
            let mut id = std::ptr::null_mut();
            SHParseDisplayName(&HSTRING::from(p.as_os_str()), None, &mut id, 0, None)?;
            if id.is_null() {
                return Err(E_INVALIDARG.into());
            }
            items.push(ItemId(id));
        }
        let ids = items.iter().map(|p| p.0.cast_const()).collect::<Vec<_>>();
        let all = SHCreateShellItemArrayFromIDLists(&ids)?;
        query(all.BindToHandler(None, &BHID_SFUIObject)?)
    }
}

pub fn show_files(x: &str, y: &str) {
    let (Ok(items), Ok(x), Ok(y)) = (std::env::var(FILES), x.parse::<i32>(), y.parse::<i32>()) else { return };
    if std::env::var_os("AETHER_TEST").is_some() || crate::gaming::busy_at_launch() {
        return;
    }
    unsafe {
        if OleInitialize(None).is_err() {
            return;
        }
        let result = shell_files(&items).and_then(|(menu, pop)| track(Some(menu), pop, None, x, y));
        OleUninitialize();
        if result.is_err() && !crate::gaming::busy_at_launch() {
            let _ = MessageBoxW(None, w!("Windows 无法显示或执行此项目的菜单。请确认文件还在原位置。"), w!("Aether · 文件菜单"), MB_ICONINFORMATION | MB_OK);
        }
    }
}

fn track_device(id: GUID, x: i32, y: i32) -> Result<()> {
    let sound = std::env::var(ENDPOINT).ok().and_then(|s| sound_properties(&s));
    let (menu, popup) = options(id, sound.is_some())?;
    track(menu, popup, sound, x, y)
}

fn track(menu: Option<IContextMenu>, popup: Popup, sound: Option<String>, x: i32, y: i32) -> Result<()> {
    if crate::gaming::busy_at_launch() {
        return Ok(());
    }
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = w!("AetherDeviceMenuOwner");
        if RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(owner), hInstance: instance, lpszClassName: class, ..Default::default() }) == 0 {
            return Err(Error::from_thread());
        }
        let h = CreateWindowExW(WS_EX_TOOLWINDOW, class, None, WS_POPUP, x, y, 1, 1, None, None, Some(instance), None)?;
        HANDLER.with(|m| m.replace(menu.clone()));
        let _ = SetForegroundWindow(h);
        let choice = TrackPopupMenuEx(popup.0, (TPM_RETURNCMD | TPM_RIGHTBUTTON).0, x, y, h, None).0;
        HANDLER.with(|m| m.replace(None));
        let _ = PostMessageW(Some(h), WM_NULL, WPARAM(0), LPARAM(0));
        let result = match choice {
            1..=0x6000 => menu.as_ref().ok_or_else(|| Error::from(E_INVALIDARG)).and_then(|m| {
                m.InvokeCommand(&CMINVOKECOMMANDINFO {
                    cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
                    hwnd: h,
                    lpVerb: PCSTR(std::ptr::without_provenance((choice - 1) as usize)),
                    nShow: SW_SHOWNORMAL.0,
                    ..Default::default()
                })
            }),
            _ => {
                let uri = match choice {
                    BLUETOOTH => Some("ms-settings:bluetooth"),
                    SOUND => Some("ms-settings:sound"),
                    PROPERTIES => sound.as_deref(),
                    _ => None,
                };
                if let Some(uri) = uri {
                    smooth_platform::util::open(uri);
                }
                Ok(())
            }
        };
        let _ = DestroyWindow(h);
        result
    }
}

pub fn show(x: &str, y: &str) {
    let code = std::env::var(DEVICE).unwrap_or_default();
    let (Ok(id), Ok(x), Ok(y)) = (u128::from_str_radix(&code, 16), x.parse::<i32>(), y.parse::<i32>()) else { return };
    if code.len() != 32 || id == 0 || std::env::var_os("AETHER_TEST").is_some() || crate::gaming::busy_at_launch() {
        return;
    }
    unsafe {
        if OleInitialize(None).is_ok() {
            let res = track_device(GUID::from_u128(id), x, y);
            OleUninitialize();
            if res.is_ok() {
                return;
            }
        }
    }
    if !crate::gaming::busy_at_launch() {
        smooth_platform::util::open("ms-settings:bluetooth");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_platform::{audio, net};
    use std::{
        sync::{mpsc::channel, Arc},
        time::Duration,
    };
    #[test]
    fn only_local_sibling_targets() {
        assert!(file_targets(&[r"D:\a\b.txt".into(), r"D:\a\c.txt".into()]).is_some());
        assert!(file_targets(&[r"D:\a\b.txt".into(), r"D:\b\c.txt".into()]).is_none());
        for invalid in [r"\\server\folder", r"C:relative", r"D:\a\..\b", r"ms-settings:sound", r"D:\abc:x", "C:\\a\nC:\\b", ""] {
            assert!(!local_file(invalid));
        }
    }

    #[test]
    #[ignore = "query native menus on synthetic files, never invoke a verb"]
    fn file_contexts() {
        let Some(root) = std::env::var_os("AETHER_TEST_FILES") else { return };
        let dir = std::path::PathBuf::from(root).with_file_name("菜单验证");
        std::fs::create_dir_all(&dir).unwrap();
        let fixture = ["文本 1.txt", "文本 2.txt"].map(|name| dir.join(name));
        for p in &fixture {
            std::fs::File::create_new(p).unwrap();
        }
        unsafe {
            OleInitialize(None).unwrap();
        }
        for files in [std::slice::from_ref(&dir), &fixture[..1], &fixture[..]] {
            let serial = file_targets(files).unwrap();
            let (_, popup) = shell_files(&serial).unwrap();
            let count = unsafe { GetMenuItemCount(Some(popup.0)) };
            assert!(count > 0);
            eprintln!("native shell selection={} entries={count}", files.len());
        }
        unsafe {
            OleUninitialize();
        }
    }
    #[test]
    fn endpoint_is_never_a_free_form_url() {
        let id = "{0.0.0.00000000}.{aaaaaaaa-0000-1111-2222-bbbbbbbbbbbb}";
        assert!(sound_properties(id).unwrap().ends_with(id));
        for input in [format!("{id}&other=123"), "bad".into(), id.replace('a', "x"), id.replace("0.0.0", "0.0.1")] {
            assert!(sound_properties(&input).is_none());
        }
    }
    #[test]
    #[ignore = "read-only device mapping; does not invoke a verb, toggle radios or log names"]
    fn quick_controls() {
        let (tx, rx) = channel();
        let (tx2, rx2) = channel();
        let _network = net::start(Arc::new(move |n| {
            let _ = tx.send(n);
        }));
        let _audio = audio::start(Arc::new(move |s| {
            let _ = tx2.send(s);
        }));
        let n = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        let s = rx2.recv_timeout(Duration::from_secs(20)).ok().unwrap_or_default();
        unsafe {
            windows::Win32::System::Ole::OleInitialize(None).unwrap();
        }
        let all = in_folder();
        eprintln!(
            "bluetooth={:?} paired={} withIds={} endpoints={} withIds={} shell={:?}",
            n.bluetooth,
            n.devices.len(),
            n.devices.iter().filter(|d| d.container.is_some()).count(),
            s.devices.len(),
            s.devices.iter().filter(|d| d.container.is_some()).count(),
            all.as_ref().map(|a| a.len()).map_err(|e| e.code().0)
        );
        for d in &n.devices {
            if let Some(id) = d.container {
                let endpoint = s.devices.iter().find(|s| s.container == Some(id)).and_then(|x| sound_properties(&x.id));
                let (_, popup) = options(id, endpoint.is_some()).unwrap();
                let total = unsafe { GetMenuItemCount(Some(popup.0)) };
                assert!(total >= 2);
                eprintln!("soundProperties={} totalOptions={}", endpoint.is_some(), total);
            }
            let item = all.as_ref().ok().and_then(|v| v.iter().find(|x| Some(x.0) == d.container));
            let count = item.map(|x| system_menu(&x.1).map(|(_, p)| unsafe { GetMenuItemCount(Some(p.0)) }).map_err(|e| e.code().0));
            eprintln!("connected={} shellMatch={} menuItems={:?} soundMatch={}", d.connected, item.is_some(), count, d.container.is_some() && s.devices.iter().any(|s| s.container == d.container));
        }
        drop(all);
        unsafe {
            windows::Win32::System::Ole::OleUninitialize();
        }
    }
}
