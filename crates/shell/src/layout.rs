// Modified by Aether Desktop contributors on 2026-12-31, based on Smooth 0.6.0.
//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub fn strip(st: &State) -> f32 {
    bar::height(st) + MARGIN * 2.0
}
pub const TOP_STRIP: f32 = bar::HEADER + MARGIN * 2.0;

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    ctx.tools = false;
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    if st.cfg.bar.dual() {
        items.retain(|i| i.kind != Island::Status && (i.kind != Island::Pill || st.pill() != crate::state::Pill::Idle));
    }
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    let extra = bar::tools_width(st);
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (2.0 * bar::PAD + bar::slot(st), ctx.w - MARGIN * 2.0 - others);
        ctx.tools = extra > 0.0 && room >= least + extra + bar::slot(st) * n.min(6) as f32 && (n <= 6 || room >= least + extra + bar::slot(st) * 7.0);
        let pad = least + if ctx.tools { extra } else { 0.0 };
        ctx.apps = fit_apps(n, bar::slot(st), pad, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed() && grown.is_none_or(|(owner, _)| owner != i.kind)).max_by_key(|i| (i.kind != Island::Tray, far(i))).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // At the end of the row, the button for the desktop goes to the corner, where Windows has its own. The rest stays in the middle.
    let corner = items.pop_if(|i| i.kind == Island::ShowDesktop).map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w });
    let mut placed = row(&items, ctx.w, GAP);
    // Centre the Dock between the media and status controls. Custom widget lists keep the whole row centred.
    use smooth_core::config::DockAlign;
    if grown.is_none() && st.cfg.bar.align != DockAlign::Center {
        if let (Some(a), Some(b)) = (placed.first(), placed.last()) {
            let lo = MARGIN - a.x;
            let hi = ctx.w - MARGIN - b.x - b.w - corner.as_ref().map_or(0.0, |c| c.w + GAP);
            if lo <= hi {
                let shift = if st.cfg.bar.align == DockAlign::Left { lo } else { hi };
                for item in &mut placed {
                    item.x += shift;
                }
            }
        }
    } else if grown.is_none()
        && order.first() == Some(&Island::Pill)
        && (order.get(1) == Some(&Island::Apps) || order.get(1..3) == Some(&[Island::Performance, Island::Apps]))
        && order.iter().all(|i| matches!(i, Island::Pill | Island::Apps | Island::Performance | Island::Status | Island::ShowDesktop | Island::Tray | Island::Workspace))
    {
        if let (Some(a), Some(b), Some(dock)) = (placed.first(), placed.last(), placed.iter().find(|t| t.kind == Island::Apps)) {
            let (lo, hi) = (MARGIN - a.x, ctx.w - MARGIN - b.x - b.w);
            if lo <= hi {
                let shift = ((ctx.w - dock.w) * 0.5 - dock.x).round().clamp(lo, hi);
                for item in &mut placed {
                    item.x += shift;
                }
            }
        }
    }
    let corner = corner.filter(|c| {
        let room = placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x);
        if !room {
            items.push(Item { kind: c.kind, w: c.w });
            placed = row(&items, ctx.w, GAP);
        }
        room
    });
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x)));
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let dock = bar::height(st);
    let place = |p: Placed<Island>| {
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ => dock,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { ctx.h - MARGIN - h } else { MARGIN }, p.w, h))
    };
    let mut positions: Vec<_> = placed.into_iter().map(place).collect();
    if st.cfg.bar.dual() {
        positions.push((Island::Status, rect(MARGIN, MARGIN, (ctx.w - 2.0 * MARGIN).max(1.0), bar::HEADER)));
    }
    positions
}

/// Keep popovers clear of the dock and magnified icons.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let inset = MARGIN + bar::height(st) + gap;
    let top = if st.cfg.bar.dual() { TOP_STRIP + 4.0 } else { MARGIN };
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - top).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.dual() && from.cy() <= TOP_STRIP {
        top
    } else if st.cfg.bar.edge == Edge::Bottom {
        ctx.h - inset - h
    } else {
        inset
    };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    if st.cfg.bar.dual() && from.cy() <= TOP_STRIP {
        return rect(x, (TOP_STRIP + gap).min((ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1);
    }
    let bottom = ctx.h - MARGIN - bar::height(st);
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::height(st) - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if st.cfg.bar.dual() && y <= TOP_STRIP {
        return above(st, ctx, rect(x, y, 0.0, 0.0), s, 4.0);
    }
    let strip = strip(st);
    if if bottom { y > ctx.h - strip } else { y < strip } {
        return above(st, ctx, rect(x, if bottom { ctx.h - strip } else { strip }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn notice(st: &State, ctx: Ctx, dock: Rect, size: (f32, f32)) -> Rect {
    above(st, ctx, dock, size, 16.0)
}
pub fn sheet(ctx: Ctx, size: (f32, f32), position: Option<[f32; 2]>) -> Rect {
    let Some([x, y]) = position else { return middle(ctx, size) };
    rect((MARGIN + (ctx.w - size.0 - 2.0 * MARGIN).max(0.0) * x.clamp(0.0, 1.0)).round(), (MARGIN + (ctx.h - size.1 - 2.0 * MARGIN).max(0.0) * y.clamp(0.0, 1.0)).round(), size.0, size.1)
}
pub fn sheet_anchor(ctx: Ctx, r: Rect, x: f32, y: f32) -> [f32; 2] {
    let axis = |v: f32, span: f32| ((v - MARGIN) / (span - 2.0 * MARGIN).max(1.0)).clamp(0.0, 1.0);
    [axis(x, ctx.w - r.w), axis(y, ctx.h - r.h)]
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { tools: false, apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn sheet_position_and_row_alignment() {
        let sh = shared();
        for width in [720.0, 1280.0, 1920.0, 3840.0] {
            let (mut ctx, mut st) = screen(width, 880.);
            let size = (600., 500.);
            let far = sheet(ctx, size, Some([1.0, 1.0]));
            assert!(far.right() <= width && far.bottom() <= ctx.h);
            assert_eq!(sheet_anchor(ctx, far, -200., 10000.), [0.0, 1.0]);
            for value in [smooth_core::config::DockAlign::Right, smooth_core::config::DockAlign::Left] {
                st.cfg.bar.align = value;
                let row = islands(&st, &sh, &mut ctx, None);
                assert!(row.windows(2).all(|q| q[0].1.right() + GAP <= q[1].1.x + 0.1));
                if value == smooth_core::config::DockAlign::Right {
                    assert_eq!(row.last().unwrap().1.right(), width - MARGIN);
                } else {
                    assert_eq!(row[0].1.x, MARGIN);
                }
            }
        }
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn dock_adapts_without_moving_its_center_or_overlapping_panels() {
        let sh = shared();
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let (mut ctx, mut st) = screen(3840.0 / scale, 2160.0 / scale);
            st.tasks = (0..36).map(|n| smooth_core::tasks::Task { id: n.to_string(), windows: vec![], pinned: true }).collect();
            for size in [16.0, 30.0, 36.0, 40.0] {
                st.cfg.bar.icon_size = size;
                for edge in [Edge::Bottom, Edge::Top] {
                    st.cfg.bar.edge = edge;
                    let row = islands(&st, &sh, &mut ctx, None);
                    let dock = row.iter().find(|(i, _)| *i == Island::Apps).unwrap().1;
                    assert!(row.windows(2).all(|q| q[0].1.right() + GAP <= q[1].1.x + 0.1));
                    assert!(row.iter().all(|(_, r)| r.x >= MARGIN - 1. && r.right() <= ctx.w - MARGIN + 1. && r.y == dock.y && r.h == dock.h && r.bottom() == dock.bottom()));
                    assert_eq!(dock.h, (size + 16.0).max(42.0));
                    assert_eq!(strip(&st), dock.h + 2.0 * MARGIN);
                    let r = notice(&st, ctx, dock, (198., 38.));
                    assert!(r.y > dock.bottom() || r.bottom() < dock.y);
                }
            }
        }
    }
    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn dual_panels_stay_between_the_taskbars() {
        let sh = shared();
        for (w, h) in [(800., 600.), (1280., 720.), (1920., 1080.)] {
            let (mut ctx, mut st) = screen(w, h);
            st.cfg.preset(smooth_core::config::Desktop::Dawn);
            let list = islands(&st, &sh, &mut ctx, None);
            let at = |i| list.iter().find(|b| b.0 == i).unwrap().1;
            let top = at(Island::Status);
            let dock = at(Island::Apps);
            assert_eq!((top.x, top.y, top.w), (MARGIN, MARGIN, w - 2. * MARGIN));
            assert_eq!(dock.bottom(), h - MARGIN);
            for anchor in [top, dock] {
                let r = popover(&st, ctx, anchor, (640., 760.));
                assert!(r.y > top.bottom() && r.bottom() < dock.y);
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::height(&st) - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::height(&st), bar::height(&st)));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        // On narrow screens the status section is itself compact. Size the boundary to the actual row.
        st.cfg.bar.order.pop();
        let compact = islands(&st, &sh, &mut screen(880., 864.).0, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let w = compact.last().unwrap().1.right() - compact[0].1.x + 2.0 * MARGIN + GAP + bar::height(&st);
        assert!(w < 920.);
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
