//! The record player (#852): a House room drawn in light where she picks the music. Each place (home, levels, focus)
//! keeps a stack of records that take turns, like an old record changer (`coven_meta::records`). Swish a sleeve up
//! onto the platter (or tap it) and its record joins the end of this place's stack and plays now: the tonearm lifts,
//! the record drops and a gold ring flashes out, the arm settles back. Tap a disc in the stack to pick it; its plate
//! takes it off and it flies back to the tray. One always stays. Picking a place plays its record on the platter.
use crate::frame::Kit;
use crate::dev::dev;
use super::*;
use crate::ui::local::Local;
use crate::ui::light::{arc, dot, ease, light, ring};
use coven_meta::records::{Records, PLACES};
use coven_meta::Save;
use std::f32::consts::{PI, TAU};

// a sleeve's cover picture, drawn in light
const LANTERN: usize = 0;
const SIGIL: usize = 1;
const STARS: usize = 2;
const CASTLE: usize = 3;
const STORM: usize = 4;
const RAIN: usize = 5;
const KEYS: usize = 6;
/// Covers from here on are the twenty runes (#922); each new record takes the next free one, `RUNE0 + n`.
pub(super) const RUNE0: usize = 7;

/// Every record she has: its music track, its name, its cover picture and its colour. Names are placeholders until a
/// sound session names the tracks; they live only here. The boss track (22) stays fixed on hard levels, so no record.
pub(super) const RECORDS: [(usize, &str, usize, usize); 18] = [
    (0, "lantern light", LANTERN, Gem::AMBER),
    (1, "sigil dance", SIGIL, Gem::ROSE),
    (2, "quiet stars", STARS, Gem::SKY),
    (3, "hearth glow", LANTERN, Gem::AMBER),
    (5, "storm sigils", STORM, Gem::VIOLET),
    (6, "spell reel", SIGIL, Gem::ROSE),
    (8, "moon hush", STARS, Gem::SKY),
    (10, "star choir", KEYS, Gem::SUN),
    (11, "storybook", LANTERN, Gem::AMBER),
    (12, "storybook ii", LANTERN, Gem::ROSE),
    (13, "cloud kingdom", CASTLE, Gem::MINT),
    (14, "rain on glass", RAIN, Gem::SKY),
    (15, "rainy day", RAIN, Gem::MINT),
    (16, "starry night", STARS, Gem::SKY),
    (17, "night garden", STARS, Gem::MINT),
    (19, "glimmer step", SIGIL, Gem::ROSE),
    (23, "dreamy keys", KEYS, Gem::SUN),
    (coven_meta::records::BOARD_8, "storm dance", STORM, Gem::VIOLET), // legacy owners only
];

/// The picked place and its latest sleeve drop.
static PLACE: Local<usize> = Local::new(0);
static DROP: Local<Option<RecordDrop>> = Local::new(None);
/// The stack disc she has picked (its track), waiting for the plate.
static PICK: Local<Option<usize>> = Local::new(None);

const CLEAR: f32 = 0.18;
const CONTACT: f32 = 0.48;
const CUED: f32 = 0.84;

#[derive(Clone, Copy)]
struct RecordDrop {
    place: usize,
    previous: usize,
    record: usize,
    started: f64,
    arm_from: f32,
}

/// Fraction of the swing from the groove to the parked position.
fn arm_swing(t: f32, from: f32) -> f32 {
    if t < CLEAR {
        from + (1.0 - from) * ease(t / CLEAR)
    } else {
        1.0 - ease((t - CONTACT) / (CUED - CONTACT))
    }
}

/// The record for music track `slot`.
pub(super) fn record(slot: usize) -> (usize, &'static str, usize, usize) {
    RECORDS.iter().copied().find(|r| r.0 == slot).unwrap_or(RECORDS[0])
}

/// The track on the platter: the top of the picked place's stack. The room plays it.
pub fn platter(r: &Records) -> usize {
    r.stack(PLACE.get()).last().copied().unwrap_or(0)
}

/// A cover picture, drawn in light about `c` at `s` per mock px.
fn cover_art(pic: usize, c: Vec2, s: f32, col: Color, a: f32, m: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    let ink = mix(col, WHITE, 0.6);
    let l = |pts: &[Vec2]| light(pts, 1.0, ink, a, m * s.min(1.0));
    match pic {
        // a hanging lantern, glowing
        LANTERN => {
            l(&arc(p(0.0, -13.0), 3.0 * s, 3.0 * s, 0.0, TAU, 10));
            l(&[p(-6.0, -6.0), p(6.0, -6.0), p(4.0, -10.0), p(-4.0, -10.0), p(-6.0, -6.0)]);
            l(&[p(-6.0, -6.0), p(-7.0, 8.0), p(7.0, 8.0), p(6.0, -6.0)]);
            l(&[p(-8.0, 8.0), p(8.0, 8.0)]);
            dot(p(0.0, 1.0), 3.0 * s, fade(LAMP, a));
        }
        // two triangles in a ring, dots dancing round
        SIGIL => {
            l(&[p(0.0, -10.0), p(9.0, 6.0), p(-9.0, 6.0), p(0.0, -10.0)]);
            l(&[p(0.0, 10.0), p(9.0, -6.0), p(-9.0, -6.0), p(0.0, 10.0)]);
            dotted(&arc(c, 13.0 * s, 13.0 * s, 0.0, TAU, 20), 4.0 * s, 0.9 * s, fade(ink, 0.8 * a));
        }
        // a crescent and three stars
        STARS => {
            let mut moon = arc(p(-3.0, 0.0), 10.0 * s, 10.0 * s, 0.6 * PI, 1.9 * PI, 14);
            let (upper, lower) = (moon[moon.len() - 1], moon[0]);
            let bend = p(-10.0, -9.0);
            moon.extend((1..=12).map(|i| {
                let t = i as f32 / 12.0;
                upper.lerp(bend, t).lerp(bend.lerp(lower, t), t)
            }));
            l(&moon);
            for (x, y, r) in [(9.0, -8.0, 3.5), (11.0, 5.0, 2.5), (3.0, 11.0, 2.0)] {
                icon::draw(Icon::Sparkle, p(x, y), 2.0 * r * s, fade(WHITE, a));
            }
        }
        // a little castle on a cloud
        CASTLE => {
            l(&[p(-5.0, 2.0), p(-5.0, -6.0), p(-2.0, -11.0), p(1.0, -6.0), p(1.0, -2.0), p(5.0, -2.0), p(5.0, -8.0), p(7.0, -11.0), p(9.0, -8.0), p(9.0, 2.0)]);
            for (x, r) in [(-8.0, 6.0), (1.0, 8.0), (10.0, 5.0)] {
                l(&arc(p(x, 6.0), r * s, r * 0.7 * s, PI, TAU, 10));
            }
            l(&[p(-14.0, 6.0), p(15.0, 6.0)]);
        }
        // a storm cloud and its gold bolt
        STORM => {
            for (x, r) in [(-6.0, 6.0), (2.0, 8.0), (10.0, 5.0)] {
                l(&arc(p(x, -2.0), r * s, r * 0.75 * s, PI, TAU, 10));
            }
            l(&[p(-12.0, -2.0), p(15.0, -2.0)]);
            light(&[p(2.0, 0.0), p(-3.0, 7.0), p(2.0, 7.0), p(-2.0, 14.0)], 1.0, STAR_GOLD, a, m * s.min(1.0));
        }
        // a little arched window, raindrops running down
        RAIN => {
            let mut win = vec![p(-10.0, 12.0), p(-10.0, -4.0)];
            win.extend(arc(p(0.0, -4.0), 10.0 * s, 9.0 * s, PI, TAU, 10));
            win.extend([p(10.0, 12.0), p(-10.0, 12.0)]);
            l(&win);
            l(&[p(0.0, -13.0), p(0.0, 12.0)]);
            for (x, y) in [(-5.0, -3.0), (5.0, 2.0), (-4.0, 7.0), (6.0, -6.0)] {
                dot(p(x, y), 1.6 * s, fade(WHITE, 0.9 * a));
            }
        }
        // a rune: light-line strokes and one gold accent
        n if n >= RUNE0 => {
            for (gold, pts) in super::runes::RUNES[(n - RUNE0).min(19)] {
                let v: Vec<Vec2> = pts.iter().map(|&(x, y)| p(x, y)).collect();
                light(&v, 1.0, if *gold { LAMP } else { ink }, a, m * s.min(1.0));
            }
        }
        // piano keys and a note rising
        _ => {
            l(&[p(-13.0, 4.0), p(13.0, 4.0), p(13.0, 12.0), p(-13.0, 12.0), p(-13.0, 4.0)]);
            for x in [-7.0, -1.0, 5.0] {
                draw_rectangle(p(x, 4.0).x, p(x, 4.0).y, 3.0 * s, 5.0 * s, fade(ink, a));
            }
            l(&[p(4.0, -12.0), p(4.0, 0.0)]);
            l(&[p(4.0, -12.0), p(9.0, -9.0)]);
            dot(p(1.5, 0.0), 3.0 * s, fade(ink, a));
        }
    }
}

/// A record in its sleeve: a little album cover in its colour (lighter at the top), its picture in a beaded border with
/// star studs at the corners and a pink ribbon tab, the record slid half out to the right; `on` adds the gold note badge.
pub(super) fn sleeve(jw: &Jewels, c: Vec2, s: f32, a: f32, slot: usize, on: bool, m: f32) {
    let (_, _, pic, gem) = record(slot);
    sleeve_of(jw, c, s, a, (pic, gem), on, m);
}

/// A sleeve for a cover picture and colour: the gallery shows every rune this way.
pub(super) fn sleeve_of(jw: &Jewels, c: Vec2, s: f32, a: f32, (pic, gem): (usize, usize), on: bool, m: f32) {
    let h = 23.0 * s * m;
    if a <= 0.0 {
        let q = |x: f32, y: f32| c + vec2(x, y) * h;
        dotted(&[q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0), q(-1.0, -1.0)], 4.0 * m, 0.9 * m, fade(SILVER, 0.4));
        return;
    }
    let col = GEMS[gem];
    let cover = sleeve_rect(c, s, m);
    let disc = vec2(cover.right() - h * 0.35, c.y);
    dot(disc, h * 0.92, fade(VINYL, a));
    ring(disc, h * 0.92, 1.2 * m, fade(SILVER_PALE, 0.85 * a));
    ring(disc, h * 0.66, 0.7 * m, fade(SILVER, 0.3 * a));
    dot(disc, h * 0.24, fade(col, a));
    jacket(jw, cover, s, a, (pic, gem), on, m);
}

pub(super) fn sleeve_rect(c: Vec2, s: f32, m: f32) -> Rect {
    let h = 23.0 * s * m;
    Rect::new(c.x - h - 4.0 * s * m, c.y - h, 2.0 * h, 2.0 * h)
}

/// The paper part alone, so the cart can pull the vinyl out from behind it.
pub(super) fn jacket(jw: &Jewels, cover: Rect, s: f32, a: f32, (pic, gem): (usize, usize), on: bool, m: f32) {
    let col = GEMS[gem];
    jw.glow(cover.center(), cover.h * 0.8, fade(col, 0.2 * a));
    rrect_fill(cover, 6.0 * s * m, |y| fade(mix(mix(col, NIGHT_FACE, 0.35), mix(col, NIGHT_FACE, 0.7), y), a));
    outline(&rrect_points(cover, 6.0 * s * m), 1.5 * m, fade(mix(col, WHITE, 0.55), a));
    let inner = Rect::new(cover.x + 4.5 * s * m, cover.y + 4.5 * s * m, cover.w - 9.0 * s * m, cover.h - 9.0 * s * m);
    let ip = rrect_points(inner, 3.5 * s * m);
    dotted(&ip.iter().copied().chain(ip.first().copied()).collect::<Vec<_>>(), 3.5 * m, 0.8 * m, fade(mix(col, WHITE, 0.7), 0.7 * a));
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        icon::draw(Icon::Sparkle, vec2(inner.x + x * inner.w, inner.y + y * inner.h), 6.4 * s * m, fade(WHITE, 0.9 * a));
    }
    cover_art(pic, cover.center() - vec2(0.0, 2.0 * s * m), s * m.max(1.0) * 0.95, col, a, m);
    let rb = Rect::new(cover.x - 3.0 * s * m, cover.y + cover.h * 0.62, 7.0 * s * m, 10.0 * s * m);
    draw_triangle(vec2(rb.x, rb.y), vec2(rb.right(), rb.y), vec2(rb.x, rb.bottom()), fade(mix(PINK, WHITE, 0.2), a));
    if on {
        let b = vec2(cover.right() - 1.0 * m, cover.y + 1.0 * m);
        dot(b, 8.0 * m, fade(NIGHT_FACE, a));
        ring(b, 8.0 * m, 1.2 * m, fade(STAR_GOLD, a));
        icon::draw(Icon::Music, b, 11.0 * m, fade(STAR_GOLD, a));
    }
}

/// A record on the platter, turned by `spin`: grooves, a sheen turning with it, its label showing the cover picture.
pub(super) fn disc(jw: &Jewels, c: Vec2, r: f32, slot: usize, spin: f32, m: f32) {
    let (_, _, pic, gem) = record(slot);
    dot(c, r, VINYL);
    for g in 0..6 {
        ring(c, r * (0.42 + g as f32 * 0.1), 0.7 * m, fade(SILVER, 0.16));
    }
    ring(c, r, 1.4 * m, fade(SILVER_PALE, 0.7));
    for d in [0.0, PI] {
        let s0 = spin + d;
        let pts: Vec<Vec2> = (0..=8).map(|j| c + Vec2::from_angle(s0 + j as f32 * 0.06) * r * 0.78).collect();
        light(&pts, 1.0, WHITE, 0.25, m);
    }
    label_of(jw, c, r, (pic, gem), spin, m);
}

/// A record's label for a cover picture and colour, sized for a disc of radius `r`: the gallery shows every rune this way.
pub(super) fn label_of(jw: &Jewels, c: Vec2, r: f32, (pic, gem): (usize, usize), spin: f32, m: f32) {
    let col = GEMS[gem];
    dot(c, r * 0.24, mix(col, NIGHT_FACE, 0.45));
    cover_art(pic, c, r * 0.0105 / m.max(0.01) * m.max(1.0), col, 1.0, m);
    ring(c, r * 0.22, 1.2 * m, mix(col, WHITE, 0.5));
    ring(c, r * 0.15, 0.8 * m, fade(mix(col, WHITE, 0.5), 0.6));
    jw.glow(c, r * 0.35, fade(col, 0.3));
    // the marker would cross the strokes of most runes, which already say which record this is
    if pic < RUNE0 {
        icon::draw(Icon::Sparkle, c + Vec2::from_angle(spin) * r * 0.21, r * 0.08, fade(WHITE, 0.9));
    }
    dot(c, 2.2 * m, SILVER_PALE);
}

/// The plinth in light: its outline and dotted inlay, twinkling gold studs at the corners, little feet, the platter's
/// silver ring, a knob and the speed slider.
fn plinth(jw: &Jewels, k: &Mock, pc: Vec2, pr: f32, now: f32) {
    let (m, px, col) = (k.m, |x: f32, y: f32| k.p(x, y), GEMS[Gem::SKY]);
    let plinth = k.r(44.0, 208.0, 302.0, 300.0);
    jw.glow(plinth.center(), 220.0 * m, fade(col, 0.1));
    let pts = rrect_points(plinth, 26.0 * m);
    light(&pts.iter().copied().chain(pts.first().copied()).collect::<Vec<_>>(), 1.0, col, 0.85, m);
    let inl = Rect::new(plinth.x + 11.0 * m, plinth.y + 11.0 * m, plinth.w - 22.0 * m, plinth.h - 22.0 * m);
    let ip = rrect_points(inl, 18.0 * m);
    dotted(&ip.iter().copied().chain(ip.first().copied()).collect::<Vec<_>>(), 6.0 * m, 1.0 * m, fade(SILVER_PALE, 0.4));
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let q = vec2(plinth.x + 6.0 * m + x * (plinth.w - 12.0 * m), plinth.y + 6.0 * m + y * (plinth.h - 12.0 * m));
        icon::draw(Icon::Sparkle, q, 12.0 * m * (0.85 + 0.15 * (now * 1.6 + x * 2.0 + y).sin()), STAR_GOLD);
    }
    for x in [70.0, 320.0] {
        light(&arc(px(x, 508.0), 10.0 * m, 7.0 * m, 0.0, PI, 8), 1.0, col, 0.6, m);
    }
    light(&arc(pc, pr + 9.0 * m, pr + 9.0 * m, 0.0, TAU, 64), 1.0, SILVER, 0.45, m);
    ring(px(84.0, 478.0), 9.0 * m, 1.4 * m, fade(SILVER_PALE, 0.7));
    light(&[px(286.0, 478.0), px(316.0, 478.0)], 1.0, SILVER, 0.5, m);
    dot(px(296.0, 478.0), 3.5 * m, fade(SILVER_PALE, 0.9));
    // little notes float up over the plinth's top-left corner, never crossing its edge
    for j in 0..4 {
        let u = (now * 0.35 + j as f32 * 0.25) % 1.0;
        let q = px(70.0 + (u * 9.0 + j as f32).sin() * 8.0, 196.0 - 40.0 * u);
        icon::draw(Icon::Music, q, 15.0 * m, fade(mix(col, WHITE, 0.5), (1.0 - u) * 0.8 * (u * 6.0).min(1.0)));
    }
}

/// One frame of the stack: a tap on disc `tapped` picks it (and never removes it); the plate takes the picked record
/// off. Returns the track that came off.
fn disc_step(r: &mut Records, place: usize, pick: &mut Option<usize>, tapped: Option<usize>, plate: bool) -> Option<usize> {
    if let Some(j) = tapped {
        *pick = r.stack(place).get(j).copied();
    } else if plate {
        let s = pick.take()?;
        let j = r.stack(place).iter().position(|&t| t == s)?;
        return r.remove(place, j).then_some(s);
    }
    None
}

/// The record player. Adding or taking off a record saves at once.
pub fn draw(kit: &Kit, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let px = |x: f32, y: f32| k.p(x, y);
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the record player", true, None);

    // where it plays: Main's own lockets, smaller (the House for home, Play's spell for levels, the hourglass for focus)
    stage::part(1, k.r(8.0, 84.0, 374.0, 70.0));
    let mut place = dev().role.clone().filter(|_| crate::store::test_bank().is_some()).and_then(|v| v.parse().ok()).unwrap_or(PLACE.get()).min(2);
    let lr = 25.0 * m;
    let sm = lr / 35.0;
    for (i, label) in PLACES.into_iter().enumerate() {
        let c = px(115.0 + i as f32 * 80.0, 116.0);
        let gem = [Gem::AMBER, Gem::VIOLET, Gem::SKY][i];
        let mut lk = Locket::new(c, lr, gem).label(label);
        if i == place {
            lk = lk.bright();
            jw.glow(c, 46.0 * m, fade(GEMS[gem], 0.3 + 0.08 * (now * 2.0).sin()));
        }
        let tapped = lk
            .draw(jw, &|c| match i {
                0 => icon::stars(icon::Stars::House, c, sm),
                1 => spell(jw, c, lr / 1.08, 10, 0, Spell::Door, now, m),
                _ => icon::stars(icon::Stars::Focus, c, sm),
            })
            .tapped;
        if tapped {
            place = i;
        }
    }
    if place != PLACE.replace(place) {
        DROP.set(None);
        PICK.set(None);
    }

    // the player: the plinth, the record on the platter dropping in when it's new, the spindle, the tonearm
    stage::part(2, k.r(20.0, 170.0, 350.0, 420.0));
    let (pc, pr) = (px(176.0, 358.0), 100.0 * m);
    plinth(jw, &k, pc, pr, now);
    let stack = save.records.stack(place).to_vec();
    let top = platter(&save.records);
    let drop = DROP.get().filter(|d| d.place == place && d.record == top && !motion::reduced());
    let t = drop.map_or(f32::INFINITY, |d| (get_time() - d.started) as f32);
    let swing = drop.map_or(0.0, |d| arm_swing(t, d.arm_from));
    if let Some(d) = drop.filter(|_| t < CONTACT) {
        disc(jw, pc, pr, d.previous, now * 1.8, m);
    }
    if t >= CLEAR {
        let u = ((t - CLEAR) / (CONTACT - CLEAR)).min(1.0);
        let at = pc - vec2(0.0, 70.0 * m * (1.0 - u * u));
        disc(jw, at, pr, top, now * 1.8, m);
    }
    if (CONTACT..CUED).contains(&t) {
        let u = (t - CONTACT) / (CUED - CONTACT);
        ring(pc, pr * (1.0 + 0.25 * ease(u)), 2.2 * m * (1.0 - u), fade(STAR_GOLD, 1.0 - u));
    }
    // Elbow, cartridge and stylus share the bearing. Both arm sections keep their lengths.
    let pivot = px(312.0, 236.0);
    let rot = Vec2::from_angle(-0.25 * swing);
    let on_arm = |x, y| pivot + rot.rotate(vec2(x, y) * m);
    ring(pivot, 12.0 * m, 1.6 * m, fade(SILVER_PALE, 0.9));
    dot(pivot, 4.0 * m, fade(SILVER_PALE, 0.9));
    light(&[pivot, on_arm(6.0, 94.0), on_arm(-60.0, 164.0)], 1.0, SILVER, 0.95, m);
    let [a, b, c, d] = [(-68.0, 161.0), (-52.0, 161.0), (-52.0, 171.0), (-68.0, 171.0)].map(|(x, y)| on_arm(x, y));
    draw_triangle(a, b, c, fade(SILVER_PALE, 0.85));
    draw_triangle(a, c, d, fade(SILVER_PALE, 0.85));

    // what's playing, and the stack as small discs showing their covers (the playing one glows gold). Tap one to pick
    // it: it lifts and its name and cover show here; only the plate under it takes it off
    let n = stack.len();
    let picked = PICK.get().filter(|s| n > 1 && stack.contains(s));
    let shown = picked.unwrap_or(top);
    text(Style::Heading.px(22.0 * m).tint(WHITE), record(shown).1, px(195.0, 548.0), 0.5);
    if picked.is_some() {
        sleeve(jw, px(62.0, 548.0), 0.8, 1.0, shown, false, m);
    }
    let when = ["at home", "during challenges", "during focus"][place];
    let line = match n {
        1 => format!("plays {when}"),
        n => format!("{n} records take turns {when}"),
    };
    text(Style::Label.px(13.0 * m).tint(LABEL), &line, px(195.0, 570.0), 0.5);
    let pitch = if n > 1 { (330.0 / (n - 1) as f32).min(40.0) } else { 0.0 };
    let dr = (pitch * 0.4).clamp(9.0, 13.0);
    let slot_x = |j: usize| 195.0 + (j as f32 - (n - 1) as f32 / 2.0) * pitch;
    let mut tapped = None;
    for (j, &slot) in stack.iter().enumerate() {
        let lift = if picked == Some(slot) { 9.0 * m } else { 0.0 };
        let c = px(slot_x(j), 616.0) - vec2(0.0, lift);
        if j == n - 1 || picked == Some(slot) {
            jw.glow(c, (dr + 5.0) * m, fade(STAR_GOLD, 0.35 + 0.15 * (now * 2.0).sin()));
        }
        let (_, _, pic, gem) = record(slot);
        dot(c, dr * m, VINYL);
        ring(c, dr * m, 1.0 * m, fade(SILVER_PALE, 0.7));
        dot(c, dr * 0.78 * m, mix(GEMS[gem], NIGHT_FACE, 0.5));
        cover_art(pic, c, dr * 0.05 * m, GEMS[gem], 1.0, m);
        let hit = (pitch.max(2.0 * dr) / 2.0).min(16.0) * m;
        if n > 1 && control::tap(Rect::new(c.x - hit, c.y - 16.0 * m, 2.0 * hit, 32.0 * m), None).tapped {
            tapped = Some(j);
        }
    }
    let at = picked.and_then(|s| stack.iter().position(|&t| t == s));
    let plate_tapped = at.is_some_and(|j| {
        let r = k.r((slot_x(j) - 80.0).clamp(25.0, 205.0), 640.0, 160.0, 26.0);
        rrect_fill(r, 13.0 * m, |_| fade(mix(STAR_GOLD, NIGHT_FACE, 0.7), 0.95));
        outline(&rrect_points(r, 13.0 * m), 1.2 * m, fade(STAR_GOLD, 0.8));
        text(Style::Small.px(11.0 * m).tint(CREAM), "put it back in the tray", r.center(), 0.5);
        control::tap(r, None).tapped
    });
    let mut pick = picked;
    if let Some(gone) = disc_step(&mut save.records, place, &mut pick, tapped, plate_tapped) {
        DROP.set(None);
        store.write(save);
        // the removed record flies back down to its sleeve in the tray (the swish-up in reverse)
        if let (Some(i), Some(j)) = (RECORDS.iter().position(|r| r.0 == gone), at) {
            swish::float_home(i, px(slot_x(j), 616.0));
        }
    }
    PICK.set(pick);

    // the tray: every record she has; swish one up onto the platter and it joins this place's turns, playing now
    let target = Rect::new(pc.x - 150.0 * m, pc.y - 150.0 * m, 300.0 * m, 300.0 * m);
    let tray = if save.owns_record(coven_meta::records::BOARD_8) { &RECORDS[..] } else { &RECORDS[..RECORDS.len() - 1] };
    let used = swish::tray(jw, &k, 22, tray.len(), target, &|i| save.owns_record(tray[i].0), &|i, c, a, held| {
        sleeve(jw, c, if held { a } else { 1.0 }, if held { 1.0 } else { a }, tray[i].0, !held && stack.contains(&tray[i].0), m);
        if !held && a > 0.0 {
            let own = save.owns_record(tray[i].0);
            text(Style::Small.px(11.0 * m).fit(tray[i].1, 72.0 * m).tint(if own { CREAM } else { LABEL }), if own { tray[i].1 } else if coven_meta::shop::cart_open(save) { "find or buy" } else { "find in play" }, c + vec2(0.0, 42.0 * m), 0.5);
        }
    });
    if let Some(i) = used.filter(|&i| !save.owns_record(tray[i].0)) {
        let also = if coven_meta::shop::cart_open(save) { " or at the moth tailor" } else { "" };
        why_not(&format!("{}: find it after a challenge{also} ✨", tray[i].1));
    } else if let Some(i) = used {
        save.records.add(place, tray[i].0);
        store.write(save);
        DROP.set(Some(RecordDrop { place, previous: top, record: tray[i].0, started: get_time(), arm_from: swing }));
    }
    back.then_some(Event::Back)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arm_clears_the_platter_and_waits_for_contact() {
        let _serial = crate::ui::local::serial();
        assert_eq!(arm_swing(0.0, 0.4), 0.4);
        assert!(arm_swing(CLEAR / 2.0, 0.4) > 0.4);
        assert_eq!(arm_swing(CLEAR, 0.0), 1.0);
        assert_eq!(arm_swing(CONTACT, 0.0), 1.0);
        assert_eq!(arm_swing(CUED, 0.0), 0.0);
    }

    #[test]
    fn each_rune_is_in_its_box_with_one_gold_accent() {
        let _serial = crate::ui::local::serial();
        for (i, strokes) in super::super::runes::RUNES.iter().enumerate() {
            assert!(strokes.iter().any(|s| s.0), "rune {i} has a gold stroke");
            assert!(strokes.iter().all(|s| s.1.len() >= 2 && s.1.iter().all(|&(x, y)| x.abs() <= 18.0 && y.abs() <= 18.0)), "rune {i} stays near its -16..16 box");
        }
    }

    #[test]
    fn a_tap_picks_a_disc_and_only_the_plate_takes_it_off() {
        let _serial = crate::ui::local::serial();
        let mut r = Records::default();
        let before = r.stack(0).to_vec();
        let mut pick = None;
        assert_eq!(disc_step(&mut r, 0, &mut pick, Some(0), false), None);
        assert_eq!(pick, Some(before[0]));
        assert_eq!(r.stack(0).to_vec(), before, "a tap removes nothing");
        disc_step(&mut r, 0, &mut pick, Some(1), false);
        assert_eq!(pick, Some(before[1]), "another disc takes the pick");
        assert_eq!(disc_step(&mut r, 0, &mut pick, None, true), Some(before[1]));
        assert_eq!((pick, r.stack(0).len()), (None, before.len() - 1));
    }

    #[test]
    fn every_track_in_a_stack_is_one_record() {
        let _serial = crate::ui::local::serial();
        assert_eq!(RECORDS.last().unwrap().0, coven_meta::records::BOARD_8, "the tray hides this last sleeve for new players");
        let r = Records::default();
        let mut tracks: Vec<usize> = (0..3).flat_map(|p| r.stack(p).to_vec()).collect();
        tracks.push(coven_meta::records::BOARD_8); // still available to existing owners
        tracks.sort();
        let mut have: Vec<usize> = RECORDS.iter().map(|r| r.0).collect();
        have.sort();
        assert_eq!(have, tracks, "each home, levels and focus track is a record, once");
        let mut names: Vec<&str> = RECORDS.iter().map(|r| r.1).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), RECORDS.len(), "names are unique");
        assert_eq!(platter(&r), *r.stack(0).last().unwrap(), "the room plays the top of the picked place's stack");
    }
}
