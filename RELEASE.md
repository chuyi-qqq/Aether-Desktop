# Aether Desktop v0.5.0-preview.2

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.2/Aether-Desktop-v0.5.0-preview.2-Windows-x64.zip) · [校验文件](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.2/SHA256SUMS.txt) · [对应源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.2/Aether-Desktop-v0.5.0-preview.2-source.zip)

## Dock 操作更直接

- **点时间看日历**　时间和日期直接打开月历与日程。点月份切换月历和周历，点日程提醒跳到对应日期。
- **点媒体标题控制播放**　封面、标题和歌词打开独立播放器。Dock 播放键直接暂停或继续，音量提示打开声音面板。
- **工具 Dock 可独立开关**　三个按钮分别打开剪贴板历史、专注计时和待办。可拖动整组调整位置。全新配置默认显示。沿用旧布局时，在「设置 → 桌面美化 → 底栏与托盘 → 工具 Dock」开启。右键媒体卡片或时钟仍可打开主页。

## 本次修复

- **控制中心显示**　悬浮控制中心直接按最终尺寸和透明度打开，减少先暗后亮的现象。面板切换或关闭时清除残留的键盘焦点框，保留键盘导航时的提示。
- **输入法切换更及时**　修复从 Dock 选择输入法时偶尔提示“请先选中要输入的窗口”、切换后指示器仍显示旧状态的问题。单击可选择 Windows 已启用的输入法或键盘，也可单独切换中英文模式。改进同名输入法、同一语言下多个输入法和传统键盘布局的识别。第三方输入法的模式显示与切换取决于它向 Windows 提供的信息。
- **QQ 托盘图标刷新**　修复 QQ / QQNT 恢复在线或消息头像停止闪动后，Dock 可能一直显示旧图标的问题。Aether 只向对应的 QQ 窗口请求刷新，限制重试次数。若客户端仍返回灰色图标，Dock 会保留原样。多开时分别处理图标和点击，不读取聊天或更改登录状态。
- **启动工具退出后桌面继续运行**　从终端、安装程序或更新工具启动时，Aether 交由 Windows 资源管理器启动，登录自启也使用这套流程。从 Dock 启动的普通应用优先通过资源管理器打开，避免启动工具退出时连带关闭。Arke 和 Argus 仍独立管理各自的系统接管。

## 升级和试用

1. 正常退出旧版，备份 `AetherData` 并保留旧版目录。将压缩包内的 `v0.5.0-preview.2` 文件夹放到旧版本文件夹旁边。把备份的副本放到新版 `体验版\Aether.exe` 旁，不要覆盖已有数据。
2. 已按 `v版本号\体验版\Aether.exe` 结构存放的便携版，首次正常启动新版后可接续已开启的自启项。Windows 中已禁用的条目会保持禁用。其他目录结构和回退步骤见[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/RECOVERY.md)。
3. 初次试用可在程序目录运行 `.\Aether.exe --try`，保留 Windows 任务栏和快捷键。正常模式默认隐藏系统任务栏并接管部分快捷键，可在设置中选择「退出并恢复」。

## 验证范围

341 项常规测试和 8 项专项检查通过，覆盖 325 个界面场景和 153 个小尺寸面板场景。专项覆盖输入法、游戏免打扰、界面绘制和临时注册表键上的自启迁移。修复期间在 Windows 上验证了微信输入法、微软拼音和美式键盘，以及 QQ 图标重报。普通启动和 `--startup` 两轮实测中，受控启动器退出后，Aether、守护进程和通过 Dock 打开的测试程序均继续运行。未重启 Windows，未覆盖全部第三方输入法、QQ 版本和应用启动器。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/VALIDATION.md) · [完整改动](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.1...v0.5.0-preview.2)

## English

- The clock opens the calendar and agenda. Click the artwork or title for a compact player. The optional Tools Dock opens clipboard history, focus timers and tasks separately. Existing layouts can enable it in Bar and tray settings.
- Quick settings opens at its final size and opacity. Keyboard focus outlines clear when a panel closes or changes.
- The Dock follows Windows input changes faster, handles focus changes more reliably and distinguishes more installed input methods and keyboard layouts. Chinese/English mode controls depend on support from the active input method.
- Stale QQ and QQNT tray icons trigger a targeted refresh. Aether keeps the icon supplied by the client and routes clicks separately for each window.
- Windows Explorer now starts Aether for normal launches and sign-in. The Dock also prefers Explorer for regular apps so they can stay open when the original launcher exits.

Quit the old copy, back up `AetherData` and place a copy next to the new executable. Keep the two version folders side by side for sign-in migration. See the [English guide](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/README.en.md) for details.

Based on [Smooth](https://github.com/fursonek/smooth) by fursonek and contributors. Released under GPL-3.0-only. [Credits](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/CREDITS.md) · [Modifications](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/MODIFICATIONS.md) · [Third-party notices](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.2/THIRD_PARTY.md)
