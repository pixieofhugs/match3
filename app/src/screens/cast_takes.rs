#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]
//! Design prototype for #660 (never lands), `SIGILS_CAST=1`: the focus spell as ONE thing, a starling drawn in stars.
//! Motion rules (World Zero, and the vote's lessons): the resting sky is still; each new star is one short beat (a mote
//! leaves her book, arcs up, the star winds in, blooms, its thread draws, then everything holds); lit stars breathe on
//! their own uneven clocks; the finish is the one big move (the bird wakes and beats its wing once).
//! `SIGILS_CAST_EVERY=secs` lights a star every `secs` from launch, for filming.
use super::*;

/// The starling's outline, traced in lighting order like a pen: (x, y) in units of the sky's half-width, the star it
/// threads back to. The last star is her eye: it opens, and the bird wakes.
const BIRD: [(f32, f32, Option<usize>); 22] = [
    (-0.98, 0.03, None), // beak tip
    (-0.80, -0.05, Some(0)), // beak
    (-0.70, -0.17, Some(1)), // forehead
    (-0.53, -0.23, Some(2)), // crown
    (-0.37, -0.15, Some(3)), // nape
    (-0.24, -0.13, Some(4)), // wing, front base
    (-0.32, -0.46, Some(5)), // wing, leading edge
    (-0.17, -0.78, Some(6)), // wing, leading edge
    (0.12, -0.96, Some(7)), // wing tip
    (0.13, -0.70, Some(8)), // feather notch
    (0.38, -0.74, Some(9)), // feather tip
    (0.30, -0.40, Some(10)), // wing, trailing edge
    (0.22, -0.08, Some(11)), // wing, back base
    (0.48, -0.02, Some(12)), // rump
    (0.94, -0.14, Some(13)), // tail tip
    (0.78, 0.06, Some(14)), // tail notch
    (0.92, 0.26, Some(15)), // tail tip
    (0.42, 0.18, Some(16)), // under the tail
    (0.04, 0.30, Some(17)), // belly
    (-0.40, 0.25, Some(18)), // breast
    (-0.70, 0.15, Some(19)), // throat
    (-0.60, -0.06, None), // her eye
];
/// Threads beyond each star's own: (a, b), drawn once both are lit. The throat closes the outline at the beak.
const EXTRA: [(usize, usize); 1] = [(20, 0)];
/// The stars that get a cross sparkle: the wing tip, a tail tip, the eye.
const BRIGHT: [usize; 3] = [8, 14, 21];
/// The wing's stars, and the two it hinges between.
const WING: std::ops::RangeInclusive<usize> = 6..=11;
const HINGE: (usize, usize) = (5, 12);
/// One star's beat: the mote's flight, then the bloom, then the thread.
const FLY: f32 = 0.95;
const BLOOM: f32 = 0.7;
const THREAD: f32 = 0.8;

thread_local! {
    static SEEN: std::cell::Cell<(usize, f32)> = const { std::cell::Cell::new((usize::MAX, 0.0)) };
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How many of the bird's stars are lit, and seconds since the newest lit (its beat plays from 0).
fn progress(lit_min: usize, n_min: usize, t: f32) -> (usize, f32) {
    if let Some(every) = std::env::var("SIGILS_CAST_EVERY").ok().and_then(|v| v.parse::<f32>().ok()) {
        let k = (((t - 0.5) / every).floor() as i32 + 1).clamp(0, BIRD.len() as i32) as usize;
        let born = 0.5 + (k.max(1) - 1) as f32 * every;
        return (k, if k == 0 { 99.0 } else { t - born });
    }
    let k = (lit_min * BIRD.len() / n_min.max(1)).min(BIRD.len());
    let (was, _) = SEEN.get();
    if k != was {
        SEEN.set((k, if was == usize::MAX { t - 99.0 } else { t }));
    }
    (k, t - SEEN.get().1)
}

/// The sky: the bird (lit and still to come), the clock under it. `book` is where her motes leave from.
pub fn sky(jw: &Jewels, k: &Mock, lit_min: usize, n_min: usize, clock: &str, paid: &str, book: Vec2, t: f32) {
    let m = k.m;
    let (c, s) = (k.p(195.0, 270.0), 150.0 * m);
    let (lit, age) = progress(lit_min, n_min, t);
    let done = lit == BIRD.len();
    // the finish: the bird wakes 1.2 s after its last star, beats its wing once, then breathes
    let wake = if done { age - (FLY + BLOOM + THREAD) } else { -1.0 };
    let flap = if wake > 0.0 { (wake / 1.4).min(1.0) } else { 0.0 };
    let beat = -(flap * TAU).sin() * (1.0 - flap) * 0.45; // one wing beat that dies away
    let at = |i: usize| {
        let (x, y, _) = BIRD[i];
        let mut p = vec2(x, y);
        if WING.contains(&i) {
            // the wing turns about its hinge
            let root = (vec2(BIRD[HINGE.0].0, BIRD[HINGE.0].1) + vec2(BIRD[HINGE.1].0, BIRD[HINGE.1].1)) / 2.0;
            p = root + Vec2::from_angle(beat).rotate(p - root);
        }
        c + p * s
    };
    let all_glow = if wake > 0.0 { ease(wake / 0.6) * (1.0 - ease((wake - 1.6) / 2.0)) } else { 0.0 };
    jw.glow(c, s * 1.5, fade(GLOW_MANA, 0.05 + 0.1 * lit as f32 / BIRD.len() as f32 + 0.2 * all_glow));

    // threads: settled ones soft; the newest draws itself with a bright head
    let thread = |a: usize, b: usize, born: f32| {
        let (p0, p1) = (at(a), at(b));
        let u = ease((born - FLY - BLOOM * 0.4) / THREAD);
        if u <= 0.0 {
            return;
        }
        let e = p0.lerp(p1, u);
        let a = 0.42 + 0.4 * (1.0 - ease((born - FLY - THREAD - 0.6) / 1.5)) + 0.35 * all_glow;
        draw_line(p0.x, p0.y, e.x, e.y, 1.3 * m, fade(SILVER_PALE, a.min(0.95)));
        if u < 1.0 {
            jw.glow(e, 10.0 * m, fade(WHITE, 0.8));
        }
    };
    let born = |i: usize| if i + 1 == lit { age } else { 99.0 };
    for i in 0..lit {
        if let Some(p) = BIRD[i].2 {
            thread(p, i, born(i));
        }
    }
    for (a, b) in EXTRA {
        if a < lit && b < lit {
            thread(a, b, born(a.max(b)));
        }
    }

    for i in 0..BIRD.len() {
        let p = at(i);
        if i >= lit {
            // the stars still to come: faint, so the shape is a promise, not a diagram
            draw_circle(p.x, p.y, 1.5 * m, fade(SILVER, 0.24));
            continue;
        }
        let b = born(i);
        // its own clock: period 2.6-4.6 s, phase from its index, so no two breathe together
        let period = 2.6 + (i as f32 * 0.618).fract() * 2.0;
        let breathe = 0.82 + 0.18 * (t * TAU / period + i as f32 * 2.1).sin();
        let size = if b < FLY {
            // wind-up: the dim point draws in as the mote nears
            1.5 * (1.0 - 0.4 * ease(b / FLY))
        } else {
            let u = ((b - FLY) / BLOOM).min(1.0);
            2.8 * crate::screens::focus_run::back_out(u).max(0.0) * if u < 1.0 { 1.0 + 0.3 * (1.0 - u) } else { 1.0 }
        } * m;
        let flare = if b > FLY { 1.0 - ease((b - FLY) / 1.4) } else { 0.0 };
        let near = (b - FLY).abs() < 0.12;
        jw.glow(p, (12.0 + 22.0 * flare + 6.0 * all_glow) * m * breathe, fade(GLOW_MANA, 0.55 + 0.35 * flare + if near { 0.2 } else { 0.0 }));
        draw_circle(p.x, p.y, size * breathe.sqrt(), WHITE);
        if b > FLY {
            // one ring goes out as it blooms
            let r = (b - FLY) / 0.9;
            if r < 1.0 {
                draw_circle_lines(p.x, p.y, (4.0 + 24.0 * ease(r)) * m, 1.2 * m, fade(SILVER_PALE, 0.8 * (1.0 - r)));
            }
        }
        if BRIGHT.contains(&i) && b > FLY + 0.2 {
            jewel::sparkle(p, 11.0 * m * breathe, 0.0, WHITE);
        }
    }

    // the mote: leaves her book, arcs up into the sky, trailing light
    if lit > 0 && age < FLY {
        let to = at(lit - 1);
        let ctrl = (book + to) / 2.0 + vec2(-60.0 * m, -40.0 * m);
        let q = |u: f32| book.lerp(ctrl, u).lerp(ctrl.lerp(to, u), u);
        let u = ease(age / FLY);
        for j in 0..8 {
            let v = (u - j as f32 * 0.035).max(0.0);
            let p = q(v);
            draw_circle(p.x, p.y, (2.4 - j as f32 * 0.25) * m, fade(GLOW_MANA, 0.9 - j as f32 * 0.11));
        }
        jw.glow(q(u), 14.0 * m, fade(WHITE, 0.7));
    }

    // the clock, quiet under the sky
    text(Style::BigNumber.px(34.0 * m).tint(CREAM), clock, k.p(195.0, 418.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(LABEL), paid, k.p(195.0, 440.0), 0.5);
}

/// Level-end prototype (#660), `SIGILS_CAST=1`: Win's spell as one held breath, then one burst. Seconds from Win.
pub const WIN_BURST: f32 = 2.15;
/// When each colour's light leaves the board: uneven, so it reads as gathering, not a loader.
const WIN_LEAVE: [f32; 6] = [0.4, 0.61, 0.77, 1.01, 1.14, 1.35];
const WIN_FLY: f32 = 0.7;

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(4)
}

/// The hero: six lights (one per colour) rise from `from` on the board into their runes, the spell draws in, then
/// casts once: halo, two rings, the dial turning as it opens, the sigil popping past full size and settling.
pub fn win_hero(jw: &Jewels, from: [Vec2; 6], c: Vec2, rad: f32, t: f32, now: f32, m: f32) {
    // today's pace: the gather fits Win's 0.45 s before the spell goes off, the burst runs 1.4x
    let t = if t < 0.45 { t * WIN_BURST / 0.45 } else { WIN_BURST + (t - 0.45) * 1.4 };
    let landed = WIN_LEAVE.iter().filter(|&&s| t >= s + WIN_FLY).count();
    let b = t - WIN_BURST;
    // wind-up: the spell draws in and dims its glow; then pops past full and settles
    let squeeze = ease((t - (WIN_BURST - 0.35)) / 0.35) * if b < 0.0 { 1.0 } else { 0.0 };
    let pop = if b > 0.0 { jewel::keys((b / 0.7).min(1.0), &[(0.0, 0.0), (0.3, 1.0), (1.0, 0.0)]) } else { 0.0 };
    let r = rad * (1.0 - 0.06 * squeeze + 0.07 * pop);

    // the resting rays come in as it casts: soft beams, brightest at the spell and fading to nothing, feathered sides
    let rays = ease(b / 1.0);
    if rays > 0.0 {
        let a = 0.15 * rays;
        let mut mesh = Mesh { vertices: vec![], indices: vec![], texture: None };
        for i in 0..12u16 {
            let a0 = (i as f32 * 30.0).to_radians() + now * TAU / 120.0;
            let (len, half) = (1100.0 * m, 7f32.to_radians()); // past the screen's edge, so no beam shows its end
            let v = |d: f32, r: f32, al: f32| {
                let q = c + Vec2::from_angle(a0 + d) * r;
                macroquad::models::Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, fade(SILVER, al))
            };
            let o = mesh.vertices.len() as u16;
            mesh.vertices.extend([v(0.0, rad * 0.6, a), v(-half, len, 0.0), v(0.0, len, a * 0.25), v(half, len, 0.0)]);
            mesh.indices.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
        }
        draw_mesh(&mesh);
    }
    if b > 0.0 {
        let e = ease_out(b / 1.6);
        jw.glow(c, rad * (1.3 + 1.5 * e), fade(CREAM_GLOW, 0.8 * (1.0 - ease_out(b / 1.3))));
    }
    // the dial: a ring of ticks that turns into place as it opens, then stays as quiet ornament
    if b > 0.0 {
        let e = ease_out(b / 1.6);
        let (dr, turn) = (rad * (1.1 + 0.16 * e), (-55.0 * (1.0 - e)).to_radians() + now * TAU / 200.0);
        let a = 0.95 * (b / 0.25).min(1.0) * (1.0 - 0.6 * ease((b - 0.6) / 1.0));
        for i in 0..36 {
            let d = Vec2::from_angle(i as f32 * TAU / 36.0 + turn);
            let long = if i % 3 == 0 { 9.0 } else { 4.0 } * m;
            let (p, q) = (c + d * dr, c + d * (dr + long));
            draw_line(p.x, p.y, q.x, q.y, 1.4 * m, fade(SILVER_PALE, a));
        }
        draw_circle_lines(c.x, c.y, dr - 3.0 * m, 1.0 * m, fade(SILVER_PALE, a * 0.7));
    }
    super::spell(jw, c, r, 10, (landed * 10).div_ceil(6), super::Spell::Lit, now, m); // today's ten-part weave; rune i lights with light i
    // each rune's arrival: a swell of its colour and one sparkle
    for (i, &s) in WIN_LEAVE.iter().enumerate() {
        let land = t - s - WIN_FLY;
        if land > 0.0 && land < 0.7 {
            let k = 1.0 - land / 0.7;
            let p = super::spell_rune_at(c, r, i);
            jw.glow(p, 46.0 * m * (0.5 + 0.5 * k), fade(GEMS[i], 0.75 * k));
            jewel::sparkle(p, 16.0 * m * k, 0.0, fade(WHITE, k));
        }
    }
    // the lights: one per colour, lifting off the board on a curve, trailing
    for (i, &s) in WIN_LEAVE.iter().enumerate() {
        let u = (t - s) / WIN_FLY;
        let p0 = from[i];
        if u > -0.25 && u < 0.2 {
            jw.glow(p0, 30.0 * m, fade(GEMS[i], 0.7 * (1.0 - (u.abs() / 0.25))));
        }
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let to = super::spell_rune_at(c, r, i);
        let ctrl = vec2(p0.x + (to.x - p0.x) * 0.2 + if p0.x < c.x { -60.0 } else { 60.0 } * m, (p0.y + to.y) / 2.0);
        let q = |v: f32| p0.lerp(ctrl, v).lerp(ctrl.lerp(to, v), v);
        let v = screen::in_out(u);
        for j in 0..7 {
            let w = (v - j as f32 * 0.03).max(0.0);
            let p = q(w);
            draw_circle(p.x, p.y, (3.0 - j as f32 * 0.35) * m, fade(GEMS[i], 0.85 - j as f32 * 0.11));
        }
        jw.glow(q(v), 20.0 * m, fade(GEMS[i], 0.8));
        jewel::sparkle(q(v), 8.0 * m, now * 120.0, WHITE);
    }
    if b > 0.0 {
        // the flash, then two shock rings
        jw.glow(c, rad * 0.7, fade(WHITE, 0.95 * (1.0 - b / 0.35).max(0.0)));
        for (k, (delay, span)) in [(0.0, 1.1), (0.14, 1.35)].into_iter().enumerate() {
            let u = ease_out((b - delay) / span);
            if b > delay && u < 0.995 {
                draw_circle_lines(c.x, c.y, rad * (1.05 + 1.45 * u), (3.5 - k as f32) * m * (1.0 - u), fade(CREAM_GLOW, 1.0 - u));
            }
        }
        // the motes it throws: few, each its own colour, slowing as they go
        for i in 0..12u32 {
            let u = ease_out(b / 1.4);
            if u >= 0.99 {
                break;
            }
            let d = Vec2::from_angle(i as f32 * TAU / 12.0 + 0.26);
            let p = c + d * rad * (0.85 + (0.9 + 0.35 * jewel::hash(i, 7)) * u);
            jw.glow(p, 12.0 * m, fade(GEMS[i as usize % 6], 0.75 * (1.0 - u)));
            jewel::sparkle(p, 6.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
        }
        // the sigil: today's star, popping past full size and breathing
        let pop = jewel::keys((b / 0.5).min(1.0), &[(0.0, 0.0), (0.55, 1.25), (0.8, 0.95), (1.0, 1.0)]);
        light_star(jw, c, 46.0 * m * pop, now);
    }
}

/// A star made of light, not facets: a white-hot core, four long rays that taper and fade to nothing, a fainter
/// diagonal four behind them, a soft cream glow; the long rays twinkle on their own slow clock.
fn light_star(jw: &Jewels, c: Vec2, size: f32, now: f32) {
    if size <= 0.0 {
        return;
    }
    jw.glow(c, size * 1.5, fade(CREAM_GLOW, 0.55));
    let ray = |mesh: &mut Mesh, rot: f32, len: f32, w: f32, a: f32| {
        let v = |q: Vec2, col: Color| macroquad::models::Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, col);
        for i in 0..4 {
            let d = Vec2::from_angle(rot + i as f32 * TAU / 4.0);
            let n = d.perp() * w;
            let o = mesh.vertices.len() as u16;
            mesh.vertices.extend([v(c, fade(WHITE, a)), v(c + d * w * 1.2 + n, fade(CREAM, 0.85 * a)), v(c + d * len, fade(CREAM, 0.0)), v(c + d * w * 1.2 - n, fade(CREAM, 0.85 * a))]);
            mesh.indices.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
        }
    };
    let tw = 0.9 + 0.1 * (now * TAU / 2.7).sin();
    let mut mesh = Mesh { vertices: vec![], indices: vec![], texture: None };
    ray(&mut mesh, TAU / 8.0, size * 0.55, size * 0.07, 0.55);
    ray(&mut mesh, 0.0, size * 1.15 * tw, size * 0.11, 1.0);
    draw_mesh(&mesh);
    jw.glow(c, size * 0.45, fade(WHITE, 0.9));
    draw_circle(c.x, c.y, size * 0.09, WHITE);
}
