//! DESIGN PROTOTYPE (design-places): the Barn's animal picker and the milk moment. `SIGILS_PLACE=barn` opens it.
//! `SIGILS_MT=t` pins the milk moment `t` s in; `SIGILS_MILK=s` starts it by itself `s` s after launch (for gif frames).
//! Animals and produce are code stand-ins until design-assets batch 1–2 land. Not for landing: gets specced into #438.
use super::*;
use crate::blockers::fan;
use crate::plants::{Plants, Stage};
use coven_meta::garden::{Bud, Crystal, Species};

thread_local! {
    static PICK: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
    static MILKED: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

#[derive(Clone, Copy, PartialEq)]
enum Beast {
    Hen,
    Cow,
    Bees,
    Sheep,
}
/// The demo barn: (who, name, made, focus minutes toward the next, minutes per item, basket, lantern lit).
const STALLS: [(Beast, &str, &str, u32, u32, u32, bool); 4] = [
    (Beast::Hen, "Pip", "egg", 9, 15, 2, true),
    (Beast::Cow, "Clover", "milk", 25, 25, 3, true),
    (Beast::Bees, "the Hums", "honey", 0, 40, 0, false),
    (Beast::Sheep, "Nimbus", "wool", 31, 50, 1, true),
];
const SUN: usize = 2;
const MILK: Color = hex(0xfffdf6);
const CAP: Color = hex(0x8cc8ff);
const WOOD: Color = hex(0x3a2140);
const STRAW: Color = hex(0xf2cf7a);
const LAMP: Color = hex(0xffd98a);

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
/// 0 → overshoot → 1 over `dur` from `t0`: things that pop in.
fn pop(t: f32, t0: f32, dur: f32) -> f32 {
    let u = ((t - t0) / dur).clamp(0.0, 1.0);
    if u <= 0.0 {
        return 0.0;
    }
    1.0 + 2.70158 * (u - 1.0).powi(3) + 1.70158 * (u - 1.0).powi(2)
}

/// Seconds into the milk moment, while it runs.
fn milk_t() -> Option<f32> {
    if let Some(t) = std::env::var("SIGILS_MT").ok().and_then(|v| v.parse::<f32>().ok()) {
        return Some(t);
    }
    if MILKED.get().is_none() {
        if let Some(s) = std::env::var("SIGILS_MILK").ok().and_then(|v| v.parse::<f64>().ok()) {
            if get_time() >= s {
                MILKED.set(Some(s));
            }
        }
    }
    let slow = std::env::var("SIGILS_MILKSLOW").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0);
    MILKED.get().map(|g| ((get_time() - g) / slow) as f32).filter(|&t| t < 5.0)
}

pub fn draw(place: &str, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    match place {
        "garden" => return garden(jw, art),
        "kitchen" => return kitchen(jw),
        "caves" => return caves(jw, art),
        _ => {}
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let t = milk_t();
    let pick = PICK.get();
    // the barn at night: warm boards rising behind the stalls, the sky above
    for i in 0..9 {
        let x = k.p(-10.0 + i as f32 * 46.0, 0.0).x;
        draw_rectangle(x, k.p(0.0, 92.0).y, 44.0 * m, 760.0 * m, fade(if i % 2 == 0 { WOOD } else { hex(0x331c3a) }, 0.55));
        draw_line(x + 44.0 * m, k.p(0.0, 92.0).y, x + 44.0 * m, k.p(0.0, 844.0).y, 1.0 * m, fade(FRAME, 0.5));
    }
    rafters(&k, now);
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("the barn", k.p(195.0, 56.0), 26.0 * m, 0.5);
    crate::icons::sigil_icon(jw, crate::icons::Icon::Moves, k.p(322.0, 45.0), 30.0 * m);
    text_in(BODY, "7", k.p(352.0, 45.0).x, k.p(0.0, 52.0).y, 20.0 * m, SV);

    // the chosen animal's stall, big; the row of lockets under it is the picker
    let s = STALLS[pick];
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stall(jw, &k, big, &s, true, 1.0, t.filter(|_| pick == 1), now);
    picker(jw, &k, pick, t.is_some(), now);
    let pantry = k.p(330.0, 762.0);
    let label = if s.5 > 0 { format!("collect {}", s.2) } else { format!("light {}'s lantern", s.1) };
    let rib = k.r(28.0, 736.0, 236.0, 52.0);
    if t.is_none() {
        ribbon_btn(jw, rib, &label, 17.0, m, now, true);
        if tapped(rib) && pick == 1 {
            MILKED.set(Some(get_time()));
        }
    }
    pantry_jar(jw, &k, pantry, t, now);
    if let (Some(t), 1) = (t, pick) {
        moment(jw, &k, big, pantry, t, now);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}

/// The picker: a row of round lockets, one per animal (its face, its ring of focus minutes, a dot when its basket is
/// full), then sleeping slots ("lv 27"), then the open barn door that arrivals walk in through. Scrolls past 5.
#[allow(clippy::needless_range_loop)]
fn picker(jw: &Jewels, k: &Mock, pick: usize, busy: bool, now: f32) {
    let m = k.m;
    let y = 648.0;
    let slots = STALLS.len() + 1;
    for i in 0..=slots {
        let c = k.p(46.0 + i as f32 * 74.0, y);
        let chosen = i == pick;
        let r = if chosen { 31.0 } else { 27.0 } * m;
        let c = c - vec2(0.0, if chosen { (4.0 + 1.5 * (now * 2.2).sin()) * m } else { 0.0 });
        if i < STALLS.len() {
            let (who, name, _, mins, need, basket, lit) = STALLS[i];
            locket(jw, c, r, m, 1.0, Some(if chosen { ROSE } else if lit { LAMP } else { DIM_VIOLET }), chosen);
            beast(who, c + vec2(0.0, r * 0.62), r * 1.25, 0.0, 1.0, now);
            let f = if lit { mins as f32 / need as f32 } else { 0.0 };
            for d in 0..16 {
                let p = c + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + d as f32 * TAU / 16.0) * (r + 7.0 * m);
                let on = (d as f32 + 0.5) / 16.0 <= f;
                draw_circle(p.x, p.y, if on { 1.9 } else { 1.1 } * m, if on { GEMS[SUN] } else { fade(DIM_VIOLET, 0.8) });
            }
            if basket >= 3 {
                let d = c + vec2(r * 0.78, -r * 0.78);
                jw.glow(d, 12.0 * m, fade(ROSE, 0.7));
                draw_circle(d.x, d.y, 6.5 * m, hex(0xe0609c));
                jewel::sparkle(d, 6.0 * m * (0.6 + 0.4 * (now * 3.0).sin()), 0.0, WHITE);
            }
            text_a(BODY, name, c.x, c.y + r + 24.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
            if !busy && tapped(round_hit(c, r + 8.0 * m)) {
                PICK.set(i);
            }
        } else if i == STALLS.len() {
            locket(jw, c, r, m, 0.6, None, false);
            draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.9));
            draw_circle(c.x - 4.0 * m, c.y - 3.0 * m, 9.0 * m, fade(SILVER_PALE, 0.55));
            draw_circle(c.x + 1.0 * m, c.y - 6.0 * m, 8.0 * m, fade(NIGHT_FACE, 1.0));
            text_a(BODY, "lv 27", c.x, c.y + r + 24.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
        } else {
            door(jw, k, c, r, now);
        }
    }
}

/// The barn door at the end of the row, ajar on a moonlit meadow path: where a new animal walks in from (#448).
fn door(jw: &Jewels, k: &Mock, c: Vec2, r: f32, now: f32) {
    let m = k.m;
    let rect = Rect::new(c.x - r * 0.8, c.y - r * 1.1, r * 1.6, r * 2.1);
    let pts = lancet_pts(rect);
    jw.glow(c, r * 1.6, fade(hex(0xbfd8ff), 0.35));
    fan(rect.center(), &pts, hex(0x2e4a7a));
    draw_ellipse(c.x, rect.bottom() - 6.0 * m, r * 0.7, 7.0 * m, 0.0, hex(0x6fae7c));
    draw_triangle(vec2(c.x - 5.0 * m, rect.bottom()), vec2(c.x + 5.0 * m, rect.bottom()), vec2(c.x, rect.bottom() - 18.0 * m), fade(hex(0xe9e0c8), 0.8));
    draw_circle(c.x + 8.0 * m, rect.y + 16.0 * m, 5.0 * m, hex(0xfff6c8));
    for i in 0..pts.len() - 1 {
        draw_line(pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y, 2.0 * m, SILVER_PALE);
    }
    // the open leaf, swinging a touch
    let sw = 0.55 + 0.05 * (now * 0.8).sin();
    let x0 = rect.x;
    let pl = [vec2(x0, rect.y + rect.h * 0.3), vec2(x0 - rect.w * sw, rect.y + rect.h * 0.36), vec2(x0 - rect.w * sw, rect.bottom() + 4.0 * m), vec2(x0, rect.bottom())];
    draw_triangle(pl[0], pl[1], pl[2], hex(0xb5525a));
    draw_triangle(pl[0], pl[2], pl[3], hex(0xb5525a));
    draw_line(pl[0].x, pl[0].y, pl[2].x, pl[2].y, 1.5 * m, FRAME);
    draw_line(pl[1].x, pl[1].y, pl[3].x, pl[3].y, 1.5 * m, FRAME);
    text_a(BODY, "meadow", c.x, c.y + r + 24.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
}

/// Rafters and a string of tiny lights across the top, swaying a hair.
fn rafters(k: &Mock, now: f32) {
    let m = k.m;
    draw_rectangle(k.p(0.0, 86.0).x - 20.0 * m, k.p(0.0, 86.0).y, 430.0 * m, 9.0 * m, hex(0x2a1633));
    for i in 0..13 {
        let x = 12.0 + i as f32 * 31.0;
        let y = 92.0 + 7.0 * ((i as f32 / 12.0) * std::f32::consts::PI).sin() + (now * 0.9 + i as f32).sin() * 0.6;
        let tw = 0.6 + 0.4 * (now * 2.2 + i as f32 * 1.7).sin();
        let p = k.p(x, y);
        draw_circle(p.x, p.y, 7.0 * m, fade(LAMP, 0.12 * tw));
        draw_circle(p.x, p.y, 2.2 * m, fade(LAMP, 0.7 + 0.3 * tw));
    }
}

/// One stall: a lancet arch of night wood with straw, its lantern and focus ring at the apex, the animal, its basket.
/// Returns whether it was tapped.
#[allow(clippy::too_many_arguments)]
fn stall(jw: &Jewels, k: &Mock, r: Rect, s: &(Beast, &str, &str, u32, u32, u32, bool), chosen: bool, a: f32, t: Option<f32>, now: f32) -> bool {
    let m = k.m;
    let sc = r.w / (160.0 * m); // the hero grows; everything inside follows
    let (who, name, made, mins, need, basket, lit) = *s;
    let lift = if chosen && t.is_none() { (3.0 + 1.5 * (now * 2.2).sin()) * m } else { 0.0 };
    let r = Rect::new(r.x, r.y - lift, r.w, r.h);
    let pts = lancet_pts(r);
    if chosen {
        jw.glow(r.center(), r.w * 0.95, fade(if lit { LAMP } else { ROSE }, 0.32 * a));
    }
    fan(r.center(), &pts, fade(hex(0x24123a), a));
    let lamp_glow = if lit { 1.0 } else { 0.0 };
    jw.glow(vec2(r.center().x, r.y + 52.0 * m * sc), 90.0 * m * sc, fade(LAMP, 0.28 * lamp_glow * a));
    // straw floor and a couple of loose strands
    draw_ellipse(r.center().x, r.bottom() - 20.0 * m * sc, r.w * 0.46, 18.0 * m * sc, 0.0, fade(mix(STRAW, WOOD, 0.35), a));
    for j in 0..7 {
        let x = r.x + r.w * (0.12 + 0.12 * j as f32);
        let y = r.bottom() - (14.0 + 10.0 * jewel::hash(41, j)) * m * sc;
        draw_line(x, y, x + 9.0 * m * sc, y - 4.0 * m * sc, 1.4 * m * sc, fade(STRAW, 0.7 * a));
    }
    // the frame: silver lancet with star dots, rose when chosen
    let edge = if chosen { hex(0xffb3cf) } else { SILVER_PALE };
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_line(p.x, p.y, q.x, q.y, 6.0 * m * sc, fade(FRAME, a));
        draw_line(p.x, p.y, q.x, q.y, 2.4 * m * sc, fade(edge, a));
    }
    for i in (0..pts.len()).step_by(4) {
        let tw = 0.5 + 0.5 * (now * 1.9 + i as f32 * 1.3).sin();
        draw_circle(pts[i].x, pts[i].y, (1.4 + tw) * m * sc, fade(WHITE, (0.5 + 0.5 * tw) * a));
    }
    // the lantern on its chain, its ring of focus minutes round it
    let lc = vec2(r.center().x, r.y + 56.0 * m * sc);
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.35) / 0.6).abs()).max(0.0));
    draw_line(lc.x, r.y + 18.0 * m * sc, lc.x, lc.y - 12.0 * m * sc, 1.5 * m * sc, fade(SILVER_DEEP, a));
    let ring_r = 20.0 * m * sc;
    let fill = if t.is_some_and(|t| t > 2.9) { ease((t.unwrap() - 2.9) / 0.6) * 0.0 } else { mins as f32 / need as f32 };
    let dots = 20;
    for i in 0..dots {
        let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * TAU / dots as f32;
        let p = lc + Vec2::from_angle(ang) * ring_r;
        let on = (i as f32 + 0.5) / dots as f32 <= fill;
        draw_circle(p.x, p.y, if on { 2.0 } else { 1.2 } * m * sc, fade(if on { GEMS[SUN] } else { DIM_VIOLET }, a));
    }
    if fill >= 1.0 {
        jewel::sparkle(lc + vec2(ring_r * 0.75, -ring_r * 0.75), 6.0 * m * sc * (0.6 + 0.4 * (now * 3.0).sin()), 0.0, fade(WHITE, a));
    }
    let body = Rect::new(lc.x - 9.0 * m * sc, lc.y - 11.0 * m * sc, 18.0 * m * sc, 22.0 * m * sc);
    if lit {
        jw.glow(lc, (26.0 + 30.0 * flare) * m * sc, fade(LAMP, (0.7 + 0.3 * flare) * a));
    }
    draw_rectangle(body.x, body.y, body.w, body.h, fade(if lit { mix(LAMP, WHITE, 0.3 * flare) } else { hex(0x3b2d5c) }, a));
    draw_rectangle_lines(body.x, body.y, body.w, body.h, 1.6 * m * sc, fade(FRAME, a));
    draw_rectangle(body.x - 2.0 * m * sc, body.y - 4.0 * m * sc, body.w + 4.0 * m * sc, 4.0 * m * sc, fade(SILVER_DEEP, a));
    // the animal
    let (squash, hop) = t.map_or((0.0, 0.0), |t| {
        let sq = (1.0 - ((t - 0.5) / 0.2).abs()).max(0.0) * 0.08 - (1.0 - ((t - 0.78) / 0.12).abs()).max(0.0) * 0.05;
        let hop = ((t - 0.75) / 0.45).clamp(0.0, 1.0);
        let hop2 = ((t - 1.25) / 0.35).clamp(0.0, 1.0);
        (sq, (hop * std::f32::consts::PI).sin() * 16.0 + (hop2 * std::f32::consts::PI).sin() * 8.0)
    });
    let idle = (now * 1.6 + r.x * 0.01).sin() * 0.012;
    beast(who, vec2(r.center().x - 8.0 * m * sc, r.bottom() - 22.0 * m * sc - hop * m * sc), 92.0 * m * sc, squash + idle, a, now);
    // the basket, front right, its produce peeking out (the hero's bottles leave it during the moment)
    let bc = vec2(r.right() - 34.0 * m * sc, r.bottom() - 18.0 * m * sc);
    let shown = t.map_or(basket, |t| (0..basket).filter(|&j| t < 0.7 + 0.25 * j as f32).count() as u32);
    for j in 0..shown {
        let p = bc + vec2((j as f32 - (shown as f32 - 1.0) / 2.0) * 11.0 * m * sc, -16.0 * m * sc);
        produce(who, p, 15.0 * m * sc, a);
    }
    draw_ellipse(bc.x, bc.y - 4.0 * m * sc, 22.0 * m * sc, 12.0 * m * sc, 0.0, fade(hex(0xd9a66a), a));
    draw_ellipse_lines(bc.x, bc.y - 4.0 * m * sc, 22.0 * m * sc, 12.0 * m * sc, 0.0, 1.5 * m * sc, fade(FRAME, a));
    for j in 0..4 {
        let y = bc.y - (9.0 - 4.0 * j as f32) * m * sc;
        draw_line(bc.x - 18.0 * m * sc, y, bc.x + 18.0 * m * sc, y, 1.0 * m * sc, fade(hex(0xa8743e), a));
    }
    if basket >= 3 && t.is_none() {
        tag(jw, bc + vec2(-4.0 * m, -40.0 * m * sc), "full", m, a, now);
    }
    // name and the one short line under the arch
    if t.is_none() {
        text_a(BODY, name, r.center().x, r.bottom() + 22.0 * m, 16.0 * m, fade(SV, a), 0.5);
        let line = if !lit { "lantern's out".to_string() } else if basket >= 3 { format!("{made} waiting") } else { format!("{made} in {} min", need - mins) };
        text_a(BODY, &line, r.center().x, r.bottom() + 40.0 * m, 12.0 * m, fade(LBL, a * 0.85), 0.5);
    }
    t.is_none() && tapped(r)
}

/// A little pink tag with a sparkle: "full".
fn tag(jw: &Jewels, c: Vec2, s: &str, m: f32, a: f32, now: f32) {
    let bob = c + vec2(0.0, (now * 2.4).sin() * 2.0 * m);
    let w = text_w(BODY, s, 12.0 * m) + 16.0 * m;
    jw.glow(bob, 24.0 * m, fade(ROSE, 0.5 * a));
    rrect_fill(Rect::new(bob.x - w / 2.0, bob.y - 10.0 * m, w, 20.0 * m), 10.0 * m, |_| fade(hex(0xe0609c), a));
    text_a(BODY, s, bob.x, bob.y + 4.5 * m, 12.0 * m, fade(WHITE, a), 0.5);
    jewel::sparkle(bob + vec2(w / 2.0, -9.0 * m), 6.0 * m * (0.6 + 0.4 * (now * 3.1).sin()), 0.0, fade(WHITE, a));
}

/// A stand-in animal standing on `foot`, `h` tall. `squash` > 0 squashes (anticipation), < 0 stretches.
fn beast(who: Beast, foot: Vec2, h: f32, squash: f32, a: f32, now: f32) {
    let (sx, sy) = (1.0 + squash, 1.0 - squash);
    let p = |x: f32, y: f32| foot + vec2(x * h * sx, -y * h * sy);
    let ol = fade(FRAME, a);
    let blob = |c: Vec2, rx: f32, ry: f32, col: Color| {
        draw_ellipse(c.x, c.y, rx * h * sx + 2.0, ry * h * sy + 2.0, 0.0, ol);
        draw_ellipse(c.x, c.y, rx * h * sx, ry * h * sy, 0.0, fade(col, a));
    };
    let face = |c: Vec2, s: f32| {
        let blink = if (now * 0.31 + c.x * 0.001).fract() < 0.04 { 0.2 } else { 1.0 };
        for dx in [-0.09, 0.09] {
            draw_ellipse(c.x + dx * h * s, c.y, 0.022 * h * s, 0.03 * h * s * blink, 0.0, ol);
            draw_circle(c.x + dx * h * s + 0.006 * h, c.y - 0.01 * h * s, 0.007 * h * s, fade(WHITE, a * blink));
            draw_ellipse(c.x + dx * h * s * 1.45, c.y + 0.05 * h * s, 0.035 * h * s, 0.018 * h * s, 0.0, fade(hex(0xff9fc0), 0.8 * a));
        }
    };
    match who {
        Beast::Cow => {
            for dx in [-0.22, -0.08, 0.1, 0.24] {
                blob(p(dx, 0.06), 0.045, 0.07, hex(0xf6f1ff));
            }
            blob(p(0.0, 0.3), 0.36, 0.24, hex(0xfbf8ff));
            blob(p(0.12, 0.36), 0.1, 0.08, hex(0x4a3a5c));
            blob(p(-0.2, 0.24), 0.07, 0.06, hex(0x4a3a5c));
            for dx in [-0.17, 0.17] {
                draw_triangle(p(-0.02 + dx, 0.82), p(0.04 + dx, 0.82), p(0.01 + dx * 1.15, 0.95), fade(hex(0xf0d98e), a));
            }
            blob(p(0.0, 0.66), 0.25, 0.2, hex(0xfbf8ff));
            blob(p(0.0, 0.54), 0.15, 0.08, hex(0xffbfd2));
            face(p(0.0, 0.7), 1.1);
            draw_circle(p(-0.05, 0.54).x, p(0.0, 0.54).y, 0.014 * h, ol);
            draw_circle(p(0.05, 0.54).x, p(0.0, 0.54).y, 0.014 * h, ol);
        }
        Beast::Hen => {
            blob(p(0.0, 0.3), 0.28, 0.28, hex(0xfffaf0));
            blob(p(0.2, 0.36), 0.1, 0.08, hex(0xf3e6d6));
            draw_triangle(p(-0.05, 0.6), p(0.05, 0.6), p(0.0, 0.7), fade(hex(0xff6b7d), a));
            draw_triangle(p(-0.03, 0.34), p(0.03, 0.34), p(0.0, 0.26), fade(hex(0xffb347), a));
            face(p(0.0, 0.4), 0.9);
        }
        Beast::Sheep => {
            for (dx, dy, r) in [(-0.2, 0.32, 0.15), (0.0, 0.42, 0.18), (0.2, 0.32, 0.15), (-0.1, 0.2, 0.15), (0.12, 0.2, 0.15)] {
                blob(p(dx, dy), r, r, hex(0xf7f5ff));
            }
            blob(p(0.0, 0.34), 0.14, 0.13, hex(0xb8a8e8));
            face(p(0.0, 0.34), 0.8);
        }
        Beast::Bees => {
            for (i, w) in [0.2, 0.27, 0.3, 0.3].iter().enumerate() {
                blob(p(0.0, 0.62 - i as f32 * 0.14), *w, 0.08, hex(0xf2c46a));
            }
            blob(p(0.0, 0.12), 0.06, 0.06, hex(0x5a3a3a));
            for i in 0..3 {
                let ang = now * (1.2 + 0.3 * i as f32) + i as f32 * 2.1;
                let q = p(0.0, 0.5) + vec2(ang.cos() * 0.4 * h, ang.sin() * 0.18 * h);
                draw_ellipse(q.x, q.y - 0.035 * h, 0.03 * h, 0.02 * h, 0.0, fade(hex(0xe6f4ff), 0.8 * a));
                draw_ellipse(q.x, q.y, 0.04 * h, 0.03 * h, 0.0, fade(hex(0xffd84a), a));
            }
        }
    }
}

/// A stand-in piece of produce centred on `c`, `w` wide.
fn produce(who: Beast, c: Vec2, w: f32, a: f32) {
    let ol = fade(FRAME, a);
    match who {
        Beast::Cow => bottle(c, w, a, 0.0),
        Beast::Hen => {
            draw_ellipse(c.x, c.y, w * 0.42 + 1.5, w * 0.55 + 1.5, 0.0, ol);
            draw_ellipse(c.x, c.y, w * 0.42, w * 0.55, 0.0, fade(hex(0xfff4e0), a));
        }
        Beast::Sheep => {
            draw_circle(c.x, c.y, w * 0.5 + 1.5, ol);
            draw_circle(c.x, c.y, w * 0.5, fade(hex(0xe9e2ff), a));
            draw_arc(c.x, c.y, 16, w * 0.3, 200.0, 1.2, 140.0, fade(hex(0xb7a6e8), a));
        }
        Beast::Bees => {
            draw_rectangle(c.x - w * 0.4, c.y - w * 0.4, w * 0.8, w * 0.8, fade(GEMS[SUN], a));
            draw_rectangle_lines(c.x - w * 0.4, c.y - w * 0.4, w * 0.8, w * 0.8, 1.5, ol);
        }
    }
}

/// A milk bottle centred on `c`, `w` wide, tipped `tilt` radians-ish (sheared).
fn bottle(c: Vec2, w: f32, a: f32, tilt: f32) {
    let h = w * 1.5;
    let ol = fade(FRAME, a);
    let sh = |p: Vec2| vec2(p.x + (c.y - p.y) * tilt, p.y);
    let body = [vec2(c.x - w / 2.0, c.y - h * 0.2), vec2(c.x + w / 2.0, c.y - h * 0.2), vec2(c.x + w / 2.0, c.y + h / 2.0), vec2(c.x - w / 2.0, c.y + h / 2.0)].map(sh);
    let neck = [vec2(c.x - w * 0.28, c.y - h / 2.0), vec2(c.x + w * 0.28, c.y - h / 2.0), vec2(c.x + w / 2.0, c.y - h * 0.2), vec2(c.x - w / 2.0, c.y - h * 0.2)].map(sh);
    for q in [body, neck] {
        let grow = |p: Vec2| c + (p - c) * 1.0 + (p - c).normalize_or_zero() * 1.6;
        draw_triangle(grow(q[0]), grow(q[1]), grow(q[2]), ol);
        draw_triangle(grow(q[0]), grow(q[2]), grow(q[3]), ol);
    }
    for q in [body, neck] {
        draw_triangle(q[0], q[1], q[2], fade(MILK, a));
        draw_triangle(q[0], q[2], q[3], fade(MILK, a));
    }
    let cap = sh(vec2(c.x, c.y - h / 2.0));
    draw_rectangle(cap.x - w * 0.32, cap.y - w * 0.22, w * 0.64, w * 0.24, fade(CAP, a));
    let shine = sh(vec2(c.x - w * 0.28, c.y));
    draw_line(shine.x, shine.y - h * 0.15, shine.x, shine.y + h * 0.3, w * 0.09, fade(WHITE, 0.9 * a));
    // a little heart on the label
    let hc = sh(vec2(c.x + w * 0.05, c.y + h * 0.18));
    let r = w * 0.12;
    draw_circle(hc.x - r * 0.55, hc.y - r * 0.2, r * 0.62, fade(hex(0xff8fbb), a));
    draw_circle(hc.x + r * 0.55, hc.y - r * 0.2, r * 0.62, fade(hex(0xff8fbb), a));
    draw_triangle(hc + vec2(-r * 1.12, 0.0), hc + vec2(r * 1.12, 0.0), hc + vec2(0.0, r * 1.15), fade(hex(0xff8fbb), a));
}

/// The pantry: a round locket at the bottom holding a milk bottle, that gulps each bottle that lands and counts it.
fn pantry_jar(jw: &Jewels, k: &Mock, c: Vec2, t: Option<f32>, now: f32) {
    let m = k.m;
    let landed = t.map_or(0, |t| (0..3u32).filter(|&j| t >= land(j)).count());
    let gulp = t.map_or(0.0, |t| (0..3u32).map(|j| (1.0 - ((t - land(j)) / 0.18).abs()).max(0.0) * if t >= land(j) - 0.18 { 1.0 } else { 0.0 }).fold(0.0, f32::max));
    let r = (26.0 + 5.0 * gulp) * m;
    locket(jw, c, r, m, 1.0, Some(if t.is_some() { MILK } else { LAVENDER }), true);
    bottle(c + vec2(0.0, 2.0 * m), 15.0 * m * (1.0 + 0.15 * gulp), 1.0, 0.0);
    let n = 4 + landed;
    text_a(BODY, &format!("pantry · {n} milk"), c.x, c.y + r + 22.0 * m, 13.0 * m, LBL, 0.5);
    if let Some(t) = t {
        for j in 0..3 {
            let u = (t - land(j)) / 0.7;
            if (0.0..1.0).contains(&u) {
                text_a(BODY, "+1", c.x + 34.0 * m, c.y - (10.0 + 30.0 * u) * m, 16.0 * m, fade(hex(0xfff2b0), 1.0 - u), 0.5);
                for i in 0..10 {
                    let q = c + Vec2::from_angle(i as f32 * TAU / 10.0 + j as f32) * (r + 30.0 * m * ease(u));
                    jewel::sparkle(q, 6.0 * m * (1.0 - u), now * 120.0, fade(WHITE, 1.0 - u));
                }
            }
        }
    }
}

/// When bottle `j` lands in the pantry.
fn land(j: u32) -> f32 {
    2.25 + 0.17 * j as f32
}

/// The milk moment over the hero stall `r`: each bottle pops out of the basket with a splash, bobs, then sails
/// up across the sky into the pantry, leaving a little milky way of stars that lingers and fades.
fn moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, t: f32, now: f32) {
    let m = k.m;
    let sc = r.w / (160.0 * m);
    let bc = vec2(r.right() - 34.0 * m * sc, r.bottom() - 34.0 * m * sc);
    // a happy note over her head at the squash, and hearts at the hop
    if (0.45..1.4).contains(&t) {
        let u = (t - 0.45) / 0.95;
        let p = vec2(r.center().x - 50.0 * m, r.y + r.h * 0.42 - 30.0 * m * u);
        text_a(DECO, "♪", p.x, p.y, 26.0 * m, fade(hex(0xfff2b0), (1.0 - u) * ease(u * 6.0)), 0.5);
    }
    if (0.85..1.9).contains(&t) {
        let u = (t - 0.85) / 1.05;
        for i in 0..5 {
            let ang = -2.3 + i as f32 * 0.4;
            let q = vec2(r.center().x - 8.0 * m, r.y + r.h * 0.5) + Vec2::from_angle(ang) * (30.0 + 70.0 * ease(u)) * m;
            heart(q, (7.0 - 2.0 * u) * m, fade(hex(0xff8fbb), 1.0 - u));
        }
    }
    for j in 0..3 {
        let t0 = 0.7 + 0.25 * j as f32;
        if t < t0 {
            continue;
        }
        let rest = bc + vec2((j as f32 - 1.0) * 40.0 * m, -70.0 * m - 6.0 * (j == 1) as u32 as f32 * m);
        let s = pop(t, t0, 0.35);
        // the splash crown as it pops: milk droplets arcing out and falling
        let su = (t - t0) / 0.6;
        if su < 1.0 {
            for i in 0..9 {
                let ang = -std::f32::consts::PI * (0.1 + 0.8 * i as f32 / 8.0);
                let v = Vec2::from_angle(ang) * (60.0 + 30.0 * jewel::hash(77, i + j * 9)) * m;
                let q = bc + v * su + vec2(0.0, 140.0 * m * su * su);
                draw_circle(q.x, q.y, (3.6 - 2.4 * su) * m, fade(MILK, 1.0 - su));
            }
            draw_circle_lines(bc.x, bc.y, 40.0 * m * ease(su), 2.0 * m * (1.0 - su), fade(MILK, 0.8 * (1.0 - su)));
        }
        // its flight: 1.5 s on, staggered, an arc over the top into the pantry
        let f0 = 1.5 + 0.17 * j as f32;
        let fu = ((t - f0) / (land(j) - f0)).clamp(0.0, 1.0);
        let path = |u: f32| {
            let e = ease(u);
            let ctrl = vec2(k.p(120.0 + 60.0 * j as f32, 0.0).x, k.p(0.0, -60.0).y);
            rest * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
        };
        // the milky way it leaves: stars sown along the path, each fading 1.3 s after the bottle passed it
        for i in 0..64 {
            let u = i as f32 / 64.0;
            let passed = f0 + u * (land(j) - f0);
            let age = t - passed;
            if age < 0.0 || age > 2.4 {
                continue;
            }
            let off = vec2(jewel::hash(90 + j, i) - 0.5, jewel::hash(95 + j, i) - 0.5) * 30.0 * m;
            let q = path(u) + off;
            let al = (1.0 - age / 2.4) * (0.6 + 0.4 * (now * 6.0 + i as f32).sin());
            draw_circle(q.x, q.y, 11.0 * m, fade(MILK, 0.16 * al));
            if i % 3 == 0 {
                jewel::sparkle(q, 8.0 * m * al, 0.0, fade(WHITE, al));
            } else {
                draw_circle(q.x, q.y, 2.0 * m, fade(WHITE, al));
            }
        }
        if t >= land(j) {
            continue;
        }
        let bob = if fu <= 0.0 { (t * 5.0 + j as f32).sin() * 3.0 * m } else { 0.0 };
        let p = path(fu) + vec2(0.0, bob);
        let w = 26.0 * m * sc.min(1.4) * s * (1.0 - 0.45 * ease(fu));
        let tilt = if fu > 0.0 { (fu * std::f32::consts::PI * 2.0).sin() * 0.25 } else { (t * 4.0 + j as f32).sin() * 0.08 };
        jw.glow(p, w * 2.0, fade(MILK, 0.45));
        bottle(p, w, 1.0, tilt);
        if fu <= 0.0 && s > 0.9 {
            jewel::sparkle(p + vec2(w * 0.6, -w * 0.8), 7.0 * m * (0.6 + 0.4 * (now * 4.0 + j as f32).sin()), 0.0, WHITE);
        }
    }
}

fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.55, c.y - r * 0.2, r * 0.62, col);
    draw_circle(c.x + r * 0.55, c.y - r * 0.2, r * 0.62, col);
    draw_triangle(c + vec2(-r * 1.12, 0.0), c + vec2(r * 1.12, 0.0), c + vec2(0.0, r * 1.15), col);
}

// ---- the same place shape for Garden, Kitchen and Caves: header, the chosen slot big in an arch, a picker row of
// lockets (slots, sleeping slots, then the row's end), a ribbon, and the place's store locket bottom right.

/// What one picker locket shows.
enum Slot<'a> {
    Live(&'a str, f32, bool, &'a dyn Fn(Vec2, f32)), // name, ring fill, ready dot, its picture
    Sleep(&'a str),                                // "lv 12"
    End(&'a str, &'a dyn Fn(Vec2, f32)),           // the row's end: seed tin, recipe book
}

fn header(jw: &Jewels, k: &Mock, title: &str, icon: crate::icons::Icon, n: u32) -> bool {
    let m = k.m;
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading(title, k.p(195.0, 56.0), 26.0 * m, 0.5);
    crate::icons::sigil_icon(jw, icon, k.p(322.0, 45.0), 30.0 * m);
    text_in(BODY, &n.to_string(), k.p(352.0, 45.0).x, k.p(0.0, 52.0).y, 20.0 * m, SV);
    tapped(round_hit(back, 30.0 * m))
}

/// The hero arch: its fill (`inside`, a vertical gradient top→bottom) and the silver-and-rose lancet frame with star dots.
fn arch(jw: &Jewels, k: &Mock, r: Rect, top: Color, bot: Color, glow: Color, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    jw.glow(r.center(), r.w * 0.95, fade(glow, 0.3));
    let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, mix(top, bot, ((p.y - r.y) / r.h).clamp(0.0, 1.0)));
    let c = r.center();
    let mut vertices = vec![v(c)];
    vertices.extend(pts.iter().map(|&p| v(p)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_line(p.x, p.y, q.x, q.y, 6.0 * m, FRAME);
        draw_line(p.x, p.y, q.x, q.y, 2.4 * m, hex(0xffb3cf));
    }
    for i in (0..pts.len()).step_by(4) {
        let tw = 0.5 + 0.5 * (now * 1.9 + i as f32 * 1.3).sin();
        draw_circle(pts[i].x, pts[i].y, (1.4 + tw) * m, fade(WHITE, 0.5 + 0.5 * tw));
    }
}

/// Stars inside an arch's sky.
fn sky_stars(r: Rect, m: f32, now: f32, seed: u32) {
    for i in 0..14 {
        let p = r.point() + vec2(r.w * (0.15 + 0.7 * jewel::hash(seed, i)), r.h * (0.12 + 0.4 * jewel::hash(seed + 1, i)));
        let tw = 0.5 + 0.5 * (now * 1.7 + i as f32 * 2.1).sin();
        draw_circle(p.x, p.y, (0.7 + 0.8 * tw) * m, fade(WHITE, 0.3 + 0.5 * tw));
    }
}

fn row(jw: &Jewels, k: &Mock, slots: &[Slot], pick: usize, ring: Color, now: f32) -> Option<usize> {
    let m = k.m;
    let mut hit = None;
    for (i, s) in slots.iter().enumerate() {
        let chosen = i == pick;
        let c = k.p(46.0 + i as f32 * 74.0, 648.0) - vec2(0.0, if chosen { (4.0 + 1.5 * (now * 2.2).sin()) * m } else { 0.0 });
        let r = if chosen { 31.0 } else { 27.0 } * m;
        match s {
            Slot::Live(name, f, ready, pic) => {
                locket(jw, c, r, m, 1.0, Some(if chosen { ROSE } else { ring }), chosen);
                pic(c, r);
                for d in 0..16 {
                    let p = c + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + d as f32 * TAU / 16.0) * (r + 7.0 * m);
                    let on = (d as f32 + 0.5) / 16.0 <= *f;
                    draw_circle(p.x, p.y, if on { 1.9 } else { 1.1 } * m, if on { ring } else { fade(DIM_VIOLET, 0.8) });
                }
                if *ready {
                    let d = c + vec2(r * 0.78, -r * 0.78);
                    jw.glow(d, 12.0 * m, fade(ROSE, 0.7));
                    draw_circle(d.x, d.y, 6.5 * m, hex(0xe0609c));
                    jewel::sparkle(d, 6.0 * m * (0.6 + 0.4 * (now * 3.0).sin()), 0.0, WHITE);
                }
                text_a(BODY, name, c.x, c.y + r + 24.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
            }
            Slot::Sleep(lv) => {
                locket(jw, c, r, m, 0.6, None, false);
                draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.9));
                draw_circle(c.x - 4.0 * m, c.y - 3.0 * m, 9.0 * m, fade(SILVER_PALE, 0.55));
                draw_circle(c.x + 1.0 * m, c.y - 6.0 * m, 8.0 * m, NIGHT_FACE);
                text_a(BODY, lv, c.x, c.y + r + 24.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
            }
            Slot::End(name, pic) => {
                jw.glow(c, r * 1.5, fade(CREAM, 0.25));
                pic(c, r);
                text_a(BODY, name, c.x, c.y + r + 24.0 * m, 12.5 * m, LBL, 0.5);
            }
        }
        if tapped(round_hit(c, r + 8.0 * m)) {
            hit = Some(i);
        }
    }
    hit
}

/// A labelled dashed picture slot (design/ui/README.md: "Picture slots ... mark where art goes"), for art not made yet.
fn slot_box(r: Rect, label: &str, m: f32) {
    let col = fade(hex(0xffd0e3), 0.75);
    let dash = |a: Vec2, b: Vec2| {
        let n = (a.distance(b) / (8.0 * m)) as usize;
        for i in (0..n).step_by(2) {
            let (p, q) = (a.lerp(b, i as f32 / n as f32), a.lerp(b, ((i + 1) as f32 / n as f32).min(1.0)));
            draw_line(p.x, p.y, q.x, q.y, 1.6 * m, col);
        }
    };
    let (a, b, c, d) = (r.point(), vec2(r.right(), r.y), vec2(r.right(), r.bottom()), vec2(r.x, r.bottom()));
    draw_rectangle(r.x, r.y, r.w, r.h, fade(hex(0xffd0e3), 0.06));
    dash(a, b);
    dash(b, c);
    dash(c, d);
    dash(d, a);
    for (i, line) in label.split('|').enumerate() {
        text_a(BODY, line, r.center().x, r.center().y + (i as f32 * 15.0 + 4.0) * m, 11.5 * m, col, 0.5);
    }
}

fn store(jw: &Jewels, k: &Mock, label: &str, pic: &dyn Fn(Vec2, f32), now: f32) -> bool {
    let m = k.m;
    let c = k.p(330.0, 762.0);
    let r = 26.0 * m;
    locket(jw, c, r, m, 1.0, Some(LAVENDER), true);
    pic(c, r);
    text_a(BODY, label, c.x, c.y + r + 22.0 * m, 13.0 * m, LBL, 0.5);
    let _ = now;
    tapped(round_hit(c, r + 8.0 * m))
}

fn wood_back(k: &Mock, a: Color, b: Color) {
    let m = k.m;
    for i in 0..9 {
        let x = k.p(-10.0 + i as f32 * 46.0, 0.0).x;
        draw_rectangle(x, k.p(0.0, 92.0).y, 44.0 * m, 760.0 * m, fade(if i % 2 == 0 { a } else { b }, 0.55));
    }
}

thread_local! {
    static GPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The Garden: the chosen plot big on its cloud-isle bed under the rain cloud; the row is the plots then the seed tin.
fn garden(jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let back = header(jw, &k, "the garden", crate::icons::Icon::Seeds, 5);
    // plots: (what, stage, name, growth, line)
    let plots: [(Option<Species>, Stage, &str, f32, &str); 3] = [
        (Some(Species::Pumpkin), Stage::Bloom, "pumpkin", 1.0, "ready to harvest"),
        (Some(Species::Kale), Stage::Sprout, "kale", 0.35, "blooms in 16 min"),
        (None, Stage::Sprout, "empty", 0.0, "plant a seed"),
    ];
    let pick = GPICK.get();
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    arch(jw, &k, big, hex(0x2a1e66), hex(0x1a1240), GEMS[3], now);
    sky_stars(big, m, now, 120);
    // the cloud-isle bed: a soft cloud underside with a grass-and-soil top
    let bed = vec2(big.center().x, big.bottom() - 110.0 * m);
    for (dx, dy, r) in [(-90.0, 34.0, 34.0), (-40.0, 44.0, 40.0), (20.0, 46.0, 42.0), (80.0, 36.0, 34.0)] {
        draw_circle(bed.x + dx * m, bed.y + dy * m, r * m, hex(0xece8ff));
    }
    draw_ellipse(bed.x, bed.y + 6.0 * m, 120.0 * m, 30.0 * m, 0.0, hex(0x6fbf73));
    draw_ellipse(bed.x, bed.y, 104.0 * m, 22.0 * m, 0.0, hex(0x5a3b2e));
    let (sp, stage, name, grow, line) = plots[pick];
    match sp {
        Some(s) => crate::screens::pot_sheet::draw_stage(art, Bud::Plant(s), stage, bed + vec2(0.0, 8.0 * m), 170.0 * m),
        None => {
            let p = bed + vec2(0.0, -6.0 * m);
            jewel::sparkle(p, 14.0 * m * (0.7 + 0.3 * (now * 2.0).sin()), 0.0, fade(WHITE, 0.8));
        }
    }
    if matches!(stage, Stage::Bloom) {
        for i in 0..2 {
            let q = bed + vec2(-70.0 + 140.0 * i as f32, -120.0 - 20.0 * i as f32) * m;
            jewel::sparkle(q, 10.0 * m * (0.6 + 0.4 * (now * 2.5 + i as f32).sin()), 0.0, WHITE);
        }
    }
    // the rain cloud keeps its spot at the arch's top, asleep over a bloom, raining mint over a growing plot
    crate::screens::pot_sheet::rain_cloud(jw, vec2(big.center().x + 10.0 * m, big.y + 120.0 * m), 0.9 * m, GEMS[3], pick == 1, now);
    text_a(BODY, name, big.center().x, big.bottom() + 22.0 * m, 16.0 * m, SV, 0.5);
    text_a(BODY, line, big.center().x, big.bottom() + 40.0 * m, 12.0 * m, fade(LBL, 0.85), 0.5);
    let pic = |i: usize| {
        move |c: Vec2, r: f32| {
            if let Some(s) = plots[i].0 {
                crate::screens::pot_sheet::draw_stage(art, Bud::Plant(s), plots[i].1, c + vec2(0.0, r * 0.6), r * 1.3);
            }
        }
    };
    let (p0, p1, p2) = (pic(0), pic(1), pic(2));
    let tin = |c: Vec2, r: f32| {
        // the seed tin: a mint tin with three packets standing in it
        for (j, col) in [hex(0xf6d6a0), hex(0xf3b8d0), hex(0xc8e6a8)].iter().enumerate() {
            let x = c.x + (j as f32 - 1.0) * r * 0.38;
            draw_rectangle(x - r * 0.17, c.y - r * 0.75, r * 0.34, r * 0.6, *col);
            draw_rectangle_lines(x - r * 0.17, c.y - r * 0.75, r * 0.34, r * 0.6, 1.2 * m, FRAME);
        }
        rrect_fill(Rect::new(c.x - r * 0.7, c.y - r * 0.25, r * 1.4, r * 0.85), 6.0 * m, |_| hex(0x8fd1c0));
        draw_rectangle_lines(c.x - r * 0.7, c.y - r * 0.25, r * 1.4, r * 0.85, 1.6 * m, FRAME);
        text_a(BODY, "5", c.x, c.y + r * 0.42, 13.0 * m, FRAME, 0.5);
    };
    let slots = [
        Slot::Live("pumpkin", 1.0, true, &p0),
        Slot::Live("kale", 0.35, false, &p1),
        Slot::Live("empty", 0.0, false, &p2),
        Slot::Sleep("lv 12"),
        Slot::End("seed tin", &tin),
    ];
    if let Some(i) = row(jw, &k, &slots, pick, GEMS[3], now) {
        if i < 3 {
            GPICK.set(i);
        }
    }
    let _ = grow;
    let label = match pick {
        0 => "harvest",
        1 => "water it",
        _ => "plant a seed",
    };
    ribbon_btn(jw, k.r(28.0, 736.0, 236.0, 52.0), label, 17.0, m, now, true);
    store(jw, &k, "herbarium", &|c, r| crate::icons::sigil_icon(jw, crate::icons::Icon::Herbarium, c, r * 1.3), now);
    back.then_some(Event::Back)
}

thread_local! {
    static KPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The Kitchen, as a layout for the art: her mirror on the wall, the stove with the chosen burner's pot big.
fn kitchen(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    wood_back(&k, hex(0x3a2140), hex(0x2f1a38));
    let back = header(jw, &k, "the kitchen", crate::icons::Icon::Moves, 4);
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    arch(jw, &k, big, hex(0x3b2250), hex(0x24133a), GEMS[1], now);
    slot_box(k.r(226.0, 150.0, 92.0, 118.0), "Bumbleina's mirror|(cooks with you|from here)", m);
    slot_box(k.r(78.0, 170.0, 132.0, 96.0), "window +|hanging herbs", m);
    slot_box(k.r(70.0, 380.0, 250.0, 130.0), "stove top|260 x 130", m);
    let pot = k.r(130.0, 290.0, 130.0, 110.0);
    let bub = (now * 3.0).sin() * 2.0 * m;
    slot_box(Rect::new(pot.x, pot.y + bub, pot.w, pot.h), "cook pot|bubbling", m);
    for i in 0..4 {
        let u = (now * 0.6 + i as f32 * 0.25) % 1.0;
        let p = vec2(pot.center().x + (i as f32 - 1.5) * 18.0 * m + (u * 6.0).sin() * 5.0 * m, pot.y - u * 60.0 * m);
        draw_circle(p.x, p.y, (6.0 + 6.0 * u) * m, fade(WHITE, 0.25 * (1.0 - u)));
    }
    text_a(BODY, "pumpkin soup", big.center().x, big.bottom() + 22.0 * m, 16.0 * m, SV, 0.5);
    text_a(BODY, "ready in 8 min", big.center().x, big.bottom() + 40.0 * m, 12.0 * m, fade(LBL, 0.85), 0.5);
    let pot_pic = |c: Vec2, r: f32| {
        draw_ellipse(c.x, c.y + r * 0.15, r * 0.55, r * 0.4, 0.0, hex(0x5a4a7a));
        draw_ellipse(c.x, c.y - r * 0.2, r * 0.55, r * 0.14, 0.0, hex(0xf0a050));
    };
    let book = |c: Vec2, r: f32| {
        rrect_fill(Rect::new(c.x - r * 0.62, c.y - r * 0.78, r * 1.24, r * 1.5), 4.0 * m, |_| hex(0xc9506e));
        draw_rectangle(c.x - r * 0.5, c.y - r * 0.68, r * 1.06, r * 1.3, hex(0xfff6e4));
        jewel::sparkle(c, r * 0.4, 0.0, hex(0xf0a050));
    };
    let empty = |_: Vec2, _: f32| {};
    let slots = [
        Slot::Live("burner 1", 0.7, false, &pot_pic),
        Slot::Live("burner 2", 0.0, false, &empty),
        Slot::Sleep("lv 14"),
        Slot::End("recipes", &book),
    ];
    if let Some(i) = row(jw, &k, &slots, KPICK.get(), GEMS[1], now) {
        if i < 2 {
            KPICK.set(i);
        }
    }
    ribbon_btn(jw, k.r(28.0, 736.0, 236.0, 52.0), "cook", 17.0, m, now, true);
    store(jw, &k, "pantry", &|c, r| bottle(c, r * 0.55, 1.0, 0.0), now);
    back.then_some(Event::Back)
}

/// The Caves: the chosen nook big in the dark (crystals and mushrooms share the row), the forge and bench as lockets.
fn caves(jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let back = header(jw, &k, "the caves", crate::icons::Icon::Locked, 6);
    let pick = CPICK.get();
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    arch(jw, &k, big, hex(0x1d1638), hex(0x0e0a1f), GEMS[5], now);
    // the cave: a rock shelf and stalactites, little glints in the walls
    for i in 0..7 {
        let x = big.x + big.w * (0.12 + 0.13 * i as f32);
        let h = (18.0 + 26.0 * jewel::hash(310, i)) * m;
        draw_triangle(vec2(x - 9.0 * m, big.y + big.w * 0.6), vec2(x + 9.0 * m, big.y + big.w * 0.6), vec2(x, big.y + big.w * 0.6 + h), hex(0x2a2048));
    }
    for i in 0..10 {
        let p = big.point() + vec2(big.w * (0.1 + 0.8 * jewel::hash(320, i)), big.h * (0.35 + 0.5 * jewel::hash(321, i)));
        let tw = 0.5 + 0.5 * (now * 1.3 + i as f32 * 1.9).sin();
        jewel::sparkle(p, 4.0 * m * tw, 45.0, fade(GEMS[5], 0.8 * tw));
    }
    let shelf = vec2(big.center().x, big.bottom() - 60.0 * m);
    draw_ellipse(shelf.x, shelf.y + 10.0 * m, 120.0 * m, 26.0 * m, 0.0, hex(0x3a2f5c));
    draw_ellipse(shelf.x, shelf.y + 4.0 * m, 108.0 * m, 18.0 * m, 0.0, hex(0x4a3f72));
    let nooks: [(Bud, Stage, &str, &str); 6] = [
        (Bud::Crystal(Crystal::Amethyst), Stage::Bloom, "amethyst", "grown · choose its magic"),
        (Bud::Crystal(Crystal::Opal), Stage::Bud, "opal", "grows in 22 min"),
        (Bud::Crystal(Crystal::Ruby), Stage::Sprout, "ruby", "grows in 41 min"),
        (Bud::Plant(Species::Glowcap), Stage::Bloom, "glowcap", "ready to pick"),
        (Bud::Plant(Species::Button), Stage::Bud, "button", "grows in 12 min"),
        (Bud::Plant(Species::Chanterelle), Stage::Sprout, "chanterelle", "grows in 30 min"),
    ];
    let (bud, stage, name, line) = nooks[pick];
    jw.glow(shelf - vec2(0.0, 70.0 * m), 120.0 * m, fade(GEMS[5], 0.35));
    crate::screens::pot_sheet::draw_stage(art, bud, stage, shelf + vec2(0.0, 6.0 * m), 170.0 * m);
    text_a(BODY, name, big.center().x, big.bottom() + 22.0 * m, 16.0 * m, SV, 0.5);
    text_a(BODY, line, big.center().x, big.bottom() + 40.0 * m, 12.0 * m, fade(LBL, 0.85), 0.5);
    let pics: Vec<Box<dyn Fn(Vec2, f32)>> = nooks
        .iter()
        .map(|&(b, st, _, _)| Box::new(move |c: Vec2, r: f32| crate::screens::pot_sheet::draw_stage(art, b, st, c + vec2(0.0, r * 0.6), r * 1.3)) as Box<dyn Fn(Vec2, f32)>)
        .collect();
    let fills = [1.0, 0.6, 0.2, 1.0, 0.7, 0.3];
    let slots: Vec<Slot> = (0..6).map(|i| Slot::Live(nooks[i].2, fills[i], fills[i] >= 1.0, &*pics[i])).collect();
    if let Some(i) = row(jw, &k, &slots, pick, GEMS[5], now) {
        CPICK.set(i);
    }
    let label = if pick == 0 { "use its magic" } else if pick == 3 { "pick it" } else { "help it grow" };
    ribbon_btn(jw, k.r(20.0, 736.0, 200.0, 52.0), label, 16.0, m, now, true);
    // the two places a grown crystal goes: the moon forge (starshine) and the charm bench
    for (x, lbl) in [(262.0, "moon forge"), (338.0, "charm bench")] {
        let c = k.p(x, 760.0);
        locket(jw, c, 24.0 * m, m, 1.0, Some(GEMS[5]), true);
        slot_box(Rect::new(c.x - 15.0 * m, c.y - 15.0 * m, 30.0 * m, 30.0 * m), "", m);
        text_a(BODY, lbl, c.x, c.y + 44.0 * m, 12.0 * m, LBL, 0.5);
    }
    back.then_some(Event::Back)
}
