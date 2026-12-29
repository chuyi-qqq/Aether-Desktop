# Aether Desktop v0.5.0-preview.1

Windows 11 x64 · 便携预览版 / Portable pre-release

## 简体中文

**这次可以直接在 Dock 选输入法了。** 单击输入法名称或箭头，选择 Windows 已启用的微信输入法、微软拼音或美式键盘。勾选标记表示当前项。「中」「英」是中文输入法的两种模式，「EN」是英文键盘。中键轮换，右键打开语言设置。

- **升级自启**　正常启动新版后，符合目录规则的旧版自启命令会指向新版。手动关闭、Windows 禁用和试用模式都会保留原状态。
- **Dock 歌词**　在「效率工具 → 媒体与主页」开启媒体中心和 Dock 歌词，选择本地 LRC 目录。支持单行、双行、增强 LRC 逐字高亮及平滑滚动。网易云音乐最小化时无需打开它的桌面歌词。
- **进度为零时**　可以从观察到的自然切歌开始估时，或开启「本地音频校时」并提供有权使用的同版同名 WAV、FLAC 或 MP3。校时使用本机播放输出的频谱，不保存录音，不联网下载歌词。没有可靠位置时显示曲名。混音、重复段和不同版本可能导致定位失败。
- **设置和游戏**　布局页集中显示常用开关状态。Ctrl + F 搜索，方向键选择，Enter 跳转，Esc 返回。游戏保护生效后暂停输入法轮询、歌词刷新和校时。Arke 与 Argus 的系统接管仍由各自管理。

### 下载与升级

1. 下载 **Aether-Desktop-v0.5.0-preview.1-Windows-x64.zip**。建议用随附的 `SHA256SUMS.txt` 核对文件。解压至可写目录，保留 `v0.5.0-preview.1\体验版\Aether.exe` 这层结构。
2. 升级前阅读[恢复说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.1/RECOVERY.md)。正常退出旧版，备份 `AetherData`，把副本放到新程序旁。保留旧版以便回退。自动接续自启要求新旧版本文件夹同级，且两版程序都放在各自的「体验版」中。旧版程序若直接放在解压根目录且已开启自启，请先在旧版关闭，升级后在新版重新开启。
3. 初次使用可在程序目录运行 `.\Aether.exe --try`。退出试用后双击程序进入正常模式。正常模式默认隐藏系统任务栏并接管部分快捷键，设置左下角可「退出并恢复」。

327 项常规测试通过。两款中文输入法与美式键盘在隔离进程内进行了跨线程切换，另有 300 个界面场景通过检查。尚未全面验证真实歌曲与人声的同步误差、高权限输入框、重新登录和多屏全屏游戏。反馈前请遮住账号、路径和消息内容。

[功能与使用限制](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.1/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.1/VALIDATION.md) · [完整改动](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.4.9-rc.1...v0.5.0-preview.1)

## English

- **Input switcher** — Click the Dock indicator to choose an enabled Windows input method, including WeType, Microsoft Pinyin and the US keyboard. Chinese and English modes have a separate menu action. Middle-click cycles through inputs.
- **Local lyrics** — Choose one or two lines and use enhanced LRC for word highlighting. NetEase Cloud Music can stay minimized. When the Windows timeline is missing, Aether can estimate time after a track change or match playback against a local, authorized copy of the same recording. Mixing, repeated sections and different recordings can prevent a match. Lyrics and audio are not bundled.
- **Settings and games** — Search settings with Ctrl + F and navigate results with the arrow keys. Game protection suspends lyric updates, audio matching and input polling. Arke and Argus retain independent control of their system integrations.

Download the **Windows-x64.zip** asset and extract it to a writable folder. Quit the old version and back up `AetherData` before copying it next to the new executable. Keep the previous version. An enabled startup entry follows a normal upgrade when both versions use sibling `v…\体验版\Aether.exe` paths. For an old flat installation, turn off startup in that copy first and re-enable it in the new one. Run `.\Aether.exe --try` to preview alongside the Windows taskbar.

327 standard tests passed. Input switching was tested in an isolated process. Real-song alignment, elevated apps, Windows sign-in and multi-monitor fullscreen games still need broader testing. Some controls are in Chinese.

Based on [Smooth](https://github.com/fursonek/smooth) by fursonek and contributors, released under GPL-3.0-only. The matching source ZIP, [credits](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.1/CREDITS.md), modification history and third-party notices accompany this release.
