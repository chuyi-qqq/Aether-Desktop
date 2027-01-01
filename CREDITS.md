# Aether Desktop · 来源与致谢

Aether Desktop 0.5.0-preview.14 是 Windows 11 桌面项目 [Smooth](https://github.com/fursonek/smooth) 的独立修改版。感谢 **fursonek 与 Smooth contributors** 开放源码。感谢以下作者分享软件设计与实现思路。本项目独立维护，未获得上游或平台的官方背书。

## preview.14 的开始菜单参考

- [Windows 开始菜单](https://support.microsoft.com/en-au/windows/experience/personalization/customize-the-windows-start-menu) 的分类、列表和记住视图选择。应用信息来自现有的 Windows Shell 枚举。可用时只读本机 Start 的 AllAppCategoryMappings，使用 [Windows 压缩 API](https://learn.microsoft.com/en-us/windows/win32/cmpapi/using-the-compression-api-in-buffer-mode) 解压。这份数据属于系统实现细节，应用会在数据缺失或格式变化时回退。
- 感谢 [Cairo Desktop](https://github.com/cairoshell/cairoshell) 贡献者分享应用分类管理思路，以及 [Microsoft PowerToys Run](https://github.com/microsoft/PowerToys/blob/main/doc/devdocs/modules/launcher/plugins/program.md) 团队对桌面程序和打包应用索引方式的说明。
- 本版沿用原生 Rust 绘制和合成，未复制第三方代码或资源，没有随包分发 Windows 分类表。演示图使用示例应用和系统提供的图标。

## preview.13 的设计与平台参考

- [TheBoredTeam / Boring Notch](https://github.com/TheBoredTeam/boring.notch/blob/b7611bbf32c627a3427408fc142486900d71a23f/boringNotch/components/Notch/NotchHomeView.swift) 为收起与展开之间的封面连续性、频谱及播放器层级提供参考。感谢 [N3uralCreativity / WinNotch](https://github.com/N3uralCreativity/WinNotch) 和 [Sala-Lander / DynamicWinNotch](https://github.com/Sala-Lander/DynamicWinNotch) 分享 Windows 上的顶部媒体、工具与音量反馈设计。
- [Microsoft / WinUI Gallery](https://github.com/microsoft/WinUI-Gallery) 和 [Chris Andriessen / TaskbarX](https://github.com/ChrisAnd1998/TaskbarX) 为交互动效参考。Windows 设置按钮使用微软的[设置 URI](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings)。

本次参考项目未引入源代码、二进制、图像或字体。Aether 在原有 Rust 合成层中实现这些交互。示例封面为程序绘制。

## preview.12 的设备面板参考

感谢 [File-New-Project / EarTrumpet](https://github.com/File-New-Project/EarTrumpet) 对分应用音量和输出设备的设计、[emoacht / Wifinian](https://github.com/emoacht/Wifinian) 对 Wi-Fi 信号强度和连接操作的展示、[JPITSG / BluetoothBatteryMonitor](https://github.com/JPITSG/BluetoothBatteryMonitor) 与 [MunusModulus / BTBatteryView](https://github.com/MunusModulus/BTBatteryView) 对蓝牙电量可视化的探索。沿用 Aether 原有的 Windows 数据接口。设备插图、交互和布局均在现有 Rust 代码中独立实现，未复制上述项目的代码、素材和依赖。

## preview.11 的交互参考

感谢 [Flow Launcher](https://github.com/Flow-Launcher/Flow.Launcher) 的键盘搜索与操作关键词设计、[Microsoft PowerToys](https://github.com/microsoft/PowerToys) 的命令面板思路、[hluk / CopyQ](https://github.com/hluk/CopyQ) 的剪贴板筛选，以及 [alainm23 / Planify](https://github.com/alainm23/planify) 的任务组织设计。Aether 的面板、图形和逻辑使用原有 Rust 技术栈独立实现，未引入上述项目的源码、素材或依赖。

## preview.10 的设计与数据参考

感谢 [Breezy Weather](https://github.com/breezy-weather/breezy-weather) 在天气图表和图标上的探索、[exelban / Stats](https://github.com/exelban/stats) 的状态栏性能展示，以及 [Alexays / Waybar](https://github.com/Alexays/Waybar/wiki/Styling) 的分区样式设计。仅参考设计，未引入这些项目的代码、资源或运行时。天气图标、海岸和工具图形均由本项目独立绘制。

天气数据继续由 [Open-Meteo](https://open-meteo.com/) 提供，小时日夜标记见[预报接口文档](https://open-meteo.com/en/docs)。

## preview.9 的视觉设计参考

- 感谢 [FelixKratz / SketchyBar](https://github.com/FelixKratz/SketchyBar) 对可定制状态栏和图标动画的探索。
- 感谢 [ModernFlyouts Community / ModernFlyouts](https://github.com/ModernFlyouts-Community/ModernFlyouts) 对音量、媒体浮层与操作反馈的设计。
- 感谢 [zhongyang219 / MusicPlayer2](https://github.com/zhongyang219/MusicPlayer2) 对迷你播放器、封面与主题色的设计。

以上项目仅供交互与设计参考。松林、唱片、风格预览和相关控件由 Aether 独立绘制，未引入这些项目的代码、图片、音频或依赖。

## preview.8 的视觉设计参考

感谢 [amnweb / YASB](https://github.com/amnweb/yasb) 对状态栏组件和主题的探索、[eythaann / Seelen UI](https://github.com/eythaann/Seelen-UI) 的桌面自定义设计、[Flow Launcher](https://github.com/Flow-Launcher/Flow.Launcher) 的搜索交互，以及 [zhiyiYo / PyQt-Fluent-Widgets](https://github.com/zhiyiYo/PyQt-Fluent-Widgets) 的 Fluent 控件示例。这些项目仅供设计参考。新增的玻璃风格、图形与日历山景由本项目独立绘制，未引入上述项目的源码、美术资源或运行时。

## 开始菜单速算的设计参考

- 感谢 Microsoft 与 [PowerToys Run 贡献者](https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/powertoys/run.md) 公开启动器内计算、转换与结果操作的用法。
- 感谢 sharkdp 与 [Numbat 贡献者](https://github.com/sharkdp/numbat) 提供带单位的表达式和单位换算示例。
- 感谢 Flow Launcher 社区的 [Color 插件](https://github.com/Flow-Launcher/Flow.Launcher.Plugin.Color) 展示如何在搜索结果中预览颜色、选择输出格式。

这些项目提供交互设计参考。速算基于现有 Rust 组件独立实现，没有引入上述项目的代码、图标或二进制文件。

## 实际沿用的源码

| 作者与项目 | 来源和许可 | 沿用与修改范围 |
| --- | --- | --- |
| fursonek / Smooth contributors | [Smooth 0.6.0 · f8599a8](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f) · [GPL-3.0-only](LICENSE) | 桌面进程、任务栏管理、开始菜单、应用及托盘、系统采样、快捷键、设置与本地化等。保留上游 crate 名称，修改后的桌面软件以 Aether Desktop 名称分发 |
| Smooth contributors | [smooth-compose](crates/compose)、[smooth-motion](crates/motion)、[smooth-shapes](crates/shapes) · MIT 或 Apache-2.0 | Windows 合成、动画与几何计算。这三个库保留上游双许可及各自的 LICENSE-MIT 和 LICENSE-APACHE |
| Rust 社区及 Microsoft 等维护者 | [锁定依赖与许可正文](THIRD_PARTY.md) · [Cargo.lock](Cargo.lock) | windows-rs、Serde、TOML 及传递依赖等，按各自许可使用 |

修改者为 Aether Desktop contributors。修改日期、文件范围和新增实现见 [修改清单](MODIFICATIONS.md)。本发行版提供构建所需的项目源码、资源、构建脚本和依赖锁文件。依赖由 Cargo 按锁文件获取。

## 兼容的外部软件与协议

- Windows 桌面启动流程参考 Microsoft 的 [ExecInExplorer 示例](https://learn.microsoft.com/windows/win32/shell/samples-execinexplorer)、[IShellDispatch2.ShellExecute 文档](https://learn.microsoft.com/windows/win32/shell/ishelldispatch2-shellexecute)和 [Node.js Tools for Visual Studio 的 SystemUtilities](https://github.com/microsoft/nodejstools/blob/main/Nodejs/Product/Nodejs/SharedProject/SystemUtilities.cs)。感谢相关作者。使用现有 windows-rs 接口在 Rust 中实现，未引入第三方启动器或新的依赖。
- QQ 托盘恢复参考 Microsoft 的[任务栏创建通知说明](https://learn.microsoft.com/windows/win32/shell/taskbar#taskbar-creation-notification)、[Tauri tray-icon 的 Windows 实现](https://github.com/tauri-apps/tray-icon/blob/dev/src/platform_impl/windows/mod.rs)和 [Seelen UI 社区关于图标重建的讨论](https://github.com/eythaann/Seelen-UI/issues/1885)。感谢相关开发者和报告者。未引入这些项目的实现、QQ 客户端文件或账号接口。
- [Koimsurai / Arke](https://github.com/Koimsurai/Arke/tree/v0.15.2) 与 [Ray-lea / Argus](https://github.com/Ray-lea/Argus/tree/v0.9.2) 分别负责独立窗口、用户偏好、升级与许可。Aether 仅通过进程启动参数对接，未打包或链接这两款程序。感谢两组开发者与贡献者。参照 Arke 的[安装登记](https://github.com/Koimsurai/Arke/blob/v0.15.2/installer/arke.iss)和[启动参数](https://github.com/Koimsurai/Arke/blob/v0.15.2/crates/app/src/cli.rs)核对兼容性。只读检测参考了 Arke 的[文件夹关联实现](https://github.com/Koimsurai/Arke/blob/v0.15.2/crates/core/src/folder_handler.rs)，未复制其源码。
- [AMLL Dev / AMLL WS Connector](https://github.com/amll-dev/AMLL-WS-Connector) 与 [WebSocket 协议 V2](https://github.com/amll-dev/ws-protocol/blob/main/PROTOCOL_V2.md) 提供进度、状态和结构化歌词的互操作参考。旧版接收端已于 0.4.4 移除。感谢 [apoint123 / InfLink-rs](https://github.com/apoint123/inflink-rs) 和 [BetterNCM](https://github.com/std-microblock/BetterNCM) 社区。
- 感谢 [MyDockFinder 常见问题指南](https://steamcommunity.com/sharedfiles/filedetails/?id=3420462868) 和 [mydockfinder / GitHub 讨论 #882](https://github.com/mydockfinder/mydockfinder-for-Win10-Win11/issues/882) 对桌面歌词联动的说明，以及 [ANYNC / TaskbarLyrics](https://github.com/ANYNC/TaskbarLyrics) 对网易云时间轴限制的记录。仅参考交互与兼容性说明。旧版 Aether 的窗口匹配、隐藏与恢复、歌词画面裁剪及本地估时自行实现，未复制这两个项目的代码。
- [liburce0412-alt / PrismGlass](https://github.com/liburce0412-alt/prismglass-desktop#dock-歌词效果) 提供歌词胶囊、柔和换行和专辑取色的设计参考。[TixXin / Fuyu](https://github.com/TixXin/Fuyu/blob/main/docs/investigations/features/lyrics-sync.md) 提供网易云时间轴误差的故障分析。[JudeKwong / WinIslands](https://github.com/JudeKwong/WinIslands) 提供收起态歌词呈现参考。未复制这些项目的图像、音乐和歌词。

## Dock 点击操作

时钟点击行为参考 [amnweb / YASB 的时钟组件说明](https://github.com/amnweb/yasb/wiki/%28Widget%29-Clock)。日历、播放面板及点击处理沿用 Aether 的 Rust 实现，未引入该项目的代码或资源。

## Dock 歌词与输入法

- 感谢 [Yourkaikai / Melos](https://github.com/Yourkaikai/Melos)（GPL-3.0-or-later）和 [ChissaQAQ / TaskbarLyrics](https://github.com/ChissaQAQ/TaskbarLyrics)（MIT）。参考了胶囊中的逐字擦亮、第二行预览、系统媒体事件和动画组织方式。没有移植播放器进程读取、联网搜词、账号逻辑或项目代码。
- 感谢 [YUCLing / netease-watcher](https://github.com/YUCLing/netease-watcher) 与 [Widdit / now-playing-service 讨论 #39](https://github.com/Widdit/now-playing-service/issues/39) 记录最小化和跳转问题。感谢 [pu-007 / im-select-ahk.nvim](https://github.com/pu-007/im-select-ahk.nvim) 和 [abgox / InputTip](https://github.com/abgox/InputTip) 社区的 Windows 输入法兼容性资料。
- 输入法变化通知和传统输入法兼容参考 Microsoft [ITfInputProcessorProfileActivationSink](https://learn.microsoft.com/windows/win32/api/msctf/nn-msctf-itfinputprocessorprofileactivationsink)、[WM_INPUTLANGCHANGE](https://learn.microsoft.com/windows/win32/winmsg/wm-inputlangchange) 和 [ImmGetDescriptionW](https://learn.microsoft.com/windows/win32/api/imm/nf-imm-immgetdescriptionw) 文档。
- 输入法枚举和切换参考 Microsoft [Text Services Framework](https://learn.microsoft.com/windows/win32/api/msctf/nn-msctf-itfinputprocessorprofilemgr) 与 [ActivateProfile](https://learn.microsoft.com/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofilemgr-activateprofile) 文档，以及 [Rime / Weasel 社区关于 WM_IME_CONTROL 兼容性的讨论](https://github.com/rime/weasel/issues/1371)。由本项目使用 Rust 实现，未引入外部切换程序或输入法代码。
- 本地参考音频由 Windows [Media Foundation Source Reader](https://learn.microsoft.com/windows/win32/medfound/processing-media-data-with-the-source-reader) 解码，位置比对和合成动画由本项目实现。所有测试文本和噪声样本仅用于功能检查。未打包第三方歌曲、歌词或上述应用程序。

## 交互与视觉参考

| 项目 | 参考内容 |
| --- | --- |
| [jimmgreen / Pulse](https://github.com/jimmgreen/pulse) | 旧版界面参考，0.4.6 起不再调用 Pulse。多标签、双栏、此电脑容量分布、工作区和暂存操作。另参考了[对话框独立开关](https://github.com/jimmgreen/pulse/blob/b581efe2794923fdad7ebde40763532d49e90526/src/app/user_dialog_auto_controller.cpp)的适用范围 |
| [Ray-lea / Argus](https://github.com/Ray-lea/Argus) | 进程树、监控曲线、硬件侧栏和功能分区。对照了[任务管理器接管与恢复](https://github.com/Ray-lea/Argus/blob/main/docs/guide/settings/task-manager.md)和[权限说明](https://github.com/Ray-lea/Argus/blob/main/docs/guide/settings/permissions.md) |
| [eythaann / Seelen UI](https://github.com/eythaann/Seelen-UI) | 组件化设置、[蓝牙面板的设备交互](https://github.com/eythaann/Seelen-UI/blob/63c14f89965861fda4fc0b813757e6740df0c0de/src/ui/svelte/bluetooth-popup/app.svelte) |
| [leemadov / OpenDock](https://github.com/leemadov/OpenDock) | Dock 分段、留白、图标悬停反馈 |
| [Microsoft / WindowsCompositionSamples](https://github.com/microsoft/WindowsCompositionSamples/tree/master/Samples/SceneGraph/SampleGalleryApp/Samples/SpringyImage) | 系统合成器上的缓动与弹簧示例，另见 [Windows 动效时序](https://learn.microsoft.com/windows/apps/design/motion/timing-and-easing) |
| [Microsoft / Windows-universal-samples](https://github.com/microsoft/Windows-universal-samples/tree/main/Samples/LinguisticServices) | 系统语言分组服务，另见 [CharacterGroupings](https://learn.microsoft.com/uwp/api/windows.globalization.collation.charactergroupings) |
| [zhongyang219 / TrafficMonitor](https://github.com/zhongyang219/TrafficMonitor) | 底栏精简指标与独立性能窗口的分工 |
| [wocwang / cortico-world-netease-companion](https://github.com/wocwang/cortico-world-netease-companion)、[ChissaQAQ / TaskbarLyrics](https://github.com/ChissaQAQ/TaskbarLyrics)、[Tianyu199509 / DeskBox 及问题反馈者](https://github.com/Tianyu199509/DeskBox/issues/353) | 网易云系统媒体会话的兼容性、窗口标题回退和歌词显示方式。0.5 预览版另支持用户提供的本地歌词 |
| [Microsoft / Windows-classic-samples](https://github.com/microsoft/Windows-classic-samples) 和 [notify-rs / notify](https://github.com/notify-rs/notify) | [DirectWrite 排版参考](https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/DynamicDPI/cpp/SampleElementTextBlock.cpp)、Shell 交互、目录变更通知及合并连续刷新事件的思路 |

这组项目用于研究交互、布局及系统接口。本版没有打包这些项目的源文件、图标或可执行程序。文件与任务管理改为调用已安装的独立程序。预览中的数据为示例，应用图标通过 Windows 在渲染时提供。相关商标和图标归各自权利人所有。

## Windows 接口与工程资料

- 感谢 [notify-rs / notify](https://github.com/notify-rs/notify/blob/8b60b155f591cdda3070f9ab21c870f6bbb5b84a/README.md) 对文件变更通知与轮询的说明。仅参考方案，未引入该库或复制代码。完成提醒沿用 Smooth 中 Windows 原生目录通知的思路。

- 文件与设备菜单采用 [IContextMenu](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-icontextmenu)。各组件跳转到 Windows 的 [设置 URI](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings)。
- 底栏 GPU 读数参考 [Microsoft DirectX 团队的 GPU 统计口径](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/)。
- 播放信息通过 [Windows 系统媒体会话](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager)读取。软件没有附带曲库或歌词库。

## 设置与导航的设计参考

感谢 [Microsoft PowerToys 设置搜索规范](https://github.com/microsoft/PowerToys/blob/main/doc/specs/settings-search.md)、[Microsoft WinUI Gallery](https://github.com/microsoft/WinUI-Gallery) 与 [Files 社区](https://github.com/files-community/Files) 对设置分组、搜索结果路径、键盘导航和搜索索引的公开设计示例。Aether 沿用自身的 Rust 列表、原生绘制与焦点系统，未复制上述项目代码或资源，未添加运行时依赖。

## 可选接入

- [OpenAI Codex App Server](https://developers.openai.com/codex/app-server/) 的 `account/rateLimits/read` 提供已登录账户的用量窗口。
- [Google Antigravity CLI](https://antigravity.google/docs/cli/commands/usage/) 的 `agy usage --json` 提供模型组额度。
- [DeepSeek 开放平台](https://api-docs.deepseek.com/zh-cn/api/get-user-balance/) 的 `GET /user/balance` 提供 API 账户余额。DSH 是界面里的使用场景名称，数据来自 DeepSeek。
- Windows Shell 的[文件关联](https://learn.microsoft.com/windows/win32/shell/fa-verbs)用于按当前用户注册打开动作。

如以后引入其他代码、图标、字体或项目资源，请按具体版本核对许可证、版权声明、NOTICE、修改标记和源代码提供要求，并在此更新实际使用范围。

## 0.5.0-preview.3 · 媒体与歌词

感谢 [Microsoft / WinRT API](https://github.com/MicrosoftDocs/winrt-api/blob/docs/windows.media.control/globalsystemmediatransportcontrolssession_sourceappusermodelid.md) 对媒体来源标识的说明。参考了 [amnweb / YASB 媒体组件](https://github.com/amnweb/yasb/wiki/%28Widget%29-Media) 和 [Lyricify Lite](https://github.com/Lyricify/Lyricify/blob/main/docs/Lyricify%20Lite/README.md) 对系统时间轴缺失和跳转误差的说明。本版使用原有 Rust 组件独立实现，没有引入以上项目的代码、图标或音频。

## 0.5.0-preview.4 · 托盘兼容性

感谢 [Clash Verge Rev 贡献者](https://github.com/clash-verge-rev/clash-verge-rev/blob/v2.6.0/src-tauri/src/core/tray/mod.rs) 与 [tauri-apps / tray-icon 贡献者](https://github.com/tauri-apps/tray-icon/blob/tray-icon-v0.27.0/src/platform_impl/windows/mod.rs) 提供公开实现。核对了 Windows 托盘创建、提示更新和任务栏重建时的行为，兼容处理在 Aether 中独立完成。未复制其代码或图标，也没有引入新的依赖。

## 0.5.0-preview.5 · 窗口与托盘协议

对照 [Microsoft 的 Shell_NotifyIcon 文档](https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw) 检查注册和回调版本，并查阅 [egui / eframe 的 Windows 事件循环](https://github.com/emilk/egui/blob/main/crates/eframe/src/native/run.rs) 对重绘和定时器的处理。感谢相关作者与贡献者。实现沿用项目原有的 Rust 和 Windows 原生组件，没有引入外部代码或新增依赖。

## 0.5.0-preview.6 · 待办专注

感谢 [Super Productivity 社区](https://github.com/super-productivity/super-productivity) 的[专注计时入口讨论](https://github.com/super-productivity/super-productivity/issues/5737)，以及 [Splode 与 Pomotroid 贡献者](https://github.com/Splode/pomotroid) 的番茄钟设计。参考了从任务直接开始计时、暂停时保留关联和分段休息的交互思路。实现沿用 Aether 的 Rust 状态、原生绘制和存储模块，没有引入这两个项目的代码、资源或依赖。
