// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{grows_from, panel_owner, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::{quickadd, Rect};
use smooth_platform::{apps, audio, clipboard, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn open_manager(&mut self, kind: crate::manager::Kind) {
        self.open_manager_at(kind, None);
    }
    fn open_manager_at(&mut self, kind: crate::manager::Kind, metric: Option<usize>) {
        if self.run.hands_off || self.game {
            return;
        }
        self.expect();
        self.close(false);
        let prefer = match kind {
            crate::manager::Kind::Files => self.st.cfg.managers.use_arke,
            crate::manager::Kind::Tasks => self.st.cfg.managers.use_argus,
        };
        let link = self.link.clone();
        if std::thread::Builder::new()
            .name("aether-manager".into())
            .spawn(move || {
                if !crate::manager::launch(kind, None, metric.is_some(), prefer) {
                    link.send(crate::jobs::Msg::ManagerFailed);
                }
            })
            .is_err()
        {
            self.say("无法打开管理器", "无法启动后台任务");
        }
    }
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        let confirmed = at.slot == Slot::Menu && self.shown.menu.as_ref().is_some_and(|panel| matches!(panel.what, What::Menu(Menu::Confirm(_))));
        // Aether can already be foreground (settings, a dismissed menu, desktop).
        // In that case a profile can be selected even without an external editor.
        let input_target = if matches!(a, Act::Input(_)) {
            let front = wins::foreground();
            if at.slot != Slot::Menu {
                front
            } else if self.before() != 0 && wins::exists(self.before()) {
                self.before()
            } else if self.screens.iter().any(|s| s.input == front) {
                front
            } else {
                0
            }
        } else {
            0
        };
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if m != Menu::Input && matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (self.st.cfg.bar.floating_panels && panel_owner(&w).is_some() || matches!(w, What::Widget(smooth_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::ClearSettingsSearch => {
                self.st.drafts.insert(Field::SettingsSearch, TextBox::default());
                self.set_field(Some(Field::SettingsSearch));
                self.edited(Field::SettingsSearch);
                self.dirty |= topic::EDIT;
            }
            Act::FindSetting(page, pos, index) => {
                let Some(What::Settings(from)) = self.panel().cloned() else { return };
                let query = self.st.draft(Field::SettingsSearch).to_owned();
                self.open(What::Settings(page), Some(at.monitor), None);
                if !self.game {
                    self.st.search_return = Some((from, query, index));
                    self.st.setting_target = Some(pos);
                }
            }
            Act::BackToSearch => {
                let Some((from, query, index)) = self.st.search_return.take() else { return };
                self.open(What::Settings(from), Some(at.monitor), None);
                if !self.game {
                    self.st.drafts.insert(Field::SettingsSearch, TextBox::new(&query));
                    self.st.settings_selected = index;
                    self.set_field(Some(Field::SettingsSearch));
                    self.reveal = true;
                }
            }
            Act::StartList(alpha) => {
                if self.st.cfg.search.alphabetic != alpha {
                    self.st.folder = None;
                    self.st.library_scroll = 0.;
                    self.show_focus(None);
                    self.set(|c| c.search.alphabetic = alpha);
                }
            }
            Act::StartFolder(cat) => {
                if cat.is_some_and(|k| !self.st.folders.iter().any(|(key, _)| *key == k)) {
                    return;
                }
                if cat.is_some() {
                    self.st.library_scroll = self.screens.iter().find(|s| s.m.id == at.monitor).and_then(|s| s.surface(at.slot)).map_or(0., |s| s.page.scroll_position());
                }
                self.st.folder = cat;
                self.show_focus(None);
                self.set_field(Some(Field::Search));
                self.hover = None;
                self.dirty |= topic::VIEW;
            }
            Act::StartMorePins => {
                self.st.more_pins = !self.st.more_pins;
                self.dirty |= topic::VIEW;
            }
            Act::Categorize(id, category) => {
                if self.st.app(&id).is_some() {
                    self.set(|c| {
                        if let Some(k) = category {
                            c.search.categories.insert(id, k);
                        } else {
                            c.search.categories.remove(&id);
                        }
                    });
                }
            }
            Act::JumpStart(y) => {
                if let Some(s) = self.screens.iter_mut().find(|screen| screen.m.id == at.monitor) {
                    let _ = s.with(&self.st, self.motion, at.slot, |cx, p| p.page.jump(cx, &p.what, y));
                    self.hover = None;
                }
            }
            Act::OrbitTools(on) => {
                self.st.orbit_tools = on;
                self.dirty |= topic::VIEW;
            }
            Act::Orbit(open) => {
                self.st.orbit_tools = self.st.timer.is_some();
                self.cancel(crate::app::Tick::Orbit);
                self.st.orbit_open = open && self.st.cfg.general.orbit;
                self.dirty |= crate::views::topic::VIEW;
            }
            Act::ViewCodex => {
                self.st.completion = None;
                self.dirty |= topic::PILL;
                let id = "OpenAI.Codex_2p2nqsd0c76g0!App";
                if let Some(h) = self
                    .st
                    .wins
                    .iter()
                    .find(|w| {
                        w.aumid.eq_ignore_ascii_case(id) || {
                            let exe = w.exe.to_ascii_lowercase();
                            exe.contains("\\openai.codex_") && (exe.ends_with("\\app\\chatgpt.exe") || exe.ends_with("\\app\\codex.exe"))
                        }
                    })
                    .map(|w| w.hwnd)
                {
                    self.close(false);
                    wins::activate(h);
                } else {
                    self.show(id);
                }
            }
            Act::Close => self.close(true),

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::pinned(&self.st);
                v.retain(|p| *p != id);
                if on {
                    v.push(id);
                }
                self.set(|c| c.bar.start_pins = Some(v));
            }
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) if confirmed && !self.run.hands_off && !self.game => {
                let mut pids: Vec<u32> =
                    self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id) && w.pid != std::process::id() && wins::pid(util::hwnd(w.hwnd)) == w.pid).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) if confirmed && !self.run.hands_off && !self.game && pid != std::process::id() => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::EndTask(_) | Act::EndProcess(_) => {}
            Act::Minimize(h, pid) => {
                if !self.game && !self.run.hands_off && pid != 0 && wins::pid(util::hwnd(h)) == pid {
                    self.close(false);
                    wins::minimize(h);
                }
            }
            Act::ShellFile(path) => {
                if !self.game && !self.run.hands_off && crate::device::local_file(&path) {
                    self.expect();
                    self.close(false);
                    if !crate::device::file_menu(&[path.into()]) {
                        self.say("文件菜单不可用", "请确认文件仍在原位置");
                    }
                }
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => {
                wins::close(h);
                self.st.wins.retain(|x| x.hwnd != h);
                self.st.switch.retain(|x| *x != h);
                self.switch_all.retain(|x| *x != h);
                self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                self.dirty |= topic::ALL;
                self.after(Tick::Windows, 200);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle && !self.st.track.as_ref().is_some_and(|t| t.can_toggle) {
                    return;
                }
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        if self.st.cfg.home.lyrics && self.st.cfg.home.media {
                            self.st.lyrics.track(Some(t), &self.link, false);
                        }
                        self.cancel(Tick::Lyric);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false, None),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true, None),
            Act::TodoFocus(i) => {
                if self.st.timer.is_none() {
                    if self.st.todos.get(i).is_none_or(|t| t.done) {
                        return;
                    }
                    let Ok(id) = windows::core::GUID::new() else {
                        self.say(tr("Focus"), tr("Stopped by an error"));
                        return;
                    };
                    let id = format!("{id:?}");
                    self.st.todos[i].id = Some(id.clone());
                    self.todos_changed();
                    self.timer(self.st.cfg.home.focus_minutes * 60, true, Some(id));
                }
                if self.panel() != Some(&What::Focus) {
                    self.open(What::Focus, Some(at.monitor), None);
                }
            }
            Act::TodoFinish(id) => {
                if let Some(i) = self.st.focus_index().filter(|&i| self.st.todos[i].id.as_ref() == Some(&id)) {
                    self.st.todos[i].done = true;
                    self.st.timer = None;
                    if let Some(t) = &mut self.st.finished_focus {
                        t.todo_id = None;
                    }
                    self.todos_changed();
                    self.timer_changed();
                }
            }
            Act::PendingOnly(pending) => {
                if pending && self.st.editing_todo.and_then(|i| self.st.todos.get(i)).is_some_and(|t| t.done) {
                    self.cancel_todo_edit();
                }
                self.st.pending_only = pending;
                self.dirty |= topic::VIEW | topic::LISTS;
            }
            Act::TimerExtend => {
                if self.st.timer.as_mut().is_some_and(Timer::extend_five) {
                    self.timer_changed();
                }
            }
            Act::TimerPause => {
                if let Some(t) = self.st.timer.as_mut().filter(|t| !t.left().is_zero()) {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.timer_changed();
            }
            Act::TimerStop => {
                self.st.finished_focus = None;
                self.st.timer = None;
                self.timer_changed();
            }

            Act::Tab(t) => {
                self.cancel_todo_edit();
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashTodo(id) => {
                if let Some(text) = self.st.todo_source(id) {
                    let draft = TextBox::new(&text.split_whitespace().collect::<Vec<_>>().join(" "));
                    self.open(What::Todos, Some(at.monitor), None);
                    if self.panel() == Some(&What::Todos) {
                        self.st.drafts.insert(Field::Todo, draft);
                        self.set_field(Some(Field::Todo));
                        self.dirty |= topic::EDIT;
                    }
                }
            }
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear if self.panel() == Some(&What::Clips) && !self.st.can_clear_clips() => {}
            Act::StashClear if !confirmed => self.open_menu(What::Menu(Menu::Confirm(Confirm::Clipboard)), at.monitor, at.x, at.y),
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::EditTodo(i) => {
                if !matches!(self.panel(), Some(What::Todos | What::Home)) {
                    return;
                }
                let Some(t) = self.st.todos.get(i) else { return };
                // The add field may already hold an unsent task.
                if self.st.editing_todo != Some(i) {
                    let mut draft = TextBox::new(&t.text);
                    draft.select_all();
                    self.cancel_todo_edit();
                    self.st.editing_todo = Some(i);
                    self.st.drafts.insert(Field::RenameTodo, draft);
                }
                self.show_focus(None);
                self.set_field(Some(Field::RenameTodo));
                self.dirty |= topic::VIEW;
            }
            Act::CancelEdit => self.cancel_todo_edit(),
            Act::TodoUndo => {
                if let Some((index, todo)) = self.st.deleted_todo.take() {
                    self.cancel(Tick::ForgetTodo);
                    if todo.done {
                        self.st.pending_only = false;
                    }
                    let index = index.min(self.st.todos.len());
                    if let Some(edit) = self.st.editing_todo.as_mut().filter(|e| **e >= index) {
                        *edit += 1;
                    }
                    self.st.todos.insert(index, todo);
                    self.todos_changed();
                }
            }
            Act::TodoDone(i) | Act::TodoDelete(i) => {
                if i >= self.st.todos.len() {
                    return;
                }
                if self.st.editing_todo == Some(i) {
                    self.cancel_todo_edit();
                } else if matches!(a, Act::TodoDelete(_)) {
                    if let Some(edit) = self.st.editing_todo.as_mut().filter(|e| **e > i) {
                        *edit -= 1;
                    }
                }
                if self.st.focus_index() == Some(i) {
                    if let Some(t) = self.st.timer.as_mut().or(self.st.finished_focus.as_mut()) {
                        t.todo_id = None;
                    }
                    self.timer_changed();
                }
                if matches!(a, Act::TodoDelete(_)) {
                    self.st.deleted_todo = Some((i, self.st.todos.remove(i)));
                    self.later(Tick::ForgetTodo, 12_000);
                } else {
                    self.st.todos[i].done ^= true;
                }
                self.todos_changed();
            }
            Act::Manager(kind) => self.open_manager(kind),
            Act::Performance(i) => self.open_manager_at(crate::manager::Kind::Tasks, Some(i)),
            Act::InspectManagers => self.check_managers(),
            Act::RefreshQuota => self.request_quota(true),
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => self.dismiss(id),
            Act::NotesClear if !confirmed => self.open_menu(What::Menu(Menu::Confirm(Confirm::Notes)), at.monitor, at.x, at.y),
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                if self.panel() != Some(&What::Calendar) {
                    self.open(What::Calendar, Some(at.monitor), Some(at.from));
                }
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Commands => {
                self.show_focus(None);
                self.set_field(Some(Field::Search));
                self.st.quick_tools = false;
                self.st.drafts.insert(Field::Search, TextBox::new(">"));
                self.edited(Field::Search);
                self.dirty |= topic::EDIT;
            }
            Act::QuickTools(sample) => {
                self.show_focus(None);
                self.set_field(Some(Field::Search));
                self.st.quick_tools = sample.is_some();
                let draft = crate::search::sample_draft(sample.unwrap_or_default());
                self.st.drafts.insert(Field::Search, draft);
                self.edited(Field::Search);
                self.dirty |= topic::EDIT;
            }
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.act(h.act, at);
                }
            }

            Act::Session(_) if self.game || self.run.hands_off => {}
            Act::Session(s) if !confirmed && s != Session::Lock => self.open_menu(What::Menu(Menu::Confirm(Confirm::Power(s))), at.monitor, at.x, at.y),
            Act::Session(s) => {
                self.close(false);
                if !self.save() && !matches!(s, Session::Lock | Session::Sleep) {
                    self.say("尚未保存", "请检查数据目录后再试");
                    return;
                }
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on && self.panel() == Some(&What::Quick(Quick::Wifi)) {
                    self.after(Tick::Rescan, 800);
                }
            }
            Act::RefreshWifi => {
                let _ = self.to.net.send(net::Cmd::Scan);
            }
            Act::RefreshBluetooth => {
                let _ = self.to.net.send(net::Cmd::Devices);
                let _ = self.to.audio.send(audio::Cmd::Refresh);
            }
            Act::Bluetooth(on) => {
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
            }
            Act::DeviceOptions(id) => {
                if self.run.hands_off || self.game {
                    return;
                }
                let Some(screen) = self.screen(at.monitor) else { return };
                let x = screen.m.x + (at.x * screen.scale).round() as i32;
                let y = screen.m.y + (at.y * screen.scale).round() as i32;
                self.expect();
                self.close(false);
                let sound = self.st.sound.devices.iter().find(|d| d.container == Some(id)).map(|d| d.id.as_str());
                if !crate::device::launch(id, sound, x, y) {
                    self.act(Act::Url("ms-settings:bluetooth".into()), at);
                }
            }
            Act::Connect(ssid, ask) => {
                if !self.st.net.networks.iter().any(|w| !w.connected && w.ssid == ssid && ask == w.needs_password()) {
                    return;
                }
                if ask && self.st.wifi_ask.as_deref() == Some(&ssid) {
                    self.set_field(Some(Field::WifiPassword));
                } else if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.set_field(None);
                    self.forget_password();
                    self.dirty |= topic::VIEW;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect(ssid) => {
                if self.st.net.networks.iter().any(|w| w.connected && w.ssid == ssid) {
                    let _ = self.to.net.send(net::Cmd::Disconnect(ssid));
                }
            }
            Act::Output(id) => {
                if id != self.st.sound.device && self.st.sound.devices.iter().any(|d| d.id == id) {
                    let _ = self.to.audio.send(audio::Cmd::Device(id));
                }
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::ActiveAudio => {
                self.st.active_audio ^= true;
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
            }
            Act::MuteApp(exe, on) => {
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
            }
            Act::Mode(m) => {
                let _ = self.to.power.send(power::Pick::Mode(m));
            }
            Act::Plan(id) => {
                let _ = self.to.power.send(power::Pick::Plan(id));
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::ScreenDay(d) => {
                if !matches!(self.panel(), Some(What::Widget(smooth_core::config::Island::ScreenTime))) {
                    self.open(What::Widget(smooth_core::config::Island::ScreenTime), Some(at.monitor), None);
                }
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    if !matches!(self.panel(), Some(What::Settings(_))) {
                        self.close(true);
                    }
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => self.set(|c| f(c)),
            Act::Lyrics(cmd) => {
                use crate::lyrics::Command;
                if matches!(cmd, Command::Folder) {
                    let path = crate::lyrics::folder();
                    if std::fs::create_dir_all(&path).is_err() || !util::open(&path.to_string_lossy()) {
                        self.say("歌词", "无法打开本地歌词目录");
                    }
                    return;
                }
                if !self.st.cfg.home.lyrics || !self.st.cfg.home.media {
                    return;
                }
                if let Some(t) = self.st.track.as_ref() {
                    match cmd {
                        Command::Reload => self.st.lyrics.track(Some(t), &self.link, true),
                        Command::Align => self.st.lyrics.align(t, None),
                        Command::Reset => self.st.lyrics.automatic(),
                        Command::Adjust(ms) => self.st.lyrics.align(t, Some(ms)),
                        Command::Folder => unreachable!(),
                    }
                    self.cancel(Tick::Lyric);
                    self.dirty |= topic::MEDIA | topic::VIEW;
                }
            }
            Act::Input(action) => {
                if self.game || self.run.hands_off || !self.st.cfg.bar.input_indicator {
                    return;
                }
                if input_target == 0 {
                    self.say("输入法", "前台窗口已改变，请重新选择。");
                } else if !self.to.indicator.request(crate::indicator::Request::Apply(input_target, action)) {
                    self.say("输入法", "输入法服务不可用，请按 Win + 空格切换。");
                } else {
                    self.after(Tick::Indicator, 48);
                }
            }
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Quit => self.quit(),
        }
    }

    fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = smooth_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        if !admin && self.st.cfg.managers.use_arke && id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
            return self.open_manager(crate::manager::Kind::Files);
        }
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    fn timer(&mut self, secs: i64, focus: bool, todo_id: Option<String>) {
        if self.st.timer.is_some() {
            self.open(What::Focus, None, None);
            return;
        }
        self.st.finished_focus = None;
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus, todo_id });
        self.timer_changed();
        if self.panel() == Some(&What::Start) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    pub fn cancel_todo_edit(&mut self) {
        if self.st.editing_todo.take().is_some() {
            if self.st.field == Some(Field::RenameTodo) {
                self.set_field(None);
            }
            self.st.drafts.remove(&Field::RenameTodo);
            self.show_focus(None);
            self.dirty |= topic::VIEW | topic::EDIT;
        }
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::SettingsSearch => {
                let hits = self.settings_results();
                let index = self.st.settings_selected.min(hits.len().saturating_sub(1));
                if let Some(hit) = hits.get(index) {
                    self.act(hit.action(index), self.keyboard());
                }
            }
            Field::Search | Field::Filter | Field::Clips => {}
            Field::RenameTodo => {
                if text.is_empty() {
                    return;
                }
                if let Some(t) = self.st.editing_todo.and_then(|i| self.st.todos.get_mut(i)) {
                    if t.text != text {
                        t.text = text;
                        self.todos_changed();
                    }
                }
                self.cancel_todo_edit();
            }
            Field::Todo => {
                if text.is_empty() {
                    return;
                }
                self.st.todos.push(Todo { id: None, text, done: false, day: self.st.today() });
                self.todos_changed();
                self.reveal = true;
                clear(self);
            }
            Field::Agenda => {
                let Some(e) = quickadd::parse(&text, self.st.today(), self.st.day) else { return };
                self.st.own.push(OwnEvent { title: e.title, start: e.day.at(e.minutes.unwrap_or(0)) });
                self.st.day = e.day;
                self.events_changed();
                self.reveal = true;
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    if self.st.timer.is_none() {
                        clear(self);
                        self.set_field(None);
                    }
                    self.timer(s, false, None);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take().filter(|id| self.st.net.asking_for(id)) {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Name | Field::Font | Field::Github => self.set_field(None),
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Font => self.set(|c| c.look.font = t),
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}
