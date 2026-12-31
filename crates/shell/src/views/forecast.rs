// Aether Desktop contributors, 2027-01-01. GPL-3.0-only.
//! Weather artwork uses only the current forecast, with no independent animation clock.
use super::bar::degrees;
use super::finish::Tone;
use super::widgets::sky_name;
use crate::ui::Ui;
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::feeds::{Sky, Weather};
use smooth_core::i18n::{capital, percent, tr, weekday};
use smooth_core::{rect, Rect};

const SKYLINE: f32 = 122.;
const DETAILS: f32 = 40.;
const HOURLY: f32 = 122.;
const DAILY: f32 = 30.;

pub(super) fn height(weather: Option<&Weather>) -> f32 {
    let Some(w) = weather else {
        return 80.;
    };
    let hours = if w.hours.is_empty() { 0. } else { 8. + HOURLY };
    let days = if w.days.is_empty() { 0. } else { 6. + DAILY * w.days.len().min(5) as f32 };
    SKYLINE + 6. + DETAILS + hours + days
}

fn cloud(p: &Painter, x: f32, y: f32, k: f32, col: Color) {
    p.circle(x + 5. * k, y + 5.7 * k, 4.3 * k, col);
    p.circle(x + 10.2 * k, y + 4.2 * k, 5.8 * k, col);
    p.fill(rect(x + 4. * k, y + 2.6 * k, k * 16., 7.4 * k), 3.7 * k, col);
}
fn moon(p: &Painter, x: f32, y: f32, k: f32, col: Color) {
    let pts = [
        (0., -9.),
        (-3.4, -7.8),
        (-6.1, -5.5),
        (-7.6, -2.4),
        (-7.9, 0.),
        (-7., 3.4),
        (-5., 6.2),
        (-2., 8.),
        (1., 8.5),
        (4.3, 7.8),
        (7., 5.9),
        (8.6, 3.),
        (6., 3.55),
        (3., 3.),
        (0.3, 1.65),
        (-1.5, -0.9),
        (-2., -4.),
        (-1.4, -6.5),
    ]
    .map(|(a, b)| (a * k, b * k));
    p.polygon((x, y), &pts, col);
    p.circle(x + 4. * k, y - 3.5 * k, k * 1.2, col);
}
pub(super) fn symbol(ui: &mut Ui, r: Rect, sky: Sky, day: bool) {
    if !ui.p.sees(r) {
        return;
    }
    let dark = ui.c.dark;
    let d = r.h.min(r.w);
    ui.p.scaled(r.center(d, d), d / 24., |p| {
        let sun = rgb(if dark { 0xffcd58 } else { 0xffa31a });
        let blue = rgb(if dark { 0x89e3ff } else { 0x1765d5 });
        let silver = rgb(if dark { 0xe6f5ff } else { 0x4565b7 });
        if matches!(sky, Sky::Clear | Sky::Partly) {
            let (x, y, k) = if sky == Sky::Clear { (12., 12., 1.) } else { (9., 9., 0.74) };
            if day {
                p.circle(x, y, 9. * k, sun.alpha(0.2));
                p.circle(x, y, 6.9 * k, sun);
                for i in 0..8 {
                    let (dy, dx) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    p.circle(x + dx * 10. * k, y + dy * 10. * k, 1.18 * k, sun);
                }
            } else {
                moon(p, x, y, k, silver);
            }
            if sky == Sky::Clear {
                return;
            }
        }
        let wet = matches!(sky, Sky::Rain | Sky::Snow | Sky::Storm | Sky::Fog);
        let y = if wet { 4.5 } else { 9.5 };
        let shadow = rgb(if dark { 0x7497d8 } else { 0x527db7 });
        let top = rgb(if sky == Sky::Storm {
            if dark {
                0xa399e7
            } else {
                0x7667ae
            }
        } else if dark {
            0xd5edff
        } else {
            0x87baf0
        });
        if sky == Sky::Cloudy {
            cloud(p, 0., 5., 0.84, shadow);
        }
        cloud(p, 2., y + 1.4, 1., shadow);
        cloud(p, 2., y, 1., top);
        p.fill(rect(5., y + 4., 6., 1.6), 0.8, Color::WHITE.alpha(0.56));
        match sky {
            Sky::Rain => {
                for x in [6., 12., 18.] {
                    p.polygon((x, 17.), &[(-2., 4.), (0., 0.), (2.1, 0.), (0., 4.)], blue);
                }
            }
            Sky::Snow => {
                for (x, y) in [(6., 19.), (12., 21.), (18., 19.)] {
                    p.fill(rect(x - 2., y - 0.7, 4., 1.4), 0.7, blue);
                    p.fill(rect(x - 0.7, y - 2., 1.4, 4.), 0.7, blue);
                }
            }
            Sky::Storm => p.polygon((12., 16.), &[(-1., -4.), (4., -4.), (1., 0.), (4., 0.), (-3., 7.), (-1., 2.), (-4., 2.)], sun),
            Sky::Fog => {
                for (x, y) in [(3., 17.5), (7., 20.8)] {
                    p.fill(rect(x, y, 14., 1.8), 1., shadow);
                }
            }
            _ => {}
        }
    });
}

fn coast(p: &Painter, sky: Sky, day: bool) {
    let overcast = !matches!(sky, Sky::Clear | Sky::Partly);
    let [zenith, edge, bay, rock, reef] = match (day, sky) {
        (false, Sky::Storm) => [0x242044, 0x8666b5, 0x554887, 0x302f5f, 0x1d2044],
        (false, _) => [0x101944, 0x567cca, 0x315eab, 0x1e3d77, 0x101c43],
        (true, Sky::Snow) => [0x9dbce1, 0xf3fbff, 0x83b4df, 0x6894b4, 0x394d77],
        (true, Sky::Rain | Sky::Storm) => [0x56698f, 0xc2d8ec, 0x5585a2, 0x456483, 0x253c63],
        (true, Sky::Cloudy | Sky::Fog) => [0x8da8ca, 0xe4eff1, 0x72b4c6, 0x5f8196, 0x354f70],
        (true, _) => [0x64bfff, 0xffedc9, 0x21acce, 0x22849a, 0x154c68],
    }
    .map(rgb);
    let r = p.area();
    p.fill_gradient(r, 18., &[(0., zenith), (0.67, edge), (1., edge)], false);
    let white = Color::WHITE;
    if !overcast {
        if day {
            for (rad, a) in [(36., 0.11), (27., 0.21), (18., 1.)] {
                p.circle(244., 43., rad, rgb(0xfff9c6).alpha(a));
            }
        } else {
            moon(p, 247., 38., 1.85, rgb(0xfff3cd));
            for (x, y, d) in [(178., 41., 1.), (206., 17., 1.5), (287., 12., 1.), (273., 56., 1.5), (311., 23., 1.), (357., 31., 1.4), (291., 39., 0.8)] {
                p.circle(x, y, d, white.alpha(0.9));
            }
        }
    }
    if sky != Sky::Clear {
        let vapor = if overcast {
            edge.mix(zenith, 0.35)
        } else if day {
            rgb(0xfff6eb)
        } else {
            rgb(0x6179c2)
        };
        for (x, y, k) in [(169., 42., 2.6), (270., 21., 1.62), (333., 52., 1.8)] {
            cloud(p, x, y, k, vapor);
        }
        if overcast {
            cloud(p, 212., 23., 3.3, vapor.mix(zenith, 0.25));
        }
    }
    let at = (0., 0.);
    p.polygon(at, &[(132., 82.), (179., 65.), (201., 74.), (219., 70.), (249., 82.), (293., 70.), (313., 74.), (358., 63.), (380., 67.), (380., 95.), (145., 95.)], bay.mix(edge, 0.56));
    p.polygon(at, &[(70., 82.), (380., 82.), (380., 104.), (363., 122.), (70., 122.)], bay);
    for (x, y, w) in [(159., 87., 52.), (272., 85., 33.), (208., 92., 49.), (232., 87., 31.), (263., 100., 18.), (187., 110., 69.), (221., 96., 22.), (219., 115., 12.)] {
        p.fill(rect(x, y, w, 1.6), 0.8, white.alpha(0.55));
    }
    if !day || overcast {
        p.polygon(at, &[(312., 44.), (202., 58.), (209., 78.), (312., 47.)], rgb(0xffedab).alpha(0.24));
    }
    // Lantern, balcony and tapered tower.
    let red = if day { rgb(0xe45b4c) } else { rgb(0xa34566) };
    let wall = if day { rgb(0xfffdf2) } else { rgb(0xcad7ff) };
    p.polygon(at, &[(306., 51.), (320., 51.), (326., 92.), (300., 92.)], wall);
    for y in [60., 78.] {
        let w = 7. + (y - 51.) * 0.15;
        p.polygon((313., y), &[(-w, 0.), (w, 0.), (w + 1.25, 8.), (-w - 1.25, 8.)], red);
    }
    p.polygon(at, &[(316., 51.), (320., 51.), (326., 92.), (319., 92.)], reef.alpha(0.25));
    p.fill(rect(305.5, 40., 15., 12.), 1., reef);
    p.fill(rect(308., 42., 10., 7.), 0.8, rgb(0xffdf7a));
    p.fill(rect(302., 50., 22., 3.2), 1.4, reef);
    p.fill(rect(312., 29., 2., 8.), 1., reef);
    p.polygon(at, &[(302., 40.), (313., 32.), (324., 40.)], red);
    p.fill(rect(310., 71., 4., 5.), 1.5, reef);
    p.polygon(at, &[(228., 122.), (267., 102.), (288., 96.), (302., 87.), (322., 90.), (344., 76.), (365., 83.), (380., 78.), (380., 104.), (362., 122.)], rock);
    p.polygon(at, &[(252., 122.), (294., 104.), (314., 106.), (326., 97.), (348., 95.), (380., 85.), (380., 104.), (378., 112.), (374., 117.5), (368., 121.), (362., 122.)], reef);
    if matches!(sky, Sky::Rain | Sky::Storm | Sky::Snow) {
        for i in 0..29 {
            let (x, y) = (174. + (i * 47 % 198) as f32, 10. + (i * 31 % 99) as f32);
            if sky == Sky::Snow {
                p.circle(x, y, if i % 3 == 0 { 2. } else { 1.25 }, white.alpha(0.91));
            } else {
                p.polygon((x, y), &[(0., 0.), (1.6, 0.), (-1.9, 7.), (-3.5, 7.)], white.alpha(0.53));
            }
        }
    }
    if sky == Sky::Storm {
        p.polygon(at, &[(242., 37.), (252., 37.), (242., 51.), (251., 51.), (231., 74.), (238., 57.), (230., 57.)], rgb(0xffea9c));
    } else if sky == Sky::Fog {
        for (x, y, w) in [(165., 42., 98.), (231., 54., 123.), (256., 67., 91.), (192., 90., 166.)] {
            p.fill(rect(x, y, w, 5.), 2.5, white.alpha(0.5));
        }
    }
}

fn temperature_band(track: Rect, range: (f32, f32), low: f32, high: f32) -> Rect {
    let (lo, hi) = range;
    let span = hi - lo;
    let x = |v: f32| if span > 0. { ((v - lo) / span).clamp(0., 1.) } else { 0.5 };
    let left = x(low);
    let right = x(high);
    let w = ((right - left) * track.w).clamp(track.h, track.w);
    let start = ((left + right) * 0.5 * track.w - 0.5 * w).clamp(0., track.w - w);
    rect(track.x + start, track.y, w, track.h)
}
fn hours(ui: &mut Ui, area: Rect, w: &Weather) {
    let c = ui.c;
    ui.slab(area, 17., c.card);
    let data: Vec<_> = w.hours.iter().step_by(2).take(7).collect();
    debug_assert!(!data.is_empty());
    let (lo, hi) = data.iter().fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(h.temp), hi.max(h.temp)));
    let row = area.inset(8., 7.).columns(7, 0.);
    let mut chart = [0.5; 7];
    for (i, h) in data.iter().enumerate() {
        if hi > lo {
            chart[i] = (h.temp - lo) / (hi - lo);
        }
    }
    let line = rect(row[0].cx(), area.y + 58., row[data.len() - 1].cx() - row[0].cx(), 18.);
    let ink = ui.ink(Tone::Ocean);
    ui.p.chart(line, &chart[..data.len()], 1.75, ink, false);
    for (i, (h, r)) in data.iter().zip(row).enumerate() {
        let x = r.cx();
        let label = ui.st.clock(h.hour as i64 * 60);
        let size = if ui.p.measure(&label, 11., 500) > r.w - 2. { 9.5 } else { 11. };
        ui.center(&label, rect(r.x, r.y, r.w, 16.), size, 500, c.dim);
        symbol(ui, rect(x - 11., area.y + 26., 22., 22.), h.sky, h.day);
        let cy = line.bottom() - chart[i] * line.h;
        ui.p.circle(x, cy, 3.6, ink);
        ui.p.circle(x, cy, 1.7, c.solid);
        ui.center(&degrees(ui.st, h.temp), rect(r.x, area.y + 81., r.w, 18.), 13., 650, c.text);
        if h.rain >= 10. {
            ui.center(&percent(h.rain.round()), rect(r.x, area.y + 100., r.w, 15.), 10.8, 500, ink);
        }
    }
}
pub(super) fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(w) = &st.weather else {
        ui.center(tr("No numbers yet"), a, 13., 500, c.dim);
        return;
    };
    let hero = a.cut_top(SKYLINE);
    if ui.translucent() {
        ui.p.inner(hero, |p| coast(p, w.sky, w.day));
        ui.p.fill_gradient(hero, 18., &[(0., c.solid), (0.29, c.solid), (0.55, c.solid.alpha(0.))], true);
        ui.p.stroke(hero, 18., 1. / ui.p.scale, c.rim);
    } else {
        ui.slab(hero, 18., c.card);
        symbol(ui, rect(hero.right() - 107., hero.y + 24., 74., 74.), w.sky, w.day);
    }
    let left = hero.x + 16.;
    let town = st.cfg.weather.town.as_ref().map_or(tr("Weather"), |t| t.name.as_str());
    ui.text(town, rect(left, hero.y + 10., 172., 22.), 15., 600, c.text);
    ui.text(&degrees(st, w.temp), rect(left - 1., hero.y + 28., 170., 57.), 43., 650, c.text);
    symbol(ui, rect(left, hero.y + 87., 23., 23.), w.sky, w.day);
    ui.text(sky_name(w.sky), rect(left + 30., hero.y + 87., 140., 23.), 13., 550, c.text);
    a.cut_top(6.);
    let details = [(tr("Feels like"), degrees(st, w.feels)), (tr("Wind"), format!("{:.0} {}", w.wind, tr("km/h"))), (tr("Humidity"), percent(w.humidity.round()))];
    for (i, (r, (label, value))) in a.cut_top(DETAILS).columns(3, 0.).into_iter().zip(details).enumerate() {
        if i > 0 {
            ui.p.fill(rect(r.x, r.y + 7., 1., 26.), 0., c.line);
        }
        ui.center(label, rect(r.x, r.y, r.w, 17.), 11.5, 450, c.dim);
        ui.center(&value, rect(r.x, r.y + 16., r.w, 22.), 14., 600, c.text);
    }
    if !w.hours.is_empty() {
        a.cut_top(8.);
        hours(ui, a.cut_top(HOURLY), w);
    }
    if w.days.is_empty() {
        return;
    }
    a.cut_top(6.);
    let range = w.days.iter().take(5).fold((f32::MAX, f32::MIN), |(lo, hi), d| (lo.min(d.1), hi.max(d.2)));
    for (d, l, h, sky) in w.days.iter().take(5) {
        let mut row = a.cut_top(DAILY).inset(5., 0.);
        let name = if *d == w.today { tr("Today").to_string() } else { capital(weekday(d.weekday())) };
        ui.text(&name, row.cut_left(106.), 13., if *d == w.today { 650 } else { 450 }, c.text);
        symbol(ui, row.cut_left(34.).center(21., 21.), *sky, true);
        ui.right(&degrees(st, *l), row.cut_left(37.), 12.5, 450, c.dim);
        ui.right(&degrees(st, *h), row.cut_right(39.), 12.5, 600, c.text);
        let track = row.center(row.w - 21., 6.);
        ui.p.fill(track, 3., c.track);
        let band = temperature_band(track, range, *l, *h);
        let color = |x: f32| {
            let t = ((x - track.x) / track.w).clamp(0., 1.);
            if t < 0.5 {
                rgb(0x388de9).mix(rgb(0x39c5bd), 2. * t)
            } else {
                rgb(0x39c5bd).mix(rgb(0xffab42), 2. * t - 1.)
            }
        };
        ui.p.fill_gradient(band, 3., &[(0., color(band.x)), (0.5, color(band.cx())), (1., color(band.right()))], true);
        if *d == w.today && w.temp >= *l && w.temp <= *h {
            let x = temperature_band(track, range, w.temp, w.temp).cx();
            ui.p.circle(x, track.cy(), 4.6, c.solid);
            ui.p.circle(x, track.cy(), 2.9, c.text);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_rows_use_only_the_space_they_need() {
        let mut w = crate::render::demo(false, None, None).weather.unwrap();
        assert_eq!(height(Some(&w)), 454.);
        w.days.truncate(1);
        assert_eq!(height(Some(&w)), 334.);
        w.hours.clear();
        assert_eq!(height(Some(&w)), 204.);
        w.days.clear();
        assert_eq!(height(Some(&w)), 168.);
    }
    #[test]
    fn daily_limits_stay_on_the_scale_even_when_flat() {
        let track = rect(42., 0., 133., 6.);
        for temp in [-20., 0., 20.] {
            let b = temperature_band(track, (-20., 20.), temp, temp);
            assert!(b.w == 6. && b.x >= track.x && b.right() <= track.right());
        }
        assert_eq!(temperature_band(track, (0., 0.), 0., 0.).cx(), track.cx());
        assert_eq!(temperature_band(track, (-7., 12.), -7., 12.), track);
    }
}
