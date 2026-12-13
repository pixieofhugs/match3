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
    /// take c: the journal prop, then chibi Bumbleina waving hello (#599) as girl, neutral, boy
    static TEX_C: [Texture2D; 4] = [
        include_bytes!("../../art/places/journal.png").as_slice(),
        include_bytes!("../../art/bumbleina/chibi/main-girl.png").as_slice(),
        include_bytes!("../../art/bumbleina/chibi/main-neutral.png").as_slice(),
        include_bytes!("../../art/bumbleina/chibi/main-boy.png").as_slice(),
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
    header(jw, k, if house { "the house" } else { "the map" }, true, Some((if house { 0 } else { 3 }, 9)));
    let _ = now;
}

/// Take c (Molly's pick): no lane. Play in the middle; Focus, Feed, House and Map are four lockets on one circle
/// round it (radius `C_ORBIT`, 30° above and below the level), so every gap to Play is the same. A faint dotted orbit
/// joins them. Returns 1 house, 2 map when tapped.
pub fn lockets_c(k: &Mock, jw: &Jewels, ready: bool, now: f32) -> Option<u8> {
    let m = k.m;
    let pc = k.p(C_PLAY.x, C_PLAY.y);
    let orbit: Vec<Vec2> = (0..=120).map(|i| pc + Vec2::from_angle(i as f32 * TAU / 120.0 + now * 0.02) * C_ORBIT * m).collect();
    dotted(&orbit, 5.0 * m, 0.8 * m, fade(SILVER, 0.28));
    let mut ev = None;
    let house_gem = match std::env::var("SIGILS_HOUSEGEM").as_deref() { Ok("rose") => Gem::ROSE, Ok("violet") => Gem::VIOLET, Ok("sun") => Gem::SUN, _ => Gem::AMBER }; // warm, not Play's violet
    for (id, at, gem, name) in [(1u8, C_HOUSE, house_gem, "house"), (2, C_MAP, Gem::MINT, "map")] {
        let c = k.p(at.x, at.y);
        if Locket::new(c, C_R * m, gem).label(name).draw(jw, &|c| if id == 1 {
            warm_face(c, C_R * m, gem, m);
            house_stars(jw, c, gem, m, now)
        } else {
            map_stars(jw, c, gem, m, now)
        }).tapped {
            ev = Some(id);
        }
        if id == 2 && (ready || std::env::var("SIGILS_HMREADY").is_ok()) {
            notify_dot(jw, c + vec2(26.0, -26.0) * m, 9.0 * m, "", now);
        }
    }
    ev
}

/// The locket face again, lit brighter: amber or sun mixed into the night at the usual 0.28 reads brown or olive.
fn warm_face(c: Vec2, r: f32, gem: usize, m: f32) {
    draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, GEMS[gem], 0.42));
    draw_circle(c.x - 0.2 * r, c.y - 0.25 * r, r * 0.66, fade(mix(NIGHT_FACE, GEMS[gem], 0.6), 0.9));
    draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT[gem], 0.6));
}

/// The Focus glyph: an hourglass as a constellation (as the House), a lamp star of sand falling at its waist.
pub fn focus_stars(jw: &Jewels, c: Vec2, now: f32) {
    let (m, gem) = (Mock::new().m, Gem::SKY);
    let p = |x: f32, y: f32| c + vec2(x, y) * m;
    let (tl, tr, bl, br, waist) = (p(-13.0, -18.0), p(13.0, -18.0), p(-13.0, 18.0), p(13.0, 18.0), p(0.0, 0.0));
    for (a, b) in [(tl, tr), (bl, br), (tl, waist), (tr, waist), (waist, bl), (waist, br)] {
        thread(a, b, gem, m);
    }
    let fall = (now / 1.6).fract(); // a grain of sand drops from the waist
    let grain = p(0.0, 2.0 + 11.0 * fall);
    jw.glow(grain, 9.0 * m, fade(LAMP, 0.5 * (1.0 - fall)));
    draw_circle(grain.x, grain.y, 1.3 * m, fade(LAMP, 1.0 - fall));
    jw.glow(p(0.0, 13.0), 12.0 * m, fade(LAMP, 0.45)); // the sand gathered below
    jewel::sparkle(p(0.0, 13.0), 6.0 * m, 0.0, LAMP);
    for (i, (q, s)) in [(tl, 7.0), (tr, 7.0), (bl, 7.0), (br, 7.0), (waist, 5.0)].into_iter().enumerate() {
        star(jw, q, s, gem, m, now, i);
    }
}

/// A star of a constellation glyph: a soft glow in the gem, a twinkling sparkle (as Feed's heart of stars).
fn star(jw: &Jewels, p: Vec2, size: f32, gem: usize, m: f32, now: f32, i: usize) {
    jw.glow(p, size * 1.8 * m, fade(GEMS[gem], 0.7));
    jewel::sparkle(p, size * m * (0.85 + 0.15 * (now * 2.0 + i as f32 * 1.3).sin()), 0.0, mix(LIGHT[gem], WHITE, 0.4));
}
/// A thread between stars, in the gem's light.
fn thread(a: Vec2, b: Vec2, gem: usize, m: f32) {
    draw_line(a.x, a.y, b.x, b.y, 1.4 * m, fade(LIGHT[gem], 0.8));
}

/// The House glyph: a constellation of a little house (roof peak, eaves, corners) with a warm star in its window.
fn house_stars(jw: &Jewels, c: Vec2, gem: usize, m: f32, now: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * m;
    // a roof that overhangs straight walls, so it reads as a house and not a pentagon
    let (top, el, er) = (p(0.0, -20.0), p(-21.0, -2.0), p(21.0, -2.0));
    let (wl, wr, bl, br) = (p(-14.0, -2.0), p(14.0, -2.0), p(-14.0, 18.0), p(14.0, 18.0));
    for (a, b) in [(top, el), (top, er), (el, er), (wl, bl), (wr, br), (bl, br)] {
        thread(a, b, gem, m);
    }
    let win = p(0.0, 8.0);
    jw.glow(win, 14.0 * m * (0.9 + 0.1 * (now * 1.7).sin()), fade(LAMP, 0.55)); // the hearth, lit inside
    jewel::sparkle(win, 7.0 * m, 0.0, LAMP);
    for (i, (q, s)) in [(top, 10.0), (el, 6.5), (er, 6.5), (bl, 6.0), (br, 6.0)].into_iter().enumerate() {
        star(jw, q, s, gem, m, now, i);
    }
}

/// The Map glyph: a folded map in light line (three panels), a dotted trail of stars over it to a bright star.
fn map_stars(jw: &Jewels, c: Vec2, gem: usize, m: f32, now: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * m;
    let edge = [p(-20.0, -13.0), p(-7.0, -17.0), p(7.0, -13.0), p(20.0, -17.0), p(20.0, 15.0), p(7.0, 19.0), p(-7.0, 15.0), p(-20.0, 19.0), p(-20.0, -13.0)];
    for w in edge.windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 2.0 * m, fade(WHITE, 0.9));
    }
    for (a, b) in [(edge[1], edge[6]), (edge[2], edge[5])] {
        draw_line(a.x, a.y, b.x, b.y, 1.2 * m, fade(WHITE, 0.55)); // the folds
    }
    // the trail runs between the folds, not on them: two small stars and the bright one it leads to
    let trail = [p(-14.0, 10.0), p(0.0, 4.0), p(13.0, -7.0)];
    dotted(&trail, 3.5 * m, 0.9 * m, fade(LIGHT[gem], 0.9));
    star(jw, trail[0], 4.5, gem, m, now, 0);
    star(jw, trail[1], 4.5, gem, m, now, 1);
    star(jw, trail[2], 9.5, gem, m, now, 2);
}

/// Chibi Bumbleina waving hello where the mirror stood (#599: centre ≈ 183,260 there; here larger and lower, as the
/// lane is gone), in the version for her pronouns. Tells the thought bubbles where her face is.
pub fn bumbleina_c(k: &Mock, jw: &Jewels, me: &coven_meta::copy::Bumbleina, now: f32) {
    use coven_meta::copy::Pronouns;
    let m = k.m;
    let pick = if me.pronouns == Pronouns::she_her() { 1 } else if me.pronouns == Pronouns::he_him() { 3 } else { 2 };
    TEX_C.with(|tex| {
        let t = &tex[pick];
        let h = C_HER_H * m;
        let w = h * t.width() / t.height();
        let c = k.p(C_HER.x, C_HER.y);
        jw.glow(c, 150.0 * m * (0.95 + 0.05 * (now * 1.2).sin()), fade(GLOW_PINK, 0.16)); // a soft moonlit stage, no ground
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        speaker(c + vec2(-6.0, -0.2 * C_HER_H) * m);
    });
}

/// Today's question: her diary on its own spot (#599 comment: at least a place button's size, off her frame), the
/// rose "?" gem on its corner while a question waits. True when tapped.
pub fn journal_c(k: &Mock, jw: &Jewels, ask: bool, now: f32) -> bool {
    let m = k.m;
    let c = k.p(C_JOURNAL.x, C_JOURNAL.y);
    TEX_C.with(|tex| {
        let t = &tex[0];
        let h = 66.0 * m;
        let w = h * t.width() / t.height();
        if ask {
            jw.glow(c, 52.0 * m, fade(GLOW_PINK, 0.3 + 0.06 * (now * 2.0).sin()));
        }
        let tilt = DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: -0.12, ..Default::default() };
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, WHITE, tilt);
        if ask {
            notify_dot(jw, c + vec2(w * 0.42, -h * 0.42), 9.5 * m, "?", now);
        }
        text(Style::CharmLabel.px(14.0 * m).tint(SILVER), "journal", vec2(c.x, c.y + h / 2.0 + 18.0 * m), 0.5);
    });
    tapped(Rect::new(c.x - 40.0 * m, c.y - 45.0 * m, 80.0 * m, 100.0 * m))
}

/// Take c's layout, mock px. The four lockets sit on a circle of radius `C_ORBIT` round Play, 30° off level.
pub const C_PLAY: Vec2 = vec2(195.0, 646.0);
pub const C_ORBIT: f32 = 136.0;
pub const C_R: f32 = 35.0;
pub const C_FOCUS: Vec2 = vec2(195.0 - 117.8, 646.0 - 68.0);
pub const C_FEED: Vec2 = vec2(195.0 + 117.8, 646.0 - 68.0);
pub const C_HOUSE: Vec2 = vec2(195.0 - 117.8, 646.0 + 68.0);
pub const C_MAP: Vec2 = vec2(195.0 + 117.8, 646.0 + 68.0);
pub const C_HER: Vec2 = vec2(180.0, 312.0);
pub const C_HER_H: f32 = 268.0;
pub const C_JOURNAL: Vec2 = vec2(332.0, 448.0);
pub fn is_c() -> bool {
    take().as_deref() == Some("c")
}
