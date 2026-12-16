//! Starshine decor (#448): when a home has nothing to build, the tray offers its rose lantern, bunting, star rug and
//! wall paint. Swish one up to buy and place it; it shows in the stall. Purely cosmetic (#433 rule 8). Code-drawn
//! stand-ins until the owner swaps art.
use super::*;
use crate::ui::light;
use coven_meta::barn::{Decor, Lack, DECOR_PRICE};

/// The back of one stall (`foot` its floor, `lc` its lantern, `u` its scale): the wall paint's wash, the bunting along its
/// top, the rug on the floor, the lantern's rose glow.
pub(super) fn draw_back(jw: &Jewels, foot: Vec2, lc: Vec2, u: f32, owned: &[bool; 4], now: f32) {
    if owned[Decor::Paint as usize] {
        let wall = Rect::new(foot.x - 54.0 * u, lc.y - 50.0 * u, 108.0 * u, foot.y - lc.y + 54.0 * u);
        rrect_fill(wall, 14.0 * u, |_| fade(PINK, 0.2));
    }
    if owned[Decor::Bunting as usize] {
        let y = lc.y - 44.0 * u;
        let swag = |t: f32| vec2(foot.x - 50.0 * u + 100.0 * u * t, y + (t * 2.0 - 1.0).powi(2).mul_add(-10.0 * u, 10.0 * u));
        for i in 0..14 {
            light::line(swag(i as f32 / 14.0), swag((i + 1) as f32 / 14.0), 1.4 * u, SILVER_DEEP);
        }
        for i in 0..7 {
            let p = swag((i as f32 + 0.5) / 7.0);
            let sway = (now * 1.3 + i as f32).sin() * 1.0 * u;
            draw_triangle(p + vec2(-5.0 * u, 0.0), p + vec2(5.0 * u, 0.0), p + vec2(sway, 11.0 * u), crate::jewel::GEMS[i % 6]);
        }
    }
    if owned[Decor::Rug as usize] {
        let c = foot + vec2(0.0, 8.0 * u);
        draw_ellipse(c.x, c.y, 56.0 * u, 11.0 * u, 0.0, PINK);
        draw_ellipse(c.x, c.y, 50.0 * u, 8.0 * u, 0.0, fade(DIM_VIOLET, 0.85));
        for i in 0..5 {
            light::dot(vec2(c.x + (i as f32 - 2.0) * 18.0 * u, c.y), 2.0 * u, STAR_GOLD);
        }
    }
    if owned[Decor::Lantern as usize] {
        jw.glow(lc, (50.0 + 4.0 * (now * 2.0).sin()) * u, fade(PINK, 0.5));
    }
}

/// One decor's little picture at `c`, `s` wide.
pub(in crate::screens) fn picture(d: Decor, c: Vec2, s: f32) {
    match d {
        Decor::Lantern => {
            Jewels::new().glow(c, s * 0.9, fade(PINK, 0.5));
            rrect_fill(Rect::new(c.x - s * 0.22, c.y - s * 0.3, s * 0.44, s * 0.6), s * 0.1, |_| BLUSH);
            draw_triangle(c + vec2(-s * 0.3, -s * 0.28), c + vec2(s * 0.3, -s * 0.28), c + vec2(0.0, -s * 0.5), BRASS);
        }
        Decor::Bunting => {
            for i in 0..4 {
                let p = c + vec2((i as f32 - 1.5) * s * 0.3, ((i as f32 - 1.5) * 0.6).powi(2) * s * 0.2 - s * 0.2);
                draw_triangle(p + vec2(-s * 0.13, 0.0), p + vec2(s * 0.13, 0.0), p + vec2(0.0, s * 0.3), crate::jewel::GEMS[i % 6]);
            }
        }
        Decor::Rug => {
            draw_ellipse(c.x, c.y, s * 0.55, s * 0.3, 0.0, PINK);
            draw_ellipse(c.x, c.y, s * 0.45, s * 0.22, 0.0, DIM_VIOLET);
            light::dot(c, s * 0.07, STAR_GOLD);
        }
        Decor::Paint => {
            rrect_fill(Rect::new(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.5), s * 0.08, |_| fade(PINK, 0.8));
            light::line(c + vec2(0.0, -s * 0.2), c + vec2(s * 0.3, -s * 0.46), s * 0.07, BRASS);
        }
    }
}

/// The tray, with the starshine chip: swish a decor up into the stall to buy it for `a`.
pub(super) fn tray(save: &mut Save, store: &Store, jw: &Jewels, k: &Mock, big: Rect, a: Animal) {
    let m = k.m;
    let jars = super::super::moth::jars_line();
    let chip = control::starshine_chip(jw, k.p(195.0, 86.0), m, save.starshine, 0.0, 1.0);
    control::tap(chip, Some(&jars)); // shortcut: routes to the jars line until #1378 lands, then route to the jars
    let owned = save.barn.decor[a as usize];
    let afford = save.starshine >= DECOR_PRICE;
    let area = k.r(9.0, 708.0, 290.0, 120.0); // short of the pantry locket
    let used = swish::tray_rows(jw, k, 47, 4, area, big, false, 1, (area.y + 44.0 * m, 0.0, 68.0 * m), &|i| !owned[i], &|i, c, scale, held| {
        if scale <= 0.0 {
            return;
        }
        let d = Decor::ALL[i];
        picture(d, c, 52.0 * m * scale);
        if !held {
            let tint = if owned[i] { LABEL } else { CREAM };
            text(Style::Caption.px(13.0 * m).tint(tint), d.name().rsplit(' ').next().unwrap_or_default(), c + vec2(0.0, 38.0 * m), 0.5);
            if owned[i] {
                text(Style::Caption.px(13.0 * m).tint(STAR_GOLD), "\u{2713}", c + vec2(0.0, 53.0 * m), 0.5);
            } else {
                icon::shard(c + vec2(-14.0 * m, 53.0 * m), 6.0 * m, false, if afford { 1.0 } else { 0.5 });
                text(Style::Caption.px(13.0 * m).tint(if afford { CREAM } else { LABEL }), &DECOR_PRICE.to_string(), c + vec2(4.0 * m, 53.0 * m), 0.5);
            }
        }
    }, 0);
    let Some((i, from, _)) = used else { return };
    let d = Decor::ALL[i];
    match Barn::buy_decor(save, a, d) {
        Ok(()) => {
            store.write(save);
            crate::log::log("barn_decor", &format!("animal={} decor={}", a.name(), d.name()));
        }
        Err(Lack::Short) => {
            why_not(&format!("{} needs {DECOR_PRICE} {STARSHINE_NAME} \u{2728} {jars}", d.name()));
            swish::float_home(i, from);
        }
        Err(_) => swish::float_home(i, from),
    }
}
