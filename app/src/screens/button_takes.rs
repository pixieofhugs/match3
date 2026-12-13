//! Design prototype for #595 (the main button). Shots only, never merged.
//! SIGILS_BTN=lit|plate|seal swaps every ribbon; SIGILS_BTNOFF=1 shows them all unavailable.
use super::*;

pub fn take() -> Option<String> {
    std::env::var("SIGILS_BTN").ok()
}

/// The mana an action spends, read off its label (prototype only): mint for garden work, sun for collecting, sky for casting.
fn gem_of(label: &str) -> usize {
    let l = label.to_lowercase();
    if ["harvest", "water", "plant"].iter().any(|w| l.contains(w)) { 3 } else if l.contains("collect") { 2 } else if ["cast", "begin", "focus"].iter().any(|w| l.contains(w)) { 4 } else { 0 }
}

/// A light line: halo, the colour, a white core (#591's moonlit line).
fn light_line(pts: &[Vec2], c: Color, m: f32, a: f32) {
    outline(pts, 11.0 * m, fade(c, 0.16 * a));
    outline(pts, 4.0 * m, fade(c, 0.9 * a));
    outline(pts, 1.0 * m, fade(WHITE, 0.7 * a));
}

pub fn draw(jw: Option<&Jewels>, r: Rect, label: &str, on: bool, now: f32) {
    let m = r.h / 52.0;
    let on = on && std::env::var("SIGILS_BTNOFF").is_err();
    let gem = gem_of(label);
    let pen = Style::Ribbon.px(17.0 * m).fit(label, r.w - 52.0 * m);
    match take().as_deref() {
        Some("plate") => {
            let rad = r.h * 0.5;
            if on {
                if let Some(jw) = jw {
                    jw.glow(r.center(), r.w * 0.55, fade(LIGHT[gem], 0.22 + 0.05 * (now * 2.0).sin()));
                }
            }
            rrect_fill(r, rad, |t| mix(mix(NIGHT_FACE, GEMS[gem], if on { 0.35 } else { 0.08 }), NIGHT_FACE, t));
            rrect_fill(Rect::new(r.x + rad * 0.6, r.y + 3.0 * m, r.w - rad * 1.2, r.h * 0.3), r.h * 0.15, |_| fade(WHITE, if on { 0.1 } else { 0.04 })); // glass shine
            light_line(&rrect_points(r, rad), LIGHT[gem], m, if on { 1.0 } else { 0.3 });
            let rune = vec2(r.x + rad, r.center().y);
            if let Some(jw) = jw {
                jw.draw(gem as u8, rune, 12.0 * m, now, 0, Pose::default());
            } else {
                jewel::sparkle(rune, 12.0 * m, 0.0, LIGHT[gem]); // no board runes here (Focus setup)
            }
            if !on {
                draw_circle(rune.x, rune.y, 15.0 * m, fade(NIGHT_FACE, 0.6));
            }
            text(pen.tint(if on { SILVER_PALE } else { fade(SILVER, 0.45) }), label, vec2(r.center().x + 10.0 * m, r.center().y + 6.0 * m), 0.5);
        }
        Some("seal") => {
            let c = vec2(r.x + r.h * 0.62, r.center().y);
            let sr = r.h * 0.62;
            if on {
                if let Some(jw) = jw {
                    jw.glow(c, sr * 2.4, fade(LIGHT[gem], 0.3 + 0.08 * (now * 2.2).sin()));
                }
            }
            draw_circle(c.x, c.y, sr, mix(NIGHT_FACE, GEMS[gem], if on { 0.3 } else { 0.05 }));
            let ring = |rr: f32| (0..=48).map(|i| c + Vec2::from_angle(i as f32 * TAU / 48.0) * rr).collect::<Vec<_>>();
            light_line(&ring(sr), LIGHT[gem], m, if on { 1.0 } else { 0.3 });
            for i in 0..12 {
                let q = c + Vec2::from_angle(i as f32 * TAU / 12.0 + now * 0.3) * (sr - 6.0 * m);
                draw_circle(q.x, q.y, 1.3 * m, fade(LIGHT[gem], if on { 0.9 } else { 0.25 }));
            }
            if let Some(jw) = jw {
                jw.draw(gem as u8, c, 16.0 * m, now, 0, Pose::default());
            } else {
                jewel::sparkle(c, 16.0 * m, 0.0, LIGHT[gem]); // no board runes here (Focus setup)
            }
            if !on {
                draw_circle(c.x, c.y, sr - 2.0 * m, fade(NIGHT_FACE, 0.55));
            }
            let lx = c.x + sr + 14.0 * m;
            let base: Vec<Vec2> = (0..=24).map(|i| vec2(lx + (r.right() - lx) * i as f32 / 24.0, r.center().y + 16.0 * m)).collect();
            light_line(&base, LIGHT[gem], m, if on { 0.5 } else { 0.15 }); // the words sit on a drawn line
            text(pen.tint(if on { SILVER_PALE } else { fade(SILVER, 0.45) }), label, vec2(lx + (r.right() - lx) / 2.0, r.center().y + 7.0 * m), 0.5);
        }
        _ => {
            // lit ribbon: the notched ribbon with a moonlit edge; unlit = the outline alone
            let n = r.w * 0.07;
            let y = r.center().y;
            let pts = vec![vec2(r.x, r.y), vec2(r.right(), r.y), vec2(r.right() - n, y), vec2(r.right(), r.bottom()), vec2(r.x, r.bottom()), vec2(r.x + n, y), vec2(r.x, r.y)];
            if on {
                if let Some(jw) = jw {
                    jw.glow(r.center(), r.w * 0.5, fade(GLOW_PINK, 0.3));
                }
                let v = |p: Vec2, c: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c);
                let (top, bot) = (PINK, PINK_LO);
                let vertices = vec![v(pts[0], top), v(pts[1], top), v(pts[2], mix(top, bot, 0.5)), v(pts[3], bot), v(pts[4], bot), v(pts[5], mix(top, bot, 0.5))];
                draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 5, 5, 2, 3, 5, 3, 4], texture: None });
            }
            light_line(&pts, PETAL_PINK, m, if on { 1.0 } else { 0.45 });
            text(pen.tint(if on { WHITE } else { fade(PETAL_PINK, 0.6) }), label, vec2(r.center().x, y + 6.0 * m), 0.5);
        }
    }
}
