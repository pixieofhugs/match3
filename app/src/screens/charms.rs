//! "her magic" (#1306): the Charms page, from Main's Charms locket. Her magic orb in the middle, filled with this week's
//! light, and Bumbleina floating on it; the quick charms (the garland's) on an inner ring and the other shelf items on an
//! outer ellipse. Each item with minutes in the last 7 days pours a stream of its colour into the orb. Her journey
//! (#1085) is a constellation across the top. A tap opens that item's week; "i did it" there logs it but pays no mana.
use super::*;
use crate::ui::local::Local;
use crate::ui::motion;
use coven_meta::body_charm::{BodyCharm, BodyCharms, Journey, JOURNEYS};
use coven_meta::shelf::Item;
use coven_meta::Save;
use ui::control::{self, Plate};

/// The item whose week card is open.
static OPEN: Local<Option<u32>> = Local::new(None);
/// The item just ticked here, and when: its stream runs bright for a moment.
static TICKED: Local<Option<(u32, f64)>> = Local::new(None);

const ORB: (f32, f32, f32) = (195.0, 486.0, 54.0);
const INNER_R: f32 = 96.0;
const INNER_LOCKET: f32 = 19.0;
/// The quick charms' slots round the orb, degrees (y down): the diagonals first, clear of her above it, then below, then a side.
const INNER_AT: [f32; 6] = [-130.0, -50.0, 130.0, 50.0, 90.0, 180.0];
/// The outer ellipse's radii: tall, so the tasks near the diagonals sit well below or above the quick charms.
const OUTER: (f32, f32) = (150.0, 220.0);

/// A locket's place in mock px about the orb's centre, its radius, and whether its label sits above it (the upper
/// quick charms, whose labels would otherwise run into the orb).
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec2,
    r: f32,
    above: bool,
}

/// Where `inner` quick charms and then `outer` tasks sit.
fn layout(inner: usize, outer: usize) -> Vec<Spot> {
    let mut v: Vec<Spot> = INNER_AT.iter().take(inner).map(|a| Vec2::from_angle(a.to_radians()) * INNER_R).map(|at| Spot { at, r: INNER_LOCKET, above: at.y < -1.0 }).collect();
    let r = if outer <= 9 { 27.0 } else if outer <= 12 { 24.0 } else { 21.0 };
    v.extend((0..outer).map(|i| {
        let a = (-90.0 + 360.0 * i as f32 / outer as f32).to_radians();
        Spot { at: vec2(a.cos() * OUTER.0, a.sin() * OUTER.1), r, above: false }
    }));
    v
}

/// The box a spot's label may fill, mock px about the orb's centre (the text is fitted to its width), and its baseline.
fn label_box(s: Spot) -> (Rect, f32) {
    let w = 2.0 * s.r + 34.0;
    let base = if s.above { s.at.y - s.r - 8.0 } else { s.at.y + s.r + 17.0 };
    (Rect::new(s.at.x - w / 2.0, base - 11.0, w, 14.0), base)
}

/// Clears the open card on the way out.
pub fn leave() {
    OPEN.set(None);
}

/// How full a locket is for `min` minutes this week: a first minute shows, and it eases toward full.
fn locket_fill(min: u32) -> f32 {
    if min == 0 { 0.0 } else { 0.3 + 0.65 * (1.0 - (-(min as f32) / 45.0).exp()) }
}

/// How full her orb is for the week's `total` minutes: no goal, it just keeps rising more slowly.
fn orb_fill(total: u32) -> f32 {
    if total == 0 { 0.0 } else { 0.12 + 0.8 * (1.0 - (-(total as f32) / 240.0).exp()) }
}

/// The orb's word for its fill.
fn orb_word(f: f32) -> &'static str {
    match f {
        f if f <= 0.0 => "waiting for light",
        f if f < 0.4 => "a little light",
        f if f < 0.7 => "glowing",
        _ => "so full of light!",
    }
}

/// Whether `c` is already hers (on the garland or learned, by name or icon): a walked star.
fn walked(b: &BodyCharms, c: &BodyCharm) -> bool {
    b.garland.iter().chain(&b.journeys.learned).any(|g| g.name == c.name || g.glyph == c.glyph)
}

/// The journey the sky shows: of those open at `level` with a star still to walk, the one walked furthest; else Body, all lit.
fn journey(b: &BodyCharms, level: u32) -> Journey {
    let open = JOURNEYS.into_iter().filter(|j| j.moon() <= level && b.charm_for(*j).is_some());
    open.max_by_key(|j| j.charms().iter().filter(|c| walked(b, c)).count()).unwrap_or(Journey::Body) // a tie goes to the later one
}

/// The shown shelf items split into the quick charms (on the garland, at most 6) and the rest.
fn rings(save: &Save) -> (Vec<&Item>, Vec<&Item>) {
    let (mut inner, outer): (Vec<&Item>, Vec<&Item>) = save.shelf.shown().partition(|i| save.body_charms.garland.iter().any(|g| g.name == i.name));
    inner.truncate(INNER_AT.len());
    (inner, outer)
}

pub fn draw(save: &mut Save, store: &crate::store::Store, now: u64, jw: &Jewels, bee: crate::chibi::Art) -> Option<Event> {
    let k = Mock::new();
    let m = k.m;
    let calm = motion::reduced();
    let t = if calm { 0.0 } else { get_time() as f32 }; // reduced motion: everything rests still
    let off = focus_done::local_offset(now);
    let today = coven_meta::bonus::day(now, off);
    let week = save.shelf.last7(now, off);
    let mins = |id: u32| week.iter().find(|w| w.0 == id).map_or(0, |w| w.1);
    let card = OPEN.get().filter(|id| save.shelf.item(*id).is_some());

    stage::part(0, k.r(0.0, 0.0, 390.0, 80.0));
    // the design's "her magic": the pronoun guard (#348) keeps she/her out of strings, and it is the player's week
    let mut ev = header(jw, &k, "your magic", true, None).then_some(Event::Back);

    // the journey: a constellation across the top sky, walked stars lit, the next one twinkling with its step
    stage::part(1, k.r(0.0, 70.0, 390.0, 150.0));
    let j = journey(&save.body_charms, save.progress.level());
    let stars = j.charms();
    text(Style::Label.px(15.0 * m).tint(STAR_GOLD), &format!("the {} journey", j.name()), k.p(195.0, 92.0), 0.5);
    // its steps are the big stars on an arc across the sky; two small path stars link each step to the next
    let links = 3 * (stars.len().max(2) - 1);
    let at = |q: usize| {
        let u = q as f32 / links as f32;
        k.p(36.0 + 318.0 * u, 206.0 - 86.0 * (u * std::f32::consts::PI).sin())
    };
    let next = save.body_charms.charm_for(j).map(|c| c.name);
    let walk: Vec<bool> = stars.iter().map(|c| walked(&save.body_charms, c)).collect();
    let is_next = |i: usize| stars.get(i).is_some_and(|c| next.as_deref() == Some(c.name.as_str()));
    for i in 0..stars.len().saturating_sub(1) {
        let path: Vec<Vec2> = (3 * i..=3 * i + 3).map(at).collect();
        if walk[i] && walk[i + 1] {
            ui::light::light(&path, 1.0, STAR_GOLD, 1.0, m); // walked: a solid gold thread
        } else if walk[i] && is_next(i + 1) {
            dotted(&path, 7.0 * m, 1.4 * m, fade(STAR_GOLD, 0.85)); // on the way to the next step
        } else {
            dotted(&path, 9.0 * m, 0.9 * m, fade(SILVER, 0.35));
        }
        for q in 3 * i + 1..3 * i + 3 {
            let p = at(q);
            if walk[i] && walk[i + 1] {
                jw.glow(p, 16.0 * m, fade(GLOW_GOLD, 0.5));
                ui::light::dot(p, 2.6 * m, mix(STAR_GOLD, WHITE, 0.4));
            } else {
                ui::light::dot(p, 1.8 * m, fade(SILVER, 0.55));
            }
        }
    }
    for (i, c) in stars.iter().enumerate() {
        let p = at(3 * i);
        if walk[i] {
            jw.glow(p, 42.0 * m, fade(GLOW_GOLD, 0.55));
            twinkle(jw, p, 30.0 * m, t, i as f32 * 0.4);
        } else if is_next(i) {
            ui::light::ring(p, (11.0 + 2.0 * (t * 2.0).sin()) * m, 1.2 * m, fade(STAR_GOLD, 0.8));
            twinkle(jw, p, 22.0 * m, t, 1.3);
            let x = p.x.clamp(k.p(70.0, 0.0).x, k.p(320.0, 0.0).x); // an end star's step stays on the screen
            text(Style::Small.px(12.5 * m).tint(CREAM), &c.name, vec2(x, p.y + 28.0 * m), 0.5);
        } else {
            ui::light::dot(p, 3.0 * m, fade(SILVER, 0.6));
        }
    }

    // where everything sits
    stage::part(2, k.r(0.0, 220.0, 390.0, 560.0));
    let c = k.p(ORB.0, ORB.1);
    let (inner, outer) = rings(save);
    let places = layout(inner.len(), outer.len());
    let spots: Vec<(&Item, Vec2, f32, Spot)> = inner.iter().chain(&outer).zip(&places).map(|(it, s)| (*it, c + s.at * m, s.r, *s)).collect();

    // the streams: each item with minutes pours its colour into the orb, wider for more, flowing in
    let just = TICKED.get().filter(|j| get_time() - j.1 < 1.6);
    for &(it, p, r, s) in &spots {
        let min = mins(it.id);
        if min == 0 {
            continue;
        }
        let gem = it.gem as usize % 6;
        let end = c + (p - c).normalize_or_zero() * (ORB.2 + 8.0) * m;
        let dir = (c - p).normalize_or_zero();
        let start = p + dir * (r + if dir.y > 0.5 && !s.above { 24.0 } else { 0.0 }) * m; // one above the orb starts under its own label
        let side = (end - start).perp() * 0.18;
        let curve = |u: f32| start.lerp(end, u) + side * (u * std::f32::consts::PI).sin();
        let w = (2.0 + 1.6 * (min as f32).sqrt()).min(13.0) * m;
        let bright = if just.is_some_and(|j| j.0 == it.id) { 1.0 } else { 0.0 };
        let pts: Vec<Vec2> = (0..=20).map(|i| curve(i as f32 / 20.0)).collect();
        for s in pts.windows(2) {
            ui::light::line(s[0], s[1], w * 1.8, fade(LIGHT[gem], 0.12 + 0.1 * bright));
            ui::light::line(s[0], s[1], w, fade(LIGHT[gem], 0.35 + 0.3 * bright));
            ui::light::line(s[0], s[1], w * 0.3, fade(mix(LIGHT[gem], WHITE, 0.6), 0.7));
        }
        for q in 0..4 {
            let u = (t * 0.3 + q as f32 / 4.0 + it.id as f32 * 0.13).fract();
            ui::light::dot(curve(u), w * 0.32, fade(mix(LIGHT[gem], WHITE, 0.7), (u * std::f32::consts::PI).sin()));
        }
    }

    // her orb, this week's light, and her floating on it with her spell book
    let total: u32 = week.iter().map(|w| w.1).sum();
    let f = orb_fill(total);
    jw.glow(c, (ORB.2 + 70.0) * m, fade(GLOW_LAVENDER, 0.18 + 0.25 * f));
    mana_orb(c, ORB.2 * m, f, t, 0.0, (f > 0.0).then_some(f * 0.55), Some(Gem::VIOLET), m);
    text(Style::Label.px(12.5 * m).tint(WHITE).drop(Drop::Mana(1.5)), orb_word(f), c + vec2(0.0, 0.5 * ORB.2 * m), 0.5);
    chibi::draw(bee, chibi::Act::FocusRun, k.r(ORB.0 - 54.0, ORB.1 - ORB.2 - 104.0, 108.0, 108.0));

    // the lockets: filled and glowing with minutes, resting with a twinkle without; never greyed
    let mut hit = None;
    for (i, &(it, p, r, _)) in spots.iter().enumerate() {
        let min = mins(it.id);
        let r = r * m * (1.0 + 0.04 * (t * 1.6 + i as f32 * 0.9).sin());
        if charm_locket(jw, it, p, r, min, t, i, m, card.is_none()) {
            hit = Some(it.id);
        }
    }
    // the labels last, over every stream and glow, each fitted to its own box
    for &(it, _, _, s) in &spots {
        let (b, base) = label_box(s);
        let pen = Style::CharmLabel.px(13.0 * m).tint(if mins(it.id) > 0 { CREAM } else { SILVER });
        text(pen.fit(&it.name, b.w * m), &it.name, c + vec2(s.at.x, base) * m, 0.5);
    }
    text(Style::Label.px(13.0 * m).tint(LABEL), "tap a charm to see its sparkles", k.p(195.0, 812.0), 0.5);
    if let Some(id) = hit {
        OPEN.set(Some(id));
    }

    // the card: that item's last 7 days, and "i did it", which logs it for today and walks journeys but pays nothing
    if let Some(id) = card {
        stage::part(3, k.r(0.0, 0.0, 390.0, 844.0));
        if week_card(jw, &k, save, store, id, now, today, t) {
            leave();
        }
        ev = None;
    }
    ev
}

/// One item's locket at `p`, radius `r` (screen px): filled from the bottom in its colour with stars while it has
/// `min` minutes, a twinkle at rest without. True when tapped (only while `live`).
#[allow(clippy::too_many_arguments)]
fn charm_locket(jw: &Jewels, it: &Item, p: Vec2, r: f32, min: u32, t: f32, i: usize, m: f32, live: bool) -> bool {
    let gem = it.gem as usize % 6;
    let fill = locket_fill(min);
    locket(jw, p, r, m, 1.0, Some(if fill > 0.0 { LIGHT[gem] } else { GLOW_LAVENDER }), false);
    if fill > 0.0 {
        jw.glow(p, r * 2.0, fade(LIGHT[gem], 0.35));
        let ri = r - 3.5 * m;
        let level = p.y + ri - 2.0 * ri * fill + 1.2 * m * (t * 2.0 + i as f32).sin();
        let half = ((level - p.y) / ri).clamp(-1.0, 1.0).acos(); // the chord's half angle, from straight down
        let rim: Vec<Vec2> = (0..=24).map(|s| p + Vec2::from_angle(std::f32::consts::FRAC_PI_2 - half + 2.0 * half * s as f32 / 24.0) * ri).collect();
        let mid = vec2(p.x, (level + p.y + ri) / 2.0);
        let col = fade(mix(GEMS[gem], WHITE, 0.2), 0.62);
        rim.windows(2).for_each(|w| draw_triangle(mid, w[0], w[1], col));
        if let (Some(&a), Some(&b)) = (rim.first(), rim.last()) {
            draw_triangle(mid, a, b, col); // the flat top
            ui::light::line(a, b, 1.2 * m, fade(mix(LIGHT[gem], WHITE, 0.6), 0.9));
        }
        for s in 0..3 {
            let q = p + vec2((jewel::hash(7300 + i as u32, s) - 0.5) * 1.1 * ri, ri * (0.75 - 0.6 * jewel::hash(7400 + i as u32, s)));
            if q.y > level + 2.0 * m {
                ui::light::dot(q, (1.0 + 0.6 * (t * 3.0 + s as f32 * 2.0).sin()) * m, fade(WHITE, 0.85));
            }
        }
    }
    let initial: String = it.name.chars().take(1).collect();
    icon::body(it.glyph, &initial, p, r * 1.25, WHITE, fill > 0.0);
    if fill == 0.0 {
        twinkle(jw, p + vec2(r * 0.74, -r * 0.74), 10.0 * m, t, i as f32 * 0.53); // resting, not greyed
    }
    live && control::tap(Rect::new(p.x - r - 6.0 * m, p.y - r - 6.0 * m, 2.0 * r + 12.0 * m, 2.0 * r + 12.0 * m), None).tapped
}

/// Item `id`'s week: its minutes in the last 7 days and a star per day, and "i did it". True to close it.
#[allow(clippy::too_many_arguments)]
fn week_card(jw: &Jewels, k: &Mock, save: &mut Save, store: &crate::store::Store, id: u32, now: u64, today: u64, t: f32) -> bool {
    let m = k.m;
    let Some(it) = save.shelf.item(id).cloned() else { return true };
    scrim(jw, k);
    let panel = k.r(28.0, 300.0, 334.0, 290.0);
    sv(panel, 22.0 * m, m);
    let gem = it.gem as usize % 6;
    let per_day: Vec<u32> = (0..7).map(|d| save.shelf.history.iter().filter(|e| e.item == Some(id) && e.day + 6 - d == today).map(|e| e.min).sum()).collect();
    let min: u32 = per_day.iter().sum();
    let top = k.p(195.0, 352.0);
    locket(jw, top, 26.0 * m, m, 1.0, Some(LIGHT[gem]), false);
    icon::body(it.glyph, &it.name.chars().take(1).collect::<String>(), top, 32.0 * m, WHITE, true);
    text(Style::Heading.px(22.0 * m).tint(CREAM), &it.name, k.p(195.0, 406.0), 0.5);
    let line = match min {
        0 => "resting this week ✨".to_string(),
        1 => "1 minute of light this week".to_string(),
        n => format!("{n} minutes of light this week"),
    };
    text(Style::Body.px(15.0 * m).tint(SILVER), &line, k.p(195.0, 434.0), 0.5);
    // a star per day, oldest on the left, today on the right: bigger for more
    for (d, &n) in per_day.iter().enumerate() {
        let p = k.p(75.0 + 40.0 * d as f32, 474.0);
        if n > 0 {
            let s = (7.0 + 2.0 * (n as f32).sqrt()).min(16.0) * m;
            jw.glow(p, s * 2.2, fade(LIGHT[gem], 0.55));
            ui::light::dot(p, s * 0.45, mix(LIGHT[gem], WHITE, 0.5));
        } else {
            ui::light::dot(p, 2.0 * m, fade(SILVER, 0.5));
        }
    }
    text(Style::Small.px(11.0 * m).tint(LABEL), "today", k.p(315.0, 504.0), 0.5);
    let fresh = TICKED.get().filter(|j| j.0 == id && get_time() - j.1 < 2.5);
    if fresh.is_some() {
        jw.glow(k.p(195.0, 548.0), 90.0 * m, fade(LIGHT[gem], 0.25 + 0.1 * (t * 4.0).sin()));
    }
    let label = if fresh.is_some() { "+1 minute of light ✨" } else { "i did it ✨" };
    if Plate::new(k.r(78.0, 522.0, 234.0, 52.0), label, gem).draw(jw).tapped && fresh.is_none() {
        let off = focus_done::local_offset(now);
        save.log_charm(&it.charm(), now, off, false); // outside a focus: logged, walks journeys, pays no mana (#1300)
        store.write(save);
        crate::log::log("charm_tick", &format!("name={} paid=0", it.name.replace(' ', "_")));
        TICKED.set(Some((id, get_time())));
    }
    let (w, h) = (screen_width(), screen_height());
    control::tap(Rect::new(0.0, 0.0, w, panel.y), None).tapped || control::tap(Rect::new(0.0, panel.bottom(), w, h - panel.bottom()), None).tapped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_label_touches_another_locket_or_label_or_the_orb() {
        let _serial = crate::ui::local::serial();
        // mock px scale evenly with the screen, so this holds at 360 px wide as at 390
        for (inner, outer) in [(5, 11), (4, 11), (4, 9), (1, 11), (5, 12), (4, 12), (6, 10)] {
            let s = layout(inner, outer);
            let disc = |p: &Spot| Rect::new(p.at.x - p.r - 3.0, p.at.y - p.r - 3.0, 2.0 * p.r + 6.0, 2.0 * p.r + 6.0);
            for (i, a) in s.iter().enumerate() {
                let (b, _) = label_box(*a);
                assert!(b.x >= -195.0 && b.right() <= 195.0, "{inner}+{outer}: label {i} runs off the screen");
                let near = vec2(0.0f32.clamp(b.x, b.right()), 0.0f32.clamp(b.y, b.bottom()));
                assert!(near.length() > ORB.2 + 10.5, "{inner}+{outer}: label {i} reaches into the orb");
                for (j, o) in s.iter().enumerate().filter(|(j, _)| *j != i) {
                    assert!(!b.overlaps(&disc(o)), "{inner}+{outer}: label {i} touches locket {j}");
                    assert!(!b.overlaps(&label_box(*o).0), "{inner}+{outer}: label {i} touches label {j}");
                    assert!(!disc(a).overlaps(&disc(o)), "{inner}+{outer}: lockets {i} and {j} touch");
                }
            }
        }
    }

    #[test]
    fn fills_rise_without_a_goal() {
        let _serial = crate::ui::local::serial();
        assert_eq!((locket_fill(0), orb_fill(0)), (0.0, 0.0));
        assert!(locket_fill(1) > 0.25 && locket_fill(600) < 1.0 && locket_fill(60) > locket_fill(10));
        assert!(orb_fill(10_000) < 1.0 && orb_fill(300) > orb_fill(30));
    }

    #[test]
    fn quick_charms_sit_inside_and_tasks_outside() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        s.sync_shelf();
        let (inner, outer) = rings(&s);
        let names = |v: &[&Item]| v.iter().map(|i| i.name.clone()).collect::<Vec<_>>();
        assert!(inner.iter().all(|i| s.body_charms.garland.iter().any(|g| g.name == i.name)) && names(&inner).contains(&"stretch".to_string()));
        assert!(names(&outer).contains(&"tidy".to_string()) && !names(&outer).contains(&"stretch".to_string()));
    }

    #[test]
    fn the_sky_shows_the_journey_walked_furthest_with_a_star_left() {
        let _serial = crate::ui::local::serial();
        let mut b = BodyCharms::default();
        assert_eq!(journey(&b, 1), Journey::Body);
        b.take(Journey::Move, 5, None);
        assert_eq!(journey(&b, 9), Journey::Move, "walk and go outside are walked");
    }
}
