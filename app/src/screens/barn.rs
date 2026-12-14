//! "Barn" (#438): the awake animals on the shape the places share (`place`). The picked animal's stall fills the arch:
//! plank walls, a moonlit window, straw, a hay bale, the lantern with its ring of focus minutes, the animal and its
//! basket. A sweep or a tap collects the whole basket; the plate lights the lantern; each basket sends its goods to the pantry as soon as it is collected.
use super::place::{self, ease, pop};
use super::*;
use crate::store::Store;
use coven_meta::barn::{Animal, Barn, Stall, LIGHT_COST, SUN};
use coven_meta::Save;
use super::sweep::{self, over_locket, Sweep};
use std::cell::{Cell, RefCell};

/// Seconds from a good lifting to its landing, and the spacing between goods in a basket.
const FLIGHT: f32 = 0.59;
const GAP: f32 = 0.085;
const RECEIPT: f32 = 1.05;

#[derive(Clone, Copy)]
struct Pickup {
    animal: Animal,
    count: u32,
    from: Vec2,
    start: f64,
}

impl Pickup {
    fn last_landing(self) -> f32 {
        FLIGHT + self.count.saturating_sub(1) as f32 * GAP
    }
}

/// Each good's splash colour: egg, milk, honey, wool.
const TINT: [Color; 4] = [COAT_CREAM, MILK, HONEY, MOONLIT];
/// Each animal's name, on its plaque and locket.
pub(crate) const NAMES: [&str; 4] = ["Pip", "Clover", "the Hums", "Nimbus"];
/// Where each picture's own painted ground begins, as a fraction of its height (measured from the PNGs; measure again
/// if the art changes), so it is trimmed off and only the animal moves while the coded straw stays put. The egg sits
/// on a painted nest. Cow, hive and sheep have the mound cut out of the PNG (tools/art/trim_mound.py) and crop at their lowest opaque row; the hen keeps a crop because her legs are as dark as the mound outline.
const ANIMAL_GROUND: [f32; 4] = [0.878, 0.931, 0.871, 0.886];
const GOOD_GROUND: [f32; 4] = [0.84, 1.0, 1.0, 1.0];

thread_local! {
    static PICK: Cell<usize> = const { Cell::new(0) };
    /// When the screen opened (a launch straight into it counts as long ago, so it shows settled).
    static OPEN: Cell<f64> = const { Cell::new(-9.0) };
    /// The animal shown before, and when the pick changed, for the cross-fade.
    static SWITCHED: Cell<(usize, f64)> = const { Cell::new((0, -9.0)) };
    /// When the hero was last tapped, for its press-down or empty-stall wiggle.
    static PRESSED: Cell<(f64, bool)> = const { Cell::new((-9.0, false)) };
    static PICKUPS: RefCell<Vec<Pickup>> = const { RefCell::new(Vec::new()) };
    static SWEEP: RefCell<Option<Sweep>> = const { RefCell::new(None) };
    static LAND_AT: Cell<Option<f64>> = const { Cell::new(None) };
    static SWEEP_TOTAL: Cell<(u32, f64)> = const { Cell::new((0, 0.0)) };
    /// Desktop testing: the moment held at this many seconds in, on the picked animal.
    static PINNED: Cell<Option<f32>> = const { Cell::new(None) };
    /// Desktop testing: the opening held at this many seconds in (SIGILS_PAGE_T), so a hidden window's frame rate can't skew it.
    static HELD: Cell<Option<f32>> = const { Cell::new(None) };
    /// The animals (hen, cow, hive, sheep), then their goods (egg, milk, honey, wool).
    static ART: [Texture2D; 8] = [
        include_bytes!("../../art/barn/hen.png").as_slice(),
        include_bytes!("../../art/barn/cow.png").as_slice(),
        include_bytes!("../../art/barn/hive.png").as_slice(),
        include_bytes!("../../art/barn/sheep.png").as_slice(),
        include_bytes!("../../art/barn/egg.png").as_slice(),
        include_bytes!("../../art/barn/milk.png").as_slice(),
        include_bytes!("../../art/barn/honey.png").as_slice(),
        include_bytes!("../../art/barn/wool.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

/// The Barn is opening: its lockets bloom in and its animal pops in from now (or held `held` seconds in, for shots).
pub fn open(held: Option<f32>, ready: Option<Animal>) {
    if let Some(a) = ready {
        PICK.set(a as usize); // the first animal with a basket; else the last pick stays
    }
    PICKUPS.with_borrow_mut(Vec::clear);
    LAND_AT.set(None);
    SWEEP.set(None);
    PINNED.set(None);
    SWEEP_TOTAL.set((0, 0.0));
    OPEN.set(get_time());
    HELD.set(held);
}

/// Desktop testing: holds the collect moment `t` seconds in, to shoot it.
pub fn pin_moment(barn: &mut Barn, t: f32) {
    if let Some(a) = Animal::ALL.into_iter().find(|&a| barn.stall(a).basket > 0) {
        let count = barn.collect(a);
        PICK.set(a as usize);
        PICKUPS.with_borrow_mut(|v| v.push(Pickup { animal: a, count, from: Mock::new().p(274.0, 486.0), start: get_time() }));
        PINNED.set(Some(t));
    }
}

/// The plaque's line under an animal's name.
fn line(a: Animal, s: Stall, sun: u32) -> String {
    match (s.basket, s.lit) {
        (b, _) if b >= a.basket() => "basket full \u{2728}".into(),
        (1.., _) => format!("{} waiting", a.makes()),
        (_, 0) => format!("{sun}/{LIGHT_COST} {} to light", colour_name(SUN)),
        _ => format!("{} in {} min", a.makes(), a.minutes() - s.done_min),
    }
}

/// What a tap on the dark lantern says when she cannot pay.
fn needs_sun() -> String {
    format!("the lantern needs {LIGHT_COST} {} {MANA}! a level makes more \u{2728}", colour_name(SUN))
}

/// How far a lit animal is toward its next item (0..1); a dark lantern shows none.
fn fill(a: Animal, s: Stall) -> f32 {
    if s.lit == 0 { 0.0 } else { s.done_min as f32 / a.minutes() as f32 }
}

fn collect(save: &mut Save, store: &Store, a: Animal, from: Vec2) -> u32 {
    let count = save.barn.collect(a);
    if count > 0 {
        store.write(save);
        let now = get_time();
        PICKUPS.with_borrow_mut(|v| {
            let quick = v.last().is_some_and(|p| now - p.start < 0.5);
            sfx::play(if quick { "pop-2" } else { "pop-1" });
            let pickup = Pickup { animal: a, count, from, start: now };
            if !screen::reduced() {
                let due = now + pickup.last_landing() as f64;
                LAND_AT.set(Some(LAND_AT.get().map_or(due, |old| old.max(due))));
            }
            v.push(pickup);
        });
        crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
    }
    count
}

fn log_collect(count: u32, started: f64) {
    let secs = LAND_AT.get().map_or(0.0, |end| (end - started).max(0.0));
    crate::log::log("barn_collect", &format!("items={count} taps=1 secs={secs:.2}"));
}

/// Whether a tap collects: the hero (basket or animal); the other way is the sweep, there is no plate (#701, #768).
fn collects(s: Stall, hero_tap: bool) -> bool {
    hero_tap && s.basket > 0
}

/// Whether a tap lights the lantern: on a dark, empty stall the hero does the plate's job too (#701, #719).
fn lights_up(s: Stall, hero_tap: bool, plate_tap: bool) -> bool {
    (hero_tap || plate_tap) && s.basket == 0 && s.lit == 0
}

pub fn draw(save: &mut Save, store: &Store, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = HELD.get().unwrap_or_else(|| OPEN.with(place::opened));
    let level = save.progress.level();
    // a desktop launch straight in below the Barn's level still shows the hen
    let awake: Vec<Animal> = Barn::awake(level.max(Animal::Hen.arrives())).collect();
    let pick = PICK.get().min(awake.len() - 1);
    let clock = get_time();
    let age = |p: &Pickup| PINNED.get().unwrap_or((clock - p.start).max(0.0) as f32);
    if let Some(due) = LAND_AT.get().filter(|&due| clock >= due) {
        LAND_AT.set(None);
        if !screen::reduced() && clock - due < 0.12 {
            sfx::play("land");
        }
    }
    PICKUPS.with_borrow_mut(|v| {
        if SWEEP.with_borrow(Option::is_none) && v.iter().all(|p| age(p) > RECEIPT + if screen::reduced() { 0.0 } else { p.last_landing() }) {
            v.clear();
        }
    });
    let a = awake[pick];
    let mut ev = None;

    // Each crossed basket is credited and starts flying on this frame.
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let full: Vec<bool> = awake.iter().map(|&b| save.barn.stall(b).basket > 0).collect();
    let mut sweep = SWEEP.take();
    // An empty portrait can start a sweep toward a ready neighbour.
    let awake_slots = [true; Animal::ALL.len()];
    let eligible = if sweep.is_none() { &awake_slots[..awake.len()] } else { &full };
    let over = |p: Vec2| over_locket(eligible, p, |i| lockets(&k, i), 32.0 * m);
    let f = sweep::drive(&mut sweep, crate::pressed(), pointer(), sweep::finger_down(), 74.0 * m, over, |i| {
        let n = collect(save, store, awake[i], lockets(&k, i));
        let (count, started) = SWEEP_TOTAL.get();
        SWEEP_TOTAL.set((count + n, started));
        true
    });
    if f.began {
        SWEEP_TOTAL.set((0, clock));
    }
    let swept = f.lifted == Some(true) || sweep.as_ref().is_some_and(Sweep::sweeping);
    SWEEP.set(sweep);
    if f.lifted == Some(true) {
        let (count, started) = SWEEP_TOTAL.take();
        if count > 0 {
            log_collect(count, started);
            if !save.swiped {
                save.swiped = true;
                store.write(save);
            }
        }
    }
    let s = save.barn.stall(a);
    let sun = save.garden.mana[SUN as usize];

    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    if header(jw, &k, "the barn", true, Some((SUN, save.garden.mana[SUN as usize]))) {
        ev = Some(Event::Back);
    }

    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stage::part(1, k.r(8.0, 84.0, 374.0, 528.0));
    lights(&k, now);
    let pickup_age = |a| PICKUPS.with_borrow(|v| v.iter().rev().find(|p| p.animal == a).map(age));
    let reaction = pickup_age(a).filter(|&t| !screen::reduced() && t < 0.46);
    let hero_tap = stall(jw, &k, big, a, s, reaction, e, now);
    if hero_tap && s.basket == 0 && s.lit > 0 {
        why_not(&format!("{} \u{2728}", line(a, s, sun))); // nothing to collect: wiggle and say why
    }
    place::plaque(big, NAMES[pick], &line(a, s, sun), m);
    if !bubble_up() {
        if let Some(hello) = save.barn.greet(a) {
            tell(hello, vec2(big.center().x, big.y + big.h * 0.5));
            store.write(save);
        }
    }

    // the picker: one gem locket per awake animal, then the next arrival asleep, then the barn door
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let sleeping = Animal::ALL.get(awake.len()).map(|a| a.arrives());
    place::first_tap(OPEN.get(), (0..awake.len() + sleeping.is_some() as usize + 1).map(|i| (lockets(&k, i), if i == pick { 29.0 } else { 25.0 } * m)), m);
    for i in 0..awake.len() + sleeping.is_some() as usize + 1 {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = lockets(&k, i);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if let Some(&b) = awake.get(i) {
            let st = save.barn.stall(b);
            let card = format!("{} · {}", NAMES[b as usize], line(b, st, sun));
            let reaction = pickup_age(b).filter(|&t| t < 0.38 && !screen::reduced());
            let tap = Locket::new(c, r, if st.lit > 0 { SUN as usize } else { 5 }).ring(chosen).lit(st.basket > 0).hold(&card).draw(jw, &|c| {
                let g = c + vec2(0.0, r * 0.45);
                draw_ellipse(g.x, g.y, r * 0.66, r * 0.17, 0.0, HAY);
                draw_ellipse(g.x - r * 0.1, g.y - r * 0.03, r * 0.4, r * 0.08, 0.0, HAY_HI);
                beast(b, g - vec2(0.0, hop(reaction) * 0.48 * m), r * 1.2, 0.0, 0.0, 1.0)
            }).tapped;
            place::progress_ring(c, r, SUN as usize, fill(b, st), m);
            place::caption(c, r, NAMES[b as usize], chosen, 1.0, m);
            if let Some(t) = reaction {
                let u = t / 0.38;
                draw_circle_lines(c.x, c.y, (24.0 + 16.0 * ease(u)) * m, 2.5 * m * (1.0 - u), fade(WHITE, 0.85 * (1.0 - u)));
            }
            if tap && !swept {
                if st.basket > 0 {
                    log_collect(collect(save, store, b, c), clock);
                } else if i != pick {
                    SWITCHED.set((pick, get_time()));
                    PICK.set(i);
                }
            }
        } else if let (Some(lv), true) = (sleeping, i == awake.len()) {
            place::sleeping(jw, c, r, &format!("lv {lv}"), &format!("someone new is coming at lv {lv}! \u{2728}"), m);
        } else {
            door(jw, &k, c, r, now);
        }
    }

    if !save.swiped && !swept {
        let spots: Vec<Vec2> = (0..awake.len()).filter(|&i| full[i]).map(|i| lockets(&k, i)).collect();
        place::ghost(jw, &spots, e, m, now); // teaches the sweep, the way to collect by finger (#768)
    }
    // the plate: light a dark lantern; hidden otherwise (a basket is swept or tapped)
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    let mut plate_tap = false;
    if s.basket == 0 && s.lit == 0 {
        let why = needs_sun();
        let st = if sun < LIGHT_COST { State::Disabled { why: &why } } else { State::Normal };
        plate_tap = place::plate(jw, &k, "light the lantern", Gem::SUN, e, st);
    }
    // a dark lantern lights from the plate or the hero alike (#701)
    if lights_up(s, hero_tap, plate_tap) {
        if save.barn.light(a, &mut save.garden.mana, level) {
            crate::log::log("barn_light", &format!("animal={}", a.name()));
            store.write(save);
        } else {
            why_not(&needs_sun());
        }
    }
    if collects(s, hero_tap) {
        log_collect(collect(save, store, a, basket_at(big, m) - vec2(0.0, 22.0 * m)), clock);
    }
    let pantry = k.p(330.0, 762.0);
    if e > 1.1 {
        let tapped = PICKUPS.with_borrow(|v| draw_pickups(v, age, jw, &k, pantry, &save.barn, a));
        if tapped {
            if level >= coven_meta::kitchen::wakes() {
                ev = Some(Event::OpenKitchen); // the Kitchen cooks with these goods
            } else {
                why_not(&format!("eggs keep for the kitchen, it wakes at lv {} \u{2728}", coven_meta::kitchen::wakes()));
            }
        }
    }
    ev
}

/// A string of tiny warm lights swagged under the header; they only twinkle.
fn lights(k: &Mock, now: f32) {
    let m = k.m;
    for i in 0..13 {
        let x = 12.0 + i as f32 * 31.0;
        let tw = 0.6 + 0.4 * (now * 2.2 + i as f32 * 1.7).sin();
        let p = k.p(x, 86.0 + 7.0 * ((i as f32 / 12.0) * std::f32::consts::PI).sin());
        draw_circle(p.x, p.y, 7.0 * m, fade(LAMP, 0.12 * tw));
        draw_circle(p.x, p.y, 2.2 * m, fade(LAMP, 0.7 + 0.3 * tw));
    }
}

/// Where the stall's basket sits in the arch `r`.
fn basket_at(r: Rect, m: f32) -> Vec2 {
    vec2(r.right() - 64.0 * m, r.bottom() - 22.0 * m)
}

/// Draw the selected stall and its current basket. A recent collection animates the animal and
/// basket independently of their tap targets.
#[allow(clippy::too_many_arguments)]
fn stall(jw: &Jewels, k: &Mock, r: Rect, who: Animal, s: Stall, t: Option<f32>, e: f32, now: f32) -> bool {
    let m = k.m;
    let lit = s.lit > 0;
    let pts = lancet_pts(r);
    let shoulder = r.y + r.w * 0.62;
    let floor = r.bottom() - 84.0 * m;
    let lc = vec2(r.center().x, r.y + 92.0 * m);
    jw.glow(r.center(), r.w * 0.95, fade(if lit { LAMP } else { PINK }, 0.22));
    // the back wall: night purple at the top to deep plum, warmed toward rose where a lit lantern reaches
    place::hero_fill(r, &pts, |p| {
        let warm = if lit { (1.0 - p.distance(lc) / (r.h * 0.8)).clamp(0.0, 1.0) } else { 0.0 };
        mix(mix(WALL_TOP, WALL_LOW, ((p.y - r.y) / r.h).clamp(0.0, 1.0)), WALL_WARM, 0.45 * warm)
    });
    for i in 1..7 {
        let x = r.x + r.w * i as f32 / 7.0;
        draw_line(x, shoulder - 30.0 * m * (1.0 - ((i as f32 - 3.5).abs() / 3.5)), x, floor, 1.2 * m, fade(PLANK_LINE, 0.55));
        for j in 0..3 {
            let y = shoulder + (floor - shoulder) * (0.2 + 0.3 * j as f32) + jewel::hash(51, i * 3 + j) * 20.0 * m;
            draw_circle(x + r.w / 14.0, y, 1.2 * m, fade(PLANK_LINE, 0.5)); // knots
        }
    }
    // a round window with the night outside: a crescent moon and a few stars
    let wc = vec2(r.x + r.w * 0.24, shoulder - 6.0 * m);
    let wr = 25.0 * m;
    draw_circle(wc.x, wc.y, wr + 4.0 * m, WINDOW_FRAME);
    draw_circle(wc.x, wc.y, wr, WINDOW_NIGHT);
    draw_circle(wc.x - 6.0 * m, wc.y - 5.0 * m, 9.0 * m, CREAM);
    draw_circle(wc.x - 2.0 * m, wc.y - 8.0 * m, 8.0 * m, WINDOW_NIGHT);
    for i in 0..4 {
        let q = wc + vec2(jewel::hash(61, i) - 0.3, jewel::hash(62, i) - 0.5) * wr * 1.2;
        let tw = 0.5 + 0.5 * (now * 2.0 + i as f32 * 1.7).sin();
        draw_circle(q.x, q.y, (0.8 + 0.6 * tw) * m, fade(WHITE, 0.5 + 0.5 * tw));
    }
    draw_line(wc.x - wr, wc.y, wc.x + wr, wc.y, 2.5 * m, WINDOW_BAR);
    draw_line(wc.x, wc.y - wr, wc.x, wc.y + wr, 2.5 * m, WINDOW_BAR);
    draw_circle_lines(wc.x, wc.y, wr + 2.0 * m, 4.0 * m, WINDOW_RIM);
    draw_circle_lines(wc.x, wc.y, wr + 4.5 * m, 1.4 * m, OUTLINE);
    // a hay bale against the back wall, right
    let hb = Rect::new(r.right() - 96.0 * m, floor - 40.0 * m, 76.0 * m, 46.0 * m);
    rrect_fill(hb, 8.0 * m, |u| mix(BALE_TOP, BRASS, u));
    for j in 0..5 {
        let y = hb.y + hb.h * (0.2 + 0.16 * j as f32);
        draw_line(hb.x + 6.0 * m, y, hb.right() - 6.0 * m, y + 2.0 * m, 1.0 * m, fade(BALE_STRAW, 0.7));
    }
    for x in [0.3, 0.7] {
        draw_line(hb.x + hb.w * x, hb.y, hb.x + hb.w * x, hb.bottom(), 2.0 * m, BALE_BAND);
    }
    // the straw floor, with strands
    let fl = [vec2(r.x + 3.0 * m, floor), vec2(r.right() - 3.0 * m, floor), vec2(r.right() - 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, r.bottom())];
    quad(fl[2], fl[3], fl[0], fl[1], HAY, HAY_HI);
    for j in 0..26 {
        let x = r.x + 8.0 * m + (r.w - 16.0 * m) * jewel::hash(71, j);
        let y = floor + (r.bottom() - floor) * jewel::hash(72, j);
        let d = Vec2::from_angle((jewel::hash(73, j) - 0.5) * 1.4) * 7.0 * m;
        draw_line(x - d.x, y - d.y, x + d.x, y + d.y, 1.2 * m, fade(STRAW_GLINT, 0.75));
    }
    // the lantern on its chain from the apex, its ring of focus minutes round it
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.12) / 0.22).abs()).max(0.0));
    let flick = if lit { 0.85 + 0.1 * (now * 9.0).sin() * (now * 5.3).cos() + 0.05 * (now * 13.0).sin() } else { 0.0 };
    for i in 0..6 {
        draw_ellipse_lines(lc.x, r.y + 22.0 * m + i as f32 * 7.0 * m, 2.2 * m, 3.4 * m, 0.0, 1.2 * m, SILVER_DEEP);
    }
    if lit {
        jw.glow(lc, (70.0 + 30.0 * flare) * m * flick, fade(LAMP, 0.45));
        jw.glow(lc, (26.0 + 20.0 * flare) * m, fade(LAMP, 0.8));
        draw_ellipse(lc.x, floor + 18.0 * m, 110.0 * m * flick, 16.0 * m, 0.0, fade(LAMP, 0.12)); // its pool of light
    }
    let ring_r = 34.0 * m;
    let f = fill(who, s);
    for i in 0..24 {
        let p = lc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 24.0) * ring_r;
        let on = (i as f32 + 0.5) / 24.0 <= f;
        if on {
            draw_circle(p.x, p.y, 4.0 * m, fade(GEMS[SUN as usize], 0.25));
        }
        draw_circle(p.x, p.y, if on { 2.2 } else { 1.3 } * m, if on { GEMS[SUN as usize] } else { fade(DIM_VIOLET, if lit { 1.0 } else { 0.5 }) });
    }
    let (bw, bh) = (24.0 * m, 30.0 * m);
    let glass = Rect::new(lc.x - bw / 2.0, lc.y - bh / 2.0, bw, bh);
    let brass = BRASS;
    draw_triangle(vec2(lc.x - bw * 0.7, glass.y), vec2(lc.x + bw * 0.7, glass.y), vec2(lc.x, glass.y - 12.0 * m), OUTLINE);
    draw_triangle(vec2(lc.x - bw * 0.6, glass.y - 1.0 * m), vec2(lc.x + bw * 0.6, glass.y - 1.0 * m), vec2(lc.x, glass.y - 10.0 * m), brass);
    rrect_fill(glass, 5.0 * m, |_| if lit { mix(LAMP_GLASS, WHITE, 0.4 * flare) } else { LAMP_GLASS_DARK });
    if lit {
        let fc = vec2(lc.x, lc.y + 3.0 * m);
        draw_ellipse(fc.x, fc.y, 4.0 * m * flick, 7.0 * m * flick, 0.0, FLAME);
        draw_ellipse(fc.x, fc.y + 1.0 * m, 2.2 * m, 4.0 * m * flick, 0.0, CREAM);
    }
    for x in [glass.x, lc.x, glass.right()] {
        draw_line(x, glass.y, x, glass.bottom(), 1.6 * m, brass);
    }
    stage::draw_rectangle_lines(glass.x, glass.y, glass.w, glass.h, 1.6 * m, OUTLINE);
    rrect_fill(Rect::new(glass.x - 4.0 * m, glass.bottom() - 1.0 * m, glass.w + 8.0 * m, 6.0 * m), 3.0 * m, |_| brass);
    // dust drifting up through the light, inside the stall
    if lit {
        for i in 0..12 {
            let u = (now * 0.05 * (1.0 + jewel::hash(81, i)) + jewel::hash(82, i)) % 1.0;
            let p = vec2(lc.x + (jewel::hash(83, i) - 0.5) * 150.0 * m + (now * 0.7 + i as f32).sin() * 6.0 * m, floor - u * (floor - lc.y - 30.0 * m));
            draw_circle(p.x, p.y, 1.1 * m, fade(EMBER, (u * std::f32::consts::PI).sin() * 0.55));
        }
    }
    // The animal dips and hops on collection. Selecting another stall cross-fades the two.
    let squash = t.map_or(0.0, |t| (1.0 - (t / 0.075).min(1.0)) * 0.08);
    let hop = hop(t);
    let breath = (now * 1.4).sin() * 0.008;
    let arrive = pop(e, 0.45, 0.45);
    let (prev, at) = SWITCHED.get();
    let su = ((get_time() - at) / 0.32).clamp(0.0, 1.0) as f32;
    let foot = vec2(r.center().x - 22.0 * m, floor + 30.0 * m);
    let animal_tap = tapped(Rect::new(foot.x - 70.0 * m, foot.y - 150.0 * m, 140.0 * m, 150.0 * m));
    let hero_tap = animal_tap || tapped(round_hit(basket_at(r, m) - vec2(0.0, 10.0 * m), 40.0 * m));
    if hero_tap {
        PRESSED.set((get_time(), s.basket == 0 && s.lit > 0)); // a dark lantern lights, so it doesn't wiggle
    }
    let (at, idle_tap) = PRESSED.get();
    let (press, wiggle) = place::press(at, idle_tap);
    let wiggle = wiggle * m;
    draw_ellipse(foot.x, foot.y - 4.0 * m, 82.0 * m * (1.0 - hop / 60.0), 12.0 * m, 0.0, fade(BLACK, 0.22));
    if su < 1.0 {
        beast(Animal::ALL[prev], foot, 190.0 * m * (1.0 + 0.04 * su), 0.0, 0.0, 1.0 - su);
    }
    beast(who, foot + vec2(wiggle, -hop * m), 190.0 * m * press * (0.92 + 0.08 * ease(su)) * arrive, squash, breath, ease(su) * arrive.min(1.0));
    if su < 1.0 {
        for i in 0..8 {
            let q = foot + vec2(0.0, -80.0 * m) + Vec2::from_angle(i as f32 * TAU / 8.0) * (40.0 + 50.0 * su) * m;
            jewel::sparkle(q, 7.0 * m * (1.0 - su), 0.0, fade(WHITE, 1.0 - su));
        }
    }
    // the woven basket front right, its goods peeking out
    let bc = basket_at(r, m);
    let shown = s.basket;
    for j in 0..shown {
        good(who, bc + vec2((j as f32 - (shown as f32 - 1.0) / 2.0) * 17.0 * m, -22.0 * m), 22.0 * m, 1.0, 0.0);
    }
    let (w0, w1, bh) = (60.0 * m, 46.0 * m, 34.0 * m);
    let top = bc.y - 16.0 * m;
    let tilt = t.map_or(0.0, |t| {
        let u = (t / 0.36).min(1.0);
        (u * TAU).sin() * (1.0 - u) * 0.34
    });
    let pivot = vec2(bc.x, top + bh);
    let tip = |p: Vec2| pivot + Vec2::from_angle(tilt).rotate(p - pivot);
    let body = [vec2(bc.x - w0 / 2.0, top), vec2(bc.x + w0 / 2.0, top), vec2(bc.x + w1 / 2.0, top + bh), vec2(bc.x - w1 / 2.0, top + bh)].map(tip);
    draw_ellipse(bc.x, top + bh, w1 * 0.6, 6.0 * m, 0.0, fade(BLACK, 0.25));
    let grow = |p: Vec2| p + (p - (bc + vec2(0.0, bh * 0.2))).normalize_or_zero() * 2.0 * m;
    draw_triangle(grow(body[0]), grow(body[1]), grow(body[2]), OUTLINE);
    draw_triangle(grow(body[0]), grow(body[2]), grow(body[3]), OUTLINE);
    quad(body[3], body[2], body[1], body[0], PAIL_DARK, PAIL);
    for j in 1..4 {
        let u = j as f32 / 4.0;
        let (l, rr) = (body[0].lerp(body[3], u), body[1].lerp(body[2], u));
        draw_line(l.x, l.y, rr.x, rr.y, 1.2 * m, fade(PAIL_STAVE, 0.8));
    }
    for j in 1..6 {
        let u = j as f32 / 6.0;
        let (p, q) = (body[0].lerp(body[1], u), body[3].lerp(body[2], u));
        draw_line(p.x, p.y, q.x, q.y, 1.0 * m, fade(PAIL_STAVE, 0.5));
    }
    let rim = tip(vec2(bc.x, top));
    draw_ellipse(rim.x, rim.y, w0 / 2.0 + 1.5 * m, 5.5 * m, tilt.to_degrees(), OUTLINE);
    draw_ellipse(rim.x, rim.y, w0 / 2.0, 4.0 * m, tilt.to_degrees(), PAIL_RIM);
    place::hero_frame(jw, &pts, SUN as usize, m, now);
    hero_tap
}

/// An animal with its painted grass trimmed off, its feet at `foot`, `w` wide. `squash` > 0 squashes, `breath`
/// stretches it a hair; both keep the feet planted.
fn beast(who: Animal, foot: Vec2, w: f32, squash: f32, breath: f32, a: f32) {
    let i = who as usize;
    ART.with(|t| {
        let t = &t[i];
        let (sx, sy) = (1.0 + squash - breath * 0.5, 1.0 - squash + breath);
        let keep = t.height() * ANIMAL_GROUND[i];
        let (dw, dh) = (w * sx, w * keep / t.width() * sy);
        let source = Some(Rect::new(0.0, 0.0, t.width(), keep));
        draw_texture_ex(t, foot.x - dw / 2.0, foot.y - dh, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(dw, dh)), source, ..Default::default() });
    });
}

/// One of `who`'s goods centred on `c`, `w` wide, turned `tilt` radians.
pub(super) fn good(who: Animal, c: Vec2, w: f32, a: f32, tilt: f32) {
    let i = who as usize;
    ART.with(|t| {
        let t = &t[4 + i];
        let keep = t.height() * GOOD_GROUND[i];
        let h = w * keep / t.width();
        let source = Some(Rect::new(0.0, 0.0, t.width(), keep));
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), source, rotation: tilt, ..Default::default() });
    });
}

/// The barn door that ends the row, ajar on a moonlit meadow: where new animals will walk in (#448).
fn door(jw: &Jewels, k: &Mock, c: Vec2, r: f32, now: f32) {
    let m = k.m;
    let rect = Rect::new(c.x - r * 0.8, c.y - r * 1.1, r * 1.6, r * 2.1);
    let pts = lancet_pts(rect);
    jw.glow(c, r * 1.6, fade(PICTURE_GLOW, 0.35));
    crate::blockers::fan(rect.center(), &pts, PICTURE_SKY);
    draw_ellipse(c.x, rect.bottom() - 6.0 * m, r * 0.7, 7.0 * m, 0.0, PICTURE_HILL);
    draw_triangle(vec2(c.x - 5.0 * m, rect.bottom()), vec2(c.x + 5.0 * m, rect.bottom()), vec2(c.x, rect.bottom() - 18.0 * m), fade(PICTURE_PATH, 0.8));
    draw_circle(c.x + 8.0 * m, rect.y + 16.0 * m, 5.0 * m, CREAM);
    for w in pts.windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 2.0 * m, SILVER_PALE);
    }
    // the open leaf: a silver-edged panel of barn red with plank lines, swung narrow so it clears the locket before it (#847)
    let sw = 0.3;
    let x0 = rect.x;
    let pl = [vec2(x0, rect.y + rect.h * 0.3), vec2(x0 - rect.w * sw, rect.y + rect.h * 0.36), vec2(x0 - rect.w * sw, rect.bottom() + 4.0 * m), vec2(x0, rect.bottom())];
    let red = fade(BARN_RED, 0.7);
    draw_triangle(pl[0], pl[1], pl[2], red);
    draw_triangle(pl[0], pl[2], pl[3], red);
    for i in 0..4 {
        let (p, q) = (pl[i], pl[(i + 1) % 4]);
        draw_line(p.x, p.y, q.x, q.y, 1.5 * m, SILVER_PALE);
    }
    for f in [0.33, 0.67] {
        let (t, b) = (pl[0].lerp(pl[1], f), pl[3].lerp(pl[2], f));
        draw_line(t.x, t.y, b.x, b.y, 1.0 * m, fade(SILVER_PALE, 0.6));
    }
    place::caption(c, r, "meadow", false, 0.6, m);
    blocked(round_hit(c, r + 10.0 * m), "new friends will walk in from the meadow \u{2728}");
    let _ = now;
}

fn hop(t: Option<f32>) -> f32 {
    t.map_or(0.0, |t| (((t - 0.045) / 0.28).clamp(0.0, 1.0) * TAU * 0.5).sin() * 13.0)
}

/// The exact contents of the baskets that have reached the pantry.
fn receipt(counts: &[u32; 4]) -> String {
    Animal::ALL.into_iter().filter_map(|a| {
        let n = counts[a as usize];
        let name = if a == Animal::Hen && n > 1 { "eggs" } else { a.makes() };
        (n > 0).then(|| format!("{n} {name}"))
    }).collect::<Vec<_>>().join(" · ")
}

/// Goods already committed to the save but still flying, and the landed items in this receipt.
fn arrivals(picks: &[Pickup], age: impl Fn(&Pickup) -> f32, calm: bool) -> (u32, [u32; 4], Option<(f32, Animal)>) {
    let mut pending = 0;
    let mut counts = [0; 4];
    let mut latest = None;
    for p in picks {
        for j in 0..p.count {
            let t = age(p) - if calm { 0.0 } else { j as f32 * GAP + FLIGHT };
            if t < 0.0 {
                pending += 1;
            } else {
                counts[p.animal as usize] += 1;
                if latest.is_none_or(|(last, _)| t < last) {
                    latest = Some((t, p.animal));
                }
            }
        }
    }
    (pending, counts, latest)
}

fn draw_pickups(picks: &[Pickup], age: impl Fn(&Pickup) -> f32, jw: &Jewels, k: &Mock, pantry: Vec2, barn: &Barn, selected: Animal) -> bool {
    let m = k.m;
    let calm = screen::reduced();
    let (pending, counts, latest) = arrivals(picks, &age, calm);
    let pulse = latest.filter(|(t, _)| !calm && *t < 0.65).map(|(t, _)| (t, false));
    let n = barn.pantry.iter().sum::<u32>().saturating_sub(pending);
    let landed = latest.map_or(selected, |(_, a)| a);
    let tapped = place::pantry_locket(jw, pantry, n, pulse.as_slice(), m, get_time() as f32, &|c, w| good(landed, c, w * 1.4, 1.0, 0.0));
    if !calm {
        for p in picks {
            for j in 0..p.count {
                let t = age(p) - j as f32 * GAP;
                if (0.0..FLIGHT).contains(&t) {
                    let offset = (j as f32 - (p.count - 1) as f32 * 0.5) * 9.0 * m;
                    let up = 1.0 - (1.0 - (t / 0.16).min(1.0)).powi(3);
                    let travel = ease((t - 0.15) / (FLIGHT - 0.15));
                    let crest = p.from + vec2(offset, -52.0 * m * up);
                    let pos = crest.lerp(pantry, travel) - vec2(0.0, 56.0 * m * (TAU * 0.5 * travel).sin());
                    let w = (22.0 + 21.0 * up - 23.0 * travel) * m;
                    jw.glow(pos, w * 1.35, fade(TINT[p.animal as usize], 0.36));
                    good(p.animal, pos, w, 1.0, (t / FLIGHT * TAU).sin() * 0.20);
                }
            }
        }
    }
    if let Some((t, _)) = latest.filter(|(t, _)| *t < RECEIPT) {
        let words = receipt(&counts);
        let alpha = 1.0 - ease((t - 0.76) / (RECEIPT - 0.76));
        text(Style::Body.px(19.0 * m).fit(&words, 344.0 * m).tint(fade(BUTTER, alpha)), &words, k.p(354.0, 725.0), 1.0);
    }
    tapped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plaque_says_what_the_animal_is_doing() {
        let hen = Animal::Hen;
        assert_eq!(line(hen, Stall::default(), 1), "1/3 sun to light");
        assert!(!line(hen, Stall::default(), 1).contains("light the lantern"), "the plate says that");
        assert_eq!(line(hen, Stall { lit: 3, done_min: 19, basket: 0 }, 0), "egg in 6 min");
        assert_eq!(line(Animal::Cow, Stall { lit: 2, done_min: 0, basket: 1 }, 0), "milk waiting");
        assert_eq!(line(hen, Stall { lit: 0, done_min: 0, basket: 3 }, 0), "basket full \u{2728}");
        assert_eq!(fill(hen, Stall { lit: 0, done_min: 10, basket: 0 }), 0.0, "a dark lantern shows no progress");
    }

    #[test]
    fn the_hero_tap_collects_and_does_nothing_on_an_empty_basket() {
        let ready = Stall { lit: 3, done_min: 0, basket: 2 };
        let empty = Stall { lit: 3, done_min: 5, basket: 0 };
        assert!(collects(ready, true));
        assert!(!collects(ready, false));
        assert!(!collects(empty, true));
        let dark = Stall::default();
        assert!(lights_up(dark, true, false) && lights_up(dark, false, true), "hero and plate both light a dark lantern");
        assert!(!lights_up(empty, true, false), "a lit lantern isn't lit again");
        assert!(!lights_up(Stall { lit: 0, done_min: 0, basket: 1 }, true, false), "a full basket collects first");
    }

    #[test]
    fn a_reverse_sweep_skips_an_empty_stall_and_leaves_the_newly_laid_egg() {
        let centre = |i: usize| vec2(i as f32 * 74.0, 0.0);
        let awake = [Animal::Hen, Animal::Cow, Animal::Bees];
        let mut barn = Barn::default();
        barn.stalls[0] = Stall { lit: 1, done_min: Animal::Hen.minutes(), basket: 3 };
        barn.stalls[2].basket = 1;
        let mut sweep = Sweep::start(centre(2), 74.0, |_| Some(2)).unwrap();
        for end in [0, 2] {
            let full = awake.map(|a| barn.stall(a).basket > 0);
            for i in sweep.feed(centre(end), |p| over_locket(&full, p, centre, 32.0)) {
                barn.collect(awake[i]);
            }
        }
        assert_eq!(barn.pantry, [3, 0, 1, 0]);
        assert_eq!(barn.stall(Animal::Hen).basket, 1);
    }

    #[test]
    fn an_egg_basket_and_milk_share_one_itemized_receipt_as_they_land() {
        let egg = Pickup { animal: Animal::Hen, count: 2, from: Vec2::ZERO, start: 0.0 };
        let milk = Pickup { animal: Animal::Cow, count: 1, start: 0.25, ..egg };
        let tally = |now: f32, calm| {
            let (pending, counts, _) = arrivals(&[egg, milk], |p| now - p.start as f32, calm);
            (pending, receipt(&counts))
        };
        assert_eq!(tally(0.5, false), (3, String::new()));
        assert_eq!(tally(FLIGHT + 0.01, false), (2, "1 egg".into()));
        assert_eq!(tally(FLIGHT + GAP + 0.01, false), (1, "2 eggs".into()));
        assert_eq!(tally(1.0, false), (0, "2 eggs · 1 milk".into()));
        assert_eq!(tally(0.25, true), (0, "2 eggs · 1 milk".into()));
        assert_eq!(receipt(&[3, 2, 1, 2]), "3 eggs · 2 milk · 1 honey · 2 wool");
    }

    #[test]
    fn a_sweep_only_crosses_full_lockets_and_collects_each_basket_once() {
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let centre = |i: usize| lockets(&k, i);
        let full = [true, false, true];
        assert_eq!(over_locket(&full, centre(0), centre, 32.0), Some(0));
        assert_eq!(over_locket(&full, centre(1), centre, 32.0), None, "an empty locket isn't crossed");
        assert_eq!(over_locket(&full, centre(2) + vec2(40.0, 0.0), centre, 32.0), None, "out of reach");
        let awake = [Animal::Hen, Animal::Cow, Animal::Bees];
        let mut barn = Barn::default();
        barn.stalls[0].basket = 2;
        assert_eq!(barn.collect(awake[0]), 2);
        assert_eq!(barn.collect(awake[0]), 0, "the basket is empty now");
        assert_eq!(barn.pantry[0], 2);
        // through the real sweep: a drag over locket 0 then 2 picks both, in order
        let mut slot = sweep::Sweep::start(centre(0), 74.0, |p| over_locket(&full, p, centre, 32.0));
        let mut got = vec![];
        let f = sweep::drive(&mut slot, false, centre(2), true, 74.0, |p| over_locket(&full, p, centre, 32.0), |i| {
            got.push(i);
            true
        });
        assert_eq!(got, [0, 2]);
        assert_eq!(f.lifted, None);
    }
}
