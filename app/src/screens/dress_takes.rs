#![allow(clippy::too_many_arguments)]
//! Design prototype for the wardrobe and the record player (never lands). Both are House rooms drawn in light, with
//! the #656 tray underneath: swish an outfit up onto her, or a record up onto the player. `SIGILS_WARDROBE=1` or
//! `SIGILS_RECORDS=1` on Stats.
use super::house_map_takes::{arc, ease, light};
use super::*;
use crate::chibi::{self, Act, Art};
use std::cell::{Cell, RefCell};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
struct Carry {
    i: usize,
    from: Vec2,
    at: Vec2,
    lifted: bool,
}

thread_local! {
    static CARRY: Cell<Option<Carry>> = const { Cell::new(None) };
    /// A lifted item let go off the target: (item, where, when), floating home.
    static HOME: Cell<Option<(usize, Vec2, f64)>> = const { Cell::new(None) };
    /// What she wears, and when she last changed (for the swirl).
    static WEAR: Cell<(usize, f64, usize)> = const { Cell::new((9, -9.0, 9)) };
    /// The record player: the picked place, its stacks, and when the last record landed.
    static ROLE: Cell<usize> = const { Cell::new(0) };
    static STACKS: RefCell<[Vec<usize>; 3]> = RefCell::new([vec![0, 3], vec![1, 5, 6], vec![2]]);
    static DROPPED: Cell<f64> = const { Cell::new(-9.0) };
}

/// The swish tray (#656's pattern): items on a shelf in `area`; press one and swish up to lift it; let go over
/// `target` to use it, anywhere else and it floats home. A tap uses it too. Returns the item used this frame.
fn tray(jw: &Jewels, k: &Mock, key: u8, n: usize, target: Rect, lift: &dyn Fn(usize) -> bool, item: &dyn Fn(usize, Vec2, f32, bool)) -> Option<usize> {
    let m = k.m;
    let area = k.r(9.0, 708.0, 372.0, 120.0);
    let y = k.p(0.0, 752.0).y;
    // the tray itself: a soft silver shelf line in light
    light(&[k.p(24.0, 800.0), k.p(366.0, 800.0)], 1.0, SILVER, 0.35, m);
    let shelf = super::parts::shelf(key, area, n, 78.0 * m, 0);
    shelf.clip();
    let (press, down, pos, _) = super::feed::hand(k);
    let mut carry = CARRY.get();
    let home = HOME.get();
    let away = carry.filter(|d| d.lifted).map(|d| d.i).or(home.map(|h| h.0));
    let mut used = None;
    for i in 0..n {
        if !shelf.shown(i) {
            continue;
        }
        let c = vec2(shelf.x(i), y);
        item(i, c, if away == Some(i) { 0.0 } else { 1.0 }, false);
        let hit = Rect::new(c.x - 34.0 * m, c.y - 36.0 * m, 68.0 * m, 76.0 * m);
        if press && carry.is_none() && hit.contains(pos) && area.contains(pos) {
            carry = Some(Carry { i, from: pos, at: pos, lifted: false });
        }
        if shelf.tapped(hit) {
            used = Some(i);
        }
    }
    shelf.unclip();
    shelf.dots(jw, k.p(195.0, 0.0).x, k.p(0.0, 830.0).y, m, get_time() as f32);
    if let Some((i, from, t0)) = home {
        let u = ((get_time() - t0) / super::feed::FLOAT_HOME).min(1.0) as f32;
        if u >= 1.0 {
            HOME.set(None);
        } else {
            item(i, from.lerp(vec2(shelf.x(i), y), ease(u)) - vec2(0.0, 30.0 * m * (u * PI).sin()), 1.0, true);
        }
    }
    if let Some(mut d) = carry {
        if down {
            d.at = pos;
        }
        match super::feed::carry_step(pos - d.from, m).filter(|_| !d.lifted && down) {
            Some(true) if lift(d.i) => {
                d.lifted = true;
                super::parts::shelf_cancel();
            }
            Some(_) => carry = None,
            None => {}
        }
        let held = d.at - vec2(0.0, 34.0 * m);
        let over = d.lifted && target.contains(held);
        if carry.is_some() && d.lifted {
            jw.glow(target.center(), target.w * 0.6, fade(BUTTER, if over { 0.4 } else { 0.14 }));
            item(d.i, held, 1.35, true);
        }
        carry = carry.map(|_| d);
        if carry.is_some() && !down {
            carry = None;
            if over {
                used = Some(d.i);
            } else if d.lifted {
                HOME.set(Some((d.i, held, get_time())));
            }
        }
    }
    CARRY.set(carry);
    used
}

// ---------------------------------------------------------------------------------------------------------- wardrobe

/// The outfits: name, art once hers (the three starters), and the shop's price for the rest.
const OUTFITS: [(&str, Option<Art>, u32); 6] = [
    ("star dress", Some(Art::Girl), 0),
    ("overalls", Some(Art::Neutral), 0),
    ("prince coat", Some(Art::Boy), 0),
    ("moon gown", None, 120),
    ("raincoat", None, 90),
    ("crystal robe", None, 240),
];

/// A hanger in light with the outfit hanging from it (a little her in it, or a dark constellation if not hers yet).
fn hanger(jw: &Jewels, c: Vec2, s: f32, a: f32, i: usize, m: f32, now: f32) {
    if a <= 0.0 {
        // a ghost hook where it hung
        dotted(&arc(c + vec2(0.0, -26.0) * s * m, 4.0 * s * m, 4.0 * s * m, PI, TAU, 6), 3.0 * m, 0.9 * m, fade(SILVER, 0.4));
        return;
    }
    let p = |x: f32, y: f32| c + vec2(x, y) * s * m;
    let mut hook = vec![p(0.0, -26.0), p(0.0, -30.0)];
    hook.extend(arc(p(3.5, -30.0), 3.5 * s * m, 3.5 * s * m, PI, TAU, 6));
    light(&hook, 1.0, SILVER, 0.9 * a, m);
    light(&[p(-22.0, -16.0), p(0.0, -26.0), p(22.0, -16.0)], 1.0, SILVER, 0.9 * a, m);
    let fig = Rect::new(c.x - 24.0 * s * m, c.y - 22.0 * s * m, 48.0 * s * m, 56.0 * s * m);
    match OUTFITS[i].1 {
        Some(art) => {
            chibi::draw_tinted(art, Act::Create, fig, fade(WHITE, a));
        }
        None => {
            super::shop_takes::constellation(jw, fig, 0.0, now, m * 0.6);
        }
    }
}

/// The wardrobe. Returns true on back.
pub fn wardrobe(jw: &Jewels, bee_art: Art) -> bool {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let (mut wear, mut changed, mut prev) = WEAR.get();
    if wear == 9 {
        wear = OUTFITS.iter().position(|o| o.1 == Some(bee_art)).unwrap_or(0);
        prev = wear;
    }
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the wardrobe", true, None);

    // the wardrobe, drawn in light: a tall cabinet under a scrolled crown with a moon medallion and a star finial, a
    // pink valance inside, beaded edges, doors swung open with mirror ovals and tasselled knobs, a drawer, scroll feet
    stage::part(1, k.r(20.0, 70.0, 350.0, 540.0));
    let col = GEMS[Gem::SKY];
    let (l, r, top, bot) = (96.0, 294.0, 168.0, 560.0);
    let px = |x: f32, y: f32| k.p(x, y);
    let bez = |a: Vec2, c: Vec2, b: Vec2, n: usize| -> Vec<Vec2> { (0..=n).map(|i| { let f = i as f32 / n as f32; a.lerp(c, f).lerp(c.lerp(b, f), f) }).collect() };
    let curl = |c: Vec2, side: f32, rr: f32| -> Vec<Vec2> { (0..=14).map(|i| { let t = i as f32 / 14.0 * 1.6 * PI; let rad = rr * (1.0 - 0.45 * i as f32 / 14.0); c + vec2(side * t.cos() * rad, -t.sin() * rad) }).collect() };
    jw.glow(px(195.0, 360.0), 210.0 * m, fade(col, 0.12));
    // the body and its crown: concave shoulders rising to the peak, a scroll curl at each shoulder
    let mut body = vec![px(l, bot), px(l, top)];
    body.extend(bez(px(l, top), px(150.0, top - 4.0), px(195.0, 104.0), 16));
    body.extend(bez(px(195.0, 104.0), px(240.0, top - 4.0), px(r, top), 16));
    body.extend([px(r, bot), px(l, bot)]);
    light(&body, 1.0, col, 0.9, m);
    for (side, x) in [(-1.0f32, l), (1.0, r)] {
        light(&curl(px(x - side * 2.0, top - 10.0), side, 10.0 * m), 1.0, col, 0.8, m);
        // a little orb finial on each shoulder
        draw_circle_lines(px(x, top - 26.0).x, px(x, top - 26.0).y, 4.0 * m, 1.3 * m, fade(SILVER_PALE, 0.9));
    }
    // the inlay: a dotted line just inside the body, like beading
    let mut inlay = vec![px(l + 8.0, bot - 46.0), px(l + 8.0, top + 4.0)];
    inlay.extend(bez(px(l + 8.0, top + 4.0), px(152.0, top), px(195.0, 116.0), 14));
    inlay.extend(bez(px(195.0, 116.0), px(238.0, top), px(r - 8.0, top + 4.0), 14));
    inlay.push(px(r - 8.0, bot - 46.0));
    dotted(&inlay, 6.0 * m, 1.0 * m, fade(SILVER_PALE, 0.45));
    // the crest: a moon in a beaded medallion, a star finial over the peak
    let crest = px(195.0, 140.0);
    light(&arc(crest, 15.0 * m, 15.0 * m, 0.0, TAU, 24), 1.0, SILVER, 0.8, m);
    dotted(&arc(crest, 20.0 * m, 20.0 * m, 0.0, TAU, 30), 4.0 * m, 1.1 * m, fade(SILVER_PALE, 0.6));
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), crest, 18.0 * m, fade(MOON_GLOW, 0.95));
    draw_circle_lines(px(195.0, 96.0).x, px(195.0, 96.0).y, 4.0 * m, 1.3 * m, fade(SILVER_PALE, 0.9));
    jw.glow(px(195.0, 82.0), 18.0 * m, fade(STAR_GOLD, 0.35));
    jewel::sparkle(px(195.0, 82.0), 10.0 * m * (0.85 + 0.15 * (now * 2.0).sin()), 0.0, STAR_GOLD);
    // the valance: pink scallops across the top inside, a bead at each join
    let (v0, v1, vy) = (l + 10.0, r - 10.0, top + 14.0);
    let n = 6;
    for j in 0..n {
        let x0 = v0 + (v1 - v0) * j as f32 / n as f32;
        let w = (v1 - v0) / n as f32;
        light(&arc(px(x0 + w / 2.0, vy), w / 2.0 * m, 9.0 * m, 0.0, PI, 10), 1.0, PINK, 0.75, m);
        draw_circle(px(x0, vy).x, px(x0, vy).y, 2.0 * m, fade(PINK, 0.9));
    }
    draw_circle(px(v1, vy).x, px(v1, vy).y, 2.0 * m, fade(PINK, 0.9));
    light(&[px(v0, vy), px(v1, vy)], 1.0, PINK, 0.4, m);
    // the rail, two spare hangers at its ends
    light(&[px(l + 12.0, 206.0), px(r - 12.0, 206.0)], 1.0, SILVER, 0.75, m);
    for x in [120.0, 270.0] {
        light(&[px(x - 12.0, 222.0), px(x, 214.0), px(x + 12.0, 222.0)], 1.0, SILVER, 0.4, m);
        light(&[px(x, 214.0), px(x, 206.0)], 1.0, SILVER, 0.4, m);
    }
    // the drawer: two knobs and a keyhole; scroll feet under the corners
    light(&[px(l, 516.0), px(r, 516.0)], 1.0, col, 0.55, m);
    for x in [140.0, 250.0] {
        draw_circle(px(x, 538.0).x, px(x, 538.0).y, 3.0 * m, fade(SILVER_PALE, 0.9));
    }
    let kh = px(195.0, 535.0);
    draw_circle_lines(kh.x, kh.y, 3.2 * m, 1.1 * m, fade(STAR_GOLD, 0.9));
    light(&[kh + vec2(0.0, 3.0 * m), kh + vec2(0.0, 9.0 * m)], 1.0, STAR_GOLD, 0.8, m);
    for (side, x) in [(-1.0f32, l + 6.0), (1.0, r - 6.0)] {
        light(&curl(px(x, bot + 10.0), -side, 7.0 * m), 1.0, col, 0.75, m);
    }
    // her, inside, on a dotted cloud
    let fig = k.r(108.0, 214.0, 174.0, 300.0);
    for (dx, rx) in [(-34.0, 26.0), (0.0, 34.0), (34.0, 26.0)] {
        dotted(&arc(px(195.0 + dx, 506.0), rx * m, 8.0 * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.5));
    }
    // the change: the doors swing shut, light leaks from the seam while she changes, they swing open on the new outfit
    const SHUT: f32 = 0.45;
    const SWAP: f32 = 0.7;
    const OPEN: f32 = 0.95;
    const DONE: f32 = 1.45;
    let since = (get_time() - changed) as f32;
    let shown = if since < SWAP { prev } else { wear };
    let art = OUTFITS[shown].1.unwrap_or(bee_art);
    chibi::draw(art, Act::Create, fig);
    let open_deg = 122.0f32;
    let theta = if since < SHUT {
        open_deg * (1.0 - ease(since / SHUT))
    } else if since < OPEN {
        0.0
    } else {
        open_deg * ease((since - OPEN) / (DONE - OPEN))
    }
    .to_radians();
    // the doors, hinged at the cabinet's sides. Past 90 degrees we see the inside face (hinges, a mirror, a hook
    // with a necklace); short of it, the outside face (a carved star, a knob with its tassel).
    let half = 99.0;
    let skew = theta.sin() / open_deg.to_radians().sin();
    for (side, edge) in [(-1.0f32, l), (1.0, r)] {
        let far = edge - side * half * theta.cos();
        let (t0, t1, b0, b1) = (top + 2.0, top + 2.0 + 20.0 * skew, 516.0, 516.0 + 14.0 * skew); // the drawer stays below them
        let q = |f: f32, v: f32| {
            let (ty, by) = (t0 + (t1 - t0) * f, b0 + (b1 - b0) * f);
            px(edge + (far - edge) * f, ty + (by - ty) * v)
        };
        let inside = theta.cos() < 0.0;
        let face = Color::new(0.13, 0.1, 0.32, 0.97);
        draw_triangle(q(0.0, 0.0), q(1.0, 0.0), q(1.0, 1.0), face);
        draw_triangle(q(0.0, 0.0), q(1.0, 1.0), q(0.0, 1.0), face);
        light(&[q(0.0, 0.0), q(1.0, 0.0), q(1.0, 1.0), q(0.0, 1.0), q(0.0, 0.0)], 1.0, col, 0.7, m);
        if (q(1.0, 0.0).x - q(0.0, 0.0).x).abs() < 10.0 * m {
            continue; // edge-on: just its outline
        }
        dotted(&[q(0.16, 0.05), q(0.84, 0.05), q(0.84, 0.95), q(0.16, 0.95), q(0.16, 0.05)], 5.0 * m, 1.0 * m, fade(SILVER_PALE, 0.4));
        if inside {
            // its thickness along the far edge, and two hinges at the join
            let th = vec2(side * 5.0 * m, 2.0 * m);
            light(&[q(1.0, 0.0), q(1.0, 0.0) + th, q(1.0, 1.0) + th, q(1.0, 1.0)], 1.0, col, 0.4, m);
            for v in [0.12, 0.88] {
                let h = q(0.0, v);
                draw_rectangle(h.x - 3.0 * m, h.y - 7.0 * m, 6.0 * m, 14.0 * m, fade(SILVER_PALE, 0.8));
            }
            // a tall arched mirror, its shine, a heart at its crown
            let (a, b) = (q(0.3, 0.22), q(0.72, 0.22));
            let (lo, hi) = if a.x < b.x { (0.3, 0.72) } else { (0.72, 0.3) };
            let crown = (a + b) / 2.0;
            let rw = (b.x - a.x).abs() / 2.0;
            let mut mirror = vec![q(lo, 0.62), q(lo, 0.22)];
            mirror.extend(arc(crown, rw, rw * 1.1, PI, TAU, 12));
            mirror.extend([q(hi, 0.22), q(hi, 0.62), q(lo, 0.62)]);
            jw.glow(q(0.5, 0.4), 22.0 * m, fade(MOON_PALE, 0.14 + 0.05 * (now * 1.3 + side).sin()));
            light(&mirror, 1.0, SILVER, 0.75, m);
            let (sx0, sx1) = (q(lo, 0.5).x, q(hi, 0.5).x);
            for (k0, k1, al) in [(0.15, 0.45, 0.35), (0.35, 0.7, 0.22)] {
                let y0 = q(0.5, 0.5).y;
                light(&[vec2(sx0 + (sx1 - sx0) * k0, y0 + 10.0 * m), vec2(sx0 + (sx1 - sx0) * k1, y0 - 18.0 * m)], 1.0, WHITE, al, m);
            }
            let hc = crown - vec2(0.0, rw * 1.1 + 6.0 * m);
            let heart: Vec<Vec2> = (0..=24).map(|j| {
                let t = j as f32 / 24.0 * TAU;
                hc + vec2(16.0 * t.sin().powi(3) * 0.28, -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos()) * 0.28) * m
            }).collect();
            light(&heart, 1.0, PINK, 0.8, m);
            // a hook below it, a bead necklace hanging from it, swaying a little
            let hook = q(0.5, 0.74);
            light(&arc(hook + vec2(0.0, 3.0 * m), 3.0 * m, 3.0 * m, PI, TAU * 0.98, 8), 1.0, SILVER, 0.85, m);
            let sway = (now * 1.2 + side).sin() * 2.0 * m;
            let neck: Vec<Vec2> = (0..=10).map(|j| {
                let t = j as f32 / 10.0 * PI;
                hook + vec2(t.cos() * 8.0 * m + sway * t.sin(), t.sin() * 16.0 * m + 2.0 * m)
            }).collect();
            dotted(&neck, 3.6 * m, 1.4 * m, fade(PINK, 0.9));
            jewel::sparkle(neck[5] + vec2(0.0, 4.0 * m), 4.0 * m, 0.0, STAR_GOLD);
        } else {
            // outside: a carved four-point star, and a knob by the far edge with its tassel
            let sc = q(0.5, 0.32);
            let w = (q(0.6, 0.32).x - sc.x).abs().max(1.0 * m);
            light(&[sc - vec2(0.0, 20.0 * m), sc + vec2(w * 0.4, -w * 0.4), sc + vec2(w, 0.0), sc + vec2(w * 0.4, w * 0.4), sc + vec2(0.0, 20.0 * m), sc - vec2(w * 0.4, -w * 0.4), sc - vec2(w, 0.0), sc - vec2(w * 0.4, w * 0.4), sc - vec2(0.0, 20.0 * m)], 1.0, SILVER, 0.7, m);
            let knob = q(0.88, 0.5);
            draw_circle(knob.x, knob.y, 3.5 * m, fade(SILVER_PALE, 0.95));
            let sway = (now * 1.4 + side).sin() * 2.0 * m;
            light(&[knob, knob + vec2(sway, 14.0 * m)], 1.0, PINK, 0.8, m);
            let tc = knob + vec2(sway, 20.0 * m);
            light(&[tc - vec2(0.0, 6.0 * m), tc + vec2(4.0 * m, 4.0 * m), tc - vec2(4.0 * m, -4.0 * m), tc - vec2(0.0, 6.0 * m)], 1.0, PINK, 0.8, m);
        }
    }
    // while they're shut: light leaks from the seam, sparkles slip out of it
    if since > SHUT * 0.8 && since < OPEN + 0.15 {
        let u = ((since - SHUT * 0.8) / (OPEN + 0.15 - SHUT * 0.8)).clamp(0.0, 1.0);
        let glow = (u * PI).sin();
        jw.glow(px(195.0, 360.0), 120.0 * m, fade(CREAM_GLOW, 0.5 * glow));
        light(&[px(195.0, top + 4.0), px(195.0, 514.0)], 1.0, CREAM, glow, m);
        for j in 0..8 {
            let v = (u * 1.6 + j as f32 * 0.13) % 1.0;
            let q = px(195.0 + (j as f32 * 2.4).sin() * 30.0 * v, 200.0 + j as f32 * 40.0 - 20.0 * v);
            jewel::sparkle(q, 5.0 * m * glow * (1.0 - v), 0.0, if j % 3 == 0 { STAR_GOLD } else { SILVER_PALE });
        }
    }
    // as they open, a ring of sparkles bursts out round her
    if since > OPEN && since < DONE + 0.4 {
        let u = ((since - OPEN) / (DONE + 0.4 - OPEN)).min(1.0);
        for j in 0..12 {
            let a = j as f32 / 12.0 * TAU + u;
            let q = fig.center() + vec2(a.cos() * 0.8, a.sin() * 1.1) * (40.0 + 90.0 * ease(u)) * m;
            jewel::sparkle(q, 6.0 * m * (1.0 - u), 0.0, if j % 3 == 0 { STAR_GOLD } else { SILVER_PALE });
        }
    }
    let (name, ..) = OUTFITS[shown];
    text(Style::Heading.px(22.0 * m).tint(WHITE), name, px(195.0, 598.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(OK_GREEN), "wearing \u{2728}", px(195.0, 620.0), 0.5);

    // the tray: every outfit on its hanger. Not hers yet: a constellation, and it stays put (it's lit in the shop)
    let target = k.r(96.0, 120.0, 198.0, 450.0);
    let used = tray(jw, &k, 21, OUTFITS.len(), target, &|i| OUTFITS[i].1.is_some(), &|i, c, a, held| {
        let s = if held { a } else { 1.0 };
        if wear == i && !held {
            jw.glow(c, 40.0 * m, fade(OK_GREEN, 0.25));
        }
        hanger(jw, c, s, if held { 1.0 } else { a }, i, m, now);
        if !held && a > 0.0 {
            let tint = if OUTFITS[i].1.is_some() { CREAM } else { LABEL };
            text(Style::Small.px(11.0 * m).fit(OUTFITS[i].0, 70.0 * m).tint(tint), OUTFITS[i].0, c + vec2(0.0, 50.0 * m), 0.5);
            if OUTFITS[i].1.is_none() {
                jewel::sparkle(c + vec2(18.0, -20.0) * m, 5.0 * m, 0.0, STAR_GOLD);
            }
        }
    });
    if let Some(i) = used {
        if OUTFITS[i].1.is_none() {
            why_not("light it in the shop first \u{2728}");
        } else if i != wear && get_time() - changed > 1.5 {
            (prev, wear, changed) = (wear, i, get_time());
        }
    }
    if let Ok(t) = std::env::var("SIGILS_WEAR_AT").map(|v| v.parse::<f64>().unwrap_or(2.0)) {
        if (t..t + 0.05).contains(&get_time()) && wear != 1 {
            (prev, wear, changed) = (wear, 1, get_time());
        }
    }
    WEAR.set((wear, changed, prev));
    back
}

// ----------------------------------------------------------------------------------------------------- record player

/// Records: name and sleeve colour (from the game's own tracks; names are placeholders).
const RECORDS: [(&str, usize); 7] = [
    ("lantern light", Gem::AMBER),
    ("sigil dance", Gem::ROSE),
    ("quiet stars", Gem::SKY),
    ("cloud kingdom", Gem::MINT),
    ("storm sigils", Gem::VIOLET),
    ("rain on glass", Gem::SKY),
    ("dreamy keys", Gem::SUN),
];
const ROLES: [&str; 3] = ["home", "levels", "focus"];

/// A cover picture per record, drawn in light about `c` at `s` per mock px.
fn cover_art(i: usize, c: Vec2, s: f32, col: Color, a: f32, m: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    let ink = mix(col, WHITE, 0.6);
    let l = |pts: &[Vec2]| light(pts, 1.0, ink, a, m * s.min(1.0));
    match i {
        // lantern light: a hanging lantern, glowing
        0 => {
            l(&arc(p(0.0, -13.0), 3.0 * s, 3.0 * s, 0.0, TAU, 10));
            l(&[p(-6.0, -6.0), p(6.0, -6.0), p(4.0, -10.0), p(-4.0, -10.0), p(-6.0, -6.0)]);
            l(&[p(-6.0, -6.0), p(-7.0, 8.0), p(7.0, 8.0), p(6.0, -6.0)]);
            l(&[p(-8.0, 8.0), p(8.0, 8.0)]);
            draw_circle(p(0.0, 1.0).x, p(0.0, 1.0).y, 3.0 * s, fade(LAMP, a));
        }
        // sigil dance: two triangles in a ring, dots dancing round
        1 => {
            l(&[p(0.0, -10.0), p(9.0, 6.0), p(-9.0, 6.0), p(0.0, -10.0)]);
            l(&[p(0.0, 10.0), p(9.0, -6.0), p(-9.0, -6.0), p(0.0, 10.0)]);
            dotted(&arc(c, 13.0 * s, 13.0 * s, 0.0, TAU, 20), 4.0 * s, 0.9 * s, fade(ink, 0.8 * a));
        }
        // quiet stars: a crescent and three stars
        2 => {
            let mut moon = arc(p(-3.0, 0.0), 10.0 * s, 10.0 * s, 0.6 * PI, 1.9 * PI, 14);
            moon.extend(arc(p(1.0, -2.0), 7.0 * s, 7.0 * s, 1.75 * PI, 0.7 * PI, 12).into_iter().rev().collect::<Vec<_>>().into_iter().rev());
            l(&moon);
            for (x, y, r) in [(9.0, -8.0, 3.5), (11.0, 5.0, 2.5), (3.0, 11.0, 2.0)] {
                jewel::sparkle(p(x, y), r * s, 0.0, fade(WHITE, a));
            }
        }
        // cloud kingdom: a cloud with a little castle on it
        3 => {
            l(&[p(-5.0, 2.0), p(-5.0, -6.0), p(-2.0, -11.0), p(1.0, -6.0), p(1.0, -2.0), p(5.0, -2.0), p(5.0, -8.0), p(7.0, -11.0), p(9.0, -8.0), p(9.0, 2.0)]);
            for (x, r) in [(-8.0, 6.0), (1.0, 8.0), (10.0, 5.0)] {
                l(&arc(p(x, 6.0), r * s, r * 0.7 * s, PI, TAU, 10));
            }
            l(&[p(-14.0, 6.0), p(15.0, 6.0)]);
        }
        // storm sigils: a cloud and its bolt
        4 => {
            for (x, r) in [(-6.0, 6.0), (2.0, 8.0), (10.0, 5.0)] {
                l(&arc(p(x, -2.0), r * s, r * 0.75 * s, PI, TAU, 10));
            }
            l(&[p(-12.0, -2.0), p(15.0, -2.0)]);
            light(&[p(2.0, 0.0), p(-3.0, 7.0), p(2.0, 7.0), p(-2.0, 14.0)], 1.0, STAR_GOLD, a, m * s.min(1.0));
        }
        // rain on glass: a little arched window, raindrops running down
        5 => {
            let mut win = vec![p(-10.0, 12.0), p(-10.0, -4.0)];
            win.extend(arc(p(0.0, -4.0), 10.0 * s, 9.0 * s, PI, TAU, 10));
            win.extend([p(10.0, 12.0), p(-10.0, 12.0)]);
            l(&win);
            l(&[p(0.0, -13.0), p(0.0, 12.0)]);
            for (x, y) in [(-5.0, -3.0), (5.0, 2.0), (-4.0, 7.0), (6.0, -6.0)] {
                draw_circle(p(x, y).x, p(x, y).y, 1.6 * s, fade(WHITE, 0.9 * a));
            }
        }
        // dreamy keys: a curve of piano keys and a note rising
        _ => {
            l(&[p(-13.0, 4.0), p(13.0, 4.0), p(13.0, 12.0), p(-13.0, 12.0), p(-13.0, 4.0)]);
            for x in [-7.0, -1.0, 5.0] {
                draw_rectangle(p(x, 4.0).x, p(x, 4.0).y, 3.0 * s, 5.0 * s, fade(ink, a));
            }
            l(&[p(4.0, -12.0), p(4.0, 0.0)]);
            l(&[p(4.0, -12.0), p(9.0, -9.0)]);
            draw_circle(p(1.5, 0.0).x, p(1.5, 0.0).y, 3.0 * s, fade(ink, a));
        }
    }
}

/// A record in its sleeve: a little album cover in its colour, its picture drawn in light inside a beaded double
/// border with star studs at the corners and a ribbon tab, the record peeking out of the right side.
fn sleeve(jw: &Jewels, c: Vec2, s: f32, a: f32, i: usize, on: bool, m: f32) {
    let h = 23.0 * s * m;
    if a <= 0.0 {
        let q = |x: f32, y: f32| c + vec2(x, y) * h;
        dotted(&[q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0), q(-1.0, -1.0)], 4.0 * m, 0.9 * m, fade(SILVER, 0.4));
        return;
    }
    let col = GEMS[RECORDS[i].1];
    let cover = Rect::new(c.x - h - 4.0 * s * m, c.y - h, 2.0 * h, 2.0 * h);
    // the record, slid half out to the right
    let disc = vec2(cover.right() - h * 0.35, c.y);
    draw_circle(disc.x, disc.y, h * 0.92, fade(Color::new(0.05, 0.04, 0.12, 1.0), a));
    draw_circle_lines(disc.x, disc.y, h * 0.92, 1.2 * m, fade(SILVER_PALE, 0.85 * a));
    draw_circle_lines(disc.x, disc.y, h * 0.66, 0.7 * m, fade(SILVER, 0.3 * a));
    draw_circle(disc.x, disc.y, h * 0.24, fade(col, a));
    jw.glow(cover.center(), h * 1.6, fade(col, 0.2 * a));
    // the cover: deep at the bottom, lighter at the top
    rrect_fill(cover, 6.0 * s * m, |y| fade(mix(mix(col, NIGHT_FACE, 0.35), mix(col, NIGHT_FACE, 0.7), y), a));
    outline(&rrect_points(cover, 6.0 * s * m), 1.5 * m, fade(mix(col, WHITE, 0.55), a));
    let inner = Rect::new(cover.x + 4.5 * s * m, cover.y + 4.5 * s * m, cover.w - 9.0 * s * m, cover.h - 9.0 * s * m);
    let ip = rrect_points(inner, 3.5 * s * m);
    dotted(&ip.iter().copied().chain(std::iter::once(ip[0])).collect::<Vec<_>>(), 3.5 * m, 0.8 * m, fade(mix(col, WHITE, 0.7), 0.7 * a));
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        jewel::sparkle(vec2(inner.x + x * inner.w, inner.y + y * inner.h), 3.2 * s * m, 0.0, fade(WHITE, 0.9 * a));
    }
    cover_art(i, cover.center() - vec2(0.0, 2.0 * s * m), s * m.max(1.0) * 0.95, col, a, m);
    // the ribbon tab on the left edge
    let rb = Rect::new(cover.x - 3.0 * s * m, cover.y + cover.h * 0.62, 7.0 * s * m, 10.0 * s * m);
    draw_triangle(vec2(rb.x, rb.y), vec2(rb.right(), rb.y), vec2(rb.x, rb.bottom()), fade(mix(PINK, WHITE, 0.2), a));
    if on {
        // already in this place's stack: a gold note badge on the cover's corner
        let b = vec2(cover.right() - 1.0 * m, cover.y + 1.0 * m);
        draw_circle(b.x, b.y, 8.0 * m, fade(NIGHT_FACE, a));
        draw_circle_lines(b.x, b.y, 8.0 * m, 1.2 * m, fade(STAR_GOLD, a));
        icon::draw(Icon::Music, b, 11.0 * m, fade(STAR_GOLD, a));
    }
}

/// A record on the platter, turned by `spin`.
fn disc(jw: &Jewels, c: Vec2, r: f32, i: usize, spin: f32, a: f32, m: f32) {
    let col = GEMS[RECORDS[i].1];
    draw_circle(c.x, c.y, r, fade(Color::new(0.05, 0.04, 0.12, 1.0), a));
    for g in 0..6 {
        draw_circle_lines(c.x, c.y, r * (0.42 + g as f32 * 0.1), 0.7 * m, fade(SILVER, 0.16 * a));
    }
    draw_circle_lines(c.x, c.y, r, 1.4 * m, fade(SILVER_PALE, 0.7 * a));
    // the sheen turning with it
    for d in [0.0, PI] {
        let s0 = spin + d;
        let pts: Vec<Vec2> = (0..=8).map(|j| c + vec2((s0 + j as f32 * 0.06).cos(), (s0 + j as f32 * 0.06).sin()) * r * 0.78).collect();
        light(&pts, 1.0, WHITE, 0.25 * a, m);
    }
    draw_circle(c.x, c.y, r * 0.24, fade(mix(col, NIGHT_FACE, 0.45), a));
    cover_art(i, c, r * 0.0105 / m.max(0.01) * m.max(1.0), col, a, m);
    draw_circle_lines(c.x, c.y, r * 0.22, 1.2 * m, fade(mix(col, WHITE, 0.5), a));
    draw_circle_lines(c.x, c.y, r * 0.15, 0.8 * m, fade(mix(col, WHITE, 0.5), 0.6 * a));
    jw.glow(c, r * 0.35, fade(col, 0.3 * a));
    let star = c + vec2(spin.cos(), spin.sin()) * r * 0.16;
    jewel::sparkle(star, r * 0.09, spin, fade(WHITE, 0.9 * a));
    draw_circle(c.x, c.y, 2.2 * m, fade(SILVER_PALE, a));
}

/// The record player. Returns true on back.
pub fn records(jw: &Jewels) -> bool {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let px = |x: f32, y: f32| k.p(x, y);
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the record player", true, None);

    // where it plays: three lockets
    stage::part(1, k.r(8.0, 84.0, 374.0, 70.0));
    let mut role = ROLE.get();
    if let Some(r) = std::env::var("SIGILS_ROLE").ok().and_then(|v| v.parse().ok()) {
        role = r;
    }
    // Main's own lockets, smaller: the House for home, Play's spell for levels, the hourglass for focus
    let lr = 25.0 * m;
    let sm = m * lr / (35.0 * m);
    for (i, label) in ROLES.into_iter().enumerate() {
        let c = px(115.0 + i as f32 * 80.0, 116.0);
        let gem = [Gem::AMBER, Gem::VIOLET, Gem::SKY][i];
        let mut lk = crate::ui::control::Locket::new(c, lr, gem).label(label);
        if i == role {
            lk = lk.bright();
            jw.glow(c, 46.0 * m, fade(GEMS[gem], 0.3 + 0.08 * (now * 2.0).sin()));
        }
        let res = lk.draw(jw, &|c| match i {
            0 => icon::stars(icon::Stars::House, c, sm),
            1 => super::spell(jw, c, lr / 1.08, 10, 0, super::Spell::Door, now, m),
            _ => icon::stars(icon::Stars::Focus, c, sm),
        });
        if res.tapped {
            role = i;
        }
    }
    ROLE.set(role);

    // the player, drawn in light: a plinth on little feet, the platter, the spindle, the tonearm on its pivot
    stage::part(2, k.r(20.0, 170.0, 350.0, 420.0));
    let col = GEMS[Gem::SKY];
    let plinth = k.r(44.0, 208.0, 302.0, 300.0);
    jw.glow(plinth.center(), 220.0 * m, fade(col, 0.1));
    light(&rrect_points(plinth, 26.0 * m).into_iter().chain(std::iter::once(rrect_points(plinth, 26.0 * m)[0])).collect::<Vec<_>>(), 1.0, col, 0.85, m);
    // the plinth's inlay and its star studs, like the wardrobe's beading
    let inl = Rect::new(plinth.x + 11.0 * m, plinth.y + 11.0 * m, plinth.w - 22.0 * m, plinth.h - 22.0 * m);
    let ip = rrect_points(inl, 18.0 * m);
    dotted(&ip.iter().copied().chain(std::iter::once(ip[0])).collect::<Vec<_>>(), 6.0 * m, 1.0 * m, fade(SILVER_PALE, 0.4));
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let q = vec2(plinth.x + 6.0 * m + x * (plinth.w - 12.0 * m), plinth.y + 6.0 * m + y * (plinth.h - 12.0 * m));
        jewel::sparkle(q, 6.0 * m * (0.85 + 0.15 * (now * 1.6 + x * 2.0 + y).sin()), 0.0, STAR_GOLD);
    }
    for x in [70.0, 320.0] {
        light(&arc(px(x, 508.0), 10.0 * m, 7.0 * m, 0.0, PI, 8), 1.0, col, 0.6, m);
    }
    let pc = px(176.0, 358.0);
    let pr = 100.0 * m;
    light(&arc(pc, pr + 9.0 * m, pr + 9.0 * m, 0.0, TAU, 64), 1.0, SILVER, 0.45, m);
    // the stack on the spindle: earlier records peek out under the one playing
    let stack = STACKS.with_borrow(|s| s[role].clone());
    let landed = (get_time() - DROPPED.get()) as f32;
    let spin = now * 1.8;
    if let Some(&top) = stack.last() {
        let fall = ease((landed / 0.35).min(1.0));
        let at = pc - vec2(0.0, (1.0 - fall) * 70.0 * m);
        disc(jw, at, pr, top, spin, 1.0, m);
        if landed < 0.8 {
            let u = landed / 0.8;
            draw_circle_lines(pc.x, pc.y, pr * (1.0 + 0.3 * u), 2.2 * m * (1.0 - u), fade(STAR_GOLD, 1.0 - u));
        }
    }
    light(&[pc - vec2(0.0, 14.0 * m), pc - vec2(0.0, 26.0 * m)], 1.0, SILVER_PALE, 0.8, m);
    // the tonearm: pivot top right, resting on the record's edge (lifts while one is landing)
    let pivot = px(312.0, 236.0);
    draw_circle_lines(pivot.x, pivot.y, 12.0 * m, 1.6 * m, fade(SILVER_PALE, 0.9));
    draw_circle(pivot.x, pivot.y, 4.0 * m, fade(SILVER_PALE, 0.9));
    let lift = if landed < 0.6 { 1.0 - ease(landed / 0.6) } else { 0.0 };
    let head = px(252.0 + 30.0 * lift, 400.0 - 90.0 * lift);
    light(&[pivot, px(318.0, 330.0), head], 1.0, SILVER, 0.95, m);
    draw_rectangle(head.x - 8.0 * m, head.y - 3.0 * m, 16.0 * m, 10.0 * m, fade(SILVER_PALE, 0.85));
    // little notes float up while it plays
    for j in 0..4 {
        let u = (now * 0.35 + j as f32 * 0.25) % 1.0;
        let q = px(70.0 + (u * 9.0 + j as f32).sin() * 8.0, 196.0 - 40.0 * u);
        icon::draw(Icon::Music, q, 15.0 * m, fade(mix(col, WHITE, 0.5), (1.0 - u) * 0.8 * (u * 6.0).min(1.0)));
    }
    // a knob, the speed switch
    draw_circle_lines(px(84.0, 478.0).x, px(84.0, 478.0).y, 9.0 * m, 1.4 * m, fade(SILVER_PALE, 0.7));
    light(&[px(286.0, 478.0), px(316.0, 478.0)], 1.0, SILVER, 0.5, m);
    draw_circle(px(296.0, 478.0).x, px(296.0, 478.0).y, 3.5 * m, fade(SILVER_PALE, 0.9));

    // the name of what's playing, and the stack
    if let Some(&top) = stack.last() {
        text(Style::Heading.px(22.0 * m).tint(WHITE), RECORDS[top].0, px(195.0, 548.0), 0.5);
        let line = if stack.len() == 1 { format!("plays at {}", ROLES[role]) } else { format!("{} records take turns at {}", stack.len(), ROLES[role]) };
        text(Style::Label.px(13.0 * m).tint(LABEL), &line, px(195.0, 570.0), 0.5);
    }
    // the stack as small discs: tap one to take it off (one always stays)
    let n = stack.len();
    for (j, &rec) in stack.iter().enumerate() {
        let c = px(195.0 + (j as f32 - (n - 1) as f32 / 2.0) * 40.0, 616.0);
        draw_circle(c.x, c.y, 13.0 * m, Color::new(0.05, 0.04, 0.12, 1.0));
        draw_circle_lines(c.x, c.y, 13.0 * m, 1.0 * m, fade(SILVER_PALE, 0.7));
        draw_circle(c.x, c.y, 5.0 * m, GEMS[RECORDS[rec].1]);
        if j == n - 1 {
            jw.glow(c, 18.0 * m, fade(STAR_GOLD, 0.35 + 0.15 * (now * 2.0).sin()));
        }
        if n > 1 && tapped(Rect::new(c.x - 16.0 * m, c.y - 16.0 * m, 32.0 * m, 32.0 * m)) {
            STACKS.with_borrow_mut(|s| s[role].remove(j));
        }
    }

    // the tray: every record she has. Swish one up onto the platter and it joins this place's turns
    let target = Rect::new(pc.x - 150.0 * m, pc.y - 150.0 * m, 300.0 * m, 300.0 * m);
    let used = tray(jw, &k, 22, RECORDS.len(), target, &|_| true, &|i, c, a, held| {
        let on = STACKS.with_borrow(|s| s[role].contains(&i));
        sleeve(jw, c, if held { a } else { 1.0 }, if held { 1.0 } else { a }, i, on && !held, m);
        if !held && a > 0.0 {
            text(Style::Small.px(11.0 * m).fit(RECORDS[i].0, 72.0 * m).tint(CREAM), RECORDS[i].0, c + vec2(0.0, 42.0 * m), 0.5);
        }
    });
    if let Some(i) = used {
        STACKS.with_borrow_mut(|s| {
            s[role].retain(|&r| r != i);
            s[role].push(i);
        });
        DROPPED.set(get_time());
    }
    back
}
