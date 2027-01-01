<p align="center">
  <a href="README.md">简体中文</a>　·　<strong>English</strong>
</p>

![Aether Desktop at dusk with a floating Dock for music, apps, performance graphs and system controls](docs/images/aether.png)

<p align="center">
  <strong>A floating Dock and a set of desktop panels for Windows 11.</strong><br>
  Rust　·　Windows Composition　·　Portable x64　·　GPL-3.0
</p>

<p align="center">
  <a href="https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/Aether-Desktop-v0.5.0-preview.14-Windows-x64.zip"><strong>Download for Windows ↓</strong></a>　·
  <a href="https://github.com/chuyi-qqq/Aether-Desktop/releases/tag/v0.5.0-preview.14">v0.5.0-preview.14 pre-release</a>　·
  <a href="#quick-start">Quick start</a>　·
  <a href="#upgrading-from-an-earlier-version">Upgrading</a>　·
  <a href="https://github.com/chuyi-qqq/Aether-Desktop/issues">Report an issue</a>
</p>

**v0.5.0-preview.14**　Start now groups apps into folders using the Windows Start catalog when available. Right-click an app to change its category or select A–Z for the alphabetical list.

**The island starts off.** Enable it in Desktop → Layout (桌面美化 → 布局), close Settings and click the island at the top of the primary display for playback controls, calendar, focus, to-dos and the stash. Win + I and the Windows Settings buttons open the built-in Windows app.

![Expanded media island with example album art](docs/images/orbit-0513.png)

![Pine Dock with CPU, memory and GPU readings, pinned apps and three tools](docs/images/dock-0510-en.png)

[Release notes](RELEASE.md)　·　[Tests and limitations in Chinese](VALIDATION.md)

## Browse apps by category

Press Win and open a folder. Right-click an app and select **Move to category…** to place it in a different folder. The first item restores automatic grouping. Windows catalog coverage varies by version. Aether uses local rules for missing entries and keeps your choices separate from Windows shortcuts.

## Open a panel from Start

Pick Calendar, To do, Focus or Command. The Focus card opens the timer and waits for you to start it. Compact layouts and Classic keep a `>` button next to the search box.

<img src="docs/images/start-0514-en.png" width="49%" alt="Start with shortcuts, category folders and an alphabetical view switch"> <img src="docs/images/commands-0513-en.png" width="47%" alt="All 14 panel commands with Calendar selected">

Type `>calendar` or `>todo` and press Enter. To see all 14 panels, type `>`, then use the arrow keys to choose one. Esc takes you back. Commands stay local and do not search files, query the web or run shell commands.

## Sound and devices

Click the Dock speaker to choose an output, change the master volume or mute an individual app. Select Active to find apps with active audio sessions. Open Wi-Fi or Bluetooth in Quick Settings for signal quality or battery levels where available.

<img src="docs/images/sound-0513-en.png" width="46%" alt="Playback devices and per-app volume"> <img src="docs/images/bluetooth-0513-en.png" width="46%" alt="Connected headphones with a low battery">

## Lighthouse weather

Choose a city in the weather and calendar settings, then click the weather icon or temperature on the Dock. The sky above the lighthouse follows daylight and weather in the selected city. A solid background or disabled Windows transparency replaces the scene with a weather icon.

<img src="docs/images/weather-0510-en.png" width="48%" alt="Daytime forecast with a coastal lighthouse and a temperature graph"> <img src="docs/images/weather-snow-0510-en.png" width="48%" alt="Snow over the coast with five days of temperature ranges">

The chart normally plots a reading every two hours. Percentages below the chart show the chance of precipitation when it reaches 10% or more. Five days of highs and lows share one scale. Scroll within the panel on smaller screens.

In the Chinese single-bar layout, wide screens also show a date card and weekday. Click either the time or date to open the calendar.

## Pine and the vinyl player

Choose **Glass style** in Settings to compare Aurora, Sunset, Pine and Classic. Pine brings daylight or moonlight to the calendar and focus timer as you switch between light and dark modes. Choose Classic for the compact player and timer.

<img src="docs/images/style-059-en.png" width="49%" alt="Four glass style previews with Pine selected"> <img src="docs/images/player-059.png" width="49%" alt="Vinyl player with album artwork, a seek bar and playback controls">

Click the track title or cover to open the player. The app icon takes the place of missing artwork. Click the play button on the Dock to pause or resume. A segmented meter shows volume changes.

## A closer look

Pin your favorite apps, switch windows, and keep playback controls and performance graphs within reach. When a game takes focus, game protection hides Aether, silences its alerts and hands keyboard shortcuts back to Windows.

<img src="docs/images/calendar-059-en.png" width="43%" alt="Pine calendar and agenda in light mode"> <img src="docs/images/quick-0510-en.png" width="44%" alt="Dark Quick Settings with device controls and volume and brightness sliders">

*Start shows preview.14. The island, command list, device panels and layout editor show preview.13. Some screenshots show earlier versions. All use demo data. Some controls are in Chinese.*

| Panel | What you can do |
| --- | --- |
| **Weather icon or temperature** | Check how it feels outside, wind speed, humidity, precipitation chances and five days of highs and lows. |
| **Time and date** | Click the month heading to switch between month and week views. Pick a day to view or add an event. |
| **Media title and artwork** | Open playback controls. Seeking, track changes and source selection depend on the player. The play button on the Dock pauses or resumes immediately. |
| **Tools Dock** | Open clipboard history, focus timers and to-dos separately. Toggle the group under Settings → Desktop → Bar and tray → 工具 Dock. New configurations show it by default. Upgrades preserve saved layouts. |
| **Home** | Right-click the clock or media card and select “打开主页” for timers, focus, the stash and to-do list. |
| **Start** | Pin apps, jump to a letter or a Chinese pinyin initial, and search apps, files and the web. |
| **Quick Settings** | Check Wi-Fi and Bluetooth devices, switch audio outputs and adjust volume or brightness on supported displays. |
| **Windows and tray** | Use <kbd>Alt</kbd> + <kbd>Tab</kbd> to preview windows and type to filter them. Pin frequently used background apps to the tray. |
| **Performance** | Follow recent CPU, memory and GPU activity. Select the graphs to request the Performance page in Argus. |

## Quick tools in Start

Choose **Quick tools** or type `=` and pick an editable example. Try `100 Mbps to MB/s` for 12.5 MB/s, `today + 30 days` to jump to the result in Calendar or `#5683FF` to preview a colour and copy its HEX, RGB or HSL value. Quick tools works offline and keeps web and file results out of your calculations.

<img src="docs/images/tools-058-en.png" width="620" alt="Editable examples for conversions, dates, colours and arithmetic">

## Turn a copied link into a task

Clipboard history is off by default. Once enabled, use Ctrl+Tab to switch filters and Ctrl+P to pin a record. Select Links, right-click a link and add it to your to-do list. Review the draft and press Enter to save. Aether leaves an existing draft intact. Bulk clearing is available only in the unfiltered list with an empty search box, and keeps pinned items.

<img src="docs/images/clips-0511-en.png" width="53%" alt="Clipboard filters and a preview of the selected item"> <img src="docs/images/todos-0511-en.png" width="44%" alt="A paper plane shows progress above editable tasks">

Click a task title or pencil to rename it. Press Enter to save or Esc to cancel. Use the checkbox to mark the task done. In Classic, right-click to edit.

## Focus on a task

Open the to-do list in the Tools Dock and click the target next to a pending task. The timer uses your preferred focus duration. Only Aether alerts are silenced during focus.

<img src="docs/images/focus-059-en.png" width="480" alt="A focus session with controls to pause, add five minutes, end the timer or mark a task done">

**End** stops the timer and leaves the task open. **Mark done** stops it and checks off the task. When the timer expires, you decide what to do next.

## Switch input methods

<img src="docs/images/input-050.png" width="288" alt="Chinese menu with WeType, Microsoft Pinyin, US keyboard and a separate mode switch">

Click the input indicator and choose an input method or keyboard enabled in Windows. Mode switching depends on the information each input method exposes to Windows. The check mark shows the current selection. 中 and 英 indicate Chinese and English modes of a Chinese input method. EN identifies an English keyboard. Middle-click to cycle or right-click for Windows language settings.

## Choose a layout

![Status controls at the top of the screen and a compact Dock below](docs/images/dawn.png)

Enable the top status bar (顶部状态栏) in Desktop → Layout to move system controls to the top of the screen. Turn it off to return to one row. Your component order is preserved.

Open **Desktop → Layout** (桌面美化 → 布局) to configure the island, alignment and size. Drag an empty area of a section, or hold <kbd>Alt</kbd> and drag an icon to move its whole section. In Settings, press <kbd>Ctrl</kbd> + <kbd>F</kbd> to search by name or shortcut, then <kbd>Enter</kbd> to jump to the first match.

![The layout editor in light mode with the island toggle, alignment controls, an icon size slider and settings search](docs/images/layout.png)

## Quick start

1. Download the [Windows x64 ZIP](https://github.com/chuyi-qqq/Aether-Desktop/releases/download/v0.5.0-preview.14/Aether-Desktop-v0.5.0-preview.14-Windows-x64.zip) and extract it to a writable folder. If you already use Aether, read the [upgrade instructions](#upgrading-from-an-earlier-version) first.
2. Quit any other copy of Aether. Open PowerShell in the `v0.5.0-preview.14\体验版` folder and try it alongside the Windows taskbar. This mode leaves system shortcuts alone.

   ```powershell
   .\Aether.exe --try
   ```

3. Quit the preview, then double-click **Aether.exe** for normal mode. By default, Aether hides the Windows taskbar and handles some shortcuts. Select **退出并恢复** (Exit and restore) in the lower-left corner of Settings to switch back.

### Upgrading from an earlier version

> [!IMPORTANT]
> **Before moving or deleting an older copy**, release any folder, drive or This PC associations it owns. Turn them off in that version's settings, or run `.\Aether.exe --restore-folders` from its original directory. Quit the old copy, back up `AetherData`, and place a copy of that folder next to the new executable. Version 0.5.0-preview.14 leaves associations owned by other paths untouched.

An enabled startup entry follows a normal upgrade when the old and new version folders share a parent and each contains `体验版\Aether.exe`. Keep this directory structure when extracting. For a flat installation, turn off startup in the old copy first, then enable it in the new one. Aether respects Windows startup restrictions.

### File and task managers

- **[Arke](https://github.com/Koimsurai/Arke)** — Aether 0.5.0-preview.14 offers a launch preference and a read-only status check. Windows or Arke handles folders and <kbd>Win</kbd> + <kbd>E</kbd>. Turning off “Prefer Arke” in Aether leaves Arke's own system registrations in place.
- **[Argus](https://github.com/Ray-lea/Argus)** — Open the task manager or its Performance page from the Dock. Handling <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Esc</kbd> is a separate option.

Both tools are optional and update independently. If Aether cannot find an installed copy or start its process, it asks Windows to open the corresponding tool. Windows may still route that request to another registered app.

<details>
<summary><strong>Commands and recovery</strong></summary>

Run these commands from the folder containing the executable.

| PowerShell command | Purpose |
| --- | --- |
| `.\Aether.exe --quit` | Quit the instance using this data directory and restore the taskbar |
| `.\Aether.exe --restore` | Restore the Windows taskbar after an unexpected exit |
| `.\Aether.exe --folder-status` | Inspect Arke registrations, legacy associations and the Task Manager entry without changing them |
| `.\Aether.exe --restore-folders` | Release only legacy associations verified to belong to this executable path |
| `.\Aether.exe --files [folder]` | Open the file manager. Standard UNC paths go to Windows |
| `.\Aether.exe --tasks` / `--performance` | Open the task manager or request its Performance page |

Registration checks cannot verify that another app's hotkeys are active. See the [full recovery guide in Chinese](RECOVERY.md).

</details>

<details>
<summary><strong>Media, games and screen capture</strong></summary>

The Dock shows track, artist, playback state and artwork when available. Seeking and playback controls depend on the player. NetEase Cloud Music for Windows can expose media information through SMTC. Without a media session, Aether tries to identify the track from the active audio app and the NetEase window title. Enable Dock lyrics and place your UTF-8 LRC files in `AetherData\Lyrics` next to the executable. In two-line mode, matching timestamps pair the original text with its translation. If the player reports no position, Aether can estimate elapsed time after a track change or match playback against a local copy of the same recording. It shows the track title when timing is unavailable. [Details and limitations](PREVIEW.md)

Add windowed games by executable name or extend protection to all full-screen apps. Do Not Disturb affects Aether's own notifications and sounds. Detection of QQ and WeChat capture overlays uses window styles and may misclassify unusual full-screen or multi-monitor setups.

</details>

<details>
<summary><strong>Privacy, network access and AI usage</strong></summary>

- The portable app stores preferences, events and tasks in `AetherData` next to the executable. Clipboard history, Codex completion alerts and all three usage integrations are off by default.
- If enabled, completion alerts scan new entries in local Codex session logs. The feature does not upload or save a separate copy of conversation text. Sleep, truncated logs and unusually long entries can cause missed events.
- Enable each source separately. Codex uses the official App Server for plan limits. Antigravity uses an authenticated `agy` CLI. DSH shows the DeepSeek API account balance, which does not measure a third-party subscription. Queries may require network access and authorization. See [integration references](CREDITS.md).
- Weather and web search may send a location or search terms to their providers. Aether does not update itself. Redact names, paths and notifications when reporting issues. Keep data folders, keys, session files and full crash logs private.

</details>

## Build and verify

Use a compatible Rust 1.90 or newer toolchain on Windows x64. Dependency versions are pinned in `Cargo.lock`.

```powershell
cargo build --release --locked -p smooth-shell
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p smooth-shell component_matrix -- --ignored --test-threads=1 --nocapture
```

The last command requires a Windows graphics session. The [validation report](VALIDATION.md) covers offscreen rendering times and the limits of the test suite. Those timings do not measure live desktop frame rates.

## Credits and license

Aether Desktop is an independently maintained fork of [Smooth 0.6.0 by fursonek and contributors](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f), distributed under [GPL-3.0-only](LICENSE). Thanks to the upstream developers and everyone who shared the projects and techniques behind this release.

[Credits](CREDITS.md)　·　[Modifications](MODIFICATIONS.md)　·　[Third-party licenses](THIRD_PARTY.md)　·　[Release history](https://github.com/chuyi-qqq/Aether-Desktop/releases)
