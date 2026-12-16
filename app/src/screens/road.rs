//! The way home on Main: generated chibi cloud isles and the castle (app/art/road) up the left of the sky, a thread of
//! gold stars along the road she has walked, and a rose wish-star where she is. Their textures load once, in parts.rs.
use super::*;


/// Isles walked of ten: one per tenth of the levels won.
fn lit_of(wins: u32, total: usize) -> usize {
    (wins as usize * 10 / total.max(1)).min(10)
}

/// Where point `i` (0..=9 the isles, 10 the castle) sits: a cubic bezier up the left of the sky and over her,
/// spaced evenly by arc length. `p` maps mock px to screen.
pub(crate) fn road_at(p: impl Fn(f32, f32) -> Vec2) -> [Vec2; 11] {
    let (p0, p1, p2, p3) = (p(34.0, 420.0), p(-8.0, 100.0), p(170.0, 44.0), p(300.0, 92.0));
    let bez = |t: f32| {
        let u = 1.0 - t;
        p0 * u * u * u + p1 * 3.0 * u * u * t + p2 * 3.0 * u * t * t + p3 * t * t * t
    };
    const N: usize = 2000; // samples: fine enough that the isle gaps match within 2%
    let curve: Vec<Vec2> = (0..=N).map(|j| bez(j as f32 / N as f32)).collect();
    let mut run = vec![0.0f32];
    for w in curve.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).length());
    }
    std::array::from_fn(|i| curve[run.iter().position(|&d| d >= run[N] * i as f32 / 10.0).unwrap_or(N)])
}

/// The castle at the road's end, `h` tall and centred on `c`: Win's garden locket.
pub fn castle_icon(c: Vec2, h: f32) {
    ROAD_TEX.with(|tex| {
        let t = &tex[4];
        let w = h * t.width() / t.height();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// The level of the next board unlock (the first part-1 intro above the levels won, bar the matching tutorial: not a spell), if any is left (#868).
pub fn next_unlock(wins: u32) -> Option<u32> {
    coven_meta::tutorial::INTROS.iter().filter(|i| i.id != "basics:match").map(|i| i.level).find(|&l| l > wins)
}

/// The sealed spell orb's radius, mock px.
pub(crate) const ORB_R: f32 = 18.0;

/// The wish-star over its isle, mock px.
const HERE_AT: Vec2 = vec2(0.0, -30.0);
/// The sealed orb off the wish-star at each lit 0..=6, mock px: the road climbs, so no one offset clears every isle's
/// art, her, and the orb's own label (#931, #944). Checked by `the_orb_and_its_label_clear_the_isles`.
const ORB_AT: [Vec2; 7] = [
    vec2(0.0, 76.0),
    vec2(0.0, 76.0),
    vec2(52.0, 132.0),
    vec2(122.0, -149.0),
    vec2(117.0, -97.0),
    vec2(12.0, -71.0),
    vec2(-10.0, -22.0),
];

/// The sealed orb's centre over `isle` at rest (no bob, no drift), `lit` isles walked.
#[cfg(test)]
pub(crate) fn orb_at(isle: Vec2, lit: usize, m: f32) -> Vec2 {
    isle + (HERE_AT + ORB_AT[lit.min(6)]) * m
}

/// The full Challenge name sits under the orb, or above it on the upper bend.
pub(crate) fn orb_label(c: Vec2, m: f32, lit: usize) -> Rect {
    let dx = if lit <= 1 { 12.0 } else { 0.0 };
    let dy = if lit >= 5 { -37.0 } else { ORB_R + 3.0 };
    Rect::new(c.x + (dx - 42.0) * m, c.y + dy * m, 84.0 * m, 15.0 * m)
}

/// A sealed spell ahead on the road (#868): a night locket holding a dashed star, tied to the wish-star `from` by a dotted thread.
fn sealed_orb(c: Vec2, from: Vec2, level: u32, m: f32, lit: usize, jw: &Jewels) {
    let r = ORB_R * m;
    dotted(&[from, c], 5.0 * m, 0.8 * m, fade(LAMP, 0.5));
    jw.glow(c, r * 1.8, fade(LAMP, 0.25));
    crate::ui::light::sealed_orb(c, r, m);
    let label = orb_label(c, m, lit);
    text(Style::Label.px(13.0 * m).tint(SILVER), &format!("Challenge {level}"), vec2(label.center().x, label.y + 12.0 * m), 0.5);
}

/// The way home on Main: ten isles and the castle, one isle lit per tenth of the levels won. Returns the sealed orb's
/// centre and level when a spell still waits (#868).
pub fn way_home(k: &Mock, jw: &Jewels, t: f32, (wins, total): (u32, usize)) -> Option<(Vec2, u32)> {
    let mut orb = None;
    let m = k.m;
    let lit = lit_of(wins, total);
    let at = road_at(|x, y| k.p(x, y));
    let drift = |i: usize| vec2((t * 0.5 + i as f32 * 1.9).sin() * 1.5, (t * 0.8 + i as f32 * 1.3).sin() * 2.5) * m;
    let isle = |i: usize| at[i] + drift(i);
    ROAD_TEX.with(|tex| {
        // the road: walked, a thread of gold stars with a shimmer running up it; ahead, faint dots
        let shimmer = (t / 3.0).fract() * lit.max(1) as f32; // where the running light is, in isles
        for i in 0..10 {
            let (a, b) = (isle(i), if i == 9 { at[10] + vec2(30.0, 12.0) * m } else { isle(i + 1) });
            if i + 1 < lit {
                for j in 0..7 {
                    let u = (j as f32 + 0.5) / 7.0;
                    let q = a.lerp(b, u) + vec2(0.0, (u * std::f32::consts::PI).sin() * -4.0 * m); // a little arc
                    let near = (1.0 - ((i as f32 + u) - shimmer).abs() * 1.6).max(0.0);
                    let tw = 0.55 + 0.25 * (t * 3.0 + (i * 7 + j) as f32 * 1.7).sin() + 0.6 * near;
                    jw.glow(q, (5.0 + 8.0 * near) * m, fade(STAR_GOLD, 0.5 * tw));
                    jewel::sparkle(q, (2.6 + 3.5 * near) * m, 0.0, fade(ROAD_SPARK, tw.min(1.0)));
                }
            } else {
                dotted(&[a, b], 5.0 * m, 0.8 * m, fade(SILVER, 0.28));
            }
        }
        // the isles, smaller as they climb into the distance; every other one mirrored
        for i in 0..10 {
            let tx = &tex[i % 4];
            let w = (44.0 - 1.4 * i as f32) * m;
            let h = w * tx.height() / tx.width();
            let c = isle(i);
            let (on, next) = (i < lit, i == lit);
            if on {
                jw.glow(c + vec2(0.0, h * 0.15), w * 0.9, fade(STAR_GOLD, 0.35));
            } else if next {
                jw.glow(c, w * (0.8 + 0.15 * (t * 2.2).sin()), GLOW_LAVENDER.with_alpha(0.35)); // the next one beckons
            }
            let tint = if on { WHITE } else if next { ROAD_NEXT } else { ROAD_AHEAD.with_alpha(0.85) };
            draw_texture_ex(tx, c.x - w / 2.0, c.y - h * 0.62, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: i % 2 == 1, ..Default::default() });
            if on {
                // its little thing on top catches the light
                let top = c + vec2(0.0, -h * 0.55);
                jewel::sparkle(top + vec2(if i % 2 == 1 { -5.0 } else { 5.0 }, -3.0) * m, 4.5 * m * (0.5 + 0.5 * (t * 2.6 + i as f32).sin()).max(0.15), 0.0, WHITE);
            }
        }
        // where she is: a rose wish-star over the last isle walked (or waiting at the first)
        let here = isle(lit.saturating_sub(1)) + HERE_AT * m + vec2(0.0, (t * 2.0).sin() * 2.5 * m);
        jw.glow(here, 22.0 * m, fade(PINK, 0.7));
        jewel::sparkle(here, 12.0 * m, t * 20.0, BLUSH);
        jewel::sparkle(here, 7.0 * m, 45.0 + t * 20.0, WHITE);
        if let Some(level) = next_unlock(wins) {
            let c = here + ORB_AT[lit.min(6)] * m;
            sealed_orb(c, here, level, m, lit, jw);
            orb = Some((c, level));
        }

        // the castle: brighter the further she's come, sparkles drifting round its towers
        let castle = &tex[4];
        let cw = 70.0 * m;
        let ch = cw * castle.height() / castle.width();
        let cc = at[10] + vec2(30.0, 22.0) * m + vec2(0.0, (t * 0.6).sin() * 2.0 * m);
        let warm = 0.25 + 0.5 * lit as f32 / 10.0;
        jw.glow(cc, (60.0 + 40.0 * lit as f32 / 10.0) * m, fade(STAR_GOLD, warm));
        draw_texture_ex(castle, cc.x - cw / 2.0, cc.y - ch * 0.7, WHITE, DrawTextureParams { dest_size: Some(vec2(cw, ch)), ..Default::default() });
        for j in 0..4 {
            let a = t * 0.4 + j as f32 * TAU / 4.0;
            let q = cc + vec2(a.cos() * 34.0, -ch / m * 0.35 + a.sin() * 14.0) * m;
            jewel::sparkle(q, 4.0 * m * (0.5 + 0.5 * (t * 2.0 + j as f32 * 1.6).sin()).max(0.1), 0.0, fade(STAR_GOLD, 0.9));
        }
        text(Style::SectionLabel.px(11.0 * m).tint(fade(CREAM, 0.85)), &format!("{wins} / {total}"), vec2(cc.x, cc.y + ch * 0.38), 0.5);
    });
    orb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isles_are_spaced_by_arc_length() {
        let _serial = crate::ui::local::serial();
        let at = road_at(vec2);
        let gaps: Vec<f32> = (0..10).map(|i| (at[i + 1] - at[i]).length()).collect();
        let mean = gaps.iter().sum::<f32>() / 10.0;
        for g in gaps {
            assert!((g - mean).abs() / mean < 0.02, "gap {g} vs mean {mean}");
        }
    }

    #[test]
    fn the_next_unlock_is_the_first_intro_above_the_wins() {
        let _serial = crate::ui::local::serial();
        let levels: Vec<u32> = coven_meta::tutorial::INTROS.iter().map(|i| i.level).collect();
        assert_eq!([next_unlock(3), next_unlock(0)], [Some(5), Some(3)]);
        assert_eq!(levels[0], 1); // basics:match is skipped
        let last = *levels.last().unwrap();
        assert_eq!(next_unlock(last - 1), Some(last));
        assert_eq!([next_unlock(last), next_unlock(last + 50)], [None, None]);
    }

    /// Isle `i`'s drawn art box at rest (mock px), as `way_home` draws it.
    fn art(at: &[Vec2; 11], i: usize) -> Rect {
        let w = 44.0 - 1.4 * i as f32;
        let h = w * [139.0, 120.0, 136.0, 145.0][i % 4] / 160.0;
        Rect::new(at[i].x - w / 2.0, at[i].y - 0.62 * h, w, h)
    }

    #[test]
    fn the_orb_and_its_label_clear_the_isles() {
        let _serial = crate::ui::local::serial();
        let at = road_at(vec2);
        for lit in 0..=6usize {
            let o = orb_at(at[lit.saturating_sub(1)], lit, 1.0);
            let tap = Rect::new(o.x - ORB_R - 4.0, o.y - ORB_R - 4.0, 2.0 * (ORB_R + 4.0), 2.0 * (ORB_R + 4.0));
            let (here, l) = (at[lit.saturating_sub(1)] + HERE_AT, orb_label(o, 1.0, lit));
            assert!(l.x >= 1.5, "lit {lit}: the drifting label runs off the left edge");
            let nearest = vec2(here.x.clamp(l.x, l.right()), here.y.clamp(l.y, l.bottom()));
            assert!((nearest - here).length() >= 12.0, "lit {lit}: the label runs under the wish-star");
            for i in 0..10 {
                let mut isle = art(&at, i);
                if lit <= 4 {
                    // Allow both isles' drift (±1.5 x, ±2.5 y) plus the wish-star's 2.5 px bob.
                    isle = Rect::new(isle.x - 3.0, isle.y - 7.5, isle.w + 6.0, isle.h + 15.0);
                }
                assert!(!isle.overlaps(&l), "lit {lit}: the label touches isle {i}");
                assert!(!isle.overlaps(&tap), "lit {lit}: the orb's square touches isle {i}'s art");
            }
        }
    }

    #[test]
    fn the_orb_label_box_holds_its_widest_text() {
        let _serial = crate::ui::local::serial();
        for intro in coven_meta::tutorial::INTROS {
            let label = format!("Challenge {}", intro.level);
            let w = crate::ui::text::measure_offscreen(Style::Label, 13.0, &label);
            assert!(w <= orb_label(Vec2::ZERO, 1.0, 0).w, "{label} is {w} px wide");
        }
    }

    #[test]
    fn lit_is_clamped() {
        let _serial = crate::ui::local::serial();
        assert_eq!(lit_of(0, 100), 0);
        assert_eq!(lit_of(37, 100), 3);
        assert_eq!(lit_of(500, 100), 10);
        assert_eq!(lit_of(5, 0), 10);
    }
}
