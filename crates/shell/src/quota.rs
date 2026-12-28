//! Opt-in use of official read operations. No session scraping or credential discovery.
use crate::{app::App, jobs::Msg, views::topic};
use serde_json::{json, Value};
use smooth_core::{
    config::Ai,
    usage::{self, Plan},
};
use smooth_platform::{util, web};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};
use windows::{core::HSTRING, Management::Deployment::PackageManager};

pub const SERVICES: [(&str, &str, &str); 3] = [("codex", "Codex", "OpenAI  ·  App Server"), ("antigravity", "Antigravity", "Google  ·  agy usage"), ("deepseek", "DSH", "DeepSeek  ·  API 账户余额")];
pub struct Snapshot {
    epoch: u64,
    service: usize,
    result: Result<Plan, &'static str>,
}

#[derive(Default)]
pub struct Monitor {
    epoch: u64,
    last: [Option<Instant>; 3],
    pub errors: [Option<&'static str>; 3],
    pub busy: [bool; 3],
    pub hint: String,
}
impl Monitor {
    pub fn reset(&mut self, cfg: &Ai, accounts: &mut Vec<Plan>) {
        self.epoch = self.epoch.wrapping_add(1);
        self.hint.clear();
        for (i, enabled) in cfg.enabled().into_iter().enumerate() {
            if !enabled {
                accounts.retain(|a| a.id != SERVICES[i].0);
                self.errors[i] = None;
            }
            if self.busy[i] {
                self.last[i] = None;
            }
        }
        self.busy = [false; 3];
    }
    pub fn receive(&mut self, cfg: &Ai, s: Snapshot, accounts: &mut Vec<Plan>) -> bool {
        let i = s.service;
        if s.epoch != self.epoch || !cfg.enabled().get(i).copied().unwrap_or(false) {
            return false;
        }
        self.busy[i] = false;
        accounts.retain(|p| p.id != SERVICES[i].0);
        match s.result {
            Ok(plan) => {
                self.errors[i] = None;
                accounts.push(plan);
                accounts.sort_by_key(|x| SERVICES.iter().position(|v| v.0 == x.id));
            }
            Err(s) => {
                self.errors[i] = Some(s);
            }
        }
        true
    }
}

impl App {
    pub fn request_quota(&mut self, manual: bool) {
        if self.run.hands_off || self.gaming_quiet() || self.game {
            return;
        }
        let m = &mut self.st.quota;
        let mut requested = false;
        let enabled = self.st.cfg.ai.enabled();
        for (i, enabled) in enabled.into_iter().enumerate() {
            if !enabled || m.busy[i] || m.last[i].is_some_and(|at| at.elapsed() < Duration::from_secs(if manual { 60 } else { 295 })) {
                continue;
            }
            let link = self.link.clone();
            let epoch = m.epoch;
            m.last[i] = Some(Instant::now());
            m.busy[i] = true;
            m.errors[i] = None;
            requested = true;
            util::thread("official-quota", move || {
                let result = query(i);
                link.send(Msg::Limits(Snapshot { epoch, service: i, result }));
            });
        }
        m.hint = if manual && !requested {
            if enabled.iter().any(|v| *v) {
                "请稍后再试，每分钟最多手动读取一次"
            } else {
                "请在接入管理中选择来源"
            }
        } else {
            ""
        }
        .into();
        self.dirty |= topic::LIMITS;
    }
}
fn codex_cli() -> Option<PathBuf> {
    let manager = PackageManager::new().ok()?;
    let packages = manager.FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from("OpenAI.Codex_2p2nqsd0c76g0")).ok()?;
    for pkg in packages {
        if let Ok(root) = pkg.InstalledPath() {
            let path = PathBuf::from(root.to_os_string()).join(r"app\resources\codex.exe");
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}
fn agy_cli() -> Option<PathBuf> {
    [
        ("LOCALAPPDATA", r"agy\bin\agy.exe"),
        ("USERPROFILE", r".local\bin\agy.exe"),
        ("USERPROFILE", r".antigravity\antigravity-cli\bin\agy.exe"),
        ("LOCALAPPDATA", r"Programs\Antigravity\resources\app\bin\agy.exe"),
    ]
    .into_iter()
    .filter_map(|(key, suffix)| Some(PathBuf::from(std::env::var_os(key)?).join(suffix)))
    .find(|p| p.is_absolute() && p.is_file())
}
fn query(i: usize) -> Result<Plan, &'static str> {
    match i {
        0 => {
            let path = codex_cli().ok_or("缺少 Codex · 请使用 Windows 官方桌面版")?;
            let v = invoke(path, true)?;
            usage::codex(&v, util::now()).ok_or("未返回套餐窗口 · 请在 Codex 确认登录与套餐")
        }
        1 => {
            let path = agy_cli().ok_or("未找到 agy · 需要支持 usage 的官方 CLI")?;
            let v = invoke(path, false)?;
            usage::antigravity(&v, util::now()).ok_or("没有可用的模型额度 · 请确认登录、CLI 版本及套餐")
        }
        2 => {
            let data = web::deepseek_balance().map_err(|_| "查询失败 · 检查专用 Windows 凭据、密钥权限及网络")?;
            let v: Value = serde_json::from_str(&data).map_err(|_| "官方接口未返回 JSON")?;
            usage::deepseek(&v, util::now()).ok_or("没有可用的 API 余额")
        }
        _ => Err("未知来源"),
    }
}
fn rpc(r: impl Read, mut w: impl Write) -> Option<Value> {
    let mut lines = BufReader::new(r.take(1024 * 1024)).lines();
    let init = json!({"method":"initialize","id":1,"params":{"clientInfo":{"name":"aether_desktop","title":"Aether Desktop","version":env!("CARGO_PKG_VERSION")},"capabilities":{}}});
    writeln!(w, "{init}").ok()?;
    w.flush().ok()?;
    let reply = |id: u32, reader: &mut std::io::Lines<BufReader<_>>| -> Option<Value> {
        for s in reader.by_ref().take(64) {
            let line: String = s.ok()?;
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            if v.get("id") == Some(&json!(id)) && v.get("method").is_none() {
                return v.get("result").cloned();
            }
        }
        None
    };
    reply(1, &mut lines)?;
    writeln!(w, "{}", json!({"method":"initialized","params":{}})).ok()?;
    writeln!(w, "{}", json!({"method":"account/rateLimits/read","id":2})).ok()?;
    w.flush().ok()?;
    reply(2, &mut lines)
}
fn invoke(exe: PathBuf, codex: bool) -> Result<Value, &'static str> {
    const NO_WINDOW: u32 = 0x08000000;
    let args: &[&str] = if codex { &["app-server", "--listen", "stdio://"] } else { &["usage", "--json"] };
    let mut cmd = Command::new(&exe);
    // Never load project config or execute tools from the directory a user is browsing.
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).filter(|v| v.is_absolute()).ok_or("未找到主目录")?;
    let mut child = cmd
        .args(args)
        .current_dir(home)
        .creation_flags(NO_WINDOW)
        .stdin(if codex { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "客户端启动失败")?;
    let stdout = child.stdout.take().expect("configured piped stdout");
    let stdin = child.stdin.take();
    let (tx, rx) = mpsc::sync_channel(1);
    util::thread("quota-pipe", move || {
        let value = if let Some(input) = stdin {
            rpc(stdout, input)
        } else {
            let mut buf = Vec::new();
            match stdout.take(1024 * 1024).read_to_end(&mut buf) {
                Ok(n) if n < 1024 * 1024 => serde_json::from_slice(&buf).ok(),
                _ => None,
            }
        };
        let _ = tx.send(value);
    });
    let response = rx.recv_timeout(Duration::from_secs(14));
    // Closing stdin ends an App Server session. Limit teardown to the child started by this request.
    let mut ended = None;
    for _ in 0..20 {
        ended = child.try_wait().ok().flatten();
        if ended.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    if ended.is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    if !codex && !ended.is_some_and(|e| e.success()) {
        return Err("请检查官方 CLI 版本及登录状态");
    }
    response.map_err(|_| "读取超时，请稍后重试")?.ok_or("客户端没有返回可用额度")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_documented_read_calls() {
        let mut out = vec![];
        let v = rpc(&b"{\"id\":1,\"result\":{}}\n{\"method\":\"event\"}\n{\"id\":2,\"result\":{\"rateLimits\":{}}}\n"[..], &mut out).unwrap();
        assert!(v.get("rateLimits").is_some());
        let text = String::from_utf8(out).unwrap();
        let methods: Vec<_> = text.lines().map(|s| serde_json::from_str::<Value>(s).unwrap()["method"].as_str().unwrap().to_string()).collect();
        assert_eq!(methods, ["initialize", "initialized", "account/rateLimits/read"]);
        assert!(rpc(&b"{\"id\":1,\"error\":{\"code\":-1}}\n"[..], Vec::new()).is_none());
    }
    #[test]
    fn disabled_and_superseded_results_are_discarded() {
        let mut m = Monitor::default();
        let mut cfg = Ai::default();
        let mut rows = vec![];
        let reply = || Snapshot { service: 0, epoch: 0, result: Ok(Plan { id: "codex".into(), ..Default::default() }) };
        assert!(!m.receive(&cfg, reply(), &mut rows));
        cfg.codex_official = true;
        assert!(m.receive(&cfg, reply(), &mut rows));
        cfg.codex_official = false;
        m.reset(&cfg, &mut rows);
        cfg.codex_official = true;
        assert!(!m.receive(&cfg, reply(), &mut rows));
        assert!(rows.is_empty());
    }
}
