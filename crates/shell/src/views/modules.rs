//! Manager preferences and the opt-in quota dashboard.
use super::super::bar::{percent, utc};
use super::*;
use smooth_core::color::rgb;
use smooth_core::date::{clock, minutes};
use smooth_platform::util::to_local;
pub(super) fn rows(l: &mut List, p: Page) {
    let cfg = &l.ui.st.cfg;
    let m = &cfg.managers;
    let i = &l.ui.st.integration;
    let busy = l.ui.st.checking_managers;
    match p {
        Page::Files => {
            l.section("文件管理器");
            l.toggle("优先使用 Arke", "关闭或未安装时使用 Windows 资源管理器", m.use_arke, |c| c.managers.use_arke ^= true);
            let ready = i.arke && m.use_arke;
            l.button(
                if busy {
                    "正在检查…"
                } else if ready {
                    "Arke"
                } else {
                    "Windows 资源管理器"
                },
                if ready {
                    "使用 Arke 自己的启动位置、偏好与更新"
                } else if !m.use_arke {
                    "已选择系统入口"
                } else {
                    "未找到 Arke 安装版，使用系统入口"
                },
                "打开",
                crate::aether::target(p),
            );
            l.button("Arke 官方发布页", "由 Koimsurai 与贡献者维护", "访问 GitHub", Act::Url("https://github.com/Koimsurai/Arke/releases/latest".into()));
            l.section("系统入口");
            l.toggle("接管 Win + E", "仅在桌面运行时生效，游戏中交还系统", m.file_key, |c| c.managers.file_key ^= true);
            l.switch("接管文件夹、磁盘和此电脑", if busy { "正在检查系统入口…".to_owned() } else { i.folder_label() }.as_str(), i.owns, Act::Associate);
            l.button("默认打开方式", &i.detail, "重新检查", Act::InspectManagers);
            l.note("系统关联对当前用户持续生效。移动或删除程序前，请在这里关闭接管。文件选择对话框和系统定位功能保持原样。");
        }
        Page::Tasks => {
            l.section("任务管理器");
            l.toggle("优先使用 Argus", "关闭或未安装时使用 Windows 任务管理器", m.use_argus, |c| c.managers.use_argus ^= true);
            let ready = i.argus && m.use_argus;
            l.button(
                if busy {
                    "正在检查…"
                } else if ready {
                    "Argus"
                } else {
                    "Windows 任务管理器"
                },
                if ready {
                    "使用 Argus 原有偏好与更新"
                } else if !m.use_argus {
                    "已选择系统入口"
                } else {
                    "未找到 Argus 安装版，使用系统入口"
                },
                "打开",
                crate::aether::target(p),
            );
            l.button("Argus 官方发布页", "由 Ray-lea 与贡献者维护", "访问 GitHub", Act::Url("https://github.com/Ray-lea/Argus/releases/latest".into()));
            l.section("系统入口");
            l.toggle("接管 Ctrl + Shift + Esc", "桌面运行时生效，游戏期间交还系统", m.task_key, |c| c.managers.task_key ^= true);
            l.button("系统任务管理器", &i.task, "重新检查", Act::InspectManagers);
            l.note("可从底栏右键进入。Aether 不修改系统任务管理器的程序关联，直接运行 taskmgr 仍使用当前系统入口。");
        }
        Page::Performance => {
            l.section("底栏与任务管理器");
            let perf = cfg.bar.order.contains(&Island::Performance);
            l.toggle(
                "底栏性能监控",
                if m.use_argus && (busy || i.argus) { "点击唤起 Argus，具体页面由其版本和运行状态决定" } else { "点击打开系统任务管理器，游戏时暂停采样" },
                perf,
                |c| {
                    let bar = &mut c.bar.order;
                    if bar.contains(&Island::Performance) {
                        bar.retain(|i| *i != Island::Performance);
                    } else {
                        let at = bar.iter().position(|&i| i == Island::Apps).unwrap_or(bar.len());
                        bar.insert(at, Island::Performance);
                    }
                },
            );
            l.pick("刷新周期", "", picks!(m.interval,managers.interval;"1 秒"=>1,"2 秒"=>2,"5 秒"=>5));
            l.note("仅采集系统总量，内存中保留最近 60 次读数。打开外部管理器后由其自行刷新，Aether 不启用索引或特权服务。");
        }
        Page::Ai => quota(l),
        Page::Connections => connections(l),
        _ => {}
    }
}
fn quota(l: &mut List) {
    let st = l.ui.st;
    let c = l.ui.c;
    let now = utc(st);
    let monitor = &st.quota;
    let enabled = st.cfg.ai.enabled();
    let mut row = l.a.cut_top(42.0).inset(0.0, 3.0);
    if !l.dry {
        if enabled.iter().any(|on| *on) {
            l.ui.button(row.cut_right(110.0), Some(g::REFRESH), "刷新", Kind::Normal, Act::RefreshQuota);
        } else {
            l.ui.button(row.cut_right(116.0), None, "选择来源", Kind::Primary, Act::Open(What::Settings(Page::Connections)));
        }
        l.ui.text(if monitor.hint.is_empty() { "启用后每 5 分钟读取一次，游戏期间暂停" } else { &monitor.hint }, row, 12.5, 500, c.dim);
    }
    for (i, (id, label, sub)) in crate::quota::SERVICES.into_iter().enumerate() {
        let plan = st.accounts.iter().find(|p| p.id == id);
        let count = plan.map_or(0, |p| p.windows.len());
        let balance = plan.and_then(|p| p.balance.as_deref());
        let r = l.a.cut_top(84.0 + count as f32 * 38.0).inset(0.0, 4.5);
        if l.dry {
            continue;
        }
        let ui = &mut l.ui;
        ui.card(r);
        let mut q = r.inset(18.0, 11.0);
        let mut h = q.cut_top(52.0);
        let tile = h.cut_left(42.0).center(40.0, 40.0);
        let color = [c.good, c.accent, rgb(0x509dfc)][i];
        ui.p.fill(tile, 12.0, color.alpha(0.16));
        ui.p.icon([g::CODE, g::BOLT, g::GLOBE][i], tile, 20.0, color);
        h.cut_left(13.0);
        let mut line = h.cut_top(28.0);
        let status = if monitor.busy[i] {
            "正在读取…".to_owned()
        } else if !enabled[i] {
            "未启用".into()
        } else if let Some(p) = plan {
            format!("{} 更新", clock(minutes(to_local(p.seen)), true))
        } else if monitor.errors[i].is_some() {
            "需检查".into()
        } else {
            "等待读取".into()
        };
        ui.right(&status, line.cut_right(98.0), 12.0, 500, c.dim);
        if let Some(amount) = balance {
            ui.right(amount, line.cut_right((line.w * 0.58).min(240.0)), 16.0, 650, color);
        }
        ui.text(label, line, 15.0, 650, c.text);
        ui.text(monitor.errors[i].unwrap_or(sub), h, 12.0, 450, if monitor.errors[i].is_some() { c.warn } else { c.dim });
        if let Some(p) = plan {
            for w in &p.windows {
                let mut row = q.cut_top(38.0);
                let pct = row.cut_right(84.0);
                let time = row.cut_right(138.0_f32.min(row.w * 0.36));
                let title = row.cut_left(156.0_f32.min(row.w * 0.50));
                ui.text(&w.label, title, 12.5, 500, c.dim);
                if w.expired(now) {
                    ui.right("已到重置时间，等待刷新", rect(row.x, row.y, pct.right() - row.x, row.h), 12.0, 500, c.warn);
                    continue;
                }
                let v = w.used / 100.0;
                let f = st.cfg.ai.shown(v);
                let bar = row.inset(7.0, 0.0).center((row.w - 14.0).max(2.0), 7.0);
                ui.p.fill(bar, 3.5, c.track);
                if f > 0.0 {
                    ui.p.fill(rect(bar.x, bar.y, bar.w * f, bar.h), 3.5, if v > 0.9 { c.warn } else { color });
                }
                if w.resets_at > now {
                    ui.right(&format!("{} 后重置", smooth_core::i18n::span(w.resets_at - now)), time, 12.0, 400, c.dim);
                }
                ui.right(&format!("{} {}", if st.cfg.ai.count == Count::Left { "剩余" } else { "已用" }, percent(f)), pct, 12.5, 600, c.text);
            }
        } else {
            ui.spot(r, &format!("设置 {label}"), 15.0, Act::Open(What::Settings(Page::Connections)));
        }
    }
}
fn connections(l: &mut List) {
    let ai = &l.ui.st.cfg.ai;
    l.section("官方接入  ·  按需开启");
    l.toggle("Codex", "读取官方 Windows 桌面版的 ChatGPT 套餐窗口", ai.codex_official, |c| c.ai.codex_official ^= true);
    l.toggle("Antigravity", "使用已登录的官方 agy CLI 查询各模型组配额", ai.antigravity, |c| c.ai.antigravity ^= true);
    l.toggle("DSH  ·  DeepSeek API", "查询专用密钥所属的账户余额，不能代表第三方套餐", ai.deepseek, |c| c.ai.deepseek ^= true);
    if ai.deepseek {
        l.note("在 Windows 凭据管理器添加普通凭据，地址填 AetherDesktop/DeepSeek，用户名填 DeepSeek，密码为专用 API 密钥。仅访问 api.deepseek.com/user/balance。");
    }
    l.note("不会读取聊天记录、浏览器 Cookie 或其他客户端的密钥。凭据由官方客户端或 Windows 管理。");
    l.section("显示偏好");
    l.pick("百分比", "仅适用于有总量的窗口", picks!(ai.count,ai.count;"剩余"=>Count::Left,"已用"=>Count::Used));
    l.toggle("额度提醒", "接近用尽时提醒，游戏和勿扰期间静音", ai.warn, |c| c.ai.warn ^= true);
}
