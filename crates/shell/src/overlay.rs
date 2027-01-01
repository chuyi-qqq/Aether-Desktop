// Modified by Aether Desktop contributors on 2027-01-01, based on Smooth 0.6.0.
//! One screen: its two windows, the islands and whatever is open above them.
use crate::clips::Flight;
use crate::layout;
use crate::state::*;
use crate::surface::{px, Cx, Place, Surface};
use crate::ui::{Ctx, Spot};
use crate::views;
use crate::win;
use smooth_compose::parts::{Frame, Lens};
use smooth_compose::play::{Away, Carrier, Held, Touch};
use smooth_compose::{Backdrop, Bitmap, Gfx, GlassStyle, Layer, Thumbs};
use smooth_core::config::{Edge, Island};
use smooth_core::{rect, Rect};
use smooth_motion::Motion;
use smooth_platform::taskbar::Strip;
use smooth_platform::util::Monitor;
use smooth_platform::wins::Landing;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;

/// Something open on a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub what: What,
    pub monitor: isize,
    /// What it belongs to: an island, a button, the point of a click.
    pub from: Rect,
}

/// A window taken from the bar by its picture, on its way to another place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cargo {
    pub win: isize,
    /// The pointer, on the desktop, and where on the picture it holds it, in units of the interface.
    pub at: (i32, i32),
    pub grip: (f32, f32),
    /// The part of the desktop where letting go puts it back.
    pub home: Rect,
    /// Where it goes when it is let go now, if anywhere.
    pub to: Option<Landing>,
}

/// Which island a panel grows out of, if it does.
pub fn grows_from(st: &State, w: &What) -> Option<Island> {
    if st.cfg.bar.floating_panels || st.cfg.bar.dual() {
        None
    } else if matches!(w, What::Clips | What::Focus | What::Todos) && st.cfg.bar.order.contains(&Island::Workspace) {
        Some(Island::Workspace)
    } else {
        panel_owner(w)
    }
}

/// The island that normally expands, even when the panel is set to float.
pub fn panel_owner(w: &What) -> Option<Island> {
    match w {
        What::Home | What::Player | What::Focus | What::Todos | What::Start | What::Code | What::Clips | What::Shot => Some(Island::Pill),
        What::Calendar | What::Quick(_) => Some(Island::Status),
        _ => None,
    }
}
pub fn in_the_middle(w: &What) -> bool {
    matches!(w, What::Settings(_) | What::Welcome(_) | What::Switcher)
}

/// How much of the bar a screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Here,
    /// Only the pill, because it has something to say.
    Pill,
    /// Nothing of it, but there is a panel in the middle of the screen.
    Panel,
    /// Nothing at all, and the window is gone too.
    Gone,
}

/// What decides about that.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// The bar is not wanted right now.
    pub away: bool,
    /// The pointer called it back.
    pub revealed: bool,
    /// Something belonging to the bar is open.
    pub used: bool,
    pub middle: bool,
    pub news: bool,
}
impl Side {
    pub fn of(s: Scene) -> Side {
        match s {
            _ if !s.away || s.revealed || s.used => Side::Here,
            _ if s.news => Side::Pill,
            _ if s.middle => Side::Panel,
            _ => Side::Gone,
        }
    }
    pub fn shows(self, i: Island) -> bool {
        match self {
            Side::Here => true,
            Side::Pill => i == Island::Pill,
            Side::Panel | Side::Gone => false,
        }
    }
}

#[derive(Default, Clone)]
pub struct Shown {
    pub panel: Option<Panel>,
    pub menu: Option<Panel>,
    pub tip: Option<Panel>,
    /// The colour preview outlives hover and the bar itself.
    pub picker: Option<Panel>,
    /// An island under the pointer while it is being dragged, and the pointer's place.
    pub held: Option<(Island, f32, isize)>,
    pub sheet_drag: Option<[f32; 2]>,
    pub cargo: Option<Cargo>,
}

/// The layers of a screen, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Menu,
    Sheet,
    Pop,
    Orbit,
    Bar(Island),
}

pub struct Overlay {
    pub m: Monitor,
    pub scale: f32,
    pub ctx: Ctx,
    pub show: isize,
    pub input: isize,
    pub input_bounds: (i32, i32, i32, i32),
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    /// The islands, and what opens above them.
    bars: ContainerVisual,
    panels: ContainerVisual,
    touch: Touch,
    style: GlassStyle,
    wall: Option<Layer>,
    lens: Lens,
    thumbs: Thumbs,
    thumbs_at: Option<Instant>,
    thumbs_for: Vec<(isize, Rect)>,
    strip: Option<Strip>,
    header_strip: Option<Strip>,
    strip_at: Option<Instant>,
    pub bar: Vec<(Island, Surface)>,
    /// What takes each of them over the edge and back.
    carriers: Vec<(Island, Carrier)>,
    orbit: Option<Surface>,
    pop: Option<Surface>,
    sheet: Option<Surface>,
    menu: Option<Surface>,
    tip: Option<Surface>,
    /// The picture under the pointer, and the outline and the shade of the place the window goes to.
    cargo: Option<Surface>,
    target: Option<[Frame; 2]>,
    leaving: Vec<(Surface, Option<Carrier>)>,
    /// Drag previews fading out after a drop, and when to remove them.
    fading_drags: Vec<(ContainerVisual, Instant)>,
    /// Only one screenshot can own the pill. Fading clipboard drags are independent.
    shot_flight: Option<ContainerVisual>,
    /// What is being dragged out of the stash.
    held: Option<Held>,
    region: Vec<(i32, i32, i32, i32, i32)>,
    pub side: Side,
    /// The pill is out without the others, so it takes the middle of the screen.
    alone: bool,
    /// What was out of sight goes to its new place unseen.
    unseen: bool,
    /// Something is full screen here, and the edge belongs to it.
    kept_off: bool,
    suspended: bool,
    hide_at: Option<Instant>,
}

impl Overlay {
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor) -> Result<Overlay> {
        let (show, input) = win::pair(m.x, m.y, m.w, m.h)?;
        Self::inside(gfx, st, m, show, input).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })
    }
    fn inside(gfx: &Rc<Gfx>, st: &State, m: &Monitor, show: isize, input: isize) -> Result<Overlay> {
        let scale = m.scale * st.cfg.general.size.factor();
        let c = &gfx.compositor;
        // Not the topmost layer: live pictures of windows go above it.
        let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(smooth_platform::util::hwnd(show), false)? };
        let root = c.CreateContainerVisual()?;
        target.SetRoot(&root)?;
        let (bars, panels) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let glow = st.pal.accent;
        let touch = Touch::new(gfx, (620.0 * scale, 150.0 * scale), glow.alpha(0.55))?;
        root.Children()?.InsertAtTop(&touch.visual)?;
        root.Children()?.InsertAtTop(&bars)?;
        root.Children()?.InsertAtTop(&panels)?;
        let o = Overlay {
            ctx: Ctx { tools: false, apps: 0, monitor: m.id, w: m.w as f32 / scale, h: m.h as f32 / scale },
            m: m.clone(),
            scale,
            show,
            input,
            input_bounds: (0, 0, 1, 1),
            gfx: gfx.clone(),
            _target: target,
            bars,
            panels,
            touch,
            style: GlassStyle::new(gfx, Backdrop::Solid, scale, Self::shadow(st))?,
            wall: None,
            lens: Lens::new(gfx)?,
            thumbs: Thumbs::new(show),
            thumbs_at: None,
            thumbs_for: vec![],
            strip: None,
            header_strip: None,
            strip_at: None,
            bar: vec![],
            carriers: vec![],
            orbit: None,
            pop: None,
            sheet: None,
            menu: None,
            tip: None,
            cargo: None,
            target: None,
            leaving: vec![],
            fading_drags: vec![],
            shot_flight: None,
            held: None,
            region: vec![],
            side: Side::Here,
            alone: false,
            unseen: false,
            kept_off: false,
            suspended: true,
            hide_at: None,
        };
        Ok(o)
    }
    fn shadow(st: &State) -> f32 {
        if st.pal.dark {
            0.25
        } else {
            0.16
        }
    }
    /// Pixels of the window as units of the interface.
    pub fn point(&self, x: i32, y: i32) -> (f32, f32) {
        (x as f32 / self.scale, y as f32 / self.scale)
    }
    /// Pixels of the desktop as units of the interface on this screen.
    pub fn desktop_point(&self, sx: i32, sy: i32) -> (f32, f32) {
        self.point(sx - self.m.x, sy - self.m.y)
    }

    /// Glass made of a blurred picture of the wallpaper; `None` for live blur or a plain colour.
    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        let backdrop = match wall {
            _ if solid => Backdrop::Solid,
            Some(b) => {
                let l = self.gfx.layer()?;
                l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                l.stretch()?;
                let brush = l.brush().cast()?;
                self.wall = Some(l);
                Backdrop::Wallpaper(brush)
            }
            None => Backdrop::Live,
        };
        self.style = GlassStyle::new(&self.gfx, backdrop, self.scale, Self::shadow(st))?;
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.orbit, &mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            s.redo(&cx, &self.style)?;
        }
        self.target = None;
        Ok(())
    }

    /// Keep maximised windows off the bar.
    pub fn reserve(&mut self, st: &State, on: bool) {
        if !on {
            self.strip = None;
            self.header_strip = None;
            self.strip_at = None;
            return;
        }
        let height = (layout::strip(st) * self.scale).round() as i32;
        self.strip.get_or_insert_with(|| Strip::new(self.show, win::STRIP)).set(&self.m, st.cfg.bar.edge == Edge::Top, height);
        if st.cfg.bar.dual() {
            let top = (layout::TOP_STRIP * self.scale).round() as i32;
            self.header_strip.get_or_insert_with(|| Strip::new(self.input, win::STRIP)).set(&self.m, true, top);
        } else {
            self.header_strip = None;
        }
        self.strip_at = Some(Instant::now());
    }
    /// Re-apply the reserved strip if Explorer dropped it from this screen's work area.
    pub fn check_strip(&mut self, st: &State) {
        if self.strip.is_none() || self.strip_at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        let height = (layout::strip(st) * self.scale).round() as i32;
        let top = st.cfg.bar.edge == Edge::Top;
        if smooth_platform::taskbar::work_area(self.m.id).is_some_and(|w| {
            smooth_platform::taskbar::strip_uncovered(w, &self.m, top, height)
                || (st.cfg.bar.dual() && smooth_platform::taskbar::strip_uncovered(w, &self.m, true, (layout::TOP_STRIP * self.scale).round() as i32))
        }) {
            self.reserve(st, true);
        }
    }
    /// The part of the monitor the bar needs, down to the edge: `left, top, right, bottom`.
    pub fn area(&self, st: &State) -> (i32, i32, i32, i32) {
        let (m, h) = (&self.m, ((layout::strip(st) + 4.0 - layout::MARGIN) * self.scale).round() as i32);
        match st.cfg.bar.edge {
            Edge::Bottom => (m.x, m.y + m.h - h, m.x + m.w, m.y + m.h),
            Edge::Top => (m.x, m.y, m.x + m.w, m.y + h),
        }
    }
    pub fn forget_strip(&mut self) {
        self.strip = None;
        self.header_strip = None;
        self.strip_at = None;
    }

    /// Bring everything on this screen in line with the state.
    pub fn refresh(&mut self, st: &State, motion: Motion, shown: &Shown, dirty: u32) -> Result<()> {
        let sh = self.gfx.shared.clone();
        let mine = |p: &Option<Panel>| p.clone().filter(|p| p.monitor == self.m.id);
        let (panel, menu, tip) = (mine(&shown.panel), mine(&shown.menu), mine(&shown.picker).or_else(|| mine(&shown.tip)));
        let grown = panel.as_ref().and_then(|p| Some((grows_from(st, &p.what)?, views::size(st, &sh, self.ctx, &p.what))));
        let mut places = layout::islands(st, &sh, &mut self.ctx, grown);
        // Adding a pin changes the width of the whole bar. Keep the switches under the pointer.
        if matches!(panel.as_ref().map(|p| &p.what), Some(What::Quick(Quick::Tray))) {
            let old = self.surface(Slot::Bar(Island::Status)).filter(|s| s.what == What::Quick(Quick::Tray));
            if let (Some(old), Some((_, new))) = (old, places.iter().find(|p| p.0 == Island::Status)) {
                let dx = old.rect.x - new.x;
                places.retain_mut(|(i, r)| {
                    r.x += dx;
                    *i == Island::Status || (r.x >= layout::MARGIN && r.right() <= self.ctx.w - layout::MARGIN)
                });
            }
        }
        if self.alone {
            if let Some(p) = places.iter_mut().find(|p| p.0 == Island::Pill) {
                p.1.x = ((self.ctx.w - p.1.w) / 2.0).round();
            }
        }
        if let Some((i, x, _)) = shown.held.filter(|v| v.2 == self.m.id) {
            if let Some(p) = places.iter_mut().find(|p| p.0 == i) {
                p.1.x = (x - p.1.w / 2.0).clamp(0.0, (self.ctx.w - p.1.w).max(0.0));
            }
        }
        let bottom = st.cfg.bar.edge == Edge::Bottom;
        let edge = if bottom { (0.5, 1.0) } else { (0.5, 0.0) };
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let first = self.bar.is_empty();
        let unseen = std::mem::take(&mut self.unseen);

        let mut old = std::mem::take(&mut self.bar);
        for (i, r) in &places {
            let what = panel.as_ref().map(|p| &p.what).filter(|_| grown.is_some_and(|(owner, _)| owner == *i)).cloned().unwrap_or(What::Island(*i));
            match old.iter().position(|b| b.0 == *i) {
                Some(k) => {
                    let (_, mut s) = old.remove(k);
                    let held = shown.held.is_some_and(|h| h.0 == *i && h.2 == self.m.id);
                    let opens = matches!(s.what, What::Island(_)) && !matches!(what, What::Island(_));
                    // Growing swings a little, going back does not.
                    let spring = match panel {
                        _ if held || unseen => None,
                        _ if shown.held.is_some() || dirty == views::topic::LAYOUT => motion.settle_drag(),
                        None if r.w <= s.rect.w && r.h <= s.rect.h => motion.retreat(),
                        _ => motion.panel(),
                    };
                    s.update(&cx, &what, *r, dirty, spring)?;
                    if opens || held {
                        // Panels lie above the other islands.
                        if let Some((_, c)) = self.carriers.iter().find(|c| c.0 == *i) {
                            self.bars.Children()?.Remove(&c.visual)?;
                            self.bars.Children()?.InsertAtTop(&c.visual)?;
                        }
                    }
                    self.bar.push((*i, s));
                }
                None => {
                    let s = Surface::new(&cx, &self.style, size, &what, *r, edge)?;
                    let c = Carrier::new(&self.gfx, &s.glass)?;
                    self.bars.Children()?.InsertAtTop(&c.visual)?;
                    if first || !self.side.shows(*i) {
                        c.stow()?;
                        s.glass.show()?;
                    } else {
                        s.glass.pop_in(px(*r, self.scale).center_point(), motion.popover())?;
                    }
                    self.carriers.push((*i, c));
                    self.bar.push((*i, s));
                }
            }
        }
        for (i, s) in old {
            s.glass.pop_out(motion.dismiss())?;
            let c = self.carriers.iter().position(|c| c.0 == i).map(|k| self.carriers.remove(k).1);
            self.leaving.push((s, c));
        }

        if first {
            self.carry(st, motion, None, |i| self.side.shows(i).then_some(true));
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };

        // What floats: at most one popover, one sheet, one menu, one tooltip.
        let floating = |p: &Option<Panel>, sheet: bool| p.clone().filter(|p| grown.is_none() && in_the_middle(&p.what) == sheet);
        let apps = places.iter().find(|i| i.0 == Island::Apps && st.cfg.bar.magnify).map(|i| i.1);
        let rect_of = |p: &Panel| {
            let s = views::size(st, &sh, cx.ctx, &p.what);
            match &p.what {
                What::Settings(_) => layout::sheet(cx.ctx, s, shown.sheet_drag.or(st.cfg.panel_at)),
                w if in_the_middle(w) => layout::middle(cx.ctx, s),
                What::Orbit(_) => {
                    let y = if st.cfg.bar.dual() {
                        layout::TOP_STRIP + 6.
                    } else if st.cfg.bar.edge == Edge::Top {
                        layout::strip(st) + 6.
                    } else {
                        8.
                    };
                    rect(((cx.ctx.w - s.0) / 2.).round(), y, s.0, s.1)
                }
                What::CodexDone => layout::notice(st, cx.ctx, p.from, s),
                What::Menu(_) => layout::at(st, cx.ctx, p.from.x, p.from.y, s),
                // Magnified apps reach above the bar.
                What::Tip(_) => layout::above(st, cx.ctx, p.from, s, if apps.is_some_and(|a| a.contains(p.from.cx(), p.from.cy())) { 19.0 } else { 9.0 }),
                w if panel_owner(w).is_some() => layout::popover(st, cx.ctx, p.from, s),
                _ => layout::above(st, cx.ctx, p.from, s, 10.0),
            }
        };
        let pop_edge = if st.cfg.bar.dual() && panel.as_ref().is_some_and(|p| p.from.cy() <= layout::TOP_STRIP) { (0.5, 0.0) } else { edge };
        let done = self.m.primary
            && !self.kept_off
            && matches!(self.side, Side::Here | Side::Pill)
            && panel.is_none()
            && menu.is_none()
            && tip.is_none()
            && shown.cargo.is_none()
            && st.completion.is_some_and(|end| end > Instant::now());
        let pop = floating(&panel, false).or_else(|| {
            let from = places.iter().find(|(i, _)| *i == Island::Apps)?.1;
            done.then_some(Panel { what: What::CodexDone, monitor: self.m.id, from })
        });
        let island = (self.m.primary
            && st.cfg.general.orbit
            && !self.kept_off
            && !st.background_game
            && panel.is_none()
            && menu.is_none()
            && shown.cargo.is_none()
            && shown.picker.is_none()
            && cx.ctx.w >= 328.)
            .then_some(Panel { what: What::Orbit(st.orbit_open), monitor: self.m.id, from: rect(cx.ctx.w / 2., 0., 0., 0.) });
        if self.side == Side::Gone && !self.suspended {
            if island.is_some() && self.orbit.is_none() {
                self.hide_at = None;
                win::visible(self.show, true);
                win::raise(self.show);
                win::raise(self.input);
            }
            if island.is_none() && self.orbit.is_some() {
                self.hide_at = Some(Instant::now() + motion.dismiss());
            }
        }
        let slots = [
            (&mut self.orbit, island, (0.5, 0.)),
            (&mut self.pop, pop, pop_edge),
            (&mut self.sheet, floating(&panel, true), (0.5, 0.5)),
            (&mut self.menu, menu, (0.0, 0.0)),
            (&mut self.tip, tip, edge),
        ];
        for (slot, want, anchor) in slots {
            match (slot.as_mut(), want) {
                (Some(s), Some(p)) => {
                    let r = rect_of(&p);
                    let jump = (matches!(p.what, What::Menu(_) | What::Quick(Quick::Main)) && s.what != p.what) || (matches!(p.what, What::Settings(_)) && shown.sheet_drag.is_some());
                    // From one app to the next the pointer is waiting for the pictures.
                    let quick = s.what == p.what || matches!((&s.what, &p.what), (What::Windows(_), What::Windows(_)));
                    let ease = match p.what {
                        What::Orbit(false) if s.what != p.what => motion.retreat(),
                        What::Orbit(true) if s.what != p.what => motion.panel(),
                        _ if jump => None,
                        _ => motion.follow().filter(|_| quick).or(motion.panel()),
                    };
                    s.update(&cx, &p.what, r, dirty, ease)?;
                }
                (None, Some(p)) => {
                    let r = rect_of(&p);
                    let reuse = self.leaving.iter().position(|(s, c)| {
                        c.is_none()
                            && s.what == p.what
                            && s.glass.leaving()
                            && s.glass.anchor() == anchor
                            && matches!(p.what, What::Start | What::Settings(_) | What::Home | What::Calendar | What::Player | What::Focus | What::Todos | What::Clips | What::Quick(_))
                    });
                    let s = if let Some(i) = reuse {
                        let (mut s, _) = self.leaving.remove(i);
                        self.panels.Children()?.Remove(&s.glass.root)?;
                        s.update(&cx, &p.what, r, views::topic::ALL, motion.panel().filter(|_| !matches!(p.what, What::Quick(_))))?;
                        s.page.reopen(&cx, &p.what)?;
                        s
                    } else {
                        Surface::new(&cx, &self.style, size, &p.what, r, anchor)?
                    };
                    self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                    let at = match &p.what {
                        What::Menu(_) => (p.from.x, p.from.y),
                        _ if anchor == (0.5, 0.5) => (r.cx(), r.cy()),
                        _ => (p.from.cx(), if anchor.1 == 1.0 { r.bottom() } else { r.y }),
                    };
                    // Keep quick controls at their final pixel positions from the first frame.
                    let time = match p.what {
                        What::Quick(_) => Duration::ZERO,
                        What::Switcher => motion.popover().mul_f32(0.6),
                        _ => motion.popover(),
                    };
                    s.glass.pop_in((at.0 * self.scale, at.1 * self.scale), time)?;
                    *slot = Some(s);
                }
                (Some(_), None) => {
                    let s = slot.take().unwrap();
                    s.glass.pop_out(motion.dismiss())?;
                    self.leaving.push((s, None));
                }
                (None, None) => {}
            }
        }
        self.haul(st, motion, shown.cargo.as_ref(), dirty)?;
        if self.cargo.is_none() {
            self.pictures(motion);
        }
        self.mask(st);
        self.vanish(false);
        Ok(())
    }

    /// The picture of a carried window, if any of it is on this screen.
    fn card(&self, c: &Cargo) -> Option<Rect> {
        let (x, y) = self.point(c.at.0 - self.m.x, c.at.1 - self.m.y);
        let (w, h) = views::widgets::PREVIEW;
        let r = rect(x - c.grip.0, y - c.grip.1, w, h);
        (r.right() > 0.0 && r.x < self.ctx.w && r.bottom() > 0.0 && r.y < self.ctx.h).then_some(r)
    }
    pub fn concerns(&self, c: &Cargo) -> bool {
        c.to.is_some_and(|l| l.monitor == self.m.id) || self.card(c).is_some()
    }
    /// The pointer moves with a window, or without one again. Screens next to each other each show
    /// their part of the picture.
    pub fn haul(&mut self, st: &State, motion: Motion, cargo: Option<&Cargo>, dirty: u32) -> Result<()> {
        if cargo.is_none() && self.cargo.is_none() && self.target.is_none() {
            return Ok(());
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let card = cargo.and_then(|c| Some((What::Carried(c.win), self.card(c)?)));
        match (self.cargo.as_mut(), &card) {
            (Some(s), Some((what, r))) => s.update(&cx, what, *r, dirty, None)?,
            (None, Some((what, r))) => {
                // At once: it takes the place of what the pointer was on.
                let s = Surface::new(&cx, &self.style, size, what, *r, (0.0, 0.0))?;
                self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                s.glass.show()?;
                self.cargo = Some(s);
            }
            (Some(_), None) => {
                let s = self.cargo.take().unwrap();
                s.glass.pop_out(motion.dismiss())?;
                self.leaving.push((s, None));
                self.thumbs.clear();
                self.thumbs_for.clear();
            }
            (None, None) => {}
        }
        if self.cargo.is_some() {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }

        let k = self.scale;
        let to = cargo.and_then(|c| c.to).filter(|l| l.monitor == self.m.id).map(|l| l.seen.offset(-self.m.x as f32, -self.m.y as f32).inset(3.0 * k, 3.0 * k));
        match (to, &self.target) {
            (Some(to), t) => {
                if t.is_none() {
                    let accent = st.pal.accent;
                    let f = [Frame::new(&self.gfx, size, (2.0 * k).round(), accent)?, Frame::new(&self.gfx, size, 0.0, accent.alpha(0.12))?];
                    for f in &f {
                        self.panels.Children()?.InsertAtBottom(&f.visual)?;
                    }
                    self.target = Some(f);
                }
                for f in self.target.iter().flatten() {
                    // It opens out of the picture.
                    if let (None, Some((_, r))) = (f.at(), &card) {
                        f.go(px(*r, k), 15.0 * k, None, motion.popover())?;
                    }
                    f.go(to, 11.0 * k, motion.follow(), motion.popover())?;
                }
            }
            (None, Some(t)) => {
                for f in t {
                    f.hide(motion.popover())?;
                }
            }
            (None, None) => {}
        }
        Ok(())
    }
    /// The open popover and what is between it and the edge, on the desktop.
    pub fn nest(&self, st: &State) -> Option<Rect> {
        let r = self.pop.as_ref()?.rect;
        let r = if st.cfg.bar.edge == Edge::Bottom && !(st.cfg.bar.dual() && r.y <= layout::TOP_STRIP + 6.0) { rect(r.x, r.y, r.w, self.ctx.h - r.y) } else { rect(r.x, 0.0, r.w, r.bottom()) };
        Some(px(r, self.scale).offset(self.m.x as f32, self.m.y as f32))
    }
    /// Drop the thumbnail composition device after a display or graphics reset and refresh any open preview.
    pub fn recover_thumbs(&mut self) {
        self.thumbs.recover();
        self.thumbs_for.clear();
        let list = self.wanted_pictures();
        if list.is_empty() {
            self.thumbs_at = None;
        } else {
            self.thumbs_for = list;
            self.thumbs_at = Some(Instant::now());
        }
    }
    /// Rebuild thumbnails only when their composition device has been lost.
    pub fn check_thumbs(&mut self) {
        if !self.thumbs.healthy() {
            self.recover_thumbs();
        }
    }
    /// Live pictures of windows belong to the compositor, not to our glass, so they are placed by hand. They
    /// cannot travel with it: they go when it sets out, and come when it is there.
    fn pictures(&mut self, motion: Motion) {
        let list = self.wanted_pictures();
        let now = Instant::now();
        let there = self.pop.as_ref().map_or(Duration::ZERO, |s| s.glass.left(now));
        let delay = if self.sheet.is_some() { motion.content_out() / 2 } else { motion.popover().max(there) };
        match plan_thumbs(&list, self.thumbs.shows(&list), self.thumbs_at, &self.thumbs_for, now, delay) {
            ThumbPlan::Clear => {
                self.thumbs.clear();
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Shown => {
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Keep => {}
            ThumbPlan::Wait(at) => {
                if !self.thumbs.any(&list) {
                    // The windows of another app, whose panel this was a moment ago.
                    self.thumbs.clear();
                }
                self.thumbs_for = list;
                self.thumbs_at = Some(at);
            }
        }
    }
    fn wanted_pictures(&self) -> Vec<(isize, Rect)> {
        let k = self.scale;
        [&self.sheet, &self.pop, &self.cargo].into_iter().flatten().flat_map(|s| s.page.out.thumbs.iter().map(move |(h, r)| (*h, px(r.offset(s.rect.x, s.rect.y), k)))).collect()
    }

    /// Take clicks exactly where there is glass.
    fn mask(&mut self, st: &State) {
        let k = self.scale;
        let mut v: Vec<_> = vec![];
        if self.side != Side::Here && !self.kept_off {
            // A thread at the edge brings the bar back.
            let strip = (2.0 * k).round().max(2.0) as i32;
            let y = if st.cfg.bar.edge == Edge::Bottom { self.m.h - strip } else { 0 };
            v.push((0, y, self.m.w, y + strip, 0));
        }
        let resting: Vec<Rect> = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| self.to_the_edge(st, b.0, b.1.rect)).collect();
        for r in resting {
            let r = px(r, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        for s in self.bar.iter().filter(|b| self.side.shows(b.0)).map(|b| &b.1).chain([&self.orbit, &self.pop, &self.sheet, &self.menu].into_iter().flatten()) {
            let r = px(s.rect, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, (views::radius(&s.what, s.rect.h) * k) as i32));
        }
        if v != self.region {
            let bounds = smooth_core::layout::input_bounds(&v, self.m.w, self.m.h);
            if bounds != self.input_bounds {
                win::place(self.input, self.m.x + bounds.0, self.m.y + bounds.1, bounds.2, bounds.3);
                self.input_bounds = bounds;
            }
            win::region(self.input, (bounds.0, bounds.1), &v);
            self.region = v;
        }
    }

    /// The part between the middle of an island and the edge of the screen. It belongs to the island
    /// too: the edge is easy to hit, and the pointer is there when it has called the bar. The button for the
    /// desktop has all of its corner.
    fn to_the_edge(&self, st: &State, i: Island, r: Rect) -> Rect {
        if st.cfg.bar.dual() && i == Island::Status {
            return r;
        }
        let corner = i == Island::ShowDesktop && r.right() > self.ctx.w - layout::MARGIN - 1.0;
        let r = if corner { rect(r.x, r.y, self.ctx.w - r.x, r.h) } else { r };
        match st.cfg.bar.edge {
            Edge::Bottom => rect(r.x, r.cy(), r.w, self.ctx.h - r.cy()),
            Edge::Top => rect(r.x, 0.0, r.w, r.cy()),
        }
    }

    /// The places whose list changed under its chrome since anyone asked.
    pub fn swapped(&mut self) -> Vec<Slot> {
        let mut out = vec![];
        for (i, s) in &mut self.bar {
            if std::mem::take(&mut s.swapped) {
                out.push(Slot::Bar(*i));
            }
        }
        for (slot, s) in [(Slot::Orbit, &mut self.orbit), (Slot::Pop, &mut self.pop), (Slot::Sheet, &mut self.sheet), (Slot::Menu, &mut self.menu)] {
            if let Some(s) = s {
                if std::mem::take(&mut s.swapped) {
                    out.push(slot);
                }
            }
        }
        for s in [&mut self.tip, &mut self.cargo].into_iter().flatten() {
            s.swapped = false;
        }
        out
    }
    pub fn surface(&self, s: Slot) -> Option<&Surface> {
        match s {
            Slot::Menu => self.menu.as_ref(),
            Slot::Sheet => self.sheet.as_ref(),
            Slot::Orbit => self.orbit.as_ref(),
            Slot::Pop => self.pop.as_ref(),
            Slot::Bar(i) => self.bar.iter().find(|b| b.0 == i).map(|b| &b.1),
        }
    }
    /// Do something to a surface that may paint.
    pub fn with<R>(&mut self, st: &State, motion: Motion, s: Slot, f: impl FnOnce(&Cx, &mut Surface) -> R) -> Option<R> {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let surface = match s {
            Slot::Menu => self.menu.as_mut(),
            Slot::Sheet => self.sheet.as_mut(),
            Slot::Orbit => self.orbit.as_mut(),
            Slot::Pop => self.pop.as_mut(),
            Slot::Bar(i) => self.bar.iter_mut().find(|b| b.0 == i).map(|b| &mut b.1),
        }?;
        Some(f(&cx, surface))
    }
    /// What is at a point, from the top layer down.
    pub fn hit(&self, st: &State, x: f32, y: f32) -> Option<(Slot, Option<Place>)> {
        if self.suspended {
            return None;
        }
        // Pointer motion is the hot path. Traverse front to back without building temporary lists.
        let panels = [(Slot::Menu, &self.menu), (Slot::Sheet, &self.sheet), (Slot::Pop, &self.pop), (Slot::Orbit, &self.orbit)].into_iter().filter_map(|(slot, s)| Some((slot, s.as_ref()?)));
        let layer = |open: bool| self.bar.iter().filter(move |(i, s)| self.side.shows(*i) && matches!(s.what, What::Island(_)) != open).map(|(i, s)| (Slot::Bar(*i), s));
        panels.chain(layer(true)).chain(layer(false)).find_map(|(s, f)| {
            let below = || {
                let What::Island(i) = f.what else { return None };
                self.to_the_edge(st, i, f.rect).contains(x, y).then(|| ((x - f.rect.x).min(f.rect.w - 1.0), f.rect.h / 2.0))
            };
            let (lx, ly) = f.local(x, y).or_else(below)?;
            Some((s, f.page.hit(lx, ly)))
        })
    }
    pub fn spot(&self, s: Slot, p: Place) -> Option<(&Spot, Rect)> {
        let f = self.surface(s)?;
        Some((f.page.spot(p)?, f.page.place(p)?.offset(f.rect.x, f.rect.y)))
    }
    pub fn island(&self, i: Island) -> Option<Rect> {
        self.bar.iter().find(|b| b.0 == i).map(|b| b.1.rect)
    }

    /// The pointer is over the apps, at `x` in units of the interface, or no longer there.
    pub fn magnify(&self, x: Option<f32>, motion: Motion) {
        let _ = match x {
            Some(x) => {
                let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
                self.lens.follow((x - left) * self.scale)
            }
            None => Ok(()),
        }
        .and_then(|_| self.lens.strength(x.is_some() as u8 as f32, motion.content_in()));
    }
    pub fn lens_to(&self, x: f32) {
        let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
        let _ = self.lens.follow((x - left) * self.scale);
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        if let Some(s) = &self.orbit {
            s.page.levels(v, time);
        }
        for (_, s) in &self.bar {
            s.page.levels(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.orbit.as_ref().is_some_and(|s| s.page.has_wave()) || self.bar.iter().any(|b| self.side.shows(b.0) && b.1.page.has_wave())
    }

    /// Send islands over the edge (`false`) or bring them back (`true`), in a wave that starts at
    /// `from`, a place along the bar, or ends there. Returns how long the last one is on its way.
    fn carry(&self, st: &State, motion: Motion, from: Option<f32>, which: impl Fn(Island) -> Option<bool>) -> Duration {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let x = from.unwrap_or(self.ctx.w / 2.0);
        let dy = if st.cfg.bar.edge == Edge::Bottom { 76.0 } else { -76.0 } * self.scale;
        // The pill alone comes out from below itself.
        let far = |r: Rect| if self.alone { 0.0 } else { (r.x - x).max(x - r.right()).max(0.0) };
        let list: Vec<_> = self.bar.iter().filter_map(|(i, s)| Some((*i, s, &self.carriers.iter().find(|c| c.0 == *i)?.1, which(*i)?))).collect();
        let (first, last) = list.iter().map(|l| far(l.1.rect)).fold((f32::MAX, 0.0f32), |a, f| (a.0.min(f), a.1.max(f)));
        let mut longest = Duration::ZERO;
        for (i, s, c, on) in list {
            let dy = if st.cfg.bar.dual() && i == Island::Status { -dy } else { dy };
            let f = far(s.rect);
            // Gathered under the pointer, from where they spread out.
            let pull = if self.alone { 0.0 } else { ((x - s.rect.cx()) * 0.24).clamp(-150.0, 150.0) * self.scale };
            let _ = if on {
                let after = motion.wave(f - first);
                if i == Island::Apps {
                    let _ = s.page.emerge(&cx, x - s.rect.x, after);
                }
                // What grows from less swings further, so the place of the pointer stands out.
                let near = (1.0 - f / 600.0).max(0.0);
                c.enter(Away { x: pull, y: dy, scale: 0.66 - 0.36 * near }, motion.emerge(near), after, motion.content_out())
            } else {
                // The furthest go first, the last one is where the pointer was.
                let after = motion.wave((last - f) * 0.4);
                longest = longest.max(after);
                c.leave(Away { x: pull * 0.6, y: dy, scale: 0.72 }, motion.sink(), after, motion.popover())
            };
        }
        longest + motion.popover()
    }

    /// Step aside, or come back. `from`: where along the bar the pointer is, if it is on this screen.
    pub fn step_aside(&mut self, st: &State, motion: Motion, side: Side, from: Option<f32>) {
        let was = std::mem::replace(&mut self.side, side);
        if was == side {
            return;
        }
        if side.shows(Island::Pill) {
            let alone = side == Side::Pill;
            self.unseen |= !was.shows(Island::Pill) && self.alone != alone;
            self.alone = alone;
        }
        let time = self.carry(st, motion, from, |i| Some(side.shows(i)).filter(|on| *on != was.shows(i)));
        if side == Side::Gone {
            // Gone from the screen altogether, so the system can hand it to the video or the game.
            self.hide_at = Some(Instant::now() + time + Duration::from_millis(60));
            if !self.kept_off {
                win::raise(self.input);
            }
        } else if was == Side::Gone {
            self.wake();
        }
        self.mask(st);
    }
    fn wake(&mut self) {
        if self.suspended {
            return;
        }
        self.hide_at = None;
        win::visible(self.show, true);
        win::raise(self.show);
        win::raise(self.input);
    }
    /// Leave the edge to what is full screen: neither the pointer nor clicks end up with us there.
    pub fn keep_off(&mut self, st: &State, on: bool) -> bool {
        let changed = std::mem::replace(&mut self.kept_off, on) != on;
        if changed {
            self.mask(st);
        }
        changed
    }
    /// The pointer touches the edge where the bar is hidden: answer at once.
    pub fn touched(&mut self, st: &State, motion: Motion, x: f32) {
        let time = motion.bloom();
        if time.is_zero() || self.side == Side::Here {
            return;
        }
        if self.side == Side::Gone {
            self.wake();
            self.hide_at = Some(Instant::now() + time);
        }
        let _ = self.touch.at(x * self.scale, if st.cfg.bar.edge == Edge::Bottom { self.m.h as f32 } else { 0.0 }, time);
    }
    /// Would something of this size show here, with the pointer there on the desktop?
    pub fn touches(&self, (w, h): (f32, f32), at: (i32, i32)) -> bool {
        // As it leans, it takes a little more.
        let (x, y, r) = (at.0 - self.m.x, at.1 - self.m.y, (w.max(h) * self.scale) as i32 + 40);
        x > -r && x < self.m.w + r && y > -r && y < self.m.h + r
    }
    /// Something of the stash hangs on the pointer. Screens next to each other show their part of it.
    pub fn hold(&mut self, motion: Motion, b: &Bitmap, size: (f32, f32), at: (i32, i32), lean: f32) -> Result<()> {
        let k = self.scale;
        if self.held.is_none() {
            if !self.touches(size, at) {
                return Ok(());
            }
            let (w, h) = ((size.0 * k).round(), (size.1 * k).round());
            // By its lower part, so that the place it goes to can be seen.
            let v = Held::new(&self.gfx, b, (w, h), (w / 2.0, h * 0.86), k, motion.follow())?;
            self.panels.Children()?.InsertAtTop(&v.root)?;
            self.held = Some(v);
            // Over windows that stay on top as well.
            self.raise();
        }
        let v = self.held.as_ref().unwrap();
        v.at((at.0 - self.m.x) as f32, (at.1 - self.m.y) as f32)?;
        v.lean(lean, motion.swing())
    }
    /// The button is up. What was held goes into the program below, or is gone at once.
    pub fn let_go(&mut self, motion: Motion, gently: bool) {
        let Some(v) = self.held.take() else { return };
        let time = if gently { motion.popover() } else { Duration::ZERO };
        if !time.is_zero() {
            let _ = v.leave(motion.retreat(), time);
        }
        self.fading_drags.push((v.root, Instant::now() + time));
    }
    pub fn end_flight(&mut self) -> bool {
        let Some(v) = self.shot_flight.take() else { return false };
        let _ = self.panels.Children().and_then(|c| c.Remove(&v));
        true
    }
    /// The picture of a screenshot flies from the pointer into the pill. Says when it is there; `None`
    /// if it cannot go.
    pub fn fly(&mut self, st: &State, motion: Motion, f: &Flight) -> Option<Duration> {
        if st.pill() != Pill::Shot {
            return None;
        }
        let (b, at) = (&f.picture, f.at);
        let time = motion.flight();
        let k = self.scale;
        let pill = self.surface(Slot::Bar(Island::Pill)).filter(|s| !time.is_zero() && self.side.shows(Island::Pill) && matches!(s.what, What::Island(_)))?.rect;
        let to = px(views::bar::shot_place(st)?.offset(pill.x, pill.y), k);
        // As large as the pointer can hold, and all of it on the screen.
        let w = (f.width * k).min(self.m.w as f32 / 3.0);
        let h = w * to.h / to.w;
        let on = |at: i32, size: f32, all: i32| (at as f32 - size / 2.0).clamp(12.0 * k, (all as f32 - size - 12.0 * k).max(12.0 * k));
        let from = rect(on(at.0 - self.m.x, w, self.m.w), on(at.1 - self.m.y, h, self.m.h), w, h);
        let v = smooth_compose::play::fly(&self.gfx, b, k, from, to, views::bar::SHOT_ROUND * k, f.fresh, time).ok()?;
        self.panels.Children().and_then(|c| c.InsertAtTop(&v)).ok()?;
        self.shot_flight = Some(v);
        Some(time)
    }
    /// Something has landed in an island: it gives way for a moment.
    pub fn land(&self, i: Island, motion: Motion) {
        if let Some(s) = self.surface(Slot::Bar(i)).filter(|_| !motion.reduced && self.side.shows(i)) {
            let _ = s.glass.press(true, None).and_then(|_| s.glass.press(false, motion.bounce()));
        }
    }
    /// For games: not even the thread at the edge stays.
    #[cfg(test)]
    pub fn is_suspended(&self) -> bool {
        self.suspended
    }
    pub fn vanish(&mut self, gone: bool) {
        if self.suspended == gone {
            return;
        }
        self.suspended = gone;
        if gone {
            self.hide_at = None;
            win::visible(self.input, false);
            win::visible(self.show, false);
            self.thumbs.clear();
            self.thumbs_at = None;
            self.thumbs_for.clear();
            self.magnify(None, Motion { reduced: true, ..Default::default() });
            for layer in [&mut self.orbit, &mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo] {
                if let Some(s) = layer.take() {
                    let _ = self.panels.Children().and_then(|v| v.Remove(&s.glass.root));
                }
            }
        } else {
            win::visible(self.show, self.side != Side::Gone || self.orbit.is_some());
            win::visible(self.input, true);
        }
    }

    /// Finish what was scheduled. Returns when to look again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        let mut soon = |t: Option<Instant>| {
            if let Some(t) = t {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.orbit, &mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            soon(s.tick(now));
        }
        self.leaving.retain_mut(|(s, c)| {
            let t = s.tick(now);
            soon(t);
            // A surface on its way out lives until its glass is hidden.
            let keep = s.glass.leaving();
            if !keep {
                let _ = match c {
                    Some(c) => self.bars.Children().and_then(|k| k.Remove(&c.visual)),
                    None => self.panels.Children().and_then(|k| k.Remove(&s.glass.root)),
                };
            }
            keep
        });
        if self.thumbs_at.is_some_and(|t| now >= t) {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }
        soon(self.thumbs_at);
        let panels = &self.panels;
        self.fading_drags.retain(|(v, t)| {
            if now >= *t {
                let _ = panels.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        soon(self.fading_drags.iter().map(|f| f.1).min());
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            if self.orbit.is_none() {
                win::visible(self.show, false);
            }
        }
        soon(self.hide_at);
        next
    }
    pub fn raise(&self) {
        if self.suspended {
            return;
        }
        if self.side != Side::Gone || self.orbit.is_some() {
            win::raise(self.show);
            win::raise(self.input);
        } else if !self.kept_off {
            win::raise(self.input);
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.thumbs.clear();
        self.strip = None;
        self.header_strip = None;
        crate::uia::forget(self.input);
        crate::drop::refuse(self.input);
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

#[derive(Debug, PartialEq)]
enum ThumbPlan {
    Clear,
    Shown,
    Keep,
    Wait(Instant),
}

/// Decide whether live window previews need a new reveal timer. Repeated refreshes while a popover
/// is still opening must keep the first deadline instead of pushing it forward indefinitely.
fn plan_thumbs(list: &[(isize, Rect)], shown: bool, pending_at: Option<Instant>, pending_for: &[(isize, Rect)], now: Instant, delay: Duration) -> ThumbPlan {
    if list.is_empty() {
        return ThumbPlan::Clear;
    }
    if shown {
        return ThumbPlan::Shown;
    }
    if pending_at.is_some() && pending_for == list {
        return ThumbPlan::Keep;
    }
    ThumbPlan::Wait(now + delay)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "hidden window lyric draw comparison; does not start audio or take over the desktop"]
    fn lyric_draw_cost() -> Result<()> {
        use windows::Win32::System::{
            ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
            Threading::{GetCurrentProcess, GetProcessTimes},
            WinRT::*,
        };
        fn usage() -> Result<(u64, usize, usize)> {
            unsafe {
                let (mut start, mut end, mut kernel, mut user) = Default::default();
                let h = GetCurrentProcess();
                GetProcessTimes(h, &mut start, &mut end, &mut kernel, &mut user)?;
                let mut mem = PROCESS_MEMORY_COUNTERS_EX::default();
                GetProcessMemoryInfo(h, std::ptr::from_mut(&mut mem).cast(), size_of_val(&mem) as u32)?;
                let ticks = |t: windows::Win32::Foundation::FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
                Ok((ticks(user) + ticks(kernel), mem.WorkingSetSize, mem.PrivateUsage))
            }
        }
        assert!(std::env::var_os("AETHER_TEST").is_some());
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? }
        let _q =
            unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
        unsafe { windows::Win32::System::Ole::OleInitialize(None)? }
        win::register()?;
        let gfx = Gfx::new()?;
        let mut st = crate::render::demo(true, None, None);
        st.code = None;
        st.cfg.home.media = true;
        st.cfg.home.lyrics = true;
        st.cfg.home.lyrics_two_lines = true;
        st.look.animations = true;
        st.lyrics.accept(0, crate::lyrics::parse("[00:00]<00:00>甲<00:00.60>乙<00:01.20>丙<00:01.80>丁\n[00:02.40]<00:02.40>Native <00:03.0>Dock <00:03.60>Test\n[00:04.20]下一行"));
        let m = smooth_platform::util::monitors().into_iter().find(|m| m.primary).unwrap();
        st.main = m.id;
        st.monitor = m.id;
        let motion = Motion::default();
        let mut screen = Overlay::new(&gfx, &st, &m)?;
        screen.restyle(&st, motion, false, None)?;
        let shown = Shown::default();
        screen.refresh(&st, motion, &shown, views::topic::ALL)?;
        assert!(st.pill() == Pill::Media && screen.island(Island::Pill).is_some());
        for full in [true, false, false, true] {
            let mut times = Vec::new();
            let begin = Instant::now();
            let cpu = usage()?.0;
            let mut next = 0u64;
            for i in 0..120 {
                unsafe {
                    use windows::Win32::UI::WindowsAndMessaging::*;
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&msg);
                    }
                }
                let ms = i * 34;
                if full || ms >= next {
                    let t = st.track.as_mut().unwrap();
                    t.at = Instant::now();
                    t.position = ms as f64 / 1000.;
                    next = ms + st.lyrics.delay(t, true).unwrap_or(5000);
                    let now = Instant::now();
                    if full {
                        screen.refresh(&st, motion, &shown, views::topic::PILL)?
                    } else {
                        screen.with(&st, motion, Slot::Bar(Island::Pill), |cx, s| s.redraw(cx)).unwrap()?
                    }
                    times.push(now.elapsed());
                    assert!(screen.surface(Slot::Bar(Island::Pill)).unwrap().page.out.sweep.is_some());
                }
                std::thread::sleep((begin + Duration::from_millis(ms + 34)).saturating_duration_since(Instant::now()));
            }
            times.sort();
            let n = times.len();
            if !full {
                assert_eq!(n, 7)
            }
            let (end, ws, private) = usage()?;
            eprintln!(
                "every_frame={full} draws={n} median={:?} p95={:?} max={:?} cpu_one_core={:.2}% ws_mib={:.2} private_mib={:.2}",
                times[n / 2],
                times[(n * 95).div_ceil(100) - 1],
                times[n - 1],
                (end - cpu) as f64 * 1e-5 / begin.elapsed().as_secs_f64(),
                ws as f64 / 1048576.,
                private as f64 / 1048576.
            );
        }
        Ok(())
    }
    #[test]
    #[ignore = "requires an interactive Windows graphics session, uses hidden windows only"]
    fn aether_hidden_window_cycle() -> Result<()> {
        use smooth_core::config::Desktop;
        use windows::Win32::System::WinRT::*;
        unsafe {
            RoInitialize(RO_INIT_SINGLETHREADED)?;
        }
        let _q =
            unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
        unsafe {
            windows::Win32::System::Ole::OleInitialize(None)?;
        }
        win::register()?;
        let gfx = Gfx::new()?;
        let motion = Motion { reduced: true, ..Default::default() };
        let mut st = State::new(Default::default(), smooth_platform::util::system_look());
        let m = smooth_platform::util::monitors().into_iter().find(|m| m.primary).unwrap();
        st.main = m.id;
        st.monitor = m.id;
        let mut tray = smooth_platform::tray::Icon::default();
        st.apps = ('A'..='Z').map(|c| smooth_platform::apps::App { name: c.to_string(), id: format!("sample-{c}"), ..Default::default() }).collect();
        views::start::regroup(&mut st);
        st.cfg.search.alphabetic = true;
        tray.pin_key = "app:example".into();
        tray.tip = "Example".into();
        tray.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.cfg.bar.toggle_tray_pin(&tray.pin_key);
        st.tray.push(tray);
        {
            let mut player = crate::render::demo(true, None, None);
            player.main = m.id;
            player.monitor = m.id;
            player.cfg.general.orbit = true;
            player.cfg.home.media = true;
            player.look.animations = true;
            player.code = None;
            player.timer = None;
            let mut screen = Overlay::new(&gfx, &player, &m)?;
            screen.restyle(&player, motion, false, None)?;
            let shown = Shown::default();
            screen.refresh(&player, motion, &shown, views::topic::ALL)?;
            let compact = screen.surface(Slot::Orbit).unwrap();
            assert!(compact.page.has_wave());
            let width = compact.rect.w;
            player.orbit_open = true;
            screen.refresh(&player, Motion::default(), &shown, views::topic::VIEW)?;
            let deck = screen.surface(Slot::Orbit).unwrap();
            assert!(deck.rect.w > width);
            assert!(deck.page.out.spots.iter().any(|s| matches!(s.act, Act::Slide(Slide::Seek))));
            assert!(deck.page.out.spots.iter().any(|s| matches!(s.act, Act::Media(smooth_platform::media::Cmd::Toggle))));
            player.orbit_tools = true;
            screen.refresh(&player, Motion::default(), &shown, views::topic::VIEW)?;
            let tools = screen.surface(Slot::Orbit).unwrap();
            assert!(!tools.page.has_wave());
            assert!(tools.page.out.spots.iter().any(|s| matches!(s.act, Act::Open(What::Todos))));
            player.orbit_tools = false;
            player.orbit_open = false;
            player.track.as_mut().unwrap().playing = false;
            screen.refresh(&player, Motion::default(), &shown, views::topic::ALL)?;
            let paused = screen.surface(Slot::Orbit).unwrap();
            assert_eq!(paused.rect.w, width);
            assert!(!paused.page.has_wave());
        }
        for mode in [Desktop::Minimal, Desktop::Dawn, Desktop::Focus, Desktop::Minimal] {
            st.cfg.preset(mode);
            st.cfg.search.all_apps = true;
            st.cfg.bar.magnify = true;
            let mut screen = Overlay::new(&gfx, &st, &m)?;
            screen.restyle(&st, motion, false, None)?;
            let mut shown = Shown::default();
            screen.refresh(&st, motion, &shown, views::topic::ALL)?;
            assert!(screen.surface(Slot::Orbit).is_none());
            st.cfg.general.orbit = true;
            screen.refresh(&st, motion, &shown, views::topic::VIEW)?;
            let compact = screen.surface(Slot::Orbit).unwrap().rect;
            assert!((compact.cx() - screen.ctx.w / 2.).abs() <= 1.);
            let (slot, Some(place)) = screen.hit(&st, compact.cx(), compact.cy()).unwrap() else { panic!("missing island") };
            assert_eq!(slot, Slot::Orbit);
            assert!(matches!(screen.spot(slot, place).unwrap().0.act, Act::Orbit(true)));
            assert!(screen.hit(&st, compact.x - 10., compact.cy()).is_none());
            if st.cfg.bar.dual() {
                assert!(compact.y >= layout::TOP_STRIP);
            }
            st.orbit_open = true;
            screen.refresh(&st, Motion::default(), &shown, views::topic::VIEW)?;
            let deck = screen.surface(Slot::Orbit).unwrap();
            assert_eq!(deck.rect.y, compact.y);
            assert!(deck.rect.h > compact.h && deck.page.out.spots.iter().any(|s| matches!(s.act, Act::Open(What::Todos))));
            screen.keep_off(&st, true);
            screen.refresh(&st, motion, &shown, views::topic::VIEW)?;
            assert!(screen.surface(Slot::Orbit).is_none());
            screen.keep_off(&st, false);
            st.orbit_open = false;
            st.cfg.general.orbit = false;
            screen.refresh(&st, motion, &shown, views::topic::ALL)?;
            let dock = screen.island(Island::Apps).unwrap();
            let status = screen.island(Island::Status).unwrap();
            let middle = (screen.ctx.w * 0.5, screen.ctx.h * 0.5);
            assert!(screen.hit(&st, middle.0, middle.1).is_none());
            assert!(screen.hit(&st, dock.cx(), dock.cy()).is_some());
            assert!(screen.hit(&st, dock.right() - 58.0, dock.y - 64.0).is_none());
            assert_eq!(status.y < 50., mode == Desktop::Dawn);
            let tr = screen.island(Island::Tray).unwrap();
            for (i, surface) in &screen.bar {
                if mode == Desktop::Dawn && *i == Island::Status {
                    continue;
                }
                assert_eq!((surface.rect.y, surface.rect.h), (dock.y, dock.h));
                assert_eq!(views::radius(&surface.what, surface.rect.h), views::radius(&What::Island(Island::Apps), dock.h));
            }
            let (slot, Some(place)) = screen.hit(&st, tr.cx(), tr.cy()).unwrap() else { panic!("missing tray click") };
            let spot = screen.spot(slot, place).unwrap().0;
            assert!(matches!(spot.act, Act::Tray(0)) && matches!(spot.alt, Act::TrayMenu(0)));
            assert!(spot.pic.is_some());
            let mut samples = [Duration::ZERO; 128];
            for (i, sample) in samples.iter_mut().enumerate() {
                let now = Instant::now();
                screen.with(&st, Motion::default(), slot, |cx, s| s.page.hover(cx, (i % 2 == 0).then_some(place))).unwrap()?;
                *sample = now.elapsed();
            }
            samples.sort_unstable();
            eprintln!("hover CPU submission p95={:?} max={:?}", samples[121], samples[127]);
            screen.with(&st, motion, slot, |cx, s| s.page.hover(cx, None)).unwrap()?;
            let state = &screen.surface(Slot::Bar(Island::Status)).unwrap().page.out;
            assert!(state.spots.iter().any(|s| matches!(s.act, Act::Toggle(What::Quick(Quick::Tray)))));
            assert!(state.spots.iter().any(|s| matches!(s.act, Act::Open(What::Menu(Menu::Input))) && matches!(&s.alt,Act::Url(url) if url=="ms-settings:regionlanguage")));
            assert!(!state.spots.iter().any(|s| matches!(s.act, Act::Tray(0))));
            assert!(state.spots.iter().all(|s| s.r.x >= -0.1 && s.r.right() <= status.w + 0.1));
            let buttons = &screen.surface(Slot::Bar(Island::Apps)).unwrap().page.out.spots;
            assert!(buttons.iter().any(|s| matches!(s.act, Act::Open(What::Settings(Page::Desktop)))));
            assert!(!buttons.iter().any(|s| matches!(s.act, Act::Url(_))));
            for s in buttons {
                assert!(s.r.x >= 0.0 && s.r.right() <= dock.w + 0.01 && s.r.h <= dock.h);
            }
            st.completion = Some(Instant::now() + Duration::from_secs(6));
            screen.refresh(&st, motion, &shown, views::topic::PILL)?;
            let notice = screen.pop.as_ref().unwrap().rect;
            let (slot, Some(place)) = screen.hit(&st, notice.right() - 22.0, notice.cy()).unwrap() else { panic!("missing view click") };
            assert!(matches!(screen.spot(slot, place).unwrap().0.act, Act::ViewCodex));
            st.completion = None;
            screen.refresh(&st, motion, &shown, views::topic::PILL)?;
            assert!(screen.hit(&st, notice.cx(), notice.cy()).is_none());
            st.own = (0..9).map(|i| smooth_core::store::OwnEvent { title: i.to_string(), start: st.day.at(600 + i) }).collect();
            shown.panel = Some(Panel { what: What::Calendar, from: status, monitor: m.id });
            screen.refresh(&st, motion, &shown, views::topic::ALL)?;
            let slot = if screen.pop.as_ref().is_some_and(|p| p.what == What::Calendar) { Slot::Pop } else { Slot::Sheet };
            screen
                .with(&st, motion, slot, |cx, s| -> Result<()> {
                    let (area, total) = s.page.out.body.unwrap();
                    assert!(total > area.h);
                    s.page.reveal(cx, &s.what)?;
                    let last =
                        |s: &crate::surface::Surface| s.page.hit(area.right() - 16., area.bottom() - 20.).and_then(|p| s.page.spot(p)).is_some_and(|spot| matches!(spot.act, Act::EventDelete(8)));
                    assert!(last(s));
                    assert!(s.page.scroll(cx, &s.what, -total)?);
                    assert!(!last(s));
                    assert!(s.page.scroll(cx, &s.what, total)?);
                    let spot = s.page.hit(area.right() - 16., area.bottom() - 20.).and_then(|p| s.page.spot(p)).unwrap();
                    assert!(matches!(spot.act, Act::EventDelete(8)));
                    Ok(())
                })
                .unwrap()?;
            st.own.clear();
            for (what, from) in [(What::Settings(Page::Desktop), status), (What::Quick(Quick::Main), status), (What::Start, dock)] {
                shown.panel = Some(Panel { what, from, monitor: m.id });
                screen.refresh(&st, motion, &shown, views::topic::ALL)?;
                assert!(screen.pop.is_some() || screen.sheet.is_some());
            }
            let target = if screen.pop.as_ref().is_some_and(|p| p.what == What::Start) { Slot::Pop } else { Slot::Sheet };
            screen
                .with(&st, Motion::default(), target, |cx, s| -> Result<()> {
                    let letters: Vec<_> = s
                        .page
                        .out
                        .spots
                        .iter()
                        .filter_map(|spot| match spot.act {
                            Act::JumpStart(y) => Some((y, crate::surface::px(spot.r.inset(1., 1.), cx.scale))),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(letters.len(), 27);
                    for i in [1, 2, 26, 25, 26, 1, 0] {
                        let (y, cell) = letters[i];
                        s.page.jump(cx, &s.what, y)?;
                        assert_eq!(s.page.highlighted_letter(), (i != 0).then_some(cell));
                    }
                    for (dy, expected) in [(letters[3].0, Some(letters[3].1)), (10000., Some(letters[26].1)), (-10000., None)] {
                        assert!(s.page.scroll(cx, &s.what, dy)?);
                        assert_eq!(s.page.highlighted_letter(), expected);
                    }
                    let first = s.page.order().into_iter().find(|p| matches!(&s.page.spot(*p).unwrap().act, Act::Launch(id) if id == "sample-B")).unwrap();
                    s.page.jump(cx, &s.what, letters[26].0)?;
                    s.page.focus(cx, &s.what, Some(first))?;
                    assert_eq!(s.page.highlighted_letter(), Some(letters[2].1));
                    s.page.jump(cx, &s.what, letters[26].0)?;
                    s.page.reopen(cx, &s.what)?;
                    assert_eq!(s.page.highlighted_letter(), None);
                    assert!(s.page.in_view(s.page.place(first).unwrap()));
                    Ok(())
                })
                .unwrap()?;
            screen.refresh(&st, motion, &Shown::default(), views::topic::ALL)?;
            if st.cfg.bar.floating_panels {
                let animated = Motion::default();
                shown.panel = Some(Panel { what: What::Quick(Quick::Main), from: status, monitor: m.id });
                screen.refresh(&st, animated, &shown, views::topic::ALL)?;
                let root = screen.pop.as_ref().unwrap().glass.root.clone();
                screen.refresh(&st, animated, &Shown::default(), views::topic::ALL)?;
                screen.refresh(&st, animated, &shown, views::topic::ALL)?;
                let reopened = &screen.pop.as_ref().unwrap().glass;
                assert_eq!(root, reopened.root);
                assert!(reopened.visible() && !reopened.leaving());
                assert_eq!(reopened.root.Opacity()?, 1.);
            }
        }
        Ok(())
    }
    #[test]
    fn refreshes_do_not_starve_pending_window_previews() {
        let t0 = Instant::now();
        let delay = Duration::from_millis(180);
        let a = [(1, rect(10.0, 20.0, 160.0, 90.0))];
        let b = [(2, rect(10.0, 20.0, 160.0, 90.0))];

        assert_eq!(plan_thumbs(&a, false, None, &[], t0, delay), ThumbPlan::Wait(t0 + delay));
        // Another refresh arrives before the reveal deadline: keep the original deadline.
        assert_eq!(plan_thumbs(&a, false, Some(t0 + delay), &a, t0 + Duration::from_millis(80), delay), ThumbPlan::Keep);
        // Once shown on a healthy device, no extra timer is armed.
        assert_eq!(plan_thumbs(&a, true, None, &[], t0 + delay, delay), ThumbPlan::Shown);
        // Switching to another app reschedules for the new target.
        assert_eq!(plan_thumbs(&b, false, Some(t0 + delay), &a, t0 + Duration::from_millis(100), delay), ThumbPlan::Wait(t0 + Duration::from_millis(100) + delay));
        // If the preview device is lost (`shown == false`), a refresh schedules recovery immediately.
        assert_eq!(plan_thumbs(&a, false, None, &[], t0 + Duration::from_secs(5), delay), ThumbPlan::Wait(t0 + Duration::from_secs(5) + delay));
        assert_eq!(plan_thumbs(&[], false, Some(t0 + delay), &a, t0, delay), ThumbPlan::Clear);
    }
    #[test]
    fn floating_panels_leave_their_islands_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        for floating in [false, true, false] {
            st.cfg.bar.floating_panels = floating;
            st.cfg.bar.order.retain(|i| *i != Island::Workspace);
            for what in [What::Start, What::Home, What::Player, What::Clips, What::Code, What::Shot] {
                assert_eq!(grows_from(&st, &what), (!floating).then_some(Island::Pill));
            }
            st.cfg.bar.order.push(Island::Workspace);
            for tool in [What::Clips, What::Focus, What::Todos] {
                assert_eq!(grows_from(&st, &tool), (!floating).then_some(Island::Workspace));
            }
            assert_eq!(grows_from(&st, &What::Calendar), (!floating).then_some(Island::Status));
            assert_eq!(grows_from(&st, &What::Quick(Quick::Main)), (!floating).then_some(Island::Status));
            assert_eq!(grows_from(&st, &What::Widget(Island::Github)), None);
        }
    }
    #[test]
    fn the_bar_leaves_only_when_nobody_needs_it() {
        let away = Scene { away: true, ..Default::default() };
        assert_eq!(Side::of(Scene { news: true, middle: true, ..Default::default() }), Side::Here);
        assert_eq!(Side::of(away), Side::Gone);
        assert_eq!(Side::of(Scene { revealed: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { used: true, news: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { news: true, middle: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { middle: true, ..away }), Side::Panel);
        assert!(Side::Pill.shows(Island::Pill) && !Side::Pill.shows(Island::Apps));
    }
}
