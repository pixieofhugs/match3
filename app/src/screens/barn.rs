//! "Barn" (#438): the awake animals on the shape the places share (`place`). The picked animal's stall fills the arch:
//! plank walls, a moonlit window, straw, a hay bale, the lantern with its ring of focus minutes, the animal and its
//! basket. A sweep or a tap collects the whole basket; the plate lights the lantern; collecting plays a 1.5 s moment that flies the items to the pantry.
pub(crate) mod homecoming;
mod decor;

use super::place::{self, ease, pop, PlaceClock};
use crate::ui::local::Local;
use crate::ui::state::NEVER;
use super::*;
use crate::store::Store;
use coven_meta::barn::{Animal, Barn, Stage, Stall, HATCH_MIN, LIGHT_COST, SUN};
use coven_meta::Save;
use super::sweep::{self, over_locket, Sweep};

/// The collect moment is drawn on a 3.6 s timeline for one item (it lands at `LAND`) but runs `SECS` real seconds,
/// the basket's items leaving `GAP` timeline seconds apart (0.15 s real).
const MOMENT_LEN: f32 = 3.6;
const LAND: f32 = 2.25;
const SECS: f32 = 1.5;
const SPEED: f32 = MOMENT_LEN / SECS;
const GAP: f32 = 0.15 * SPEED;
/// Each good's splash colour: egg, milk, honey, wool.
const TINT: [Color; 4] = [COAT_CREAM, MILK, HONEY, MOONLIT];
/// Each animal's name, on its plaque and locket.
pub(crate) const NAMES: [&str; 4] = ["Pip", "Clover", "the Hums", "Nimbus"];

/// `a`'s name: the one she gave it, or its default.
pub(crate) fn name(barn: &Barn, a: Animal) -> &str {
    Some(barn.names[a as usize].as_str()).filter(|n| !n.is_empty()).unwrap_or(NAMES[a as usize])
}
/// Where each picture's own painted ground begins, as a fraction of its height (measured from the PNGs; measure again
/// if the art changes), so it is trimmed off and only the animal moves while the coded straw stays put. Cow, hive and sheep have the mound cut out of the PNG (tools/art/trim_mound.py) and crop at their lowest opaque row; the hen keeps a crop because her legs are as dark as the mound outline.
const ANIMAL_GROUND: [f32; 4] = [0.878, 0.931, 0.871, 0.886];

static PICK: Local<usize> = Local::new(0);
static CLOCK: Local<PlaceClock> = Local::new(PlaceClock::new());
/// The home whose building or arrival fills the screen (#448), from tapping its locket or from an arrival due on opening.
static HOME: Local<Option<Animal>> = Local::new(None);
/// A home Research's "build it" asked for (#577), shown when the Barn next opens.
static ASKED: Local<Option<Animal>> = Local::new(None);
/// When the golden egg first rose from the basket (-9 while none waits), for its rise.
static OFFERED: Local<f64> = Local::new(NEVER);
/// The chick hatched this visit: (when, whether its bubble has been said). It is the plaque's line until she leaves.
static HATCHED: Local<Option<(f64, bool)>> = Local::new(None);
/// The animal shown before, and when the pick changed, for the cross-fade.
static SWITCHED: Local<(usize, f64)> = Local::new((0, NEVER));
/// When the animal was last tapped, for its happy hop.
static HOPPED: Local<f64> = Local::new(NEVER);
/// When the hero was last tapped (#701): its 80 ms press-down, and a wiggle when the tap had nothing to do.
static PRESSED: Local<(f64, bool)> = Local::new((NEVER, false));
/// The collect moment running: (when it began, whose, how many items).
static MOMENT: Local<Option<(f64, Animal, u32)>> = Local::new(None);
/// A drag along the picker (#684) and what it has collected so far.
static SWEEP: Local<Option<Sweep>> = Local::new(None);
static GOT: Local<Vec<(Animal, u32)>> = Local::new(Vec::new());
/// Lockets just collected by a sweep, for their little pop: (when, locket).
static POPS: Local<Vec<(f64, usize)>> = Local::new(Vec::new());
thread_local! {
    /// The animals (hen, cow, hive, sheep), then their goods (egg, milk, honey, wool), then the golden egg, the chick and the shimmer chick, then the shimmer animals.
    static ART: Vec<Texture2D> = [
        include_bytes!("../../art/barn/hen.png").as_slice(),
        include_bytes!("../../art/barn/cow.png").as_slice(),
        include_bytes!("../../art/barn/hive.png").as_slice(),
        include_bytes!("../../art/barn/sheep.png").as_slice(),
        include_bytes!("../../art/barn/egg-shell.png").as_slice(),
        include_bytes!("../../art/barn/milk.png").as_slice(),
        include_bytes!("../../art/barn/honey.png").as_slice(),
        include_bytes!("../../art/barn/wool.png").as_slice(),
        include_bytes!("../../art/barn/golden-egg.png").as_slice(),
        include_bytes!("../../art/barn/chick.png").as_slice(),
        include_bytes!("../../art/barn/shimmer-chick.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)))
    .into_iter()
    .chain(Animal::ALL.map(homecoming::shimmer_texture)) // then the four shimmer animals (`shimmer_art`)
    .collect();
}

/// The Barn is opening: its lockets bloom in and its animal pops in from now (or held `held` seconds in, for shots).
pub fn open(held: Option<f32>, ready: Option<Animal>, due: Option<Animal>) {
    HATCHED.set(None);
    HOME.set(due.or(ASKED.take())); // an animal whose focus has come walks in first
    if let Some(a) = ready {
        PICK.set(a as usize); // the first animal with a basket; else the last pick stays
    }
    CLOCK.with_borrow_mut(|c| c.open(held));
}

/// Research's "build it": the Barn opens on `a`'s home view.
pub fn ask_home(a: Animal) {
    ASKED.set(Some(a));
}

/// Desktop testing: opens `a`'s home view without a tap.
pub fn show_home(a: Animal) {
    HOME.set(Some(a));
}

/// Desktop testing: holds the collect moment `t` seconds in, to shoot it.
pub fn pin_moment(t: f32) {
    CLOCK.with_borrow_mut(|c| c.pin(t));
}

/// The plaque's line under an animal's name.
fn line(a: Animal, s: Stall, sun: u32) -> String {
    match (s.basket, s.lit) {
        (b, _) if b >= a.basket() => "basket full \u{2728}".into(),
        (1.., _) => format!("{} waiting", a.makes()),
        (_, 0) => format!("{sun}/{LIGHT_COST} {} to light", colour_name(SUN)),
        _ => format!("{} in {} focused min", a.makes(), a.minutes() - s.done_min),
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

/// The collect moment running, as (seconds in on the 3.6 s timeline, whose, items; 0 for the pinned one, which is a
/// shot of the picked animal's basket).
fn moment() -> Option<(f32, Animal, u32)> {
    if let Some(t) = CLOCK.with_borrow(|c| c.pinned) {
        return Some((t, Animal::ALL[PICK.get()], 0));
    }
    let (start, a, n) = MOMENT.get()?;
    let t = (get_time() - start) as f32;
    if t >= SECS {
        MOMENT.set(None);
        return None;
    }
    Some((t * SPEED, a, n))
}

/// Starts the moment for `n` items of `a`; the caller logs the collection.
fn begin(a: Animal, n: u32) {
    MOMENT.set(Some((get_time(), a, n)));
}

fn log_collect(items: u32) {
    crate::log::log("barn_collect", &format!("items={items} taps=1 secs={SECS}"));
}

/// A sweep crossing animal `i`: its basket goes to the pantry. Some((animal, items)) when it had any.
fn sweep_collect(save: &mut Save, awake: &[Animal], i: usize) -> Option<(Animal, u32)> {
    let n = save.collect_barn(awake[i]);
    (n > 0).then_some((awake[i], n))
}

/// Whether a tap collects: the hero (basket or animal); the other way is the sweep, there is no plate (#701, #768).
fn collects(s: Stall, hero_tap: bool) -> bool {
    hero_tap && s.basket > 0
}

/// Whether a tap lights the lantern: on a dark, empty stall the hero does the plate's job too (#701, #719).
fn lights_up(s: Stall, hero_tap: bool, plate_tap: bool) -> bool {
    (hero_tap || plate_tap) && s.basket == 0 && s.lit == 0
}

pub fn draw(save: &mut Save, store: &Store, jw: &Jewels, home: &mut homecoming::Homecoming) -> Option<Event> {
    if let Some(a) = HOME.get() {
        match home.draw(save, store, jw, a) {
            homecoming::Next::Stay(ev) => return ev,
            homecoming::Next::Leave(to) => {
                HOME.set(None);
                CLOCK.with_borrow_mut(|c| c.open = get_time());
                let level = save.progress.level().max(Animal::Hen.arrives());
                if let Some(i) = to.and_then(|a| save.barn.living(level).position(|b| b == a)) {
                    PICK.set(i);
                }
            }
        }
    }
    if save.hatch_egg() {
        HATCHED.set(Some((get_time(), false)));
        PICK.set(0); // the hen's stall, where the nest is
        store.write(save);
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = CLOCK.with_borrow(PlaceClock::elapsed);
    let level = save.progress.level();
    // a desktop launch straight in below the Barn's level still shows the hen
    let awake: Vec<Animal> = save.barn.living(level.max(Animal::Hen.arrives())).collect();
    let moving = moment();
    let pick = moving.map_or(PICK.get(), |(_, a, _)| a as usize).min(awake.len() - 1);
    let a = awake[pick];
    let mut ev = None;

    // the picker's sweep: a drag along the lockets collects every animal with a basket it crosses, then one moment
    let full: Vec<bool> = awake.iter().map(|&b| save.barn.stall(b).basket > 0).collect();
    let over = |p: Vec2| over_locket(&full, p, |i| lockets(&k, i), 32.0 * m);
    let mut sweep = SWEEP.take();
    let f = sweep::drive(&mut sweep, moving.is_none() && crate::pressed(), pointer(), sweep::finger_down(), 74.0 * m, over, |i| {
        if let Some(got) = sweep_collect(save, &awake, i) {
            crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
            // shortcut: only pop-1 (A) and pop-2 (B) are in key; swap in a rising E F# A B E' set once the sound agent makes it
            sfx::play(["pop-1", "pop-2"][GOT.with_borrow(Vec::len).min(1)]);
            POPS.with_borrow_mut(|p| p.push((get_time(), i)));
            GOT.with_borrow_mut(|g| g.push(got));
            store.write(save);
        }
        true
    });
    if f.began {
        GOT.with_borrow_mut(Vec::clear);
        POPS.with_borrow_mut(Vec::clear);
    }
    let swept = f.lifted == Some(true) || sweep.as_ref().is_some_and(Sweep::sweeping);
    if f.lifted == Some(true) && !save.swiped {
        save.swiped = true;
        store.write(save); // the hint must not replay if she is killed before some later write
    }
    SWEEP.set(sweep);
    if let (Some(true), Some((first, n))) = (f.lifted, GOT.with_borrow(|g| g.first().copied())) {
        PICK.set(first as usize);
        begin(first, n);
        log_collect(GOT.with_borrow(|g| g.iter().map(|q| q.1).sum()));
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
    // during the moment the item still shows in the basket until it pops out (a pinned shot collected nothing)
    let taken = moving.is_some() && CLOCK.with_borrow(|c| c.pinned).is_none();
    let t = moving.map(|(t, ..)| t);
    let items = moving.map_or(0, |(.., n)| if taken { n } else { s.basket.max(1) });
    let popped = (0..items).filter(|&j| t.is_some_and(|t| t >= 0.7 + j as f32 * GAP)).count() as u32;
    let in_basket = (s.basket + if taken { items } else { 0 }).saturating_sub(popped);
    let hero_tap = stall(jw, &k, big, a, &save.barn, s, in_basket, t, e, now);
    let offer = save.barn.offer && a == Animal::Hen;
    if offer {
        OFFERED.with_borrow_mut(|o| if *o < 0.0 { *o = get_time() });
    } else if !save.barn.offer {
        OFFERED.set(NEVER);
    }
    if a == Animal::Hen {
        nest(jw, big, &save.barn, offer, m, now);
    }
    if hero_tap && s.basket == 0 && s.lit > 0 {
        why_not(&format!("{} \u{2728}", line(a, s, sun))); // nothing to collect: wiggle and say why
    }
    if moving.is_none() {
        let chick = a == Animal::Hen && HATCHED.get().is_some();
        let (title, sub) = match (a == Animal::Hen, save.barn.egg_min) {
            _ if chick => (format!("{}'s chick", name(&save.barn, a)), "grows into a second hen".to_string()),
            (true, _) if offer => ("golden egg!".into(), "hatch it, or cook it".to_string()),
            (true, Some(min)) => ("golden egg".into(), format!("{} focused min to hatch", HATCH_MIN.saturating_sub(min))),
            _ => (name(&save.barn, a).to_string(), line(a, s, sun)),
        };
        place::plaque(big, &title, &sub, m);
        if let Some((at, false)) = HATCHED.get().filter(|_| !bubble_up() && a == Animal::Hen) {
            tell("a chick!!", vec2(big.center().x, big.y + big.h * 0.5));
            HATCHED.set(Some((at, true)));
        } else if !bubble_up() {
            if let Some(hello) = save.barn.greet(a) {
                tell(hello, vec2(big.center().x, big.y + big.h * 0.5));
                store.write(save);
            }
        }
    }

    // the picker: one gem locket per awake animal, then the next arrival asleep, then the barn door
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let project = save.barn.project(&save.research);
    let sleeping = Animal::ALL.get(Barn::awake(level.max(Animal::Hen.arrives())).count()).map(|a| a.arrives()).filter(|_| project.is_none());
    let slots = awake.len() + (project.is_some() || sleeping.is_some()) as usize + 1;
    place::first_tap(CLOCK.with_borrow(|c| c.open), (0..slots).map(|i| (lockets(&k, i), if i == pick { 29.0 } else { 25.0 } * m)), m);
    for i in 0..slots {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = lockets(&k, i);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if let Some(&b) = awake.get(i) {
            let st = save.barn.stall(b);
            let tap = Locket::new(c, r, if save.barn.shimmered(b) { Gem::VIOLET } else if st.lit > 0 { SUN as usize } else { 5 }).ring(chosen).lit(st.basket > 0 || (b == Animal::Hen && save.barn.offer)).draw(jw, &|c| {
                let g = c + vec2(0.0, r * 0.45);
                draw_ellipse(g.x, g.y, r * 0.66, r * 0.17, 0.0, HAY);
                draw_ellipse(g.x - r * 0.1, g.y - r * 0.03, r * 0.4, r * 0.08, 0.0, HAY_HI);
                beast(b, save.barn.shimmered(b), g, r * 1.2, 0.0, 0.0, 1.0)
            }).tapped;
            place::progress_ring(c, r, SUN as usize, fill(b, st), m);
            place::caption(c, r, name(&save.barn, b), chosen, 1.0, m);
            if let Some(u) = POPS.with_borrow(|p| p.iter().find(|q| q.1 == i).map(|q| (get_time() - q.0) as f32 / 0.45)).filter(|u| (0.0..1.0).contains(u)) {
                draw_circle_lines(c.x, c.y, (24.0 + 22.0 * ease(u)) * m, 2.5 * m * (1.0 - u), fade(WHITE, 0.9 * (1.0 - u)));
            }
            if tap && !swept && MOMENT.get().is_none() && i != pick {
                SWITCHED.set((pick, get_time()));
                PICK.set(i);
            }
        } else if let (Some(p), true) = (project, i == awake.len()) {
            // a learned blueprint's rolled locket: tap it to build, then to wait for the animal (#448)
            let stage = save.barn.stages[p as usize];
            let empty = stage == Stage::Empty;
            let tap = Locket::new(c, r, if empty { Gem::ROSE } else { SUN as usize })
                .ring(true)
                .lit(stage == Stage::Due)
                .draw(jw, &|q| icon::draw(if empty { Icon::Journal } else { Icon::Moon(icon::Phase::CRESCENT) }, q, 22.0 * m, CREAM))
                .tapped;
            if empty {
                place::progress_ring(c, r, Gem::ROSE, homecoming::share(&save.barn, p), m);
            }
            place::caption(c, r, if empty { homecoming::HOMES[p as usize] } else { "after focus" }, false, 1.0, m);
            if tap && !swept && MOMENT.get().is_none() {
                HOME.set(Some(p));
            }
        } else if let (Some(_), true) = (sleeping, i == awake.len()) {
            place::sleeping(jw, c, r, "study", false, "study a blueprint to meet someone new! \u{2728}", m);
        } else {
            door(jw, &k, c, r, now);
        }
    }

    if !save.swiped && moving.is_none() && !swept {
        let spots: Vec<Vec2> = (0..awake.len()).filter(|&i| full[i]).map(|i| lockets(&k, i)).collect();
        place::ghost(jw, &spots, e, m, now); // teaches the sweep, the way to collect by finger (#768)
    }
    // the plate: light a dark lantern; hidden otherwise (a basket is swept or tapped)
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    let mut plate_tap = false;
    if moving.is_none() && s.basket == 0 && s.lit == 0 {
        let why = needs_sun();
        let st = if sun < LIGHT_COST { State::Disabled { why: &why } } else { State::Normal };
        plate_tap = place::plate(jw, &k, "light the lantern", Gem::SUN, e, st);
    }
    // a lit stall has nothing to build: the tray offers its decor for starshine (#448)
    if moving.is_none() && !offer && s.lit > 0 {
        decor::tray(save, store, jw, &k, big, a);
    }
    // a golden egg waits for where it goes: the nest, or the pantry for cooking
    if offer && moving.is_none() {
        let rise = (1.0 - ease((e - 0.4) / 0.3)) * 40.0 * m;
        for (x, label, gem, keep) in [(20.0, "hatch it", SUN as usize, true), (148.0, "to the pantry", Gem::MINT, false)] {
            let r = k.r(x, 736.0, 124.0, 52.0);
            if e > 0.4 && Plate::new(Rect::new(r.x, r.y + rise, r.w, r.h), label, gem).draw(jw).tapped && save.barn.decide(keep) {
                crate::log::log("barn_golden", &format!("kept={keep}"));
                store.write(save);
            }
        }
    }
    // a dark lantern lights from the plate or the hero alike (#701)
    if lights_up(s, hero_tap, plate_tap) && moving.is_none() {
        if save.barn.light(a, &mut save.garden.mana, level) {
            crate::log::log("barn_light", &format!("animal={}", a.name()));
            store.write(save);
        } else {
            why_not(&needs_sun());
        }
    }
    if collects(s, hero_tap) && moving.is_none() {
        let had = s.basket;
        let n = save.collect_barn(a);
        if had > 0 {
            store.write(save);
        }
        if n > 0 {
            begin(a, n);
            log_collect(n);
        }
    }
    let pantry = k.p(330.0, 762.0);
    if e > 1.1 {
        // each item lands LAND timeline seconds after it left; the locket's clock is in real seconds
        let landings: Vec<(f32, bool)> = t.iter().flat_map(|&t| (0..items).map(move |j| ((t - j as f32 * GAP - LAND) / SPEED, true))).filter(|&(a, _)| a > -0.18).collect();
        // a real moment's items are already in the pantry and count as they land; a pinned shot's count as they land
        let landed = (0..items).filter(|&j| t.is_some_and(|t| t >= LAND + j as f32 * GAP)).count() as u32;
        let n = (save.barn.pantry.iter().sum::<u32>() + if taken { 0 } else { landed }).saturating_sub(if taken { items - landed } else { 0 });
        if place::pantry_locket(jw, pantry, n, &landings, m, now, &|c, w| good(a, c, w * 1.25, 1.0, 0.0)) {
            if level >= coven_meta::kitchen::wakes() {
                ev = Some(Event::OpenKitchen); // the Kitchen cooks with these goods
            } else {
                why_not(&format!("eggs keep for the kitchen, it wakes at moon {} \u{2728}", coven_meta::kitchen::wakes()));
            }
        }
    }
    if let Some(t) = t {
        hearts(big, m, t);
        for j in 0..items {
            collect_moment(jw, &k, big, pantry, a, t - j as f32 * GAP, now);
        }
    }
    ev
}

/// Desktop testing (a SIGILS_BANK run): `SIGILS_BARN=golden|egg|hatch|shimmer-chick` sets the hen's stall to a lit
/// lantern and that step of the golden egg, so each state can be shot. True when it is one of them.
pub(crate) fn seed_golden(save: &mut Save, step: &str) -> bool {
    let hen = Animal::Hen;
    if !["golden", "egg", "hatch", "shimmer-chick", "decor", "decor-all"].contains(&step) {
        return false;
    }
    save.progress.xp = save.progress.xp.max(coven_meta::xp::xp_for(hen.arrives()));
    save.garden.mana[SUN as usize] += LIGHT_COST;
    save.barn.light(hen, &mut save.garden.mana, save.progress.level());
    PICK.set(0);
    save.barn.greeted = [true; 4]; // her hello would cover the stall in the shot
    match step {
        "golden" => save.barn.offer = true,
        "egg" => save.barn.egg_min = Some(HATCH_MIN * 11 / 20),
        "hatch" => save.barn.egg_min = Some(HATCH_MIN),
        "decor" => save.starshine = 60,
        "decor-all" => save.barn.decor[hen as usize] = [true; 4],
        _ => save.barn.second_hen = Some(true),
    }
    true
}

/// A picture `w` wide, its bottom centre at `foot`, cropped at `keep` of its height to trim its painted ground.
fn standing(i: usize, foot: Vec2, w: f32, keep: f32, a: f32) {
    ART.with(|t| {
        let t = &t[i];
        let h = w * t.height() * keep / t.width();
        let source = Some(Rect::new(0.0, 0.0, t.width(), t.height() * keep));
        draw_texture_ex(t, foot.x - w / 2.0, foot.y - h, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), source, ..Default::default() });
    });
}

/// The golden egg over the hen's stall `r`: risen glowing from the basket while it waits (`offer`), then in its straw
/// nest front left with a ring of gold focus minutes, and once hatched the chick (and, for a few seconds, its shell and sparkles).
fn nest(jw: &Jewels, r: Rect, barn: &Barn, offer: bool, m: f32, now: f32) {
    let floor = r.bottom() - 84.0 * m;
    if offer {
        let u = ease(((get_time() - OFFERED.get()) as f32 / 0.8).clamp(0.0, 1.0));
        let c = basket_at(r, m).lerp(vec2(r.right() - 64.0 * m, r.y + r.h * 0.62), u);
        jw.glow(c, 50.0 * m, fade(GOLD, 0.5 + 0.1 * (now * 2.5).sin()));
        standing(8, c + vec2(0.0, 26.0 * m), 46.0 * m, 0.8, 1.0);
        for i in 0..6 {
            jewel::sparkle(c + Vec2::from_angle(i as f32 / 6.0 * TAU + now) * 40.0 * m, 4.0 * m * u, 0.0, GOLD);
        }
        return;
    }
    let hatched = barn.second_hen;
    if barn.egg_min.is_none() && hatched.is_none() {
        return;
    }
    let c = vec2(r.x + 52.0 * m, floor + 44.0 * m);
    draw_ellipse(c.x, c.y + 10.0 * m, 30.0 * m, 9.0 * m, 0.0, OUTLINE);
    draw_ellipse(c.x, c.y + 9.0 * m, 28.0 * m, 7.5 * m, 0.0, BALE_TOP);
    for j in 0..10 {
        let a = j as f32 / 10.0 * TAU;
        let p = c + vec2(a.cos() * 24.0, 9.0 + a.sin() * 6.0) * m;
        draw_ellipse(p.x, p.y - 1.0 * m, 4.0 * m, 0.7 * m, -0.4, BALE_BAND);
    }
    if let Some(min) = barn.egg_min {
        jw.glow(c - vec2(0.0, 10.0 * m), 34.0 * m, fade(GOLD, 0.45));
        standing(8, c + vec2(0.0, 10.0 * m), 44.0 * m, 0.8, 1.0);
        let ring = c - vec2(0.0, 16.0 * m);
        for i in 0..20 {
            let p = ring + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 20.0) * 40.0 * m;
            let on = (i as f32 + 0.5) / 20.0 <= min as f32 / HATCH_MIN as f32;
            let d = if on { 2.2 } else { 1.3 } * m;
            draw_ellipse(p.x, p.y, d, d, 0.0, if on { GOLD } else { fade(DIM_VIOLET, 0.8) });
        }
    } else if let Some(shimmer) = hatched {
        let u = HATCHED.get().map_or(1.0, |(at, _)| ((get_time() - at) as f32 / 1.6).clamp(0.0, 1.0));
        jw.glow(c - vec2(0.0, 16.0 * m), 46.0 * m, fade(if shimmer { GEMS[Gem::VIOLET] } else { GOLD }, 0.4));
        standing(9 + shimmer as usize, c + vec2(0.0, 10.0 * m), 66.0 * m * pop(u, 0.0, 0.5), 0.86, 1.0);
        if u < 1.0 {
            for i in 0..2 {
                let side = if i == 0 { -1.0 } else { 1.0 };
                let p = c + vec2(side * (14.0 + 40.0 * ease(u)) * m, -(16.0 + 30.0 * (u * 3.1).sin().max(0.0)) * m + 30.0 * u * u * m);
                draw_ellipse(p.x, p.y, 11.0 * m, 7.0 * m, side * (0.4 + 3.0 * u), fade(CREAM, 1.0 - u));
            }
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + now * 0.5;
            jewel::sparkle(c - vec2(0.0, 16.0 * m) + Vec2::from_angle(a) * 40.0 * m, 4.5 * m * if u < 1.0 { 1.0 } else { 0.0 }, 0.0, if i % 2 == 0 { GOLD } else { WHITE });
        }
    }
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

/// The picked animal's stall in the hero arch `r`, with `shown` goods in its basket. The arch never moves: only the
/// animal, the lantern's flame and the dust in its light do. `t` is the collect moment, if it's running. True when
/// the basket or the animal is tapped.
#[allow(clippy::too_many_arguments)]
fn stall(jw: &Jewels, k: &Mock, r: Rect, who: Animal, barn: &Barn, s: Stall, shown: u32, t: Option<f32>, e: f32, now: f32) -> bool {
    let m = k.m;
    let pts = lancet_pts(r);
    stall_back(jw, &pts, r, fill(who, s), s.lit > 0, t, m, now);
    decor::draw_back(jw, &pts, r, &barn.decor[who as usize], m, now);
    // the animal: the gentlest breath; a squash and two hops in the moment; a happy hop when tapped (no stat changes);
    // picking another cross-fades them
    let (squash, hop) = t.map_or((0.0, 0.0), |t| {
        let sq = (1.0 - ((t - 0.5) / 0.2).abs()).max(0.0) * 0.06 - (1.0 - ((t - 0.78) / 0.12).abs()).max(0.0) * 0.04;
        let hop = ((t - 0.85) / 0.45).clamp(0.0, 1.0);
        let hop2 = ((t - 1.3) / 0.3).clamp(0.0, 1.0);
        (sq, (hop * std::f32::consts::PI).sin() * 12.0 + (hop2 * std::f32::consts::PI).sin() * 5.0)
    });
    let hop = hop + (((get_time() - HOPPED.get()) as f32 / 0.45).clamp(0.0, 1.0) * std::f32::consts::PI).sin() * 10.0;
    let breath = (now * 1.4).sin() * 0.008;
    let arrive = pop(e, 0.45, 0.45);
    let (prev, at) = SWITCHED.get();
    let su = ((get_time() - at) / 0.32).clamp(0.0, 1.0) as f32;
    let foot = vec2(r.center().x - 22.0 * m, r.bottom() - 54.0 * m);
    let animal_tap = t.is_none() && tapped(Rect::new(foot.x - 70.0 * m, foot.y - 150.0 * m, 140.0 * m, 150.0 * m));
    let hero_tap = t.is_none() && (animal_tap || tapped(round_hit(basket_at(r, m) - vec2(0.0, 10.0 * m), 40.0 * m)));
    if animal_tap && shown > 0 {
        HOPPED.set(get_time()); // hops and collects
    }
    if hero_tap {
        PRESSED.set((get_time(), shown == 0 && s.lit > 0)); // a dark lantern lights, so it doesn't wiggle
    }
    let (at, idle_tap) = PRESSED.get();
    let (press, wiggle) = place::press(at, idle_tap);
    let wiggle = wiggle * m;
    draw_ellipse(foot.x, foot.y - 4.0 * m, 82.0 * m * (1.0 - hop / 60.0), 12.0 * m, 0.0, fade(BLACK, 0.22));
    if su < 1.0 {
        beast(Animal::ALL[prev], barn.shimmered(Animal::ALL[prev]), foot, 190.0 * m * (1.0 + 0.04 * su), 0.0, 0.0, 1.0 - su);
    }
    beast(who, barn.shimmered(who), foot + vec2(wiggle, -hop * m), 190.0 * m * press * (0.92 + 0.08 * ease(su)) * arrive, squash, breath, ease(su) * arrive.min(1.0));
    if su < 1.0 {
        for i in 0..8 {
            let q = foot + vec2(0.0, -80.0 * m) + Vec2::from_angle(i as f32 * TAU / 8.0) * (40.0 + 50.0 * su) * m;
            jewel::sparkle(q, 7.0 * m * (1.0 - su), 0.0, fade(WHITE, 1.0 - su));
        }
    }
    basket(r, who, shown, m);
    place::hero_frame(jw, &pts, SUN as usize, m, now);
    hero_tap
}

#[allow(clippy::too_many_arguments)]
fn stall_back(jw: &Jewels, pts: &[Vec2], r: Rect, f: f32, lit: bool, t: Option<f32>, m: f32, now: f32) {
    let shoulder = r.y + r.w * 0.62;
    let floor = r.bottom() - 84.0 * m;
    let lc = vec2(r.center().x, r.y + 92.0 * m);
    jw.glow(r.center(), r.w * 0.95, fade(if lit { LAMP } else { PINK }, 0.22));
    // the back wall: night purple at the top to deep plum, warmed toward rose where a lit lantern reaches
    place::hero_fill(r, pts, |p| {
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
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.35) / 0.6).abs()).max(0.0));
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
    for i in 0..24 {
        let p = lc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / 24.0) * ring_r;
        let on = (i as f32 + 0.5) / 24.0 <= f;
        if on {
            draw_circle(p.x, p.y, 4.0 * m, fade(GEMS[SUN as usize], 0.25));
        }
        draw_circle(p.x, p.y, if on { 2.2 } else { 1.3 } * m, if on { GEMS[SUN as usize] } else { fade(DIM_VIOLET, if lit { 1.0 } else { 0.5 }) });
    }
    // the end of the moment: a spark sweeps round the ring, ready for the next focus
    if let Some(t) = t.filter(|t| (2.9..3.6).contains(t)) {
        let u = (t - 2.9) / 0.7;
        jewel::sparkle(lc + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + u * TAU) * ring_r, 8.0 * m * (1.0 - u * 0.5), 0.0, WHITE);
    }
    // the brass lantern: cap, glass with its flame (dark glass when unlit), cage, base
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
}

fn basket(r: Rect, who: Animal, shown: u32, m: f32) {
    // the woven basket front right, its goods peeking out
    let bc = basket_at(r, m);
    for j in 0..shown {
        good(who, bc + vec2((j as f32 - (shown as f32 - 1.0) / 2.0) * 17.0 * m, -22.0 * m), 22.0 * m, 1.0, 0.0);
    }
    let (w0, w1, bh) = (60.0 * m, 46.0 * m, 34.0 * m);
    let top = bc.y - 16.0 * m;
    let body = [vec2(bc.x - w0 / 2.0, top), vec2(bc.x + w0 / 2.0, top), vec2(bc.x + w1 / 2.0, top + bh), vec2(bc.x - w1 / 2.0, top + bh)];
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
    draw_ellipse(bc.x, top, w0 / 2.0 + 1.5 * m, 5.5 * m, 0.0, OUTLINE);
    draw_ellipse(bc.x, top, w0 / 2.0, 4.0 * m, 0.0, PAIL_RIM);
}

/// An animal with its painted grass trimmed off, its feet at `foot`, `w` wide. `squash` > 0 squashes, `breath`
/// stretches it a hair; both keep the feet planted.
fn beast(who: Animal, shimmer: bool, foot: Vec2, w: f32, squash: f32, breath: f32, a: f32) {
    let i = who as usize;
    ART.with(|t| {
        let t = &t[art_index(who, shimmer)];
        let (sx, sy) = (1.0 + squash - breath * 0.5, 1.0 - squash + breath);
        let keep = t.height() * ANIMAL_GROUND[i];
        let (dw, dh) = (w * sx, w * keep / t.width() * sy);
        let source = Some(Rect::new(0.0, 0.0, t.width(), keep));
        draw_texture_ex(t, foot.x - dw / 2.0, foot.y - dh, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(dw, dh)), source, ..Default::default() });
    });
}

/// Where `who`'s picture sits in `ART`: the shimmer one once it has shimmered.
fn art_index(who: Animal, shimmer: bool) -> usize {
    who as usize + if shimmer { 11 } else { 0 }
}

/// `who`'s shimmer picture (the herbarium's barn page).
pub(super) fn shimmer_art(who: Animal) -> Texture2D {
    ART.with(|t| t[art_index(who, true)].clone())
}

/// `who`'s whole picture centred on `c`, `h` tall (the coop study's hen).
pub(super) fn portrait(who: Animal, c: Vec2, h: f32, a: f32) {
    ART.with(|t| {
        let t = &t[who as usize];
        let w = h * t.width() / t.height();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// One of `who`'s goods centred on `c`, `w` wide, turned `tilt` radians.
pub(super) fn good(who: Animal, c: Vec2, w: f32, a: f32, tilt: f32) {
    draw_good(who, c, vec2(w, f32::INFINITY), a, tilt);
}

/// Fit a pantry ingredient inside a square on a recipe or plate.
pub(super) fn good_icon(who: Animal, c: Vec2, side: f32) {
    draw_good(who, c, Vec2::splat(side), 1.0, 0.0);
}

fn draw_good(who: Animal, c: Vec2, bounds: Vec2, a: f32, tilt: f32) {
    let i = who as usize;
    ART.with(|t| {
        let t = &t[4 + i];
        // The shell filled roughly two thirds of the old nest picture. Keep its size in the basket and in flight.
        let w = (if who == Animal::Hen { bounds.x * 0.64 } else { bounds.x }).min(bounds.y * t.width() / t.height());
        let h = w * t.height() / t.width();
        draw_texture_ex(t, c.x - w / 2.0, c.y - h / 2.0, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: tilt, ..Default::default() });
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

/// A fan of hearts from the animal as it hops in the collect moment, `t` seconds in.
fn hearts(r: Rect, m: f32, t: f32) {
    if (0.85..1.9).contains(&t) {
        let u = (t - 0.85) / 1.05;
        for i in 0..5 {
            let q = vec2(r.center().x - 22.0 * m, r.y + r.h * 0.5) + Vec2::from_angle(-2.3 + i as f32 * 0.4) * (30.0 + 70.0 * ease(u)) * m;
            super::feed::heart(q, (7.0 - 2.0 * u) * m, fade(HEART_PINK, 1.0 - u));
        }
    }
}

/// One item of the collect moment over the stall `r` (the animal squashes and the lantern flares in `stall`): it pops out of
/// the basket with a splash crown and a ring, two hops and a fan of hearts, then it sails up over the stall and down
/// into the pantry, tilting. Milk leaves a little milky way; the others a trail of sparkles.
fn collect_moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, who: Animal, t: f32, now: f32) {
    let m = k.m;
    let bc = basket_at(r, m) - vec2(0.0, 30.0 * m);
    let tint = TINT[who as usize];
    let t0 = 0.7;
    if t < t0 {
        return;
    }
    let rest = bc + vec2(0.0, -70.0 * m);
    let s = pop(t, t0, 0.35);
    // the splash crown as it pops: droplets arcing out and falling, and a ring
    let su = (t - t0) / 0.6;
    if su < 1.0 {
        for i in 0..9 {
            let v = Vec2::from_angle(-std::f32::consts::PI * (0.1 + 0.8 * i as f32 / 8.0)) * (60.0 + 30.0 * jewel::hash(77, i)) * m;
            let q = bc + v * su + vec2(0.0, 140.0 * m * su * su);
            draw_circle(q.x, q.y, (3.6 - 2.4 * su) * m, fade(tint, 1.0 - su));
        }
        draw_circle_lines(bc.x, bc.y, 40.0 * m * ease(su), 2.0 * m * (1.0 - su), fade(tint, 0.8 * (1.0 - su)));
    }
    // its flight: up over the stall and down into the pantry
    let f0 = 1.5;
    let fu = ((t - f0) / (LAND - f0)).clamp(0.0, 1.0);
    let path = |u: f32| {
        let e = ease(u);
        let ctrl = vec2(k.p(120.0, 0.0).x, k.p(0.0, -60.0).y);
        rest * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
    };
    // the trail: stars sown along the path, each fading 2.4 s after the item passed it
    let milky = who == Animal::Cow;
    for i in 0..64 {
        let u = i as f32 / 64.0;
        let age = t - (f0 + u * (LAND - f0));
        if !(0.0..2.4).contains(&age) || (!milky && i % 3 != 0) {
            continue;
        }
        let q = path(u) + vec2(jewel::hash(90, i) - 0.5, jewel::hash(95, i) - 0.5) * 30.0 * m;
        let al = (1.0 - age / 2.4) * (0.6 + 0.4 * (now * 6.0 + i as f32).sin());
        if milky {
            draw_circle(q.x, q.y, 11.0 * m, fade(MILK, 0.16 * al));
        }
        if i % 3 == 0 {
            jewel::sparkle(q, 8.0 * m * al, 0.0, fade(WHITE, al));
        } else {
            draw_circle(q.x, q.y, 2.0 * m, fade(WHITE, al));
        }
    }
    if t >= LAND {
        return;
    }
    let bob = if fu <= 0.0 { (t * 5.0).sin() * 3.0 * m } else { 0.0 };
    let p = path(fu) + vec2(0.0, bob);
    let w = 34.0 * m * s * (1.0 - 0.45 * ease(fu));
    let tilt = if fu > 0.0 { (fu * std::f32::consts::PI * 2.0).sin() * 0.25 } else { (t * 4.0).sin() * 0.08 };
    jw.glow(p, w * 2.0, fade(tint, 0.45));
    good(who, p, w, 1.0, tilt);
    if fu <= 0.0 && s > 0.9 {
        jewel::sparkle(p + vec2(w * 0.6, -w * 0.8), 7.0 * m * (0.6 + 0.4 * (now * 4.0).sin()), 0.0, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plaque_says_what_the_animal_is_doing() {
        let _serial = crate::ui::local::serial();
        let hen = Animal::Hen;
        assert_eq!(line(hen, Stall::default(), 1), "1/3 sun to light");
        assert!(!line(hen, Stall::default(), 1).contains("light the lantern"), "the plate says that");
        assert_eq!(line(hen, Stall { lit: 3, done_min: 19, basket: 0 }, 0), "egg in 6 focused min");
        assert_eq!(line(Animal::Cow, Stall { lit: 2, done_min: 0, basket: 1 }, 0), "milk waiting");
        assert_eq!(line(hen, Stall { lit: 0, done_min: 0, basket: 3 }, 0), "basket full \u{2728}");
        assert_eq!(fill(hen, Stall { lit: 0, done_min: 10, basket: 0 }), 0.0, "a dark lantern shows no progress");
    }

    #[test]
    fn a_shimmer_animal_draws_its_shimmer_art() {
        let _serial = crate::ui::local::serial();
        assert_eq!(art_index(Animal::Cow, false), Animal::Cow as usize);
        assert_eq!(art_index(Animal::Cow, true), 11 + Animal::Cow as usize);
    }

    #[test]
    fn the_hero_tap_collects_and_does_nothing_on_an_empty_basket() {
        let _serial = crate::ui::local::serial();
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
    fn a_sweep_only_crosses_full_lockets_and_collects_each_basket_once() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let centre = |i: usize| lockets(&k, i);
        let full = [true, false, true];
        assert_eq!(over_locket(&full, centre(0), centre, 32.0), Some(0));
        assert_eq!(over_locket(&full, centre(1), centre, 32.0), None, "an empty locket isn't crossed");
        assert_eq!(over_locket(&full, centre(2) + vec2(40.0, 0.0), centre, 32.0), None, "out of reach");
        let awake = [Animal::Hen, Animal::Cow, Animal::Bees];
        let mut save = Save::new();
        save.barn.egg_min = Some(0); // no golden egg rolls in this one
        save.barn.stalls[0].basket = 2;
        assert_eq!(sweep_collect(&mut save, &awake, 0), Some((Animal::Hen, 2)));
        assert_eq!(sweep_collect(&mut save, &awake, 0), None, "the basket is empty now");
        assert_eq!(save.barn.pantry[0], 2);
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
