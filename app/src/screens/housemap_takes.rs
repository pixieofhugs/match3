//! Design prototype for #578 (Main's lane: a House and a Map). Shots only, never merged.
//! SIGILS_TAKE=a: House + Map; SIGILS_TAKE=b: Garden + House + Map. SIGILS_HM=map|house opens that screen.
use super::*;

thread_local! {
    /// house icon, map icon, map scene, house scene (generated, app/art/places)
    static TEX: [Texture2D; 4] = [
        include_bytes!("../../art/places/house.png").as_slice(),
        include_bytes!("../../art/places/map.png").as_slice(),
        include_bytes!("../../art/places/map-scene.png").as_slice(),
        include_bytes!("../../art/places/house-scene.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

pub fn take() -> Option<String> {
    std::env::var("SIGILS_TAKE").ok()
}
pub fn screen() -> Option<String> {
    std::env::var("SIGILS_HM").ok()
}

/// Draws `t` bottom-centred on `base`, `w` wide; returns its height.
fn pic(t: &Texture2D, base: Vec2, w: f32, tint: Color) -> f32 {
    let h = w * t.height() / t.width();
    draw_texture_ex(t, base.x - w / 2.0, base.y - h, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    h
}

/// Main's lane in a take: returns 0 garden, 1 house, 2 map when tapped. `ready` lights the map's notify dot.
pub fn lane(k: &Mock, jw: &Jewels, garden: &Texture2D, ready: bool, now: f32) -> Option<u8> {
    let (m, ground) = (k.m, 548.0);
    let b = take().as_deref() == Some("b");
    let slots: Vec<(u8, f32)> = if b { vec![(0, 75.0), (1, 195.0), (2, 315.0)] } else { vec![(1, 120.0), (2, 270.0)] };
    for j in 0..23 {
        let x = 12.0 + j as f32 * 16.5;
        let p = k.p(x, ground + 6.0 + 4.0 * (x * 0.045).sin());
        draw_ellipse(p.x, p.y, 5.5 * m, 2.6 * m, 0.0, fade(MOONLIT, 0.4));
    }
    let mut ev = None;
    TEX.with(|tex| {
        for (id, x) in slots {
            let base = k.p(x, ground);
            let w = if b { 92.0 } else { 108.0 } * m;
            let bob = (now * 1.5 + x).sin() * 1.2 * m;
            jw.glow(base - vec2(0.0, w * 0.45), w * 0.85, fade(if id == 1 { GLOW_PINK } else { SEED_GREEN }, 0.22));
            let t = [garden, &tex[0], &tex[1]][id as usize];
            let h = pic(t, base + vec2(0.0, bob), w, WHITE);
            if id == 2 && (ready || std::env::var("SIGILS_HMREADY").is_ok()) {
                notify_dot(jw, base + vec2(w * 0.36, -h * 0.92), 9.0 * m, "", now);
            }
            let name = ["garden", "house", "map"][id as usize];
            text(Style::SectionLabel.px(13.0 * m).tint(CREAM), name, vec2(base.x, k.p(0.0, ground + 30.0).y), 0.5);
            if tapped(Rect::new(base.x - w / 2.0, base.y - h - 10.0 * m, w, h + 50.0 * m)) {
                ev = Some(id);
            }
        }
    });
    ev
}

/// A spot on a scene: a label under it, asleep (dimmed, "wakes at lv N") or lantern-lit when something's ready.
#[allow(clippy::too_many_arguments)]
fn spot(k: &Mock, jw: &Jewels, at: Vec2, r: f32, name: &str, wakes: Option<u32>, ready: bool, now: f32) {
    let m = k.m;
    if ready {
        jw.glow(at, (r * 1.6 + 6.0 * m * (now * 2.2).sin()) * 1.0, fade(LAMP, 0.35));
    }
    if wakes.is_some() {
        draw_circle(at.x, at.y, r, fade(NIGHT_FACE, 0.55));
        icon::draw(Icon::Moon(icon::Phase::CRESCENT), at + vec2(r * 0.6, -r * 0.7 + (now * 1.1).sin() * 2.0 * m), 14.0 * m, MOON_GLOW);
    }
    let ly = at.y + r * 0.9;
    let pw = measure(Style::SectionLabel.px(13.0 * m), name) + 22.0 * m;
    rrect_fill(Rect::new(at.x - pw / 2.0, ly - 15.0 * m, pw, 22.0 * m), 11.0 * m, |_| fade(NIGHT_FACE, 0.85));
    text(Style::SectionLabel.px(13.0 * m).tint(if wakes.is_some() { fade(SILVER, 0.6) } else { CREAM }), name, vec2(at.x, ly), 0.5);
    if let Some(lv) = wakes {
        text(Style::Caption.px(10.0 * m).tint(fade(LABEL, 0.7)), &format!("wakes at lv {lv}"), vec2(at.x, ly + 16.0 * m), 0.5);
    }
}

/// The Map or House screen: the generated scene under the house header, spots laid on it.
pub fn draw(k: &Mock, jw: &Jewels, which: &str, now: f32) {
    let m = k.m;
    let house = which == "house";
    TEX.with(|tex| {
        let t = &tex[if house { 3 } else { 2 }];
        let (top, w) = (k.p(0.0, 104.0), 370.0 * m);
        let s = w / t.width(); // scene px → screen
        let x0 = k.p(195.0, 0.0).x - w / 2.0;
        draw_texture_ex(t, x0, top.y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, t.height() * s)), ..Default::default() });
        let off = if house { vec2(30.0, 60.0) } else { vec2(45.0, 60.0) }; // where the trim cut the generated sheet
        let at = |x: f32, y: f32| vec2(x0 + (x - off.x) * s, top.y + (y - off.y) * s);
        let sleep = std::env::var("SIGILS_HMSLEEP").is_ok();
        if house {
            spot(k, jw, at(420.0, 560.0), 120.0 * m, "research", sleep.then_some(6), false, now);
            spot(k, jw, at(420.0, 930.0), 120.0 * m, "kitchen", None, true, now);
        } else {
            spot(k, jw, at(250.0, 900.0), 60.0 * m, "garden", None, true, now);
            spot(k, jw, at(600.0, 720.0), 60.0 * m, "barn", sleep.then_some(3), false, now);
            spot(k, jw, at(250.0, 520.0), 60.0 * m, "caves", sleep.then_some(4), false, now);
            spot(k, jw, at(415.0, 330.0), 50.0 * m, "? ? ?", None, false, now);
        }
    });
    place::header(jw, k, if house { "the house" } else { "the map" }, if house { 0 } else { 3 }, 9, now);
}

/// Take c (Molly's idea): no lane; House and Map are round lockets like Focus and Feed, the four round Play.
/// Returns 1 house, 2 map when tapped. Positions in mock px: `C_FOCUS`, `C_FEED`, `C_PLAY` are used by Main.
pub fn lockets_c(k: &Mock, jw: &Jewels, ready: bool, now: f32) -> Option<u8> {
    let m = k.m;
    let mut ev = None;
    TEX.with(|tex| {
        for (id, at, gem, name) in [(1u8, C_HOUSE, 1usize, "house"), (2, C_MAP, 3, "map")] {
            let c = k.p(at.x, at.y);
            let t = &tex[id as usize - 1];
            if locket_btn(jw, c, 34.0 * m, gem, name, m, now, &|c| {
                let w = 54.0 * m;
                pic(t, c + vec2(0.0, w * 0.5 * t.height() / t.width()), w, WHITE);
            }) {
                ev = Some(id);
            }
            if id == 2 && (ready || std::env::var("SIGILS_HMREADY").is_ok()) {
                notify_dot(jw, c + vec2(26.0, -26.0) * m, 9.0 * m, "", now);
            }
        }
    });
    ev
}
pub const C_PLAY: Vec2 = vec2(195.0, 650.0);
pub const C_FOCUS: Vec2 = vec2(60.0, 606.0);
pub const C_FEED: Vec2 = vec2(330.0, 606.0);
pub const C_HOUSE: Vec2 = vec2(84.0, 722.0);
pub const C_MAP: Vec2 = vec2(306.0, 722.0);
pub fn is_c() -> bool {
    take().as_deref() == Some("c")
}
