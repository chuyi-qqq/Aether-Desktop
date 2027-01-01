# Aether Desktop 0.5.0-preview.14 修改说明

Aether Desktop contributors 于 2026-12-27 至 2027-01-02 修改 [fursonek / Smooth 0.6.0](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f)。保留上游许可和原作者信息，详见[来源与致谢](CREDITS.md)。

## 0.5.0-preview.14 · 2027-01-02，开始菜单应用库

- 修改 core 的搜索配置与多语言文本，保留老版配置兼容。修改 platform 的应用标识读取，保留系统工具的相对路径，不保留快捷方式参数。
- 在 shell 后台任务中读取并匹配 Windows 自带的开始菜单分类表。增加分类文件夹、应用移动菜单、列表切换、内容过渡与返回位置恢复。补充配置、分组、系统分类和交互测试。沿用现有 windows 依赖，启用存储压缩接口。

## 0.5.0-preview.13 · 2027-01-01，星屿与桌面交互

- 修改 shell、compose、motion、core 和 platform。为独立顶部灵动岛新增布局、命中、收起计时和共享封面动效。复用现有音频与播放控制，增加游戏及面板避让。
- 撤回实验性系统设置替代窗口、快捷键与路由。控制中心和设置页保留 Windows 设置直达按钮，恢复系统原生行为。
- 取消桌面首页布局预设。修改按压、悬停、选中与切页效果，修正媒体图标及标题边界。并行准备图形设备，提前提交首帧。补充隔离窗口、系统入口和合成渲染检查。

## 0.5.0-preview.12 · 2027-01-01，声音与设备

- 重绘控制中心、主音量与应用混音器、Wi-Fi、蓝牙和电源面板。以 Direct2D 绘制耳机、音箱、风机和电量图形。增加五条本地面板命令，补齐 15 种界面翻译。
- 更新 Windows 音频会话合并和静音逻辑、无线网络重检、蓝牙电量匹配。收窄设备面板刷新范围，避免无关的亮度和电源查询。
- 扩展隐藏窗口、离屏布局、异常设备和自启迁移测试。没有改变设置结构、常驻进程和依赖。

## 0.5.0-preview.11 · 2027-01-01，开始菜单与工作台

- 新增开始菜单面板入口和仅限本地的命令筛选，支持全角前缀和键盘选择，过滤迟到的文件结果。
- 剪贴板支持已固定和链接分类，筛选时限制清除动作，给普通短文本提供待办草稿入口。待办编辑保留计时关联和原有输入框草稿。更新 15 种界面翻译及原生绘制。
- 扩展隐藏窗口、布局和启动迁移测试。沿用此前的数据文件结构和原有依赖。

## 0.5.0-preview.10 · 2027-01-01，灯塔天气与 Dock

- 新增 views/forecast.rs，使用原生 Direct2D 绘制天气符号、灯塔海岸、温度曲线和逐日温差。按可用数据决定高度，短窗口复用现有滚动区域。沿用同一 Open-Meteo 请求，增加小时昼夜字段。过滤缺失的温度和无效区间，按当地日期判断今天。
- 调整状态区、工具 Dock、性能图和活动应用标记。控制中心区分开关和详情箭头，保留滑杆拖动区域及后台图标的原有处理方式。不增加定时器、常驻进程或依赖。
- 增加天气解析、极端温差、紧凑布局、实际点击入口及从个位数到两位数预览版的自启迁移测试。

## 0.5.0-preview.9 · 2027-01-01，松岚与唱片播放器

- 在原生 Direct2D 绘制中复用山景，增加松林、昼夜配色和四种风格的预览卡。「松岚」是可选项，沿用 look.finish。设置页支持搜索风格名称和单选状态。
- 调整独立播放器和专注面板的尺寸、绘制与点击范围。在 Dock 使用唱片封面、分段音量和专注状态色。通过现有 Windows Composition 表达式调整图标悬停的幅度和邻近范围。
- 更新 15 份翻译，新增渲染与交互测试。未添加依赖、后台轮询或常驻进程。

## 0.5.0-preview.8 · 2026-12-31，玻璃风格

- 在原有 Rust 与 Direct2D 绘制流程中增加两套明暗配色。用程序绘制日历山景、控件边缘、色样、进度环和活动标记。用原有 Windows Composition 窗口显示。
- 改进 Dock、应用启动器、速算、媒体、日历、专注和待办的状态提示与层次。更新亮度和音量的拖动区域，保留经典样式和原有键盘操作。
- 将选择保存于 look.finish。旧配置缺少此键时沿用已有主题、背景、强调色与透明度。增加三种风格的渲染参数、设置切换和小屏回归测试。无新依赖。

## 0.5.0-preview.7 · 2026-12-31，开始菜单速算

- 新增 Rust 本地换算、日期推算、日期间隔和色值解析。复用现有计算器、日期、颜色与日历组件。补全各界面语言的操作文字，增加可编辑示例和键盘操作。
- 让速算独立处理输入和错误提示，忽略迟到的文件匹配。修正计算器复制操作的按钮文字。沿用现有 Dock 布局、快捷键与个人数据格式，没有新增外部依赖。

## 0.5.0-preview.6 · 2026-12-31，待办与专注

- 在工具 Dock 的待办面板增加未完成筛选。主页和待办清单支持最近一次删除的限时撤销，复用现有单次调度。
- 专注面板支持从待办开始、暂停加时、结束后继续或休息。每轮生成独立的本地标识。存储、界面、命令、右键、Dock 提示、Windows 集成和渲染检查同步更新。
- 更新 15 份翻译表及英文默认文字。计时、任务关联与旧版 JSON 兼容。未增加依赖、联网功能或独立后台进程。

## 0.5.0-preview.5 · 2026-12-31，交互与资源调度

- Windows 托盘按更新标志读取文本，点击目标使用应用最新声明的通知格式。输入法选择器区分唯一传统替代布局与多个配置共享的布局。
- 分开处理显示器电源和会话锁定。桌面不可见时暂停绘制、设备面板扫描和可见性相关采样。按系统时间的毫秒边界刷新时钟。游戏接管时释放媒体订阅，恢复后重新连接。
- 播放进度拖动绑定到当前媒体项，切换时取消旧操作。限制切歌估算的观察间隔，避免媒体事件持续推迟校时。按时间戳合并双语 LRC，并复用原有逐字高亮。
- 修复配置与渲染时语言标识大小写不一致的问题。变更集中于 core 的语言与配置、platform 的托盘与媒体、shell 的应用调度、窗口、输入、歌词、渲染和测试。延用原许可及依赖。

## 0.5.0-preview.4 · 2026-12-31，托盘接管

- 修复 Windows 接受图标更新而本地缓存缺失时向应用错误返回失败的问题。桌面恢复后有条件地向 tray-icon 宿主请求完整注册，按窗口和进程去重。所有托盘项校验窗口归属。
- 提示缺失时只显示应用名。Clash Verge 仅显示名称，避免将订阅配置名带入托盘提示或辅助功能树。保留应用提供的图标和点击回调。

## 0.5.0-preview.3 · 2026-12-31，本地验证版

- 在日历面板复用分段滚动和键盘导航。按天生成日程标记时一次遍历事件，展开列表时才排序。待办保留完整输入，新建项目自动进入视野。
- 分离播放进度和倒计时的重绘范围。计时改为按截止时间调度，随状态变化保存和恢复，游戏免打扰延伸到媒体动画。工具组只在实际绘制待办图标时统计数量。
- 修正状态区滚轮作用范围、工具展开位置和同应用多播放会话选择。完善媒体事件订阅失败时的清理、网易云零位置处理和连续输出切歌估算。
- 扩展日历滚动、可见性、紧凑尺寸、游戏与自启接续测试。外部依赖及许可保持不变。

## 0.5.0-preview.2 · 2026-12-31，工具 Dock 和控制中心

- 新增可开关和拖动的工具组件，复用剪贴板历史、计时状态与待办数据。新建布局在应用图标后加入工具 Dock。已有自定义排列保持不变。
- 控制中心取消整层淡入和缩放，从其他页面返回时跳过交叉淡入。修正面板与菜单切换时遗漏的焦点框清理。补充配置往返、控件命中、紧凑布局和快速重开测试。

## 0.5.0-preview.2 · 2026-12-31，拆分 Dock 面板

- 时钟打开月历与日程，媒体标题打开播放控制，音量提示打开声音面板，日程提示定位到对应日期。主页保留计时和列表工具，缩短空白列表。保留原有日历配置，用于控制主页的日期入口。
- 调整面板定位、右键菜单、读屏标题和刷新条件，增加不同缩放比例下的按钮命中与面板内容检查。沿用现有 Rust 渲染与交互实现。

## 0.5.0-preview.2 · 2026-12-31，独立启动修复

- 普通启动和登录启动会检查当前 Windows 桌面进程。外部启动器发起的启动请求由资源管理器接手，常驻实例负责单实例互斥、任务栏和守护进程。安装后首次启动也交给桌面。保留已运行实例的设置入口、静默登录启动、试用与隔离测试行为。
- Dock 普通应用优先通过桌面启动，保留原有管理员启动、游戏协议、Arke 和 Argus 的处理。未新增服务、计划任务、轮询线程或自启动项。
- 改动涉及平台应用启动、程序入口、安装与守护逻辑。添加路径、启动交接和隔离测试。依赖和设置格式均未改变。新增 preview.1 升级至 preview.2 后再启动旧版的自启回归检查。

## 0.5.0-preview.2 · 2026-12-30，QQ 托盘修复

- 在原有两秒托盘检查中，对灰色、取图失败及头像闪动后沿用旧图的 QQ / QQNT 托盘窗口定向请求重报。按窗口和进程合并请求，闪动时等待，收到新彩色状态后停止。持续灰色会退避并暂停，QQ 再次进入前台或系统恢复时可复查。未新增线程、定时器、网络访问或账号状态检测。
- 固定同一程序和图标编号的多个 QQ 实例时，按窗口分别绘制和路由点击。图标列表换位后取消跨窗口双击，重新核对接收进程。保留原有固定键和设置格式。
- 修改平台托盘模块、Dock 托盘布局与绘制、主窗口事件处理和对应测试。未引入新依赖。

## 0.5.0-preview.2 · 2026-12-30，输入法响应修复

- 订阅 Windows 输入配置通知，结合前台窗口、输入语言和快捷键状态触发刷新。复用原有的按键处理，不新增键盘钩子。状态变化只刷新输入法菜单与 Dock 状态组件。
- 保留菜单打开前的模式，处理 Aether 已是前台窗口的选择路径，合并重复刷新请求，优先处理用户选择。补充传统输入法与键盘的名称、可用布局和同名项识别。

## 0.5.0-preview.1 · 2026-12-30，本地输入法修复

- 单击 Dock 输入法按钮显示 Windows 已启用的输入法和键盘。按完整配置标识选择同语言输入法，独立显示中英文模式并保留中键轮换、右键设置。补充窄屏、滚动列表、当前选择标记、读屏名称及焦点恢复。
- 使用现有 windows 依赖的 TextServices 功能。后台线程按需刷新选项，切换前确认前台窗口，切换后复核布局或输入法标识。新增隐藏跨线程测试和 Dock 点击检查。
- 开始菜单只在需要非 ASCII 首字分组时创建 Windows 排序服务，避免纯英文样本提前初始化该服务。

## 0.5.0-preview.1 · 2026-12-29，开发预览

- 布局首页增加常用设置状态与入口，导航、搜索和开始面板共用定位信息。搜索支持键盘选择、保留返回位置和未开启功能的上级开关提示。调整快捷面板、媒体页、右键菜单及恢复预设确认。
- Shell 的安装及启动逻辑只在正常启动成功后接续相同项目较低版本的启动命令。保持原启动项名，不写入 Windows 禁用状态。试用、自启动、测试、自定义数据目录均不自动迁移。
- Dock 增加输入法模式读取、前台校验、中英切换和 Windows 输入法轮换。只询问模式位，不读取输入内容。保留独立 Arke 与 Argus 路由。
- 媒体服务区分系统进度与观察切歌后的估算。增加本地 LRC、单行、双行、增强 LRC 的逐字合成动画。用户可选择通过同名参考音频的频谱变化自动定位。未增加网络服务、第三方编解码器或新的 Cargo 包。
- 修改 core 配置、platform 音频及媒体会话、shell 的状态、任务、动作、设置、菜单、绘制、交互和测试。继续使用原生 Rust、Win32、DirectWrite、Direct2D、Windows Composition。详见[使用与限制](PREVIEW.md)。

## 0.4.9-rc.1 · 2026-12-28

- 固定托盘使用与主应用相同的纹理倍率。获取到本地高清图标后，先核对实时图案，再决定是否替换。保留未读提示和状态变化的优先级。按深浅色主题缓存对比度判断，统一应用抽屉、托盘和管理列表的低对比图标衬底。
- 优化玻璃边缘、阴影、图标对齐和面板收起时间。固定托盘的悬停动画可被下一次移动打断。快速重开同一面板时清除上次的焦点与索引，重置滚动位置并保留设置搜索的定位。
- 应用抽屉的字母索引随可用高度换列，支持滚轮、点击和键盘焦点引起的滚动。末尾多个分组共用滚动终点时保留点击的字母。
- 补充托盘状态、主题对比度、抽屉索引、键盘和面板复用检查。未新增依赖，未修改文件关联或自启策略。

## 0.4.8 · 2026-12-28

- 开始菜单按名称与目标去重，过滤常见卸载和文档新建等快捷动作。列表、应用数与字母索引共用可见分组。按启动程序与参数识别微信输入法的传送和录音入口，保留主程序。搜索和手动固定使用完整应用目录。其他软件不会仅因共用启动程序就被合并。
- 对小尺寸托盘位图在缓存生成时做带边界限制的插值，将绘制位置对齐物理像素。识别 QQ 在线和 G HUB 常态小图标后，复用本机应用图标缓存，按实时颜色绘制 QQ 在线点。头像、未识别状态、高清资源缺失时保留原图。其他应用尝试在后台读取本地固定磁盘上的程序图标，仅当缩小后与实时图逐通道近似时才替换，状态图变化时丢弃匹配结果。固定和展开托盘共用此规则。没有分发第三方图标资源。
- 先按到达顺序保存、投递托盘更新，再向 Explorer 转发，防止同步重入让旧头像覆盖新图标。
- QQ 和 QQNT 的全不透明方形帧按临时图标处理。检测到新状态图标时直接显示，透明间隔使用此前的状态图标。若停止更新，则在静默 3 秒后的下一次托盘检查恢复，通常约 3–5 秒。首次遇到头像且无历史图标时尝试提取本地 QQ 程序图标。若取图失败，使用 Windows 默认应用图标。两者均失败时保留可点击的现有图标，稍后重试。
- 重新注册时清空旧临时状态，隐藏和删除仍服从应用请求。不读取聊天内容，不将头像写入配置。无法识别进程、透明边缘头像、完全不透明的常态图标可能影响判定。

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
