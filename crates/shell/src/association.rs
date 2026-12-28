//! Read-only diagnostics. Only explicit rollback and uninstall may retire matching legacy verbs.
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
const MISMATCH: &str = "关联由其他程序或另一版本管理，已保留原设置";
type R<T> = Result<T, &'static str>;
#[derive(Clone, Debug)]
pub struct Status {
    pub arke: bool,
    pub argus: bool,
    pub arke_status: String,
    pub detail: String,
    pub task: String,
    code: i32,
}
impl Default for Status {
    fn default() -> Self {
        Self { arke: false, argus: false, arke_status: "等待检查".into(), detail: "正在检查旧版入口…".into(), task: "保留 Windows 原生入口".into(), code: 3 }
    }
}
impl Status {
    pub fn exit_code(&self) -> i32 {
        self.code
    }
}
#[derive(Debug, PartialEq, Clone)]
enum Owner {
    Clear,
    Here(String),
    Detached,
    Legacy,
    Broken,
}
fn classify(default: Option<&str>, verb: Option<&str>, cmd: Option<&str>, prior: Option<&str>, wanted: &str) -> Owner {
    let active = default.is_some_and(|v| v.eq_ignore_ascii_case(VERB));
    if verb.is_none() && cmd.is_none() && prior.is_none() && !active {
        return Owner::Clear;
    }
    match (verb, cmd, prior) {
        (Some("在 Aether 文件中打开"), Some(c), Some(p @ ("absent" | "empty" | "open" | "none"))) if !c.is_empty() => {
            if c != wanted {
                Owner::Legacy
            } else if active {
                Owner::Here(p.to_owned())
            } else {
                Owner::Detached
            }
        }
        _ => Owner::Broken,
    }
}
const WIN_E: &str = r"CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command";
const ARKE_CLASS: &str = "{8F3B6C21-4E7A-4D2B-9C5E-A1D04F7E3340}";
fn arke_verb(command: Option<&str>, delegate: Option<&str>) -> bool {
    if let Some(v) = delegate.filter(|v| !v.is_empty()) {
        return v.eq_ignore_ascii_case(ARKE_CLASS);
    }
    let Some(c) = command.map(str::trim) else { return false };
    let exe = if let Some(q) = c.strip_prefix('"') { q.split_once('"').map_or("", |v| v.0) } else { c.split_whitespace().next().unwrap_or_default() };
    std::path::Path::new(exe).file_name().is_some_and(|f| f.eq_ignore_ascii_case("arke.exe"))
}
fn arke_summary(folders: [R<bool>; 3], win: R<bool>) -> String {
    let name = if folders.iter().any(Result::is_err) {
        "未知"
    } else {
        match folders.iter().filter(|v| **v == Ok(true)).count() {
            0 => "未检测到",
            3 => "已注册",
            _ => "部分注册",
        }
    };
    let key = match win {
        Ok(true) => "已注册",
        Ok(false) => "未检测到",
        Err(_) => "未知",
    };
    format!("Arke 注册 · 文件夹 {name}  /  Win+E {key}")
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
    let label = k.get(hk, &verb, "")?;
    let run = format!(r"{verb}\command");
    let command = k.get(hk, &run, "")?;
    let prior = k.get(hk, &verb, "Previous")?;
    let owner = classify(default.as_deref(), label.as_deref(), command.as_deref(), prior.as_deref(), cmd);
    if owner == Owner::Clear && k.open(hk, &verb)?.is_some() {
        return Ok(Owner::Broken);
    }
    Ok(owner)
}
fn inspect(k: &Keys, root: &str, exe: &str) -> R<Vec<(String, Owner)>> {
    ITEMS
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let base = format!(r"{root}\{id}\shell");
            let state = examine(k, &base, &command(exe, i == 2))?;
            Ok((base, state))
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
    let probe = |suffix: &str| -> R<bool> {
        let path = format!(r"{ROOT}\{suffix}");
        Ok(arke_verb(k.get(HKEY_CURRENT_USER, &path, "")?.as_deref(), k.get(HKEY_CURRENT_USER, &path, "DelegateExecute")?.as_deref()))
    };
    let folder = ["open", "explore", "opennewwindow"].map(|v| probe(&format!(r"Folder\shell\{v}\command")));
    let win = probe(WIN_E);
    st.arke_status = arke_summary(folder, win);
    let path = exe();
    let owners = std::array::from_fn(|i| path.as_ref().ok().and_then(|p| examine(&k, &format!(r"{ROOT}\{}\shell", ITEMS[i]), &command(p, i == 2)).ok()));
    (st.detail, st.code) = legacy_summary(owners);
    if folder.iter().any(Result::is_err) || win.is_err() {
        st.code = 3;
    }
    st
}
fn legacy_summary(owners: [Option<Owner>; 3]) -> (String, i32) {
    let mut messages = Vec::new();
    let mut code = 0;
    for (label, owner) in ["目录", "磁盘", "此电脑"].into_iter().zip(owners) {
        let msg = match owner {
            Some(Owner::Clear) => continue,
            Some(Owner::Here(_)) => "本路径旧关联",
            Some(Owner::Detached) => "非默认残留",
            Some(Owner::Legacy) => "其他路径旧关联",
            Some(Owner::Broken) => {
                code = 3;
                "关联不完整"
            }
            None => {
                code = 3;
                "状态未知"
            }
        };
        messages.push(format!("{label} · {msg}"));
        if code == 0 {
            code = 2;
        }
    }
    if messages.is_empty() {
        return ("未发现 Aether 旧版关联。".into(), 0);
    }
    (format!("{}。请在原路径核对并恢复旧版关联。", messages.join("，")), code)
}
fn release(k: &Keys, root: &str, path: &str) -> R<()> {
    let rows = inspect(k, root, path)?;
    if rows.iter().any(|(_, o)| *o == Owner::Broken) {
        return Err(MISMATCH);
    }
    for (base, owner) in rows {
        let verb = format!(r"{base}\{VERB}");
        let run = format!(r"{verb}\command");
        match owner {
            Owner::Here(_) | Owner::Detached => {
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
fn apply() -> R<()> {
    let path = exe()?;
    let k = Keys::begin()?;
    let t = k.tx.as_ref().ok_or(FAIL)?.0;
    if let Err(e) = release(&k, ROOT, &path) {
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
fn restore_checked(strict: bool) -> R<()> {
    let check = || inspect(&Keys { tx: None }, ROOT, &exe()?);
    let rows = check()?;
    if rows.iter().any(|(_, o)| *o == Owner::Broken || (strict && *o == Owner::Legacy)) {
        return Err(MISMATCH);
    }
    if rows.iter().any(|(_, o)| matches!(o, Owner::Here(_) | Owner::Detached)) {
        apply()?;
    }
    if check()?.iter().any(|(_, o)| match o {
        Owner::Clear => false,
        Owner::Legacy => strict,
        _ => true,
    }) {
        return Err(MISMATCH);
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
    fn residuals_never_report_all_clear() {
        let check = |d, c| classify(d, Some("在 Aether 文件中打开"), Some(c), Some("open"), "mine");
        assert_eq!(check(Some(VERB), "mine"), Owner::Here("open".into()));
        assert_eq!(check(Some("open"), "mine"), Owner::Detached);
        assert_eq!(check(Some(VERB), "elsewhere"), Owner::Legacy);
        assert_eq!(classify(Some(VERB), None, None, None, "mine"), Owner::Broken);
        assert_eq!(classify(Some("Arke"), None, None, None, "mine"), Owner::Clear);
        assert_eq!(legacy_summary(std::array::from_fn(|_| Some(Owner::Clear))).1, 0);
        let (text, code) = legacy_summary([Some(Owner::Legacy), Some(Owner::Clear), Some(Owner::Detached)]);
        assert!(text.contains("目录") && text.contains("此电脑") && !text.contains("磁盘"));
        assert_eq!(code, 2);
        assert_eq!(legacy_summary([None, Some(Owner::Here("open".into())), Some(Owner::Clear)]).1, 3);
    }
    #[test]
    fn observes_arke_verbs_without_claiming_system_ownership() {
        assert!(arke_verb(Some(r#""C:\Tool Box\ArKe.exe" "%1""#), Some("")));
        assert!(arke_verb(None, Some(ARKE_CLASS)));
        assert!(!arke_verb(Some("C:\\OtherArke.exe"), None));
        assert!(!arke_verb(Some("arke.exe"), Some("foreign")));
        let s = arke_summary([Ok(true), Ok(false), Ok(true)], Ok(false));
        assert!(s.contains("部分注册") && s.contains("Win+E 未检测到"));
        assert!(arke_summary([Err(FAIL); 3], Ok(true)).contains("未知"));
    }
}
