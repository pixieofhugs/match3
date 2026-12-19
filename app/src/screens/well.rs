//! The wishing well (#1381, part of #1256), a room of the moth's cart. Drawn in light: a silver well, blue water holding the
//! moon. The odds hang above it on a garland of lockets, always, so they are seen before every wish. A wish drops a shard
//! from the bucket; it ripples, and a bubble rises holding a dark silhouette that lights up as it lands. The odds, price
//! and pity live in `coven_meta::shop`; a wish she already owns melts back into starshine.
use super::records::{disc, record};
use super::wardrobe::OUTFITS;
use super::*;
use crate::chibi::{self, Act};
use crate::frame::Kit;
use crate::ui::icon::CartRoom;
use crate::ui::light::{arc, ease, light, ring};
use coven_meta::garden::STARSHINE_NAME;
use coven_meta::shop::{Prize, Tier, Wished, MELT, WISH_PRICE};
use coven_meta::Save;
use std::f32::consts::{PI, TAU};

/// The screen's own state, owned by main and handed in each frame (#1722).
pub struct WellUi {
    /// The wish being shown: when it was made, and what it was. It stays up until the next wish or until she leaves.
    wished: Option<(f64, Wished)>,
    /// The last frame the room was drawn, to tell a fresh visit from a frame.
    seen: f64,
}

impl Default for WellUi {
    fn default() -> Self {
        Self { wished: None, seen: f64::NEG_INFINITY }
    }
}

/// The wish's clock in seconds: the shard falls, ripples spread while the bubble rises, the silhouette lights, all done.
const FALL: f32 = 0.7;
const RISE: f32 = 2.4;
const LIGHT: f32 = 3.0;

/// What each odds row is called under its locket.
fn caption(t: Tier) -> &'static str {
    match t {
        Tier::Record => "a record",
        Tier::Decor => "decor",
        Tier::Outfit => "an outfit",
        Tier::Rarest => "the rarest",
    }
}

fn name_of(p: Prize) -> String {
    match p {
        Prize::Record(t) => record(t).1.to_string(),
        Prize::Decor(a, d) => format!("{} for the {}", d.name(), a.name()),
        Prize::Outfit(i) => OUTFITS[i as usize].0.to_string(),
    }
}

/// The prize's own picture at `c`, `a` bright.
fn picture(jw: &Jewels, p: Prize, c: Vec2, s: f32, a: f32, m: f32) {
    match p {
        Prize::Record(t) => disc(jw, c, s * 0.34, t, 0.0, m),
        Prize::Decor(_, d) => super::barn::decor::picture(d, c, s * 0.7),
        Prize::Outfit(i) => {
            chibi::draw_quiet(OUTFITS[i as usize].1.unwrap_or_default(), Act::Create, Rect::new(c.x - s * 0.3, c.y - s * 0.42, s * 0.6, s * 0.84), fade(WHITE, a));
        }
    }
}

/// The prize's glyph (the odds lockets' own) in one flat colour: the dark shape in the bubble before it lights.
fn silhouette(p: Prize, c: Vec2, r: f32, col: Color, m: f32) {
    let u = r / 47.0;
    match p {
        Prize::Record(_) => icon::draw(Icon::Music, c, r * 1.0, col),
        Prize::Decor(..) => CartRoom::Charms.draw(c, m * u * 2.6, col),
        Prize::Outfit(_) => CartRoom::DressUp.draw(c, m * u * 2.6, col),
    }
}

/// The odds lockets with their x: a tier with no odds yet (decor, until an animal lives) gets no locket, and the rest space evenly over 63..327.
fn locket_xs(odds: [(Tier, u32); 4]) -> Vec<(Tier, u32, f32)> {
    let odds: Vec<_> = odds.into_iter().filter(|&(_, pct)| pct > 0).collect();
    let gap = 264.0 / (odds.len().max(2) - 1) as f32;
    odds.into_iter().enumerate().map(|(i, (t, pct))| (t, pct, 63.0 + i as f32 * gap)).collect()
}

/// The room: the odds garland, the well, the wish plate. The cart's header and starshine chip are already drawn.
pub fn draw(ui: &mut WellUi, jars: &mut super::jars::JarsUi, kit: &Kit, k: &Mock, save: &mut Save) {
    let Kit { jw, store, .. } = *kit;
    let (m, now) = (k.m, get_time());
    if now - std::mem::replace(&mut ui.seen, now) > 2.0 {
        ui.wished = None; // she came in afresh
    }
    let age = ui.wished.map(|(t0, _)| if motion::reduced() { LIGHT + 1.0 } else { (now - t0) as f32 });
    let busy = age.is_some_and(|a| a < LIGHT);

    // the odds, on a garland of lockets
    let sag = |x: f32| 170.0 + 20.0 * (PI * (x - 24.0) / 342.0).sin();
    let swag: Vec<Vec2> = (0..=24).map(|i| k.p(24.0 + i as f32 * 342.0 / 24.0, sag(24.0 + i as f32 * 342.0 / 24.0))).collect();
    light(&swag, 1.0, SILVER, 0.7, m);
    for (tier, pct, x) in locket_xs(save.well_odds()) {
        let c = k.p(x, sag(x) + 27.0);
        light(&[k.p(x, sag(x)), c - vec2(0.0, 21.0 * m)], 1.0, SILVER, 0.5, m);
        let gem = if tier == Tier::Rarest { Gem::SUN } else { Gem::VIOLET };
        Locket::new(c, 21.0 * m, gem).draw(jw, &|c| match tier {
            Tier::Record => icon::draw(Icon::Music, c, 18.0 * m, SILVER_PALE),
            Tier::Decor => CartRoom::Charms.draw(c, m, SILVER_PALE),
            Tier::Outfit => CartRoom::DressUp.draw(c, m, SILVER_PALE),
            Tier::Rarest => icon::shard(c, 11.0 * m, true, 1.0),
        });
        let tint = if tier == Tier::Rarest { STAR_GOLD } else { WHITE };
        text(Style::Body.px(17.0 * m).tint(tint), &format!("{pct}%"), k.p(x, sag(x) + 68.0), 0.5);
        text(Style::Label.px(13.0 * m).tint(LABEL), caption(tier), k.p(x, sag(x) + 86.0), 0.5);
    }

    // the well: roof and posts in silver light, the barrel, the water with the moon in it
    let (water, rx, ry) = (k.p(195.0, 530.0), 95.0 * m, 22.0 * m);
    let (left, right, apex) = (k.p(85.0, 440.0), k.p(305.0, 440.0), k.p(195.0, 392.0));
    jw.glow(water, 150.0 * m, fade(STAR_BLUE, 0.12));
    light(&[left, apex, right], 1.0, SILVER, 1.0, m);
    for x in [108.0, 283.0] {
        light(&[k.p(x, 430.0), k.p(x, 527.0)], 1.0, SILVER, 0.9, m);
    }
    let body = |dy: f32| [k.p(100.0, 527.0 + dy), k.p(100.0, 600.0 + dy), k.p(195.0, 625.0 + dy), k.p(290.0, 600.0 + dy), k.p(290.0, 527.0 + dy)];
    light(&body(0.0), 1.0, SILVER, 0.9, m);
    for (row, dy) in [24.0, 48.0].into_iter().enumerate() {
        light(&[k.p(100.0, 527.0 + dy), k.p(195.0, 552.0 + dy), k.p(290.0, 527.0 + dy)], 1.0, SILVER_DEEP, 0.6, m);
        for j in 0..5 {
            let x = 128.0 + j as f32 * 34.0 + row as f32 * 17.0;
            let y = 527.0 + dy + 25.0 * (1.0 - ((x - 195.0) / 95.0).powi(2));
            if x < 285.0 {
                light(&[k.p(x, y), k.p(x, y + 24.0)], 1.0, SILVER_DEEP, 0.4, m);
            }
        }
    }
    crate::stage::draw_ellipse(water.x, water.y, rx, ry, 0.0, fade(PICTURE_SKY, 1.0));
    crate::stage::draw_ellipse(water.x, water.y + 3.0 * m, rx * 0.8, ry * 0.7, 0.0, fade(NIGHT, 0.45));
    crate::stage::draw_ellipse_lines(water.x, water.y, rx, ry, 0.0, 1.6 * m, SILVER);
    let moon = water + vec2(48.0, 0.0) * m; // the moon's reflection: a crescent
    crate::stage::draw_ellipse(moon.x, moon.y, 7.0 * m, 7.0 * m, 0.0, CREAM);
    crate::stage::draw_ellipse(moon.x + 3.5 * m, moon.y - 2.0 * m, 6.0 * m, 6.0 * m, 0.0, PICTURE_SKY);
    for r in [0.62, 0.38] {
        crate::stage::draw_ellipse_lines(water.x, water.y, rx * r, ry * r, 0.0, 1.0 * m, fade(SILVER_PALE, 0.5));
    }

    for j in 0..4 {
        let u = (now as f32 * 0.35 + j as f32 * 0.27) % 1.0;
        let g = water + vec2((u * TAU + j as f32 * 2.0).cos() * rx * 0.6, (u * TAU + j as f32 * 2.0).sin() * ry * 0.5);
        jw.glow(g, 7.0 * m, fade(SILVER_PALE, 0.55 * (u * PI).sin()));
    }
    jw.glow(moon, 14.0 * m, fade(CREAM, 0.35 + 0.15 * (now as f32 * 2.0).sin()));
    // the bucket's shard: hanging at rest, falling when she wishes
    let rest = k.p(195.0, 462.0);
    light(&[apex, k.p(195.0, 446.0)], 1.0, SILVER, 0.8, m); // the rope from the roof beam
    light(&[k.p(180.0, 450.0), k.p(210.0, 450.0), k.p(206.0, 478.0), k.p(184.0, 478.0), k.p(180.0, 450.0)], 1.0, SILVER, 0.9, m);
    light(&[k.p(182.0, 460.0), k.p(208.0, 460.0)], 1.0, SILVER_DEEP, 0.6, m);
    let fell = age.map_or(0.0, |a| ease((a / FALL).clamp(0.0, 1.0)));
    if fell < 1.0 {
        jw.glow(rest, 24.0 * m, fade(LAMP, 0.4));
        icon::shard(rest + (water - rest) * fell, 10.0 * m, true, 1.0 - fell * 0.6);
    }
    if let Some(a) = age.filter(|a| *a >= FALL && *a < RISE + 0.6) {
        for j in 0..3 {
            let u = ((a - FALL) * 0.6 - j as f32 * 0.25).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                crate::stage::draw_ellipse_lines(water.x, water.y, rx * (0.1 + 0.8 * u), ry * (0.1 + 0.8 * u), 0.0, 1.2 * m, fade(SILVER_PALE, 1.0 - u));
            }
        }
    }

    // the wish bubble: it rises from the water holding a dark silhouette that lights up when it lands
    if let (Some(a), Some((_, w))) = (age.filter(|a| *a >= FALL), ui.wished) {
        let rise = ease(((a - FALL) / (RISE - FALL)).clamp(0.0, 1.0));
        let c = water + (k.p(195.0, 360.0) - water) * rise;
        let lit = ease(((a - RISE) / (LIGHT - RISE)).clamp(0.0, 1.0));
        let r = 47.0 * m * (0.5 + 0.5 * rise);
        jw.glow(c, r * 1.8, fade(if lit > 0.0 { LAMP } else { PINK }, 0.18 + 0.3 * lit));
        crate::stage::draw_ellipse(c.x, c.y, r, r, 0.0, fade(BLUSH, 0.12));
        ring(c, r, 1.5 * m, fade(SILVER_PALE, 0.8));
        let spin = now as f32 * 0.8;
        light(&arc(c, r * 0.86, r * 0.86, -2.7 + spin.sin() * 0.2, -1.5 + spin.sin() * 0.2, 12), 1.0, WHITE, 0.8, m); // the rim's highlight
        light(&arc(c, r * 0.86, r * 0.86, 0.5, 1.0, 6), 1.0, SILVER_PALE, 0.4, m);
        jw.glow(c + vec2(-0.4, -0.45) * r, r * 0.25, fade(WHITE, 0.25 + 0.1 * (now as f32 * 3.0).sin()));
        silhouette(w.prize, c, r, fade(NIGHT_FACE, 1.0 - lit), m);
        if lit > 0.0 {
            picture(jw, w.prize, c, r * 2.0, lit, m);
        }
        if lit >= 1.0 {
            let line = if w.melted { format!("{}: yours already, it melted into {MELT} {STARSHINE_NAME}", name_of(w.prize)) } else { format!("{}, yours now \u{2728}", name_of(w.prize)) };
            text(Style::Body.px(16.0 * m).tint(if w.melted { LABEL } else { WHITE }), &line, k.p(195.0, 296.0), 0.5);
        }
    }

    // the plate
    let plate = k.r(20.0, 696.0, 350.0, 48.0);
    let resp = Plate::new(plate, "", Gem::SUN).draw(jw);
    let (l, r) = control::plate_label_span(plate);
    let (pen, c) = (Style::Ribbon.px(20.0 * plate.h / 52.0).tint(SILVER_PALE), vec2((l + r) / 2.0, plate.center().y));
    let (shard, num) = (pen.size * 0.42, WISH_PRICE.to_string());
    let wish_w = measure(pen, "wish \u{b7}") + pen.size * 0.35;
    let x = c.x - (wish_w + 2.0 * shard + pen.size * 0.35 + measure(pen, &num)) / 2.0;
    text_mid(pen, "wish \u{b7}", vec2(x, c.y), 0.0);
    icon::shard(vec2(x + wish_w + shard, c.y), shard, false, 1.0);
    text_mid(pen, &num, vec2(x + wish_w + 2.0 * shard + pen.size * 0.35, c.y), 0.0);
    text(Style::Label.px(14.0 * m).tint(LABEL), &format!("a wish you already own melts back into {STARSHINE_NAME}"), k.p(195.0, 772.0), 0.5);
    if resp.tapped && !busy {
        match save.make_wish() {
            Ok(w) => {
                ui.wished = Some((get_time(), w));
                store.write(save);
            }
            Err(_) => jars.open("short"), // the way to more starshine (#1433)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_odds_row_has_a_caption_and_every_prize_a_name() {
        assert!(coven_meta::shop::ODDS.iter().all(|o| !caption(o.0).is_empty()));
        for p in [Prize::Record(10), Prize::Outfit(2), Prize::Decor(coven_meta::barn::Animal::Hen, coven_meta::barn::Decor::Rug)] {
            assert!(!name_of(p).is_empty());
        }
    }

    #[test]
    fn the_lockets_hide_zero_odds_and_space_evenly() {
        let mut odds = coven_meta::shop::ODDS;
        let xs = |o| locket_xs(o).into_iter().map(|(t, _, x)| (t, x)).collect::<Vec<_>>();
        let with = xs(odds);
        assert_eq!(with.iter().map(|l| l.1).collect::<Vec<_>>(), [63.0, 151.0, 239.0, 327.0]);
        odds[0].1 += odds[1].1;
        odds[1].1 = 0; // no animal: decor folds into record
        let without = xs(odds);
        assert_eq!(without.iter().map(|l| l.1).collect::<Vec<_>>(), [63.0, 195.0, 327.0]);
        assert!(without.iter().all(|l| l.0 != Tier::Decor));
    }
}
