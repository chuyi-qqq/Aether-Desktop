//! Per-user folder verbs. Read on demand. Never edit another manager's command or taskmgr.
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::{
    Foundation::*,
    Storage::FileSystem::{CommitTransaction, CreateTransaction, RollbackTransaction},
    System::Registry::*,
    UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST},
};

const ROOT: &str = r"Software\Classes";
const ITEMS: [&str; 3] = ["Directory", "Drive", r"CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}"];
const VERB: &str = "AetherDesktop.Files";
const TASK: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe";
const CONFLICT: &str = "已有其他文件管理器，请先在原软件中恢复 Windows";
const MISMATCH: &str = "关联由其他程序或另一版本管理，已保留原设置";
type R<T> = Result<T, &'static str>;
#[derive(Clone, Debug)]
pub struct Status {
    pub arke: bool,
    pub argus: bool,
    pub owns: bool,
    pub detail: String,
    pub task: String,
    pub can_enable: bool,
}
impl Default for Status {
    fn default() -> Self {
        Self { arke: false, argus: false, owns: false, detail: "Windows 资源管理器".into(), task: "保留 Windows 原生入口".into(), can_enable: true }
    }
}
impl Status {
    pub fn folder_label(&self) -> String {
        if self.owns {
            "当前用户 · 关闭时恢复接管前的打开方式"
        } else if self.can_enable {
            "按上方选择打开本地目录，仅影响当前账户"
        } else {
            "检测到已有设置，不会覆盖其他程序"
        }
        .into()
    }
}
#[derive(Debug, PartialEq, Clone)]
enum Owner {
    Free(Option<String>),
    Here(String),
    Detached,
    Legacy,
    Busy(&'static str),
}
fn classify(default: Option<String>, other: Option<String>, verb: Option<String>, cmd: Option<String>, prior: Option<String>, wanted: &str) -> Owner {
    if verb.as_deref() == Some("在 Aether 文件中打开") && matches!(prior.as_deref(), Some("absent" | "empty" | "open" | "none")) {
        if cmd.as_deref() == Some(wanted) {
            return if default.as_deref() == Some(VERB) { Owner::Here(prior.unwrap()) } else { Owner::Detached };
        }
        if cmd.is_some() {
            return Owner::Legacy;
        }
    }
    if verb.is_some() || cmd.is_some() || prior.is_some() {
        return Owner::Busy(MISMATCH);
    }
    if let Some(v) = other {
        return Owner::Busy(if v.to_ascii_lowercase().contains("arke.exe") { "当前由 Arke 管理，请先在 Arke 中关闭接管" } else { CONFLICT });
    }
    match default.as_deref() {
        None | Some("" | "open" | "none") => Owner::Free(default),
        _ => Owner::Busy(CONFLICT),
    }
}

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}
struct Tx(HANDLE);
impl Drop for Tx {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
const FAIL: &str = "Windows 未完成变更，请检查权限后重新检查";
struct Keys {
    tx: Option<Tx>,
}
impl Keys {
    fn begin() -> R<Self> {
        let h = unsafe { CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 6000, PCWSTR::null()) }.map_err(|_| FAIL)?;
        Ok(Self { tx: Some(Tx(h)) })
    }
    fn open(&self, root: HKEY, path: &str) -> R<Option<Key>> {
        let mut h = HKEY::default();
        let p = HSTRING::from(path);
        let code = unsafe {
            if let Some(t) = &self.tx {
                RegOpenKeyTransactedW(root, &p, None, KEY_READ, &mut h, t.0, None)
            } else {
                RegOpenKeyExW(root, &p, None, KEY_READ, &mut h)
            }
        };
        match code {
            ERROR_SUCCESS => Ok(Some(Key(h))),
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(None),
            _ => Err(FAIL),
        }
    }
    fn get(&self, root: HKEY, path: &str, name: &str) -> R<Option<String>> {
        let Some(k) = self.open(root, path)? else { return Ok(None) };
        let mut value = vec![0u16; 8192];
        let mut size = (value.len() * 2) as u32;
        let mut kind = REG_NONE;
        let e = unsafe { RegQueryValueExW(k.0, &HSTRING::from(name), None, Some(&mut kind), Some(value.as_mut_ptr().cast()), Some(&mut size)) };
        if e == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if e != ERROR_SUCCESS || kind != REG_SZ || !size.is_multiple_of(2) || size as usize > value.len() * 2 {
            return Err(MISMATCH);
        }
        value.truncate(size as usize / 2);
        if value.last() == Some(&0) {
            value.pop();
        }
        if value.contains(&0) {
            return Err(MISMATCH);
        }
        String::from_utf16(&value).map(Some).map_err(|_| MISMATCH)
    }
    fn set(&self, path: &str, name: &str, v: Option<&str>) -> R<()> {
        let htx = self.tx.as_ref().ok_or(FAIL)?.0;
        let mut h = HKEY::default();
        let code =
            unsafe { RegCreateKeyTransactedW(HKEY_CURRENT_USER, &HSTRING::from(path), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_QUERY_VALUE | KEY_SET_VALUE, None, &mut h, None, htx, None) };
        if code != ERROR_SUCCESS {
            return Err(FAIL);
        }
        let key = Key(h);
        let n = HSTRING::from(name);
        let code = unsafe {
            if let Some(v) = v {
                let data: Vec<u8> = v.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
                RegSetValueExW(key.0, &n, None, REG_SZ, Some(&data))
            } else {
                RegDeleteValueW(key.0, &n)
            }
        };
        if code == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(FAIL)
        }
    }
    fn remove_empty(&self, path: &str) -> R<()> {
        let Some(k) = self.open(HKEY_CURRENT_USER, path)? else { return Ok(()) };
        let (mut sub, mut val) = (0, 0);
        let e = unsafe { RegQueryInfoKeyW(k.0, None, None, None, Some(&mut sub), None, None, Some(&mut val), None, None, None, None) };
        if e != ERROR_SUCCESS || sub != 0 || val != 0 {
            return Err(MISMATCH);
        }
        drop(k);
        let e = unsafe { RegDeleteKeyTransactedW(HKEY_CURRENT_USER, &HSTRING::from(path), 0, None, self.tx.as_ref().ok_or(FAIL)?.0, None) };
        if e != ERROR_SUCCESS {
            return Err(FAIL);
        }
        Ok(())
    }
}
fn command(exe: &str, pc: bool) -> String {
    if pc {
        format!(r#""{exe}" --files"#)
    } else {
        format!(r#""{exe}" --folder "%1\.""#)
    }
}
fn examine(k: &Keys, base: &str, cmd: &str) -> R<Owner> {
    let hk = HKEY_CURRENT_USER;
    let verb = format!(r"{base}\{VERB}");
    let default = k.get(hk, base, "")?;
    let other = k.get(hk, &format!(r"{base}\open\command"), "")?;
    let owner = classify(default, other, k.get(hk, &verb, "")?, k.get(hk, &format!(r"{verb}\command"), "")?, k.get(hk, &verb, "Previous")?, cmd);
    if matches!(owner, Owner::Free(_)) && (k.open(hk, &verb)?.is_some() || k.open(hk, &format!(r"{base}\open\command"))?.is_some()) {
        return Ok(Owner::Busy(CONFLICT));
    }
    Ok(owner)
}
fn inspect(k: &Keys, root: &str, exe: &str) -> R<Vec<(String, String, Owner)>> {
    ITEMS
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let base = format!(r"{root}\{id}\shell");
            let cmd = command(exe, i == 2);
            let state = examine(k, &base, &cmd)?;
            Ok((base, cmd, state))
        })
        .collect()
}
fn exe() -> R<String> {
    std::env::current_exe().ok().and_then(|p| p.into_os_string().into_string().ok()).filter(|s| !s.contains(['%', '"']) && s.len() < 4000).ok_or("请在普通本地路径中运行 Aether")
}
pub fn read() -> Status {
    let k = Keys { tx: None };
    let task = match k.get(HKEY_LOCAL_MACHINE, TASK, "Debugger") {
        Ok(None) => "系统入口未被替换".into(),
        Ok(Some(v)) if v.to_ascii_lowercase().contains("argus") => "系统入口由 Argus 管理，请在该软件中恢复".into(),
        _ => "系统入口已有配置，Aether 将保留它".into(),
    };
    let mut st = Status { task, arke: crate::manager::installed(crate::manager::Kind::Files).is_some(), argus: crate::manager::installed(crate::manager::Kind::Tasks).is_some(), ..Default::default() };
    match exe().and_then(|p| inspect(&k, ROOT, &p)) {
        Err(s) => {
            st.detail = s.into();
            st.can_enable = false;
        }
        Ok(rows) => {
            let n = rows.iter().filter(|r| matches!(r.2, Owner::Here(_))).count();
            let detached = rows.iter().any(|r| r.2 == Owner::Detached);
            let legacy = rows.iter().any(|r| r.2 == Owner::Legacy);
            st.owns = n > 0 || detached;
            st.can_enable = rows.iter().all(|r| matches!(r.2, Owner::Free(_)));
            st.detail = if n == 3 {
                "Aether 转交 · 三个入口均已接管"
            } else if detached {
                "有当前副本的残留项，关闭只清理本副本，保留其他默认入口"
            } else if legacy && n == 0 {
                "存在其他版本的关联，请在原路径运行旧版并恢复关联"
            } else if n > 0 {
                "部分关联已变化，关闭只会还原本程序的入口"
            } else {
                rows.iter().find_map(|r| if let Owner::Busy(s) = r.2 { Some(s) } else { None }).unwrap_or("可接管 · 未检测到其他管理器")
            }
            .into();
        }
    }
    st
}
fn transfer(k: &Keys, root: &str, path: &str, on: bool) -> R<()> {
    let rows = inspect(k, root, path)?;
    if on && rows.iter().any(|r| !matches!(r.2, Owner::Free(_))) {
        return Err(CONFLICT);
    }
    for (base, cmd, owner) in rows {
        let verb = format!(r"{base}\{VERB}");
        let run = format!(r"{verb}\command");
        match owner {
            Owner::Free(default) if on => {
                let prior = match default.as_deref() {
                    None => "absent",
                    Some("") => "empty",
                    Some("open") => "open",
                    Some("none") => "none",
                    _ => return Err(CONFLICT),
                };
                k.set(&verb, "Previous", Some(prior))?;
                k.set(&verb, "", Some("在 Aether 文件中打开"))?;
                k.set(&run, "", Some(&cmd))?;
                k.set(&base, "", Some(VERB))?;
                if !matches!(examine(k, &base, &cmd)?, Owner::Here(_)) {
                    return Err(FAIL);
                }
            }
            Owner::Here(_) | Owner::Detached if !on => {
                if let Owner::Here(prior) = owner {
                    k.set(
                        &base,
                        "",
                        match prior.as_str() {
                            "absent" => None,
                            "empty" => Some(""),
                            "open" => Some("open"),
                            "none" => Some("none"),
                            _ => return Err(MISMATCH),
                        },
                    )?;
                }
                k.set(&run, "", None)?;
                k.remove_empty(&run)?;
                k.set(&verb, "Previous", None)?;
                k.set(&verb, "", None)?;
                k.remove_empty(&verb)?;
            }
            _ => {}
        }
    }
    Ok(())
}
fn apply(on: bool) -> R<()> {
    let path = exe()?;
    let k = Keys::begin()?;
    let t = k.tx.as_ref().ok_or(FAIL)?.0;
    if let Err(e) = transfer(&k, ROOT, &path, on) {
        unsafe {
            let _ = RollbackTransaction(t);
        }
        return Err(e);
    }
    unsafe {
        CommitTransaction(t).map_err(|_| FAIL)?;
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
    Ok(())
}
pub fn change(before: &Status) -> Status {
    let now = read();
    if before.owns != now.owns || (!now.owns && !now.can_enable) {
        return now;
    }
    let done = apply(!now.owns);
    let mut after = read();
    if let Err(e) = done {
        after.detail = e.into()
    }
    after
}
fn restore_checked(strict: bool) -> R<()> {
    let check = || inspect(&Keys { tx: None }, ROOT, &exe()?);
    if check()?.iter().any(|r| matches!(r.2, Owner::Here(_) | Owner::Detached)) {
        apply(false)?;
    }
    for (_, _, owner) in check()? {
        match owner {
            Owner::Here(_) | Owner::Detached | Owner::Busy(MISMATCH) => return Err(MISMATCH),
            Owner::Legacy if strict => return Err(MISMATCH),
            _ => {}
        }
    }
    Ok(())
}
pub fn restore_owned() -> bool {
    restore_checked(false).is_ok()
}
pub fn restore() -> bool {
    restore_checked(true).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protect_existing_and_changed_defaults() {
        let own = |cmd: &str| classify(Some(VERB.into()), None, Some("在 Aether 文件中打开".into()), Some(cmd.into()), Some("open".into()), "mine");
        assert!(matches!(own("mine"), Owner::Here(_)));
        assert_eq!(own("other"), Owner::Legacy);
        for other in [Some("Arke.exe".to_owned()), None] {
            let detached = |cmd: &str| classify(Some("open".into()), other.clone(), Some("在 Aether 文件中打开".into()), Some(cmd.into()), Some("absent".into()), "mine");
            assert_eq!(detached("mine"), Owner::Detached);
            assert_eq!(detached("other"), Owner::Legacy);
        }
        assert!(matches!(classify(None, Some("Arke.exe".into()), None, None, None, "mine"), Owner::Busy(_)));
        assert!(matches!(classify(Some("other".into()), None, None, None, None, "mine"), Owner::Busy(_)));
        assert_eq!(command("E:\\My App\\Aether.exe", false), r#""E:\My App\Aether.exe" --folder "%1\.""#);
    }
    #[test]
    #[ignore = "uses an uncommitted sandbox transaction outside Classes"]
    fn transaction_roundtrip() {
        let k = Keys::begin().unwrap();
        let tx = k.tx.as_ref().unwrap().0;
        let root = format!(r"Software\Aether-Transient-Test-{}-{}", std::process::id(), smooth_platform::util::now());
        let path = r"D:\Sample Files\Demo.exe";
        assert!(k.open(HKEY_CURRENT_USER, &root).unwrap().is_none());
        let base = format!(r"{root}\Directory\shell");
        k.set(&base, "", Some("open")).unwrap();
        transfer(&k, &root, path, true).unwrap();
        assert!(inspect(&k, &root, path).unwrap().iter().all(|r| matches!(r.2, Owner::Here(_))));
        assert!(transfer(&k, &root, path, true).is_err());
        transfer(&k, &root, path, false).unwrap();
        assert_eq!(k.get(HKEY_CURRENT_USER, &base, "").unwrap().as_deref(), Some("open"));
        assert!(inspect(&k, &root, path).unwrap().iter().all(|r| matches!(r.2, Owner::Free(_))));
        unsafe {
            RollbackTransaction(tx).unwrap();
        }
        assert!(Keys { tx: None }.open(HKEY_CURRENT_USER, &root).unwrap().is_none());
    }
}
