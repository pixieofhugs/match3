//! DESIGN PROTOTYPE (design-places): the Barn's animal picker and the milk moment. `SIGILS_PLACE=barn` opens it.
//! `SIGILS_MT=t` pins the milk moment `t` s in; `SIGILS_MILK=s` starts it by itself `s` s after launch (for gif frames).
//! Animals are design-assets batch 1 (`app/art/barn/`); produce is a code stand-in until batch 2 lands. Not for landing: gets specced into #438.
use super::*;
use crate::blockers::fan;
use crate::plants::{Plants, Stage};
use coven_meta::garden::{Bud, Crystal, Species};

thread_local! {
    static PICK: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
    static MILKED: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
    /// (the animal shown before, when the pick changed) for the cross-fade.
    /// When the screen opened, for the entry choreography.
    static OPENED: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
    static SWITCH: std::cell::Cell<(usize, f64)> = const { std::cell::Cell::new((1, -9.0)) };
    static ANIMALS: [Texture2D; 4] = [
        include_bytes!("../../art/barn/hen.png").as_slice(),
        include_bytes!("../../art/barn/cow.png").as_slice(),
        include_bytes!("../../art/barn/hive.png").as_slice(),
        include_bytes!("../../art/barn/sheep.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

#[derive(Clone, Copy, PartialEq)]
enum Beast {
    Hen,
    Cow,
    Bees,
    Sheep,
}
/// The demo barn: (who, name, made, focus minutes toward the next, minutes per item, basket, lantern lit).
const STALLS: [(Beast, &str, &str, u32, u32, u32, bool); 4] = [
    (Beast::Hen, "Pip", "egg", 9, 15, 0, true),
    (Beast::Cow, "Clover", "milk", 25, 25, 1, true),
    (Beast::Bees, "the Hums", "honey", 0, 40, 0, false),
    (Beast::Sheep, "Nimbus", "wool", 31, 50, 0, true),
];
const SUN: usize = 2;
/// One collect, one item: the moment sends exactly what lands in the pantry.
const ITEMS: u32 = 1;
const MILK: Color = hex(0xfffdf6);
const CAP: Color = hex(0x8cc8ff);
const LAMP: Color = hex(0xffd98a);

/// Where each art's own ground begins, as a fraction of its height (measured from the PNGs), so the ground can be
/// trimmed off and only the plant, crystal or animal grows, hops and pops; code draws a ground that stays put.
const PLANT_GROUND: [[f32; 3]; 12] = [[0.776, 0.820, 0.839], [0.713, 0.792, 0.814], [0.798, 0.833, 0.837], [0.745, 0.815, 0.845], [0.798, 0.844, 0.854], [0.771, 0.839, 0.861], [0.771, 0.819, 0.845], [0.783, 0.832, 0.849], [0.822, 0.836, 0.846], [0.825, 0.834, 0.848], [0.745, 0.819, 0.855], [0.777, 0.833, 0.843]];
const MUSH_GROUND: [[f32; 3]; 6] = [[0.812, 0.844, 0.842], [0.740, 0.828, 0.833], [0.781, 0.842, 0.842], [0.802, 0.833, 0.847], [0.814, 0.814, 0.793], [0.763, 0.825, 0.857]];
const CRYSTAL_GROUND: [[f32; 3]; 6] = [[0.771, 0.827, 0.848], [0.783, 0.842, 0.846], [0.804, 0.829, 0.844], [0.796, 0.837, 0.848], [0.794, 0.833, 0.846], [0.804, 0.838, 0.845]];
const ANIMAL_GROUND: [f32; 4] = [0.895, 0.866, 0.861, 0.821];

/// A plant, mushroom or crystal with its own ground trimmed off, the cut line sitting on `seat`. It grows up from
/// there, so the ground the code draws under it never scales or hops.
fn grown(art: [&Plants; 3], bud: Bud, stage: Stage, seat: Vec2, h: f32) {
    let Some((set, i)) = crate::screens::pot_sheet::art_of(art, bud) else { return };
    let frac = match bud {
        Bud::Crystal(_) => CRYSTAL_GROUND[i],
        Bud::Plant(s) if s as usize >= Species::Button as usize => MUSH_GROUND[i],
        _ => PLANT_GROUND[i],
    }[stage as usize];
    let size = set.size_of(i, stage, h);
    let keep = Rect::new(-1e6, -1e6, 2e6, seat.y + 1e6);
    set.draw_in(i, stage, seat + vec2(0.0, size.y * (1.0 - frac)), h, 0.0, keep);
}

/// A little ground for a locket's picture to stand on: soil, or rock for a crystal.
fn locket_ground(c: Vec2, r: f32, rock: bool) {
    let g = c + vec2(0.0, r * 0.45);
    draw_ellipse(g.x, g.y, r * 0.66, r * 0.17, 0.0, if rock { hex(0x6c6596) } else { hex(0x6b4636) });
    draw_ellipse(g.x - r * 0.1, g.y - r * 0.03, r * 0.4, r * 0.08, 0.0, if rock { hex(0x8a84b0) } else { hex(0x8a5c45) });
}

/// Whether `p` is inside the arch `pts` (a convex lancet), `pad` in from its edge.
fn inside(pts: &[Vec2], p: Vec2, pad: f32) -> bool {
    let c = pts.iter().fold(Vec2::ZERO, |a, &q| a + q) / pts.len() as f32;
    pts.iter().zip(pts.iter().cycle().skip(1)).all(|(&a, &b)| {
        let n = (b - a).perp().normalize_or_zero();
        let side = n.dot(c - a).signum();
        (p - a).dot(n) * side >= pad
    })
}

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
/// 0 → overshoot → 1 over `dur` from `t0`: things that pop in.
fn pop(t: f32, t0: f32, dur: f32) -> f32 {
    let u = ((t - t0) / dur).clamp(0.0, 1.0);
    if u <= 0.0 {
        return 0.0;
    }
    1.0 + 2.70158 * (u - 1.0).powi(3) + 1.70158 * (u - 1.0).powi(2)
}

/// Seconds into the milk moment, while it runs.
fn milk_t() -> Option<f32> {
    if let Some(t) = std::env::var("SIGILS_MT").ok().and_then(|v| v.parse::<f32>().ok()) {
        return Some(t);
    }
    if MILKED.get().is_none() {
        if let Some(s) = std::env::var("SIGILS_MILK").ok().and_then(|v| v.parse::<f64>().ok()) {
            if get_time() >= s {
                MILKED.set(Some(s));
            }
        }
    }
    let slow = std::env::var("SIGILS_MILKSLOW").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0);
    MILKED.get().map(|g| ((get_time() - g) / slow) as f32).filter(|&t| t < 6.0)
}

pub fn draw(place: &str, jw: &Jewels, art: [&Plants; 3], bee: &bumbleina::Rig) -> Option<Event> {
    match place {
        "feed" => return feed(jw, bee),
        "garden" => return garden(jw, art),
        "kitchen" => return kitchen(jw, bee),
        "recipes" => return recipes(jw),
        "caves" => return caves(jw, art),
        _ => {}
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let t = milk_t();
    let pick = PICK.get();
    crate::screens::plate();
    rafters(&k, now);
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("the barn", k.p(195.0, 56.0), 26.0 * m, 0.5);
    mana_rune(jw, k.p(326.0, 45.0), 12.0 * m, SUN, now);
    text_in(BODY, "7", k.p(352.0, 45.0).x, k.p(0.0, 52.0).y, 20.0 * m, SV);
    let e = entry();

    // the chosen animal's stall, big; the row of lockets under it is the picker
    let s = STALLS[pick];
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stall(jw, &k, big, &s, true, 1.0, t.filter(|_| pick == 1), now);
    picker(jw, &k, pick, t.is_some(), e, now);
    let pantry = k.p(330.0, 762.0);
    let label = if s.5 > 0 { Some(format!("collect {}", s.2)) } else if !s.6 { Some(format!("light {}'s lantern", s.1)) } else { None };
    let rib = k.r(28.0, 736.0, 236.0, 52.0);
    let rise = (1.0 - ease((e - 1.0) / 0.35)) * 40.0 * m;
    if let (None, Some(label), true) = (t, label, e > 1.0) {
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), &label, 17.0, m, now, true);
        if tapped(rib) && pick == 1 {
            MILKED.set(Some(get_time()));
        }
    }
    if e > 1.1 {
        pantry_jar(jw, &k, pantry, t, now, &|c, w, a| bottle(c, w, a, 0.0));
    }
    if let (Some(t), 1) = (t, pick) {
        moment(jw, &k, big, pantry, t, now);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}

/// The picker: one gem locket per animal (Main's `action` locket: lit by its lantern's gem, a turning ring of tiny
/// stars on the picked one), a gold arc of focus minutes round it and the rose gem dot when its basket is full; then
/// sleeping slots ("lv 27"), then the open barn door that arrivals walk in through. Scrolls past 5. Lockets bloom in
/// one by one as the screen opens (`e` is seconds since it opened).
#[allow(clippy::needless_range_loop)]
fn picker(jw: &Jewels, k: &Mock, pick: usize, busy: bool, e: f32, now: f32) {
    let m = k.m;
    let y = 648.0;
    let slots = STALLS.len() + 1;
    for i in 0..=slots {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = k.p(46.0 + i as f32 * 74.0, y);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if i < STALLS.len() {
            let (who, name, _, mins, need, basket, lit) = STALLS[i];
            let gem = if lit { SUN } else { 5 };
            let tap = gem_locket(jw, c, r, gem, chosen, m, now, &|c| {
                locket_ground(c, r, false);
                beast(who, c + vec2(0.0, r * 0.45), r * 1.2, 0.0, 0.0, 1.0)
            });
            let f = if lit { mins as f32 / need as f32 } else { 0.0 };
            draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 1.2 * m, 360.0, fade(DIM_VIOLET, 0.6));
            if f > 0.0 {
                draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 2.6 * m, 360.0 * f.min(1.0), GEMS[SUN]);
                let tip = c + Vec2::from_angle((-90.0 + 360.0 * f.min(1.0)).to_radians()) * (r + 5.0 * m);
                jewel::sparkle(tip, 5.0 * m, 0.0, fade(WHITE, 0.9));
            }
            if basket >= 1 {
                notify_dot(jw, c + vec2(r * 0.74, -r * 0.74), 7.5 * m, "", now);
            }
            text_a(BODY, name, c.x, c.y + r + 22.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
            if !busy && i != pick && tap {
                SWITCH.set((pick, get_time()));
                PICK.set(i);
            }
        } else if i == STALLS.len() {
            locket(jw, c, r, m, 0.6, None, false);
            draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.9));
            draw_circle(c.x - 4.0 * m, c.y - 3.0 * m, 9.0 * m, fade(SILVER_PALE, 0.55));
            draw_circle(c.x + 1.0 * m, c.y - 6.0 * m, 8.0 * m, NIGHT_FACE);
            text_a(BODY, "lv 27", c.x, c.y + r + 22.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
        } else {
            door(jw, k, c, r, now);
        }
    }
}

/// Seconds since the screen opened (the entry choreography); `SIGILS_ENTRY=s` pins it for shots.
fn entry() -> f32 {
    if let Some(e) = std::env::var("SIGILS_ENTRY").ok().and_then(|v| v.parse::<f32>().ok()) {
        return e;
    }
    let o = OPENED.get().unwrap_or_else(|| {
        let n = get_time();
        OPENED.set(Some(n));
        n
    });
    let slow = std::env::var("SIGILS_MILKSLOW").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0);
    ((get_time() - o) / slow) as f32
}

/// Main's round action locket (design-board `main_takes::action`): a gem-lit silver locket, its picture inside,
/// and a ring of tiny stars turning round it when `ring`. Returns whether it was tapped.
#[allow(clippy::too_many_arguments)]
fn gem_locket(jw: &Jewels, c: Vec2, r: f32, gem: usize, ring: bool, m: f32, now: f32, inside: &dyn Fn(Vec2)) -> bool {
    let breathe = 0.9 + 0.1 * (now * 1.8 + c.x * 0.01).sin();
    jw.glow(c, r * if ring { 2.4 } else { 1.8 } * breathe, fade(LIGHT_OF[gem], if ring { 0.55 } else { 0.3 }));
    if ring {
        for i in 0..10 {
            let q = c + Vec2::from_angle(i as f32 * TAU / 10.0 + now * 0.35) * (r + 13.0 * m);
            draw_circle(q.x, q.y, if i % 2 == 0 { 1.6 } else { 1.0 } * m, fade(WHITE, 0.55 + 0.35 * (now * 2.0 + i as f32).sin()));
        }
    }
    draw_circle(c.x, c.y, r + 3.0 * m, FRAME);
    draw_circle(c.x, c.y, r + 1.5 * m, SILVER_PALE);
    draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, GEMS[gem], 0.28));
    draw_circle(c.x - 0.2 * r, c.y - 0.25 * r, r * 0.66, fade(mix(NIGHT_FACE, GEMS[gem], 0.45), 0.9));
    draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT_OF[gem], 0.6));
    inside(c);
    draw_arc(c.x, c.y, 32, r - 4.0 * m, 200.0, 2.2 * m, 55.0, fade(WHITE, 0.55));
    tapped(round_hit(c, r + 10.0 * m))
}

/// Main's notification dot (design-board `main_takes::notify_dot`): a brilliant-cut rose gem that ripples every 2.4 s.
pub fn notify_dot(jw: &Jewels, c: Vec2, r: f32, mark: &str, now: f32) {
    let bob = c + vec2(0.0, (now * 2.2).sin() * r * 0.08);
    let u = (now / 2.4).fract();
    draw_circle_lines(bob.x, bob.y, r * (1.0 + 1.3 * u), r * 0.12 * (1.0 - u), fade(hex(0xffb3cf), 0.8 * (1.0 - u)));
    jw.glow(bob, r * 2.6, fade(ROSE, 0.55));
    let rot = 22.5 + (now * 0.5).sin() * 4.0;
    draw_poly(bob.x, bob.y, 8, r * 1.16, rot, hex(0x7a1d47));
    draw_poly(bob.x, bob.y, 8, r, rot, hex(0xc93a76));
    let v = |i: usize, rr: f32| bob + Vec2::from_angle((rot + 45.0 * i as f32).to_radians()) * rr;
    for i in 0..8 {
        let lit = (Vec2::from_angle((rot + 45.0 * i as f32 + 22.5).to_radians()).dot(vec2(-0.6, -0.8)) + 1.0) / 2.0;
        draw_triangle(v(i, r), v(i + 1, r), v(i, r * 0.56), mix(hex(0x9e2a5c), hex(0xff8fbb), lit));
        draw_triangle(v(i + 1, r), v(i + 1, r * 0.56), v(i, r * 0.56), mix(hex(0xb8316c), hex(0xffa9c9), lit));
    }
    draw_poly(bob.x, bob.y, 8, r * 0.56, rot, hex(0xf2669f));
    draw_poly_lines(bob.x, bob.y, 8, r * 0.56, rot, r * 0.06, fade(hex(0xffd0e3), 0.7));
    draw_poly_lines(bob.x, bob.y, 8, r, rot, r * 0.07, fade(hex(0xffd0e3), 0.55));
    draw_circle(bob.x - r * 0.42, bob.y - r * 0.46, r * 0.13, fade(WHITE, 0.95));
    jewel::sparkle(bob + vec2(-r * 0.42, -r * 0.46), r * 0.7 * (0.6 + 0.4 * (now * 3.0).sin().max(0.0)), 0.0, fade(WHITE, 0.9));
    if !mark.is_empty() {
        text_in(BODY, mark, bob.x, bob.y + r * 0.45, r * 1.35, WHITE);
    }
    let orbit = bob + Vec2::from_angle(now * 2.0) * vec2(r * 1.7, r * 1.15);
    jewel::sparkle(orbit, r * 0.55 * (0.7 + 0.3 * (now * 5.0).sin()), now * 90.0, WHITE);
}

/// The place's own mana in the header, as the board's rune of that colour (the same piece you match), glowing.
fn mana_rune(jw: &Jewels, c: Vec2, r: f32, gem: usize, now: f32) {
    jw.glow(c, r * 2.6, fade(GEMS[gem], 0.35 + 0.1 * (now * 2.0).sin()));
    jw.draw(gem as u8, c, r * 1.3, now, 4600 + gem as u32, Pose::default());
}

/// The barn door at the end of the row, ajar on a moonlit meadow path: where a new animal walks in from (#448).
fn door(jw: &Jewels, k: &Mock, c: Vec2, r: f32, now: f32) {
    let m = k.m;
    let rect = Rect::new(c.x - r * 0.8, c.y - r * 1.1, r * 1.6, r * 2.1);
    let pts = lancet_pts(rect);
    jw.glow(c, r * 1.6, fade(hex(0xbfd8ff), 0.35));
    fan(rect.center(), &pts, hex(0x2e4a7a));
    draw_ellipse(c.x, rect.bottom() - 6.0 * m, r * 0.7, 7.0 * m, 0.0, hex(0x6fae7c));
    draw_triangle(vec2(c.x - 5.0 * m, rect.bottom()), vec2(c.x + 5.0 * m, rect.bottom()), vec2(c.x, rect.bottom() - 18.0 * m), fade(hex(0xe9e0c8), 0.8));
    draw_circle(c.x + 8.0 * m, rect.y + 16.0 * m, 5.0 * m, hex(0xfff6c8));
    for i in 0..pts.len() - 1 {
        draw_line(pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y, 2.0 * m, SILVER_PALE);
    }
    // the open leaf, swinging a touch
    let sw = 0.55 + 0.05 * (now * 0.8).sin();
    let x0 = rect.x;
    let pl = [vec2(x0, rect.y + rect.h * 0.3), vec2(x0 - rect.w * sw, rect.y + rect.h * 0.36), vec2(x0 - rect.w * sw, rect.bottom() + 4.0 * m), vec2(x0, rect.bottom())];
    draw_triangle(pl[0], pl[1], pl[2], hex(0xb5525a));
    draw_triangle(pl[0], pl[2], pl[3], hex(0xb5525a));
    draw_line(pl[0].x, pl[0].y, pl[2].x, pl[2].y, 1.5 * m, FRAME);
    draw_line(pl[1].x, pl[1].y, pl[3].x, pl[3].y, 1.5 * m, FRAME);
    text_a(BODY, "meadow", c.x, c.y + r + 24.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
}

/// A string of tiny warm lights across the top, swaying a hair: the barn's touch on the house plate.
fn rafters(k: &Mock, now: f32) {
    let m = k.m;
    for i in 0..13 {
        let x = 12.0 + i as f32 * 31.0;
        let y = 92.0 + 7.0 * ((i as f32 / 12.0) * std::f32::consts::PI).sin() + (now * 0.9 + i as f32).sin() * 0.6;
        let tw = 0.6 + 0.4 * (now * 2.2 + i as f32 * 1.7).sin();
        let p = k.p(x, y);
        draw_circle(p.x, p.y, 7.0 * m, fade(LAMP, 0.12 * tw));
        draw_circle(p.x, p.y, 2.2 * m, fade(LAMP, 0.7 + 0.3 * tw));
    }
}

/// Where the hero stall's basket sits.
fn basket_at(r: Rect, m: f32) -> Vec2 {
    vec2(r.right() - 64.0 * m, r.bottom() - 22.0 * m)
}

/// The picked animal's stall in the hero arch. The arch never moves: only the animal, the lantern's flame and the
/// dust in its light do. `t` is the milk moment, if it's running.
#[allow(clippy::too_many_arguments)]
fn stall(jw: &Jewels, k: &Mock, r: Rect, s: &(Beast, &str, &str, u32, u32, u32, bool), _chosen: bool, a: f32, t: Option<f32>, now: f32) -> bool {
    let m = k.m;
    let (who, name, made, mins, need, basket, lit) = *s;
    let pts = lancet_pts(r);
    let shoulder = r.y + r.w * 0.62;
    let floor = r.bottom() - 84.0 * m;
    jw.glow(r.center(), r.w * 0.95, fade(if lit { LAMP } else { ROSE }, 0.22 * a));
    // the back wall: warm night wood, lighter where the lantern reaches
    let v = |p: Vec2| {
        let warm = if lit { (1.0 - p.distance(vec2(r.center().x, r.y + 90.0 * m)) / (r.h * 0.8)).clamp(0.0, 1.0) } else { 0.0 };
        Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, mix(mix(hex(0x3a2244), hex(0x1d1030), ((p.y - r.y) / r.h).clamp(0.0, 1.0)), hex(0x7a4a4e), 0.45 * warm))
    };
    let mut vertices = vec![v(vec2(r.center().x, r.y + 90.0 * m))];
    vertices.extend(pts.iter().map(|&p| v(p)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    for i in 1..7 {
        let x = r.x + r.w * i as f32 / 7.0;
        draw_line(x, shoulder - 30.0 * m * (1.0 - ((i as f32 - 3.5).abs() / 3.5)), x, floor, 1.2 * m, fade(hex(0x140a22), 0.55 * a));
        for j in 0..3 {
            let y = shoulder + (floor - shoulder) * (0.2 + 0.3 * j as f32) + jewel::hash(51, i * 3 + j) * 20.0 * m;
            draw_circle(x + r.w / 14.0, y, 1.2 * m, fade(hex(0x140a22), 0.5 * a)); // knots
        }
    }
    // a round window with the night outside: the moon and a few stars
    let wc = vec2(r.x + r.w * 0.24, shoulder - 6.0 * m);
    let wr = 25.0 * m;
    draw_circle(wc.x, wc.y, wr + 4.0 * m, fade(hex(0x2a1633), a));
    draw_circle(wc.x, wc.y, wr, fade(hex(0x2b3f86), a));
    draw_circle(wc.x - 6.0 * m, wc.y - 5.0 * m, 9.0 * m, fade(hex(0xfff6c8), a));
    draw_circle(wc.x - 2.0 * m, wc.y - 8.0 * m, 8.0 * m, fade(hex(0x2b3f86), a));
    for i in 0..4 {
        let q = wc + vec2(jewel::hash(61, i) - 0.3, jewel::hash(62, i) - 0.5) * wr * 1.2;
        let tw = 0.5 + 0.5 * (now * 2.0 + i as f32 * 1.7).sin();
        draw_circle(q.x, q.y, (0.8 + 0.6 * tw) * m, fade(WHITE, (0.5 + 0.5 * tw) * a));
    }
    draw_line(wc.x - wr, wc.y, wc.x + wr, wc.y, 2.5 * m, fade(hex(0x4a2c3c), a));
    draw_line(wc.x, wc.y - wr, wc.x, wc.y + wr, 2.5 * m, fade(hex(0x4a2c3c), a));
    draw_circle_lines(wc.x, wc.y, wr + 2.0 * m, 4.0 * m, fade(hex(0x5a3446), a));
    draw_circle_lines(wc.x, wc.y, wr + 4.5 * m, 1.4 * m, fade(FRAME, a));
    // a hay bale against the back wall, right
    let hb = Rect::new(r.right() - 96.0 * m, floor - 40.0 * m, 76.0 * m, 46.0 * m);
    rrect_fill(hb, 8.0 * m, |u| fade(mix(hex(0xf2cf7a), hex(0xc99a48), u), a));
    for j in 0..5 {
        let y = hb.y + hb.h * (0.2 + 0.16 * j as f32);
        draw_line(hb.x + 6.0 * m, y, hb.right() - 6.0 * m, y + 2.0 * m, 1.0 * m, fade(hex(0xa8743e), 0.7 * a));
    }
    draw_line(hb.x + hb.w * 0.3, hb.y, hb.x + hb.w * 0.3, hb.bottom(), 2.0 * m, fade(hex(0x8c5a3a), a));
    draw_line(hb.x + hb.w * 0.7, hb.y, hb.x + hb.w * 0.7, hb.bottom(), 2.0 * m, fade(hex(0x8c5a3a), a));
    // the straw floor
    let fl = [vec2(r.x + 3.0 * m, floor), vec2(r.right() - 3.0 * m, floor), vec2(r.right() - 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, r.bottom())];
    quad(fl[2], fl[3], fl[0], fl[1], fade(hex(0xb8894a), a), fade(hex(0xe5bd6c), a));
    for j in 0..26 {
        let x = r.x + r.w * jewel::hash(71, j);
        let y = floor + (r.bottom() - floor) * jewel::hash(72, j);
        let ang = (jewel::hash(73, j) - 0.5) * 1.4;
        let d = Vec2::from_angle(ang) * 8.0 * m;
        draw_line(x - d.x, y - d.y, x + d.x, y + d.y, 1.2 * m, fade(hex(0xfbe3a0), 0.75 * a));
    }
    // the lantern on its chain, its ring of focus minutes round it
    let lc = vec2(r.center().x, r.y + 92.0 * m);
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.35) / 0.6).abs()).max(0.0));
    let flick = if lit { 0.85 + 0.1 * (now * 9.0).sin() * (now * 5.3).cos() + 0.05 * (now * 13.0).sin() } else { 0.0 };
    for i in 0..6 {
        let y = r.y + 22.0 * m + i as f32 * 7.0 * m;
        draw_ellipse_lines(lc.x, y, 2.2 * m, 3.4 * m, 0.0, 1.2 * m, fade(SILVER_DEEP, a));
    }
    if lit {
        jw.glow(lc, (70.0 + 30.0 * flare) * m * flick, fade(LAMP, 0.45 * a));
        jw.glow(lc, (26.0 + 20.0 * flare) * m, fade(LAMP, 0.8 * a));
        // the pool of light on the straw
        draw_ellipse(lc.x, floor + 18.0 * m, 110.0 * m * flick, 16.0 * m, 0.0, fade(LAMP, 0.12 * a));
    }
    let ring_r = 34.0 * m;
    let fill = if t.is_some_and(|t| t > 2.9) { 0.0 } else { mins as f32 / need as f32 };
    for i in 0..24 {
        let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 24.0;
        let p = lc + Vec2::from_angle(ang) * ring_r;
        let on = (i as f32 + 0.5) / 24.0 <= fill;
        if on {
            draw_circle(p.x, p.y, 4.0 * m, fade(GEMS[SUN], 0.25 * a));
        }
        draw_circle(p.x, p.y, if on { 2.2 } else { 1.3 } * m, fade(if on { GEMS[SUN] } else { DIM_VIOLET }, a));
    }
    // the reset sweep: a bright spark running round the emptied ring
    if let Some(t) = t.filter(|t| (2.9..3.6).contains(t)) {
        let u = (t - 2.9) / 0.7;
        let p = lc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + u * TAU) * ring_r;
        jewel::sparkle(p, 8.0 * m * (1.0 - u * 0.5), 0.0, fade(WHITE, a));
    }
    if fill >= 1.0 {
        jewel::sparkle(lc + vec2(ring_r * 0.72, -ring_r * 0.72), 8.0 * m * (0.6 + 0.4 * (now * 3.0).sin()), 0.0, fade(WHITE, a));
    }
    // brass lantern: cap, cage, glass with its flame, base
    let (bw, bh) = (24.0 * m, 30.0 * m);
    let glass = Rect::new(lc.x - bw / 2.0, lc.y - bh / 2.0, bw, bh);
    let brass = hex(0xc99a48);
    draw_triangle(vec2(lc.x - bw * 0.7, glass.y), vec2(lc.x + bw * 0.7, glass.y), vec2(lc.x, glass.y - 12.0 * m), fade(FRAME, a));
    draw_triangle(vec2(lc.x - bw * 0.6, glass.y - 1.0 * m), vec2(lc.x + bw * 0.6, glass.y - 1.0 * m), vec2(lc.x, glass.y - 10.0 * m), fade(brass, a));
    rrect_fill(glass, 5.0 * m, |_| fade(if lit { mix(hex(0xffe9b0), WHITE, 0.4 * flare) } else { hex(0x3b2d5c) }, a));
    if lit {
        let fc = vec2(lc.x, lc.y + 3.0 * m);
        draw_ellipse(fc.x, fc.y, 4.0 * m * flick, 7.0 * m * flick, 0.0, fade(hex(0xff9a3c), a));
        draw_ellipse(fc.x, fc.y + 1.0 * m, 2.2 * m, 4.0 * m * flick, 0.0, fade(hex(0xfff6c8), a));
    }
    for x in [glass.x, lc.x, glass.right()] {
        draw_line(x, glass.y, x, glass.bottom(), 1.6 * m, fade(brass, a));
    }
    draw_rectangle_lines(glass.x, glass.y, glass.w, glass.h, 1.6 * m, fade(FRAME, a));
    rrect_fill(Rect::new(glass.x - 4.0 * m, glass.bottom() - 1.0 * m, glass.w + 8.0 * m, 6.0 * m), 3.0 * m, |_| fade(brass, a));
    // dust drifting up through the light
    if lit {
        for i in 0..12 {
            let u = (now * 0.05 * (1.0 + jewel::hash(81, i)) + jewel::hash(82, i)) % 1.0;
            let p = vec2(lc.x + (jewel::hash(83, i) - 0.5) * 150.0 * m + (now * 0.7 + i as f32).sin() * 6.0 * m, floor - u * (floor - lc.y - 30.0 * m));
            draw_circle(p.x, p.y, 1.1 * m, fade(hex(0xfff2c8), (u * std::f32::consts::PI).sin() * 0.55 * a));
        }
    }
    // the animal: a soft hop in the moment, otherwise the gentlest breath. Picking another cross-fades them.
    let (squash, hop) = t.map_or((0.0, 0.0), |t| {
        let sq = (1.0 - ((t - 0.5) / 0.2).abs()).max(0.0) * 0.06 - (1.0 - ((t - 0.78) / 0.12).abs()).max(0.0) * 0.04;
        let hop = ((t - 0.75) / 0.45).clamp(0.0, 1.0);
        let hop2 = ((t - 1.25) / 0.35).clamp(0.0, 1.0);
        (sq, (hop * std::f32::consts::PI).sin() * 12.0 + (hop2 * std::f32::consts::PI).sin() * 5.0)
    });
    let breath = (now * 1.4).sin() * 0.008;
    let arrive = pop(entry(), 0.45, 0.45);
    let (prev, at) = SWITCH.get();
    let su = ((get_time() - at) / 0.32).clamp(0.0, 1.0) as f32;
    let foot = vec2(r.center().x - 22.0 * m, floor + 24.0 * m);
    draw_ellipse(foot.x, foot.y - 4.0 * m + hop * 0.0, 82.0 * m * (1.0 - hop / 60.0), 12.0 * m, 0.0, fade(BLACK, 0.22 * a));
    if su < 1.0 {
        beast(STALLS[prev].0, foot, 190.0 * m * (1.0 + 0.04 * su), 0.0, 0.0, a * (1.0 - su));
    }
    beast(who, foot - vec2(0.0, hop * m), 190.0 * m * (0.92 + 0.08 * ease(su)) * arrive, squash, breath, a * ease(su) * arrive.min(1.0));
    if su < 1.0 {
        for i in 0..8 {
            let q = foot + vec2(0.0, -80.0 * m) + Vec2::from_angle(i as f32 * TAU / 8.0) * (40.0 + 50.0 * su) * m;
            jewel::sparkle(q, 7.0 * m * (1.0 - su), 0.0, fade(WHITE, a * (1.0 - su)));
        }
    }
    // the woven basket, front right, its produce peeking out (the bottles leave it during the moment)
    let bc = basket_at(r, m);
    let shown = t.map_or(basket, |t| (0..basket).filter(|&j| t < 0.7 + 0.25 * j as f32).count() as u32);
    for j in 0..shown {
        let p = bc + vec2((j as f32 - (shown as f32 - 1.0) / 2.0) * 17.0 * m, -22.0 * m);
        produce(who, p, 22.0 * m, a);
    }
    let (w0, w1, bh) = (60.0 * m, 46.0 * m, 34.0 * m);
    let top = bc.y - 16.0 * m;
    let body = [vec2(bc.x - w0 / 2.0, top), vec2(bc.x + w0 / 2.0, top), vec2(bc.x + w1 / 2.0, top + bh), vec2(bc.x - w1 / 2.0, top + bh)];
    draw_ellipse(bc.x, top + bh, w1 * 0.6, 6.0 * m, 0.0, fade(BLACK, 0.25 * a));
    let grow = |p: Vec2| p + (p - (bc + vec2(0.0, bh * 0.2))).normalize_or_zero() * 2.0 * m;
    draw_triangle(grow(body[0]), grow(body[1]), grow(body[2]), fade(FRAME, a));
    draw_triangle(grow(body[0]), grow(body[2]), grow(body[3]), fade(FRAME, a));
    quad(body[3], body[2], body[1], body[0], fade(hex(0xb07a42), a), fade(hex(0xe2b070), a));
    for j in 1..4 {
        let u = j as f32 / 4.0;
        let (l, rr) = (body[0].lerp(body[3], u), body[1].lerp(body[2], u));
        draw_line(l.x, l.y, rr.x, rr.y, 1.2 * m, fade(hex(0x8c5a30), 0.8 * a));
    }
    for j in 1..6 {
        let u = j as f32 / 6.0;
        let (p, q) = (body[0].lerp(body[1], u), body[3].lerp(body[2], u));
        draw_line(p.x, p.y, q.x, q.y, 1.0 * m, fade(hex(0x8c5a30), 0.5 * a));
    }
    draw_ellipse(bc.x, top, w0 / 2.0 + 1.5 * m, 5.5 * m, 0.0, fade(FRAME, a));
    draw_ellipse(bc.x, top, w0 / 2.0, 4.0 * m, 0.0, fade(hex(0xd9a66a), a));
    if basket >= 1 && t.is_none() {
        notify_dot(jw, bc + vec2(26.0 * m, -46.0 * m), 9.0 * m, "", now);
    }
    frame(jw, &pts, SUN, m, now);
    if t.is_none() {
        let line = if !lit { "lantern's out".to_string() } else if basket >= 1 { format!("{made} waiting") } else { format!("{made} in {} min", need - mins) };
        plaque(r, name, &line, a, m, now);
    }
    t.is_none() && tapped(r)
}

/// The house star frame along a lancet's `pts`. It never moves. On open it threads itself round from the apex both
/// ways, a bright spark at each end; a little gem of the place's mana sits at the apex.
fn frame(jw: &Jewels, pts: &[Vec2], gem: usize, m: f32, now: f32) {
    let e = entry();
    let th = ease(e / 0.75);
    outline(pts, 9.0 * m, fade(FRAME, 0.9 * th));
    if th >= 1.0 {
        star_path(pts, m, 1.0, 4242, now, 0.0);
    } else {
        // the apex is index 16; thread out both ways to the bottom corners
        let n = (17.0 * th) as usize;
        let side = |dir: i32| {
            let mut last = pts[16];
            for j in 0..=n {
                let i = (16 + dir * j as i32).rem_euclid(pts.len() as i32) as usize;
                let q = pts[i];
                draw_line(last.x, last.y, q.x, q.y, 2.4 * m, LAVENDER);
                draw_line(last.x, last.y, q.x, q.y, 1.0 * m, fade(WHITE, 0.75));
                last = q;
            }
            jw.glow(last, 18.0 * m, fade(LAVENDER, 0.8));
            jewel::sparkle(last, 12.0 * m, now * 200.0, WHITE);
        };
        side(-1);
        side(1);
    }
    let apex = pts[16];
    jw.glow(apex, 16.0 * m, fade(LIGHT_OF[gem], 0.7 * th));
    draw_poly(apex.x, apex.y + 2.0 * m, 3, 7.5 * m * th, -90.0, FRAME);
    draw_poly(apex.x, apex.y + 2.0 * m, 3, 6.0 * m * th, -90.0, GEMS[gem]);
}

/// The name plaque: a little painted board hung on the arch's foot, the name in her script, one line under it.
fn plaque(r: Rect, name: &str, line: &str, a: f32, m: f32, now: f32) {
    let pc = vec2(r.center().x, r.bottom() + 6.0 * m);
    let pw = text_w(SCRIPT, name, 17.0 * m) + 34.0 * m;
    let pr = Rect::new(pc.x - pw / 2.0, pc.y - 2.0 * m, pw, 30.0 * m);
    for dx in [-0.32, 0.32] {
        draw_line(pc.x + pw * dx, r.bottom() - 4.0 * m, pc.x + pw * dx, pr.y + 3.0 * m, 1.4 * m, SILVER_DEEP);
    }
    rrect_fill(Rect::new(pr.x - 2.0 * m, pr.y - 2.0 * m, pr.w + 4.0 * m, pr.h + 4.0 * m), 9.0 * m, |_| FRAME);
    rrect_fill(pr, 8.0 * m, |u| mix(hex(0xf6e6cc), hex(0xe2c9a4), u));
    draw_line(pr.x + 6.0 * m, pr.y + pr.h * 0.5, pr.x + 10.0 * m, pr.y + pr.h * 0.5, 1.0 * m, fade(hex(0xc9a06a), 0.6));
    text_a(SCRIPT, name, pc.x, pr.y + 21.0 * m, 17.0 * m, hex(0x7a2a62), 0.5);
    jewel::sparkle(vec2(pr.right() - 4.0 * m, pr.y + 3.0 * m), 6.0 * m * (0.6 + 0.4 * (now * 2.3).sin()), 0.0, WHITE);
    text_a(BODY, line, r.center().x, pr.bottom() + 20.0 * m, 12.5 * m, fade(LBL, a * 0.9), 0.5);
}

/// An animal's art, its grass mound trimmed off, its feet at `foot`, `w` wide. `squash` > 0 squashes, `breath`
/// stretches it a hair; both keep the feet planted.
fn beast(who: Beast, foot: Vec2, w: f32, squash: f32, breath: f32, a: f32) {
    let i = match who {
        Beast::Hen => 0,
        Beast::Cow => 1,
        Beast::Bees => 2,
        Beast::Sheep => 3,
    };
    ANIMALS.with(|t| {
        let t = &t[i];
        let (sx, sy) = (1.0 + squash - breath * 0.5, 1.0 - squash + breath);
        let keep = t.height() * ANIMAL_GROUND[i];
        let (dw, dh) = (w * sx, w * keep / t.width() * sy);
        let src = Rect::new(0.0, 0.0, t.width(), keep);
        draw_texture_ex(t, foot.x - dw / 2.0, foot.y - dh, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(dw, dh)), source: Some(src), ..Default::default() });
    });
}

/// A stand-in piece of produce centred on `c`, `w` wide.
fn produce(who: Beast, c: Vec2, w: f32, a: f32) {
    let ol = fade(FRAME, a);
    match who {
        Beast::Cow => bottle(c, w, a, 0.0),
        Beast::Hen => {
            draw_ellipse(c.x, c.y, w * 0.42 + 1.5, w * 0.55 + 1.5, 0.0, ol);
            draw_ellipse(c.x, c.y, w * 0.42, w * 0.55, 0.0, fade(hex(0xfff4e0), a));
        }
        Beast::Sheep => {
            draw_circle(c.x, c.y, w * 0.5 + 1.5, ol);
            draw_circle(c.x, c.y, w * 0.5, fade(hex(0xe9e2ff), a));
            draw_arc(c.x, c.y, 16, w * 0.3, 200.0, 1.2, 140.0, fade(hex(0xb7a6e8), a));
        }
        Beast::Bees => {
            draw_rectangle(c.x - w * 0.4, c.y - w * 0.4, w * 0.8, w * 0.8, fade(GEMS[SUN], a));
            draw_rectangle_lines(c.x - w * 0.4, c.y - w * 0.4, w * 0.8, w * 0.8, 1.5, ol);
        }
    }
}

/// A milk bottle centred on `c`, `w` wide, tipped `tilt` radians-ish (sheared).
fn bottle(c: Vec2, w: f32, a: f32, tilt: f32) {
    let h = w * 1.5;
    let ol = fade(FRAME, a);
    let sh = |p: Vec2| vec2(p.x + (c.y - p.y) * tilt, p.y);
    let body = [vec2(c.x - w / 2.0, c.y - h * 0.2), vec2(c.x + w / 2.0, c.y - h * 0.2), vec2(c.x + w / 2.0, c.y + h / 2.0), vec2(c.x - w / 2.0, c.y + h / 2.0)].map(sh);
    let neck = [vec2(c.x - w * 0.28, c.y - h / 2.0), vec2(c.x + w * 0.28, c.y - h / 2.0), vec2(c.x + w / 2.0, c.y - h * 0.2), vec2(c.x - w / 2.0, c.y - h * 0.2)].map(sh);
    for q in [body, neck] {
        let grow = |p: Vec2| c + (p - c) * 1.0 + (p - c).normalize_or_zero() * 1.6;
        draw_triangle(grow(q[0]), grow(q[1]), grow(q[2]), ol);
        draw_triangle(grow(q[0]), grow(q[2]), grow(q[3]), ol);
    }
    for q in [body, neck] {
        draw_triangle(q[0], q[1], q[2], fade(MILK, a));
        draw_triangle(q[0], q[2], q[3], fade(MILK, a));
    }
    let cap = sh(vec2(c.x, c.y - h / 2.0));
    draw_rectangle(cap.x - w * 0.32, cap.y - w * 0.22, w * 0.64, w * 0.24, fade(CAP, a));
    let shine = sh(vec2(c.x - w * 0.28, c.y));
    draw_line(shine.x, shine.y - h * 0.15, shine.x, shine.y + h * 0.3, w * 0.09, fade(WHITE, 0.9 * a));
    // a little heart on the label
    let hc = sh(vec2(c.x + w * 0.05, c.y + h * 0.18));
    let r = w * 0.12;
    draw_circle(hc.x - r * 0.55, hc.y - r * 0.2, r * 0.62, fade(hex(0xff8fbb), a));
    draw_circle(hc.x + r * 0.55, hc.y - r * 0.2, r * 0.62, fade(hex(0xff8fbb), a));
    draw_triangle(hc + vec2(-r * 1.12, 0.0), hc + vec2(r * 1.12, 0.0), hc + vec2(0.0, r * 1.15), fade(hex(0xff8fbb), a));
}

/// The pantry: a round locket at the bottom holding a milk bottle, that gulps each bottle that lands and counts it.
fn pantry_jar(jw: &Jewels, k: &Mock, c: Vec2, t: Option<f32>, now: f32, pic: &dyn Fn(Vec2, f32, f32)) {
    let m = k.m;
    let landed = t.map_or(0, |t| (0..ITEMS).filter(|&j| t >= land(j)).count());
    let gulp = t.map_or(0.0, |t| (0..ITEMS).map(|j| (1.0 - ((t - land(j)) / 0.18).abs()).max(0.0) * if t >= land(j) - 0.18 { 1.0 } else { 0.0 }).fold(0.0, f32::max));
    let r = (26.0 + 5.0 * gulp) * m;
    gem_locket(jw, c, r, 1, t.is_some(), m, now, &|_| {});
    pic(c + vec2(0.0, 2.0 * m), 15.0 * m * (1.0 + 0.15 * gulp), 1.0);
    let n = 4 + if t.is_none() && MILKED.get().is_some() { ITEMS as usize } else { landed };
    text_a(BODY, &format!("pantry · {n}"), c.x, c.y + r + 22.0 * m, 13.0 * m, LBL, 0.5);
    if let Some(t) = t {
        for j in 0..ITEMS {
            let u = (t - land(j)) / 0.7;
            if (0.0..1.0).contains(&u) {
                text_a(BODY, "+1", c.x + 34.0 * m, c.y - (10.0 + 30.0 * u) * m, 16.0 * m, fade(hex(0xfff2b0), 1.0 - u), 0.5);
                for i in 0..10 {
                    let q = c + Vec2::from_angle(i as f32 * TAU / 10.0 + j as f32) * (r + 30.0 * m * ease(u));
                    jewel::sparkle(q, 6.0 * m * (1.0 - u), now * 120.0, fade(WHITE, 1.0 - u));
                }
            }
        }
    }
}

/// When bottle `j` lands in the pantry.
fn land(j: u32) -> f32 {
    2.25 + 0.17 * j as f32
}

/// The milk moment over the hero stall `r`: each bottle pops out of the basket with a splash, bobs, then sails
/// up across the sky into the pantry, leaving a little milky way of stars that lingers and fades.
fn moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, t: f32, now: f32) {
    let m = k.m;
    let sc = r.w / (160.0 * m);
    let bc = basket_at(r, m) - vec2(0.0, 30.0 * m);
    // a happy note over her head at the squash, and hearts at the hop
    if (0.45..1.4).contains(&t) {
        let u = (t - 0.45) / 0.95;
        let p = vec2(r.center().x - 50.0 * m, r.y + r.h * 0.42 - 30.0 * m * u);
        text_a(DECO, "♪", p.x, p.y, 26.0 * m, fade(hex(0xfff2b0), (1.0 - u) * ease(u * 6.0)), 0.5);
    }
    if (0.85..1.9).contains(&t) {
        let u = (t - 0.85) / 1.05;
        for i in 0..5 {
            let ang = -2.3 + i as f32 * 0.4;
            let q = vec2(r.center().x - 8.0 * m, r.y + r.h * 0.5) + Vec2::from_angle(ang) * (30.0 + 70.0 * ease(u)) * m;
            heart(q, (7.0 - 2.0 * u) * m, fade(hex(0xff8fbb), 1.0 - u));
        }
    }
    for j in 0..ITEMS {
        let t0 = 0.7 + 0.25 * j as f32;
        if t < t0 {
            continue;
        }
        let rest = bc + vec2(0.0, -70.0 * m);
        let s = pop(t, t0, 0.35);
        // the splash crown as it pops: milk droplets arcing out and falling
        let su = (t - t0) / 0.6;
        if su < 1.0 {
            for i in 0..9 {
                let ang = -std::f32::consts::PI * (0.1 + 0.8 * i as f32 / 8.0);
                let v = Vec2::from_angle(ang) * (60.0 + 30.0 * jewel::hash(77, i + j * 9)) * m;
                let q = bc + v * su + vec2(0.0, 140.0 * m * su * su);
                draw_circle(q.x, q.y, (3.6 - 2.4 * su) * m, fade(MILK, 1.0 - su));
            }
            draw_circle_lines(bc.x, bc.y, 40.0 * m * ease(su), 2.0 * m * (1.0 - su), fade(MILK, 0.8 * (1.0 - su)));
        }
        // its flight: 1.5 s on, staggered, an arc over the top into the pantry
        let f0 = 1.5 + 0.17 * j as f32;
        let fu = ((t - f0) / (land(j) - f0)).clamp(0.0, 1.0);
        let path = |u: f32| {
            let e = ease(u);
            let ctrl = vec2(k.p(120.0 + 60.0 * j as f32, 0.0).x, k.p(0.0, -60.0).y);
            rest * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
        };
        // the milky way it leaves: stars sown along the path, each fading 1.3 s after the bottle passed it
        for i in 0..64 {
            let u = i as f32 / 64.0;
            let passed = f0 + u * (land(j) - f0);
            let age = t - passed;
            if age < 0.0 || age > 2.4 {
                continue;
            }
            let off = vec2(jewel::hash(90 + j, i) - 0.5, jewel::hash(95 + j, i) - 0.5) * 30.0 * m;
            let q = path(u) + off;
            let al = (1.0 - age / 2.4) * (0.6 + 0.4 * (now * 6.0 + i as f32).sin());
            draw_circle(q.x, q.y, 11.0 * m, fade(MILK, 0.16 * al));
            if i % 3 == 0 {
                jewel::sparkle(q, 8.0 * m * al, 0.0, fade(WHITE, al));
            } else {
                draw_circle(q.x, q.y, 2.0 * m, fade(WHITE, al));
            }
        }
        if t >= land(j) {
            continue;
        }
        let bob = if fu <= 0.0 { (t * 5.0 + j as f32).sin() * 3.0 * m } else { 0.0 };
        let p = path(fu) + vec2(0.0, bob);
        let w = 26.0 * m * sc.min(1.4) * s * (1.0 - 0.45 * ease(fu));
        let tilt = if fu > 0.0 { (fu * std::f32::consts::PI * 2.0).sin() * 0.25 } else { (t * 4.0 + j as f32).sin() * 0.08 };
        jw.glow(p, w * 2.0, fade(MILK, 0.45));
        bottle(p, w, 1.0, tilt);
        if fu <= 0.0 && s > 0.9 {
            jewel::sparkle(p + vec2(w * 0.6, -w * 0.8), 7.0 * m * (0.6 + 0.4 * (now * 4.0 + j as f32).sin()), 0.0, WHITE);
        }
    }
}

fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.55, c.y - r * 0.2, r * 0.62, col);
    draw_circle(c.x + r * 0.55, c.y - r * 0.2, r * 0.62, col);
    draw_triangle(c + vec2(-r * 1.12, 0.0), c + vec2(r * 1.12, 0.0), c + vec2(0.0, r * 1.15), col);
}

/// The demo garden: (plant, stage, name, focus minutes grown, minutes to bloom). Plots grow on focus minutes.
const PLOTS: [(Option<Species>, Stage, &str, u32, u32); 3] = [
    (Some(Species::Pumpkin), Stage::Bloom, "Pumpkin", 30, 30),
    (Some(Species::Kale), Stage::Sprout, "Kale", 9, 25),
    (None, Stage::Sprout, "empty plot", 0, 1),
];
const GREEN: usize = 3;
const LEAF: Color = hex(0x7fd88f);
const PUMPKIN: Color = hex(0xffa45c);

/// The Garden at the Barn's polish: the picked plot is a cloud isle in a night garden (far isles, the castle, fireflies),
/// the rain cloud over it, the house frame round it. Same picker, ribbon and store shape as the Barn.
/// `SIGILS_MILK`/`SIGILS_MT` drive the harvest moment here too.
#[allow(clippy::needless_range_loop)]
fn garden(jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let t = milk_t();
    let harvested = MILKED.get().is_some() && t.is_none();
    let pick = GPICK.get();
    crate::screens::plate();
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("the garden", k.p(195.0, 56.0), 26.0 * m, 0.5);
    mana_rune(jw, k.p(326.0, 45.0), 12.0 * m, GREEN, now);
    text_in(BODY, "5", k.p(352.0, 45.0).x, k.p(0.0, 52.0).y, 20.0 * m, SV);
    let e = entry();
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    let stage_of = |i: usize| if i == 0 && (harvested || t.is_some_and(|t| t > 3.0)) { Stage::Bud } else { PLOTS[i].1 };
    night_garden(jw, &k, big, art, pick, stage_of(pick), t.filter(|_| pick == 0), now);
    let (sp, _, name, mins, need) = PLOTS[pick];
    if t.is_none() {
        let line = match (sp, pick) {
            (None, _) => "plant a seed".to_string(),
            (_, 0) if harvested => "blooms again in 30 min".to_string(),
            _ if mins >= need => "ready to harvest".to_string(),
            _ => format!("blooms in {} min", need - mins),
        };
        plaque(big, name, &line, 1.0, m, now);
    }

    // the picker: one gem locket per plot, then a sleeping plot, then the seed tin
    for i in 0..5 {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = k.p(46.0 + i as f32 * 74.0, 648.0);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if i < 3 {
            let (sp, _, name, mins, need) = PLOTS[i];
            let st = stage_of(i);
            let tap = gem_locket(jw, c, r, GREEN, chosen, m, now, &|c| match sp {
                Some(s) => {
                    locket_ground(c, r, false);
                    grown(art, Bud::Plant(s), st, c + vec2(0.0, r * 0.42), r * match st { Stage::Bloom => 1.2, Stage::Bud => 1.6, Stage::Sprout => 2.6 })
                }
                None => soil_mound(c + vec2(0.0, r * 0.35), r * 0.9, m, now),
            });
            let f = if i == 0 && (harvested || t.is_some_and(|t| t > 2.9)) { 0.0 } else { mins as f32 / need as f32 };
            let f = if sp.is_none() { 0.0 } else { f };
            draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 1.2 * m, 360.0, fade(DIM_VIOLET, 0.6));
            if f > 0.0 {
                draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 2.6 * m, 360.0 * f.min(1.0), GEMS[GREEN]);
                let tip = c + Vec2::from_angle((-90.0 + 360.0 * f.min(1.0)).to_radians()) * (r + 5.0 * m);
                jewel::sparkle(tip, 5.0 * m, 0.0, fade(WHITE, 0.9));
            }
            if f >= 1.0 {
                notify_dot(jw, c + vec2(r * 0.74, -r * 0.74), 7.5 * m, "", now);
            }
            text_a(BODY, &name.to_lowercase(), c.x, c.y + r + 22.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
            if t.is_none() && i != pick && tap {
                SWITCH.set((pick, get_time()));
                GPICK.set(i);
            }
        } else if i == 3 {
            locket(jw, c, r, m, 0.6, None, false);
            draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.9));
            draw_circle(c.x - 4.0 * m, c.y - 3.0 * m, 9.0 * m, fade(SILVER_PALE, 0.55));
            draw_circle(c.x + 1.0 * m, c.y - 6.0 * m, 8.0 * m, NIGHT_FACE);
            text_a(BODY, "lv 12", c.x, c.y + r + 22.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
        } else {
            seed_tin(jw, c, r, m, now);
            text_a(BODY, "seeds · 5", c.x, c.y + r + 22.0 * m, 12.5 * m, LBL, 0.5);
        }
    }

    // the ribbon, the herbarium and the pantry
    let pantry = k.p(338.0, 762.0);
    let label = match (sp, pick) {
        (None, _) => Some("plant a seed"),
        (_, 0) if !harvested => Some("harvest"),
        _ if mins < need => Some("water it"),
        _ => None,
    };
    let rib = k.r(20.0, 736.0, 206.0, 52.0);
    let rise = (1.0 - ease((e - 1.0) / 0.35)) * 40.0 * m;
    if let (None, Some(label), true) = (t, label, e > 1.0) {
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), label, 17.0, m, now, true);
        if tapped(rib) && pick == 0 {
            MILKED.set(Some(get_time()));
        }
    }
    if e > 1.1 {
        let hc = k.p(264.0, 766.0);
        gem_locket(jw, hc, 21.0 * m, GREEN, false, m, now, &|c| crate::icons::sigil_icon(jw, crate::icons::Icon::Herbarium, c, 26.0 * m));
        text_a(BODY, "herbarium", hc.x, hc.y + 21.0 * m + 22.0 * m, 12.5 * m, LBL, 0.5);
        pantry_jar(jw, &k, pantry, t, now, &|c, w, a| harvest(c, w * 1.1, a, 0.0));
    }
    if let (Some(t), 0) = (t, pick) {
        harvest_moment(jw, &k, big, pantry, t, now);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}

/// The hero: a night garden inside the arch. Sky, the far isles with the castle, the cloud-isle bed with its little
/// fence, the plant, fireflies, and the rain cloud. Only the plant, the cloud and the fireflies move.
#[allow(clippy::too_many_arguments)]
fn night_garden(jw: &Jewels, k: &Mock, r: Rect, art: [&Plants; 3], pick: usize, stage: Stage, t: Option<f32>, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let bed = vec2(r.center().x, r.bottom() - 110.0 * m);
    jw.glow(r.center(), r.w * 0.95, fade(GEMS[GREEN], 0.16));
    // the sky: deep indigo, lighter toward the horizon, a breath of moonlight top left
    let moon = vec2(r.x + 62.0 * m, r.y + 128.0 * m);
    let v = |p: Vec2| {
        let lit = (1.0 - p.distance(moon) / (r.h * 0.7)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, mix(mix(hex(0x18124a), hex(0x34307e), y), hex(0x4c4aa0), 0.4 * lit))
    };
    let mut vertices = vec![v(r.center())];
    vertices.extend(pts.iter().map(|&p| v(p)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    for i in 0..22 {
        let q = vec2(r.x + 20.0 * m + (r.w - 40.0 * m) * jewel::hash(140, i), r.y + 40.0 * m + 230.0 * m * jewel::hash(141, i));
        if !inside(&pts, q, 8.0 * m) {
            continue;
        }
        let tw = 0.5 + 0.5 * (now * (1.2 + jewel::hash(142, i)) + i as f32).sin();
        draw_circle(q.x, q.y, (0.7 + 0.7 * tw) * m, fade(WHITE, 0.35 + 0.5 * tw));
    }
    // the crescent moon
    jw.glow(moon, 40.0 * m, fade(hex(0xfff6c8), 0.35));
    draw_circle(moon.x, moon.y, 15.0 * m, hex(0xfff3c4));
    draw_circle(moon.x + 7.0 * m, moon.y - 5.0 * m, 13.5 * m, mix(hex(0x221a58), hex(0x4c4aa0), 0.4));
    // the far isles drifting on the horizon; the castle on the right one, two windows lit
    for (x, y, w, castle) in [(-0.34f32, 298.0, 60.0, false), (0.3, 282.0, 74.0, true)] {
        let c = vec2(r.center().x + r.w * x, r.y + y * m + (now * 0.5 + x * 7.0).sin() * 2.0 * m);
        let w = w * m;
        for (dx, dy, rr) in [(-0.3, 0.12, 0.2), (0.0, 0.2, 0.26), (0.3, 0.12, 0.2)] {
            draw_circle(c.x + w * dx, c.y + w * dy, w * rr, hex(0x4a4596));
        }
        draw_ellipse(c.x, c.y, w * 0.55, w * 0.12, 0.0, hex(0x3c6f6a));
        if castle {
            let b = c + vec2(0.0, -w * 0.08);
            draw_rectangle(b.x - w * 0.18, b.y - w * 0.28, w * 0.36, w * 0.28, hex(0x5a54a8));
            for tx in [-0.18, 0.0, 0.18] {
                let tc = b + vec2(w * tx, -w * if tx == 0.0 { 0.42 } else { 0.32 });
                draw_rectangle(tc.x - w * 0.05, tc.y, w * 0.1, w * 0.2, hex(0x5a54a8));
                draw_triangle(tc + vec2(-w * 0.07, 0.0), tc + vec2(w * 0.07, 0.0), tc - vec2(0.0, w * 0.12), hex(0x8a7fd0));
            }
            for wx in [-0.08, 0.08] {
                let p = b + vec2(w * wx, -w * 0.14);
                draw_circle(p.x, p.y, 1.8 * m, hex(0xffe59a));
                jw.glow(p, 6.0 * m, fade(hex(0xffe59a), 0.6));
            }
        }
    }
    // mist under the bed
    for i in 0..3 {
        let u = (now * 0.15 + i as f32 * 0.33).fract();
        let x = bed.x + (u - 0.5) * 120.0 * m;
        draw_ellipse(x, bed.y + (70.0 + 10.0 * i as f32) * m, 50.0 * m, 7.0 * m, 0.0, fade(hex(0xc9c0f0), 0.12 * (u * std::f32::consts::PI).sin()));
    }
    // the cloud isle: a soft cloud underside, lavender in its shadow
    let puffs = [(-98.0, 30.0, 28.0), (-60.0, 46.0, 36.0), (-12.0, 56.0, 42.0), (40.0, 52.0, 40.0), (88.0, 34.0, 30.0), (12.0, 74.0, 28.0)];
    for (dx, dy, rr) in puffs {
        draw_circle(bed.x + dx * m, bed.y + dy * m, (rr + 2.5) * m, FRAME);
    }
    for (dx, dy, rr) in puffs {
        draw_circle(bed.x + dx * m, bed.y + dy * m, rr * m, hex(0xb9b0ea));
    }
    for (dx, dy, rr) in puffs {
        draw_circle(bed.x + (dx - 3.0) * m, bed.y + (dy - 6.0) * m, (rr - 5.0) * m, hex(0xf1eeff));
    }
    // a little picket fence along the back rim
    for i in 0..9 {
        let x = bed.x + (-104.0 + 26.0 * i as f32) * m;
        let h = (22.0 + 4.0 * ((i as f32 - 4.0).abs() / 4.0)) * m;
        let y = bed.y - 8.0 * m - (1.0 - ((i as f32 - 4.0) / 4.5).powi(2)) * 10.0 * m;
        draw_rectangle(x - 3.5 * m, y - h, 7.0 * m, h, hex(0xe8dcc8));
        draw_triangle(vec2(x - 3.5 * m, y - h), vec2(x + 3.5 * m, y - h), vec2(x, y - h - 5.0 * m), hex(0xe8dcc8));
        draw_line(x + 2.0 * m, y - h, x + 2.0 * m, y, 1.4 * m, hex(0xb9a98e));
    }
    draw_line(bed.x - 110.0 * m, bed.y - 28.0 * m, bed.x + 110.0 * m, bed.y - 28.0 * m, 2.0 * m, hex(0xb9a98e));
    // the grass rim and the soil, with furrows and flowers in the grass
    draw_ellipse(bed.x, bed.y + 9.0 * m, 124.0 * m, 30.0 * m, 0.0, FRAME);
    draw_ellipse(bed.x, bed.y + 8.0 * m, 122.0 * m, 28.0 * m, 0.0, hex(0x3f8a52));
    draw_ellipse(bed.x, bed.y + 3.0 * m, 120.0 * m, 25.0 * m, 0.0, hex(0x67bf6e));
    // the soil stays put; the plant's own ground is trimmed off its art (`grown`)
    let empty = PLOTS[pick].0.is_none();
    draw_ellipse(bed.x, bed.y, 100.0 * m, 17.0 * m, 0.0, hex(0x4a3026));
    draw_ellipse(bed.x, bed.y - 2.0 * m, 94.0 * m, 13.0 * m, 0.0, hex(0x6b4636));
    for j in 0..3 * empty as usize {
        let y = bed.y - 8.0 * m + j as f32 * 6.0 * m;
        let w = (70.0 - 12.0 * (j as f32 - 1.0).abs()) * m;
        draw_arc(bed.x, y - 40.0 * m, 24, 40.0 * m + w * 0.1, 90.0 - w / m * 0.7, 1.2 * m, w / m * 1.4, fade(hex(0x3a2419), 0.6));
    }
    for i in 0..14 {
        let ang = i as f32 / 14.0 * TAU;
        let p = bed + vec2(ang.cos() * 112.0, 4.0 + ang.sin() * 22.0) * m;
        if ang.sin() < -0.2 {
            continue; // the back rim is behind the soil
        }
        for d in [-1.0, 0.0, 1.0] {
            draw_triangle(p + vec2(d * 3.0 - 1.5, 0.0) * m, p + vec2(d * 3.0 + 1.5, 0.0) * m, p + vec2(d * 4.0, -7.0 - 2.0 * (d == 0.0) as u32 as f32) * m, hex(0x8ed98a));
        }
        if i % 3 == 0 {
            let col = [hex(0xfff6fb), hex(0xffb3cf), hex(0xfff2b0)][i / 3 % 3];
            for pk in 0..5 {
                let q = p + vec2(5.0, -8.0) * m + Vec2::from_angle(pk as f32 * TAU / 5.0) * 2.2 * m;
                draw_circle(q.x, q.y, 1.7 * m, col);
            }
            draw_circle(p.x + 5.0 * m, p.y - 8.0 * m, 1.2 * m, hex(0xffc94a));
        }
    }
    // the plant: the gentlest breath; a hop in the harvest; picking another pops it in with a puff of sparkles
    let (hop, squash) = t.map_or((0.0, 0.0), |t| {
        let sq = (1.0 - ((t - 0.5) / 0.2).abs()).max(0.0) * 0.05;
        let hop = ((t - 0.75) / 0.45).clamp(0.0, 1.0);
        let hop2 = ((t - 1.25) / 0.35).clamp(0.0, 1.0);
        ((hop * std::f32::consts::PI).sin() * 12.0 + (hop2 * std::f32::consts::PI).sin() * 5.0, sq)
    });
    let (_, at) = SWITCH.get();
    let su = ((get_time() - at) / 0.32).clamp(0.0, 1.0) as f32;
    let arrive = pop(entry(), 0.45, 0.45).min(pop(su, 0.0, 1.0));
    // after the harvest the bloom tucks down to a bud again (2.9–3.3 s), with a ring of sparkles
    let tuck = t.map_or(1.0, |t| if t < 2.9 { 1.0 } else if t < 3.0 { 1.0 - (t - 2.9) / 0.1 } else { pop(t, 3.0, 0.35) });
    let base = bed - vec2(0.0, (1.0 + hop) * m);
    let h = 150.0 * m * (1.0 - squash + (now * 1.4).sin() * 0.008) * arrive * tuck;
    match PLOTS[pick].0 {
        Some(s) if h > 1.0 => grown(art, Bud::Plant(s), stage, base, h),
        Some(_) => {}
        None => {
            soil_mound(bed + vec2(0.0, -4.0 * m), 30.0 * m, m, now);
            let p = bed + vec2(0.0, -30.0 * m);
            jewel::sparkle(p, 14.0 * m * (0.7 + 0.3 * (now * 2.0).sin()), now * 20.0, fade(WHITE, 0.85));
        }
    }
    for (u, c) in [(su, vec2(0.0, -80.0)), (t.map_or(1.0, |t| ((t - 2.95) / 0.6).clamp(0.0, 1.0)), vec2(0.0, -50.0))] {
        if u > 0.0 && u < 1.0 {
            for i in 0..8 {
                let q = bed + c * m + Vec2::from_angle(i as f32 * TAU / 8.0) * (40.0 + 50.0 * u) * m;
                jewel::sparkle(q, 7.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
            }
        }
    }
    // fireflies: little green-gold lights wandering round the plant, blinking
    for i in 0..10 {
        let f = i as f32;
        let p = vec2(
            r.center().x + (now * (0.21 + 0.03 * f) + f * 1.3).sin() * (70.0 + 40.0 * jewel::hash(150, i)) * m,
            bed.y - 90.0 * m + (now * (0.17 + 0.02 * f) + f * 2.1).cos() * (60.0 + 30.0 * jewel::hash(151, i)) * m,
        );
        if !inside(&pts, p, 14.0 * m) {
            continue;
        }
        let blink = ((now * 1.1 + jewel::hash(152, i) * 6.0).sin() * 0.5 + 0.5).powi(3);
        jw.glow(p, 12.0 * m, fade(hex(0xd6ff9a), 0.5 * blink));
        draw_circle(p.x, p.y, 1.8 * m, fade(hex(0xf4ffd0), 0.3 + 0.7 * blink));
    }
    // the rain cloud keeps its spot at the arch's top: asleep over a bloom, raining over a growing plot, and it
    // wakes for a happy shower in the harvest
    let showering = t.is_some_and(|t| (0.3..1.4).contains(&t));
    let raining = pick == 1 || showering;
    let cc = vec2(r.center().x + 22.0 * m, r.y + 150.0 * m);
    if raining {
        for i in 0..14 {
            let u = (now * 0.9 + jewel::hash(160, i)) % 1.0;
            let x = cc.x + (jewel::hash(161, i) - 0.5) * 100.0 * m;
            let y = cc.y + 20.0 * m + u * (bed.y - cc.y - 40.0 * m);
            draw_line(x, y, x - 1.5 * m, y + 7.0 * m, 1.6 * m, fade(hex(0xbff7d0), 0.7 * (1.0 - u)));
            if showering && i % 3 == 0 {
                jewel::sparkle(vec2(x, y), 5.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
            }
        }
    }
    crate::screens::pot_sheet::rain_cloud(jw, cc, 0.85 * m, GEMS[GREEN], raining, now);
    frame(jw, &pts, GREEN, m, now);
}

/// An empty plot's mound of soil, with a seed sparkle in it.
fn soil_mound(c: Vec2, w: f32, m: f32, now: f32) {
    draw_ellipse(c.x, c.y, w + 1.5 * m, w * 0.42 + 1.5 * m, 0.0, FRAME);
    draw_ellipse(c.x, c.y, w, w * 0.42, 0.0, hex(0x6b4636));
    draw_ellipse(c.x - w * 0.15, c.y - w * 0.12, w * 0.5, w * 0.16, 0.0, hex(0x8a5c45));
    jewel::sparkle(c - vec2(0.0, w * 0.35), w * 0.4 * (0.7 + 0.3 * (now * 2.4).sin()), 0.0, fade(hex(0xdcf8e4), 0.9));
}

/// The seed tin at the end of the row: a mint tin with a gold lid, seed packets peeking out. Opens planting.
fn seed_tin(jw: &Jewels, c: Vec2, r: f32, m: f32, now: f32) {
    jw.glow(c, r * 1.6, fade(GEMS[GREEN], 0.3));
    for (j, col) in [hex(0xf6e6cc), hex(0xffc4dc), hex(0xd2f0b4)].iter().enumerate() {
        let x = c.x + (j as f32 - 1.0) * r * 0.42;
        let top = c.y - r * if j == 1 { 1.02 } else { 0.9 };
        let p = Rect::new(x - r * 0.2, top, r * 0.4, r * 0.7);
        rrect_fill(Rect::new(p.x - 1.2 * m, p.y - 1.2 * m, p.w + 2.4 * m, p.h + 2.4 * m), 2.5 * m, |_| FRAME);
        rrect_fill(p, 2.0 * m, |_| *col);
        draw_circle(p.center().x, p.y + p.h * 0.32, r * 0.08, [hex(0xffa45c), hex(0xff6f91), hex(0x6fdc8c)][j]);
    }
    let body = Rect::new(c.x - r * 0.85, c.y - r * 0.3, r * 1.7, r * 1.0);
    rrect_fill(Rect::new(body.x - 2.0 * m, body.y - 2.0 * m, body.w + 4.0 * m, body.h + 4.0 * m), 9.0 * m, |_| FRAME);
    rrect_fill(body, 8.0 * m, |u| mix(hex(0x9fe0cc), hex(0x5fae9c), u));
    rrect_fill(Rect::new(body.x - 2.0 * m, body.y - 1.0 * m, body.w + 4.0 * m, r * 0.22), 4.0 * m, |u| mix(hex(0xffe08a), hex(0xc99a48), u));
    let lc = vec2(c.x, body.y + body.h * 0.6);
    draw_ellipse(lc.x, lc.y, r * 0.5, r * 0.26, 0.0, hex(0xfdf6e6));
    // a sprout on the label
    draw_line(lc.x, lc.y + r * 0.14, lc.x, lc.y - r * 0.06, 1.4 * m, hex(0x3f8a52));
    draw_ellipse(lc.x - r * 0.1, lc.y - r * 0.08, r * 0.11, r * 0.06, -30.0, hex(0x67bf6e));
    draw_ellipse(lc.x + r * 0.1, lc.y - r * 0.1, r * 0.11, r * 0.06, 30.0, hex(0x67bf6e));
    jewel::sparkle(vec2(body.right() - 3.0 * m, body.y + 2.0 * m), 7.0 * m * (0.6 + 0.4 * (now * 2.2).sin()), 0.0, WHITE);
}

/// A stand-in piece of harvest (a little faceless pumpkin) centred on `c`, `w` wide. The plant characters stay in
/// the garden; only their harvest goes to the pantry.
fn harvest(c: Vec2, w: f32, a: f32, tilt: f32) {
    let (rx, ry) = (w * 0.5, w * 0.4);
    draw_ellipse(c.x, c.y, rx + 1.6, ry + 1.6, tilt * 57.0, fade(FRAME, a));
    draw_ellipse(c.x, c.y, rx, ry, tilt * 57.0, fade(PUMPKIN, a));
    draw_ellipse(c.x, c.y, rx * 0.45, ry * 0.98, tilt * 57.0, fade(hex(0xffb877), a));
    draw_ellipse(c.x - rx * 0.35, c.y - ry * 0.35, rx * 0.18, ry * 0.12, -20.0, fade(WHITE, 0.6 * a));
    let st = c + Vec2::from_angle(tilt - std::f32::consts::FRAC_PI_2) * ry;
    draw_line(st.x, st.y + 2.0, st.x + w * 0.05, st.y - w * 0.16, w * 0.1, fade(hex(0x3f8a52), a));
    draw_ellipse(st.x + w * 0.14, st.y - w * 0.08, w * 0.14, w * 0.07, -25.0, fade(LEAF, a));
}

/// A leaf, `l` long, turned `deg`.
fn leaf(c: Vec2, l: f32, deg: f32, col: Color) {
    draw_ellipse(c.x, c.y, l * 0.5, l * 0.22, deg, col);
}

/// The harvest moment over the hero `r`: the rain cloud wakes for a happy shower, the plant stretches and hops,
/// three little pumpkins pop out of it with a burst of leaves, a fan of blossoms, then they sail into the pantry
/// leaving a trail of leaves that drift down. Then the bloom tucks down to a bud, ready to grow again.
fn harvest_moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, t: f32, now: f32) {
    let m = k.m;
    let src = vec2(r.center().x, r.bottom() - 170.0 * m);
    // a fan of blossoms at the hop
    if (0.85..1.9).contains(&t) {
        let u = (t - 0.85) / 1.05;
        for i in 0..6 {
            let ang = -2.45 + i as f32 * 0.38;
            let q = src + vec2(0.0, -40.0 * m) + Vec2::from_angle(ang) * (40.0 + 80.0 * ease(u)) * m;
            let col = fade([hex(0xffb3cf), hex(0xfff6fb), hex(0xfff2b0)][i % 3], 1.0 - u);
            for pk in 0..5 {
                let p = q + Vec2::from_angle(pk as f32 * TAU / 5.0 + now) * 3.4 * m;
                draw_circle(p.x, p.y, 2.6 * m, col);
            }
            draw_circle(q.x, q.y, 1.8 * m, fade(hex(0xffc94a), 1.0 - u));
        }
    }
    for j in 0..ITEMS {
        let t0 = 0.7 + 0.25 * j as f32;
        if t < t0 {
            continue;
        }
        let rest = src + vec2(-78.0 * m, -40.0 * m);
        let s = pop(t, t0, 0.35);
        // the burst of leaves as it pops: they fly out, spin and flutter down
        let lu = (t - t0) / 0.9;
        if lu < 1.0 {
            for i in 0..8 {
                let ang = -std::f32::consts::PI * (0.05 + 0.9 * i as f32 / 7.0);
                let v = Vec2::from_angle(ang) * (55.0 + 30.0 * jewel::hash(170 + j, i)) * m;
                let q = rest + v * ease(lu) + vec2((lu * 9.0 + i as f32).sin() * 5.0 * m, 50.0 * m * lu * lu);
                leaf(q, 11.0 * m, lu * 400.0 + i as f32 * 40.0, fade(if i % 2 == 0 { LEAF } else { hex(0xb6eca0) }, 1.0 - lu));
            }
            draw_circle_lines(rest.x, rest.y, 36.0 * m * ease(lu), 2.0 * m * (1.0 - lu), fade(hex(0xdcf8e4), 0.8 * (1.0 - lu)));
        }
        // its flight into the pantry: an arc over the top
        let f0 = 1.5 + 0.17 * j as f32;
        let fu = ((t - f0) / (land(j) - f0)).clamp(0.0, 1.0);
        let path = |u: f32| {
            let e = ease(u);
            let ctrl = vec2(k.p(320.0 + 12.0 * j as f32, 0.0).x, k.p(0.0, 110.0).y);
            rest * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
        };
        // the trail: leaves sprout along the path as it passes, then twirl down and fade
        for i in 0..36 {
            let u = i as f32 / 36.0;
            let age = t - (f0 + u * (land(j) - f0));
            if !(0.0..1.8).contains(&age) {
                continue;
            }
            let a = 1.0 - age / 1.8;
            let off = vec2(jewel::hash(180 + j, i) - 0.5, jewel::hash(185 + j, i) - 0.5) * 22.0 * m;
            let q = path(u) + off + vec2((age * 3.0 + i as f32).sin() * 6.0 * m, 26.0 * m * age * age);
            let g = pop(age, 0.0, 0.25);
            leaf(q, 10.0 * m * g, age * 160.0 + i as f32 * 50.0, fade(if i % 2 == 0 { LEAF } else { hex(0xc8f2a8) }, a));
            if i % 4 == 0 {
                jewel::sparkle(q + vec2(6.0, -6.0) * m, 7.0 * m * a, 0.0, fade(WHITE, a));
            }
        }
        if t >= land(j) {
            continue;
        }
        let bob = if fu <= 0.0 { (t * 5.0 + j as f32).sin() * 3.0 * m } else { 0.0 };
        let p = path(fu) + vec2(0.0, bob);
        let w = 34.0 * m * s * (1.0 - 0.5 * ease(fu));
        let tilt = if fu > 0.0 { (fu * std::f32::consts::PI * 2.0).sin() * 0.3 } else { (t * 4.0 + j as f32).sin() * 0.1 };
        jw.glow(p, w * 1.8, fade(PUMPKIN, 0.4));
        harvest(p, w, 1.0, tilt);
        if fu <= 0.0 && s > 0.9 {
            jewel::sparkle(p + vec2(w * 0.6, -w * 0.6), 7.0 * m * (0.6 + 0.4 * (now * 4.0 + j as f32).sin()), 0.0, WHITE);
        }
    }
}

thread_local! {
    static GPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static KPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static KSET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static KSEL: std::cell::Cell<[u8; 3]> = const { std::cell::Cell::new([NONE; 3]) };
    static PRODUCE: [Texture2D; 3] = [
        include_bytes!("../../art/kitchen/egg.png").as_slice(),
        include_bytes!("../../art/kitchen/milk.png").as_slice(),
        include_bytes!("../../art/kitchen/honey.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
    static CPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The demo burners: (dish index into DISHES, name, focus minutes cooked, minutes it needs, soup colour).
const BURNERS: [(usize, &str, u32, u32, Color); 2] = [(0, "pumpkin soup", 10, 10, hex(0xffa45c)), (3, "corn chowder", 4, 10, hex(0xffd85c))];
const AMBER: usize = 1;
const FIRE: Color = hex(0xffa45c);

/// The Kitchen at the places' polish: a cozy night kitchen in the arch (tiles, a window with hanging herbs, a shelf
/// of jars, her looking glass on the wall), the picked burner's pot bubbling on the stove, the oven window's ring
/// counting focus minutes. She cooks by magic from her glass: a sparkle thread stirs the ladle. The row is the
/// burners, then the recipe book; collecting plays "dinner!" into the pantry.
#[allow(clippy::needless_range_loop)]
fn kitchen(jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    if std::env::var("SIGILS_KSET").is_ok() {
        KSET.set(true);
    }
    let t = milk_t();
    let served = MILKED.get().is_some() && t.is_none();
    if let Some(p) = std::env::var("SIGILS_KPICK").ok().and_then(|v| v.parse().ok()) {
        KPICK.set(p); // shots: which burner is picked
    }
    let pick = KPICK.get();
    crate::screens::plate();
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("the kitchen", k.p(195.0, 56.0), 26.0 * m, 0.5);
    mana_rune(jw, k.p(326.0, 45.0), 12.0 * m, AMBER, now);
    let spent = KSET.get() && t.map_or(MILKED.get().is_some(), |t| t >= 1.75);
    text_in(BODY, if spent { "3" } else { "4" }, k.p(352.0, 45.0).x, k.p(0.0, 52.0).y, 20.0 * m, SV);
    let e = entry();
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    if KSET.get() {
        return set_pot(jw, &k, big, bee, e, back, now);
    }
    let empty = |i: usize| i == 0 && (served || t.is_some_and(|t| t > 0.75));
    let (_, _, cooked, need, soup) = BURNERS[pick];
    let pot = (!empty(pick)).then_some((cooked, need, soup));
    hearth(jw, &k, big, bee, pot, if pot.is_some() { 1.0 } else { 0.25 }, t.filter(|_| pick == 0), now);
    let (_, name, mins, need, _) = BURNERS[pick];
    if t.is_none() {
        let line = if empty(pick) {
            "set a pot".to_string()
        } else if mins >= need {
            "dinner's ready!".to_string()
        } else {
            format!("ready in {} min", need - mins)
        };
        plaque(big, if empty(pick) { "burner 1" } else { name }, &line, 1.0, m, now);
    }

    // the picker: the burners, a sleeping burner, then the recipe book
    for i in 0..4 {
        let g = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if g <= 0.0 {
            continue;
        }
        let c = k.p(46.0 + i as f32 * 74.0, 648.0);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * g;
        if i < BURNERS.len() {
            let (d, _, mins, need, soup) = BURNERS[i];
            let done = mins >= need && !empty(i);
            let tap = gem_locket(jw, c, r, AMBER, chosen, m, now, &|c| {
                if done {
                    dish(d, c + vec2(0.0, r * 0.5), r * 1.55, 1.0);
                } else {
                    mini_pot(c, r, if empty(i) { None } else { Some(soup) }, m, now);
                }
            });
            let f = if empty(i) { 0.0 } else { mins as f32 / need as f32 };
            draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 1.2 * m, 360.0, fade(DIM_VIOLET, 0.6));
            if f > 0.0 {
                draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 2.6 * m, 360.0 * f.min(1.0), GEMS[AMBER]);
                let tip = c + Vec2::from_angle((-90.0 + 360.0 * f.min(1.0)).to_radians()) * (r + 5.0 * m);
                jewel::sparkle(tip, 5.0 * m, 0.0, fade(WHITE, 0.9));
            }
            if done {
                notify_dot(jw, c + vec2(r * 0.74, -r * 0.74), 7.5 * m, "", now);
            }
            text_a(BODY, &format!("burner {}", i + 1), c.x, c.y + r + 22.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
            if t.is_none() && tap && i != pick {
                SWITCH.set((pick, get_time()));
                KPICK.set(i);
            }
        } else if i == 2 {
            locket(jw, c, r, m, 0.6, None, false);
            draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.9));
            draw_circle(c.x - 4.0 * m, c.y - 3.0 * m, 9.0 * m, fade(SILVER_PALE, 0.55));
            draw_circle(c.x + 1.0 * m, c.y - 6.0 * m, 8.0 * m, NIGHT_FACE);
            text_a(BODY, "lv 14", c.x, c.y + r + 22.0 * m, 12.5 * m, fade(LBL, 0.6), 0.5);
        } else {
            recipe_book(jw, c, r, m, now);
            text_a(BODY, &format!("recipes · {}", RECIPES.iter().filter(|r| r.6).count()), c.x, c.y + r + 22.0 * m, 12.5 * m, LBL, 0.5);
        }
    }

    let pantry = k.p(330.0, 762.0);
    let label = if empty(pick) { Some("set a pot") } else if mins >= need { Some("collect dinner") } else { None };
    let rib = k.r(28.0, 736.0, 236.0, 52.0);
    let rise = (1.0 - ease((e - 1.0) / 0.35)) * 40.0 * m;
    if let (None, Some(label), true) = (t, label, e > 1.0) {
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), label, 17.0, m, now, true);
        if tapped(rib) && empty(pick) {
            MILKED.set(None);
            KSET.set(true);
        } else if tapped(rib) && pick == 0 && !served {
            MILKED.set(Some(get_time()));
        }
    }
    if e > 1.1 {
        pantry_jar(jw, &k, pantry, t, now, &|c, w, a| dish(0, c + vec2(0.0, w * 0.55), w * 1.7, a));
    }
    if let (Some(t), 0) = (t, pick) {
        dinner_moment(jw, &k, big, pantry, t, now);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}

/// Where the pot sits on the stove.
fn pot_at(r: Rect, m: f32) -> Vec2 {
    vec2(r.center().x, r.bottom() - 112.0 * m - 56.0 * m)
}

/// The hero: the night kitchen inside the arch. Only the fire, the soup, the steam, the ladle and her move.
#[allow(clippy::too_many_arguments)]
fn hearth(jw: &Jewels, k: &Mock, r: Rect, bee: &bumbleina::Rig, pot: Option<(u32, u32, Color)>, heat: f32, t: Option<f32>, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let (mins, need, soup) = pot.unwrap_or((0, 1, BLACK));
    let empty = pot.is_none();
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.9) / 0.5).abs()).max(0.0));
    let flick = 0.85 + 0.1 * (now * 9.0).sin() * (now * 5.3).cos() + 0.05 * (now * 13.0).sin();
    jw.glow(r.center(), r.w * 0.95, fade(FIRE, 0.16));
    // the wall: plum tiles, warm toward the stove's fire
    let fire_at = vec2(r.center().x, r.bottom() - 60.0 * m);
    let v = |p: Vec2| {
        let warm = (1.0 - p.distance(fire_at) / (r.h * 0.75)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, mix(mix(hex(0x2a1840), hex(0x3a2048), y), hex(0x7a3f4e), 0.5 * warm * flick))
    };
    let mut vertices = vec![v(fire_at)];
    vertices.extend(pts.iter().map(|&p| v(p)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    // tile grout: a grid of faint lines, with a little star where every fourth meets, only inside the arch
    let tile = 22.0 * m;
    let shoulder = r.y + r.w * 0.62;
    for j in 0..18 {
        let y = r.y + 60.0 * m + j as f32 * tile;
        if y > r.bottom() - 4.0 * m {
            break;
        }
        for i in 0..14 {
            let x = r.x + 6.0 * m + i as f32 * tile;
            let p = vec2(x, y);
            if !inside(&pts, p, 3.0 * m) || !inside(&pts, p + vec2(tile, 0.0), 3.0 * m) {
                continue;
            }
            draw_line(x, y, x + tile, y, 0.8 * m, fade(hex(0x4c2f5e), 0.7));
            if inside(&pts, p + vec2(0.0, tile), 3.0 * m) && y + tile < r.bottom() {
                draw_line(x, y, x, y + tile, 0.8 * m, fade(hex(0x4c2f5e), 0.7));
            }
            if (i + j) % 4 == 0 {
                jewel::sparkle(p, 4.0 * m, 45.0, fade(hex(0xc9a0d8), 0.35));
            }
        }
    }
    // the window with hanging herbs, top left
    let w = Rect::new(r.x + 28.0 * m, shoulder - 70.0 * m, 92.0 * m, 86.0 * m);
    let wp = lancet_pts(w);
    fan(w.center(), &wp, hex(0x22306e));
    draw_circle(w.x + w.w * 0.68, w.y + w.h * 0.42, 9.0 * m, hex(0xfff3c4));
    draw_circle(w.x + w.w * 0.68 + 5.0 * m, w.y + w.h * 0.42 - 3.0 * m, 8.0 * m, hex(0x22306e));
    for i in 0..5 {
        let q = w.point() + vec2(w.w * (0.15 + 0.17 * i as f32), w.h * (0.35 + 0.4 * jewel::hash(410, i)));
        draw_circle(q.x, q.y, 1.0 * m, fade(WHITE, 0.6 + 0.4 * (now * 2.0 + i as f32).sin()));
    }
    outline(&wp, 5.0 * m, hex(0x5a3446));
    for p in wp.windows(2) {
        draw_line(p[0].x, p[0].y, p[1].x, p[1].y, 2.0 * m, hex(0xc99a48));
    }
    draw_line(w.center().x, w.y + 12.0 * m, w.center().x, w.bottom(), 2.0 * m, hex(0xc99a48));
    draw_line(w.x, w.center().y + 6.0 * m, w.right(), w.center().y + 6.0 * m, 2.0 * m, hex(0xc99a48));
    let bar = w.y + 22.0 * m;
    draw_line(w.x - 4.0 * m, bar, w.right() + 4.0 * m, bar, 2.4 * m, hex(0x8c5a3a));
    for (i, col) in [hex(0x6fbf73), hex(0xb98cff), hex(0x8ed98a)].iter().enumerate() {
        let x = w.x + w.w * (0.2 + 0.3 * i as f32);
        let sway = (now * 0.8 + i as f32).sin() * 1.5 * m;
        draw_line(x, bar, x + sway, bar + 10.0 * m, 1.2 * m, hex(0xe8dcc8));
        for j in 0..5 {
            let q = vec2(x + sway + (j as f32 - 2.0) * 3.0 * m, bar + 12.0 * m + (j % 2) as f32 * 5.0 * m + j as f32 * 2.0 * m);
            draw_ellipse(q.x, q.y + 6.0 * m, 3.0 * m, 7.0 * m, (j as f32 - 2.0) * 12.0, *col);
        }
        draw_line(x + sway - 4.0 * m, bar + 11.0 * m, x + sway + 4.0 * m, bar + 11.0 * m, 1.6 * m, hex(0xc93a76));
    }
    // a shelf of jars under the window
    let sy = w.bottom() + 30.0 * m;
    draw_rectangle(r.x + 18.0 * m, sy, 112.0 * m, 6.0 * m, hex(0x8c5a3a));
    draw_rectangle(r.x + 18.0 * m, sy + 6.0 * m, 112.0 * m, 2.0 * m, hex(0x5a3446));
    for (i, (h, col)) in [(26.0, hex(0xffd85c)), (20.0, hex(0xff8fbb)), (30.0, hex(0x9ff0d8)), (18.0, hex(0xffa45c))].iter().enumerate() {
        let x = r.x + 30.0 * m + i as f32 * 26.0 * m;
        let jar = Rect::new(x - 9.0 * m, sy - h * m, 18.0 * m, h * m);
        rrect_fill(Rect::new(jar.x - 1.4 * m, jar.y - 1.4 * m, jar.w + 2.8 * m, jar.h + 1.4 * m), 4.0 * m, |_| FRAME);
        rrect_fill(jar, 3.5 * m, |u| mix(fade(*col, 0.95), fade(*col, 0.6), u));
        draw_rectangle(jar.x + 2.0 * m, jar.y - 4.0 * m, jar.w - 4.0 * m, 4.0 * m, hex(0xe8dcc8));
        draw_line(jar.x + 4.0 * m, jar.y + 4.0 * m, jar.x + 4.0 * m, jar.bottom() - 4.0 * m, 1.6 * m, fade(WHITE, 0.6));
    }
    // her looking glass on the wall, top right: she cooks from here
    let mr = Rect::new(r.right() - 116.0 * m, shoulder - 76.0 * m, 92.0 * m, 150.0 * m);
    super::parts::mirror(jw, bee, mr, m, now);
    // the stove: dark iron with brass trim, the oven window's fire ringed with focus minutes
    let st = Rect::new(r.x + 22.0 * m, r.bottom() - 112.0 * m, r.w - 44.0 * m, 112.0 * m);
    rrect_fill(Rect::new(st.x - 2.0 * m, st.y - 2.0 * m, st.w + 4.0 * m, st.h + 2.0 * m), 10.0 * m, |_| FRAME);
    rrect_fill(st, 9.0 * m, |u| mix(hex(0x3a3366), hex(0x241f48), u));
    rrect_fill(Rect::new(st.x - 6.0 * m, st.y - 4.0 * m, st.w + 12.0 * m, 12.0 * m), 4.0 * m, |u| mix(hex(0xe2b070), hex(0xa8743e), u));
    let oc = vec2(st.center().x, st.y + 62.0 * m);
    let or = 22.0 * m;
    draw_circle(oc.x, oc.y, or + 4.0 * m, hex(0xa8743e));
    draw_circle(oc.x, oc.y, or, hex(0x2a1426));
    jw.glow(oc, (40.0 + 30.0 * flare) * m * flick * heat.max(0.3), fade(FIRE, 0.5 * heat.max(0.2)));
    for (dx, h, col) in [(-8.0, 14.0, FIRE), (6.0, 18.0, FIRE), (0.0, 11.0, hex(0xfff2b0))] {
        let f = h * m * (flick + 0.3 * flare) * heat;
        draw_triangle(oc + vec2((dx - 6.0) * m, 12.0 * m), oc + vec2((dx + 6.0) * m, 12.0 * m), oc + vec2(dx * m + (now * 7.0 + dx).sin() * 2.0 * m, 12.0 * m - f), col);
    }
    draw_circle_lines(oc.x, oc.y, or, 2.0 * m, hex(0xc99a48));
    let ring_r = or + 12.0 * m;
    let fill = if empty || t.is_some_and(|t| t > 2.9) { 0.0 } else { mins as f32 / need as f32 };
    for i in 0..24 {
        let p = oc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 24.0) * ring_r;
        let on = (i as f32 + 0.5) / 24.0 <= fill;
        if on {
            draw_circle(p.x, p.y, 4.0 * m, fade(GEMS[AMBER], 0.25));
        }
        draw_circle(p.x, p.y, if on { 2.2 } else { 1.3 } * m, if on { GEMS[AMBER] } else { DIM_VIOLET });
    }
    if let Some(t) = t.filter(|t| (2.9..3.6).contains(t)) {
        let u = (t - 2.9) / 0.7;
        jewel::sparkle(oc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + u * TAU) * ring_r, 8.0 * m * (1.0 - u * 0.5), 0.0, WHITE);
    }
    for x in [st.x + 30.0 * m, st.right() - 30.0 * m] {
        draw_circle(x, oc.y, 8.0 * m, hex(0xc99a48));
        draw_circle(x, oc.y, 5.0 * m, hex(0x8c5a3a));
        draw_line(x, oc.y, x + 4.0 * m, oc.y - 4.0 * m, 1.6 * m, hex(0xfff2b0));
    }
    // the pot: a copper pot of soup, bubbling; the lid's on when dinner's ready
    let pc = pot_at(r, m);
    let wob = t.map_or(0.0, |t| (1.0 - ((t - 1.1) / 0.5).abs()).max(0.0) * (t * 40.0).sin() * 2.0 * m);
    let pc = pc + vec2(wob, 0.0);
    let (pw, ph) = (108.0 * m, 56.0 * m);
    draw_ellipse(pc.x, pc.y + ph * 0.95, pw * 0.5, 6.0 * m, 0.0, fade(BLACK, 0.3));
    for s in [-1.0f32, 1.0] {
        draw_circle_lines(pc.x + s * pw * 0.55, pc.y + 10.0 * m, 8.0 * m, 3.6 * m, FRAME);
        draw_circle_lines(pc.x + s * pw * 0.55, pc.y + 10.0 * m, 8.0 * m, 2.0 * m, hex(0xe2a070));
    }
    let body = [vec2(pc.x - pw / 2.0, pc.y), vec2(pc.x + pw / 2.0, pc.y), vec2(pc.x + pw * 0.42, pc.y + ph), vec2(pc.x - pw * 0.42, pc.y + ph)];
    let grow = |p: Vec2| p + (p - (pc + vec2(0.0, ph * 0.5))).normalize_or_zero() * 2.0 * m;
    draw_triangle(grow(body[0]), grow(body[1]), grow(body[2]), FRAME);
    draw_triangle(grow(body[0]), grow(body[2]), grow(body[3]), FRAME);
    quad(body[3], body[2], body[1], body[0], hex(0x9a4f3a), hex(0xe08a5a));
    draw_ellipse(pc.x, pc.y + ph, pw * 0.42 + 2.0 * m, 7.0 * m, 0.0, FRAME);
    draw_ellipse(pc.x, pc.y + ph, pw * 0.42, 5.5 * m, 0.0, hex(0x9a4f3a));
    draw_line(pc.x - pw * 0.3, pc.y + 10.0 * m, pc.x - pw * 0.26, pc.y + ph - 10.0 * m, 3.0 * m, fade(WHITE, 0.35));
    draw_ellipse(pc.x, pc.y, pw / 2.0 + 2.0 * m, 11.0 * m, 0.0, FRAME);
    draw_ellipse(pc.x, pc.y, pw / 2.0, 9.5 * m, 0.0, hex(0xf2a878));
    let lid_on = !empty && mins >= need;
    let lid_off = t.map_or(0.0, |t| ease((t - 0.4) / 0.35));
    if !empty {
        draw_ellipse(pc.x, pc.y + 1.0 * m, pw / 2.0 - 5.0 * m, 7.0 * m, 0.0, soup);
        // bubbles rising and popping on the soup
        for i in 0..6 {
            let u = (now * 0.9 + jewel::hash(420, i)) % 1.0;
            let q = pc + vec2((jewel::hash(421, i) - 0.5) * pw * 0.7, 1.0 * m);
            draw_circle_lines(q.x, q.y - u * 3.0 * m, (1.5 + 3.0 * u) * m, 1.0 * m, fade(WHITE, 0.6 * (1.0 - u)));
        }
    }
    // steam: soft puffs curling up; a heart-shaped puff now and then when dinner's ready
    for i in 0..5 {
        let u = (now * 0.35 + i as f32 / 5.0).fract();
        let q = pc + vec2((i as f32 - 2.0) * 14.0 * m + (u * 6.0 + i as f32).sin() * 8.0 * m, -10.0 * m - u * 90.0 * m);
        let a = (u * std::f32::consts::PI).sin() * if empty { 0.0 } else { 0.22 };
        if lid_on && i == 2 && t.is_none() {
            heart(q, (5.0 + 6.0 * u) * m, fade(WHITE, a * 1.4));
        } else {
            draw_circle(q.x, q.y, (6.0 + 8.0 * u) * m, fade(WHITE, a));
        }
    }
    if lid_on && lid_off < 1.0 {
        // the lid: copper dome with a star knob; it flips up and away in the moment
        let lc = pc + vec2(lid_off * 70.0 * m, -2.0 * m - lid_off * 60.0 * m);
        let lw = pw / 2.0 - 2.0 * m;
        let a = 1.0 - lid_off;
        draw_ellipse(lc.x, lc.y, lw + 2.0 * m, 9.0 * m, lid_off * 60.0, fade(FRAME, a));
        draw_ellipse(lc.x, lc.y, lw, 7.5 * m, lid_off * 60.0, fade(hex(0xd98a5a), a));
        draw_ellipse(lc.x, lc.y - 5.0 * m, lw * 0.8, 10.0 * m, lid_off * 60.0, fade(hex(0xe8a070), a));
        draw_poly(lc.x, lc.y - 16.0 * m, 5, 6.0 * m, -90.0 + lid_off * 300.0, fade(hex(0xffd85c), a));
    }
    // the ladle, stirred by her magic: a sparkle thread from her glass to its handle
    if !empty && !lid_on && heat > 0.9 {
        let ang = now * 1.6;
        let tip = pc + vec2(ang.cos() * pw * 0.22, 2.0 * m + ang.sin() * 4.0 * m);
        let handle = tip + vec2(18.0 * m + ang.cos() * 6.0 * m, -58.0 * m);
        draw_line(tip.x, tip.y, handle.x, handle.y, 4.4 * m, FRAME);
        draw_line(tip.x, tip.y, handle.x, handle.y, 2.8 * m, hex(0xd9d0f4));
        draw_circle(handle.x, handle.y, 3.4 * m, hex(0xd9d0f4));
        let from = vec2(mr.center().x - 10.0 * m, mr.bottom() - 10.0 * m);
        for i in 0..16 {
            let u = i as f32 / 16.0;
            let q = from.lerp(handle, u) + vec2(0.0, (u * std::f32::consts::PI).sin() * 16.0 * m);
            let tw = 0.5 + 0.5 * (now * 5.0 - u * 9.0).sin();
            jw.glow(q, 6.0 * m, fade(ROSE, 0.35 * tw));
            draw_circle(q.x, q.y, 2.0 * m, fade(hex(0xffd6e6), 0.5 + 0.5 * tw));
            if i % 3 == 0 {
                jewel::sparkle(q, 8.0 * m * tw, 0.0, fade(WHITE, tw));
            }
        }
    }
    frame(jw, &pts, AMBER, m, now);
}

/// A burner's pot, small, for its locket: copper, with its soup if something's cooking.
fn mini_pot(c: Vec2, r: f32, soup: Option<Color>, m: f32, now: f32) {
    let b = c + vec2(0.0, r * 0.12);
    let (w, h) = (r * 1.0, r * 0.5);
    draw_rectangle(b.x - w / 2.0 - 1.5 * m, b.y - 1.5 * m, w + 3.0 * m, h + 3.0 * m, FRAME);
    draw_rectangle(b.x - w / 2.0, b.y, w, h, hex(0xc9744a));
    draw_ellipse(b.x, b.y, w / 2.0 + 1.5 * m, r * 0.14, 0.0, FRAME);
    draw_ellipse(b.x, b.y, w / 2.0, r * 0.11, 0.0, soup.unwrap_or(hex(0x3a2a50)));
    if soup.is_some() {
        for i in 0..2 {
            let u = (now * 0.5 + i as f32 * 0.5).fract();
            let p = b + vec2((i as f32 - 0.5) * r * 0.4, -r * 0.15 - u * r * 0.5);
            draw_circle(p.x, p.y, (1.5 + 2.0 * u) * m, fade(WHITE, 0.4 * (1.0 - u)));
        }
    }
}

/// The recipe book at the end of the row: a plum book with a gold star and a ribbon bookmark.
fn recipe_book(jw: &Jewels, c: Vec2, r: f32, m: f32, now: f32) {
    jw.glow(c, r * 1.6, fade(GEMS[AMBER], 0.3));
    let b = Rect::new(c.x - r * 0.62, c.y - r * 0.78, r * 1.24, r * 1.5);
    rrect_fill(Rect::new(b.x - 2.0 * m, b.y - 2.0 * m, b.w + 4.0 * m, b.h + 4.0 * m), 6.0 * m, |_| FRAME);
    draw_rectangle(b.x + 4.0 * m, b.y + 3.0 * m, b.w - 4.0 * m, b.h - 3.0 * m, hex(0xf6e6cc));
    rrect_fill(Rect::new(b.x, b.y, b.w - 5.0 * m, b.h - 3.0 * m), 5.0 * m, |u| mix(hex(0x8a3f8f), hex(0x5a2a6e), u));
    draw_line(b.x + 5.0 * m, b.y + 2.0 * m, b.x + 5.0 * m, b.bottom() - 5.0 * m, 1.6 * m, hex(0x3a1a4a));
    let sc = vec2(b.center().x, b.y + b.h * 0.42);
    draw_poly(sc.x, sc.y, 5, r * 0.26, -90.0, hex(0xffd85c));
    draw_poly(sc.x - r * 0.04, sc.y - r * 0.04, 5, r * 0.1, -90.0, fade(WHITE, 0.6));
    let rb = vec2(b.right() - 14.0 * m, b.bottom() - 3.0 * m);
    draw_triangle(rb, rb + vec2(6.0 * m, 0.0), rb + vec2(3.0 * m, 12.0 * m), ROSE);
    jewel::sparkle(vec2(b.right() - 2.0 * m, b.y + 2.0 * m), 7.0 * m * (0.6 + 0.4 * (now * 2.2).sin()), 0.0, WHITE);
}

/// "Dinner!": the lid flips off, her cloud says it, the dish rises out of the pot with a swirl of steam and
/// sparkles, the pot rattles happily and the fire flares, then the dish sails into the pantry leaving curls of
/// steam that fade. The oven's ring then empties.
fn dinner_moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, t: f32, now: f32) {
    let m = k.m;
    let pc = pot_at(r, m);
    if (0.3..2.6).contains(&t) {
        let a = ease((t - 0.3) / 0.25) * (1.0 - ease((t - 2.3) / 0.3));
        let say = k.r(104.0, 158.0, 124.0, 42.0);
        if a > 0.5 {
            super::cloud(k, say, &["I made dinner!"], say.y + 18.0 * m, vec2(r.right() - 60.0 * m, r.y + r.w * 0.62 - 30.0 * m), now);
        }
    }
    // the dish rises out of the pot
    let rest = pc - vec2(0.0, 70.0 * m);
    let s = pop(t, 0.7, 0.4);
    let su = (t - 0.7) / 0.9;
    if (0.0..1.0).contains(&su) {
        for i in 0..10 {
            let ang = -std::f32::consts::PI * (0.05 + 0.9 * i as f32 / 9.0);
            let q = pc + Vec2::from_angle(ang) * (30.0 + 60.0 * ease(su)) * m;
            draw_circle(q.x, q.y, (7.0 + 6.0 * su) * m, fade(WHITE, 0.25 * (1.0 - su)));
            if i % 2 == 0 {
                jewel::sparkle(q, 8.0 * m * (1.0 - su), 0.0, fade(hex(0xfff2b0), 1.0 - su));
            }
        }
    }
    if s <= 0.0 {
        return;
    }
    let f0 = 1.5;
    let fu = ((t - f0) / (land(0) - f0)).clamp(0.0, 1.0);
    let path = |u: f32| {
        let e = ease(u);
        let ctrl = vec2(k.p(330.0, 0.0).x, k.p(0.0, 330.0).y);
        pc.lerp(rest, ease((t - 0.7) / 0.4).min(1.0)) * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
    };
    // curls of steam left along the way
    for i in 0..30 {
        let u = i as f32 / 30.0;
        let age = t - (f0 + u * (land(0) - f0));
        if !(0.0..1.6).contains(&age) {
            continue;
        }
        let a = 1.0 - age / 1.6;
        let q = path(u) + vec2((age * 3.0 + i as f32).sin() * 6.0 * m, -20.0 * m * age);
        draw_circle(q.x, q.y, (4.0 + 6.0 * age) * m, fade(WHITE, 0.2 * a));
        if i % 4 == 0 {
            jewel::sparkle(q, 7.0 * m * a, 0.0, fade(hex(0xfff2b0), a));
        }
    }
    if t >= land(0) {
        return;
    }
    let bob = if fu <= 0.0 { (t * 5.0).sin() * 3.0 * m } else { 0.0 };
    let p = path(fu) + vec2(0.0, bob);
    let w = 96.0 * m * s * (1.0 - 0.75 * ease(fu));
    jw.glow(p - vec2(0.0, w * 0.3), w * 1.2, fade(hex(0xfff2b0), 0.5));
    dish(0, p + vec2(0.0, w * 0.3), w, 1.0);
    if fu <= 0.0 && s > 0.9 {
        jewel::sparkle(p + vec2(w * 0.5, -w * 0.4), 8.0 * m * (0.6 + 0.4 * (now * 4.0).sin()), 0.0, WHITE);
    }
}

/// The demo caves: (what, stage, name, focus minutes grown, minutes to grow). Crystals first, then mushrooms.
const NOOKS: [(Bud, Stage, &str, u32, u32); 6] = [
    (Bud::Crystal(Crystal::Amethyst), Stage::Bloom, "Amethyst", 40, 40),
    (Bud::Crystal(Crystal::Opal), Stage::Bud, "Opal", 18, 40),
    (Bud::Crystal(Crystal::Ruby), Stage::Sprout, "Ruby", 4, 45),
    (Bud::Plant(Species::Glowcap), Stage::Bloom, "Glowcap", 20, 20),
    (Bud::Plant(Species::Button), Stage::Bud, "Button", 8, 20),
    (Bud::Plant(Species::Chanterelle), Stage::Sprout, "Chanterelle", 5, 30),
];
const VIOLET: usize = 5;
const STARSHINE: Color = hex(0xffe9a8);

/// The glow a nook gives off.
fn tint_of(b: Bud) -> Color {
    match b {
        Bud::Crystal(Crystal::Amethyst) => hex(0xb98cff),
        Bud::Crystal(Crystal::Opal) => hex(0xffc9ec),
        Bud::Crystal(Crystal::Ruby) => hex(0xff6f91),
        Bud::Crystal(Crystal::Sapphire) => hex(0x6cb8ff),
        Bud::Crystal(Crystal::Emerald) => hex(0x6fdc8c),
        Bud::Crystal(Crystal::Diamond) => hex(0xe8f4ff),
        _ => hex(0x9ff0d8),
    }
}

/// The Caves at the Barn's polish: the picked nook on a rock ledge in a cave lit by what grows on it (stalactites,
/// a dripping pool, crystal clusters in the walls, drifting spores), the house frame round it. A grown crystal's
/// ribbon, "use its magic", fans out its three uses; `SIGILS_MILK`/`SIGILS_MT` play choosing the moon forge.
#[allow(clippy::needless_range_loop)]
fn caves(jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let t = milk_t();
    let used = MILKED.get().is_some() && t.is_none();
    let pick = CPICK.get();
    crate::screens::plate();
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("the caves", k.p(195.0, 56.0), 26.0 * m, 0.5);
    mana_rune(jw, k.p(326.0, 45.0), 12.0 * m, VIOLET, now);
    text_in(BODY, "6", k.p(352.0, 45.0).x, k.p(0.0, 52.0).y, 20.0 * m, SV);
    let e = entry();
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    let stage_of = |i: usize| if i == 0 && (used || t.is_some_and(|t| t > 3.1)) { Stage::Sprout } else { NOOKS[i].1 };
    cave(jw, &k, big, art, pick, stage_of(pick), t.filter(|_| pick == 0), now);
    let (bud, _, name, mins, need) = NOOKS[pick];
    let crystal = matches!(bud, Bud::Crystal(_));
    if t.is_none() {
        let line = match pick {
            0 if used => "grows again in 40 min".to_string(),
            _ if mins >= need && crystal => "grown · full of magic".to_string(),
            _ if mins >= need => "ready to pick".to_string(),
            _ => format!("grows in {} min", need - mins),
        };
        plaque(big, name, &line, 1.0, m, now);
    }

    // the picker: one gem locket per nook (crystals, then mushrooms); the row scrolls on to a sleeping nook and
    // the tunnel deeper in
    for i in 0..5 {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = k.p(46.0 + i as f32 * 74.0, 648.0);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        let (b, _, name, mins, need) = NOOKS[i];
        let st = stage_of(i);
        let tap = gem_locket(jw, c, r, VIOLET, chosen, m, now, &|c| {
            locket_ground(c, r, matches!(b, Bud::Crystal(_)));
            grown(art, b, st, c + vec2(0.0, r * 0.42), r * match st { Stage::Bloom => 1.2, Stage::Bud => 1.6, Stage::Sprout => 2.6 })
        });
        let f = if i == 0 && (used || t.is_some_and(|t| t > 3.1)) { 0.0 } else { mins as f32 / need as f32 };
        draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 1.2 * m, 360.0, fade(DIM_VIOLET, 0.6));
        if f > 0.0 {
            draw_arc(c.x, c.y, 40, r + 5.0 * m, -90.0, 2.6 * m, 360.0 * f.min(1.0), GEMS[VIOLET]);
            let tip = c + Vec2::from_angle((-90.0 + 360.0 * f.min(1.0)).to_radians()) * (r + 5.0 * m);
            jewel::sparkle(tip, 5.0 * m, 0.0, fade(WHITE, 0.9));
        }
        if f >= 1.0 {
            notify_dot(jw, c + vec2(r * 0.74, -r * 0.74), 7.5 * m, "", now);
        }
        text_a(BODY, &name.to_lowercase(), c.x, c.y + r + 22.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
        if t.is_none() && i != pick && tap {
            SWITCH.set((pick, get_time()));
            CPICK.set(i);
        }
    }

    let pantry = k.p(330.0, 762.0);
    let label = match pick {
        0 if !used => Some("use its magic"),
        _ if mins >= need && !crystal => Some("pick it"),
        _ if mins < need => Some("help it grow"),
        _ => None,
    };
    let rib = k.r(28.0, 736.0, 236.0, 52.0);
    let rise = (1.0 - ease((e - 1.0) / 0.35)) * 40.0 * m;
    if let (None, Some(label), true) = (t, label, e > 1.0) {
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), label, 17.0, m, now, true);
        if tapped(rib) && pick == 0 {
            MILKED.set(Some(get_time()));
        }
    }
    if e > 1.1 {
        // the pantry, where picked mushrooms go (crystals go where you choose)
        gem_locket(jw, pantry, 26.0 * m, 1, false, m, now, &|c| {
            locket_ground(c, 26.0 * m, false);
            grown(art, Bud::Plant(Species::Button), Stage::Bloom, c + vec2(0.0, 11.0 * m), 28.0 * m)
        });
        text_a(BODY, "pantry · 4", pantry.x, pantry.y + 48.0 * m, 13.0 * m, LBL, 0.5);
    }
    if let (Some(t), 0) = (t, pick) {
        magic_moment(jw, &k, big, t, now);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}

/// The hero: a cave in the arch, lit by what grows on its ledge. Only the drip, the spores, the wall glints and the
/// nook itself move.
#[allow(clippy::too_many_arguments)]
fn cave(jw: &Jewels, k: &Mock, r: Rect, art: [&Plants; 3], pick: usize, stage: Stage, t: Option<f32>, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let bud = NOOKS[pick].0;
    let tint = tint_of(bud);
    let ledge = vec2(r.center().x, r.bottom() - 96.0 * m);
    let heart = ledge - vec2(0.0, 70.0 * m);
    let pulse = 0.85 + 0.15 * (now * 1.3).sin() + t.map_or(0.0, |t| (1.0 - ((t - 0.4) / 0.5).abs()).max(0.0) * 0.6);
    jw.glow(r.center(), r.w * 0.95, fade(tint, 0.14));
    // the rock: near black at the walls, lit in the crystal's colour round the ledge
    let v = |p: Vec2| {
        let lit = (1.0 - p.distance(heart) / (r.h * 0.62)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, mix(mix(hex(0x100b22), hex(0x1c1538), y), mix(hex(0x2e2458), tint, 0.25), 0.8 * lit * pulse.min(1.2)))
    };
    let mut vertices = vec![v(heart)];
    vertices.extend(pts.iter().map(|&p| v(p)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    // strata: faint curved lines in the rock
    for j in 0..5 {
        let y = r.y + (190.0 + 42.0 * j as f32) * m;
        draw_arc(r.center().x, y + 300.0 * m, 32, 300.0 * m, 250.0 + 4.0 * j as f32, 1.0 * m, 40.0 - 8.0 * j as f32, fade(hex(0x3a2f66), 0.5));
    }
    // the cave walls: rough rock bulging in from both sides, lit along their inner edge
    let shoulder = r.y + r.w * 0.62;
    for side in [-1.0f32, 1.0] {
        let edge = |y: f32| {
            let u = (y - shoulder) / (r.bottom() - shoulder);
            (22.0 + 18.0 * (u * 7.0 + side).sin() + 10.0 * (u * 17.0).sin()) * m
        };
        let x0 = if side < 0.0 { r.x + 2.0 * m } else { r.right() - 2.0 * m };
        let steps = 18;
        for j in 0..steps {
            let (ya, yb) = (shoulder + (r.bottom() - shoulder) * j as f32 / steps as f32, shoulder + (r.bottom() - shoulder) * (j + 1) as f32 / steps as f32);
            let (xa, xb) = (x0 - side * edge(ya), x0 - side * edge(yb));
            let (wa, wb) = (vec2(x0, ya), vec2(x0, yb));
            draw_triangle(wa, vec2(xa, ya), vec2(xb, yb), hex(0x2a2256));
            draw_triangle(wa, vec2(xb, yb), wb, hex(0x2a2256));
            draw_line(xa, ya, xb, yb, 1.6 * m, fade(mix(hex(0x5a4f96), tint, 0.3), 0.8));
        }
    }
    // stalactites hanging from the arch, rock with a lit edge
    for (n, i) in [5usize, 8, 11, 13, 19, 21, 24, 27].iter().enumerate() {
        let (a, b) = (pts[*i - 1], pts[*i + 1]);
        let p = (a + b) / 2.0;
        let len = (40.0 + 40.0 * jewel::hash(330, n as u32)) * m;
        let tip = p + vec2((r.center().x - p.x) * 0.06, len);
        draw_triangle(a, b, tip, hex(0x2f2660));
        draw_triangle(p, b, tip, hex(0x3b3172));
        draw_line(p.x, p.y, tip.x, tip.y, 1.2 * m, fade(tint, 0.5));
        draw_circle(tip.x, tip.y, 1.4 * m, fade(mix(tint, WHITE, 0.5), 0.7));
    }
    // a slow drip from one stalactite into the pool below, with ripples
    let pool = vec2(r.x + 80.0 * m, r.bottom() - 26.0 * m);
    let src = pts[8] + vec2((r.center().x - pts[8].x) * 0.06, 40.0 * m);
    let drip_t = (now / 2.6).fract();
    let fall = (drip_t / 0.35).min(1.0);
    if drip_t < 0.35 {
        let p = src.lerp(vec2(src.x, pool.y), fall * fall);
        draw_circle(p.x, p.y, 2.2 * m, fade(hex(0xd8e8ff), 0.8));
    }
    // the floor and the pool, catching the glow
    let fl = r.bottom() - 52.0 * m;
    quad(vec2(r.right() - 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, fl), vec2(r.right() - 3.0 * m, fl), hex(0x1a1433), hex(0x251d48));
    draw_ellipse(pool.x, pool.y, 48.0 * m, 11.0 * m, 0.0, FRAME);
    draw_ellipse(pool.x, pool.y, 46.0 * m, 9.0 * m, 0.0, hex(0x2c4596));
    draw_ellipse(pool.x + 6.0 * m, pool.y - 1.0 * m, 22.0 * m, 3.0 * m, 0.0, fade(tint, 0.35 * pulse));
    if drip_t >= 0.35 {
        let u = (drip_t - 0.35) / 0.65;
        for (k2, d) in [(0.0, 1.0), (0.25, 0.7)] {
            let uu = (u - k2).max(0.0);
            draw_ellipse_lines(pool.x, pool.y, 40.0 * m * uu, 8.0 * m * uu, 0.0, 1.2 * m, fade(hex(0xd8e8ff), 0.6 * d * (1.0 - uu)));
        }
    }
    // stalagmites on the right floor
    for (dx, h) in [(-50.0, 30.0), (-34.0, 46.0), (-19.0, 22.0)] {
        let b = vec2(r.right() + dx * m, r.bottom() - 6.0 * m);
        draw_triangle(b - vec2(9.0 * m, 0.0), b + vec2(9.0 * m, 0.0), b - vec2(0.0, h * m), hex(0x2c2352));
        draw_line(b.x - 3.0 * m, b.y, b.x, b.y - h * m, 1.0 * m, fade(tint, 0.3));
    }
    // crystal clusters in the walls, twinkling
    for (cx, cy, s, g) in [(0.12f32, 300.0, 1.0, VIOLET), (0.86, 250.0, 0.8, 4), (0.9, 350.0, 0.6, VIOLET), (0.2, 205.0, 0.55, 4)] {
        let c = vec2(r.x + r.w * cx, r.y + cy * m);
        jw.glow(c, 22.0 * m * s, fade(GEMS[g], 0.4));
        for (j, &(ang, l)) in [(-0.5f32, 20.0f32), (0.1, 26.0), (0.6, 16.0)].iter().enumerate() {
            let dir = Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + ang);
            let (tip, side) = (c + dir * l * s * m, dir.perp() * 4.5 * s * m);
            let mid = c + dir * l * s * m * 0.55;
            draw_triangle(c, mid + side, tip, GEMS[g]);
            draw_triangle(c, mid - side, tip, mix(GEMS[g], WHITE, 0.45));
            let tw = (now * 1.4 + j as f32 * 2.0 + cx * 9.0).sin().max(0.0);
            if tw > 0.6 {
                jewel::sparkle(tip, 7.0 * m * (tw - 0.6) * 2.5, 0.0, WHITE);
            }
        }
    }
    // the ledge: a rock shelf with moss and its own glints
    let lw = 112.0 * m;
    draw_ellipse(ledge.x, ledge.y + 20.0 * m, lw + 2.0 * m, 30.0 * m, 0.0, FRAME);
    draw_ellipse(ledge.x, ledge.y + 18.0 * m, lw, 28.0 * m, 0.0, hex(0x3a3366));
    draw_rectangle(ledge.x - lw, ledge.y, lw * 2.0, 18.0 * m, hex(0x3a3366));
    draw_ellipse(ledge.x, ledge.y, lw + 2.0 * m, 22.0 * m, 0.0, FRAME);
    draw_ellipse(ledge.x, ledge.y, lw, 20.0 * m, 0.0, hex(0x6c6596));
    draw_ellipse(ledge.x - 10.0 * m, ledge.y - 3.0 * m, lw * 0.8, 13.0 * m, 0.0, mix(hex(0x7c75a8), tint, 0.25));
    for i in 0..12 {
        let ang = i as f32 / 12.0 * TAU;
        if ang.sin() < 0.1 {
            continue;
        }
        let p = ledge + vec2(ang.cos() * (lw / m - 4.0), ang.sin() * 19.0) * m;
        draw_circle(p.x, p.y, 4.0 * m, hex(0x3f9e86));
        draw_circle(p.x - 1.0 * m, p.y - 1.5 * m, 2.6 * m, hex(0x6fd3b0));
    }
    if !matches!(bud, Bud::Crystal(_)) {
        draw_ellipse(ledge.x, ledge.y - 1.0 * m, 62.0 * m, 11.0 * m, 0.0, hex(0x4a3026));
        draw_ellipse(ledge.x, ledge.y - 2.0 * m, 56.0 * m, 8.0 * m, 0.0, hex(0x6b4636));
    }
    // the nook: breathes, glows; picking another pops it in with sparkles
    let (_, at) = SWITCH.get();
    let su = ((get_time() - at) / 0.32).clamp(0.0, 1.0) as f32;
    let arrive = pop(entry(), 0.45, 0.45).min(pop(su, 0.0, 1.0));
    // in the moment the grown crystal lifts and gives up its magic, then settles back as a baby crystal
    let (lift, give) = t.map_or((0.0, 0.0), |t| {
        let up = ease((t - 1.7) / 0.4) * (1.0 - ease((t - 2.8) / 0.3));
        (up * 26.0, ((t - 1.9) / 0.9).clamp(0.0, 1.0))
    });
    let regrow = t.map_or(1.0, |t| if t < 3.0 { 1.0 } else if t < 3.1 { 1.0 - (t - 3.0) / 0.1 } else { pop(t, 3.1, 0.35) });
    jw.glow(heart - vec2(0.0, lift * m), 110.0 * m * pulse, fade(tint, 0.45));
    if give > 0.0 && give < 1.0 {
        jw.glow(heart - vec2(0.0, lift * m), 60.0 * m, fade(WHITE, 0.6 * (give * std::f32::consts::PI).sin()));
    }
    let h = 160.0 * m * (1.0 + (now * 1.4).sin() * 0.008) * arrive * regrow;
    if h > 1.0 {
        grown(art, bud, stage, ledge + vec2(0.0, -2.0 * m - lift * m), h);
    }
    for (u, c) in [(su, -80.0), (t.map_or(1.0, |t| ((t - 3.05) / 0.6).clamp(0.0, 1.0)), -40.0)] {
        if u > 0.0 && u < 1.0 {
            for i in 0..8 {
                let q = ledge + vec2(0.0, c * m) + Vec2::from_angle(i as f32 * TAU / 8.0) * (40.0 + 50.0 * u) * m;
                jewel::sparkle(q, 7.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
            }
        }
    }
    // spores: glowing motes rising slowly from the moss
    for i in 0..14 {
        let u = (now * 0.04 * (1.0 + jewel::hash(340, i)) + jewel::hash(341, i)) % 1.0;
        let p = vec2(r.x + r.w * (0.12 + 0.76 * jewel::hash(342, i)) + (now * 0.6 + i as f32).sin() * 8.0 * m, r.bottom() - 40.0 * m - u * 300.0 * m);
        let a = (u * std::f32::consts::PI).sin();
        if !inside(&pts, p, 10.0 * m) {
            continue;
        }
        let col = if i % 3 == 0 { tint } else { hex(0x9ff0d8) };
        jw.glow(p, 7.0 * m, fade(col, 0.4 * a));
        draw_circle(p.x, p.y, 1.3 * m, fade(mix(col, WHITE, 0.5), 0.8 * a));
    }
    frame(jw, &pts, VIOLET, m, now);
}

/// One of a grown crystal's three uses, drawn in a locket: her mirror (charge an outfit), the moon forge
/// (starshine) or the charm bench (a satchel charm).
fn use_icon(which: usize, c: Vec2, r: f32, m: f32) {
    match which {
        0 => {
            // a little hand mirror with a ribbon of sparkle
            draw_ellipse(c.x, c.y - r * 0.12, r * 0.36, r * 0.44, 0.0, FRAME);
            draw_ellipse(c.x, c.y - r * 0.12, r * 0.3, r * 0.38, 0.0, hex(0xe9e3ff));
            draw_ellipse(c.x - r * 0.08, c.y - r * 0.22, r * 0.1, r * 0.18, -20.0, fade(WHITE, 0.9));
            draw_line(c.x, c.y + r * 0.3, c.x, c.y + r * 0.62, 3.0 * m, SILVER_PALE);
        }
        1 => {
            // the moon forge: a crucible under a crescent moon
            draw_circle(c.x + r * 0.05, c.y - r * 0.3, r * 0.26, hex(0xfff3c4));
            draw_circle(c.x + r * 0.17, c.y - r * 0.38, r * 0.23, mix(NIGHT_FACE, GEMS[VIOLET], 0.28));
            let b = Rect::new(c.x - r * 0.38, c.y - r * 0.02, r * 0.76, r * 0.5);
            draw_ellipse(b.center().x, b.y + b.h * 0.6, r * 0.4, r * 0.32, 0.0, FRAME);
            draw_ellipse(b.center().x, b.y + b.h * 0.6, r * 0.36, r * 0.28, 0.0, hex(0x5a5280));
            draw_ellipse(b.center().x, b.y + b.h * 0.25, r * 0.34, r * 0.09, 0.0, STARSHINE);
        }
        _ => {
            // a star charm on its jump ring
            draw_circle_lines(c.x, c.y - r * 0.45, r * 0.12, 1.6 * m, SILVER_PALE);
            draw_poly(c.x, c.y + r * 0.05, 5, r * 0.44, -90.0, FRAME);
            draw_poly(c.x, c.y + r * 0.05, 5, r * 0.38, -90.0, GEMS[2]);
            draw_poly(c.x - r * 0.05, c.y, 5, r * 0.15, -90.0, fade(WHITE, 0.7));
        }
    }
}

/// "Use its magic": the crystal hums, its three uses bloom out of it in lockets (her outfit, the moon forge, the
/// charm bench); the forge is chosen, the others fold away, the crystal lifts and gives its magic as a stream of
/// liquid starlight into the forge, which brims and bursts into starshine. The crystal pal settles back as a baby
/// crystal: it isn't used up, only its magic.
fn magic_moment(jw: &Jewels, k: &Mock, r: Rect, t: f32, now: f32) {
    let m = k.m;
    let heart = vec2(r.center().x, r.bottom() - 166.0 * m);
    // the hum: rings pulse out of it
    if t < 1.2 {
        for j in 0..3 {
            let u = ((t - 0.15 * j as f32) / 0.8).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                draw_circle_lines(heart.x, heart.y, 30.0 * m + 90.0 * m * ease(u), 2.0 * m * (1.0 - u), fade(GEMS[VIOLET], 0.8 * (1.0 - u)));
            }
        }
    }
    let spots = [k.p(112.0, 230.0), k.p(195.0, 196.0), k.p(278.0, 230.0)];
    let labels = ["outfit", "moon forge", "charm bench"];
    let forge = spots[1];
    for (i, spot) in spots.iter().enumerate() {
        let t0 = 0.35 + 0.12 * i as f32;
        let s = pop(t, t0, 0.4);
        if s <= 0.0 {
            continue;
        }
        // the chosen one stays; the others fold back into the crystal
        let fold = if i == 1 { 0.0 } else { ease((t - 1.5) / 0.3) };
        if fold >= 1.0 {
            continue;
        }
        let p = heart.lerp(*spot, ease((t - t0) / 0.4) * (1.0 - fold));
        let brim = if i == 1 { ease((t - 2.0) / 0.8) } else { 0.0 };
        let burst = if i == 1 { pop(t, 2.85, 0.25) - ease((t - 3.1) / 0.3) } else { 0.0 };
        let gone = if i == 1 { ease((t - 3.3) / 0.3) } else { 0.0 };
        let rr = 24.0 * m * s * (1.0 - fold) * (1.0 + 0.2 * burst) * (1.0 - gone);
        if rr <= 0.5 {
            continue;
        }
        gem_locket(jw, p, rr, if i == 1 { 2 } else { VIOLET }, i == 1 && t > 1.4, m, now, &|c| use_icon(i, c, rr, m));
        if brim > 0.0 {
            // the forge brims with starlight
            jw.glow(p, rr * 2.2, fade(STARSHINE, 0.5 * brim));
            draw_arc(p.x, p.y, 40, rr + 5.0 * m, -90.0, 2.6 * m, 360.0 * brim, STARSHINE);
        }
        let la = (1.0 - fold) * ease((t - t0 - 0.2) / 0.3) * (1.0 - gone);
        text_a(BODY, labels[i], p.x, p.y + rr + 18.0 * m, 12.0 * m, fade(SV, la), 0.5);
        // the tap that chooses it
        if i == 1 && (1.3..1.7).contains(&t) {
            let u = (t - 1.3) / 0.4;
            draw_circle_lines(p.x, p.y, rr + 4.0 * m + 18.0 * m * u, 2.4 * m * (1.0 - u), fade(WHITE, 1.0 - u));
        }
    }
    // the stream of liquid starlight from the crystal up into the forge
    if (1.9..3.0).contains(&t) {
        let from = heart - vec2(0.0, 26.0 * m);
        for i in 0..26 {
            let u = ((t - 1.9) * 1.6 + i as f32 / 26.0).fract();
            let fade_in = ((t - 1.9) / 0.2).min(1.0) * ((3.0 - t) / 0.2).min(1.0);
            let wob = (u * 9.0 + now * 6.0 + i as f32).sin() * 7.0 * m * (u * std::f32::consts::PI).sin();
            let q = from.lerp(forge, u) + vec2(wob, 0.0);
            draw_circle(q.x, q.y, (2.8 - 1.2 * u) * m, fade(STARSHINE, 0.9 * fade_in));
            if i % 5 == 0 {
                jewel::sparkle(q, 6.0 * m * fade_in, 0.0, fade(WHITE, fade_in));
            }
        }
    }
    // the burst: starshine stars fly out and up, "+12 starshine"
    let bu = (t - 2.9) / 1.1;
    if (0.0..1.0).contains(&bu) {
        for i in 0..12 {
            let ang = i as f32 / 12.0 * TAU + 0.3;
            let q = forge + Vec2::from_angle(ang) * 80.0 * m * ease(bu) - vec2(0.0, 30.0 * m * bu);
            draw_poly(q.x, q.y, 5, 6.0 * m * (1.0 - bu * 0.6), -90.0 + bu * 200.0, fade(STARSHINE, 1.0 - bu));
            jewel::sparkle(q, 6.0 * m * (1.0 - bu), 0.0, fade(WHITE, 1.0 - bu));
        }
        text_a(DECO, "+12 starshine", forge.x, forge.y + (56.0 - 16.0 * bu) * m, 18.0 * m, fade(STARSHINE, (1.0 - bu) * ease(bu * 5.0)), 0.5);
    }
}

// ---- Feed (#399, #435, #436): her tea table in front of her looking glass, at the places' polish.

thread_local! {
    static FPICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static DISHES: [Texture2D; 12] = [
        include_bytes!("../../art/kitchen/pumpkin-soup.png").as_slice(),
        include_bytes!("../../art/kitchen/shortcake.png").as_slice(),
        include_bytes!("../../art/kitchen/pancakes.png").as_slice(),
        include_bytes!("../../art/kitchen/corn-chowder.png").as_slice(),
        include_bytes!("../../art/kitchen/peach-tart.png").as_slice(),
        include_bytes!("../../art/kitchen/omelette.png").as_slice(),
        include_bytes!("../../art/kitchen/kale-salad.png").as_slice(),
        include_bytes!("../../art/kitchen/noodle-bowl.png").as_slice(),
        include_bytes!("../../art/kitchen/mushroom-stew.png").as_slice(),
        include_bytes!("../../art/kitchen/glowcap-jelly.png").as_slice(),
        include_bytes!("../../art/kitchen/punch.png").as_slice(),
        include_bytes!("../../art/kitchen/dragonfruit-bowl.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}
/// The demo pantry's dishes: (name, flavour, stars it fills, how many, her wish, the locket's gem).
const MENU: [(&str, &str, u32, u32, bool, usize); 4] = [
    ("pumpkin soup", "cozy", 2, 1, true, 1),
    ("shortcake", "sweet", 3, 1, false, 0),
    ("pancakes", "sweet", 3, 2, false, 0),
    ("corn chowder", "hearty", 2, 1, false, 2),
];
/// Her heart before the meal: 8 of 10 stars, so the wish dish fills it and she gives a gift.
const LIT: u32 = 8;
/// The satchel item a cozy dish steers her gift to (#436): the teacup twirl.
const GIFT: usize = 6;

/// A dish's art, bottom centre at `c`, `w` wide.
fn dish(i: usize, c: Vec2, w: f32, a: f32) {
    DISHES.with(|t| {
        let t = &t[i];
        let h = w * t.height() / t.width();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// Feed: her looking glass with her cloud above it, her heart of stars between her and the table, the dish you
/// picked set out on a lace-hemmed table with a moon teapot and her cup. The row is the pantry's dishes; the
/// store is the satchel, where her gifts go. `SIGILS_MILK`/`SIGILS_MT` play serving her wish.
#[allow(clippy::needless_range_loop)]
fn feed(jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let t = milk_t();
    let fed = MILKED.get().is_some() && t.is_none();
    let pick = FPICK.get();
    let e = entry();
    crate::screens::plate();
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("tea time", k.p(195.0, 56.0), 26.0 * m, 0.5);

    // her looking glass, and her cloud above it
    let arrive = pop(e, 0.1, 0.5);
    let foot = k.r(104.0, 128.0, 182.0, 290.0);
    let grow = |r: Rect, s: f32| Rect::new(r.center().x - r.w * s / 2.0, r.bottom() - r.h * s, r.w * s, r.h * s);
    if arrive > 0.0 {
        super::parts::mirror(jw, bee, grow(foot, arrive), m, now);
    }
    let wish = MENU.iter().position(|d| d.4).unwrap_or(0);
    let words: [&str; 2] = match t {
        Some(t) if (1.1..2.9).contains(&t) => ["mm!!", "it's perfect!"],
        Some(t) if t >= 2.9 => ["I made you", "something!"],
        Some(_) => ["my wish!", "is that pumpkin soup?"],
        None if fed => ["so cozy...", "thank you!"],
        None if pick == wish => ["my wish!", "is that pumpkin soup?"],
        None => ["I'm wishing for", "pumpkin soup!"],
    };
    if e > 0.5 {
        let say = k.r(92.0, 70.0, 206.0, 60.0);
        super::cloud(&k, say, &words, say.y + 18.0 * m, super::her_face().unwrap_or(k.p(195.0, 230.0)), now);
    }

    // her heart of stars, between her and the table
    let hc = k.p(195.0, 456.0);
    let hm = m * 0.95;
    let lit = match t {
        Some(t) if t >= 4.4 => (10.0 * (1.0 - ((t - 4.4) / 0.5).min(1.0))) as u32,
        Some(t) => LIT + (t >= 2.05) as u32 + (t >= 2.3) as u32,
        None if fed => 0,
        None => LIT,
    };
    let full = t.map_or(0.0, |t| ease((t - 2.4) / 0.3) * (1.0 - ease((t - 4.2) / 0.3)));
    if full > 0.0 {
        jw.glow(hc, 90.0 * m * (1.0 + 0.1 * (now * 6.0).sin()), fade(ROSE, 0.5 * full));
    }
    if e > 0.6 {
        super::parts::star_heart(jw, hc, hm * pop(e, 0.6, 0.4), lit, &|i| t.map_or(0.0, |t| {
            let at = if i == 8 { 2.05 } else if i == 9 { 2.3 } else { 2.45 };
            (1.0 - ((t - at) / 0.25).abs()).max(0.0) + full * 0.4
        }), now);
    }

    // the table: a lace-hemmed cloth on a round top, the moon teapot and her cup
    let tc = k.p(195.0, 546.0);
    let (rx, ry) = (168.0 * m, 30.0 * m);
    draw_ellipse(tc.x, tc.y + 50.0 * m, rx * 0.9, 12.0 * m, 0.0, fade(hex(0x0d0520), 0.5));
    draw_rectangle(tc.x - rx, tc.y, rx * 2.0, 26.0 * m, hex(0x3a2a7a));
    draw_ellipse(tc.x, tc.y + 26.0 * m, rx, 10.0 * m, 0.0, hex(0x3a2a7a));
    for i in 0..34 {
        let u = i as f32 / 33.0;
        let ang = std::f32::consts::PI * (1.0 - u);
        let p = vec2(tc.x + ang.cos() * rx, tc.y + 26.0 * m + ang.sin() * 10.0 * m);
        draw_circle_lines(p.x, p.y + 3.0 * m, 5.0 * m, 1.2 * m, fade(SV, 0.6));
    }
    draw_ellipse(tc.x, tc.y, rx + 1.6 * m, ry + 1.6 * m, 0.0, SILVER_PALE);
    draw_ellipse(tc.x, tc.y, rx, ry, 0.0, hex(0x4a3896));
    draw_ellipse(tc.x, tc.y - 2.0 * m, rx * 0.92, ry * 0.8, 0.0, hex(0x52409f));
    teapot(jw, k.p(70.0, 546.0), m, now);
    teacup(k.p(322.0, 552.0), m, now);
    candle(jw, k.p(268.0, 544.0), m, now);
    // a lace doily for the dish
    let dc = tc + vec2(0.0, 6.0 * m);
    for i in 0..20 {
        let q = dc + Vec2::from_angle(i as f32 * TAU / 20.0) * vec2(62.0, 15.0) * m;
        draw_circle(q.x, q.y, 6.0 * m, fade(hex(0xf6eefc), 0.85));
    }
    draw_ellipse(dc.x, dc.y, 62.0 * m, 15.0 * m, 0.0, hex(0xf6eefc));
    draw_ellipse_lines(dc.x, dc.y, 50.0 * m, 11.0 * m, 0.0, 1.0 * m, fade(hex(0xc9b8ff), 0.8));

    // the picked dish, set out in the middle; it lifts and floats into the glass when served
    let glass_mid = k.p(195.0, 266.0);
    let rest = k.p(195.0, 558.0);
    let (dp, dw, da) = match t {
        Some(t) if t < 0.35 => (rest - vec2(0.0, 10.0 * m * ease(t / 0.35)), 112.0 * m * (1.0 + 0.08 * pop(t, 0.0, 0.35)), 1.0),
        Some(t) if t < 1.15 => {
            let u = ease((t - 0.35) / 0.8);
            let ctrl = k.p(300.0, 380.0);
            let p0 = rest - vec2(0.0, 10.0 * m);
            (p0 * (1.0 - u) * (1.0 - u) + ctrl * 2.0 * u * (1.0 - u) + glass_mid * u * u, 112.0 * m * (1.0 - 0.6 * u), 1.0 - ease((t - 1.0) / 0.15))
        }
        Some(_) => (rest, 0.0, 0.0),
        None if fed && pick == wish => (rest, 0.0, 0.0),
        None => (rest, 112.0 * m * pop(e, 0.7, 0.4), 1.0),
    };
    if da > 0.0 && dw > 0.0 {
        if t.is_some() {
            jw.glow(dp - vec2(0.0, dw * 0.3), dw, fade(hex(0xfff2b0), 0.5));
        }
        dish(pick, dp, dw, da);
        // steam curling up off it
        for i in 0..3 {
            let u = (now * 0.4 + i as f32 / 3.0).fract();
            let p = dp + vec2((i as f32 - 1.0) * 18.0 * m + (u * 8.0 + i as f32).sin() * 5.0 * m, -dw * 0.45 - u * 40.0 * m);
            draw_circle(p.x, p.y, (4.0 + 4.0 * u) * m, fade(WHITE, 0.18 * (1.0 - u) * da));
        }
    }
    let (name, _, stars, _, _, _) = MENU[pick];
    // the stars this dish would light glow faintly in her heart, so you can see what it's worth
    if t.is_none() && !fed && e > 1.0 {
        for i in lit..(lit + stars).min(10) {
            let q = super::parts::star_heart_at(hc, i as usize, hm);
            let tw = 0.5 + 0.5 * (now * 3.0 + i as f32).sin();
            jw.glow(q, 12.0 * m, fade(hex(0xffd6e6), 0.35 * tw));
            jewel::sparkle(q, 7.0 * m * (0.6 + 0.4 * tw), 0.0, fade(hex(0xffd6e6), 0.35 + 0.3 * tw));
        }
    }

    // the picker: the pantry's dishes, then the way to the kitchen
    for i in 0..5 {
        let g = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if g <= 0.0 {
            continue;
        }
        let c = k.p(46.0 + i as f32 * 74.0, 648.0);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * g;
        if i < MENU.len() {
            let (name, _, _, n, w, gem) = MENU[i];
            let n = if fed && i == wish { 0 } else { n };
            let tap = gem_locket(jw, c, r, gem, chosen, m, now, &|c| dish(i, c + vec2(0.0, r * 0.5), r * 1.55, if n == 0 { 0.35 } else { 1.0 }));
            let bc = c + vec2(r * 0.74, r * 0.66);
            draw_circle(bc.x, bc.y, 9.0 * m, FRAME);
            draw_circle(bc.x, bc.y, 8.0 * m, GOLD_BADGE);
            text_in(BODY, &n.to_string(), bc.x, bc.y + 4.0 * m, 11.0 * m, hex(0x2a1a5a));
            if w && n > 0 {
                let hp = c + vec2(r * 0.72, -r * 0.72);
                jw.glow(hp, 14.0 * m, fade(ROSE, 0.6));
                heart(hp, 6.5 * m * (1.0 + 0.08 * (now * 3.0).sin()), hex(0xff8fbb));
            }
            text_a(BODY, name, c.x, c.y + r + 22.0 * m, 12.5 * m, if chosen { SV } else { LBL }, 0.5);
            if t.is_none() && tap && i != pick {
                FPICK.set(i);
            }
        } else {
            locket(jw, c, r, m, 0.8, None, false);
            cook_pot(c, r, m, now);
            text_a(BODY, "kitchen", c.x, c.y + r + 22.0 * m, 12.5 * m, LBL, 0.5);
        }
    }

    // the ribbon and the satchel, where her gifts go
    let rib = k.r(28.0, 736.0, 236.0, 52.0);
    let rise = (1.0 - ease((e - 1.0) / 0.35)) * 40.0 * m;
    if t.is_none() && !(fed && pick == wish) && e > 1.0 {
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), &format!("serve {name}"), 15.0, m, now, true);
        if tapped(rib) && pick == wish {
            MILKED.set(Some(get_time()));
        }
    }
    let sat = k.p(330.0, 762.0);
    if e > 1.1 {
        let landed = t.map_or(if fed { 2 } else { 0 }, |t| (t >= 4.0) as u32 + (t >= 4.2) as u32);
        let gulp = t.map_or(0.0, |t| [4.0f32, 4.2].iter().map(|&l| (1.0 - ((t - l) / 0.18).abs()).max(0.0)).fold(0.0, f32::max));
        let r = (26.0 + 5.0 * gulp) * m;
        gem_locket(jw, sat, r, 0, t.is_some_and(|t| t > 3.0), m, now, &|c| satchel_pouch(c, r, m));
        text_a(BODY, &format!("satchel · {}", 3 + landed), sat.x, sat.y + r + 22.0 * m, 13.0 * m, LBL, 0.5);
    }
    if let Some(t) = t {
        serve_moment(jw, &k, glass_mid, hc, hm, sat, t, now);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}

const GOLD_BADGE: Color = hex(0xffd85c);

/// The moment after she eats: a ripple on the glass, hearts round her, two gold sparks that light her last two
/// stars; a full heart blazes, and two teacup twirls come out of the glass, twirl, and fly into the satchel. Then
/// the heart empties with a sweep, ready to fill again.
#[allow(clippy::too_many_arguments)]
fn serve_moment(jw: &Jewels, k: &Mock, glass: Vec2, hc: Vec2, hm: f32, sat: Vec2, t: f32, now: f32) {
    let m = k.m;
    // the ripple where the dish passes into the glass
    let ru = (t - 1.0) / 0.6;
    if (0.0..1.0).contains(&ru) {
        for j in 0..2 {
            let u = (ru - 0.25 * j as f32).max(0.0);
            draw_ellipse_lines(glass.x, glass.y, 50.0 * m * ease(u), 36.0 * m * ease(u), 0.0, 2.0 * m * (1.0 - u), fade(WHITE, 0.7 * (1.0 - u)));
        }
    }
    // hearts rising round her
    if (1.15..2.4).contains(&t) {
        let u = (t - 1.15) / 1.25;
        for i in 0..6 {
            let ang = -2.6 + i as f32 * 0.44;
            let q = glass - vec2(0.0, 40.0 * m) + Vec2::from_angle(ang) * (40.0 + 70.0 * ease(u)) * m;
            heart(q, (7.0 - 2.0 * u) * m, fade(hex(0xff8fbb), 1.0 - u));
        }
    }
    // two gold sparks from the glass down to her last two stars
    for (j, i) in [8usize, 9].iter().enumerate() {
        let t0 = 1.6 + 0.25 * j as f32;
        let u = (t - t0) / 0.45;
        if (0.0..1.0).contains(&u) {
            let from = glass + vec2(0.0, 120.0 * m);
            let to = super::parts::star_heart_at(hc, *i, hm);
            let p = from.lerp(to, ease(u)) + vec2((u * std::f32::consts::PI).sin() * 30.0 * m * if j == 0 { 1.0 } else { -1.0 }, 0.0);
            jw.glow(p, 16.0 * m, fade(GEMS[2], 0.8));
            jewel::sparkle(p, 10.0 * m, now * 200.0, WHITE);
        }
    }
    // the full heart blazes: a ring bursts off it
    let fu = (t - 2.4) / 0.8;
    if (0.0..1.0).contains(&fu) {
        draw_circle_lines(hc.x, hc.y, (40.0 + 60.0 * ease(fu)) * m, 2.5 * m * (1.0 - fu), fade(hex(0xffd6e6), 1.0 - fu));
        for i in 0..12 {
            let q = hc + Vec2::from_angle(i as f32 * TAU / 12.0) * (44.0 + 50.0 * ease(fu)) * m;
            jewel::sparkle(q, 8.0 * m * (1.0 - fu), 0.0, fade(WHITE, 1.0 - fu));
        }
    }
    // her gift: two teacup twirls come out of the glass, twirl, and fly into the satchel
    for j in 0..2 {
        let t0 = 3.1 + 0.2 * j as f32;
        if t < t0 {
            continue;
        }
        let land = 4.0 + 0.2 * j as f32;
        let start = glass + vec2((j as f32 - 0.5) * 50.0 * m, 20.0 * m);
        let s = pop(t, t0, 0.4);
        let fu = ((t - (t0 + 0.45)) / (land - t0 - 0.45)).clamp(0.0, 1.0);
        if t < land {
            let ctrl = k.p(360.0, 420.0);
            let e = ease(fu);
            let p = start * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + sat * e * e;
            let r = 20.0 * m * s * (1.0 - 0.4 * e);
            jw.glow(p, r * 2.2, fade(hex(0xfff2b0), 0.6));
            jw.item(GIFT, p, r, now);
            for i in 0..2 {
                let q = p + Vec2::from_angle(now * 4.0 + i as f32 * std::f32::consts::PI) * r * 1.4;
                jewel::sparkle(q, 6.0 * m, 0.0, fade(WHITE, 0.9));
            }
        }
        let lu = (t - land) / 0.7;
        if (0.0..1.0).contains(&lu) {
            for i in 0..10 {
                let q = sat + Vec2::from_angle(i as f32 * TAU / 10.0 + j as f32) * (26.0 + 30.0 * ease(lu)) * m;
                jewel::sparkle(q, 6.0 * m * (1.0 - lu), now * 120.0, fade(WHITE, 1.0 - lu));
            }
        }
    }
    let tu = (t - 4.0) / 1.0;
    if (0.0..1.0).contains(&tu) {
        text_a(BODY, "+2 teacup twirl", sat.x - 30.0 * m, sat.y - (40.0 + 30.0 * tu) * m, 15.0 * m, fade(hex(0xfff2b0), (1.0 - tu) * ease(tu * 5.0)), 0.5);
    }
    // the heart empties with a spark running round it
    if (4.4..4.9).contains(&t) {
        let i = (10.0 * (1.0 - (t - 4.4) / 0.5)) as usize;
        jewel::sparkle(super::parts::star_heart_at(hc, i.min(9), hm), 12.0 * m, now * 200.0, WHITE);
    }
}

/// The moon teapot: a round silver-lavender pot with a crescent on its belly, steam from the spout.
fn teapot(jw: &Jewels, c: Vec2, m: f32, now: f32) {
    jw.glow(c, 30.0 * m, fade(LAVENDER, 0.25));
    draw_ellipse(c.x, c.y + 18.0 * m, 22.0 * m, 4.0 * m, 0.0, fade(BLACK, 0.25));
    // spout and handle
    draw_triangle(c + vec2(14.0, 2.0) * m, c + vec2(14.0, 10.0) * m, c + vec2(32.0, -10.0) * m, FRAME);
    draw_triangle(c + vec2(15.0, 3.0) * m, c + vec2(15.0, 8.0) * m, c + vec2(30.0, -9.0) * m, hex(0xd9d0f4));
    draw_circle_lines(c.x - 20.0 * m, c.y, 9.0 * m, 3.4 * m, FRAME);
    draw_circle_lines(c.x - 20.0 * m, c.y, 9.0 * m, 2.0 * m, hex(0xd9d0f4));
    draw_ellipse(c.x, c.y + 2.0 * m, 21.0 * m, 18.0 * m, 0.0, FRAME);
    draw_ellipse(c.x, c.y + 2.0 * m, 19.5 * m, 16.5 * m, 0.0, hex(0xd9d0f4));
    draw_ellipse(c.x - 6.0 * m, c.y - 4.0 * m, 7.0 * m, 5.0 * m, -20.0, fade(WHITE, 0.7));
    draw_circle(c.x + 3.0 * m, c.y + 5.0 * m, 6.0 * m, hex(0xffe9a8));
    draw_circle(c.x + 6.0 * m, c.y + 3.0 * m, 5.2 * m, hex(0xd9d0f4));
    draw_ellipse(c.x, c.y - 14.0 * m, 11.0 * m, 4.0 * m, 0.0, FRAME);
    draw_ellipse(c.x, c.y - 14.0 * m, 9.5 * m, 3.0 * m, 0.0, hex(0xb9aee6));
    draw_circle(c.x, c.y - 19.0 * m, 3.2 * m, GEMS[5]);
    for i in 0..2 {
        let u = (now * 0.45 + i as f32 * 0.5).fract();
        let p = c + vec2(32.0 * m + (u * 7.0).sin() * 3.0 * m, -12.0 * m - u * 26.0 * m);
        draw_circle(p.x, p.y, (2.5 + 3.0 * u) * m, fade(WHITE, 0.2 * (1.0 - u)));
    }
}

/// Her cup on its saucer, a curl of steam over it.
fn teacup(c: Vec2, m: f32, now: f32) {
    draw_ellipse(c.x, c.y + 8.0 * m, 20.0 * m, 5.0 * m, 0.0, FRAME);
    draw_ellipse(c.x, c.y + 8.0 * m, 18.5 * m, 4.0 * m, 0.0, hex(0xf6eefc));
    draw_circle_lines(c.x + 13.0 * m, c.y - 4.0 * m, 5.0 * m, 3.0 * m, FRAME);
    draw_circle_lines(c.x + 13.0 * m, c.y - 4.0 * m, 5.0 * m, 1.6 * m, hex(0xf6eefc));
    let cup = [vec2(c.x - 12.0 * m, c.y - 12.0 * m), vec2(c.x + 12.0 * m, c.y - 12.0 * m), vec2(c.x + 8.0 * m, c.y + 5.0 * m), vec2(c.x - 8.0 * m, c.y + 5.0 * m)];
    let big = |p: Vec2| p + (p - c).normalize_or_zero() * 1.6 * m;
    draw_triangle(big(cup[0]), big(cup[1]), big(cup[2]), FRAME);
    draw_triangle(big(cup[0]), big(cup[2]), big(cup[3]), FRAME);
    draw_triangle(cup[0], cup[1], cup[2], hex(0xf6eefc));
    draw_triangle(cup[0], cup[2], cup[3], hex(0xf6eefc));
    draw_ellipse(c.x, c.y - 12.0 * m, 12.0 * m, 3.0 * m, 0.0, hex(0xd99a6a));
    heart(c + vec2(0.0, -2.0 * m), 3.4 * m, hex(0xff8fbb));
    for i in 0..2 {
        let u = (now * 0.4 + i as f32 * 0.5).fract();
        let p = c + vec2((u * 7.0 + i as f32).sin() * 4.0 * m, -18.0 * m - u * 24.0 * m);
        draw_circle(p.x, p.y, (2.5 + 3.0 * u) * m, fade(WHITE, 0.2 * (1.0 - u)));
    }
}

/// A little candle in a star holder, its flame flickering, a warm pool on the cloth.
fn candle(jw: &Jewels, c: Vec2, m: f32, now: f32) {
    let flick = 0.85 + 0.1 * (now * 9.0).sin() * (now * 5.3).cos() + 0.05 * (now * 13.0).sin();
    draw_ellipse(c.x, c.y + 4.0 * m, 34.0 * m * flick, 8.0 * m, 0.0, fade(hex(0xffd98a), 0.12));
    jw.glow(c - vec2(0.0, 24.0 * m), 30.0 * m * flick, fade(hex(0xffd98a), 0.45));
    draw_poly(c.x, c.y, 5, 9.0 * m, -90.0, FRAME);
    draw_poly(c.x, c.y, 5, 7.5 * m, -90.0, hex(0xffd85c));
    draw_rectangle(c.x - 4.5 * m, c.y - 20.0 * m, 9.0 * m, 18.0 * m, FRAME);
    draw_rectangle(c.x - 3.5 * m, c.y - 19.0 * m, 7.0 * m, 17.0 * m, hex(0xfdf3e0));
    draw_ellipse(c.x, c.y - 27.0 * m, 3.2 * m * flick, 6.0 * m * flick, 0.0, hex(0xff9a3c));
    draw_ellipse(c.x, c.y - 26.0 * m, 1.8 * m, 3.5 * m * flick, 0.0, hex(0xfff6c8));
}

/// The satchel: a little velvet pouch with a gold drawstring and a star clasp.
fn satchel_pouch(c: Vec2, r: f32, m: f32) {
    let b = c + vec2(0.0, r * 0.12);
    draw_ellipse(b.x, b.y, r * 0.52, r * 0.44, 0.0, FRAME);
    draw_ellipse(b.x, b.y, r * 0.48, r * 0.4, 0.0, hex(0xc93a76));
    draw_ellipse(b.x - r * 0.16, b.y - r * 0.1, r * 0.16, r * 0.1, -20.0, fade(hex(0xff8fbb), 0.8));
    draw_triangle(b + vec2(-r * 0.3, -r * 0.3), b + vec2(r * 0.3, -r * 0.3), b + vec2(0.0, -r * 0.62), hex(0xc93a76));
    draw_line(b.x - r * 0.32, b.y - r * 0.3, b.x + r * 0.32, b.y - r * 0.3, 2.0 * m, hex(0xffd85c));
    draw_poly(b.x, b.y + r * 0.05, 5, r * 0.14, -90.0, hex(0xffd85c));
}

/// The way to the kitchen at the end of the row: a little cook pot with steam.
fn cook_pot(c: Vec2, r: f32, m: f32, now: f32) {
    let b = c + vec2(0.0, r * 0.15);
    draw_rectangle(b.x - r * 0.42, b.y - r * 0.22, r * 0.84, r * 0.45, FRAME);
    draw_rectangle(b.x - r * 0.38, b.y - r * 0.18, r * 0.76, r * 0.38, hex(0x8a84b0));
    draw_ellipse(b.x, b.y - r * 0.2, r * 0.46, r * 0.1, 0.0, hex(0xb9b3dc));
    draw_line(b.x - r * 0.56, b.y - r * 0.1, b.x - r * 0.42, b.y - r * 0.1, 2.0 * m, FRAME);
    draw_line(b.x + r * 0.42, b.y - r * 0.1, b.x + r * 0.56, b.y - r * 0.1, 2.0 * m, FRAME);
    for i in 0..2 {
        let u = (now * 0.5 + i as f32 * 0.5).fract();
        let p = b + vec2((i as f32 - 0.5) * r * 0.4 + (u * 6.0).sin() * 2.0 * m, -r * 0.3 - u * r * 0.5);
        draw_circle(p.x, p.y, (1.5 + 2.0 * u) * m, fade(WHITE, 0.4 * (1.0 - u)));
    }
}

/// An empty ingredient slot.
const NONE: u8 = 255;
/// Ingredients by index: plants first (green mana grows them), then barn produce (sun mana).
const INGR: [&str; 9] = ["pumpkin", "strawberry", "corn", "peach", "blueberry", "tomato", "egg", "milk", "honey"];
/// What the demo pantry holds to cook with: (ingredient, how many).
const LARDER: [(u8, u32); 5] = [(0, 3), (1, 2), (6, 4), (7, 2), (8, 1)];
/// The demo recipes: (name, ingredients sorted, dish art, flavour, soup colour, flavour gem, found yet).
#[allow(clippy::type_complexity)]
const RECIPES: [(&str, [u8; 3], usize, &str, Color, usize, bool); 6] = [
    ("pumpkin soup", [0, 7, NONE], 0, "cozy", hex(0xffa45c), 1, true),
    ("shortcake", [1, 6, 7], 1, "sweet", hex(0xffc4d8), 0, false),
    ("pancakes", [4, 6, 7], 2, "sweet", hex(0xf2c27a), 0, true),
    ("corn chowder", [2, 7, NONE], 3, "hearty", hex(0xffd85c), 2, true),
    ("honey peach tart", [3, 6, 8], 4, "sweet", hex(0xffb88a), 0, true),
    ("tomato omelette", [5, 6, NONE], 5, "hearty", hex(0xffd46a), 2, false),
];

/// An ingredient centred on `c`, about `w` wide. Plants are drawn in code until the asset bot's harvest icons
/// (batch 8) are picked; egg, milk and honey are its barn art.
fn ingredient(i: u8, c: Vec2, w: f32, a: f32) {
    let ol = fade(FRAME, a);
    let fruit = |c: Vec2, r: f32, col: Color| {
        draw_circle(c.x, c.y, r + 1.5, ol);
        draw_circle(c.x, c.y, r, fade(col, a));
        draw_circle(c.x - r * 0.35, c.y - r * 0.35, r * 0.22, fade(WHITE, 0.55 * a));
    };
    let sepals = |c: Vec2, r: f32| {
        draw_poly(c.x, c.y, 5, r + 1.2, -90.0, ol);
        draw_poly(c.x, c.y, 5, r, -90.0, fade(hex(0x5fbf6a), a));
    };
    match i {
        0 => harvest(c, w * 0.9, a, 0.0),
        1 => {
            let r = w * 0.26;
            let berry = |grow: f32, col: Color| {
                for s in [-1.0, 1.0] {
                    draw_circle(c.x + s * r * 0.55, c.y - r * 0.2, r + grow, col);
                }
                draw_triangle(c + vec2(-r * 1.5 - grow, 0.0), c + vec2(r * 1.5 + grow, 0.0), c + vec2(0.0, r * 1.9 + grow * 1.4), col);
            };
            berry(1.5, ol);
            berry(0.0, fade(hex(0xff5c7a), a));
            for (dx, dy) in [(-0.6, 0.1), (0.5, 0.0), (0.0, 0.6), (-0.2, 1.1), (0.35, 0.95), (0.9, 0.45), (-0.9, 0.5)] {
                draw_circle(c.x + dx * r, c.y + dy * r, r * 0.08, fade(hex(0xffe9a8), a));
            }
            draw_circle(c.x - r * 0.7, c.y - r * 0.5, r * 0.2, fade(WHITE, 0.5 * a));
            sepals(c - vec2(0.0, r * 1.05), r * 0.6);
        }
        2 => {
            for s in [-1.0f32, 1.0] {
                draw_ellipse(c.x + s * w * 0.14, c.y + w * 0.12, w * 0.1 + 1.2, w * 0.36 + 1.2, s * 18.0, ol);
                draw_ellipse(c.x + s * w * 0.14, c.y + w * 0.12, w * 0.1, w * 0.36, s * 18.0, fade(hex(0x6fbf6a), a));
            }
            draw_ellipse(c.x, c.y - w * 0.04, w * 0.17 + 1.5, w * 0.4 + 1.5, 0.0, ol);
            draw_ellipse(c.x, c.y - w * 0.04, w * 0.17, w * 0.4, 0.0, fade(hex(0xffd85c), a));
            for j in 0..6 {
                for s in [-1.0, 0.0, 1.0] {
                    draw_circle(c.x + s * w * 0.07, c.y - w * 0.3 + j as f32 * w * 0.1, w * 0.025, fade(hex(0xe8a83a), a));
                }
            }
        }
        3 => {
            fruit(c, w * 0.38, hex(0xffb38a));
            draw_arc(c.x + w * 0.1, c.y, 16, w * 0.3, 200.0, 1.4, 70.0, fade(hex(0xe0806a), a));
            draw_ellipse(c.x + w * 0.12, c.y - w * 0.4, w * 0.14, w * 0.07, -25.0, fade(LEAF, a));
        }
        4 => {
            for (dx, dy) in [(-0.17, 0.1), (0.17, 0.1), (0.0, -0.17)] {
                let q = c + vec2(dx, dy) * w;
                fruit(q, w * 0.2, hex(0x6a7cff));
                draw_poly(q.x, q.y - w * 0.12, 5, w * 0.05, -90.0, fade(hex(0x3a3a8a), a));
            }
        }
        5 => {
            fruit(c, w * 0.38, hex(0xff5c5c));
            sepals(c - vec2(0.0, w * 0.34), w * 0.14);
        }
        _ => PRODUCE.with(|t| {
            let t = &t[(i - 6) as usize];
            let h = w * t.height() / t.width();
            draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        }),
    }
}

/// Setting a pot on burner 1: the row becomes the pantry's ingredients, the three slots under the arch fill as you
/// pick, and what they'd make floats in the steam over the pot: the dish's ghost if you know it, a "?" if it's new.
/// Cooking drops them in one by one, a pinch of amber mana flies from the header into the oven and lights it, her
/// thread takes up the ladle, and a new recipe pops out of the "?" and flies into the recipe book.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::needless_range_loop)]
fn set_pot(jw: &Jewels, k: &Mock, big: Rect, bee: &bumbleina::Rig, e: f32, back: Vec2, now: f32) -> Option<Event> {
    let m = k.m;
    if let Ok(v) = std::env::var("SIGILS_KSEL") {
        let mut sel = [NONE; 3];
        for (j, n) in v.split(',').filter_map(|n| n.parse().ok()).take(3).enumerate() {
            sel[j] = n;
        }
        KSEL.set(sel);
    }
    let mut sel = KSEL.get();
    let t = milk_t();
    let cooking = MILKED.get().is_some() || t.is_some();
    let after = cooking && t.is_none();
    let mut key: Vec<u8> = sel.iter().copied().filter(|&i| i != NONE).collect();
    let n = key.len();
    key.sort();
    key.resize(3, NONE);
    let found = RECIPES.iter().find(|r| r.1[..] == key[..]);
    let new = found.is_some_and(|r| !r.6);
    let mins = if n == 3 { 20 } else { 10 };
    let drop = |j: usize| 0.15 + 0.32 * j as f32;
    let splash = |j: usize| drop(j) + 0.55;
    let tin = t.unwrap_or(if cooking { 9.0 } else { -1.0 });
    let soup = found.map_or(hex(0xffd6a0), |r| r.4);
    let pot = (tin >= splash(0)).then_some((0, mins, soup));
    let heat = 0.25 + 0.75 * ease((tin - 1.75) / 0.25);
    hearth(jw, k, big, bee, pot, heat, None, now);
    let pc = pot_at(big, m);
    let gc = pc - vec2(0.0, 80.0 * m);
    let oven = vec2(big.center().x, big.bottom() - 50.0 * m);

    // what the slots would make, floating in the steam over the pot
    if let (Some(r), true) = (found, n >= 2) {
        let fade_out = if new { 1.0 } else { 1.0 - ease(tin / 0.4) };
        let born = if new { pop(tin, 2.4, 0.35) } else { 0.0 };
        let gone = 1.0 - ease((tin - 3.1) / 0.2);
        let bob = (now * 1.6).sin() * 3.0 * m;
        if !after && fade_out > 0.0 && tin < 2.45 {
            jw.glow(gc, 46.0 * m, fade(if new { hex(0xffd6e6) } else { WHITE }, 0.35 * fade_out));
            if new {
                let s = 1.0 + 0.4 * ease((tin - 2.2) / 0.25);
                text_a(BODY, "?", gc.x, gc.y + 11.0 * m + bob, 34.0 * m * s, fade(hex(0xfff2b0), fade_out * (1.0 - ease((tin - 2.3) / 0.15))), 0.5);
                for i in 0..3 {
                    let q = gc + Vec2::from_angle(now * 1.3 + i as f32 * TAU / 3.0) * 24.0 * m;
                    jewel::sparkle(q, 6.0 * m, 0.0, fade(WHITE, fade_out * (0.5 + 0.5 * (now * 3.0 + i as f32).sin())));
                }
            } else {
                dish(r.2, gc + vec2(0.0, 22.0 * m + bob), 60.0 * m, 0.5 * fade_out);
            }
        }
        if born > 0.0 && gone > 0.0 {
            jw.glow(gc, 60.0 * m * born, fade(hex(0xfff2b0), 0.6 * gone));
            dish(r.2, gc + vec2(0.0, 24.0 * m), 66.0 * m * born, gone);
            let u = (tin - 2.4) / 0.6;
            if (0.0..1.0).contains(&u) {
                for i in 0..10 {
                    let q = gc + Vec2::from_angle(i as f32 * TAU / 10.0) * (20.0 + 46.0 * ease(u)) * m;
                    jewel::sparkle(q, 8.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
                }
            }
        }
    }

    // the three slots under the arch, or the burner's plaque once it's cooking
    if after {
        if let Some(r) = found {
            plaque(big, r.0, &format!("ready in {mins} min"), 1.0, m, now);
        }
    } else if e > 0.9 {
        for j in 0..3 {
            let c = k.p(131.0 + 64.0 * j as f32, 562.0);
            let r = 21.0 * m;
            if j > 0 {
                text_a(BODY, "+", c.x - 32.0 * m, c.y + 6.0 * m, 18.0 * m, LBL, 0.5);
            }
            let full = sel[j] != NONE && tin < drop(j);
            if full {
                jw.glow(c, r * 1.8, fade(GEMS[AMBER], 0.25));
                draw_circle(c.x, c.y, r + 2.0 * m, FRAME);
                draw_circle(c.x, c.y, r, NIGHT_FACE);
                draw_circle_lines(c.x, c.y, r, 1.6 * m, GEMS[AMBER]);
                ingredient(sel[j], c, r * 1.35, 1.0);
                if t.is_none() && tapped(round_hit(c, r)) {
                    sel[j] = NONE;
                    KSEL.set(sel);
                }
            } else {
                for d in 0..12 {
                    draw_arc(c.x, c.y, 6, r, d as f32 * 30.0, 1.3 * m, 16.0, fade(LBL, 0.55));
                }
            }
        }
        if t.is_none() {
            let line = match (n, found) {
                (0 | 1, _) => "pick 2 or 3 to cook".to_string(),
                (_, Some(r)) if r.6 => format!("{} · {mins} min", r.0),
                (_, Some(_)) => format!("a new recipe? · {mins} min"),
                _ => "that mix won't cook".to_string(),
            };
            text_a(BODY, &line, k.p(195.0, 0.0).x, k.p(0.0, 604.0).y, 13.0 * m, LBL, 0.5);
        }
    }

    // the row: the pantry's ingredients
    let mut used = [0u32; 9];
    for &i in sel.iter().filter(|&&i| i != NONE) {
        used[i as usize] += 1;
    }
    for (i, &(ing, have)) in LARDER.iter().enumerate() {
        let g = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if g <= 0.0 {
            continue;
        }
        let c = k.p(46.0 + i as f32 * 74.0, 648.0);
        let in_pot = used[ing as usize];
        let left = have - in_pot.min(have);
        let r = if in_pot > 0 && !after { 29.0 } else { 25.0 } * m * g;
        let gem = if ing < 6 { GREEN } else { SUN };
        let tap = gem_locket(jw, c, r, gem, in_pot > 0 && !after, m, now, &|c| ingredient(ing, c, r * 1.05, if left == 0 { 0.35 } else { 1.0 }));
        let bc = c + vec2(r * 0.74, r * 0.66);
        draw_circle(bc.x, bc.y, 9.0 * m, FRAME);
        draw_circle(bc.x, bc.y, 8.0 * m, GOLD_BADGE);
        text_in(BODY, &left.to_string(), bc.x, bc.y + 4.0 * m, 11.0 * m, hex(0x2a1a5a));
        text_a(BODY, INGR[ing as usize], c.x, c.y + r + 22.0 * m, 12.5 * m, if in_pot > 0 { SV } else { LBL }, 0.5);
        if tap && !cooking && left > 0 {
            if let Some(j) = sel.iter().position(|&x| x == NONE) {
                sel[j] = ing;
                KSEL.set(sel);
            }
        }
    }

    // cook; the recipe book sits where the pantry was, so a known recipe is one tap away
    let rib = k.r(28.0, 736.0, 236.0, 52.0);
    if !cooking && found.is_some() && n >= 2 && e > 1.0 {
        let rise = (1.0 - ease((e - 1.0) / 0.35)) * 40.0 * m;
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), &format!("cook · {mins} min"), 17.0, m, now, true);
        if tapped(rib) {
            MILKED.set(Some(get_time()));
        }
    }
    let book = k.p(330.0, 762.0);
    let gulp = (1.0 - ((tin - 3.9) / 0.18).abs()).max(0.0);
    if e > 1.1 {
        let br = (26.0 + 5.0 * gulp) * m;
        gem_locket(jw, book, br, AMBER, false, m, now, &|_| {});
        recipe_book(jw, book, br * 0.8, m, now);
        let known = RECIPES.iter().filter(|r| r.6).count() + usize::from(new && tin >= 3.9);
        text_a(BODY, &format!("recipes · {known}"), book.x, book.y + br + 22.0 * m, 13.0 * m, LBL, 0.5);
    }

    if let Some(t) = t {
        // each ingredient leaves its slot, arcs up and splashes into the pot
        for j in 0..3 {
            if sel[j] == NONE {
                continue;
            }
            let from = k.p(131.0 + 64.0 * j as f32, 562.0);
            let to = pc - vec2(0.0, 2.0 * m);
            let u = (t - drop(j)) / 0.55;
            if (0.0..1.0).contains(&u) {
                let ctrl = from.lerp(to, 0.5) - vec2(0.0, 150.0 * m);
                let p = from.lerp(ctrl, u).lerp(ctrl.lerp(to, u), u);
                ingredient(sel[j], p, 28.0 * m * (1.0 - 0.35 * u), 1.0);
                jewel::sparkle(p + vec2(12.0 * m, -10.0 * m), 6.0 * m, now * 90.0, WHITE);
            }
            let s = (t - splash(j)) / 0.45;
            if (0.0..1.0).contains(&s) {
                draw_ellipse_lines(to.x, to.y, (14.0 + 30.0 * s) * m, (4.0 + 6.0 * s) * m, 0.0, 1.6 * m, fade(WHITE, 1.0 - s));
                for d in 0..6 {
                    let ang = -std::f32::consts::PI * (0.15 + 0.7 * d as f32 / 5.0);
                    let q = to + Vec2::from_angle(ang) * 26.0 * m * s + vec2(0.0, 30.0 * m * s * s);
                    draw_circle(q.x, q.y, 3.0 * m * (1.0 - s), fade(soup, 1.0 - s));
                }
            }
        }
        // a pinch of amber mana flies from the header into the oven, and the fire catches
        let u = (t - 1.2) / 0.55;
        if (0.0..1.0).contains(&u) {
            let from = k.p(326.0, 45.0);
            let ctrl = k.p(372.0, 260.0);
            let p = from.lerp(ctrl, ease(u)).lerp(ctrl.lerp(oven, ease(u)), ease(u));
            mana_rune(jw, p, 11.0 * m, AMBER, now);
            for i in 1..6 {
                let v = (ease(u) - i as f32 * 0.04).max(0.0);
                let q = from.lerp(ctrl, v).lerp(ctrl.lerp(oven, v), v);
                jewel::sparkle(q, 6.0 * m * (1.0 - i as f32 / 6.0), 0.0, fade(GEMS[AMBER], 1.0 - i as f32 / 6.0));
            }
        }
        let f = (t - 1.75) / 0.6;
        if (0.0..1.0).contains(&f) {
            jw.glow(oven, (40.0 + 80.0 * f) * m, fade(FIRE, 0.7 * (1.0 - f)));
            for i in 0..12 {
                let q = oven + Vec2::from_angle(i as f32 * TAU / 12.0) * (30.0 + 40.0 * ease(f)) * m;
                jewel::sparkle(q, 7.0 * m * (1.0 - f), 0.0, fade(hex(0xfff2b0), 1.0 - f));
            }
        }
        if new {
            if (2.35..3.7).contains(&t) {
                let say = k.r(96.0, 146.0, 140.0, 56.0);
                let toward = vec2(big.right() - 60.0 * m, big.y + big.w * 0.62 - 30.0 * m);
                super::cloud(k, say, &["ooh! a new", "recipe!"], say.y + 14.0 * m, toward, now);
            }
            // its page flies into the book
            let u = (t - 3.1) / 0.8;
            if (0.0..1.0).contains(&u) {
                let ctrl = vec2(k.p(372.0, 0.0).x, gc.y + 120.0 * m);
                let p = gc.lerp(ctrl, ease(u)).lerp(ctrl.lerp(book, ease(u)), ease(u));
                let s = 1.0 - 0.55 * ease(u);
                let pg = Rect::new(p.x - 22.0 * s * m, p.y - 28.0 * s * m, 44.0 * s * m, 56.0 * s * m);
                rrect_fill(Rect::new(pg.x - 1.5 * m, pg.y - 1.5 * m, pg.w + 3.0 * m, pg.h + 3.0 * m), 4.0 * m, |_| FRAME);
                rrect_fill(pg, 3.5 * m, |v| mix(hex(0xfbf1df), hex(0xf1e0c4), v));
                if let Some(r) = found {
                    dish(r.2, p + vec2(0.0, 14.0 * s * m), 38.0 * s * m, 1.0);
                }
                jewel::sparkle(pg.point() + vec2(pg.w, 0.0), 8.0 * m, now * 120.0, WHITE);
            }
            let v = (t - 3.9) / 0.7;
            if (0.0..1.0).contains(&v) {
                text_a(BODY, "+1", book.x + 34.0 * m, book.y - (10.0 + 30.0 * v) * m, 16.0 * m, fade(hex(0xfff2b0), 1.0 - v), 0.5);
            }
        }
    }
    if tapped(round_hit(back, 30.0 * m)) {
        KSET.set(false);
    }
    None
}

/// The book's second page: recipes not found yet, as (name, ingredients with the first as the hint, dish art).
const PAGE2: [(&str, [u8; 3], usize); 6] = [
    ("kale salad", [5, 3, NONE], 6),
    ("noodle bowl", [6, 0, 0], 7),
    ("mushroom stew", [7, 0, NONE], 8),
    ("glowcap jelly", [8, 1, NONE], 9),
    ("punch", [1, 3, 8], 10),
    ("dragonfruit bowl", [7, 8, 0], 11),
];
/// How long a page takes to turn.
const TURN: f32 = 0.9;

thread_local! {
    static PAGE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TURNING: std::cell::Cell<Option<(f64, bool)>> = const { std::cell::Cell::new(None) };
    static PRESS: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) };
    static SHEET: std::cell::RefCell<Option<RenderTarget>> = const { std::cell::RefCell::new(None) };
}

/// One recipe on a page: the dish on a lace doily, its name, what goes in, and its flavour and minutes; an unfound
/// one is a faint shadow, "? ? ?", and its first ingredient as a hint.
#[allow(clippy::too_many_arguments)]
fn recipe_card(jw: &Jewels, c: Vec2, (name, ingr, art): (&str, [u8; 3], usize), flavour: &str, gem: usize, known: bool, is_new: bool, chosen: bool, g: f32, now: f32) {
    let m = Mock::new().m;
    if chosen {
        jw.glow(c + vec2(0.0, 20.0 * m), 100.0 * m, fade(GEMS[gem], 0.3));
    }
    let dr = 44.0 * m * g;
    for d in 0..18 {
        let q = c + Vec2::from_angle(d as f32 * TAU / 18.0) * dr;
        draw_circle(q.x, q.y, 7.5 * m * g, fade(WHITE, 0.95));
    }
    draw_circle(c.x, c.y, dr, WHITE);
    for d in 0..18 {
        let q = c + Vec2::from_angle((d as f32 + 0.5) * TAU / 18.0) * dr * 0.82;
        draw_circle(q.x, q.y, 1.6 * m, fade(hex(0xe2c9a4), 0.9));
    }
    draw_circle_lines(c.x, c.y, dr * 0.68, 1.0 * m, fade(hex(0xe2c9a4), 0.9));
    if chosen {
        draw_circle_lines(c.x, c.y, dr + 10.0 * m, 2.0 * m, GEMS[gem]);
    }
    let col = if known { WHITE } else { hex(0x3a2850) };
    DISHES.with(|t| {
        let t = &t[art];
        let w = (86.0 * m).min(76.0 * m * t.width() / t.height()) * g;
        let h = w * t.height() / t.width();
        draw_texture_ex(t, c.x - w / 2.0, c.y + 26.0 * m - h, fade(col, if known { 1.0 } else { 0.45 }), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
    let ink = hex(0x7a2a62);
    text_a(SCRIPT, if known { name } else { "? ? ?" }, c.x, c.y + 72.0 * m, 16.0 * m, ink, 0.5);
    let k_in = ingr.iter().filter(|&&x| x != NONE).count();
    for (j, &x) in ingr.iter().take(k_in).enumerate() {
        let q = vec2(c.x + (j as f32 - (k_in as f32 - 1.0) / 2.0) * 28.0 * m, c.y + 96.0 * m);
        if known || j == 0 {
            ingredient(x, q, 22.0 * m, 1.0);
        } else {
            draw_circle(q.x, q.y, 10.0 * m, fade(ink, 0.15));
            text_a(BODY, "?", q.x, q.y + 5.0 * m, 14.0 * m, fade(ink, 0.6), 0.5);
        }
    }
    let line = if known { format!("{flavour} · {} min", if k_in == 3 { 20 } else { 10 }) } else { "found by cooking".to_string() };
    text_a(BODY, &line, c.x, c.y + 124.0 * m, 12.0 * m, fade(hex(0x6a4a7a), 0.9), 0.5);
    if is_new {
        let tag = c + vec2(dr * 0.7, -dr * 0.95);
        let tw = text_w(BODY, "new!", 12.0 * m) + 14.0 * m;
        rrect_fill(Rect::new(tag.x - tw / 2.0 - 1.5 * m, tag.y - 10.5 * m, tw + 3.0 * m, 21.0 * m), 9.0 * m, |_| FRAME);
        rrect_fill(Rect::new(tag.x - tw / 2.0, tag.y - 9.0 * m, tw, 18.0 * m), 8.0 * m, |u| mix(hex(0xff8fbb), ROSE, u));
        text_a(BODY, "new!", tag.x, tag.y + 4.5 * m, 12.0 * m, WHITE, 0.5);
        for s in 0..2 {
            jewel::sparkle(tag + vec2((s as f32 - 0.5) * 50.0 * m, -12.0 * m), 7.0 * m * (0.5 + 0.5 * (now * 3.0 + s as f32 * 2.0).sin()), 0.0, hex(0xfff2b0));
        }
    }
}

/// One page of the book: cream paper and six recipes. Returns the found recipe tapped, if any.
fn recipe_page(jw: &Jewels, page: Rect, which: usize, e: f32, live: bool, now: f32) -> Option<usize> {
    let m = Mock::new().m;
    rrect_fill(page, 10.0 * m, |u| mix(hex(0xfbf1df), hex(0xf1e0c4), u));
    let pick = KPICK.get().min(RECIPES.len() - 1);
    let mut hit = None;
    for i in 0..6 {
        let g = if live { pop(e, 0.3 + 0.08 * i as f32, 0.35) } else { 1.0 };
        if g <= 0.0 {
            continue;
        }
        let c = vec2(page.x + page.w * (0.27 + 0.46 * (i % 2) as f32), page.y + (96.0 + 184.0 * (i / 2) as f32) * m);
        if which == 0 {
            let (name, ingr, art, flavour, _, gem, known) = RECIPES[i];
            let is_new = name == "shortcake";
            let known = known || is_new;
            recipe_card(jw, c, (name, ingr, art), flavour, gem, known, is_new, live && known && i == pick, g, now);
            if live && known && tapped(round_hit(c, 44.0 * m)) {
                hit = Some(i);
            }
        } else {
            recipe_card(jw, c, PAGE2[i], "", 0, false, false, false, g, now);
        }
    }
    hit
}

/// Cuts a convex polygon down to the side of the line through `at` that `n` points away from.
fn keep_behind(poly: &[Vec2], at: Vec2, n: Vec2) -> Vec<Vec2> {
    let side = |p: Vec2| (p - at).dot(n);
    let mut out = Vec::new();
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let (da, db) = (side(a), side(b));
        if da <= 0.0 {
            out.push(a);
        }
        if (da <= 0.0) != (db <= 0.0) {
            out.push(a + (b - a) * (da / (da - db)));
        }
    }
    out
}

/// Fills a convex polygon, each corner coloured by `col`.
fn fan_by(poly: &[Vec2], col: &dyn Fn(Vec2) -> Color) {
    if poly.len() < 3 {
        return;
    }
    let vertices = poly.iter().map(|&p| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col(p))).collect();
    let indices = (1..poly.len() as u16 - 1).flat_map(|i| [0, i, i + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// The page turn: the bottom-right corner lifts and peels over toward the spine along a curve. The fold is the
/// perpendicular bisector of corner→lifted corner; what's in front of it is the old page (drawn from a render target
/// so it cuts cleanly), what's behind shows the new page under a soft shadow, and the flap is the paper's cream back,
/// lit along the fold, casting a shadow on the old page.
fn turn_page(jw: &Jewels, page: Rect, u: f32, now: f32) {
    let m = Mock::new().m;
    let (sw, sh) = (screen_width(), screen_height());
    let e = ease(u);
    let corner = vec2(page.right(), page.bottom());
    let over = vec2(2.0 * page.x - page.right(), page.bottom());
    let lift = corner.lerp(over, e) - vec2(0.0, (e * std::f32::consts::PI).sin() * page.h * 0.32);
    // the new page underneath
    recipe_page(jw, page, 1, 9.0, false, now);
    if corner.distance(lift) < 1.0 {
        recipe_page(jw, page, 0, 9.0, false, now);
        return;
    }
    let mid = (corner + lift) / 2.0;
    let n = (corner - lift).normalize();
    let rect = [page.point(), vec2(page.right(), page.y), corner, vec2(page.x, page.bottom())];
    // the old page, cut along the fold: drawn once into a render target, then laid down as a textured polygon
    SHEET.with(|leaf| {
        let mut leaf = leaf.borrow_mut();
        if leaf.as_ref().is_none_or(|t| t.texture.width() != sw || t.texture.height() != sh) {
            let t = render_target(sw as u32, sh as u32);
            t.texture.set_filter(FilterMode::Linear);
            *leaf = Some(t);
        }
        let t = leaf.as_ref().unwrap();
        push_camera_state();
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, sw, sh));
        cam.render_target = Some(t.clone());
        set_camera(&cam);
        clear_background(BLANK);
        recipe_page(jw, page, 0, 9.0, false, now);
        pop_camera_state();
        let front = keep_behind(&rect, mid, n);
        if front.len() >= 3 {
            let vertices = front.iter().map(|&p| Vertex::new(p.x, p.y, 0.0, p.x / sw, 1.0 - p.y / sh, WHITE)).collect();
            let indices = (1..front.len() as u16 - 1).flat_map(|i| [0, i, i + 1]).collect();
            draw_mesh(&Mesh { vertices, indices, texture: Some(t.texture.clone()) });
        }
    });
    // a soft shadow on the new page along the fold
    let s = 26.0 * m;
    let along = vec2(-n.y, n.x) * 2000.0;
    let strip = [mid - along, mid + along, mid + along + n * s, mid - along + n * s];
    let mut shade = strip.to_vec();
    for (a, nn) in [(page.point(), vec2(0.0, -1.0)), (page.point(), vec2(-1.0, 0.0)), (corner, vec2(0.0, 1.0)), (corner, vec2(1.0, 0.0))] {
        shade = keep_behind(&shade, a, nn);
    }
    fan_by(&shade, &|p| fade(hex(0x3a2050), 0.32 * (1.0 - ((p - mid).dot(n) / s).clamp(0.0, 1.0))));
    // the flap: the part past the fold, folded over onto the old page
    let flap: Vec<Vec2> = keep_behind(&rect, mid, -n).iter().map(|&p| p - 2.0 * (p - mid).dot(n) * n).collect();
    let fa = 1.0 - ease((u - 0.55) / 0.3);
    let reach = flap.iter().map(|&p| (mid - p).dot(n)).fold(1.0, f32::max);
    let shadow: Vec<Vec2> = flap.iter().map(|&p| p - n * 7.0 * m + vec2(0.0, 5.0 * m)).collect();
    fan_by(&shadow, &|_| fade(hex(0x2a1640), 0.2 * fa));
    fan_by(&flap, &|p| {
        let d = ((mid - p).dot(n) / reach).clamp(0.0, 1.0);
        fade(mix(hex(0xfffaf0), hex(0xe6d2b0), d), fa)
    });
    for (i, &a) in flap.iter().enumerate() {
        let b = flap[(i + 1) % flap.len()];
        draw_line(a.x, a.y, b.x, b.y, 1.2 * m, fade(hex(0xd9c29e), fa));
    }
    // a glint runs along the fold
    let gl = mid + vec2(-n.y, n.x) * ((now * 2.0).sin() * 40.0 * m);
    jewel::sparkle(gl, 10.0 * m * fa, 0.0, fade(WHITE, 0.8 * fa));
}

/// The recipe book: an open plum book with a cream page of six recipes (`recipe_page`). Swipe left, or tap the
/// turned-up corner, and the page peels over to the next; swipe right to turn back. `SIGILS_TURN=s` turns it at s.
fn recipes(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    crate::screens::plate();
    let back = k.p(40.0, 45.0);
    locket(jw, back, 20.0 * m, m, 1.0, Some(LAVENDER), true);
    glyph(Glyph::Close, back, 17.0 * m, SV);
    heading("recipes", k.p(195.0, 56.0), 26.0 * m, 0.5);
    let found = RECIPES.iter().filter(|r| r.6).count() + 1;
    text_a(BODY, &format!("{found} of 12"), k.p(352.0, 0.0).x, k.p(0.0, 52.0).y, 15.0 * m, LBL, 0.5);
    let e = entry();
    let open = ease(e / 0.5);
    let cover = k.r(20.0, 92.0, 350.0, 640.0);
    let cover = Rect::new(cover.x, cover.y + (1.0 - open) * 30.0 * m, cover.w, cover.h);
    rrect_fill(Rect::new(cover.x - 2.0 * m, cover.y - 2.0 * m, cover.w + 4.0 * m, cover.h + 4.0 * m), 18.0 * m, |_| FRAME);
    rrect_fill(cover, 16.0 * m, |u| mix(hex(0x7a347f), hex(0x43205a), u));
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let c = vec2(cover.x + 14.0 * m + x * (cover.w - 28.0 * m), cover.y + 14.0 * m + y * (cover.h - 28.0 * m));
        draw_poly(c.x, c.y, 5, 6.0 * m, -90.0, hex(0xffd85c));
    }
    let page = Rect::new(cover.x + 14.0 * m, cover.y + 12.0 * m, cover.w - 28.0 * m, cover.h - 24.0 * m);
    for d in [3.0, 1.5] {
        rrect_fill(Rect::new(page.x + d * m, page.y + d * m, page.w, page.h), 10.0 * m, |_| hex(0xd9c29e));
    }

    // turning: a swipe or a tap on the corner starts it; the shot hook starts one at a set time
    let slow = std::env::var("SIGILS_MILKSLOW").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0);
    if let Some(s) = std::env::var("SIGILS_TURN").ok().and_then(|v| v.parse::<f64>().ok()) {
        if get_time() >= s && TURNING.get().is_none() && PAGE.get() == 0 {
            TURNING.set(Some((s, true)));
        }
    }
    let mouse: Vec2 = mouse_position().into();
    if is_mouse_button_pressed(MouseButton::Left) {
        PRESS.set(Some(mouse));
    }
    let corner = vec2(page.right(), page.bottom());
    if is_mouse_button_released(MouseButton::Left) && TURNING.get().is_none() {
        if let Some(p) = PRESS.take() {
            let dx = mouse.x - p.x;
            let page_n = PAGE.get();
            if (dx < -50.0 * m || mouse.distance(corner - vec2(15.0, 15.0) * m) < 30.0 * m) && page_n == 0 {
                TURNING.set(Some((get_time(), true)));
            } else if dx > 50.0 * m && page_n == 1 {
                TURNING.set(Some((get_time(), false)));
            }
        }
    }
    let mut u = None;
    if let Some((t0, fwd)) = TURNING.get() {
        let v = ((get_time() - t0) / slow) as f32 / TURN;
        if v >= 1.0 {
            TURNING.set(None);
            PAGE.set(if fwd { 1 } else { 0 });
        } else {
            u = Some(if fwd { v } else { 1.0 - v });
        }
    }
    let at = PAGE.get();
    match u {
        Some(u) => turn_page(jw, page, u, now),
        None => {
            if let Some(i) = recipe_page(jw, page, at, e, at == 0, now) {
                KPICK.set(i);
            }
            if at == 0 {
                // the corner turned up a little, inviting a turn; it lifts now and then
                let w = (30.0 + 6.0 * (now * 2.0).sin().max(0.0)) * m;
                draw_triangle(corner - vec2(w, 0.0), corner - vec2(0.0, w), corner - vec2(w, w), hex(0xe2c9a4));
                draw_triangle(corner - vec2(w, 0.0), corner - vec2(0.0, w), corner, hex(0x43205a));
            }
        }
    }
    // the bookmark tab, then the page dots
    let bx = page.center().x;
    let tail = page.y + 40.0 * m;
    draw_rectangle(bx - 7.0 * m, cover.y - 8.0 * m, 14.0 * m, tail - cover.y + 8.0 * m, ROSE);
    draw_triangle(vec2(bx - 7.0 * m, tail), vec2(bx + 7.0 * m, tail), vec2(bx, tail - 8.0 * m), hex(0xf6ead6));
    let showing = u.map_or(at, |u| usize::from(u > 0.5));
    for d in 0..2 {
        let q = vec2(page.center().x + (d as f32 - 0.5) * 16.0 * m, page.bottom() - 16.0 * m);
        draw_circle(q.x, q.y, 4.0 * m, if d == showing { hex(0x7a2a62) } else { fade(hex(0x7a2a62), 0.25) });
    }
    if e > 0.9 && at == 0 && u.is_none() {
        let rib = k.r(77.0, 760.0, 236.0, 52.0);
        let rise = (1.0 - ease((e - 0.9) / 0.35)) * 40.0 * m;
        ribbon_btn(jw, Rect::new(rib.x, rib.y + rise, rib.w, rib.h), &format!("cook {}", RECIPES[KPICK.get().min(5)].0), 17.0, m, now, true);
    }
    tapped(round_hit(back, 30.0 * m)).then_some(Event::Back)
}
