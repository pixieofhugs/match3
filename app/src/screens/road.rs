//! The way home on Main: generated chibi cloud isles and the castle (app/art/sky) up the left of the sky, a thread of
//! gold stars along the road she has walked, and a rose wish-star where she is. These textures load once, here.
use super::*;

thread_local! {
    static SKY_TEX: [Texture2D; 5] = [
        include_bytes!("../../art/sky/isle-lantern.png").as_slice(),
        include_bytes!("../../art/sky/isle-flowers.png").as_slice(),
        include_bytes!("../../art/sky/isle-moon.png").as_slice(),
        include_bytes!("../../art/sky/isle-sign.png").as_slice(),
        include_bytes!("../../art/sky/castle.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}
const GOLD: Color = hex(0xffe39a);

/// Isles walked of ten: one per tenth of the levels won.
fn lit_of(wins: u32, total: usize) -> usize {
    (wins as usize * 10 / total.max(1)).min(10)
}

/// Where point `i` (0..=9 the isles, 10 the castle) sits: a cubic bezier up the left of the sky and over the mirror,
/// spaced evenly by arc length. `p` maps mock px to screen.
fn road_at(p: impl Fn(f32, f32) -> Vec2) -> [Vec2; 11] {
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

/// The way home on Main: ten isles and the castle, one isle lit per tenth of the levels won.
pub fn way_home(k: &Mock, jw: &Jewels, t: f32, (wins, total): (u32, usize)) {
    let m = k.m;
    let lit = lit_of(wins, total);
    let at = road_at(|x, y| k.p(x, y));
    let drift = |i: usize| vec2((t * 0.5 + i as f32 * 1.9).sin() * 1.5, (t * 0.8 + i as f32 * 1.3).sin() * 2.5) * m;
    let isle = |i: usize| at[i] + drift(i);
    SKY_TEX.with(|tex| {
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
                    jw.glow(q, (5.0 + 8.0 * near) * m, fade(GOLD, 0.5 * tw));
                    jewel::sparkle(q, (2.6 + 3.5 * near) * m, 0.0, fade(hex(0xfff6d8), tw.min(1.0)));
                }
            } else {
                dotted(&[a, b], 5.0 * m, 0.8 * m, fade(SV, 0.28));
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
                jw.glow(c + vec2(0.0, h * 0.15), w * 0.9, fade(GOLD, 0.35));
            } else if next {
                jw.glow(c, w * (0.8 + 0.15 * (t * 2.2).sin()), Color::new(0.79, 0.72, 1.0, 0.35)); // the next one beckons
            }
            let tint = if on { WHITE } else if next { Color::new(0.62, 0.58, 0.88, 1.0) } else { Color::new(0.4, 0.37, 0.7, 0.85) };
            draw_texture_ex(tx, c.x - w / 2.0, c.y - h * 0.62, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: i % 2 == 1, ..Default::default() });
            if on {
                // its little thing on top catches the light
                let top = c + vec2(0.0, -h * 0.55);
                jewel::sparkle(top + vec2(if i % 2 == 1 { -5.0 } else { 5.0 }, -3.0) * m, 4.5 * m * (0.5 + 0.5 * (t * 2.6 + i as f32).sin()).max(0.15), 0.0, WHITE);
            }
        }
        // where she is: a rose wish-star over the last isle walked (or waiting at the first)
        let here = isle(lit.saturating_sub(1)) + vec2(0.0, -30.0 * m + (t * 2.0).sin() * 2.5 * m);
        jw.glow(here, 22.0 * m, fade(ROSE, 0.7));
        jewel::sparkle(here, 12.0 * m, t * 20.0, hex(0xffd0e3));
        jewel::sparkle(here, 7.0 * m, 45.0 + t * 20.0, WHITE);

        // the castle: brighter the further she's come, sparkles drifting round its towers
        let castle = &tex[4];
        let cw = 70.0 * m;
        let ch = cw * castle.height() / castle.width();
        let cc = at[10] + vec2(30.0, 22.0) * m + vec2(0.0, (t * 0.6).sin() * 2.0 * m);
        let warm = 0.25 + 0.5 * lit as f32 / 10.0;
        jw.glow(cc, (60.0 + 40.0 * lit as f32 / 10.0) * m, fade(GOLD, warm));
        draw_texture_ex(castle, cc.x - cw / 2.0, cc.y - ch * 0.7, WHITE, DrawTextureParams { dest_size: Some(vec2(cw, ch)), ..Default::default() });
        for j in 0..4 {
            let a = t * 0.4 + j as f32 * TAU / 4.0;
            let q = cc + vec2(a.cos() * 34.0, -ch / m * 0.35 + a.sin() * 14.0) * m;
            jewel::sparkle(q, 4.0 * m * (0.5 + 0.5 * (t * 2.0 + j as f32 * 1.6).sin()).max(0.1), 0.0, fade(GOLD, 0.9));
        }
        text_in(DECO, &format!("{wins} / {total}"), cc.x, cc.y + ch * 0.38, 11.0 * m, fade(CREAM, 0.85));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isles_are_spaced_by_arc_length() {
        let at = road_at(|x, y| vec2(x, y));
        let gaps: Vec<f32> = (0..10).map(|i| (at[i + 1] - at[i]).length()).collect();
        let mean = gaps.iter().sum::<f32>() / 10.0;
        for g in gaps {
            assert!((g - mean).abs() / mean < 0.02, "gap {g} vs mean {mean}");
        }
    }

    #[test]
    fn lit_is_clamped() {
        assert_eq!(lit_of(0, 100), 0);
        assert_eq!(lit_of(37, 100), 3);
        assert_eq!(lit_of(500, 100), 10);
        assert_eq!(lit_of(5, 0), 10);
    }
}
