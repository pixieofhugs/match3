//! FocusDone's sealed bonus as the spell's last cast (#651). The finished circle holds its gathered magic in the centre;
//! a tap casts it, the magic is released, and "+n" flies into the total. SIGILS_SEALT=s pins the cast s seconds in.
use crate::dev::dev;
use super::*;
use std::f32::consts::PI;

/// The cast's own state, owned by FocusDone's `FocusDoneUi` (#1722).
#[derive(Default)]
pub struct LastCastUi {
    /// When the tap cast the spell.
    tap: Option<f32>,
}

/// How long the cast runs after the tap.
const CAST_SECS: f32 = 1.5;

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

use super::spell_rune_at as rune_at;

/// An eight-point star: the gathered spell's knot.
pub(super) fn knot(c: Vec2, s: f32, spin: f32, col: Color) {
    jewel::sparkle(c, s, spin, col);
    jewel::sparkle(c, s * 0.62, spin + 45.0, col);
}

/// The magic gathered and waiting: threads of each rune's colour run in to a golden knot at the centre.
/// `rush` (0..1) speeds and brightens the threads as the cast begins; `squeeze` pulls the knot in.
fn gathered(jw: &Jewels, c: Vec2, rad: f32, rush: f32, squeeze: f32, t: f32, m: f32) {
    let b = 0.8 + 0.2 * (t * 2.2).sin();
    jw.glow(c, rad * (0.9 + 0.3 * rush), fade(GLOW_SUN, (0.45 + 0.4 * rush) * b));
    let speed = 0.45 + 2.5 * rush;
    for (i, &gem) in GEMS.iter().enumerate().take(6) {
        let from = rune_at(c, rad, i);
        for k in 0..5 {
            let f = (t * speed + k as f32 / 5.0 + i as f32 * 0.13).fract(); // 0 at the rune, 1 at the centre
            let p = from.lerp(c, f) + (from - c).perp().normalize() * (f * PI).sin() * 6.0 * m; // a slight curl
            let col = mix(gem, SUN_GOLD, f);
            let a = (f * PI).sin() * (0.7 + 0.3 * rush);
            jw.glow(p, (7.0 + 5.0 * rush) * m, fade(col, 0.6 * a));
            draw_circle(p.x, p.y, (1.4 + 0.8 * rush) * m, fade(mix(col, WHITE, 0.5), a));
        }
    }
    let s = rad * 0.3 * (1.0 + 0.06 * (t * 2.2).sin()) * (1.0 - 0.45 * squeeze);
    jw.glow(c, s * 2.2, fade(SUN_GOLD, 0.55 + 0.3 * squeeze));
    knot(c, s, t * 12.0 + 200.0 * squeeze, SUN_GOLD);
    knot(c, s * 0.55, t * 12.0 + 200.0 * squeeze, WHITE);
}

/// The cast, `e` seconds after the tap, paying `n`.
fn casting(jw: &Jewels, c: Vec2, rad: f32, e: f32, n: u32, t: f32, m: f32) {
    // 1. gather (0 to 0.3): the threads rush in and the knot tightens
    let rush = ease_out(e / 0.15);
    let squeeze = ease_out(e / 0.3);
    // 2. close the circle (0.1 to 0.35): a gold line runs round the rim, each rune flares as it passes
    let close = ((e - 0.1) / 0.25).clamp(0.0, 1.0);
    if e < 0.38 {
        gathered(jw, c, rad, rush, squeeze, t, m);
    }
    if close > 0.0 && e < 0.7 {
        let a = 1.0 - ((e - 0.45) / 0.25).clamp(0.0, 1.0);
        draw_arc(c.x, c.y, 96, rad * 1.04, -90.0, 4.0 * m, close * 360.0, fade(GLOW_SUN, 0.5 * a));
        draw_arc(c.x, c.y, 96, rad * 1.04 + 1.2 * m, -90.0, 1.6 * m, close * 360.0, fade(WHITE, 0.9 * a));
        for (i, &gem) in GEMS.iter().enumerate().take(6) {
            let at = (i as f32 + 0.5) / 6.0; // the rune's place round the rim
            let pop = 1.0 - ((close - at) / 0.35).clamp(0.0, 1.0);
            if close >= at && pop > 0.0 {
                let p = rune_at(c, rad, i);
                jw.glow(p, 40.0 * m * (0.5 + 0.5 * pop), fade(gem, 0.8 * pop));
                jewel::sparkle(p, 16.0 * m * pop, t * 90.0, fade(WHITE, pop));
            }
        }
    }
    // 3. release (from 0.35): a flash, the knot bursts open, a ring of light runs out past the rim
    let go = e - 0.35;
    if go > 0.0 {
        let flash = (1.0 - go / 0.3).clamp(0.0, 1.0);
        let out = 1.0 - ((e - 1.0) / 0.5).clamp(0.0, 1.0); // gone by 1.5s: nothing left over
        jw.glow(c, rad * (0.8 + 1.2 * ease_out(go / 0.5)), fade(GLOW_SUN, (0.25 + 0.55 * flash) * out));
        jw.glow(c, rad * 0.5, fade(WHITE, 0.7 * flash));
        let burst = ease_out(go / 0.35);
        if burst < 1.0 {
            knot(c, rad * (0.17 + 0.6 * burst), t * 12.0 + 200.0 + 160.0 * burst, fade(SUN_GOLD, 1.0 - burst));
        }
        let ring = (go / 0.5).clamp(0.0, 1.0);
        if ring < 1.0 {
            draw_circle_lines(c.x, c.y, rad * (0.3 + 1.0 * ease_out(ring)), 2.4 * m * (1.0 - ring), fade(SUN_GOLD, 1.0 - ring));
        }
        // earned sparkles thrown out between the runes
        let f = 1.0 - (go / 0.6).clamp(0.0, 1.0);
        for i in 0..6 {
            let p = c + Vec2::from_angle(i as f32 * TAU / 6.0 - TAU / 4.0) * rad * (0.25 + 0.75 * ease_out(go / 0.6));
            if f > 0.0 {
                jewel::sparkle(p, 9.0 * m * f, 0.0, fade(SUN_GOLD, f));
            }
        }
    }
    // 4. "+n" rises out of the light and counts up (0.42 to 0.85), then turns into the motes that carry it down
    if e > 0.4 {
        let count = ((e - 0.42) / 0.43).clamp(0.0, 1.0);
        let pop = ((e - 0.4) / 0.25).clamp(0.0, 1.0);
        let gone = ((e - 0.9) / 0.2).clamp(0.0, 1.0);
        if gone < 1.0 {
            let s = (0.6 + 0.4 * pop + 0.12 * (pop * PI).sin()) * (1.0 - 0.3 * gone);
            let shown = (n as f32 * ease_out(count)).round() as u32;
            let y = c.y + 10.0 * m - 6.0 * m * ease_out(pop);
            text(Style::BigNumber.px(30.0 * m * s).tint(fade(SUN_GOLD, pop * (1.0 - gone))), &format!("+{shown}"), vec2(c.x, y), 0.5);
        }
    }
}

/// True while a tapped cast plays (#1455): a tap then finishes it.
pub fn running(ui: &LastCastUi, now: f32) -> bool {
    ui.tap.is_some_and(|s| now - s < CAST_SECS)
}

/// Ends the cast at once: the total is in and the circle rests lit.
pub fn finish(ui: &mut LastCastUi) {
    ui.tap = Some(-1000.0);
}

fn elapsed(ui: &LastCastUi, now: f32) -> f32 {
    dev().sealt.clone().and_then(|v| v.parse::<f32>().ok()).unwrap_or_else(|| ui.tap.map_or(99.0, |s| now - s))
}

/// FocusDone's spell circle centre at `c` (radius `rad`): the gathered magic while the bonus waits, the cast once tapped.
/// `to` is where the total line sits. True on the tap that casts it.
#[allow(clippy::too_many_arguments)]
pub fn hero(ui: &mut LastCastUi, jw: &Jewels, c: Vec2, rad: f32, to: Vec2, roll: Option<u32>, now: f32, m: f32) -> bool {
    if roll.is_none() && dev().sealt.is_none() {
        gathered(jw, c, rad, 0.0, 0.0, now, m);
        let tap = tapped(Rect::new(c.x - rad, c.y - rad, rad * 2.0, rad * 2.0));
        if tap {
            ui.tap = Some(now);
        }
        return tap;
    }
    let e = elapsed(ui, now);
    if e >= CAST_SECS {
        return false; // cast, or the roll was taken before she came back: the plain lit circle
    }
    casting(jw, c, rad, e, roll.unwrap_or(12), now, m);
    // the moves fly from the light to the total line (0.85 to 1.35): what you get, going where it lands
    let go = (e - 0.85) / 0.5;
    if (0.0..1.0).contains(&go) {
        for i in 0..5 {
            let f = (go * 1.4 - i as f32 * 0.1).clamp(0.0, 1.0);
            if f <= 0.0 || f >= 1.0 {
                continue;
            }
            let end = to + vec2((i as f32 - 2.0) * 14.0 * m, 0.0);
            let p = c.lerp(end, ease_out(f)) + vec2((i as f32 - 2.0) * 10.0 * m * (f * PI).sin(), 0.0);
            jw.glow(p, 10.0 * m, fade(GLOW_SUN, 0.8));
            jewel::sparkle(p, 6.0 * m, 0.0, SUN_GOLD);
        }
    }
    false
}

/// The "+N" landing on the total line: 0 to 1 over 0.3s from 1.2s after the tap.
pub fn landed(ui: &LastCastUi, now: f32) -> f32 {
    ((elapsed(ui, now) - 1.2) / 0.3).clamp(0.0, 1.0)
}

/// Seconds since the "+N" finished landing (`landed` reached 1).
pub fn since_landed(ui: &LastCastUi, now: f32) -> f32 {
    elapsed(ui, now) - 1.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_finishes_a_running_cast_at_once() {
        let mut ui = LastCastUi { tap: Some(10.0) };
        assert!(running(&ui, 10.5) && landed(&ui, 10.5) < 1.0, "mid-cast");
        finish(&mut ui);
        assert!(!running(&ui, 10.6) && landed(&ui, 10.6) == 1.0 && since_landed(&ui, 10.6) > 2.4, "landed and the reveal is over");
    }
}
