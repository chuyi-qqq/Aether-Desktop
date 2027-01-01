<p align="center">
  <strong>简体中文</strong>　·　<a href="README.en.md">English</a>
</p>

![Aether Desktop · 暮色下的悬浮 Dock，依次显示音乐、应用、性能曲线和系统状态](docs/images/aether.png)

<p align="center">
  <strong>为 Windows 11 做的一条悬浮 Dock，和一套随手可用的桌面面板。</strong><br>
  Rust　·　Windows 原生合成　·　x64 便携版　·　GPL-3.0
</p>

<p align="center">
  <a href="https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/Aether-Desktop-v0.5.0-preview.14-Windows-x64.zip"><strong>下载 Windows 版 ↓</strong></a>　·
  <a href="https://github.com/chuyi-qqq/Aether-Desktop/releases/tag/v0.5.0-preview.14">v0.5.0-preview.14 预发布</a>　·
  <a href="#快速上手">快速上手</a>　·
  <a href="RECOVERY.md">升级与恢复</a>　·
  <a href="https://github.com/chuyi-qqq/Aether-Desktop/issues">反馈问题</a>
</p>

**v0.5.0-preview.14**　开始菜单新增分类文件夹。优先使用 Windows 自带分类，右键应用可以更正。点「A–Z」切回字母列表。

**灵动岛默认关闭。** 在「设置 → 桌面美化 → 布局」中开启，关闭设置面板后点击主屏顶部，即可控制音乐或打开日历、专注、待办和暂存。Win + I、控制中心和设置页的「Windows 设置」按钮都打开系统自带的设置。

<img src="docs/images/orbit-0513.png" width="48%" alt="展开灵动岛控制播放和进度"> <img src="docs/images/orbit-tools-0513.png" width="48%" alt="切换到日历、专注、待办和暂存">

![从左到右依次是双行歌词、性能曲线、常用应用、工具 Dock 与月日卡](docs/images/dock-0510.png)

[本版更新说明](RELEASE.md)　·　[功能与使用说明](PREVIEW.md)　·　[验证结果和已知限制](VALIDATION.md)

## 开始菜单应用库

按 Win 打开应用库，点文件夹查看同类应用。右键应用选择「移到分类…」，点第一行恢复自动归类。手动调整只保存在 Aether 中。Windows 的分类数据因系统版本而异，未命中时会在本地补充判断。[了解分类和键盘操作](PREVIEW.md#开始菜单应用库)

<img src="docs/images/start-0514.png" width="49%" alt="开始菜单中的快捷卡片、分类文件夹和字母列表入口"> <img src="docs/images/start-folder-0514.png" width="49%" alt="打开分类文件夹后查看应用和返回按钮">

## 从开始菜单直达面板

点搜索框下的日历、待办、专注或命令卡。专注卡会打开计时器，点「开始」才计时。紧凑布局和经典风格可以用搜索框旁的 `>` 按钮。

<img src="docs/images/commands-0513.png" width="47%" alt="开始菜单中的 14 个面板命令">

输入 `>rl` 按回车打开日历，`>db` 打开待办，`>jtb` 打开剪贴板。也可以只输入 `>` 或全角 `＞`，按上下键选择，Esc 返回。命令模式只匹配[14 个本地面板](PREVIEW.md#快速打开面板)，不查文件或网页，也不执行系统命令。

## 声音与设备

点 Dock 上的喇叭，选择播放设备、调节主音量，或单独将某个应用静音。在「活跃」中可以找到正在使用音频的应用。控制中心里的网络和蓝牙卡片打开设备详情。Wi-Fi 显示信号质量，蓝牙设备在 Windows 提供数据时显示电量。

<img src="docs/images/sound-0513.png" width="46%" alt="耳机、音箱与分应用音量"> <img src="docs/images/bluetooth-0513.png" width="46%" alt="深色模式下的蓝牙设备和低电量提示">

## 灯塔天气

在 **设置 → 效率工具 → 天气与日历** 选好城市，点 Dock 的天气图标或温度查看预报。灯塔旁的天空跟随当地的昼夜和天气。使用纯色背景或关闭 Windows 透明效果时，面板会换成简洁的天气图标。

<img src="docs/images/weather-0510.png" width="48%" alt="日间海岸和未来几小时的温度曲线"> <img src="docs/images/weather-storm-0510.png" width="48%" alt="雷暴天气下的灯塔和五日温度范围">

曲线通常每两小时显示一个读数，下面标出不低于 10% 的降水概率。五天的温度条共用同一刻度，方便比较哪天早晚温差更大。小屏幕可以在面板里滚动。

宽屏中文单栏会在时钟旁显示月日卡，在时间下方显示星期。窄屏和双栏沿用紧凑时钟。点时间或日期都能打开日历。

## 松岚与唱片播放器

在 **设置 → 桌面美化 → 颜色与动效 → 玻璃风格** 直接对比极光、暮霞、松岚和经典。松岚的日历和专注面板会随明暗主题切换日光与月色。想保留紧凑的播放器和专注面板，可以选择「经典」。

<img src="docs/images/style-059.png" width="49%" alt="四种玻璃风格的预览卡，已选松岚"> <img src="docs/images/player-059.png" width="49%" alt="唱片式封面、进度条与播放控制">

点 Dock 的曲名或封面查看播放器。没有专辑封面时会显示应用图标。右侧播放键可以直接暂停或继续，调节音量时会出现分段刻度。

## 从 Dock 打开你的桌面

固定常用应用，切换窗口，把音乐和性能曲线留在手边。需要安静时，打开游戏免打扰，让 Aether 在游戏进入前台时收起界面、暂停提示音并交还快捷键。

<img src="docs/images/calendar-059.png" width="43%" alt="松岚浅色日历和当天日程"> <img src="docs/images/quick-0510.png" width="44%" alt="控制中心的连接状态、亮度与音量滑杆和后台图标">

*配图使用演示数据。开始菜单由 preview.14 绘制，灵动岛、命令列表、设备面板和布局页由 preview.13 绘制，部分配图沿用早期版本。*

| 打开哪里 | 可以做什么 |
| --- | --- |
| **天气图标或温度** | 查看体感温度、风速、湿度、降水概率和五日温度范围。 |
| **时间和日期** | 查看月历，点击月份切换月视图和周视图，选一天查看或添加日程。 |
| **媒体标题和封面** | 打开播放器，拖动进度条、切歌或选择播放来源。可用功能取决于播放器。Dock 上的播放键直接暂停或继续。 |
| **工具 Dock** | 从左到右依次是剪贴板历史、专注计时、待办。点图标直达对应面板，可沿底栏拖动整组。 |
| **主页** | 右键时钟或媒体卡片，选择「打开主页」，集中查看暂存区、待办和计时。 |
| **开始菜单** | 固定常用应用，按字母或中文拼音首字母跳转，也可以直接搜索应用、文件和网页。 |
| **快捷设置** | 查看 Wi-Fi 和蓝牙设备，切换声音输出，调节音量和受支持显示器的亮度。 |
| **窗口和托盘** | 用 <kbd>Alt</kbd> + <kbd>Tab</kbd> 预览窗口，输入文字筛选。常用后台应用可以固定到托盘区。 |
| **性能监控** | 在 Dock 查看 CPU、内存和 GPU 的近期走势。点击性能组件可请求打开 Argus 性能页。 |

## 在开始菜单里速算

点「速算」或输入 `=`，选择示例后可以直接替换数字。输入 `100Mbps转MB/s` 得到 12.5 MB/s，输入 `今天+30天` 可查看日期并打开当天日历。输入 `#5683FF` 可以预览色块，并按 HEX、RGB 或 HSL 复制。速算模式在本机计算，不混入文件和网页搜索结果。

<img src="docs/images/tools-058.png" width="620" alt="六类速算示例">

## 工具 Dock

![工具 Dock 的三个图标依次为剪贴板、专注、待办](docs/images/workspace-0510.png)

在 **设置 → 桌面美化 → 底栏与托盘 → 工具 Dock** 开关整组。全新配置默认显示。升级会保留已有组件顺序，若未显示可在这里开启。运行中的计时会点亮专注图标，待办右上角的小点代表仍有任务未完成。隐藏工具区不会清空记录或结束正在进行的计时。

### 把链接留到稍后处理

剪贴板收集默认关闭。开启后，按 Ctrl+Tab 切换分类，Ctrl+P 固定或取消固定。选「链接」，右键点击要保留的记录，选「添加待办事项」。检查草稿，按回车或点加号保存。已有草稿时不会替换。只有回到「全部」并清空搜索，才能批量清除未固定项。

<img src="docs/images/clips-0511.png" width="53%" alt="筛选链接并查看网址"> <img src="docs/images/todos-edit-0511.png" width="44%" alt="深色待办清单中的进度卡和改名操作">

点待办文字或铅笔改名，按 Enter 保存，Esc 取消。点左边的方框标记完成。经典风格下可以右键编辑。

### 从一条待办开始专注

点清单图标，选择「未完成」，再点任务右侧的靶心。专注时长沿用你的设置。暂停时，工具 Dock 的靶心会显示暂停标记。

<p>
  <img src="docs/images/todos-0511.png" width="40%" alt="待办清单中每条未完成任务右侧都有靶心按钮">
  <img src="docs/images/focus-059.png" width="47%" alt="关联待办的专注面板，可暂停、加时、结束或完成待办">
</p>

点「结束」只停表，点「完成待办」会同时停表并勾选任务。倒计时归零不会自动勾选。专注期间仅静音 Aether 的提醒。

## 在 Dock 切换输入法

<img src="docs/images/input-050.png" width="288" alt="选择微信输入法、微软拼音或美式键盘，也可以切换当前输入法的中英文模式">

单击输入法名称、模式标记或箭头，选择 Windows 已启用的输入法或键盘，勾号标出当前项。第三方输入法能否显示、切换中英文模式取决于它向 Windows 提供的信息。中键轮换，右键打开 Windows 语言设置。「中」「英」代表当前中文输入法的模式，「EN」代表英文键盘。可在 **设置 → 桌面美化 → 底栏与托盘** 关闭指示器。

## 换一种布局

![双栏模式将系统状态放在屏幕上方，音乐和常用应用保留在底部](docs/images/dawn.png)

在「桌面美化 → 布局」开启「顶部状态栏」即可分成两栏。关闭后，状态区回到底栏。切换时保留原有组件顺序。

在 **设置 → 桌面美化** 中调整灵动岛、对齐方式与大小。拖动组件的空白处即可重排，也可以按住 <kbd>Alt</kbd> 拖动任意图标来移动整段。找不到选项时，按 <kbd>Ctrl</kbd> + <kbd>F</kbd> 搜索名称或快捷键，按 <kbd>Enter</kbd> 跳转。

![浅色设置页，展示灵动岛开关、对齐选项、底栏尺寸和右上角的设置搜索框](docs/images/layout.png)

## 快速上手

1. 下载 [Windows x64 便携包](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/Aether-Desktop-v0.5.0-preview.14-Windows-x64.zip)，解压到可写目录。已有旧版请先看[迁移说明](RECOVERY.md)。
2. 退出其他 Aether 副本。在 `v0.5.0-preview.14\体验版` 文件夹里打开 PowerShell，先试用。此模式保留 Windows 任务栏和系统快捷键。

   ```powershell
   .\Aether.exe --try
   ```

3. 想正式使用时，先退出试用实例，再双击 **Aether.exe**。正常模式默认隐藏 Windows 任务栏并接管部分按键。随时可在设置左下角选择 **退出并恢复**。

**保留设置与自启**　正常退出旧版，备份 `AetherData`，将副本放在新程序旁边。若新旧两版都使用同一父目录下的 `v版本号\体验版\Aether.exe` 结构，新版首次正常启动后会接续已开启的自启项。若旧版直接放在解压根目录，请先在旧版关闭自启，再在新版按需启用。Windows 已禁用的启动项保持禁用。

> [!IMPORTANT]
> **从 0.4.6 或更早版本升级**　如果旧版接管过目录、磁盘或“此电脑”，请在移动或删除旧程序前，用旧版设置关闭关联，或在原路径运行旧程序的 `--restore-folders`。退出后备份 `AetherData`，再把副本放到新程序旁边。0.5.0-preview.14 不会自动清理其他路径的关联。

### 文件管理和任务管理

- **[Arke](https://github.com/Koimsurai/Arke)**　0.5.0-preview.14 仅保留启动偏好和只读状态检查。文件夹与 <kbd>Win</kbd> + <kbd>E</kbd> 由 Windows 或 Arke 管理。关闭 Aether 里的「优先使用 Arke」不会撤销 Arke 自己的系统接管。
- **[Argus](https://github.com/Ray-lea/Argus)**　可从 Dock 打开任务管理或性能页。是否让 Aether 处理 <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Esc</kbd> 可单独设置。

两款应用均为可选项，各自安装和更新。未识别到安装版或无法创建进程时，Aether 请求 Windows 打开对应工具。若系统另有关联，Windows 仍可能转交给第三方。

<details>
<summary><strong>常用命令与故障恢复</strong></summary>

在程序所在目录运行。退出、恢复任务栏和清理旧关联是三个独立操作。

| PowerShell 命令 | 用途 |
| --- | --- |
| `.\Aether.exe --quit` | 正常退出使用同一数据目录的 Aether，交还任务栏 |
| `.\Aether.exe --restore` | 异常退出后恢复 Windows 任务栏 |
| `.\Aether.exe --folder-status` | 只读检查 Arke 注册线索、Aether 旧关联与任务管理器入口 |
| `.\Aether.exe --restore-folders` | 只恢复能确认属于当前程序路径的旧关联 |
| `.\Aether.exe --files [目录]` | 启动文件管理器。标准 UNC 共享路径交给 Windows |
| `.\Aether.exe --tasks` / `--performance` | 打开任务管理器或请求性能页 |

注册状态不能证明第三方热键正在运行。详见[升级与恢复](RECOVERY.md)。

</details>

<details>
<summary><strong>媒体中心、游戏和截图</strong></summary>

Dock 显示曲名、歌手、播放状态和可用封面。进度与控制能力取决于播放器。网易云音乐 Windows 版可在「设置 → 系统」开启 SMTC。若播放器未提供媒体会话，Aether 会尝试从活跃音频应用和网易云主窗口标题识别曲目。在「效率工具 → 媒体与主页」开启「Dock 歌词」，点击「本地歌词目录」，把 UTF-8 格式的 LRC 文件放进去。打开「双行歌词」后，同一时间戳的原文与译文会分两行显示。网易云音乐最小化时无需打开桌面歌词。若系统进度为零，可从自然切歌开始估时，或用同版同名本地音频校时。中途接入或跳转后可能暂时只显示曲名。[同步条件与限制](PREVIEW.md)

可以按程序名添加窗口化游戏，或保护所有全屏应用。免打扰只控制 Aether 自己的提醒和声音。QQ、微信截图会结合窗口样式判断，特殊全屏或多屏场景仍可能误判。

</details>

<details>
<summary><strong>隐私、联网和可选的 AI 额度</strong></summary>

- 便携版把偏好、日程和待办保存在程序旁的 `AetherData`。剪贴板收集、Codex 完成提醒和三项额度查询默认关闭。
- 开启完成提醒后，Aether 在本机检查 Codex 会话日志的新增内容，识别完成事件，不上传或另存对话正文。休眠、日志截断或超长记录可能造成漏报。
- 额度来源可分别启用。Codex 使用官方 App Server 的套餐窗口，Antigravity 使用已登录的 `agy` CLI，DSH 显示 DeepSeek API 账户余额。余额不能代表第三方订阅剩余额度。查询可能联网并需要相应授权，详见[接口来源](CREDITS.md)。
- 天气和网页搜索可能将地点或搜索词发送给服务方。Aether 不自动更新。反馈时请遮挡用户名、路径和通知，勿上传数据目录、密钥、会话文件或完整崩溃日志。

</details>

## 构建与验证

在 Windows x64 上使用 Rust 1.90 或更高的兼容工具链。依赖版本由 `Cargo.lock` 固定。

```powershell
cargo build --release --locked -p smooth-shell
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p smooth-shell component_matrix -- --ignored --test-threads=1 --nocapture
```

最后一项需要 Windows 图形环境。查看[验证记录和绘制耗时对比](VALIDATION.md)，了解测试范围与实机验证限制。离屏耗时不能直接换算成桌面帧率。

## 来源与许可

Aether Desktop 基于 fursonek 与 Smooth 贡献者开发的 [Smooth 0.6.0](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f) 独立修改和维护，按 [GPL-3.0-only](LICENSE) 发布。感谢原作者、贡献者和各参考项目的维护者。

[来源与致谢](CREDITS.md)　·　[修改说明](MODIFICATIONS.md)　·　[第三方许可](THIRD_PARTY.md)　·　[历史版本](https://github.com/chuyi-qqq/Aether-Desktop/releases)
