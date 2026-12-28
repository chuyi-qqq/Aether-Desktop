# Aether Desktop 0.4.7

Windows 11 桌面扩展，使用 Rust 和 Windows 合成器绘制 Dock、开始菜单、快捷设置与媒体胶囊。基于 [Smooth 0.6.0](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f) 修改，项目遵循 [GPL-3.0-only](LICENSE)。

## 首次运行

这是 Windows x64 预发布候选版。解压到可写目录，先退出其他 Aether 副本。**正常启动默认隐藏 Windows 任务栏并接管部分按键**。想先看效果，可在体验版目录运行 `.\Aether.exe --try`，保留系统任务栏和快捷键。

| 参数 | 作用 |
| --- | --- |
| `--quit` | 请求使用同一数据目录的 Aether 正常退出，交还任务栏 |
| `--restore` | 异常退出后恢复 Windows 任务栏 |
| `--folder-status` | 只读检查 Arke 注册线索、旧版关联与任务管理器入口 |
| `--restore-folders` | 还原本副本负责的文件夹关联。与恢复任务栏相互独立 |

## 0.4.7 的变化

- **Arke 自己接管文件夹与 Win+E**。Aether 只保留启动入口和只读检查。升级前用原版本释放旧关联，具体见[升级与恢复](RECOVERY.md)。新版不自动改写旧关联，旧配置中的 `file_key` 不再生效。
- `--files [目录]` 支持普通盘符目录和标准 UNC 共享。共享路径直接交给 Windows 处理。与正在运行的同数据目录副本同步读取管理器偏好，避免刚改完开关又读到旧值。
- 重用短文本和图标的 DirectWrite 排版。QQ、微信等多用途进程增加窗口样式判断，减少普通全屏窗口被当作截图的情况。

## 0.4.6 的变化

- 文件管理器改为 [Arke](https://github.com/Koimsurai/Arke)。沿用上一版外部文件管理器开关，原先选择 Windows 的用户仍使用 Windows。Argus 不受影响。
- 支持 Arke 当前用户和全机安装。本地文件夹与磁盘路径单独传入。

## 0.4.5 的变化

- 解决文件受占用时可能以默认值回写的问题。合并连续修改，在后台按顺序保存，退出时检查保存结果。
- 小屏保留快捷设置底部按钮，搜索列表可滚动。缓存设置搜索索引，屏幕没显示性能组件时减少统计请求。
- 修复跨月旧会话的完成提醒，增加管理器启动失败反馈。卸载先核对安装归属和确认结果。移除上游更新器。

## 使用

- 便携版手动启动。同目录的 AetherData 存放配置和本机数据。升级前先看[设置迁移与回退](RECOVERY.md)。
- 设置顶部支持 Ctrl+F，输入名称、功能说明或快捷键。Enter 定位第一项，Esc 清空。条件项随父开关显示，结果会列出所属分组。
- 文件管理优先唤起已安装的 [Arke](https://github.com/Koimsurai/Arke)，任务管理和性能优先唤起 [Argus](https://github.com/Ray-lea/Argus)。关闭偏好、安装版未识别或进程创建失败时回退 Windows。程序自身启动后遇到的错误由原应用处理。没有安装器捆绑、后台升级器或特权服务。各自配置和升级由原项目负责。
- Win+E 交由系统与 Arke 处理。若系统已有接管，即使选择 Windows 也可能由系统转交第三方。Aether 不修改文件对话框。Ctrl+Shift+Esc 仍可独立设置，Argus 已运行时可能仅激活原窗口。
- 底栏性能模块使用系统总量和最近 60 个样本。点击可请求 Argus 性能页。图表最多显示最近 24 点。单独展开 CPU 或内存排行时才读取相应排行。

## 媒体中心

Dock 显示曲名、歌手、可用的专辑封面和播放状态。主页按播放器支持的能力提供播放控制和进度。网易云 Windows 版可在「设置 › 系统」开启 SMTC，让 Windows 和兼容的本机软件读取播放信息。未提供媒体会话时，Aether 尝试根据活跃音频应用及网易云主窗口标题识别曲目。

从 0.4.4 起不再读取或显示歌词，不移动播放器的桌面歌词窗口。升级时旧版歌词开关自动失效，不影响其他偏好。

## 隐私与网络

- 便携配置、日程、待办等保存在本机。剪贴板收集默认关闭。不要分享数据目录。
- Codex 完成提醒默认关闭。开启后按月份监听本地 sessions 目录，初始化记录文件长度，后台约每两秒检查变化。读取新增日志行识别完成事件，单次每文件最多读取末尾 512 KiB。该功能不上传或另存会话正文。日志截断、长时间休眠或超长记录可能造成漏报。
- 额度查询分别默认关闭。开启后通过 Codex App Server、Antigravity CLI 或 DeepSeek 余额接口查询，可能联网，需要相应的登录状态或授权。DSH 显示 DeepSeek API 余额。接口说明见[致谢](CREDITS.md)。
- 天气和联网搜索等功能可能向服务方发送位置或查询词。没有自动更新功能。外部应用自行处理其数据与更新。

## 构建及验证

在 Windows x64 使用 Rust 1.90 或更高的兼容工具链。依赖版本固定在 Cargo.lock。

```powershell
cargo build --locked --release -p smooth-shell
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p smooth-shell component_matrix -- --ignored --test-threads=1 --nocapture
```

详见[验证记录](VALIDATION.md)。最后一项需要 Windows 图形环境，使用合成数据离屏绘制。它不代表真实桌面的帧率或游戏兼容性。

## 来源

感谢所有上游作者和贡献者。参见[源码与致谢](CREDITS.md)、[修改说明](MODIFICATIONS.md)和[依赖许可](THIRD_PARTY.md)。请勿将 AetherData、本机截图、日志、凭据或第三方可执行文件放入公开源码。
