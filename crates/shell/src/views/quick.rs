// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! Quick settings: what the status island grows into.
use super::bar::{battery_glyph, net_glyph, percent, volume_glyph};
use super::finish::Tone;
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::power::Mode;
use std::rc::Rc;

const W: f32 = 384.0;
const PAD: f32 = 16.0;
const TRAY_COLS: usize = 8;

fn tray(st: &State) -> Vec<usize> {
    st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).collect()
}

fn tray_label(st: &State, i: usize) -> String {
    icon_label(&st.tray[i])
}

fn icon_label(icon: &smooth_platform::tray::Icon) -> String {
    let exe = icon.art_key.as_deref().and_then(|v| v.strip_prefix("tray-art:")).and_then(|s| std::path::Path::new(s).file_stem()).and_then(|s| s.to_str());
    let app = exe.or_else(|| icon.pin_key.strip_prefix("app:")?.rsplit_once(':').map(|(n, _)| n));
    // The remaining lines of Verge's tooltip can include the private profile name.
    if app.is_some_and(|n| n.eq_ignore_ascii_case("clash-verge")) {
        return "Clash Verge".into();
    }
    if icon.tip.trim().is_empty() {
        app.filter(|n| !n.is_empty() && !n.contains(['\\', '/', ':'])).unwrap_or_else(|| tr("App in the background")).to_owned()
    } else {
        icon.tip.replace(['\r', '\n'], " ")
    }
}

#[test]
fn tray_identity_does_not_depend_on_a_tooltip() {
    let mut icon = smooth_platform::tray::Icon::default();
    icon.pin_key = "app:clash-verge:2".into();
    assert_eq!(icon_label(&icon), "Clash Verge");
    icon.tip = "Clash Verge 2.6\nProfile: example".into();
    assert_eq!(icon_label(&icon), "Clash Verge");
    icon.pin_key = "app:demo:1".into();
    icon.tip.clear();
    assert_eq!(icon_label(&icon), "demo");
    icon.art_key = Some(std::sync::Arc::from(r"tray-art:E:\Examples\Demo App.exe"));
    assert_eq!(icon_label(&icon), "Demo App");
    icon.tip = "Online".into();
    assert_eq!(icon_label(&icon), "Online");
}

pub(super) fn toggle_pin(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| cfg.bar.toggle_tray_pin(&key)))
}

pub(super) fn icon_target(q: Rect, size: f32, scale: f32) -> Rect {
    let side = (size * scale).round();
    let origin = |c: f32| (c * scale - side * 0.5).round() / scale;
    rect(origin(q.cx()), origin(q.cy()), side / scale, side / scale)
}

#[test]
fn tray_target_snaps_to_device_pixels() {
    let q = rect(17.3, 12.7, 39., 39.);
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        let r = icon_target(q, 25., scale);
        for v in [r.x, r.y, r.right(), r.bottom()] {
            assert!((v * scale - (v * scale).round()).abs() < 0.0001);
        }
        assert!((r.cx() - q.cx()).abs() * scale <= 0.501);
    }
}

// Only substitute known idle artwork. Contact photos, unfamiliar badges and
// monochrome/offline variants must keep their original Shell_NotifyIcon pixels.
fn tray_art(key: &str, p: &smooth_platform::image::Pixels) -> Option<(&'static str, Option<u32>)> {
    let exe = match key.strip_prefix("app:")?.split_once(':')?.0 {
        "qq" => "qq.exe",
        "qqnt" => "qqnt.exe",
        "lghub_system_tray" => "lghub_system_tray.exe",
        _ => return None,
    };
    if p.w != p.h || !(12..=32).contains(&p.w) {
        return None;
    }
    let side = p.w as usize;
    let px = p.bgra.as_chunks::<4>().0;
    if px.len() != side * side || [0, side - 1, px.len() - side, px.len() - 1].iter().any(|&i| px[i][3] > 64) {
        return None;
    }
    let mut dark = 0;
    let mut light = 0;
    let mut red = 0;
    let mut gold = 0;
    let mut badge = (0, 0, 0, 0);
    let hub = exe == "lghub_system_tray.exe";
    for (i, &[b, g, r, a]) in px.iter().enumerate() {
        if a < 160 {
            continue;
        }
        let (x, y) = (i % side, i / side);
        if hub && r.max(g).max(b) - r.min(g).min(b) > 20 {
            return None;
        }
        if r.max(g).max(b) < 80 {
            dark += 1;
        }
        if r.min(g).min(b) > 160 {
            light += 1;
        }
        if y * 4 >= side && y * 4 < side * 3 && r > 160 && g < 95 && b < 110 {
            red += 1;
        }
        if r > 175 && g > 95 && b < 90 {
            gold += 1;
        }
        if x * 2 >= side && y * 2 >= side && a > 235 && r < 100 && g > 155 && b > 76 && g > b {
            badge.0 += 1;
            badge.1 += r as u32;
            badge.2 += g as u32;
            badge.3 += b as u32;
        }
    }
    let n = px.len();
    if hub {
        return (dark * 3 > n && light * 25 > n && light * 2 < n).then_some((exe, None));
    }
    let (count, r, g, b) = badge;
    if dark * 12 < n || light * 60 < n || red * 100 < n || gold == 0 || count * 32 < n as u32 || count * 4 > n as u32 {
        return None;
    }
    Some((exe, Some(((r / count) << 16) | ((g / count) << 8) | (b / count))))
}

// Compare the actual premultiplied frame at its native size. A single large
// discrepancy (for example an unread dot) vetoes the whole substitution.
fn same_tray_art(p: &smooth_platform::image::Pixels, icon: &smooth_compose::Bitmap) -> bool {
    use smooth_platform::image::{trim, Pixels};
    if p.w != p.h || !(12..=32).contains(&p.w) || icon.w.min(icon.h) <= p.w || icon.w.max(icon.h) > 256 {
        return false;
    }
    let small = trim(p.clone());
    if small.w < 10 {
        return false;
    }
    let sample = Pixels { w: icon.w, h: icon.h, bgra: icon.bgra.clone() }.shrink(small.w, small.h);
    let mut diff = 0usize;
    for (a, b) in small.bgra.iter().zip(&sample.bgra) {
        let d = a.abs_diff(*b);
        if d > 56 {
            return false;
        }
        diff += d as usize;
    }
    diff <= small.bgra.len() * 9
}

fn matched_art(st: &State, i: usize, pinned: bool) -> Option<Rc<smooth_compose::Bitmap>> {
    let t = st.tray.get(i)?;
    let p = t.image.as_deref()?;
    if !(12..=32).contains(&p.w) || p.w != p.h || t.is_qq() || t.pin_key.starts_with("app:lghub_system_tray:") {
        return None;
    }
    let source = t.art_key.as_deref()?;
    // Even the first frame can carry a badge. Validate it against the source
    // before sharing the cached match between the dock and the flyout.
    if pinned && (t.changed_frame || st.tray.iter().enumerate().any(|(j, other)| i != j && other.available() && other.art_key == t.art_key)) {
        return None;
    }
    let key = format!("tray-match:{i}");
    if let Some(result) = st.icons.borrow().get(&key) {
        return result.clone();
    }
    let icon = st.icon(source)?;
    let result = same_tray_art(p, &icon).then_some(icon);
    st.icons.borrow_mut().insert(key, result.clone());
    result
}

#[test]
fn first_frame_badges_veto_hd_art_at_all_tray_sizes() {
    use smooth_platform::image::Pixels;
    let hd = smooth_compose::Bitmap::new(64, 64, [30, 110, 180, 255].repeat(4096));
    for side in [16u32, 20, 24, 32] {
        let mut p = Pixels { w: side, h: side, bgra: [30, 110, 180, 255].repeat((side * side) as usize) };
        assert!(same_tray_art(&p, &hd));
        for i in [0, side - 1, side * (side - 1), side * side - 1] {
            let at = i as usize * 4;
            p.bgra[at..at + 4].copy_from_slice(&[0, 0, 255, 255]);
            assert!(!same_tray_art(&p, &hd));
            p.bgra[at..at + 4].copy_from_slice(&[30, 110, 180, 255]);
        }
    }
}

#[test]
fn ordinary_tray_art_requires_a_clean_match() {
    use smooth_compose::Bitmap;
    use smooth_platform::image::Pixels;
    let mut p = Pixels { w: 16, h: 16, bgra: [36, 50, 96, 255].repeat(256) };
    let hi = Bitmap::new(64, 64, [36, 50, 96, 255].repeat(4096));
    assert!(same_tray_art(&p, &hi));
    p.bgra[252 * 4 + 2] = 255;
    assert!(!same_tray_art(&p, &hi));
    p.bgra[252 * 4 + 2] = 96;
    p.bgra[3] = 0;
    assert!(!same_tray_art(&p, &hi));
    assert!(!same_tray_art(&p, &Bitmap::new(16, 16, p.bgra.clone())));
    p.bgra = [54, 68, 114, 255].repeat(256);
    assert!(!same_tray_art(&p, &hi));
}

fn native_tray_art(st: &State, i: usize) -> Option<(Rc<smooth_compose::Bitmap>, Option<u32>)> {
    let t = st.tray.get(i)?;
    let p = t.image.as_deref()?;
    let (exe, badge) = tray_art(&t.pin_key, p)?;
    let app = st.apps.iter().find(|a| a.target.rsplit(['/', '\\']).next().is_some_and(|s| s.eq_ignore_ascii_case(exe)))?;
    let icon = st.icon(&app.id)?;
    (icon.w.min(icon.h) > p.w).then_some((icon, badge))
}

#[test]
fn tray_art_preserves_unknown_states() {
    use smooth_platform::image::Pixels;
    let mut p = Pixels { w: 16, h: 16, bgra: vec![0; 16 * 16 * 4] };
    for y in 1..15 {
        for x in 3..13 {
            let c = match (x, y) {
                (9.., 9..) => [150, 220, 30, 255],
                (_, 7..=8) => [2, 0, 240, 255],
                (_, 5) => [10, 180, 250, 255],
                (_, 10..) => [255; 4],
                _ => [0, 0, 0, 255],
            };
            let k = (y * 16 + x) * 4;
            p.bgra[k..k + 4].copy_from_slice(&c);
        }
    }
    assert_eq!(tray_art("app:qq:1", &p), Some(("qq.exe", Some(0x1edc96))));
    assert_eq!(tray_art("app:lghub_system_tray:1", &p), None);
    assert_eq!(tray_art("app:other:1", &p), None);
    p.bgra[3] = 255;
    assert_eq!(tray_art("app:qq:1", &p), None);
    p.bgra[3] = 0;
    for c in p.bgra.as_chunks_mut::<4>().0 {
        if c[2] != 255 {
            c[..3].fill(22);
        }
    }
    assert_eq!(tray_art("app:qq:1", &p), None);
    assert_eq!(tray_art("app:lghub_system_tray:1", &p), Some(("lghub_system_tray.exe", None)));
}

#[test]
fn pinned_art_is_automatic_and_never_overrides_a_changed_frame() {
    use smooth_compose::Bitmap;
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let mut t = smooth_platform::tray::Icon::default();
    let source = "tray-art:demo";
    t.art_key = Some(source.into());
    t.pin_key = "guid:demo".to_string();
    t.image = Some(smooth_platform::image::Pixels { w: 16, h: 16, bgra: [100, 110, 210, 255].repeat(256) }.into());
    st.tray.push(t.clone());
    assert!(matched_art(&st, 0, true).is_none());
    assert!(st.wanted.borrow().contains(source));
    st.icons.borrow_mut().insert(source.into(), Some(Bitmap::new(64, 64, [10, 20, 30, 255].repeat(4096))));
    assert!(matched_art(&st, 0, true).is_none());
    assert!(matched_art(&st, 0, false).is_none());
    st.icons.borrow_mut().remove("tray-match:0");
    st.icons.borrow_mut().insert(source.into(), Some(Bitmap::new(64, 64, [100, 110, 210, 255].repeat(4096))));
    assert_eq!(matched_art(&st, 0, true).unwrap().w, 64);
    assert_eq!(matched_art(&st, 0, false).unwrap().w, 64);
    st.tray[0].changed_frame = true;
    assert!(matched_art(&st, 0, true).is_none());
    st.tray[0].changed_frame = false;
    st.tray.push(t);
    assert!(matched_art(&st, 0, true).is_none());
    st.tray.pop();
    st.tray[0].pin_key = "app:qq:1".into();
    assert!(matched_art(&st, 0, true).is_none());
}

pub(super) fn tray_icon(ui: &mut Ui, i: usize, q: Rect, size: f32, pinned: bool) {
    let tip = tray_label(ui.st, i);
    let sprite = pinned.then(|| {
        let t = &ui.st.tray[i];
        if t.is_qq() {
            format!("pin:{}:{}", t.pin_key, t.hwnd)
        } else {
            format!("pin:{}", t.pin_key)
        }
    });
    let s = ui.spot(q, &tip, 11.0, Act::Tray(i));
    s.pic = sprite.clone();
    s.alt = Act::TrayMenu(i);
    s.tip = Some(format!("{tip}  ·  右键打开应用菜单  ·  Shift + 右键管理固定"));
    let key = format!("tray:{i}");
    let target = icon_target(if pinned { q.offset(0., -1.) } else { q }, size, ui.p.scale);
    let draw = if let Some((icon, badge)) = native_tray_art(ui.st, i) {
        Drawn::Tray(icon, badge, ui.c.dark)
    } else if let Some(icon) = matched_art(ui.st, i, pinned).or_else(|| ui.st.icon(&key)) {
        Drawn::Icon(icon, 1.)
    } else {
        ui.picture(&IconRef::File(key), target);
        return;
    };
    if let Some(key) = sprite {
        ui.out.sprites.push(Sprite { key, r: target, draw, magnify: false });
    } else {
        crate::ui::draw_sprite(ui.p, &ui.c, &draw, target);
    }
}
fn brightness(st: &State, ctx: Ctx) -> Option<&smooth_platform::power::Screen> {
    st.screens.iter().find(|s| s.monitor == ctx.monitor)
}

#[test]
fn brightness_never_controls_a_different_screen() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let ctx = Ctx { tools: false, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    st.screens.push(smooth_platform::power::Screen { monitor: 2, level: 0.5 });
    assert!(brightness(&st, ctx).is_none());
    st.screens.push(smooth_platform::power::Screen { monitor: 1, level: 0.3 });
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.3);
}

fn main_size(st: &State, ctx: Ctx) -> (f32, bool, bool) {
    let limit = ctx.h - if st.cfg.bar.dual() { crate::layout::TOP_STRIP + 4.0 } else { crate::layout::MARGIN } - crate::layout::strip(st) - 8.0;
    let rows = tray(st).len().div_ceil(TRAY_COLS);
    let reserved = PAD * 2. + 132. + 12. + 48. + 152. + 36. + if brightness(st, ctx).is_some() { 48. } else { 0. };
    let fit = ((limit - reserved - 36.) / 42.).floor().max(0.) as usize;
    let tray_h = if rows == 0 { 0. } else { 36. + 42. * rows.min(fit) as f32 };
    let mut h = PAD * 2.0 + 132.0 + 12.0 + 48.0 + 152.0 + 36.0 + tray_h;
    if brightness(st, ctx).is_some() {
        h += 48.0;
    }
    let head = st.cfg.bar.dual() && h + 42.0 <= limit;
    if head {
        h += 42.0;
    }
    let player = st.cfg.bar.dual() && st.cfg.home.media && st.track.is_some() && h + 126.0 <= limit;
    if player {
        h += 126.0;
    }
    (h, head, player)
}

pub fn size(st: &State, ctx: Ctx, q: Quick) -> (f32, f32) {
    let h = match q {
        Quick::Main => main_size(st, ctx).0,
        Quick::Wifi => 440.,
        Quick::Bluetooth => PAD * 2. + 48. + (st.net.devices.len().clamp(2, 6) as f32) * 48. + 46.,
        Quick::Tray => (PAD * 2.0 + 48.0 + tray(st).len().max(1) as f32 * 46.0).min(500.0),
        Quick::Sound => (PAD * 2.0 + 48.0 + 28.0 + st.sound.devices.len() as f32 * 44.0 + 44.0 + session_height(st)).min(620.0),
        Quick::Power => PAD * 2.0 + 48.0 + if st.battery.is_some() { 76.0 } else { 0.0 } + if st.mode.is_some() { 28.0 + 40.0 + 12.0 } else { 0.0 } + 28.0 + st.plans.len() as f32 * 42.0 + 44.0,
    };
    (W, h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area().inset(PAD, PAD);
    match q {
        Quick::Main => main(ui, a),
        Quick::Tray => {
            let mut a = a;
            head(ui, &mut a, "系统托盘 · 右侧开关固定图标", None);
            let n = tray(ui.st).len();
            if n == 0 {
                ui.center(tr("No tray icons"), a, 13.0, 400, ui.c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * 46.0));
            }
        }
        Quick::Wifi => wifi(ui, a),
        Quick::Bluetooth => bluetooth(ui, a),
        Quick::Sound => {
            let mut a = a;
            head(ui, &mut a, tr("Sound"), None);
            let st = ui.st;
            ui.out.body = Some((a, 28.0 + st.sound.devices.len() as f32 * 44.0 + 44.0 + session_height(st)));
        }
        Quick::Power => power(ui, a),
    }
}

fn head(ui: &mut Ui, a: &mut Rect, title: &str, switch: Option<(bool, Act)>) {
    let mut h = a.cut_top(36.0);
    a.cut_top(12.0);
    ui.icon_button(h.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    h.cut_left(8.0);
    if let Some((on, act)) = switch {
        ui.toggle(h.cut_right(46.0), 0.0, 12.0, on, title, act);
    }
    ui.text(title, h, 15.0, 600, ui.c.text);
}

/// A wide tile: the left part switches, the arrow leads further.
#[allow(clippy::too_many_arguments)]
fn wide(ui: &mut Ui, r: Rect, glyph: char, title: &str, sub: &str, on: bool, act: Act, more: Option<Act>) {
    let c = ui.c;
    let tone = match glyph {
        g::BLUETOOTH => Tone::Iris,
        g::SPEAKER | g::HEADPHONES => Tone::Mint,
        g::SPEED | g::LEAF => Tone::Amber,
        _ => Tone::Ocean,
    };
    let ink = ui.ink(tone);
    if ui.styled() {
        ui.slab(r, 17., c.card);
        if on {
            ui.p.fill_gradient(r, 17., &[(0., ink.alpha(if c.dark { 0.22 } else { 0.17 })), (1., ink.alpha(0.035))], true);
            ui.p.stroke(r, 17., 1. / ui.p.scale, ink.alpha(0.23));
        }
    } else {
        ui.p.fill(r, 17., if on { c.accent.alpha(0.24) } else { c.card });
    }
    let s = ui.spot(r, &format!("{title}: {sub}"), 17.0, act);
    s.role = Role::Toggle(on);
    let mut a = r.inset(11.0, 0.0);
    let i = a.cut_left(36.0).center(36.0, 36.0);
    if ui.styled() {
        if on {
            ui.enamel(i, 12., ink);
        } else {
            ui.p.fill(i, 12., c.track);
        }
        let fg = if !on {
            c.dim
        } else if c.dark {
            smooth_core::color::rgb(0x0d172e)
        } else {
            smooth_core::color::Color::WHITE
        };
        ui.p.icon(glyph, i, 17., fg);
    } else {
        ui.p.circle(i.cx(), i.cy(), 18.0, if on { c.accent } else { c.track });
        ui.p.icon(glyph, i, 16.0, if on { c.on_accent } else { c.text });
    }
    a.cut_left(10.0);
    if let Some(m) = more {
        let b = a.cut_right(22.0);
        if ui.styled() {
            let tab = b.offset(3., 0.).center(23., 29.);
            ui.p.fill(tab, 11., if on { ink.alpha(0.09) } else { c.well });
        }
        ui.p.icon(g::RIGHT, b.offset(if ui.styled() { 3. } else { 0. }, 0.), 11.0, if ui.styled() && on { ink } else { c.dim });
        ui.spot(rect(b.x - 6.0, r.y, r.right() - b.x + 6.0, r.h), &format!("{title}: {}", tr("more")), 17.0, m);
    }
    ui.text(title, rect(a.x, a.cy() - 18.0, a.w, 18.0), 13.0, 600, c.text);
    ui.text(sub, rect(a.x, a.cy() + 1.0, a.w, 16.0), 11.5, 400, c.dim);
}

fn small(ui: &mut Ui, r: Rect, glyph: char, label: &str, on: Option<bool>, act: Act) {
    let c = ui.c;
    let lit = on == Some(true);
    let tone = match glyph {
        g::BELL | g::NIGHT => Tone::Amber,
        g::FOCUS | g::CAST => Tone::Iris,
        g::BRUSH | g::PICKER => Tone::Rose,
        g::PICTURE => Tone::Mint,
        _ => Tone::Ocean,
    };
    if lit {
        ui.accent_tile(r, 15.);
    } else {
        ui.slab(r, 15., c.card);
    }
    let ink = if lit {
        c.on_accent
    } else if ui.styled() {
        ui.ink(tone)
    } else {
        c.text
    };
    let tile = rect(r.x, r.y + if r.h < 58. { 2. } else { 9. }, r.w, 24.0);
    if ui.styled() && r.h >= 58. {
        ui.p.fill(tile.center(35., 30.), 11., ink.alpha(if lit { 0.17 } else { 0.105 }));
    }
    ui.p.icon(glyph, tile, if ui.styled() { 18. } else { 17. }, ink);
    ui.center(label, rect(r.x + 3.0, r.bottom() - if r.h < 58. { 19. } else { 25. }, r.w - 6.0, 16.0), 10.8, 400, if lit { c.on_accent } else { c.dim });
    let s = ui.spot(r, label, 15.0, act);
    match glyph {
        g::BELL => {
            s.alt = Control::Notifications.menu();
            s.tip = Some("仅控制 Aether 提醒 · 右键进入 Windows 通知设置".into());
        }
        g::FOCUS => {
            s.alt = Control::Focus.menu();
            s.tip = Some("Aether 专注计时 · 右键查看系统选项".into());
        }
        g::BRUSH | g::PICKER => {
            s.alt = Control::Theme.menu();
            s.tip = Some("右键查看系统颜色与桌面外观".into());
        }
        _ => {}
    }
    if let Some(v) = on {
        s.role = Role::Toggle(v);
    }
}

pub fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Efficiency => tr("Efficiency"),
        Mode::Balanced => tr("Balanced"),
        Mode::Performance => tr("Performance"),
    }
}

fn main(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(36.);
    let min = 164. + if brightness(st, ui.ctx).is_some() { 48. } else { 0. } + if tray(st).is_empty() { 0. } else { 36. } + 100.;
    if a.h < min {
        let content = main_size(st, ui.ctx).0 - 2. * PAD - 36. + if st.mixer { session_height(st) - 112. } else { 0. };
        ui.out.body = Some((a, content));
    } else {
        controls(ui, a, false);
    }
    ui.icon_button(foot.cut_right(36.0), g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power)));
    ui.icon_button(foot.cut_right(36.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Desktop)));
    ui.icon_button(foot.cut_right(36.0), g::LOCK, tr("Lock"), Act::Session(Session::Lock));
    ui.icon_button(foot.cut_right(36.0), '\u{E7FC}', "游戏免打扰", Act::Open(What::Settings(Page::Games)));
    if let Some(b) = &st.battery {
        ui.spot(foot, "电源与电池", 10., Act::Open(What::Quick(Quick::Power)));
        ui.p.icon(battery_glyph(b), foot.cut_left(24.0), 18.0, c.text);
        foot.cut_left(6.0);
        let left = b.minutes.map(|m| format!(" · {}", smooth_core::i18n::span(m as i64 * 60))).unwrap_or_default();
        ui.text(&(smooth_core::i18n::percent(b.percent) + &left), foot, 12.5, 400, c.dim);
    } else if let Some(m) = st.in_use.microphone.first() {
        ui.spot(foot, "麦克风隐私", 10., Act::Url("ms-settings:privacy-microphone".into())).alt = Control::Microphone.menu();
        ui.p.icon(g::MIC, foot.cut_left(20.0), 14.0, c.warn);
        foot.cut_left(6.0);
        ui.text(&tr("{} is listening").replace("{}", &st.app_name(m)), foot, 12.5, 400, c.dim);
    } else if foot.w >= 104. {
        let b = ui.button(foot.cut_left(104.), Some(g::HEADPHONES), "媒体与歌词", Kind::Quiet, Act::Open(What::Settings(Page::Home)));
        b.alt = Control::Media.menu();
        b.tip = Some("查看歌词同步状态 · 右键打开媒体菜单".into());
    }
}

fn controls(ui: &mut Ui, mut a: Rect, scroll: bool) {
    let (st, c) = (ui.st, ui.c);
    let n = &st.net;
    let (_, head, player) = main_size(st, ui.ctx);
    let icons = tray(st);
    let compact = a.h < 344. + if brightness(st, ui.ctx).is_some() { 48. } else { 0. } + if icons.is_empty() { 0. } else { 36. };
    let row_h = if compact { 48. } else { 62. };
    if head {
        let mut r = a.cut_top(32.0).inset(5.0, 0.0);
        ui.text("控制中心", r, 17.0, 600, c.text);
        ui.icon_button(r.cut_right(32.0), g::BRUSH, "桌面外观", Act::Open(What::Settings(Page::Desktop)));
        a.cut_top(10.0);
    }
    let row = a.cut_top(row_h).columns(2, 8.0);
    let name = if n.name.is_empty() { tr("Not connected") } else { &n.name };
    match n.wifi {
        Some(on) if n.wireless || n.name.is_empty() => {
            wide(ui, row[0], if on { net_glyph(st) } else { g::WIFI[0] }, "Wi-Fi", if on { name } else { tr("Off") }, on, Act::Wifi(!on), Some(Act::Open(What::Quick(Quick::Wifi))))
        }
        w => wide(
            ui,
            row[0],
            net_glyph(st),
            tr("Network"),
            name,
            n.online,
            if w.is_some() { Act::Open(What::Quick(Quick::Wifi)) } else { Act::Url("ms-settings:network-status".into()) },
            w.map(|_| Act::Open(What::Quick(Quick::Wifi))),
        ),
    }
    let bt = n.bluetooth.unwrap_or(false);
    let sub = match n.devices.iter().find(|d| d.connected) {
        _ if n.bluetooth.is_none() => tr("Not available"),
        _ if !bt => tr("Off"),
        Some(d) => &d.name,
        None => tr("On"),
    };
    wide(
        ui,
        row[1],
        g::BLUETOOTH,
        "蓝牙",
        sub,
        bt,
        n.bluetooth.map_or_else(|| Act::Url("ms-settings:bluetooth".into()), |on| Act::Bluetooth(!on)),
        n.bluetooth.map(|_| Act::Open(What::Quick(Quick::Bluetooth))),
    );
    a.cut_top(8.0);
    let row = a.cut_top(row_h).columns(2, 8.0);
    let out = st.sound.devices.iter().find(|d| d.id == st.sound.device);
    wide(
        ui,
        row[0],
        if out.is_some_and(|d| d.headphones) { g::HEADPHONES } else { g::SPEAKER },
        tr("Sound"),
        out.map_or(tr("No output"), |d| &d.name),
        !st.sound.muted && out.is_some(),
        Act::Mute,
        Some(Act::Open(What::Quick(Quick::Sound))),
    );
    let plan = st.mode.map(mode_name).or(st.plans.iter().find(|p| p.active).map(|p| p.name.as_str())).unwrap_or("");
    let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
    wide(ui, row[1], if saver { g::LEAF } else { g::SPEED }, tr("Power"), plan, saver, Act::Open(What::Quick(Quick::Power)), Some(Act::Open(What::Quick(Quick::Power))));
    a.cut_top(12.0);
    if let Some(s) = brightness(st, ui.ctx) {
        ui.slider(a.cut_top(38.0), s.level, Some(g::SUN), tr("Brightness"), Slide::Brightness(s.monitor));
        a.cut_top(10.0);
    }
    let mut volume = a.cut_top(38.0);
    let button = volume.cut_right(38.0);
    volume.cut_right(6.0);
    ui.slider(volume, if st.sound.muted { 0.0 } else { st.sound.volume }, Some(volume_glyph(st)), tr("Volume"), Slide::Volume);
    a.cut_top(10.0);

    if ui.styled() {
        ui.slab(button, 14., c.card);
        if st.mixer {
            ui.p.fill(button, 14., c.accent.alpha(0.22));
        }
    }
    let label = tr("Volume mixer");
    let toggle = ui.icon_button(button, if st.mixer { g::UP } else { g::DOWN }, label, Act::Mixer);
    toggle.role = Role::Toggle(st.mixer);
    toggle.tip = Some(label.into());

    // Use the tile area so the volume control and the tray stay under the pointer.
    let reserve = if icons.is_empty() { 0. } else { 36. };
    let tile_height = if scroll && st.mixer {
        session_height(st) + 40.
    } else if compact {
        (a.h - reserve).clamp(0., 152.)
    } else {
        152.
    };
    let mut tiles = a.cut_top(tile_height);
    if st.mixer {
        ui.text(label, tiles.cut_top(28.).inset(4., 0.), 12.5, 600, c.dim);
        tiles.cut_bottom(12.);
        if scroll {
            sessions(ui, tiles);
        } else {
            ui.out.body = Some((tiles, session_height(st)));
        }
    } else {
        shortcuts(ui, tiles);
    }
    if player {
        super::home::media(ui, a.cut_top(116.0));
        a.cut_top(10.0);
    }
    if !icons.is_empty() {
        let mut heading = a.cut_top(28.0).inset(4.0, 0.0);
        let label = if a.h < 42. * icons.len().div_ceil(TRAY_COLS) as f32 + 8. { "全部托盘图标" } else { tr("Pin icons") };
        let width = ui.p.measure(label, 13.0, 600) + 40.0;
        ui.button(heading.cut_right(width), Some(g::PIN), label, Kind::Normal, Act::Open(What::Quick(Quick::Tray)));
        ui.text(tr("In the background"), heading, 12.5, 600, c.dim);
        let fit = ((a.h - 8.) / 42.).floor().max(0.) as usize;
        if ui.styled() && fit > 0 {
            let visible = icons.len().div_ceil(TRAY_COLS).min(fit);
            let shelf = rect(a.x, a.y + 1., a.w, visible as f32 * 42. - 2.);
            ui.p.fill(shelf, 15., c.well);
        }
        for row in icons.chunks(TRAY_COLS).take(fit) {
            for (i, r) in row.iter().zip(a.cut_top(42.0).columns(TRAY_COLS, 0.0)) {
                tray_icon(ui, *i, r.center(38.0, 38.0), 23.0, false);
            }
        }
        a.cut_top(8.0);
    }
}
fn shortcuts(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let focus = st.timer.as_ref().is_some_and(|t| t.focus);
    let tiles: [(char, &str, Option<bool>, Act); 8] = [
        (g::BELL, "本栏勿扰", Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true))),
        (g::FOCUS, tr("Focus"), Some(focus), if st.timer.is_some() { Act::Open(What::Focus) } else { Act::Focus }),
        (g::BRUSH, if c.dark { tr("Dark") } else { tr("Light") }, Some(c.dark), {
            let dark = c.dark;
            Act::Set(Rc::new(move |c| c.look.theme = if dark { smooth_core::config::Theme::Light } else { smooth_core::config::Theme::Dark }))
        }),
        (g::PICTURE, tr("Screenshot"), None, Act::Url("ms-screenclip:".into())),
        (g::PICKER, tr("Colour picker"), None, Act::ColorPicker),
        (g::NIGHT, tr("Night light"), None, Act::Url("ms-settings:nightlight".into())),
        (g::CAST, tr("Cast"), None, Act::Url("ms-settings-connectabledevices:devicediscovery".into())),
        (g::ACCESS, tr("Accessibility"), None, Act::Url("ms-settings:easeofaccess-display".into())),
    ];
    let row_height = ((a.h - 8.) * 0.5).min(66.);
    let mut it = tiles.into_iter();
    for _ in 0..2 {
        for r in a.cut_top(row_height).columns(4, 8.0) {
            if let Some((gl, l, on, act)) = it.next() {
                small(ui, r, gl, l, on, act);
            }
        }
        a.cut_top(8.0);
    }
}

fn wifi(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.wifi.unwrap_or(false);
    head(ui, &mut a, "Wi-Fi", st.net.wifi.map(|on| (on, Act::Wifi(!on))));
    let mut foot = a.cut_bottom(36.0);
    if on {
        let refresh = foot.cut_left(132.0);
        foot.cut_left(8.0);
        if st.net.scanning {
            ui.button(refresh, None, tr("Refreshing…"), Kind::Quiet, Act::None).glow = None;
        } else {
            ui.button(refresh, Some(g::REFRESH), tr("Refresh"), Kind::Normal, Act::RefreshWifi);
        }
    }
    ui.button(foot, None, tr("Network settings"), Kind::Normal, Act::Url("ms-settings:network-wifi".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::WIFI[0], tr("Wi-Fi is off"), "");
    } else if st.net.blocked {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::PLACE, tr("Windows hides the network list"), tr("Allow location access for desktop apps"));
        ui.button(rect(a.cx() - 90.0, a.bottom() - 110.0, 180.0, 34.0), None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-location".into()));
    } else if st.net.networks.is_empty() {
        ui.empty(a, g::WIFI[4], tr("Looking for networks…"), "");
    } else {
        let ask = st.wifi_ask.is_some() as u8 as f32 * 46.0;
        ui.out.body = Some((a, st.net.networks.len() as f32 * 48.0 + ask));
    }
}

fn bluetooth(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.bluetooth.unwrap_or(false);
    head(ui, &mut a, "蓝牙", st.net.bluetooth.map(|on| (on, Act::Bluetooth(!on))));
    let mut foot = a.cut_bottom(36.0);
    let button = foot.cut_right(40.);
    foot.cut_right(8.);
    ui.button(foot, Some(g::SETTINGS), "管理蓝牙设备", Kind::Normal, Act::Url("ms-settings:bluetooth".into()));
    ui.icon_button(button, g::REFRESH, "刷新设备", Act::RefreshBluetooth).tip = Some("刷新设备".into());
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::BLUETOOTH, if st.net.bluetooth.is_none() { "未检测到蓝牙适配器" } else { tr("Bluetooth is off") }, "");
    } else if st.net.devices.is_empty() {
        ui.empty(a, g::BLUETOOTH, tr("No paired devices"), "在 Windows 设置中添加设备");
    } else {
        ui.out.body = Some((a, st.net.devices.len() as f32 * 48.0));
    }
}

fn power(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    head(ui, &mut a, tr("Power"), None);
    if let Some(b) = st.battery.as_ref().filter(|_| a.h >= 190. + if st.mode.is_some() { 80. } else { 0. }) {
        let mut r = a.cut_top(64.0);
        a.cut_top(12.0);
        ui.card(r);
        r = r.inset(16.0, 0.0);
        let ring = r.cut_left(44.0);
        let col = if b.percent <= 15 && !b.plugged { c.bad } else { c.good };
        ui.p.ring(ring.cx(), ring.cy(), 18.0, 4.5, b.percent as f32 / 100.0, col, c.track);
        r.cut_left(12.0);
        ui.text(&smooth_core::i18n::percent(b.percent), rect(r.x, r.cy() - 21.0, r.w, 22.0), 17.0, 600, c.text);
        let sub = if b.charging {
            tr("Charging").to_string()
        } else if b.plugged {
            tr("Plugged in").to_string()
        } else {
            b.minutes.map_or(tr("On battery").to_string(), |m| tr("{} left").replace("{}", &smooth_core::i18n::span(m as i64 * 60)))
        };
        ui.text(&sub, rect(r.x, r.cy() + 2.0, r.w, 18.0), 12.5, 400, c.dim);
    }
    if let Some(m) = st.mode {
        ui.text(tr("Mode"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        let items: Vec<_> = [Mode::Efficiency, Mode::Balanced, Mode::Performance].into_iter().map(|x| (mode_name(x).to_string(), x == m, Act::Mode(x))).collect();
        ui.segments(a.cut_top(40.0), &items);
        a.cut_top(12.0);
    }
    ui.text(tr("Plan"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    let footer = a.cut_bottom(36.);
    a.cut_bottom(8.);
    if !st.plans.is_empty() {
        ui.out.body = Some((a, st.plans.len() as f32 * 42.));
    }
    ui.button(footer, None, tr("Power settings"), Kind::Normal, Act::Url("ms-settings:powersleep".into()));
}

fn choice(ui: &mut Ui, r: Rect, label: &str, on: bool, act: Act) {
    let c = ui.c;
    ui.p.fill(r, 12.0, if on { c.accent.alpha(0.22) } else { c.card });
    let mut a = r.inset(14.0, 0.0);
    if on {
        ui.p.icon(g::CHECK, a.cut_right(20.0), 13.0, c.accent);
    }
    ui.text(label, a, 13.0, if on { 600 } else { 400 }, c.text);
    ui.spot(r, label, 12.0, act).role = Role::Radio(on);
}

pub fn body(ui: &mut Ui, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match q {
        Quick::Tray => {
            for i in tray(st) {
                let r = a.cut_top(46.0).inset(0.0, 2.0);
                let key = st.tray[i].pin_key.clone();
                let label = tray_label(st, i);
                let on = st.cfg.bar.tray_pins.contains(&key);
                ui.p.fill(r, 13.0, c.card);
                let mut target = r;
                let pin = target.cut_right(65.0);
                ui.toggle(pin, 12.0, 13.0, on, &label, toggle_pin(key));
                if let Some(s) = ui.out.spots.last_mut() {
                    s.alt = Act::TrayMenu(i);
                }
                let spot = ui.spot(target, &label, 12.0, Act::Tray(i));
                spot.alt = Act::TrayMenu(i);
                let mut row = r.inset(12.0, 0.0);
                ui.picture(&IconRef::App(format!("tray:{i}")), row.cut_left(22.0).center(16.0, 16.0));
                row.cut_left(10.0);
                row.cut_right(54.0);
                ui.text(&label, row, 13.0, 500, c.text);
            }
        }
        Quick::Wifi => {
            for w in &st.net.networks {
                let r = a.cut_top(48.0).inset(0.0, 2.0);
                let ask = w.secure && !w.known;
                ui.spot(r, &w.ssid, 12.0, if w.connected { Act::Disconnect } else { Act::Connect(w.ssid.clone(), ask) }).role = Role::Radio(w.connected);
                let mut r = r.inset(12.0, 0.0);
                ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(20.0), 16.0, if w.connected { c.accent } else { c.text });
                r.cut_left(12.0);
                if w.secure {
                    ui.p.icon(g::LOCK, r.cut_right(18.0), 11.0, c.faint);
                }
                if w.connected {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                    ui.text(tr("Connected"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
                } else if st.net.failed.as_deref() == Some(&w.ssid) {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 400, c.text);
                    ui.text(tr("Could not connect"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.warn);
                } else {
                    ui.text(&w.ssid, r, 13.0, 400, c.text);
                }
                if st.wifi_ask.as_deref() == Some(&w.ssid) {
                    let mut f = a.cut_top(46.0).inset(0.0, 4.0);
                    ui.button(f.cut_right(90.0), None, tr("Connect"), Kind::Primary, Act::Submit(Field::WifiPassword));
                    f.cut_right(8.0);
                    ui.field(f, Field::WifiPassword, tr("Password"), Some(g::KEY), 13.0);
                }
            }
        }
        Quick::Bluetooth => {
            for d in &st.net.devices {
                let row = a.cut_top(48.0).inset(0., 2.);
                let mut r = row.inset(12., 0.);
                let menu = Control::Device(d.clone()).menu();
                let s = ui.spot(row, &d.name, 12., menu.clone());
                s.alt = d.container.map_or(menu, Act::DeviceOptions);
                s.detail = if d.connected { tr("Connected") } else { tr("Paired") }.into();
                s.tip = Some(if d.container.is_some() { "单击查看设备选项 · 右键查看 Windows 可用操作" } else { "设备选项与 Windows 蓝牙设置" }.into());
                ui.p.icon(g::MORE, r.cut_right(20.), 16., c.dim);
                r.cut_right(8.);
                ui.p.icon(g::BLUETOOTH, r.cut_left(20.0), 15.0, if d.connected { c.accent } else { c.dim });
                r.cut_left(12.0);
                if let Some(b) = d.battery {
                    ui.right(&smooth_core::i18n::percent(b), r.cut_right(44.0), 12.5, 600, c.dim);
                    r.cut_right(5.);
                }
                ui.text(&d.name, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                ui.text(if d.connected { tr("Connected") } else { tr("Paired") }, rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
            }
        }
        Quick::Sound => {
            ui.text(tr("Play through"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            for d in &st.sound.devices {
                let r = a.cut_top(44.0).inset(0.0, 2.0);
                choice(ui, r, &d.name, d.id == st.sound.device, Act::Output(d.id.clone()));
            }
            a.cut_top(12.0);
            ui.text(tr("Apps"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            a.cut_top(4.0);
            sessions(ui, a);
        }
        Quick::Power => {
            for p in &st.plans {
                let r = a.cut_top(42.).inset(0., 2.);
                choice(ui, r, &p.name, p.active, Act::Plan(p.id));
            }
        }
        Quick::Main if !st.mixer || (a.h - session_height(st)).abs() > 0.5 => controls(ui, a, true),
        Quick::Main => sessions(ui, a),
    }
}

fn session_height(st: &State) -> f32 {
    st.sound.sessions.len().max(1) as f32 * 56.0
}

fn sessions(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.sound.sessions.is_empty() {
        ui.text(tr("Nothing is playing"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.faint);
    }
    for s in &st.sound.sessions {
        let mut r = a.cut_top(56.0).inset(4.0, 2.0);
        let name = if s.exe.is_empty() { tr("System sounds").to_string() } else { st.app_name(&s.exe) };
        let i = r.cut_left(32.0).center(30.0, 30.0);
        if s.exe.is_empty() {
            ui.p.icon(g::SPEAKER, i, 18.0, c.dim);
        } else {
            ui.picture(&IconRef::App(s.exe.clone()), i);
        }
        ui.spot(i, &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
        r.cut_left(12.0);
        let mut top = r.cut_top(24.0);
        ui.right(&if s.muted { tr("Muted").to_string() } else { percent(s.volume) }, top.cut_right(64.0), 11.5, 400, c.dim);
        ui.text(&name, top, 12.5, 600, c.text);
        let line = r.cut_top(18.0);
        let v = if s.muted { 0.0 } else { s.volume };
        let b = rect(line.x, line.cy() - 3.0, line.w, 6.0);
        ui.p.fill(b, 3.0, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).max(6.0), 6.0), 3.0, c.accent);
        ui.p.circle(b.x + 6.0 + (b.w - 12.0) * v, b.cy(), 7.0, c.accent.mix(c.text, 0.35));
        let s = ui.spot(line, &name, 0.0, Act::Slide(Slide::App(s.exe.clone())));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_keeps_volume_and_tray_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { tools: false, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let closed = size(&st, ctx, Quick::Main);
        st.mixer = true;
        assert_eq!(size(&st, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 56.0);
        st.sound.sessions = vec![smooth_platform::audio::Session { exe: String::new(), volume: 0.5, muted: false, playing: true }; 10];
        assert_eq!(size(&st, ctx, Quick::Main), closed);
        assert_eq!(session_height(&st), 560.0);
    }
}
