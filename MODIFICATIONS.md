# Aether Desktop 0.4.7 修改说明

Aether Desktop contributors 于 2026-12-27 至 2026-12-28 修改 [fursonek / Smooth 0.6.0](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f)。保留上游许可和原作者信息，详见[来源与致谢](CREDITS.md)。

## 0.4.7 · 2026-12-28

- 移除 Aether 对文件夹、磁盘、此电脑和 Win+E 的接管功能，保留原路径回退。按项诊断旧关联，显示 Arke 注册线索。标准网络共享交给 Windows，管理器命令入口优先读同一数据目录运行实例的即时偏好。
- 复用 DirectWrite 文本与图标布局，按宽度缓存折行测量，字体与语言变化时失效。收紧即时通信应用全屏截图判断，系统拒绝模拟按键时放行 Win 组合键。

## 0.4.6 · 2026-12-28

- 文件管理器适配改为 Arke，支持用户级与系统级安装，移除 Pulse 专用启动参数。更新设置、搜索、关于页、安装判断与回退测试。旧文件管理器偏好保持有效，任务管理器仍为 Argus。

## 0.4.5 · 2026-12-28

- 启动时区分数据文件不存在、占用与损坏。读失败时停止加载。后台串行写入，连续调节时合并保存，失败后合并待保存项并重试，退出时等候写入结果。
- 卸载前验证注册路径和确认结果，保留个人数据。自启核对所属副本与启动参数。文件关联区分当前命令、非默认残留、其他版本与第三方占用。
- 使用当前设置异步启动文件和任务管理器，系统回退也失败时给出提示。按月监听历史会话的完成事件。移除原上游更新器。
- 快捷设置与搜索结果适配短屏，紧凑月历可回退周视图。设置检索缓存候选项，按需更新。按实际布局控制性能组件采样。
- 新增受限屏幕、文件占用、配置兼容、旧会话、管理器回退和卸载确认顺序的回归检查。

## 早期版本

- 0.4.4 移除歌词、网易云桌面歌词窗口管理、AMLL 与本地 LRC 读取。仍提供播放控制、封面与歌曲信息。
- 0.4.0 至 0.4.3 逐步试验媒体胶囊歌词、时间轴及窗口联动。文件和任务管理改为对接已安装的 Pulse 和 Argus，加入设置搜索和托盘透明帧保护。未打包播放器或外部管理器。
- 更早的版本引入 Aether 便携存储、底栏布局、应用与托盘、开始菜单分组、游戏免打扰、设备菜单、快捷键、额度适配与原生合成改动。

## 与 Smooth 的文件差异

比对工作区 Cargo.toml、Cargo.lock 与 crates 目录，忽略换行符差异。未纳入上游影片、网站和原版发布流程。

### 修改

- `Cargo.lock`
- `Cargo.toml`
- `crates/compose/src/glass.rs`
- `crates/compose/src/painter.rs`
- `crates/compose/src/parts.rs`
- `crates/core/src/config.rs`
- `crates/core/src/lang/cs.txt`
- `crates/core/src/lang/de.txt`
- `crates/core/src/lang/es.txt`
- `crates/core/src/lang/fr.txt`
- `crates/core/src/lang/hu.txt`
- `crates/core/src/lang/it.txt`
- `crates/core/src/lang/ja.txt`
- `crates/core/src/lang/ko.txt`
- `crates/core/src/lang/pl.txt`
- `crates/core/src/lang/pt.txt`
- `crates/core/src/lang/ru.txt`
- `crates/core/src/lang/tr.txt`
- `crates/core/src/lang/vi.txt`
- `crates/core/src/lang/zh-cn.txt`
- `crates/core/src/lang/zh-tw.txt`
- `crates/core/src/lib.rs`
- `crates/core/src/store.rs`
- `crates/core/src/usage.rs`
- `crates/core/tests/garbage.rs`
- `crates/motion/src/lib.rs`
- `crates/platform/examples/probe.rs`
- `crates/platform/src/apps.rs`
- `crates/platform/src/audio.rs`
- `crates/platform/src/clipboard.rs`
- `crates/platform/src/keys.rs`
- `crates/platform/src/lib.rs`
- `crates/platform/src/media.rs`
- `crates/platform/src/net.rs`
- `crates/platform/src/stats.rs`
- `crates/platform/src/tray.rs`
- `crates/platform/src/util.rs`
- `crates/platform/src/web.rs`
- `crates/platform/src/wins.rs`
- `crates/shell/build.rs`
- `crates/shell/Cargo.toml`
- `crates/shell/src/acts.rs`
- `crates/shell/src/app.rs`
- `crates/shell/src/clips.rs`
- `crates/shell/src/drop.rs`
- `crates/shell/src/guard.rs`
- `crates/shell/src/input.rs`
- `crates/shell/src/install.rs`
- `crates/shell/src/jobs.rs`
- `crates/shell/src/layout.rs`
- `crates/shell/src/main.rs`
- `crates/shell/src/overlay.rs`
- `crates/shell/src/pick.rs`
- `crates/shell/src/render.rs`
- `crates/shell/src/search.rs`
- `crates/shell/src/state.rs`
- `crates/shell/src/surface.rs`
- `crates/shell/src/take.rs`
- `crates/shell/src/ui.rs`
- `crates/shell/src/uia.rs`
- `crates/shell/src/views/bar.rs`
- `crates/shell/src/views/home.rs`
- `crates/shell/src/views/menu.rs`
- `crates/shell/src/views/mod.rs`
- `crates/shell/src/views/quick.rs`
- `crates/shell/src/views/settings.rs`
- `crates/shell/src/views/start.rs`
- `crates/shell/src/views/switcher.rs`
- `crates/shell/src/views/welcome.rs`
- `crates/shell/src/views/widgets.rs`
- `crates/shell/src/win.rs`

### 新增

- `crates/core/src/completion.rs`
- `crates/shell/src/aether.rs`
- `crates/shell/src/association.rs`
- `crates/shell/src/completion.rs`
- `crates/shell/src/device.rs`
- `crates/shell/src/dockstats.rs`
- `crates/shell/src/gaming.rs`
- `crates/shell/src/manager.rs`
- `crates/shell/src/quota.rs`
- `crates/shell/src/views/modules.rs`

### 未包含的上游文件

- `crates/core/src/agents.rs`
- `crates/core/src/release.rs`
- `crates/platform/src/agents.rs`
- `crates/shell/res/smooth.ico`
- `crates/shell/src/update.rs`
- `crates/shell/src/views/update.rs`
