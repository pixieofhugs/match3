//! "Barn" (#438, #1263): the whole barn on one screen. One wide interior (plank walls, a moonlit window, straw) with a stall
//! for every awake animal, laid out as the Garden's bed is (`place::rows`): each holds its animal, its basket and its
//! lantern with a ring of focus minutes. A tap on a full basket or one sweep across the barn collects; a tap on a dark
//! lantern lights it; a hold shows the stall's card.
pub(crate) mod homecoming;
pub(super) mod decor;

use crate::frame::Kit;
use super::place::{self, ease, pop, PlaceClock};
use crate::ui::local::Local;
use crate::ui::state::NEVER;
use super::*;
use crate::store::Store;
use coven_meta::barn::{Animal, Barn, Stall, HATCH_MIN, LIGHT_COST, SUN};
use coven_meta::Save;
use super::sweep::{self, Sweep};

/// Seconds from a good lifting to its landing, and the spacing between goods in a basket.
const FLIGHT: f32 = 0.59;
const GAP: f32 = 0.085;
const RECEIPT: f32 = 1.05;
/// How long after the basket before it a swept basket's goods lift, so they fly one basket after another.
const BASKET_GAP: f64 = 0.08;
/// Stalls 112 mock px apart, rows 105 apart, so a back animal shows over the heads of the front row.
const PITCH: f32 = 112.0;
const ROW_LIFT: f32 = 105.0;
/// A stall's tap and sweep box around its foot, in mock px at full size.
const STALL: [f32; 4] = [-56.0, -170.0, 112.0, 200.0];

#[derive(Clone, Copy)]
struct Pickup {
    animal: Animal,
    count: u32,
    from: Vec2,
    start: f64,
    /// The pop sound, played as the goods lift.
    pop: Option<&'static str>,
}

impl Pickup {
    fn last_landing(self) -> f32 {
        FLIGHT + self.count.saturating_sub(1) as f32 * GAP
    }
}

/// Each good's splash colour: egg, milk, honey, wool.
const TINT: [Color; 4] = [COAT_CREAM, MILK, HONEY, MOONLIT];
/// Each animal's name, on its stall and card.
pub(crate) const NAMES: [&str; 4] = ["Pip", "Clover", "the Hums", "Nimbus"];

/// `a`'s name: the one she gave it, or its default.
pub(crate) fn name(barn: &Barn, a: Animal) -> &str {
    Some(barn.names[a as usize].as_str()).filter(|n| !n.is_empty()).unwrap_or(NAMES[a as usize])
}

/// The animals that get a stall: those living here (none asleep, no empty or locked stalls), the hen even on a desktop launch below the Barn's level.
fn awake(barn: &Barn, level: u32) -> Vec<Animal> {
    barn.living(level.max(Animal::Hen.arrives())).collect()
}

/// The animal whose stall the decor tray dresses: the last one tapped.
static PICK: Local<usize> = Local::new(0);
static CLOCK: Local<PlaceClock> = Local::new(PlaceClock::new());
/// The home whose building or arrival fills the screen (#448), from an arrival due on opening or Research's "build it".
static HOME: Local<Option<Animal>> = Local::new(None);
/// A home Research's "build it" asked for (#577), shown when the Barn next opens.
static ASKED: Local<Option<Animal>> = Local::new(None);
/// When the golden egg first rose from the basket (-9 while none waits), for its rise.
static OFFERED: Local<f64> = Local::new(NEVER);
/// The chick hatched this visit: (when, whether its bubble has been said). It is the hen's card until she leaves.
static HATCHED: Local<Option<(f64, bool)>> = Local::new(None);
/// The animal that just moved in and when, for its stall to slide in.
static SLID: Local<(usize, f64)> = Local::new((0, NEVER));
/// When a stall was last tapped (it presses down for 80 ms), its slot, and whether it had nothing to do (it wiggles).
static PRESSED: Local<(f64, usize, bool)> = Local::new((NEVER, 0, false));
static PICKUPS: Local<Vec<Pickup>> = Local::new(Vec::new());
static SWEEP: Local<Option<Sweep>> = Local::new(None);
static LAND_AT: Local<Option<f64>> = Local::new(None);
static SWEEP_TOTAL: Local<(u32, f64)> = Local::new((0, 0.0));
thread_local! {
    /// The animals (hen, cow, hive, sheep), then their goods (egg, milk, honey, wool), then the golden egg, the chick and the shimmer chick, then the shimmer animals, then the moth tailor, then the Circle props (`prop`).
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
        include_bytes!("../../art/barn/shimmer-hen.png").as_slice(),
        include_bytes!("../../art/barn/shimmer-cow.png").as_slice(),
        include_bytes!("../../art/barn/shimmer-hive.png").as_slice(),
        include_bytes!("../../art/barn/shimmer-sheep.png").as_slice(),
        include_bytes!("../../art/barn/moth-tailor.png").as_slice(),
        include_bytes!("../../art/barn/props/stall.png").as_slice(),
        include_bytes!("../../art/barn/props/basket.png").as_slice(),
        include_bytes!("../../art/barn/props/basket-some.png").as_slice(),
        include_bytes!("../../art/barn/props/basket-full.png").as_slice(),
        include_bytes!("../../art/kitchen/props/pot.png").as_slice(),
        include_bytes!("../../art/kitchen/props/pot-bubbling.png").as_slice(),
        include_bytes!("../../art/kitchen/props/apron.png").as_slice(),
        include_bytes!("../../art/kitchen/props/stove.png").as_slice(),
        include_bytes!("../../art/caves/moon-forge.png").as_slice(),
        include_bytes!("../../art/caves/charm-bench.png").as_slice(),
        include_bytes!("../../art/caves/charm-bench-charms.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)))
    .into_iter()
    .collect();
}

/// Circle props in `ART` after the moth tailor (#588): the barn's stall and baskets, the kitchen's pot, bubbling pot, apron and stove, the caves' forge and benches.
pub(super) mod prop {
    pub const STALL: usize = 16;
    pub const BASKET: usize = 17; // then some, then full
    pub const POT: usize = 20; // then bubbling
    pub const APRON: usize = 22;
    pub const STOVE: usize = 23;
    pub const FORGE: usize = 24;
    pub const BENCH: usize = 25; // then with charms
}

/// Circle prop `i` (see `prop`), shared by the Barn, Kitchen and Caves so the three screens cost one texture list.
pub(super) fn prop(i: usize) -> Texture2D {
    ART.with(|t| t[i].clone())
}

/// The Barn is opening: its stalls pop in from now (or held `held` seconds in, for shots).
pub fn open(held: Option<f32>, ready: Option<Animal>, due: Option<Animal>) {
    HATCHED.set(None);
    HOME.set(due.or(ASKED.take())); // an animal whose focus has come walks in first
    if let Some(a) = ready {
        PICK.set(a as usize); // the first animal with a basket, else the first dark one: the decor tray dresses it
    }
    PICKUPS.with_borrow_mut(Vec::clear);
    LAND_AT.set(None);
    SWEEP.set(None);
    SWEEP_TOTAL.set((0, 0.0));
    CLOCK.with_borrow_mut(|c| {
        c.pinned = None;
        c.open(held);
    });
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
pub fn pin_moment(save: &mut Save, t: f32) {
    if let Some(a) = Animal::ALL.into_iter().find(|&a| save.barn.stall(a).basket > 0) {
        let count = save.collect_barn(a, crate::screens::place::today());
        PICK.set(a as usize);
        PICKUPS.with_borrow_mut(|v| v.push(Pickup { animal: a, count, from: Mock::new().p(274.0, 486.0), start: get_time(), pop: None }));
        CLOCK.with_borrow_mut(|c| c.pin(t));
    }
}

/// The stall's line: what the animal is doing.
fn line(a: Animal, s: Stall, sun: u32) -> String {
    match (s.basket, s.lit) {
        (b, _) if b >= a.basket() => "basket full \u{2728}".into(),
        (1.., _) => format!("{} waiting", a.makes()),
        (_, 0) => format!("{sun}/{LIGHT_COST} {} to light", colour_name(SUN)),
        _ => format!("{} in {} focused min", a.makes(), a.minutes() - s.done_min),
    }
}

/// The card a hold on `a`'s stall shows; the hen's golden egg and chick come first.
fn card(barn: &Barn, a: Animal, s: Stall, sun: u32) -> String {
    let who = name(barn, a);
    match (a == Animal::Hen, barn.egg_min) {
        (true, _) if HATCHED.get().is_some() => format!("{who}'s chick \u{b7} grows into a second hen"),
        (true, _) if barn.offer => "golden egg! hatch it, or cook it".into(),
        (true, Some(min)) => format!("golden egg \u{b7} {} focused min to hatch", HATCH_MIN.saturating_sub(min)),
        _ => format!("{who} \u{b7} {}", line(a, s, sun)),
    }
}

/// The happy noise `a` makes when petted; the sheep's is not made yet (#1250).
fn pet_sound(a: Animal) -> Option<&'static str> {
    match a {
        Animal::Hen => Some("pet-hen"),
        Animal::Cow => Some("pet-cow"),
        Animal::Bees => Some("pet-bee"),
        _ => None,
    }
}

/// What a tap on the dark lantern says when she cannot pay.
fn needs_sun() -> String {
    format!("the lantern {}", needs_mana(LIGHT_COST, SUN))
}

/// How far a lit animal is toward its next item (0..1); a dark lantern shows none.
fn fill(a: Animal, s: Stall) -> f32 {
    if s.lit == 0 { 0.0 } else { s.done_min as f32 / a.minutes() as f32 }
}

/// Where `spot`'s basket sits, and where its goods lift from.
fn basket_at((foot, sc): (Vec2, f32), m: f32) -> Vec2 {
    foot + vec2(28.0, -12.0) * sc * m
}

/// Where stall `i`'s lantern hangs: a front row's glass sits between the back baskets' feet and the front heads, so it reads as the front row's (#1275, #1311).
fn lantern_at(spots: &[(Vec2, f32)], i: usize, m: f32) -> Vec2 {
    let (foot, sc) = spots[i];
    let drop = if spots.iter().any(|s| s.0.y < foot.y) { 80.0 } else { 150.0 };
    foot + vec2(0.0, -drop) * sc * m
}

/// The stall a tap at `p` acts on: a lantern's glass and cap (16 mock px, not the focus ring) win over the stall
/// boxes, front-most first (a lantern's glass wins over a neighbour's stall box).
fn tapped_at(spots: &[(Vec2, f32)], p: Vec2, m: f32) -> Option<usize> {
    (0..spots.len()).rev().find(|&i| lantern_at(spots, i, m).distance(p) <= 16.0 * spots[i].1 * m).or_else(|| place::spot_at(spots, p, m, STALL))
}

/// What a tap on a stall does.
#[derive(Debug, PartialEq)]
enum Act {
    Collect,
    Light,
    Nothing,
}

fn tap_act(s: Stall) -> Act {
    if s.basket > 0 {
        Act::Collect
    } else if lightable(s) {
        Act::Light
    } else {
        Act::Nothing
    }
}

/// When a pickup queued at `now` starts (`BASKET_GAP` after the last), and whether it follows the last closely.
fn queue_at(last: Option<f64>, now: f64) -> (f64, bool) {
    let start = last.map_or(now, |l| now.max(l + BASKET_GAP));
    (start, last.is_some_and(|l| start - l < 0.5))
}

/// Empties `a`'s basket into the pantry and sends its goods flying from `from`; the items that reached the pantry.
fn collect(save: &mut Save, store: &Store, a: Animal, from: Vec2) -> u32 {
    let had = save.barn.stall(a).basket;
    let count = save.collect_barn(a, crate::screens::place::today());
    if had > 0 {
        store.write(save); // a golden egg can take the only egg
    }
    if count > 0 {
        let now = get_time();
        PICKUPS.with_borrow_mut(|v| {
            let (start, quick) = queue_at(v.last().map(|p| p.start), now);
            // shortcut: only pop-1 (A) and pop-2 (B) are in key; swap in a rising E F# A B E' set once the sound agent makes it
            let pickup = Pickup { animal: a, count, from, start, pop: Some(if quick { "pop-2" } else { "pop-1" }) };
            if !crate::ui::motion::reduced() {
                let due = start + pickup.last_landing() as f64;
                LAND_AT.set(Some(LAND_AT.get().map_or(due, |old| old.max(due))));
            }
            v.push(pickup);
        });
        crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
    }
    count
}

fn log_collect(count: u32, started: f64) {
    if count == 0 {
        return;
    }
    let secs = LAND_AT.get().map_or(0.0, |end| (end - started).max(0.0));
    crate::log::log("barn_collect", &format!("items={count} taps=1 secs={secs:.2}"));
}

/// Lights `a`'s lantern, spending sun mana (`Barn::light`); false when she cannot pay.
fn light(save: &mut Save, store: &Store, a: Animal, level: u32) -> bool {
    let lit = save.barn.light(a, &mut save.garden.mana, level);
    if lit {
        crate::log::log("barn_light", &format!("animal={}", a.name()));
        store.write(save);
    }
    lit
}

/// Whether a tap on a stall lights its lantern: dark with nothing in the basket (a full basket collects first).
fn lightable(s: Stall) -> bool {
    s.lit == 0 && s.basket == 0
}

/// The barn, with the starshine jars over it when they are open (#1378): the page's taps sleep under them.
pub fn draw(kit: &Kit, save: &mut Save, home: &mut homecoming::Homecoming) -> Option<Event> {
    let open = super::jars::is_open();
    let ev = control::asleep(open, || page(kit, save, home));
    if open {
        super::jars::draw(kit, save, Mock::new().p(195.0, 86.0));
    }
    ev
}

fn page(kit: &Kit, save: &mut Save, home: &mut homecoming::Homecoming) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    if let Some(a) = HOME.get() {
        match home.draw(save, store, jw, a) {
            homecoming::Next::Stay(ev) => return ev,
            homecoming::Next::Leave(to) => {
                HOME.set(None);
                if let Some(a) = to {
                    SLID.set((a as usize, get_time())); // its stall slides in
                    PICK.set(a as usize);
                }
            }
        }
    }
    if save.hatch_egg() {
        HATCHED.set(Some((get_time(), false)));
        store.write(save);
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = CLOCK.with_borrow(PlaceClock::elapsed);
    let level = save.progress.level();
    let awake = awake(&save.barn, level);
    let n = awake.len();
    let clock = get_time();
    let pinned = CLOCK.with_borrow(|c| c.pinned);
    let age = |p: &Pickup| pinned.unwrap_or((clock - p.start) as f32);
    if let Some(due) = LAND_AT.get().filter(|&due| clock >= due) {
        LAND_AT.set(None);
        if !crate::ui::motion::reduced() && clock - due < 0.12 {
            sfx::play("land");
        }
    }
    PICKUPS.with_borrow_mut(|v| {
        if SWEEP.with_borrow(Option::is_none) && v.iter().all(|p| age(p) > RECEIPT + if crate::ui::motion::reduced() { 0.0 } else { p.last_landing() }) {
            v.clear();
        }
        for p in v.iter_mut().filter(|p| age(p) >= 0.0) {
            if let Some(s) = p.pop.take().filter(|_| pinned.is_none()) {
                sfx::play(s); // each basket pops as it lifts
            }
        }
    });
    let mut ev = None;

    // the stalls: the front row on the floor, and the animal that just moved in slides in
    let rows = n.div_ceil(3).clamp(1, 3);
    let big = k.r(14.0, 100.0, 362.0, 380.0 + 120.0 * (rows - 1) as f32); // a taller barn for a back row
    let base = vec2(big.center().x, big.bottom() - 74.0 * m);
    let mut spots = place::rows(n, base, m, PITCH, ROW_LIFT);
    let (slid, at) = SLID.get();
    if let Some(i) = awake.iter().position(|&a| a as usize == slid) {
        spots[i].0.x += (1.0 - ease((clock - at) as f32 / 0.6)) * 150.0 * m;
    }
    let from = |i: usize| basket_at(spots[i], m) - vec2(0.0, 22.0 * m);
    let body = |i: usize| spots[i].0 - vec2(0.0, 40.0 * spots[i].1 * m);

    // Each crossed basket is credited and starts flying on this frame.
    let full: Vec<bool> = awake.iter().map(|&b| save.barn.stall(b).basket > 0).collect();
    let mut sweep = SWEEP.take();
    // every stall counts, so a press stays a rub until it leaves its stall (#1250); only full baskets are collected
    let over = |p: Vec2| place::spot_at(&spots, p, m, STALL);
    let f = sweep::drive(&mut sweep, crate::pressed(), pointer(), sweep::finger_down(), PITCH * m, over, |i| {
        if !full[i] {
            return true;
        }
        let got = collect(save, store, awake[i], from(i));
        let (count, started) = SWEEP_TOTAL.get();
        SWEEP_TOTAL.set((count + got, started));
        true
    });
    if f.began {
        SWEEP_TOTAL.set((0, clock));
    }
    let swept = f.lifted == Some(true) || sweep.as_ref().is_some_and(Sweep::sweeping);
    SWEEP.set(sweep);
    if f.lifted == Some(true) {
        let (count, started) = SWEEP_TOTAL.take();
        log_collect(count, started);
        if count > 0 && !save.swiped {
            save.swiped = true;
            store.write(save); // the hint must not replay if she is killed before some later write
        }
    }
    let sun = save.garden.mana[SUN as usize];

    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    if header(jw, &k, "the barn", true, Some((SUN, sun))) {
        ev = Some(Event::Back);
    }

    stage::part(1, Rect::new(big.x - 6.0 * m, big.y - 16.0 * m, big.w + 12.0 * m, big.h + 32.0 * m));
    lights(&k, now);
    let floor = base.y - ROW_LIFT * m * (rows - 1) as f32 - 12.0 * m;
    let lamps: Vec<Vec2> = (0..n).filter(|&i| save.barn.stall(awake[i]).lit > 0).map(|i| lantern_at(&spots, i, m)).collect();
    barn_back(jw, big, floor, &lamps, vec2(big.center().x, big.y + 112.0 * m), m, now);
    let offer = save.barn.offer;
    if offer {
        OFFERED.with_borrow_mut(|o| if *o < 0.0 { *o = get_time() });
    } else {
        OFFERED.set(NEVER);
    }
    let pickup_age = |a| PICKUPS.with_borrow(|v| v.iter().rev().find(|p| p.animal == a).map(age)).filter(|&t| t >= 0.0);
    let (pressed_at, pressed_i, wiggles) = PRESSED.get();
    let picked = awake.iter().position(|&a| a as usize == PICK.get());
    for (i, &a) in awake.iter().enumerate() {
        let s = save.barn.stall(a);
        let reaction = pickup_age(a).filter(|&t| !crate::ui::motion::reduced() && t < 0.46);
        let press = place::press(pressed_at, wiggles && pressed_i == i);
        stall(jw, spots[i], lantern_at(&spots, i, m), m, a, &save.barn, s, reaction, press, pop(e, 0.45 + 0.1 * i as f32, 0.45), place::pet_squash(i), now);
        if a == Animal::Hen {
            nest(jw, spots[i], m, &save.barn, offer, now);
        }
    }
    for (i, &a) in awake.iter().enumerate() {
        name_tag(spots[i], m, &save.barn, a, picked == Some(i) && save.barn.stall(a).lit > 0); // over every stall: a front panel covers the back row's tags (#1696)
    }
    place::hero_frame(jw, &lancet_pts(big), SUN as usize, m, now);

    // a slow rub on a stall pets its animal (#1250): hearts, a squash, and its next golden roll is doubled today
    let over_body = |p: Vec2| place::spot_at(&spots, p, m, STALL);
    if let Some(i) = place::rub(pointer(), sweep::finger_down(), swept, PITCH * m, over_body) {
        SWEEP.set(None); // a rub is no sweep
        if save.barn.pet(awake[i], place::today()) {
            store.write(save);
        }
        place::pet(i, body(i) - vec2(0.0, 18.0 * spots[i].1 * m), save.sounds[2]);
        if let Some(s) = pet_sound(awake[i]) {
            sfx::play(s);
        }
    }

    // a tap acts on the stall (a hold shows its card); the sweep above collects along the barn
    if let Some(i) = tapped_at(&spots, crate::ui::control::press_origin().unwrap_or_else(pointer), m) {
        let (a, s) = (awake[i], save.barn.stall(awake[i]));
        let mut hold = card(&save.barn, a, s, sun);
        if a == Animal::Hen && place::loved(s.loved_day) { // only the hen rolls golden (`find_golden`), so only her love boosts anything (#1332)
            hold += " \u{b7} loved today \u{2661}";
        }
        if crate::ui::control::tap_or_hold(place::spot_box(spots[i], m, STALL), None, Some(&hold)).tapped && !swept && !place::petted() {
            PICK.set(a as usize);
            PRESSED.set((get_time(), i, s.basket == 0 && s.lit > 0)); // a dark lantern lights, so it doesn't wiggle
            match tap_act(s) {
                Act::Collect => log_collect(collect(save, store, a, from(i)), clock),
                Act::Light => {
                    if !light(save, store, a, level) {
                        why_not(&needs_sun());
                    }
                }
                Act::Nothing => ui::voice::explain(&format!("{hold} \u{2728}"), "nothing to collect", None, "swap-back"), // nothing to collect: wiggle and say why
            }
        }
    }
    place::hearts(m);
    if let Some(at) = HATCHED.get().filter(|&(_, said)| !said && !bubble_up()).map(|_| body(0)) {
        tell("a chick!!", at); // the hen is first in the barn
        HATCHED.set(HATCHED.get().map(|(when, _)| (when, true)));
    } else if !bubble_up() {
        if let Some((i, hello)) = awake.iter().enumerate().find_map(|(i, &a)| save.barn.greet(a).map(|h| (i, h))) {
            let pet_them = coven_meta::tutorial::due(save, "pet-them"); // the ladder's one new thing here (#1250)
            if pet_them {
                coven_meta::tutorial::seen(save, "pet-them");
            }
            tell(&if pet_them { format!("{hello} pet them! \u{2661}") } else { hello.to_string() }, body(i));
            store.write(save);
        }
    }
    place::first_tap(CLOCK.with_borrow(|c| c.open), (0..n).map(|i| (body(i), 44.0 * spots[i].1 * m)), m);
    if !save.swiped && !swept {
        let ready: Vec<Vec2> = (0..n).filter(|&i| full[i]).map(body).collect();
        place::ghost(jw, &ready, e, m, now); // teaches the sweep, the way to collect by finger (#768)
    }

    // the plate lights every dark lantern at once, when two or more wait and she can pay for all of them
    stage::part(2, k.r(8.0, 716.0, 374.0, 110.0));
    let dark: Vec<Animal> = awake.iter().copied().filter(|&a| lightable(save.barn.stall(a))).collect();
    let light_all = dark.len() >= 2 && sun >= LIGHT_COST * dark.len() as u32 && !offer;
    if light_all && place::plate(jw, &k, "light them all", Gem::SUN, e, State::Normal) {
        dark.iter().for_each(|&a| _ = light(save, store, a, level));
    }
    // a lit stall has nothing to build: the tray dresses it for starshine (#448)
    if let Some(i) = picked.filter(|&i| !offer && !light_all && save.barn.stall(awake[i]).lit > 0) {
        decor::tray(save, store, jw, &k, place::spot_box(spots[i], m, STALL), awake[i]);
    }
    // a golden egg waits for where it goes: the nest, or the pantry for cooking
    if offer {
        let rise = (1.0 - ease((e - 0.4) / 0.3)) * 40.0 * m;
        for (x, label, gem, keep) in [(20.0, "hatch it", SUN as usize, true), (148.0, "to the pantry", Gem::MINT, false)] {
            let r = k.r(x, 736.0, 124.0, 52.0);
            if e > 0.4 && Plate::new(Rect::new(r.x, r.y + rise, r.w, r.h), label, gem).draw(jw).tapped && save.barn.decide(keep) {
                crate::log::log("barn_golden", &format!("kept={keep}"));
                store.write(save);
            }
        }
    }
    let pantry = k.p(330.0, 762.0);
    if e > 1.1 && PICKUPS.with_borrow(|v| draw_pickups(v, age, jw, &k, pantry, &save.barn, awake[0])) {
        if level >= coven_meta::kitchen::wakes() {
            ev = Some(Event::OpenKitchen); // the Kitchen cooks with these goods
        } else {
            why_not(&format!("eggs keep for the kitchen, it wakes at level {} \u{2728}", coven_meta::kitchen::wakes()));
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
        "hatch" => {
            // the ordinary chick (19 of 20 hatches), not whatever the roll picks
            save.barn.egg_min = None;
            save.barn.second_hen = Some(false);
            HATCHED.set(Some((get_time(), false)));
        }
        "decor" => save.starshine = 60,
        "decor-all" => save.barn.decor[hen as usize] = [true; 4],
        _ => save.barn.second_hen = Some(true),
    }
    true
}

/// A cutout standing with its feet or shell on `foot`.
fn standing(i: usize, foot: Vec2, h: f32) {
    ART.with(|t| {
        let t = &t[i];
        let w = h * t.width() / t.height();
        draw_texture_ex(t, foot.x - w / 2.0, foot.y - h, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
}

/// The golden egg over the hen's stall `spot`: risen glowing from the basket while it waits (`offer`), then in its straw
/// nest front left with a ring of gold focus minutes, and once hatched the chick (and, for a few seconds, its shell and sparkles).
fn nest(jw: &Jewels, spot: (Vec2, f32), m: f32, barn: &Barn, offer: bool, now: f32) {
    let u = spot.1 * m;
    if offer {
        let rise = ease(((get_time() - OFFERED.get()) as f32 / 0.8).clamp(0.0, 1.0));
        let c = basket_at(spot, m).lerp(spot.0 + vec2(30.0, -100.0) * u, rise);
        jw.glow(c, 40.0 * u, fade(GOLD, 0.5 + 0.1 * (now * 2.5).sin()));
        standing(8, c + vec2(0.0, 20.0 * u), 32.0 * u);
        for i in 0..6 {
            jewel::sparkle(c + Vec2::from_angle(i as f32 / 6.0 * TAU + now) * 32.0 * u, 3.5 * u * rise, 0.0, GOLD);
        }
        return;
    }
    let hatched = barn.second_hen;
    if barn.egg_min.is_none() && hatched.is_none() {
        return;
    }
    let (c, s) = (spot.0 + vec2(-50.0, 16.0) * u, 0.8 * u);
    draw_ellipse(c.x, c.y + 10.0 * s, 30.0 * s, 9.0 * s, 0.0, OUTLINE);
    draw_ellipse(c.x, c.y + 9.0 * s, 28.0 * s, 7.5 * s, 0.0, BALE_TOP);
    for j in 0..10 {
        let a = j as f32 / 10.0 * TAU;
        let p = c + vec2(a.cos() * 24.0, 9.0 + a.sin() * 6.0) * s;
        draw_ellipse(p.x, p.y - 1.0 * s, 4.0 * s, 0.7 * s, -0.4, BALE_BAND);
    }
    if let Some(min) = barn.egg_min {
        jw.glow(c - vec2(0.0, 10.0 * s), 34.0 * s, fade(GOLD, 0.45));
        standing(8, c + vec2(0.0, 10.0 * s), 38.0 * s);
        let ring = c - vec2(0.0, 16.0 * s);
        dot_ring(ring, 28.0 * s, 20, min as f32 / HATCH_MIN as f32, |on| if on { (2.2 * s, GOLD) } else { (1.3 * s, fade(DIM_VIOLET, 0.8)) });
    } else if let Some(shimmer) = hatched {
        let t = HATCHED.get().map_or(1.0, |(at, _)| ((get_time() - at) as f32 / 1.6).clamp(0.0, 1.0));
        jw.glow(c - vec2(0.0, 16.0 * s), 46.0 * s, fade(if shimmer { GEMS[Gem::VIOLET] } else { GOLD }, 0.4));
        standing(9 + shimmer as usize, c + vec2(0.0, 10.0 * s), 35.0 * s * pop(t, 0.0, 0.5));
        if t < 1.0 {
            for i in 0..2 {
                let side = if i == 0 { -1.0 } else { 1.0 };
                let p = c + vec2(side * (14.0 + 40.0 * ease(t)) * s, -(16.0 + 30.0 * (t * 3.1).sin().max(0.0)) * s + 30.0 * t * t * s);
                draw_ellipse(p.x, p.y, 11.0 * s, 7.0 * s, side * (0.4 + 3.0 * t), fade(CREAM, 1.0 - t));
            }
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + now * 0.5;
            jewel::sparkle(c - vec2(0.0, 16.0 * s) + Vec2::from_angle(a) * 40.0 * s, 4.5 * s * if t < 1.0 { 1.0 } else { 0.0 }, 0.0, if i % 2 == 0 { GOLD } else { WHITE });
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

/// One stall on the floor: its decor, its lantern with the ring of focus minutes, the animal (it dips and hops on
/// a collection `t` seconds ago) and its basket. Its name is `name_tag`, drawn after every stall.
#[allow(clippy::too_many_arguments)]
fn stall(jw: &Jewels, spot: (Vec2, f32), lc: Vec2, m: f32, who: Animal, barn: &Barn, s: Stall, t: Option<f32>, (press, wiggle): (f32, f32), arrive: f32, pet: f32, now: f32) {
    let (foot, u) = (spot.0, spot.1 * m);
    let (w, h) = (124.0 * u, 124.0 * u * 392.0 / 433.0);
    draw_texture_ex(&prop(prop::STALL), foot.x - w / 2.0, foot.y + 4.0 * u - h, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    decor::draw_back(jw, foot, lc, u, &barn.decor[who as usize], now); // on the planks: the stall art is opaque
    if s.lit > 0 {
        draw_ellipse(foot.x, foot.y + 4.0 * u, 62.0 * u, 9.0 * u, 0.0, fade(LAMP, 0.14)); // its pool of light
    }
    lantern(jw, lc, u, fill(who, s), s.lit > 0, t, 3, now);
    let squash = t.map_or(0.0, |t| (1.0 - (t / 0.075).min(1.0)) * 0.08) + pet;
    let hop = hop(t);
    let breath = (now * 1.4).sin() * 0.008;
    let at = foot + vec2(-24.0 + wiggle, 0.0) * u;
    draw_ellipse(at.x, at.y - 4.0 * u, 46.0 * u * (1.0 - hop / 60.0), 8.0 * u, 0.0, fade(BLACK, 0.22));
    beast(who, barn.shimmered(who), at - vec2(0.0, hop * u), 86.0 * u * press * arrive, squash, breath, arrive.min(1.0));
    basket(basket_at(spot, m), who, s.basket, t, 0.78 * u);
}

/// The stall's name under its animal, on a plum tag while the decor tray dresses it (`dressed`).
fn name_tag(spot: (Vec2, f32), m: f32, barn: &Barn, who: Animal, dressed: bool) {
    let (foot, u) = (spot.0, spot.1 * m);
    let who_name = name(barn, who);
    let style = Style::Caption.px(12.0 * m).fit(who_name, 104.0 * m);
    let tag = vec2(foot.x, foot.y + 26.0 * u);
    if dressed {
        let w = measure(style, who_name) + 14.0 * m;
        rrect_fill(Rect::new(tag.x - w / 2.0, tag.y - 11.0 * m, w, 17.0 * m), 8.0 * m, |_| PLUM);
    }
    text(style.tint(if dressed { CREAM } else { PLUM }), who_name, tag, 0.5);
}

/// The barn's back: the night-purple plank wall (warmed round every lit lantern in `lamps`), the round moonlit window at `wc`,
/// and the straw floor from `floor` down.
fn barn_back(jw: &Jewels, r: Rect, floor: f32, lamps: &[Vec2], wc: Vec2, m: f32, now: f32) {
    let pts = lancet_pts(r);
    let shoulder = r.y + r.w * 0.62;
    jw.glow(r.center(), r.w * 0.95, fade(if lamps.is_empty() { PINK } else { LAMP }, 0.22));
    place::hero_fill(r, &pts, |p| {
        let warm = lamps.iter().map(|l| 1.0 - p.distance(*l) / (r.h * 0.5)).fold(0.0, f32::max).clamp(0.0, 1.0);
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
    let wr = 27.0 * m;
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
    // the straw floor, with strands
    let fl = [vec2(r.x + 3.0 * m, floor), vec2(r.right() - 3.0 * m, floor), vec2(r.right() - 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, r.bottom())];
    quad(fl[2], fl[3], fl[0], fl[1], HAY, HAY_HI);
    for j in 0..40 {
        let x = r.x + 8.0 * m + (r.w - 16.0 * m) * jewel::hash(71, j);
        let y = floor + (r.bottom() - floor) * jewel::hash(72, j);
        let d = Vec2::from_angle((jewel::hash(73, j) - 0.5) * 1.4) * 7.0 * m;
        draw_line(x - d.x, y - d.y, x + d.x, y + d.y, 1.2 * m, fade(STRAW_GLINT, 0.75));
    }
}

/// `n` dots round `c`, `r` out, starting at the top; the first `f` (0..1) of them are on. `look(on)` is a dot's radius and colour;
/// an on dot also gets a soft halo (the lantern's and the nest's focus minutes).
fn dot_ring(c: Vec2, r: f32, n: usize, f: f32, look: impl Fn(bool) -> (f32, Color)) {
    for i in 0..n {
        let p = c + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * TAU / n as f32) * r;
        let on = (i as f32 + 0.5) / n as f32 <= f;
        let (d, col) = look(on);
        if on {
            draw_circle(p.x, p.y, d * 1.7, fade(col, 0.25));
        }
        draw_circle(p.x, p.y, d, col);
    }
}

/// The lantern at `lc` on its `chain` of links, `u` the stall's scale, its ring of focus minutes (`f`, 0..1) round it; it flares
/// as a basket is collected `t` seconds ago.
#[allow(clippy::too_many_arguments)]
fn lantern(jw: &Jewels, lc: Vec2, u: f32, f: f32, lit: bool, t: Option<f32>, chain: usize, now: f32) {
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.12) / 0.22).abs()).max(0.0));
    let flick = if lit { 0.85 + 0.1 * (now * 9.0).sin() * (now * 5.3).cos() + 0.05 * (now * 13.0).sin() } else { 0.0 };
    for i in 0..chain {
        draw_ellipse_lines(lc.x, lc.y - 24.0 * u - i as f32 * 7.0 * u, 2.2 * u, 3.4 * u, 0.0, 1.2 * u, SILVER_DEEP);
    }
    if lit {
        jw.glow(lc, (60.0 + 26.0 * flare) * u * flick, fade(LAMP, 0.45));
        jw.glow(lc, (22.0 + 16.0 * flare) * u, fade(LAMP, 0.8));
    }
    let ring_r = 30.0 * u;
    dot_ring(lc, ring_r, 24, f, |on| if on { (2.0 * u, GEMS[SUN as usize]) } else { (1.2 * u, fade(DIM_VIOLET, if lit { 1.0 } else { 0.5 })) });
    // the brass lantern: cap, glass with its flame (dark glass when unlit), cage, base
    let (bw, bh) = (20.0 * u, 26.0 * u);
    let glass = Rect::new(lc.x - bw / 2.0, lc.y - bh / 2.0, bw, bh);
    draw_triangle(vec2(lc.x - bw * 0.7, glass.y), vec2(lc.x + bw * 0.7, glass.y), vec2(lc.x, glass.y - 10.0 * u), OUTLINE);
    draw_triangle(vec2(lc.x - bw * 0.6, glass.y - 1.0 * u), vec2(lc.x + bw * 0.6, glass.y - 1.0 * u), vec2(lc.x, glass.y - 8.5 * u), BRASS);
    rrect_fill(glass, 4.0 * u, |_| if lit { mix(LAMP_GLASS, WHITE, 0.4 * flare) } else { LAMP_GLASS_DARK });
    if lit {
        let fc = vec2(lc.x, lc.y + 3.0 * u);
        draw_ellipse(fc.x, fc.y, 3.4 * u * flick, 6.0 * u * flick, 0.0, FLAME);
        draw_ellipse(fc.x, fc.y + 1.0 * u, 1.9 * u, 3.4 * u * flick, 0.0, CREAM);
    }
    for x in [glass.x, lc.x, glass.right()] {
        draw_line(x, glass.y, x, glass.bottom(), 1.4 * u, BRASS);
    }
    stage::draw_rectangle_lines(glass.x, glass.y, glass.w, glass.h, 1.4 * u, OUTLINE);
    rrect_fill(Rect::new(glass.x - 3.0 * u, glass.bottom() - 1.0 * u, glass.w + 6.0 * u, 5.0 * u), 2.5 * u, |_| BRASS);
}

/// Show how an unbought decoration looks in the chosen animal's stall.
pub(super) fn preview_decor(jw: &Jewels, k: &Mock, barn: &Barn, who: Animal, try_on: Option<coven_meta::barn::Decor>) {
    let now = if motion::reduced() { 0.0 } else { get_time() as f32 };
    let mut dressed = barn.clone();
    if let Some(d) = try_on { dressed.decor[who as usize][d as usize] = true; }
    let room = k.r(65.0, 422.0, 260.0, 237.0);
    stall_back(jw, room, 1.0, true, k.m, now);
    let spot = (k.p(195.0, 610.0), 1.26);
    stall(jw, spot, k.p(219.0, 527.0), k.m, who, &dressed, barn.stall(who), None, (1.0, 0.0), 1.0, 0.0, now);
    name_tag(spot, k.m, &dressed, who, true);
}

/// The single-stall wall, with its lantern and window.
fn stall_back(jw: &Jewels, r: Rect, f: f32, lit: bool, m: f32, now: f32) {
    let lc = vec2(r.center().x, r.y + 92.0 * m);
    let (window, floor) = (vec2(r.x + r.w * 0.24, r.y + r.w * 0.62 - 6.0 * m), r.bottom() - 84.0 * m);
    barn_back(jw, r, floor, &[lc][..lit as usize], window, m, now);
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
    lantern(jw, lc, 1.15 * m, f, lit, None, 6, now);
    // dust drifting up through the light, inside the stall
    if lit {
        for i in 0..12 {
            let u = (now * 0.05 * (1.0 + jewel::hash(81, i)) + jewel::hash(82, i)) % 1.0;
            let p = vec2(lc.x + (jewel::hash(83, i) - 0.5) * 150.0 * m + (now * 0.7 + i as f32).sin() * 6.0 * m, floor - u * (floor - lc.y - 30.0 * m));
            draw_circle(p.x, p.y, 1.1 * m, fade(EMBER, (u * std::f32::consts::PI).sin() * 0.55));
        }
    }
}

/// The woven basket at `bc`, `u` its scale: empty, with some goods, or full (`who`'s cap); it tips as it is emptied (`t` seconds ago).
fn basket(bc: Vec2, who: Animal, shown: u32, t: Option<f32>, u: f32) {
    let tilt = t.map_or(0.0, |t| {
        let k = (t / 0.36).min(1.0);
        (k * TAU).sin() * (1.0 - k) * 0.34
    });
    let state = prop::BASKET + (shown > 0) as usize + (shown >= who.basket()) as usize;
    let (w, h) = (58.0 * u, 58.0 * u * 387.0 / 327.0); // all three states are 327x387, so none shifts
    let at = vec2(bc.x - w / 2.0, bc.y + 18.0 * u - h);
    draw_texture_ex(&prop(state), at.x, at.y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: tilt, pivot: Some(vec2(bc.x, bc.y + 18.0 * u)), ..Default::default() });
}

/// Draw the animal with its feet at `foot` and its sprite `w` wide. `squash` > 0 squashes, `breath`
/// stretches it a hair; both keep the feet planted.
fn beast(who: Animal, shimmer: bool, foot: Vec2, w: f32, squash: f32, breath: f32, a: f32) {
    ART.with(|t| {
        let t = &t[art_index(who, shimmer)];
        let (sx, sy) = (1.0 + squash - breath * 0.5, 1.0 - squash + breath);
        let (dw, dh) = (w * sx, w * t.height() / t.width() * sy);
        draw_texture_ex(t, foot.x - dw / 2.0, foot.y - dh, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(dw, dh)), ..Default::default() });
    });
}

/// Where `who`'s picture sits in `ART`: the shimmer one once it has shimmered.
fn art_index(who: Animal, shimmer: bool) -> usize {
    who as usize + if shimmer { 11 } else { 0 }
}

/// The moth tailor (#913), standing with his feet at `foot`, `h` tall, until #912's painted art replaces this stand-in.
pub(super) fn tailor(foot: Vec2, h: f32, a: f32) {
    ART.with(|t| {
        let t = &t[15];
        let w = h * t.width() / t.height();
        draw_texture_ex(t, foot.x - w / 2.0, foot.y - h, fade(WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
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

/// The pantry locket, the goods flying into it and the receipt under it. True when the locket is tapped.
fn draw_pickups(picks: &[Pickup], age: impl Fn(&Pickup) -> f32, jw: &Jewels, k: &Mock, pantry: Vec2, barn: &Barn, selected: Animal) -> bool {
    let m = k.m;
    let calm = crate::ui::motion::reduced();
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
        text(Style::Body.px(19.0 * m).fit(&words, 344.0 * m).tint(fade(BUTTER, alpha)), &words, k.p(354.0, 694.0), 1.0);
    }
    tapped
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::barn::Stage;

    #[test]
    fn the_stall_says_what_the_animal_is_doing() {
        let _serial = crate::ui::local::serial();
        let hen = Animal::Hen;
        assert_eq!(line(hen, Stall::default(), 1), "1/3 sun to light");
        assert_eq!(line(hen, Stall { lit: 3, done_min: 19, basket: 0, ..Default::default() }, 0), "egg in 6 focused min");
        assert_eq!(line(Animal::Cow, Stall { lit: 2, done_min: 0, basket: 1, ..Default::default() }, 0), "milk waiting");
        assert_eq!(line(hen, Stall { lit: 0, done_min: 0, basket: 3, ..Default::default() }, 0), "basket full \u{2728}");
        assert_eq!(fill(hen, Stall { lit: 0, done_min: 10, basket: 0, ..Default::default() }), 0.0, "a dark lantern shows no progress");
    }

    #[test]
    fn a_shimmer_animal_draws_its_shimmer_art() {
        let _serial = crate::ui::local::serial();
        assert_eq!(art_index(Animal::Cow, false), Animal::Cow as usize);
        assert_eq!(art_index(Animal::Cow, true), 11 + Animal::Cow as usize);
    }

    #[test]
    fn a_tap_collects_a_full_basket_before_it_lights_a_dark_lantern() {
        let _serial = crate::ui::local::serial();
        assert!(lightable(Stall::default()));
        assert!(!lightable(Stall { lit: 3, done_min: 5, basket: 0, ..Default::default() }), "a lit lantern isn't lit again");
        assert!(!lightable(Stall { lit: 0, done_min: 0, basket: 1, ..Default::default() }), "a full basket collects first");
    }

    #[test]
    fn stalls_stand_one_row_up_to_three_then_two_with_the_back_row_smaller_higher_and_clear_of_the_front() {
        let _serial = crate::ui::local::serial();
        let spots = |n| place::rows(n, vec2(200.0, 400.0), 1.0, PITCH, ROW_LIFT);
        for n in 1..=3 {
            assert!(spots(n).iter().all(|&(c, sc)| c.y == 400.0 && sc == 1.0), "{n} stalls make one row");
        }
        assert_eq!(spots(3).iter().map(|s| s.0.x).collect::<Vec<_>>(), [88.0, 200.0, 312.0]);
        let four = spots(4);
        let (back, front) = four.split_at(2);
        assert!(back.iter().all(|&(c, sc)| c.y == 295.0 && sc == 0.85), "the back row is higher and 85%");
        assert!(front.iter().all(|&(c, sc)| c.y == 400.0 && sc == 1.0));
        for b in back {
            assert!(front.iter().all(|f| (b.0.x - f.0.x).abs() >= PITCH / 2.0 - 1.0), "a back stall stands between the front ones, not behind");
        }
    }

    #[test]
    fn one_sweep_across_the_barn_collects_stalls_0_and_2_and_skips_the_empty_one() {
        let _serial = crate::ui::local::serial();
        let spots = place::rows(3, vec2(200.0, 400.0), 1.0, PITCH, ROW_LIFT);
        let awake = [Animal::Hen, Animal::Cow, Animal::Bees];
        let mut barn = Barn::default();
        barn.stalls[0] = Stall { lit: 1, done_min: Animal::Hen.minutes(), basket: 3, ..Default::default() };
        barn.stalls[2].basket = 1;
        let full = awake.map(|a| barn.stall(a).basket > 0);
        let over = |p: Vec2| place::spot_at(&spots, p, 1.0, STALL).filter(|&i| full[i]);
        let body = |i: usize| spots[i].0 - vec2(0.0, 40.0);
        let mut sweep = Sweep::start(body(0), PITCH, over).unwrap();
        let crossed = sweep.feed(body(2), over);
        assert_eq!(crossed, [0, 2], "the finger skips the empty cow's stall in between");
        crossed.into_iter().for_each(|i| _ = barn.collect(awake[i]));
        assert_eq!(barn.pantry, [3, 0, 1, 0]);
    }

    #[test]
    fn a_rub_on_a_full_basket_only_pets_and_a_sweep_still_collects() {
        let _serial = crate::ui::local::serial();
        let spots = place::rows(3, vec2(200.0, 400.0), 1.0, PITCH, ROW_LIFT);
        let full = [true, false, true];
        let over = |p: Vec2| place::spot_at(&spots, p, 1.0, STALL); // as the barn: every stall counts, the pick skips empty ones
        let body = |i: usize| spots[i].0 - vec2(0.0, 40.0);
        let run = |path: &[Vec2]| {
            let (crossed, petted) = sweep::gesture(path, PITCH, over, over);
            (crossed.into_iter().filter(|&i| full[i]).collect::<Vec<_>>(), petted)
        };
        assert_eq!(run(&sweep::rub_path(body(0), 40.0)), (vec![], true), "40 px strokes over the hen pet her");
        assert_eq!(run(&sweep::rub_path(body(1), 40.0)), (vec![], true), "and an empty basket's animal too");
        assert_eq!(run(&sweep::line_path(body(0), body(2))), (vec![0, 2], false));
        assert_eq!(run(&sweep::line_path(body(1), body(2))), (vec![2], false), "a sweep from an empty stall still collects");
    }

    #[test]
    fn every_stall_owns_its_body_basket_and_lantern_in_one_or_two_rows() {
        let _serial = crate::ui::local::serial();
        for n in 2..=4 {
            let spots = place::rows(n, vec2(200.0, 400.0), 1.0, PITCH, ROW_LIFT);
            for i in 0..n {
                let body = spots[i].0 - vec2(0.0, 40.0 * spots[i].1);
                assert_eq!(place::spot_at(&spots, body, 1.0, STALL), Some(i), "{n} stalls: the body of {i}");
                assert_eq!(place::spot_at(&spots, basket_at(spots[i], 1.0), 1.0, STALL), Some(i), "{n} stalls: the basket of {i}");
                for p in [body, basket_at(spots[i], 1.0), lantern_at(&spots, i, 1.0)] {
                    assert_eq!(tapped_at(&spots, p, 1.0), Some(i), "{n} stalls: a tap at {p} on stall {i}");
                }
            }
        }
    }

    #[test]
    fn a_lantern_ring_does_not_steal_the_back_animal_s_flank() {
        let _serial = crate::ui::local::serial();
        let spots = place::rows(4, vec2(200.0, 400.0), 1.0, PITCH, ROW_LIFT);
        for i in 0..2 {
            let flank = spots[i].0 - vec2(30.0 * spots[i].1, 40.0 * spots[i].1);
            assert_eq!(tapped_at(&spots, flank, 1.0), Some(i), "a tap on back stall {i}'s flank");
        }
        for i in 0..2 {
            for dx in [-23.0, 23.0] {
                let rim = basket_at(spots[i], 1.0) + vec2(dx * spots[i].1, 0.0);
                assert_eq!(tapped_at(&spots, rim, 1.0), Some(i), "a tap on back stall {i}'s basket rim at {dx}");
            }
        }
        let (back, front) = (spots[0].0.y, lantern_at(&spots, 2, 1.0).y);
        assert!(front > back && front < spots[2].0.y - 70.0, "a front lantern hangs between the back feet and the front heads");
    }

    #[test]
    fn a_tap_collects_then_lights_then_says_why_and_collects_queue_apart() {
        let _serial = crate::ui::local::serial();
        assert_eq!(tap_act(Stall { lit: 1, basket: 2, ..Default::default() }), Act::Collect);
        assert_eq!(tap_act(Stall::default()), Act::Light);
        assert_eq!(tap_act(Stall { lit: 1, ..Default::default() }), Act::Nothing);
        let (first, _) = queue_at(None, 10.0);
        let (second, quick) = queue_at(Some(first), 10.0);
        assert!((second - first - BASKET_GAP).abs() < 1e-9 && quick, "two collects in one frame start {BASKET_GAP} s apart");
    }

    #[test]
    fn a_sweep_along_the_back_row_s_baskets_collects_them_past_the_front_row() {
        let _serial = crate::ui::local::serial();
        let spots = place::rows(4, vec2(200.0, 400.0), 1.0, PITCH, ROW_LIFT);
        let full = [true, true, false, false]; // the back row's baskets wait; the front row's are empty
        let over = |p: Vec2| place::spot_at(&spots, p, 1.0, STALL).filter(|&i| full[i]);
        let mut sweep = Sweep::start(basket_at(spots[0], 1.0), PITCH, over).unwrap();
        assert_eq!(sweep.feed(basket_at(spots[1], 1.0), over), [0, 1]);
    }

    #[test]
    fn only_awake_animals_get_a_stall() {
        let _serial = crate::ui::local::serial();
        let mut barn = Barn::default();
        assert_eq!(awake(&barn, 1), [Animal::Hen], "below the Barn's level the hen still shows");
        assert_eq!(awake(&barn, 99), [Animal::Hen], "an animal not yet built a home has no stall");
        barn.stages[Animal::Cow as usize] = Stage::Home;
        barn.stages[Animal::Sheep as usize] = Stage::Built;
        assert_eq!(awake(&barn, Animal::Hen.arrives()), [Animal::Hen, Animal::Cow], "a built home waiting for its animal has none");
    }

    #[test]
    fn an_egg_basket_and_milk_share_one_itemized_receipt_as_they_land() {
        let _serial = crate::ui::local::serial();
        let egg = Pickup { animal: Animal::Hen, count: 2, from: Vec2::ZERO, start: 0.0, pop: None };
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
}
