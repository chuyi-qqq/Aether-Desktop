// Aether Desktop contributors, 2027-01-01. GPL-3.0-only.
//! Decorative layers are drawn into the existing surface, with no animation clock.
use crate::state::What;
use crate::ui::Ui;
use smooth_core::color::{rgb, Color};
use smooth_core::config::{Finish, Glass};
use smooth_core::Rect;

#[derive(Clone, Copy)]
pub(super) enum Tone {
    Ocean,
    Iris,
    Mint,
    Amber,
    Rose,
}

impl Ui<'_, '_> {
    pub fn styled(&self) -> bool {
        self.st.cfg.look.finish != Finish::Classic
    }

    pub fn translucent(&self) -> bool {
        self.st.look.transparency && self.st.cfg.look.glass != Glass::Solid
    }

    pub(in crate::views) fn ink(&self, tone: Tone) -> Color {
        use Tone::*;
        let (day, night) = match tone {
            Ocean => (0x1354bd, 0x8ec8ff),
            Iris => (0x6740bb, 0xc6acff),
            Mint => (0x006c67, 0x61e5d1),
            Amber => (0xa24709, 0xffc37d),
            Rose => (0xb12d60, 0xffa6c8),
        };
        rgb(if self.c.dark { night } else { day })
    }

    pub fn slab(&self, r: Rect, radius: f32, bg: Color) {
        self.p.fill(r, radius, bg);
        if self.styled() && self.p.sees(r) {
            self.p.stroke(r, radius, 1. / self.p.scale, Color::WHITE.alpha(if self.c.dark { 0.105 } else { 0.66 }));
        }
    }

    pub(in crate::views) fn enamel(&self, r: Rect, radius: f32, ink: Color) {
        if !self.p.sees(r) {
            return;
        }
        if !self.translucent() {
            self.p.fill(r, radius, ink);
            return;
        }
        let light = ink.mix(Color::WHITE, if self.c.dark { 0.14 } else { 0.25 });
        self.p.fill(r.offset(0., 1.5), radius, ink.alpha(0.17));
        self.p.fill_gradient(r, radius, &[(0., light), (0.76, ink), (1., ink.mix(Color::BLACK, 0.10))], false);
        self.p.rim(r, radius, 1. / self.p.scale, Color::WHITE.alpha(0.48));
    }

    pub fn accent_tile(&self, r: Rect, radius: f32) {
        let c = self.c;
        if !self.styled() || !self.translucent() || !self.p.sees(r) {
            self.p.fill(r, radius, c.accent);
            return;
        }
        // Darken behind white text, lighten behind dark text.
        let edge = if c.on_accent == Color::WHITE { Color::BLACK } else { Color::WHITE };
        self.p.fill_gradient(r, radius, &[(0., c.accent), (1., c.accent.mix(edge, 0.14))], false);
        self.p.stroke(r, radius, 1. / self.p.scale, Color::WHITE.alpha(0.18));
    }
}

pub(super) fn glow(ui: &Ui, w: &What) {
    if !ui.styled() || !ui.translucent() || matches!(w, What::Tip(_) | What::Carried(_) | What::Welcome(_) | What::CodexDone | What::Orbit(_)) {
        return;
    }
    let r = ui.p.area();
    let dock = matches!(w, What::Island(_));
    let q = super::radius(w, r.h);
    let (left, right) = match ui.st.cfg.look.finish {
        Finish::Sunset => (0xffac72, 0xfa799f),
        Finish::Pine => (0x48cca6, 0xbad958),
        _ => (0x53dded, 0x927dff),
    };
    let strength = if dock { 0.24 } else { 0.155 };
    let stops = [(0., rgb(left).alpha(strength)), (0.55, Color::WHITE.alpha(if ui.c.dark { 0.012 } else { 0.105 })), (1., rgb(right).alpha(strength))];
    ui.p.fill_gradient(r, q, &stops, true);
    let alpha = if ui.c.dark { 0.062 } else { 0.27 };
    ui.p.fill_gradient(r, q, &[(0., Color::WHITE.alpha(alpha)), (if dock { 0.73 } else { 0.43 }, Color::WHITE.alpha(0.))], false);
    if dock {
        ui.p.rim(r.inset(0.75, 0.75), q - 0.75, 1. / ui.p.scale, Color::WHITE.alpha(if ui.c.dark { 0.23 } else { 0.54 }));
    }
}

/// A 340 by 104 DIP header. The left and upper bands stay clear for the date and navigation.
pub(super) fn landscape(ui: &Ui, r: Rect) {
    panorama(ui.p, r, ui.st.cfg.look.finish, ui.c.dark, true);
}

pub(super) fn panorama(p: &smooth_compose::Painter, r: Rect, style: Finish, night: bool, veil_left: bool) {
    let warm = style == Finish::Sunset;
    let pine = style == Finish::Pine;
    let [sky, horizon, far, ridge, shore, wood] = match (night, warm) {
        (false, _) if pine => [0x82d8c0, 0xfff5bd, 0x81bca5, 0x4d9988, 0x207369, 0x0b4647],
        (true, _) if pine => [0x072b38, 0x70dda8, 0x308782, 0x186564, 0x11464f, 0x082836],
        (false, false) => [0xb3e4ff, 0xfff2ce, 0x93bde2, 0x628acd, 0x3e64ac, 0x233f79],
        (false, true) => [0xffc2ae, 0xffebad, 0xf5a28b, 0xd97178, 0x9b496c, 0x562d59],
        (true, false) => [0x121d4d, 0x56b5c5, 0x446cb1, 0x2c438c, 0x1d2b64, 0x101938],
        (true, true) => [0x2d174f, 0xe5798b, 0x975690, 0x663b79, 0x432860, 0x271a44],
    }
    .map(rgb);
    p.fill_gradient(r, 16., &[(0., sky), (0.82, horizon), (1., horizon)], false);
    let at = (r.x, r.y);
    let sun = if night { rgb(0xe3faff) } else { rgb(0xfffef3) };
    for (rad, alpha) in [(32., 0.10), (24., 0.18), (16., 1.)] {
        p.circle(r.x + 221., r.y + 57., rad, sun.alpha(alpha));
    }
    if night {
        for (x, y, dot) in [(143., 14., 1.), (164., 37., 1.25), (153., 53., 0.85), (187., 23., 0.8), (234., 11., 1.), (210., 28., 1.25), (249., 38., 0.8), (316., 45., 1.)] {
            p.circle(r.x + x, r.y + y, dot, sun.alpha(0.8));
        }
        for (x, y) in [(193., 45.), (264., 17.)] {
            p.polygon((r.x + x, r.y + y), &[(0., -4.), (0.9, -0.9), (3., 0.), (0.9, 0.9), (0., 4.), (-0.9, 0.9), (-3., 0.), (-0.9, -0.9)], sun);
        }
    } else {
        for (x, y, w) in [(144., 31., 43.), (161., 36., 36.), (239., 49., 23.), (246., 53., 35.)] {
            p.fill(smooth_core::rect(r.x + x, r.y + y, w, 2.2), 1.1, sun.alpha(0.55));
        }
        for (x, y, s) in [(168., 47., 1.), (182., 42., 0.69), (184., 53., 0.51)] {
            p.polygon((r.x + x, r.y + y), &[(-7. * s, -2. * s), (-3. * s, -2. * s), (0., 0.), (3. * s, -3. * s), (7. * s, -4. * s), (4. * s, -2. * s), (0., 2. * s)], wood.alpha(0.86));
        }
    }
    p.polygon(
        at,
        &[
            (56., 91.),
            (111., 67.),
            (141., 81.),
            (169., 66.),
            (175., 67.),
            (192., 59.),
            (222., 76.),
            (252., 55.),
            (266., 59.),
            (292., 41.),
            (299., 48.),
            (306., 51.),
            (340., 66.),
            (340., 92.),
            (56., 92.),
        ],
        far,
    );
    p.polygon(
        at,
        &[
            (111., 86.),
            (147., 56.),
            (159., 69.),
            (166., 67.),
            (185., 78.),
            (193., 75.),
            (222., 86.),
            (255., 65.),
            (272., 60.),
            (298., 40.),
            (318., 57.),
            (325., 53.),
            (340., 62.),
            (340., 91.),
            (111., 91.),
        ],
        ridge,
    );
    p.polygon(
        at,
        &[(263., 63.), (272., 60.), (298., 40.), (318., 57.), (302., 50.), (306., 57.), (297., 50.), (288., 60.), (289., 54.), (278., 62.), (283., 56.)],
        sun.alpha(if night { 0.50 } else { 0.83 }),
    );
    p.polygon(at, &[(132., 69.), (147., 56.), (159., 69.), (148., 63.), (149., 68.), (143., 63.)], sun.alpha(0.63));
    p.polygon(at, &[(70., 94.), (126., 75.), (147., 81.), (173., 69.), (195., 83.), (219., 89.), (261., 78.), (290., 59.), (310., 69.), (340., 52.), (340., 92.), (326., 102.), (88., 102.)], shore);
    p.fill(smooth_core::rect(r.x + 71., r.y + 86., 258., 18.), 0., far);
    for (x, y, w) in [(166., 87., 51.), (224., 87., 59.), (203., 90., 35.), (210., 93., 16.), (219., 96., 18.), (198., 98., 22.)] {
        p.fill(smooth_core::rect(r.x + x, r.y + y, w, 1.), 0.5, sun.alpha(0.67));
    }
    p.polygon(at, &[(46., 98.), (89., 77.), (105., 81.), (114., 76.), (135., 89.), (154., 90.), (183., 103.95), (46., 103.95)], wood);
    p.polygon(at, &[(235., 103.95), (264., 96.), (276., 95.), (313., 82.), (340., 71.), (340., 88.), (339.4, 92.), (337.8, 96.), (335.3, 99.3), (332., 101.8), (328., 103.4), (324., 103.95)], wood);
    for (x, y, h) in [(122., 88., 12.), (134., 91., 13.), (145., 93., 8.), (292., 92., 14.), (301., 91., 22.), (309., 87., 15.), (320., 85., 31.), (327., 80., 22.), (334., 80., 29.)] {
        fir(p, (r.x + x, r.y + y), h, wood);
    }
    if pine {
        for (x, y, h) in [(251., 88., 21.), (261., 88., 31.), (271., 88., 23.), (285., 86., 40.), (296., 87., 22.), (313., 85., 38.), (330., 79., 45.)] {
            fir(p, (r.x + x, r.y + y), h, wood);
        }
        for (x, y, w) in [(193., 77., 67.), (246., 80., 32.), (146., 83., 54.)] {
            p.fill(smooth_core::rect(r.x + x, r.y + y, w, 1.5), 0.75, sun.alpha(0.45));
        }
    }
    if !veil_left {
        for (x, y, h) in [(12., 92., 51.), (23., 95., 33.), (42., 101., 52.), (53., 101., 24.), (72., 97., 31.), (88., 100., 23.)] {
            fir(p, (r.x + x, r.y + y), h, wood);
        }
        p.polygon(at, &[(0., 74.), (12., 83.), (29., 78.), (66., 92.), (111., 104.), (16., 104.), (8., 101.8), (4.7, 99.3), (2.2, 96.), (0., 88.)], wood);
    }
    let veil = match (night, warm) {
        (false, _) if pine => rgb(0xe9fff3),
        (true, _) => sky,
        (false, true) => rgb(0xfff1e8),
        _ => rgb(0xe9f6ff),
    };
    if veil_left {
        p.fill_gradient(r, 16., &[(0., veil), (0.22, veil.alpha(0.97)), (0.50, veil.alpha(0.))], true);
    }
    p.stroke(r, 16., 1. / p.scale, Color::WHITE.alpha(if night { 0.14 } else { 0.55 }));
}

fn fir(p: &smooth_compose::Painter, origin: (f32, f32), h: f32, wood: Color) {
    let w = h * 0.21;
    p.polygon(
        origin,
        &[
            (-w, 0.),
            (-0.46 * w, -0.34 * h),
            (-0.78 * w, -0.34 * h),
            (-0.25 * w, -0.65 * h),
            (-0.5 * w, -0.65 * h),
            (0., -h),
            (0.5 * w, -0.65 * h),
            (0.25 * w, -0.65 * h),
            (0.78 * w, -0.34 * h),
            (0.46 * w, -0.34 * h),
            (w, 0.),
        ],
        wood,
    );
}
