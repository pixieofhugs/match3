//! Design prototype (#651): the focus seal as a stamped wax seal in the moonlit line, and its break as a moment.
//! Not for merge. Switches: SIGILS_WAX=rose (else sun wax), SIGILS_SEALT=s pins the break s seconds in.
use super::*;
use std::cell::Cell;
use std::f32::consts::PI;

thread_local! { static TAP: Cell<Option<f32>> = const { Cell::new(None) }; }

const MOON: Color = hex(0x2a1f66); // night-violet shade

/// (wax, light line) for the chosen wax.
fn colours() -> (Color, Color) {
    if std::env::var("SIGILS_WAX").as_deref() == Ok("rose") {
        (hex(0xe0507f), GEMS[0])
    } else {
        (hex(0xf0b440), GEMS[2])
    }
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

/// The wax puddle's edge: radius at angle `a`, a little uneven like poured wax.
fn edge(r: f32, a: f32) -> f32 {
    r * (1.0 + 0.045 * (3.0 * a + 0.7).sin() + 0.035 * (7.0 * a + 2.1).sin() + 0.02 * (11.0 * a + 4.0).sin())
}

fn blob(c: Vec2, r: f32, grow: f32, col: Color) {
    let n = 56;
    let p = |i: usize| {
        let a = i as f32 * TAU / n as f32;
        c + Vec2::from_angle(a) * (edge(r, a) + grow)
    };
    for i in 0..n {
        draw_triangle(c, p(i), p(i + 1), col);
    }
}

/// Points along the arc of circle (c, r) from angle a to angle b, taking the way round that passes angle `via`.
fn arc_via(c: Vec2, r: f32, a: f32, b: f32, via: f32, n: usize) -> Vec<Vec2> {
    let norm = |x: f32| x.rem_euclid(TAU);
    let ccw = norm(b - a);
    let span = if norm(via - a) < ccw { ccw } else { ccw - TAU };
    (0..=n).map(|i| c + Vec2::from_angle(a + span * i as f32 / n as f32) * r).collect()
}

/// A solid crescent: circle (c, r) with a smaller circle bitten out of its upper right.
fn crescent(c: Vec2, r: f32, col: Color) {
    let (c1, r1) = (c + vec2(0.38, -0.3) * r, r * 0.8);
    let d = c1 - c;
    let (dl, u) = (d.length(), d.normalize());
    let a = (r * r - r1 * r1 + dl * dl) / (2.0 * dl);
    let h = (r * r - a * a).max(0.0).sqrt();
    let (p, q) = (c + u * a + u.perp() * h, c + u * a - u.perp() * h);
    let away = (-u).to_angle();
    let outer = arc_via(c, r, (p - c).to_angle(), (q - c).to_angle(), away, 24);
    let inner = arc_via(c1, r1, (p - c1).to_angle(), (q - c1).to_angle(), away, 24);
    for i in 0..24 {
        draw_triangle(outer[i], outer[i + 1], inner[i], col);
        draw_triangle(outer[i + 1], inner[i + 1], inner[i], col);
    }
}

/// The house sigil: a crescent moon cradling a four-point star.
fn sigil(c: Vec2, r: f32, col: Color) {
    crescent(c + vec2(-0.12, 0.08) * r, r * 0.62, col);
    jewel::sparkle(c + vec2(0.3, -0.28) * r, r * 0.62, 0.0, col);
}

/// The whole seal, radius `r`. `ready` lights it like a lantern from inside (the bible's ready state); `press` squashes it.
pub fn art(jw: &Jewels, at: Vec2, r: f32, ready: f32, press: f32, t: f32, m: f32) {
    let (wax, line) = colours();
    let r = r * (1.0 - 0.07 * press);
    let shade = mix(wax, MOON, 0.5);
    let floor = mix(wax, MOON, 0.18);
    let lit = mix(wax, WHITE, 0.55);
    if ready > 0.0 {
        let b = 0.8 + 0.2 * (t * 2.2).sin();
        jw.glow(at, r * 2.6, fade(line, 0.42 * ready * b));
    }
    blob(at + vec2(1.5, 2.5) * m, r, 1.5 * m, fade(SHADOW, 0.55));
    // the light line: mana colour outside, a pale core in
    blob(at, r, 2.2 * m, line);
    blob(at, r, 1.0 * m, mix(line, WHITE, 0.7));
    // body lit from the moon at top left; its lower right edge falls into violet
    blob(at, r, 0.0, shade);
    blob(at + vec2(-0.05, -0.06) * r, r * 0.93, 0.0, wax);
    // the stamp well, pressed in: shadow on its upper left lip, light on its lower right
    let well = r * 0.66;
    draw_circle(at.x + 0.9 * m, at.y + 0.9 * m, well, lit);
    draw_circle(at.x - 0.7 * m, at.y - 0.7 * m, well, shade);
    draw_circle(at.x, at.y, well * 0.94, floor);
    // the sigil stands proud of the floor
    sigil(at + vec2(0.9, 0.9) * m, well, shade);
    sigil(at + vec2(-0.5, -0.5) * m, well, lit);
    sigil(at, well, mix(wax, WHITE, 0.15));
    if ready > 0.0 {
        jw.glow(at, well * 1.2, fade(mix(line, WHITE, 0.5), 0.35 * ready));
    }
    // gloss: a moonlit streak on the upper left rim and a pin of light
    draw_arc(at.x, at.y, 32, r * 0.8, 195.0, 2.2 * m, 55.0, fade(WHITE, 0.55));
    draw_circle(at.x - r * 0.52, at.y - r * 0.5, 1.6 * m, fade(WHITE, 0.85));
}

/// Three crack paths from the centre to the rim, each a few jagged points; angles spread round the seal.
fn cracks(r: f32) -> [[Vec2; 5]; 3] {
    std::array::from_fn(|k| {
        let a0 = (-100.0f32 + 120.0 * k as f32 + [4.0, -9.0, 7.0][k]).to_radians();
        std::array::from_fn(|j| {
            let f = j as f32 / 4.0;
            let jit = if j == 0 || j == 4 { 0.0 } else { [0.22, -0.28, 0.18][(j + k) % 3] };
            let a = a0 + jit;
            Vec2::from_angle(a) * (if j == 4 { edge(r, a) + 1.0 } else { r * f })
        })
    })
}

/// The seal breaking, `e` seconds after the tap, paying `n` moves. Returns how far "+n" has counted (0..=1).
pub fn breaking(jw: &Jewels, at: Vec2, r: f32, e: f32, n: u32, t: f32, m: f32) -> f32 {
    let (wax, line) = colours();
    let cr = cracks(r);
    // 1. press in (0 to 0.12), held until it splits
    let press = ease_out(e / 0.1);
    // 2. the cracks run out from the stamp, glowing (0.08 to 0.3)
    let run = ((e - 0.08) / 0.22).clamp(0.0, 1.0);
    // 3. the pieces pop apart on arcs and fade (from 0.32)
    let fly = ease_out((e - 0.32) / 0.6);
    if e < 0.32 {
        art(jw, at, r, 1.0 + run, press, t, m);
        jw.glow(at, r * (0.8 + 1.6 * run), fade(GLOW_SUN, 0.6 * run));
        for c in &cr {
            let seg = run * 4.0;
            for j in 0..4 {
                let f = (seg - j as f32).clamp(0.0, 1.0);
                if f <= 0.0 {
                    continue;
                }
                let (a, b) = (at + c[j] * (1.0 - 0.07 * press), at + c[j].lerp(c[j + 1], f) * (1.0 - 0.07 * press));
                draw_line(a.x, a.y, b.x, b.y, 3.2 * m, fade(line, 0.9));
                draw_line(a.x, a.y, b.x, b.y, 1.3 * m, WHITE);
            }
        }
    } else {
        // light spills out where the seal was: a quick flash, a ring that runs out, settling to a warm glow
        let flash = (1.0 - (e - 0.32) / 0.35).clamp(0.0, 1.0);
        jw.glow(at, r * (2.0 + 1.4 * fly), fade(GLOW_SUN, 0.35 + 0.5 * flash));
        jw.glow(at, r * 1.1, fade(WHITE, 0.6 * flash));
        let ring = ((e - 0.32) / 0.45).clamp(0.0, 1.0);
        if ring < 1.0 {
            draw_circle_lines(at.x, at.y, r * (0.9 + 1.5 * ease_out(ring)), 2.0 * m * (1.0 - ring), fade(line, 1.0 - ring));
        }
        // three wedges between the cracks
        let shade = mix(wax, MOON, 0.5);
        for k in 0..3 {
            let (c0, c1) = (&cr[k], &cr[(k + 1) % 3]);
            let (a0, mut a1) = (c0[4].to_angle(), c1[4].to_angle());
            if a1 <= a0 {
                a1 += TAU;
            }
            let mut pts: Vec<Vec2> = c0.to_vec();
            for i in 1..12 {
                let a = a0 + (a1 - a0) * i as f32 / 12.0;
                pts.push(Vec2::from_angle(a) * edge(r, a));
            }
            pts.extend(c1.iter().rev());
            let mid = Vec2::from_angle((a0 + a1) / 2.0);
            let spin = [-1.0, 1.0, -0.6][k] * 0.9 * fly;
            let off = mid * r * 1.5 * fly + vec2(0.0, r * (1.6 * fly * fly - 0.9 * fly));
            let alpha = 1.0 - ((fly - 0.45) / 0.55).clamp(0.0, 1.0);
            let s = 1.0 - 0.25 * fly;
            let place = |p: Vec2| at + off + Vec2::from_angle(spin).rotate(p * s * 0.93);
            let centre = place(mid * r * 0.35);
            let ring: Vec<Vec2> = pts.iter().map(|&p| place(p)).collect();
            for (grow, col) in [(1.8 * m, fade(line, alpha)), (0.0, fade(shade, alpha))] {
                for i in 0..ring.len() {
                    let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                    let push = |v: Vec2| v + (v - centre).normalize_or_zero() * grow;
                    draw_triangle(centre, push(p), push(q), col);
                }
            }
            for i in 0..ring.len() {
                let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                let inner = |v: Vec2| centre + (v - centre) * 0.9 + vec2(-0.6, -0.8) * m;
                draw_triangle(centre, inner(p), inner(q), fade(wax, alpha));
            }
            // the broken faces still glow
            for c in [c0, c1] {
                for j in 0..4 {
                    let (a, b) = (place(c[j]), place(c[j + 1]));
                    draw_line(a.x, a.y, b.x, b.y, 1.4 * m, fade(mix(line, WHITE, 0.6), alpha));
                }
            }
        }
        // a few earned sparkles kick out with the pieces
        for i in 0..6 {
            let a = (i as f32 * 60.0 + 20.0).to_radians();
            let p = at + Vec2::from_angle(a) * r * (0.6 + 2.0 * fly);
            let f = 1.0 - ((e - 0.32) / 0.7).clamp(0.0, 1.0);
            if f > 0.0 {
                jewel::sparkle(p, 9.0 * m * f, 0.0, fade(SUN_GOLD, f));
            }
        }
    }
    // 4. "+n" rises out of the light and counts up (0.4 to 0.85), with a little overshoot
    let count = ((e - 0.4) / 0.45).clamp(0.0, 1.0);
    if e > 0.38 {
        let pop = ((e - 0.38) / 0.25).clamp(0.0, 1.0);
        let s = 0.6 + 0.4 * pop + 0.12 * (pop * PI).sin();
        let shown = (n as f32 * ease_out(count)).round() as u32;
        let y = at.y + 9.0 * m - 6.0 * m * ease_out(pop);
        let gone = ((e - 0.9) / 0.2).clamp(0.0, 1.0); // it dissolves into the motes that carry it to the total
        if gone < 1.0 {
            text(Style::BigNumber.px(26.0 * m * s * (1.0 - 0.3 * gone)).tint(fade(SUN_GOLD, pop * (1.0 - gone))), &format!("+{shown}"), vec2(at.x, y), 0.5);
        }
    }
    count
}

/// FocusDone's hero seal (takes `parts::wax_seal`'s place). True on the tap that breaks it.
/// Returns (tapped, how much of the roll the total line should show so far).
pub fn hero(jw: &Jewels, at: Vec2, r: f32, roll: Option<u32>, now: f32, m: f32) -> (bool, f32) {
    let pinned = std::env::var("SIGILS_SEALT").ok().and_then(|v| v.parse::<f32>().ok());
    match roll {
        None if pinned.is_none() => {
            art(jw, at, r, 1.0, 0.0, now, m);
            let tap = tapped(Rect::new(at.x - r * 1.6, at.y - r * 1.6, r * 3.2, r * 3.2));
            if tap {
                TAP.set(Some(now));
            }
            (tap, 0.0)
        }
        _ => {
            let e = pinned.unwrap_or_else(|| TAP.get().map_or(99.0, |s| now - s));
            let n = roll.unwrap_or(12);
            let count = breaking(jw, at, r, e, n, now, m);
            // the moves fly from the light to the total line (0.85 to 1.35): what you get, going where it lands
            let go = (e - 0.85) / 0.5;
            if (0.0..1.0).contains(&go) {
                for i in 0..5 {
                    let f = (go * 1.4 - i as f32 * 0.1).clamp(0.0, 1.0);
                    if f <= 0.0 || f >= 1.0 {
                        continue;
                    }
                    let to = vec2(at.x + (i as f32 - 2.0) * 14.0 * m, at.y + 84.0 * m);
                    let p = at.lerp(to, ease_out(f)) + vec2((i as f32 - 2.0) * 10.0 * m * (f * PI).sin(), 0.0);
                    jw.glow(p, 10.0 * m, fade(GLOW_SUN, 0.8));
                    jewel::sparkle(p, 6.0 * m, 0.0, SUN_GOLD);
                }
            }
            (false, if e > 1.2 { 1.0 } else { 0.0 } * count)
        }
    }
}

/// The "+N" pop on the total line as the moves land: 0 to 1 over 0.3s from 1.2s after the tap.
pub fn landed(now: f32) -> f32 {
    let e = std::env::var("SIGILS_SEALT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or_else(|| TAP.get().map_or(99.0, |s| now - s));
    ((e - 1.2) / 0.3).clamp(0.0, 1.0)
}

/// FocusSetup's small seal, waiting at the spell's foot: the same art, unlit.
pub fn waiting(jw: &Jewels, at: Vec2, r: f32, t: f32, m: f32) {
    art(jw, at, r, 0.0, 0.0, t, m);
}
