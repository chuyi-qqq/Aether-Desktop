# Aether Desktop v0.5.0-preview.14 · 开始菜单应用库与 Windows 优先分类

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/Aether-Desktop-v0.5.0-preview.14-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/Aether-Desktop-v0.5.0-preview.14-source.zip) · [English](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.14/README.en.md)

**按 Win 打开开始菜单，同类应用现在收在一个大文件夹里。** 不用记住软件名的第一个字，点「影音播放」「开发工具」或「系统工具」就能看见这一类应用。喜欢按首字母或拼音找应用，可以切到 **A–Z**。下次打开会沿用你的选择。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.14/docs/images/start-0514.png" width="48%" alt="浅色应用库，文件夹显示图标和应用数量"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.14/docs/images/start-folder-0514.png" width="48%" alt="深色模式下展开的系统工具文件夹">

## 应用怎么分类

- **先用 Windows 的分类。** Aether 在后台读取本机开始菜单分类表，用应用标识、包系列和程序路径匹配，再把相近类别合并显示，例如音乐与视频同放在「影音播放」。
- **缺少分类时再补充。** Windows 版本不同，分类表也可能不同。表不可用或找不到对应项时，Aether 会用本机快捷方式、Steam 标识或应用名称辅助判断。仍无法识别的应用归入「其他应用」。分类过程无需联网。
- **可以自己改。** 右键应用，选择「移到分类…」。手动选择优先，点菜单第一行可恢复自动分类。第一行显示「Windows」表示来自系统分类表，「自动」表示本地判断。调整只保存在 Aether 内，不移动快捷方式，也不改 Windows 开始菜单。

## 浏览与搜索

- 文件夹显示真实应用图标和数量。固定区默认显示一排，点「更多」展开。最近使用移到分类下方。
- 在文件夹里直接输入就能搜索全部应用。按 Esc 清空搜索，再按一次返回应用库，保留之前的浏览位置。
- 用 Tab 移动焦点、Enter 打开、Shift + F10 调出右键菜单。关闭「显示所有应用」时，仍可使用固定区和搜索。

## 升级与试用

**已有用户**请先正常退出旧版，备份整个 `AetherData` 并保留原目录。将 `v0.5.0-preview.14` 解压到旧版本目录旁，再把备份副本放到新版 `体验版\Aether.exe` 旁。正常启动一次，符合条件的开机自启会自动接续。桌面快捷方式请改指新版。旧版曾接管文件夹的用户请先看[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.14/RECOVERY.md)。

**首次试用**可在 `v0.5.0-preview.14\体验版` 目录打开 PowerShell，运行 `.\Aether.exe --try`，保留系统任务栏和快捷键。正常模式默认隐藏 Windows 任务栏并接管部分按键，可从设置中选择「退出并恢复」。

本版通过 389 项常规测试和 17 项专项检查，离屏检查覆盖 480 个场景。已验证从 preview.13 升级时的设置保留和自启路径迁移，尚未覆盖重启登录及其他 Windows 版本。配图使用演示数据。感谢 Smooth 作者 fursonek、Smooth 贡献者及 Cairo Desktop、Microsoft PowerToys Run 团队。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.14/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.14/VALIDATION.md) · [来源与致谢](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.14/CREDITS.md) · [与 preview.13 比较](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.13...v0.5.0-preview.14)

# 历史版本 · Aether Desktop v0.5.0-preview.13 · 灵动岛、分应用音量与设备面板

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.13/Aether-Desktop-v0.5.0-preview.13-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.13/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.13/Aether-Desktop-v0.5.0-preview.13-source.zip) · [English](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.13/README.en.md)

这次可以把音乐和计时放到主屏顶部，也能直接从 Dock 调整单个应用的音量。这里汇总了自 preview.11 以来的变化，包含此前未单独发布的 preview.12 设备面板。

## 主屏顶部的灵动岛

在 **设置 → 桌面美化 → 布局** 打开「灵动岛」，关闭设置面板后即可看到。**默认关闭**，可独立于底部 Dock 使用。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.13/docs/images/orbit-0513.png" width="48%" alt="灵动岛播放器的示例封面、进度与播放按钮"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.13/docs/images/orbit-tools-0513.png" width="48%" alt="灵动岛工具页中的日历、专注、待办和暂存">

- 点一下展开播放器，点封面进入完整播放器。播放器支持定位且有可用时间轴时，可以拖动进度。点左下角切换到工具页，点耳机返回音乐。
- 专注时优先显示倒计时，调音量时短暂显示音量条。指针移开后自动收起，游戏免打扰生效时让位。
- 封面在展开和收起时连续移动。修复 Dock 在缺少封面时应用图标与唱片重叠、长标题滚入图标区域的问题。

## 从 Dock 调整声音和设备

点击喇叭就能切换耳机与音箱、调整主音量，或单独降低某个应用的音量。「活跃」按 Windows 音频会话筛选，静音中的应用也能找到。静音会保留原有音量刻度。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.13/docs/images/sound-0513.png" width="46%" alt="播放设备与分应用音量滑杆"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.13/docs/images/bluetooth-0513.png" width="46%" alt="蓝牙设备连接状态与低电量提示">

- **Wi-Fi** 显示信号质量百分比。点击已连接的网络名称不会断开连接，断开前会再次核对目标。
- **蓝牙** 在 Windows 提供匹配的电量数据时显示剩余电量，低电量会高亮。电源面板也更新了插图。
- **开始菜单** 输入 `>` 可选择 14 个面板。新增 `>sy` 声音、`>wifi` 无线网络、`>ly` 蓝牙、`>dy` 电源和 `>tp` 后台托盘。命令只打开面板，不会切换设备或断开网络。

## 桌面交互和启动

- 取消首页的三张布局预设，保留顶部状态栏、底栏尺寸和组件排序。调整悬停、按压和切页动画，尊重减少动态效果的偏好。
- **Win + I 仍打开 Windows 自带设置**。Aether 设置右上角与控制中心底部都有直达按钮。Arke 和 Argus 继续独立管理各自的接管选项。
- 启动时并行准备图形设备和读取配置，优先显示首帧。设备面板减少与当前页面无关的亮度查询和媒体刷新。

## 升级与试用

**已有用户**请正常退出旧版，保留旧版目录并备份整个 `AetherData`。将 `v0.5.0-preview.13` 解压到旧版本目录旁，再把备份副本放到新版 `体验版\Aether.exe` 旁。正常启动后，符合条件的登录自启会接续到新版。旧版曾接管文件夹的用户请先阅读[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.13/RECOVERY.md)。

**首次试用**可在解压后的 `v0.5.0-preview.13\体验版` 目录打开 PowerShell，运行 `.\Aether.exe --try`，保留 Windows 任务栏与系统快捷键。正常模式默认隐藏 Windows 任务栏并接管部分按键，可在设置中选择「退出并恢复」。

本版通过 383 项常规测试和 15 项专项检查，离屏检查覆盖 465 个场景。配图均为演示数据。尚未覆盖 Windows 重启、跨屏缩放、长时间游戏及各种真实设备的电量上报。感谢 fursonek、Smooth 贡献者及各参考项目作者。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.13/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.13/VALIDATION.md) · [来源与致谢](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.13/CREDITS.md) · [与 preview.11 比较](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.11...v0.5.0-preview.13)

# 历史版本 · Aether Desktop v0.5.0-preview.11

## 2027-01-01 · 开始菜单直达、剪贴板筛选与待办编辑

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.11/Aether-Desktop-v0.5.0-preview.11-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.11/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.11/Aether-Desktop-v0.5.0-preview.11-source.zip) · [English](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.11/README.en.md)

在开始菜单输入 `>db`，按回车就能打开待办。看到想晚点读的链接，也可以直接从剪贴板把它加到清单里。

## 从开始菜单打开九个面板

搜索框下方新增日历、待办、专注和命令四张卡片。看日期、剩余任务数和专注时长，点一下就能打开对应面板。点专注卡只查看计时器，按「开始」才计时。小屏和经典风格保留搜索框旁的 `>` 按钮。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.11/docs/images/start-night-0511.png" width="47%" alt="深色开始菜单中的四张快捷卡片"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.11/docs/images/commands-0511.png" width="47%" alt="输入大于号后可用键盘选择九个面板">

输入 `>` 或全角 `＞`，用中文、英文或简写筛选。按 ↑ ↓ 选择，Enter 打开，Esc 返回。命令只在本地匹配这九个面板，不搜文件或网页，也不执行系统命令。输入 `=` 仍可速算。

| 输入 | 打开 | 输入 | 打开 | 输入 | 打开 |
| --- | --- | --- | --- | --- | --- |
| `>rl` | 日历 | `>db` | 待办 | `>zz` | 专注 |
| `>jtb` | 剪贴板 | `>tq` | 天气 | `>yy` | 播放器 |
| `>kz` | 控制中心 | `>zy` | 主页 | `>sz` | 桌面设置 |

## 把复制的内容留到稍后处理

1. **找记录**　剪贴板新增「已固定」和「链接」。按 Ctrl+Tab 切换分类，Ctrl+P 固定或取消固定。搜索或筛选时隐藏批量清除。回到「全部」并清空搜索后，确认清除也会保留固定项。
2. **生成草稿**　右键点击短文本或链接，选择「添加待办事项」。核对内容后按 Enter 或点加号保存。已有草稿时不覆盖。文件、图片、专用验证码条目和超过 240 个字符的文本无法转换。剪贴板收集默认关闭，普通文本也可能含有敏感信息。
3. **修改待办**　纸飞机进度卡显示完成数和总数。点文字或铅笔改名，按 Enter 或点对勾保存，Esc 取消。点左侧方框标记完成。改名后仍关联原来的专注计时。经典风格保留整行勾选，右键可以编辑。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.11/docs/images/clips-0511.png" width="54%" alt="在剪贴板中筛选链接"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.11/docs/images/todos-edit-0511.png" width="42%" alt="待办进度与行内编辑">

以上图片均使用演示数据。本版没有新增常驻进程、定时器、网络接口或依赖。

## 升级与首次试用

- **已有用户**　正常退出旧版，备份整个 `AetherData` 并保留旧目录。将 `v0.5.0-preview.11` 解压到旧版本目录旁，把数据副本放到新版 `体验版\Aether.exe` 旁。正常启动后，符合条件的旧版登录自启会接续到新版。回退时需手动切回自启和快捷方式，详见[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.11/RECOVERY.md)。
- **首次试用**　在解压后的 `v0.5.0-preview.11\体验版` 中打开 PowerShell，运行 `.\Aether.exe --try` 可保留 Windows 任务栏与系统快捷键。正常模式默认隐藏 Windows 任务栏并接管部分按键。在设置中选择「退出并恢复」即可退出。

## 验证范围

378 项常规测试和 16 项专项检查通过。检查了 455 个布局场景和 369 个紧凑布局。切换后在本机识别到 7 组 Dock 控件。尚未实测 Windows 重启、多台高刷显示器、长时间游戏和网易云最小化歌词同步。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.11/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.11/VALIDATION.md) · [来源与致谢](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.11/CREDITS.md) · [与 preview.10 比较](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.10...v0.5.0-preview.11)

# 历史版本 · Aether Desktop v0.5.0-preview.10

## 2027-01-01 · 灯塔天气与 Dock

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.10/Aether-Desktop-v0.5.0-preview.10-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.10/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.10/Aether-Desktop-v0.5.0-preview.10-source.zip) · [English](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.10/README.en.md)

**点温度看天气，点时间看日历。** 新版在一张面板里展示接下来几小时的气温和降水概率，还能对比未来五天的冷暖。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.10/docs/images/weather-0510.png" width="48%" alt="白天的海岸灯塔、气温曲线和五日预报"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.10/docs/images/weather-night-0510.png" width="48%" alt="松岚深色主题下的月夜灯塔，今天的温度条上标出了当前气温">

## 灯塔天气

在 **设置 → 效率工具 → 天气与日历** 选好城市，再点 Dock 上的天气图标或温度。海岸的昼夜和晴雨跟随所选城市，Windows 深色模式只影响面板配色。

- **出门前**　看体感温度、风速和湿度。曲线通常每两小时取一个点，最多显示 7 个时点。下方的百分比表示降水概率，低于 10% 时省略。
- **看未来几天**　五天的最低温和最高温共用一把刻度。当前气温落在今天的预报范围内时，圆点标出它的位置。
- **小屏和缺测**　空间不足时可在面板内滚动。只有实况时会收起预报区。选择纯色背景或关闭 Windows 透明效果后，天气图标会替代海岸插画。

## Dock 与控制中心

![新版 Dock 的性能曲线、工具图标与日期卡](https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.10/docs/images/dock-0510.png)

- **时间和日期**　宽屏中文单栏新增月日卡和星期，点任一处都能打开日历。窄屏与双栏继续使用紧凑时钟。
- **性能与工具**　CPU、内存、GPU 分区显示，曲线末端的圆点代表最新读数。剪贴板、专注和待办有了各自的图标和颜色，点击仍直达对应工具。
- **控制中心**　连接状态和详情箭头更容易区分，后台图标集中在一起。亮度和音量仍可直接拖动。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.10/docs/images/quick-0510.png" width="380" alt="控制中心里的连接状态、亮度、音量与后台图标">

喜欢原布局可在 **设置 → 桌面美化 → 颜色与动效 → 玻璃风格** 选择「经典」。本次插画和图表都由原生界面绘制，复用已有的天气请求，没有增加后台进程、定时器或依赖。

## 升级与首次试用

1. **先备份**　曾用旧版接管文件夹或 Win+E 的用户，请先按[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.10/RECOVERY.md)解除旧关联。正常退出旧版，备份整个 `AetherData`，保留旧版程序和原路径。
2. **保留设置**　把解压得到的 `v0.5.0-preview.10` 文件夹放在旧版文件夹旁。将备份的 `AetherData` 副本放在新版的 `体验版\Aether.exe` 旁，避免覆盖已有数据。两版目录结构相同时，正常启动新版可接续已启用的登录自启。手动创建的快捷方式需更新目标。
3. **首次试用**　在程序目录运行 `.\Aether.exe --try` 可保留系统任务栏和快捷键。正常模式默认隐藏 Windows 任务栏并接管部分快捷键，退出时可在设置中选择「退出并恢复」。

## 验证范围

374 项常规测试和 16 项专项检查通过。离屏检查覆盖 425 个场景和 306 个紧凑布局，经典风格的 11 张对照图与 preview.9 逐字节一致。升级后核对了配置、工作台数据、登录启动项和 Dock 入口。未实际重启 Windows，未实测多台物理显示器的高刷表现或长时间游戏。配图使用演示数据。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.10/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.10/VALIDATION.md) · [来源与致谢](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.10/CREDITS.md) · [与 preview.9 比较](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.9...v0.5.0-preview.10)

# 历史版本 · Aether Desktop v0.5.0-preview.9

## 2027-01-01 · 松岚与唱片播放器

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.9/Aether-Desktop-v0.5.0-preview.9-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.9/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.9/Aether-Desktop-v0.5.0-preview.9-source.zip)

**新增「松岚」玻璃风格、山景专注面板和唱片播放器。** 从 preview.8 升级并迁移配置后，你原来选的风格、明暗主题和强调色都会保留。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.9/docs/images/focus-059.png" width="48%" alt="松岚深色专注面板，在月光下显示倒计时与待办"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.9/docs/images/player-059.png" width="48%" alt="浅色唱片播放器，封面旁有进度条和播放控制">

## 试试松岚

打开 **设置 → 桌面美化 → 颜色与动效 → 玻璃风格**，或在设置中搜索「松岚」。四张预览卡可以直接切换极光、暮霞、松岚和经典。

点 Dock 时间查看日历，或点工具 Dock 的靶心开始专注。浅色下是青绿松林和湖面，深色下是月光与远山。使用纯色背景或关闭 Windows 透明效果时，山景会收起。想用紧凑布局，可以随时选「经典」。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.9/docs/images/style-059.png" width="665" alt="外观设置中的四张风格预览卡，当前选中松岚">

## 播放、专注与 Dock

- **播放器**　点曲名打开唱片播放器，点 Dock 上的播放键直接暂停或继续。放大了封面和播放键，进度条融入封面色。没有封面时显示应用图标，没有时长时收起进度条，切歌和拖动仍取决于媒体源。
- **专注**　剩余时间与关联待办分行显示。紫色进度环代表计时中，暂停时变成琥珀色，结束后显示绿色勾选。计时结束不会自动勾掉待办。
- **Dock**　开启悬停放大后，相邻的应用图标会一起轻抬。音量提示改为分段刻度，专注胶囊会跟随计时状态变色。沿用系统的减少动态效果设置。

## 升级与试用

1. **从旧版升级**　正常退出旧版，备份整个 `AetherData` 并保留旧程序。把解压得到的 `v0.5.0-preview.9` 文件夹放在旧版本文件夹旁。旧版曾接管文件夹或 Win+E 的用户，请先阅读[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.9/RECOVERY.md)。
2. **保留设置**　将备份的 `AetherData` 副本放进新版的 `体验版` 目录，与 `Aether.exe` 并排，不覆盖已有数据。保持相同目录结构并正常启动，可接续原先已启用的登录自启。手动创建的快捷方式请更新目标路径。
3. **首次试用**　可在程序目录运行 `.\Aether.exe --try`，保留 Windows 任务栏和系统快捷键。正常模式默认隐藏系统任务栏并接管部分快捷键，可在设置里选择「退出并恢复」。

## 验证范围

370 项常规测试和 16 项专项检查通过。隔离窗口验证了四种风格的切换，离屏检查覆盖 385 个场景和 288 个紧凑布局。经典风格的 11 张对照图与 preview.8 一致。已核对本机升级后的配置、工作台数据、启动项和 Dock 入口。未实际重启 Windows，也未验证多台物理显示器的高刷表现或长时间游戏。配图使用演示数据。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.9/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.9/VALIDATION.md) · [来源与致谢](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.9/CREDITS.md) · [与 preview.8 比较](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.8...v0.5.0-preview.9)

# 历史版本 · Aether Desktop v0.5.0-preview.8

## 2027-01-01 · 极光、暮霞与开始菜单速算

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.8/Aether-Desktop-v0.5.0-preview.8-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.8/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.8/Aether-Desktop-v0.5.0-preview.8-source.zip)

**这次更新带来两套玻璃风格、山景日历和开始菜单速算。** 从公开版 preview.6 升级的用户可以直接安装 preview.8，速算已包含在内。

## 极光与暮霞

打开「设置 → 桌面美化 → 颜色与动效 → 玻璃风格」，选清透的蓝紫色「极光」或暖色的「暮霞」。升级后默认使用极光，原有明暗主题、强调色和着色强度继续生效。喜欢原来的样子可以随时切回「经典」。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.8/docs/images/calendar-058.png" width="43%" alt="浅色极光日历，山间日出和当天日程"> <img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.8/docs/images/quick-058.png" width="44%" alt="深色暮霞控制中心，亮度与音量分开显示">

- **日历**　点 Dock 时间打开日历。浅色有日光与飞鸟，深色有星月。周末单独着色。空间不足、使用纯色背景或关闭透明效果时，收起山景给日程留位置。
- **Dock 与控制中心**　工具图标按用途着色，前台应用有独立底色，性能曲线标出最新采样点。新风格下，亮度和音量的百分比固定在右侧，点图标或数字不会把数值调到两端。
- **待办与专注**　进度环显示任务完成比例，已完成的任务会划线。专注中、已暂停和已结束有不同的提示色。

## 在开始菜单里速算

点搜索框旁的「速算」，或输入 `=`。选一个示例后直接改数字，就能保留原来的单位。换算结果可复制完整内容，也可以只复制数值。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.8/docs/images/tools-058.png" width="620" alt="速算支持单位、网速、日期推算、相隔天数、颜色与计算器">

| 输入 | 可以得到 |
| --- | --- |
| `100Mbps转MB/s` | 12.5 MB/s |
| `2028-01-31+1个月` | 2028-02-29，点「日历」跳到这一天 |
| `2027-01-01 到 2027-02-01` | 相隔 31 天 |
| `#5683FF` | 预览色块，选择 HEX、RGB 或 HSL 复制 |

速算在本机完成。输入还没写完时不会插入网页或文件搜索结果，旧的文件匹配也不会盖掉计算结果。计算器原来写着「打开」的按钮已改为「复制」。

## 升级与试用

1. **先备份。** 正常退出旧版，备份整个 `AetherData` 文件夹并保留旧程序。把解压出的 `v0.5.0-preview.8` 文件夹放在旧版本文件夹旁。
2. **迁移设置。** 把备份的 `AetherData` 复制到新版本的 `体验版` 目录，与 `Aether.exe` 放在一起。请勿覆盖已有数据。保持原目录结构，首次普通启动时可接续原先已开启的登录自启。桌面快捷方式需另行更新，Arke 和 Argus 仍可独立管理。详见[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.8/RECOVERY.md)。
3. **首次试用。** 可在程序目录运行 `.\Aether.exe --try`，保留 Windows 任务栏和系统快捷键。正常模式默认隐藏系统任务栏并接管部分快捷键，可在设置中选择「退出并恢复」。

## 验证范围

369 项常规测试和 16 项专项检查通过。离屏检查覆盖 385 个场景，隔离窗口验证了三种风格切换和速算交互。实机升级后核对了个人数据迁移、桌面入口与登录启动命令。未重启 Windows，未在多台物理显示器或长时间游戏环境中验证。配图由本版程序以演示数据绘制。

[验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.8/VALIDATION.md) · [来源与致谢](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.8/CREDITS.md) · [与 preview.6 比较](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.6...v0.5.0-preview.8)

# 历史版本 · Aether Desktop v0.5.0-preview.6

## 2026-12-31 · 从待办开始专注

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.6/Aether-Desktop-v0.5.0-preview.6-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.6/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.6/Aether-Desktop-v0.5.0-preview.6-source.zip)

**从一条待办开始专注。** 打开工具 Dock 的待办清单，点任务右侧的靶心，就会按你设置的时长开始专注。倒计时归零时，任务仍然保留。你可以选择「完成待办」「再来一轮」或「休息 5 分钟」。

<img src="https://raw.githubusercontent.com/chuyi-qqq/Aether-Desktop/v0.5.0-preview.6/docs/images/focus-056.png" width="480" alt="专注面板显示关联任务、剩余时间和四个操作按钮">

## 待办与专注

- **整理清单**　切换「全部」和「未完成」查看任务。误点 × 后，在输入框旁点「撤销删除」，可在 12 秒内恢复最近删除的一条。
- **随时加时**　点「+5 分钟」延长当前计时，暂停时加时会保持暂停。工具 Dock 的靶心会标出暂停和本轮结束状态。
- **分开停表和完成任务**　点「结束」只停表，点「完成待办」会同时停表并勾选任务。如果在清单里直接勾选或删除关联任务，计时会独立继续。
- **保护隐私**　工具 Dock 和到时提醒不显示任务正文。计时记录只用本轮标识关联待办。专注时仅静音 Aether 的提醒。

## 修复与兼容

- 修复从搜索、快捷计时或控制中心启动计时时覆盖已有计时的问题。遇到正在运行或已暂停的计时，会先打开当前面板。
- 核对每轮专注的关联标识，避免因任务同名或列表位置变化而勾错待办。正常模式下重启 Aether 会恢复仍有效的计时及关联。撤销、筛选和到时后的操作选项只保留到本次运行结束。
- 沿用原生 Rust 界面和现有计时调度，没有增加第三方依赖或常驻服务。

## 升级与试用

1. 正常退出旧版，备份 `AetherData`，保留原程序。把解压出的 `v0.5.0-preview.6` 文件夹放在旧版本文件夹旁。
2. 将备份的 `AetherData` 整个复制到新版 `体验版` 目录，与 `Aether.exe` 放在一起。请勿覆盖已有数据。沿用 `v版本号\体验版\Aether.exe` 结构时，首次普通启动可接续原先已开启的登录自启。桌面快捷方式需自行更新。Arke 和 Argus 仍可分别管理。详见[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/RECOVERY.md)。
3. 首次体验可在程序目录运行 `.\Aether.exe --try`，保留 Windows 任务栏和系统快捷键。正常模式默认隐藏系统任务栏并接管部分快捷键，可在设置中选择「退出并恢复」。

## 验证范围

360 项常规测试和 16 项专项检查通过。隐藏窗口验证了从待办启动专注、暂停加时、删除撤销和到时选择。到期事件使用模拟时间验证。实际升级后检查了桌面入口、数据迁移和登录启动命令。本轮未重启 Windows，未做整轮计时等待、游戏实战或网易云长时间同步测试。

[使用说明](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/PREVIEW.md) · [验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/VALIDATION.md) · [与 preview.5 对比](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.5...v0.5.0-preview.6)

## English

Start a focus session from a pending task in the Tools Dock. Add five minutes even while paused, mark the task done, start another round or take a five-minute break. Filter pending tasks and undo the latest deletion within 12 seconds. Timer shortcuts now open the current session and preserve the remaining time.

Quit the old version and back up `AetherData` before upgrading. Copy the folder next to the new executable and keep the original. See the [English guide](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/README.en.md).

Based on [Smooth](https://github.com/fursonek/smooth) by fursonek and contributors. Released under GPL-3.0-only. [Credits](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/CREDITS.md) · [Modifications](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/MODIFICATIONS.md) · [Third-party notices](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.6/THIRD_PARTY.md)

---

# 历史发布 · Aether Desktop v0.5.0-preview.5

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.5/Aether-Desktop-v0.5.0-preview.5-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.5/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.5/Aether-Desktop-v0.5.0-preview.5-source.zip)

**双行歌词现在能同时显示原文与译文。** 本版还修复了部分托盘图标点击无响应、拖动播放进度时滑块跳回，以及同语言输入法识别错误的问题。

## 歌词与播放

- **双语 LRC**　在「设置 → 效率工具 → 媒体与主页」开启「Dock 歌词」和「双行歌词」，点击「本地歌词目录」，把 UTF-8 格式的 LRC 文件放进去。同一时间戳下，第一条非空文本显示在上方，第二条不同的文本显示在下方。第一行保留逐字高亮。没有译文时，第二行继续预告下一句。
- **拖动更稳**　按住进度条时，播放器上报的旧进度不会再把滑块拉回原位。如果中途切歌或切换播放会话，Aether 会取消这次拖动，避免误改新曲目的播放位置。
- **网易云音乐零进度**　当播放器持续返回零位置、又漏发切歌通知时，Aether 可用同一会话连续播放期间的两次曲名读取估算切歌时间。两次读取间隔须在 2.5 秒内。Windows 提供有效进度时优先使用系统时间轴。缓冲、拖动或同名重播仍可能造成误差。详见[歌词同步条件](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/PREVIEW.md)。

## 托盘、输入法与语言

- **托盘点击**　应用注册图标后如果更改点击通知格式，Dock 会跟随更新。修复部分图标收不到点击或无法打开右键菜单的问题。仅更新图标时跳过无关的文字解析。
- **输入法指示器**　优先识别有唯一对应布局的传统输入法。多个输入法共用布局且 Windows 没有报告当前项时，菜单不再把第一项误标为已选中。
- **语言设置**　统一识别 `zh-CN`、`zh-cn` 等大小写写法，避免读取配置时意外恢复为跟随系统。

## 锁屏、计时与游戏

- 锁屏或熄屏后暂停桌面绘制和设备面板轮询。专注计时仍按时到期，无需每秒刷新。如果屏幕已点亮，桌面会等到解锁后再恢复刷新。
- 系统时间改变后，时钟重新对齐分钟边界。游戏免打扰接管前台时释放媒体监听，返回桌面后重新连接。

## 升级与试用

1. 正常退出旧版，备份 `AetherData` 并保留旧版目录。解压后，将 `v0.5.0-preview.5` 文件夹放到旧版本文件夹旁，把数据副本放在新版 `体验版\Aether.exe` 旁，避免覆盖已有数据。
2. 沿用 `v版本号\体验版\Aether.exe` 目录结构时，首次普通启动可接续已开启的登录自启。已禁用的条目保持禁用。Arke 和 Argus 继续独立管理各自的接管设置。其他安装布局及旧版文件夹关联请先看[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/RECOVERY.md)。
3. 初次体验可在程序目录运行 `.\Aether.exe --try`，保留 Windows 任务栏和系统快捷键。正常模式默认隐藏系统任务栏并接管部分快捷键，可在设置中选择「退出并恢复」。

## 验证范围

357 项常规测试和 16 项专项检查通过。另在真实 Windows 桌面上用临时托盘图标对比两个版本，确认新版能按应用声明的格式回传点击。输入法切换使用隔离进程验证。锁屏与游戏中断使用模拟事件验证，尚未实测完整 Windows 重启、真实锁屏、游戏实战及网易云最小化后的长时间同步。

[验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/VALIDATION.md) · [与 preview.4 对比](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.4...v0.5.0-preview.5)

## English

- Two-line lyrics now show the original and translation when both share a timestamp in a local LRC file. The first line retains word timing. Without a translation, the second line previews the next line.
- Playback updates no longer pull the seek slider away while you drag. Changing tracks or sessions cancels the drag. Aether can estimate a missed NetEase track change when Windows reports zero progress. Seeking and buffering can affect estimates.
- Tray clicks now follow the callback format requested by each app. The input selector avoids guessing when multiple input methods share a layout. Language codes are case-insensitive.
- Aether pauses desktop rendering and device-panel polling while the session is locked or the display is off. Foreground game protection releases media subscriptions until you return.

Quit the previous version and back up `AetherData`. Place a copy next to the new executable and keep both version folders side by side for sign-in migration. See the [English guide](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/README.en.md).

Based on [Smooth](https://github.com/fursonek/smooth) by fursonek and contributors. Released under GPL-3.0-only. [Credits](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/CREDITS.md) · [Modifications](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/MODIFICATIONS.md) · [Third-party notices](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.5/THIRD_PARTY.md)

---

# 历史发布 · Aether Desktop v0.5.0-preview.4

[**下载 Windows 11 x64 便携版**](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.4/Aether-Desktop-v0.5.0-preview.4-Windows-x64.zip) · [SHA-256 校验](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.4/SHA256SUMS.txt) · [完整源码](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.4/Aether-Desktop-v0.5.0-preview.4-source.zip)

本次预览版汇集了 preview.2 之后的两轮改动，重点改善托盘图标恢复、日程浏览和专注计时。

## Windows 托盘

- **改善 Clash Verge 等应用的图标恢复。** 登录时，应用可能先向资源管理器注册图标，再向 Aether 发送更新。现在 Aether 会保留 Windows 已接受的更新结果，并向缺少注册信息的兼容窗口请求补发图标。已注册或主动隐藏的图标会跳过，同一进程的同一窗口每分钟最多请求一次。
- **更容易辨认后台应用。** 托盘提示为空时显示应用名。Clash Verge 只显示应用名称，图标和菜单仍由客户端提供。此次修改不改变系统代理、代理守护或 Clash 的自启动设置。

## 日历和工具 Dock

- 点击时间打开日历。一天有多条日程时可滚动查看，新增后自动定位到对应行，切换日期后从头显示。月历一次汇总各天的日程标记，减少重复计算。
- 在待办中输入「午餐 13:00」会保留完整文字。要创建定时日程，请从日历添加。非悬浮布局下，工具面板从工具 Dock 展开。
- 正常运行时，专注和倒计时会保存进度。重启后，运行中的计时按截止时间接续，暂停中的计时保持暂停。
- 在时钟、输入法、网络和控制中心按钮上滚动不再误调音量。扬声器、媒体卡片和音量提示仍支持滚轮调音。

## 播放、歌词和游戏

- 同一应用提供多个 Windows 媒体会话时，可以逐个切换。
- 网易云音乐持续返回零进度时，切歌后可根据连续播放状态估算位置，也可启用本地音频校时。优先使用 Windows 提供的有效进度。估算可能受缓冲、拖动和同名重播影响。详见[歌词设置与使用条件](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/PREVIEW.md)。
- 开启后台游戏免打扰后，暂停滚动标题、频谱和逐字高亮动画，保留播放控制。计时器不可见时减少刷新，仍处理到期事件。

## 升级与试用

1. 正常退出旧版，备份 `AetherData`，保留旧版目录。解压后，将 `v0.5.0-preview.4` 放在旧版目录旁，把数据副本放在新版 `体验版\Aether.exe` 旁，避免覆盖已有数据。
2. 沿用 `v版本号\体验版\Aether.exe` 目录结构时，首次普通启动可接续已开启的登录自启。已禁用的条目保持禁用。Arke 和 Argus 各自管理接管选项。其他安装布局及旧版文件夹关联请先看[升级与恢复](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/RECOVERY.md)。
3. 初次体验可在程序目录运行 `.\Aether.exe --try`，保留 Windows 任务栏和系统快捷键。正常模式默认隐藏系统任务栏并接管部分快捷键，可在设置中选择「退出并恢复」。

## 验证范围

350 项常规测试、14 项专项检查和 1 项实际桌面辅助功能检查通过。另在 Windows 上模拟托盘应用错过首次注册，验证后续更新和图标恢复，并确认 Clash Verge 在托盘中可识别。未覆盖全部第三方托盘客户端、完整 Windows 冷启动、真实游戏及网易云最小化后的长时间同步。

[验证记录](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/VALIDATION.md) · [与 preview.2 对比](https://github.com/chuyi-qqq/Aether-Desktop/compare/v0.5.0-preview.2...v0.5.0-preview.4)

## English

- Restore missing tray registrations for compatible apps and show a fallback name when a tooltip is empty. Clash Verge keeps its own icon, menu and proxy settings.
- Scroll through a busy day, jump to new events and keep time labels in tasks. Focus timers survive a restart, including their paused state.
- Scrolling over the clock and adjacent status buttons no longer changes the volume. Switch between media sessions from the same app and reduce playback animations during games.
- NetEase Music can use estimated progress or optional local audio matching when Windows reports zero. Seeking and buffering can affect estimates.

Quit the previous version and back up `AetherData`. Place a copy next to the new executable. Keep the version folders side by side for sign-in migration. See the [English guide](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/README.en.md).

Based on [Smooth](https://github.com/fursonek/smooth) by fursonek and contributors. Released under GPL-3.0-only. [Credits](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/CREDITS.md) · [Modifications](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/MODIFICATIONS.md) · [Third-party notices](https://github.com/chuyi-qqq/Aether-Desktop/blob/v0.5.0-preview.4/THIRD_PARTY.md)

---

# 历史发布 · Aether Desktop v0.5.0-preview.2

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
