#![allow(clippy::too_many_arguments)]
//! Design prototype for the House and the Map (never lands), `SIGILS_HM=1`: both drawn in light. Each place is a line
//! drawing in its mana colour that draws itself as the page opens; a path of stars links the places outside up to the
//! mist; the House is one silver outline with a lit window per room. Lantern = ready (#592); a sleeping place is
//! dotted and dim, with its level.
use super::house_map::{opens, ready, Which};
use super::*;
use coven_meta::xp::{level_of, Unlock};
use std::cell::Cell;

thread_local! {
    /// When this page opened, for the draw-in.
    static OPENED: Cell<(f64, u8)> = const { Cell::new((-1.0, 9)) };
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A polyline drawn in light up to `u` (0..1 of its length): a wide faint halo under a bright core.
fn light(pts: &[Vec2], u: f32, col: Color, a: f32, m: f32) {
    let segs: Vec<f32> = pts.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total: f32 = segs.iter().sum();
    let mut left = total * u.clamp(0.0, 1.0);
    for (w, &l) in pts.windows(2).zip(&segs) {
        if left <= 0.0 {
            break;
        }
        let e = w[0].lerp(w[1], (left / l).min(1.0));
        draw_line(w[0].x, w[0].y, e.x, e.y, 7.0 * m, fade(col, 0.12 * a));
        draw_line(w[0].x, w[0].y, e.x, e.y, 2.0 * m, fade(mix(col, WHITE, 0.55), 0.95 * a));
        left -= l;
    }
}

/// Points round an arc about `c`, from angle `a0` to `a1` (radians), `n` steps, radii (rx, ry).
fn arc(c: Vec2, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Vec<Vec2> {
    (0..=n).map(|i| c + vec2((a0 + (a1 - a0) * i as f32 / n as f32).cos() * rx, (a0 + (a1 - a0) * i as f32 / n as f32).sin() * ry)).collect()
}

/// A place's drawing as strokes about `c`, `s` per mock px.
fn strokes(name: &str, c: Vec2, s: f32) -> Vec<Vec<Vec2>> {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match name {
        // the garden: its lancet arch, a little fence, a sprout
        "garden" => {
            let mut arch = vec![p(-34.0, 30.0), p(-34.0, -6.0)];
            arch.extend(arc(p(0.0, -6.0), 34.0 * s, 44.0 * s, PI, 2.0 * PI, 16));
            arch.push(p(34.0, 30.0));
            let mut v = vec![arch, vec![p(-46.0, 30.0), p(46.0, 30.0)]];
            for x in [-26.0, -13.0, 13.0, 26.0] {
                v.push(vec![p(x, 30.0), p(x, 16.0), p(x + 2.5, 12.0)]);
            }
            v.push(vec![p(-18.0, 22.0), p(18.0, 22.0)]);
            v.push(vec![p(0.0, 30.0), p(0.0, 4.0)]);
            v.push(arc(p(-8.0, 4.0), 8.0 * s, 6.0 * s, 0.0, -PI, 8));
            v.push(arc(p(8.0, 0.0), 8.0 * s, 7.0 * s, PI, 2.0 * PI, 8));
            v
        }
        // the barn: gambrel roof, the hayloft's round window, the big X door
        "barn" => vec![
            vec![p(-38.0, 32.0), p(-38.0, -6.0), p(-26.0, -28.0), p(0.0, -40.0), p(26.0, -28.0), p(38.0, -6.0), p(38.0, 32.0), p(-38.0, 32.0)],
            arc(p(0.0, -16.0), 7.0 * s, 7.0 * s, 0.0, 2.0 * PI, 14),
            vec![p(-16.0, 32.0), p(-16.0, 4.0), p(16.0, 4.0), p(16.0, 32.0)],
            vec![p(-16.0, 4.0), p(16.0, 32.0)],
            vec![p(16.0, 4.0), p(-16.0, 32.0)],
        ],
        // the caves: a dome of rock with three crystals growing inside
        "caves" => {
            let mut dome = arc(p(0.0, 30.0), 46.0 * s, 58.0 * s, PI, 2.0 * PI, 20);
            dome.push(p(-46.0, 30.0));
            let gem = |x: f32, h: f32, w: f32| vec![p(x - w, 30.0), p(x - w, 30.0 - h * 0.7), p(x, 30.0 - h), p(x + w, 30.0 - h * 0.7), p(x + w, 30.0), p(x - w, 30.0)];
            vec![dome, gem(-14.0, 30.0, 7.0), gem(4.0, 44.0, 9.0), gem(22.0, 24.0, 6.0)]
        }
        // the kitchen: a pot over its flames
        "kitchen" => {
            let mut pot = arc(p(0.0, -2.0), 24.0 * s, 20.0 * s, 0.0, PI, 14);
            pot.insert(0, p(26.0, -4.0));
            pot.push(p(-26.0, -4.0));
            let flame = |x: f32| vec![p(x - 6.0, 30.0), p(x - 4.0, 24.0), p(x, 18.0), p(x + 4.0, 24.0), p(x + 6.0, 30.0)];
            vec![pot, vec![p(-30.0, -4.0), p(30.0, -4.0)], flame(-12.0), flame(0.0), flame(12.0), arc(p(-6.0, -20.0), 4.0 * s, 6.0 * s, 0.0, PI, 6), arc(p(8.0, -24.0), 4.0 * s, 6.0 * s, PI, 2.0 * PI, 6)]
        }
        // research: three test tubes in a rack
        "research" => {
            let tube = |x: f32, h: f32| {
                let mut t = vec![p(x - 5.0, -26.0), p(x - 5.0, 18.0 - h * 0.0)];
                t.extend(arc(p(x, 18.0), 5.0 * s, 6.0 * s, PI, 0.0, 6));
                t.push(p(x + 5.0, -26.0));
                t
            };
            vec![tube(-14.0, 0.0), tube(0.0, 0.0), tube(14.0, 0.0), vec![p(-26.0, -10.0), p(26.0, -10.0)], vec![p(-14.0, 6.0), p(-9.0, 6.0)], vec![p(-5.0, 0.0), p(5.0, 0.0)], vec![p(9.0, 10.0), p(19.0, 10.0)]]
        }
        // the shop: a purse of starshine, a star rising out of it
        "shop" => {
            let mut purse = arc(p(0.0, 12.0), 24.0 * s, 20.0 * s, -PI * 0.65, PI * 1.65, 22);
            purse.push(purse[0]);
            vec![purse, vec![p(-14.0, -6.0), p(-8.0, -12.0), p(0.0, -8.0), p(8.0, -12.0), p(14.0, -6.0)], vec![p(0.0, -30.0), p(3.0, -23.0), p(10.0, -20.0), p(3.0, -17.0), p(0.0, -10.0), p(-3.0, -17.0), p(-10.0, -20.0), p(-3.0, -23.0), p(0.0, -30.0)]]
        }
        _ => vec![],
    }
}

use std::f32::consts::PI;

/// The place's colour.
fn colour(name: &str) -> Color {
    GEMS[match name {
        "garden" => Gem::MINT,
        "barn" => Gem::SUN,
        "caves" => Gem::VIOLET,
        "kitchen" => Gem::AMBER,
        "research" => Gem::ROSE,
        "shop" => Gem::SKY,
        _ => Gem::VIOLET,
    }]
}

/// The status line under a place.
fn status(name: &str, s: &coven_meta::Save, lit: bool) -> String {
    let g = &s.garden;
    match name {
        "garden" if lit => {
            let n = (0..g.pots.len()).filter(|&i| g.pots[i].is_some() && g.bloom_in(i).is_some()).count();
            format!("{n} ready to pick")
        }
        "garden" => {
            let growing = g.pots.iter().filter(|p| p.is_some()).count();
            if growing == 0 { "plant a seed".into() } else { format!("{growing} growing") }
        }
        "kitchen" if lit => "dinner's ready".into(),
        "barn" | "caves" if lit => "ready to collect".into(),
        "shop" => "new things to light".into(),
        _ => "all quiet".into(),
    }
}

/// One place: its drawing (drawn in by `u`), its glow, name and status; returns its tap rect. `wakes`: the level it
/// sleeps until; `soon`: not built.
fn place(jw: &Jewels, name: &str, c: Vec2, sc: f32, u: f32, s: &coven_meta::Save, wakes: Option<u32>, soon: bool, now: f32, m: f32) -> Rect {
    let col = if wakes.is_some() || soon { SILVER } else { colour(name) };
    let awake = wakes.is_none() && !soon;
    let lit = awake && ready(name, s);
    let breathe = 0.85 + 0.15 * (now * 1.3 + c.x * 0.05).sin();
    if awake {
        jw.glow(c, 70.0 * sc * m, fade(col, 0.22 * breathe * u));
    }
    if lit {
        // lantern = ready: a warm lamp glow breathing over it, a lamp sparkle at its top right
        jw.glow(c - vec2(0.0, 10.0 * m), (95.0 + 8.0 * (now * 2.2).sin()) * sc * m, fade(LAMP, 0.55 * u));
    }
    let a = if awake { 1.0 } else { 0.4 };
    for (j, st) in strokes(name, c, sc * m).iter().enumerate() {
        let v = ((u - j as f32 * 0.05) / 0.7).clamp(0.0, 1.0);
        if awake {
            light(st, ease(v), col, a, m);
        } else {
            dotted(st, 5.0 * m, 1.1 * m, fade(SILVER, 0.5 * v));
        }
    }
    if lit {
        jewel::sparkle(c + vec2(46.0, -44.0) * sc * m, 12.0 * m * (0.7 + 0.3 * (now * 2.6).sin()), 0.0, LAMP);
    }
    let ty = c.y + 52.0 * sc * m;
    let t = ease((u - 0.5) / 0.4);
    text(Style::SectionLabel.px(15.0 * m).tint(fade(if awake { CREAM } else { SILVER }, t)), name, vec2(c.x, ty), 0.5);
    let line = match (wakes, soon) {
        (Some(lv), _) => format!("wakes at lv {lv}"),
        (_, true) => "soon".into(),
        _ => status(name, s, lit),
    };
    text(Style::Label.px(12.0 * m).tint(fade(if lit { LAMP } else { LABEL }, t)), &line, vec2(c.x, ty + 17.0 * m), 0.5);
    if !awake {
        icon::draw(Icon::Moon(icon::Phase::CRESCENT), c + vec2(40.0, -40.0) * sc * m, 14.0 * m, fade(MOON_GLOW, t));
    }
    Rect::new(c.x - 60.0 * sc * m, c.y - 60.0 * sc * m, 120.0 * sc * m, 140.0 * sc * m)
}

/// The House or the Map, drawn in light.
pub fn draw(which: Which, s: &coven_meta::Save, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now, level) = (k.m, get_time() as f32, s.progress.level());
    let key = which as u8;
    if OPENED.get().1 != key || get_time() - OPENED.get().0 > 1e6 {
        OPENED.set((get_time(), key));
    }
    let t = (get_time() - OPENED.get().0) as f32;
    let mut ev = None;
    let wakes = |name: &str| level_of(Unlock::Place(Box::leak(name.to_string().into_boxed_str()))).filter(|&lv| level < lv);
    let tap = |r: Rect, name: &str, awake: bool, ev: &mut Option<Event>| {
        if awake && tapped(r) {
            *ev = opens(name);
        }
    };
    match which {
        Which::Map => {
            // far off: the castle on its cloud, the moon
            // the castle, far off, in faint light: three towers on a cloud
            let cs = |x: f32, y: f32| k.p(300.0 + x, 150.0 + y);
            let cu = ease((t - 1.2) / 0.8);
            jw.glow(cs(0.0, 0.0), 60.0 * m, fade(MOON_PALE, 0.12 * cu));
            light(&[cs(-26.0, 14.0), cs(-26.0, -6.0), cs(-20.0, -16.0), cs(-14.0, -6.0), cs(-14.0, 0.0), cs(-6.0, 0.0), cs(-6.0, -14.0), cs(0.0, -28.0), cs(6.0, -14.0), cs(6.0, 0.0), cs(14.0, 0.0), cs(14.0, -6.0), cs(20.0, -16.0), cs(26.0, -6.0), cs(26.0, 14.0)], cu, PINK, 0.55, m);
            dotted(&arc(cs(0.0, 16.0), 38.0 * m, 9.0 * m, 0.0, PI, 14), 5.0 * m, 1.0 * m, fade(SILVER, 0.4 * cu));
            let spots: [(&str, Vec2, f32); 3] = [("garden", k.p(118.0, 630.0), 1.35), ("barn", k.p(275.0, 470.0), 1.25), ("caves", k.p(112.0, 318.0), 1.25)];
            // the path of stars from the garden up through each place to the mist
            let mist = k.p(230.0, 200.0);
            let way = [spots[0].1, spots[1].1, spots[2].1, mist];
            for (i, w) in way.windows(2).enumerate() {
                let n = 9;
                for j in 1..n {
                    let f = j as f32 / n as f32;
                    let mid = (w[0] + w[1]) / 2.0 + vec2(if i % 2 == 0 { -30.0 } else { 30.0 }, 0.0) * m;
                    let q = w[0].lerp(mid, f).lerp(mid.lerp(w[1], f), f);
                    let show = ease((t - 0.2 - (i as f32 * n as f32 + j as f32) * 0.03) / 0.2);
                    let tw = 0.7 + 0.3 * (now * 1.5 + (i * n + j) as f32 * 1.7).sin();
                    jw.glow(q, 9.0 * m * show, fade(MOON_PALE, 0.35 * show * tw));
                    jewel::sparkle(q, 5.5 * m * show * tw, 0.0, fade(SILVER_PALE, 0.95 * show));
                }
            }
            // the mist: places to come
            let fog = ease((t - 1.0) / 0.6);
            for (i, (dx, dy, r)) in [(-26.0, 4.0, 22.0), (0.0, -6.0, 28.0), (28.0, 4.0, 20.0)].into_iter().enumerate() {
                let c = mist + vec2(dx, dy + (now * 0.6 + i as f32).sin() * 2.0) * m;
                dotted(&arc(c, r * m, r * 0.7 * m, PI, 2.0 * PI, 14), 5.0 * m, 1.0 * m, fade(SILVER, 0.4 * fog));
            }
            text(Style::SectionLabel.px(15.0 * m).tint(fade(SILVER, 0.6 * fog)), "? ? ?", mist + vec2(0.0, 18.0 * m), 0.5);
            for (i, &(name, c, sc)) in spots.iter().enumerate() {
                let w = wakes(name);
                // its isle: a soft cloud of light under it
                let cu = ease((t - 0.1 - i as f32 * 0.25) / 0.6);
                let base = c + vec2(0.0, 34.0 * sc * m);
                for (dx, rx) in [(-34.0, 22.0), (0.0, 30.0), (34.0, 22.0)] {
                    dotted(&arc(base + vec2(dx * sc * m, 0.0), rx * sc * m, 9.0 * sc * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.45 * cu));
                }
                let r = place(jw, name, c, sc, ((t - 0.15 - i as f32 * 0.25) / 0.9).clamp(0.0, 1.0), s, w, false, now, m);
                tap(r, name, w.is_none(), &mut ev);
            }
        }
        Which::House => {
            // the house itself, one silver outline: walls, roof, chimney, two floors
            let (l, r, top, eave, floor) = (k.p(40.0, 0.0).x, k.p(350.0, 0.0).x, k.p(0.0, 108.0).y, k.p(0.0, 236.0).y, k.p(0.0, 742.0).y);
            let cx = (l + r) / 2.0;
            let shell = [vec2(l, floor), vec2(l, eave), vec2(cx, top), vec2(r, eave), vec2(r, floor), vec2(l, floor)];
            let u = ease(t / 1.1);
            light(&shell, u, SILVER, 0.9, m);
            light(&[k.p(282.0, 168.0), k.p(282.0, 128.0), k.p(312.0, 128.0), k.p(312.0, 190.0)], ease((t - 0.6) / 0.4), SILVER, 0.9, m);
            for (y, d) in [(398.0, 0.5), (570.0, 0.65)] {
                light(&[k.p(48.0, y), k.p(342.0, y)], ease((t - d) / 0.5), SILVER, 0.6, m);
            }
            // a chimney's wisp when the kitchen's fire is going
            let smoke: Vec<Vec2> = (0..12).map(|i| k.p(297.0 + (now * 1.2 + i as f32 * 0.6).sin() * 6.0, 122.0 - i as f32 * 5.0)).collect();
            dotted(&smoke, 6.0 * m, 1.6 * m, fade(SILVER_PALE, 0.35 * ease((t - 1.0) / 0.5)));
            // rooms: the attic is research, the middle floor the shop, the ground floor the kitchen
            let rooms: [(&str, Vec2, bool); 3] = [("research", k.p(195.0, 300.0), true), ("shop", k.p(195.0, 470.0), false), ("kitchen", k.p(195.0, 645.0), false)];
            for (i, &(name, c, soon)) in rooms.iter().enumerate() {
                let w = if soon { None } else { wakes(name) };
                // its window: a soft arched frame, so it reads as a room
                let wu = ease((t - 0.5 - i as f32 * 0.2) / 0.6);
                let (wl, wr, wt, wb) = (c.x - 62.0 * m, c.x + 62.0 * m, c.y - 70.0 * m, c.y + 40.0 * m);
                let mut win = vec![vec2(wl, wb), vec2(wl, wt + 30.0 * m)];
                win.extend(arc(vec2(c.x, wt + 30.0 * m), 62.0 * m, 30.0 * m, PI, 2.0 * PI, 16));
                win.extend([vec2(wr, wb), vec2(wl, wb)]);
                light(&win, wu, SILVER, 0.35, m);
                let rr = place(jw, name, c, 0.95, ((t - 0.4 - i as f32 * 0.2) / 0.9).clamp(0.0, 1.0), s, w, soon, now, m);
                if name == "shop" {
                    if tapped(rr) {
                        ev = Some(Event::OpenStats); // stands in for the shop in this prototype
                    }
                } else {
                    tap(rr, name, w.is_none() && !soon, &mut ev);
                }
            }
        }
    }
    if header(jw, &k, if which == Which::Map { "the map" } else { "the house" }, true, None) {
        ev = Some(Event::Back);
        OPENED.set((-1.0, 9));
    }
    ev
}
