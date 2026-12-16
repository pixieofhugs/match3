//! "Caves" (#439): the nooks of crystals and mushrooms on the shape the places share (`place`). The picked nook sits on
//! a rock ledge in a cave lit by what grows there: stalactites built from the arch's own outline, a dripping pool,
//! crystal clusters in the walls, spores rising. A grown crystal's "use its magic" goes straight to the charm bench
//! moment (#691). A ripe mushroom is picked into the pantry with the Garden's short crop flight.
use super::garden::{bud_name, draw_harvests, grown, locket_ground, PickedCrop};
use crate::ui::local::Local;
use crate::ui::state::NEVER;
use super::place::{self, ease, pop, PlaceClock};
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::caves::{self, Caves, CRYSTAL_NOOKS, NOOKS};
use coven_meta::garden::{Bud, Crystal, POUR, PURPLE};
use coven_meta::satchel::{NAMES, UNLOCK_AT};
use coven_meta::Save;
use super::sweep::{self, Sweep};

const VIOLET: usize = PURPLE as usize;
/// The magic moment's clock: a crystal's moment starts `CHOOSE` seconds in (the bench, or a melt into starshine); it ends at `MAGIC_END`.
const CHOOSE: f32 = 1.3;
const MAGIC_END: f32 = 4.0;
/// The charm bench the magic moment pours into: its label and where it sits on the mock.
const USES: &str = "charm bench";
const USE_AT: (f32, f32) = (278.0, 230.0);

/// A melt into starshine in progress (#444): (when it began, starshine paid, balance before). It outlives the crystal's
/// moment until `CHIP_OUT`, the time the chip stays up.
static MELT: Local<Option<(f64, u32, u32)>> = Local::new(None);
/// The melt moment's clock (seconds in, counting `CHOOSE`): the forge rises, the pour starts at 60% of the crystal's
/// moment, the last shard lands `LAND` later, and the chip leaves at `CHIP_OUT`.
const POUR_AT: f32 = 2.9;
const SHARDS: usize = 5;
const LAND: f32 = POUR_AT + 0.12 * (SHARDS - 1) as f32 + 0.8;
const CHIP_OUT: f32 = 5.4;
/// The chip's seat under the header's mana count, and the forge's over the crystal, in mock px.
const CHIP_AT: (f32, f32) = (322.0, 78.0);

/// A crystal's magic moment running: (when, its nook, the crystal, the charm it made).
type Running = (f64, usize, Crystal, usize);

static PICK: Local<usize> = Local::new(0);
static CLOCK: Local<PlaceClock> = Local::new(PlaceClock::new());
static SWITCHED: Local<f64> = Local::new(NEVER);
static MOMENT: Local<Option<Running>> = Local::new(None);
/// Mushrooms picked, flying into the pantry.
static CROPS: Local<Vec<PickedCrop>> = Local::new(Vec::new());
/// The running sweep started on a mushroom, so it only picks mushrooms.
static MUSHROOM_SWEEP: Local<bool> = Local::new(false);
/// The finger's sweep along the picker row, from its press to its release.
static SWEEPING: Local<bool> = Local::new(false);
static SWEEP: Local<Option<Sweep>> = Local::new(None);
/// Nooks just picked by a sweep, for their little pop: (when, nook).
static POPS: Local<Vec<(f64, usize)>> = Local::new(Vec::new());
/// The first crystal a sweep set into the bench: (its nook, the crystal, the charm it made).
static SET: Local<Option<(usize, Crystal, usize)>> = Local::new(None);
/// Little floats a sweep leaves on the lockets it crossed ("+1" a charm set, "+5 min" a nook helped): (when, nook, text).
static FLOATS: Local<Vec<(f64, usize, &'static str)>> = Local::new(Vec::new());
/// Nooks the running sweep helped along, for the `rush` log line.
static RUSHED: Local<u32> = Local::new(0);
/// The screen just opened: the first frame picks the first nook with something ready.
static FRESH: Local<bool> = Local::new(false);
/// The last tap on the hero: (when, whether it had nothing to do and so wiggles).
static HERO: Local<(f64, bool)> = Local::new((NEVER, false));

/// The Caves are opening: their lockets bloom in and the nook pops in from now (or held `held` seconds in, for shots).
pub fn open(held: Option<f32>) {
    CLOCK.with_borrow_mut(|c| c.open(held));
    FRESH.set(true);
}

/// The nook to open on: the first with something ready (a grown crystal or a bloomed mushroom), else `last`.
fn first_ready(c: &Caves, last: usize) -> usize {
    (0..NOOKS).find(|&i| c.ready(i)).unwrap_or(last)
}

/// Desktop testing: holds the magic moment `t` seconds in, to shoot it.
pub fn pin_moment(t: f32) {
    CLOCK.with_borrow_mut(|c| c.pin(t));
}

/// Desktop testing: the pinned moment is a melt of the first crystal (30 into the save's balance) rather than the bench.
pub fn pin_melt(save: &Save) {
    MELT.set(Some((f64::MAX, caves::melts_into(Crystal::Amethyst, false), save.starshine)));
}

/// The glow a nook gives off: its crystal's colour, mint for mushrooms, violet when empty.
fn tint_of(b: Option<Bud>) -> Color {
    match b {
        Some(Bud::Crystal(c)) => [GEMS[5], GEMS[0], GEMS[4], CRYSTAL_CLEAR, CRYSTAL_PINK, GEMS[3]][c as usize],
        Some(Bud::Plant(_)) => PLANT_GLOW,
        None => GEMS[VIOLET],
    }
}

/// A nook's growth stage: a baby, then young, then grown.
fn stage(c: &Caves, i: usize) -> Stage {
    let Some(b) = c.nooks[i].bud else { return Stage::Sprout };
    let f = c.nooks[i].grown as f32 / caves::need(b) as f32;
    if f >= 1.0 { Stage::Bloom } else if f < 0.34 { Stage::Sprout } else { Stage::Bud }
}

fn frac(c: &Caves, i: usize) -> f32 {
    c.nooks[i].bud.map_or(0.0, |b| c.nooks[i].grown as f32 / caves::need(b) as f32)
}

/// The plaque's name and line for nook `i`.
fn plaque_text(save: &Save, i: usize) -> (String, String) {
    let c = &save.caves;
    let n = c.nooks[i];
    let name = n.bud.map_or(if i < CRYSTAL_NOOKS { "crystal nook" } else { "mushroom nook" }.to_string(), bud_name);
    if let Some(lv) = c.sleeps_till(i, save.progress.level(), &save.satchel.unlocked) {
        // a crystal nook waits on the puzzle level a charm wakes at, a mushroom nook on her moon (#879)
        let mins = coven_meta::xp::xp_for(lv).saturating_sub(save.progress.xp).div_ceil(coven_meta::xp::XP_PER_MINUTE);
        return (name, if i < CRYSTAL_NOOKS { format!("napping till level {lv} \u{2728}") } else { format!("napping till moon {lv} \u{b7} {mins} more focus minutes \u{2728}") });
    }
    let line = match (n.bud, c.left(i)) {
        (None, _) if i < CRYSTAL_NOOKS => format!("pour {} {MANA} to grow a crystal", colour_name(PURPLE)),
        (None, _) if save.garden.seeds.iter().any(|s| s.grows_in_caves()) => "plant a mushroom seed".into(),
        (None, _) => "win a level for a chance at a mushroom seed \u{2728}".into(),
        (Some(Bud::Crystal(_)), Some(0)) if caves::satchel_full(&save.satchel) => format!("satchel full \u{b7} melt it to {STARSHINE_NAME}"),
        (Some(Bud::Crystal(_)), Some(0)) => format!("grown \u{b7} set it in a charm or melt it to {STARSHINE_NAME}"),
        (_, Some(0)) => "ready to pick".into(),
        (_, Some(left)) if n.regrowing => format!("{left} focused min to grow again"),
        (_, left) => format!("{} focused min to grow", left.unwrap_or(0)),
    };
    (name, line)
}

/// `todo`'s word for a grown mushroom: it has no plate, so the plate filters on this one name.
const PICK_IT: &str = "pick it";

/// The plate's job on nook `i`, if it has one. A tap on the hero does the same job.
fn todo(save: &Save, i: usize) -> Option<&'static str> {
    let c = &save.caves;
    match (c.nooks[i].bud, c.left(i)) {
        (None, _) if c.sleeps_till(i, save.progress.level(), &save.satchel.unlocked).is_some() => None,
        (None, _) if i < CRYSTAL_NOOKS => Some("grow a crystal"),
        (None, _) => Some("plant a mushroom"),
        (Some(Bud::Crystal(_)), Some(0)) if caves::satchel_full(&save.satchel) => None, // the bench rests; melting is the only job left
        (Some(Bud::Crystal(_)), Some(0)) => Some("use its magic"),
        (_, Some(0)) => Some(PICK_IT),
        _ => None, // growing: the rush is a sweep along the picker row (#688), not a plate
    }
}

/// Whether the plate on empty nook `i` should say "play": only the purple is short, nothing earlier (napping, no seed) blocks (#1360).
fn purple_short(save: &Save, i: usize) -> bool {
    matches!(todo(save, i), Some("grow a crystal" | "plant a mushroom"))
        && (i < CRYSTAL_NOOKS || save.garden.seeds.iter().any(|s| s.grows_in_caves()))
        && save.garden.mana[VIOLET] < POUR
}

/// Whether nook `i` offers the "melt it" plate: any grown crystal, even when `todo` has no job for it.
fn melts(save: &Save, i: usize) -> bool {
    matches!(save.caves.nooks[i].bud, Some(Bud::Crystal(_))) && save.caves.ready(i)
}

/// The magic moment running, as (seconds in, its nook, the crystal, the charm it made).
fn moment(save: &Save, pick: usize) -> Option<(f32, usize, Crystal, usize)> {
    if let Some(t) = CLOCK.with_borrow(|c| c.pinned) {
        let Some(Bud::Crystal(c)) = save.caves.nooks[pick].bud else { return None };
        return Some((t, pick, c, caves::charm_of(c)));
    }
    let (start, i, bud, charm) = MOMENT.get()?;
    let t = (get_time() - start) as f32 + CHOOSE;
    if t >= MAGIC_END {
        MOMENT.set(None);
        return None;
    }
    Some((t, i, bud, charm))
}

pub fn draw(save: &mut Save, store: &Store, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = CLOCK.with_borrow(PlaceClock::elapsed);
    let moving = moment(save, PICK.get());
    let pick = moving.map_or(PICK.get(), |(_, i, ..)| i);
    // a first pick's recipe reveal (#866) waits for the moment, the sweep and the crops' landing, then holds the screen till a tap
    let revealing = super::recipe_reveal::showing() && moving.is_none() && !SWEEPING.get() && CROPS.with_borrow(Vec::is_empty);
    let idle = moving.is_none() && !revealing && melt_t().is_none();
    let mut ev = None;
    let level = save.progress.level();
    if FRESH.take() {
        PICK.set(first_ready(&save.caves, PICK.get()));
        let locked = (0..NOOKS).filter(|&i| save.caves.ready(i) && matches!(save.caves.nooks[i].bud, Some(Bud::Crystal(c)) if caves::charm_for(c, &save.satchel.unlocked).is_none())).count();
        if locked > 0 {
            crate::log::log("crystal_ready_locked", &format!("n={locked}"));
        }
    }

    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    if header(jw, &k, "the caves", true, Some((PURPLE, save.garden.mana[VIOLET]))) {
        ev = Some(Event::Back);
    }

    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stage::part(1, k.r(8.0, 84.0, 374.0, 528.0));
    let bud = save.caves.nooks[pick].bud.or(moving.map(|m| Bud::Crystal(m.2)));
    // through a moment the nook shows grown until it settles back (a pinned shot changed nothing)
    let shown = match moving {
        Some((t, ..)) if t < 3.0 => Stage::Bloom,
        Some(_) if CLOCK.with_borrow(|c| c.pinned).is_some() => Stage::Sprout,
        _ => stage(&save.caves, pick),
    };
    cave(jw, &k, big, art, bud, shown, moving.map(|m| m.0), e, now);
    if idle {
        let (name, line) = plaque_text(save, pick);
        place::plaque(big, &name, &line, m);
    }

    // the picker: one gem locket per nook (crystals, then mushrooms), then the tunnel deeper in; it swipes by pages
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let shelf = parts::shelf(3, k.r(9.0, 604.0, 370.0, 100.0), NOOKS + 1, 74.0 * m, pick);
    place::first_tap(CLOCK.with_borrow(|c| c.open), (0..=NOOKS).filter(|&i| shelf.shown(i)).map(|i| (vec2(shelf.x(i), k.p(0.0, 648.0).y), if i == pick { 29.0 } else { 25.0 } * m)), m);
    sweep_nooks(save, store, &shelf, idle);
    shelf.clip();
    for i in 0..=NOOKS {
        let grow = pop(e, 0.55 + 0.08 * i.min(4) as f32, 0.35);
        if grow <= 0.0 || !shelf.shown(i) {
            continue;
        }
        let c = vec2(shelf.x(i), k.p(0.0, 648.0).y);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if i == NOOKS {
            tunnel(jw, c, r, m, now);
            if shelf.tapped(round_hit(c, r + 10.0 * m)) && idle {
                why_not("ooh, the tunnel goes deeper! more nooks wait down there \u{2728}");
            }
            continue;
        }
        if let Some(lv) = save.caves.sleeps_till(i, level, &save.satchel.unlocked) {
            let why = if i < CRYSTAL_NOOKS { format!("crystals start growing once a charm wakes at level {lv} \u{2728}") } else { format!("mushroom seeds start at moon {lv}, so this nook naps till then \u{2728}") };
            place::sleeping(jw, c, r, &if i < CRYSTAL_NOOKS { format!("level {lv}") } else { format!("moon {lv}") }, i >= CRYSTAL_NOOKS, &why, m);
            continue;
        }
        let n = save.caves.nooks[i];
        let st = if moving.is_some_and(|(t, j, ..)| j == i && t < 3.0) { Stage::Bloom } else { stage(&save.caves, i) };
        let f = if moving.is_some_and(|(t, j, ..)| j == i && t < 3.0) { 1.0 } else { frac(&save.caves, i) };
        Locket::new(c, r, VIOLET).ring(chosen).lit(f >= 1.0).draw(jw, &|c| {
            locket_ground(c, r, i < CRYSTAL_NOOKS);
            match n.bud.or(moving.filter(|mv| mv.1 == i).map(|mv| Bud::Crystal(mv.2))) {
                Some(b) => grown(art, b, st, c + vec2(0.0, r * 0.42), r * match st { Stage::Bloom => 1.2, Stage::Bud => 1.6, Stage::Sprout => 2.6 }),
                None => jewel::sparkle(c + vec2(0.0, r * 0.1), r * 0.4 * (0.7 + 0.3 * (now * 2.2 + i as f32).sin()), 0.0, fade(tint_of(None), 0.9)),
            }
        });
        place::progress_ring(c, r, VIOLET, f, m);
        let label = n.bud.map_or(if i < CRYSTAL_NOOKS { "crystal" } else { "mushroom" }.to_string(), bud_name);
        place::caption(c, r, &label, chosen, if n.bud.is_some() { 1.0 } else { 0.6 }, m);
        for &(t, _, word) in FLOATS.with_borrow(|f| f.iter().filter(|q| q.1 == i).copied().collect::<Vec<_>>()).iter() {
            let u = (get_time() - t) as f32 / 1.1;
            if (0.0..1.0).contains(&u) {
                text(Style::Body.px(15.0 * m).tint(fade(BUTTER, 1.0 - u * u)), word, vec2(c.x, c.y - (2.0 + 22.0 * u) * m), 0.5);
            }
        }
        if let Some(at) = POPS.with_borrow(|p| p.iter().find(|q| q.1 == i).map(|q| (get_time() - q.0) as f32 / 0.45)).filter(|u| (0.0..1.0).contains(u)) {
            draw_circle_lines(c.x, c.y, (24.0 + 22.0 * ease(at)) * m, 2.5 * m * (1.0 - at), fade(WHITE, 0.9 * (1.0 - at)));
        }
        if shelf.tapped(round_hit(c, r + 10.0 * m)) && idle {
            if ripe_mushroom(save, i) {
                pick_mushroom(save, store, i, c, 32.0); // a ripe portrait is picked straight away
            } else if i != pick {
                SWITCHED.set(get_time());
                PICK.set(i);
            }
        }
    }
    shelf.unclip();
    shelf.dots(jw, k.p(195.0, 0.0).x, k.p(0.0, 714.0).y, m, now);

    // a tap on the thing in the window does the plate's job, or says why it can't (#701)
    if idle && tapped(big) {
        let job = todo(save, pick).is_some();
        HERO.set((get_time(), !job));
        if job {
            ev = act(save, store, pick).or(ev);
        } else {
            why_not(&plaque_text(save, pick).1);
        }
    }

    // the plate and the pantry
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    if !save.swiped && idle && !SWEEPING.get() {
        let spots: Vec<Vec2> = (0..NOOKS).filter(|&i| shelf.shown(i) && starts_sweep(save, i)).map(|i| vec2(shelf.x(i), k.p(0.0, 648.0).y)).collect();
        place::ghost(jw, &spots, e, m, now); // teaches the sweep, the way to pick by finger (#768)
    }
    // "pick it" is the hero tap and the sweep, never a plate (#768)
    if idle {
        // a grown crystal has two uses: set into a charm, or melt into starshine (#444); a full satchel leaves only the melt
        let crystal = melts(save, pick);
        if let Some(label) = todo(save, pick).filter(|&l| l != PICK_IT) {
            let play = purple_short(save, pick).then(|| format!("needs {POUR} {}! play", colour_name(PURPLE)));
            if place::plate_at(jw, &k, play.as_deref().unwrap_or(label), VIOLET, e, 20.0, if crystal { 150.0 } else { 252.0 }, State::Normal) {
                ev = act(save, store, pick).or(ev);
            }
        }
        if crystal && place::plate_at(jw, &k, "melt it", VIOLET, e, 178.0, 94.0, State::Normal) {
            melt(save, store, pick);
        }
    }
    let pantry = k.p(330.0, 762.0);
    if e > 1.1 && CROPS.with_borrow_mut(|v| draw_harvests(v, jw, art, pantry, save.garden.food.len(), None, m)) {
        ev = Some(Event::OpenFeed);
    }
    let melting = melt_t();
    if let (Some((t, _, _, charm)), None) = (moving, melting) {
        magic_moment(jw, &k, big, save, charm, t, now);
    }
    if let Some((t, paid, old)) = melting {
        melt_moment(jw, &k, big, t, paid, old, now);
    }
    if revealing {
        ui::voice::hush(); // a tap on a sleeping nook behind the reveal says nothing
        super::recipe_reveal::draw(jw, &k, art, pantry);
        return None;
    }
    ev
}

/// What a sweep did to one nook.
enum Hit {
    Picked(coven_meta::garden::Species),
    Set(Crystal, usize),
    Helped,
}

/// Whether a sweep can start on nook `i`: something grown to pick or set. A swipe from a growing nook turns the
/// page instead, so page turns never spend violet (#719).
fn starts_sweep(save: &Save, i: usize) -> bool {
    let c = &save.caves;
    c.ready(i) && match c.nooks[i].bud {
        Some(Bud::Plant(_)) => true,
        Some(Bud::Crystal(k)) => caves::charm_for(k, &save.satchel.unlocked).is_some() && !caves::satchel_full(&save.satchel),
        None => false,
    }
}

fn ripe_mushroom(save: &Save, i: usize) -> bool {
    (CRYSTAL_NOOKS..NOOKS).contains(&i) && save.caves.ready(i)
}

/// Whether a running sweep acts on nook `i`: something grown, or a growing nook violet can help (#688).
fn sweeps(save: &Save, i: usize) -> bool {
    starts_sweep(save, i) || save.caves.can_help(i, &save.garden)
}

/// What one hit leaves on the sweep: the float on its locket, the nooks it rushed (for `rush n=`), the crystal it set.
fn marks(hit: &Hit) -> (Option<&'static str>, u32, Option<(Crystal, usize)>) {
    match *hit {
        Hit::Picked(_) => (None, 0, None),
        Hit::Set(c, k) => (Some("+1"), 0, Some((c, k))),
        Hit::Helped => (Some("+5 min"), 1, None),
    }
}

/// Her line when a violet-attuned focus's shimmer crystal lands (#449).
fn reveal_shimmer(save: &Save, shimmer: bool) {
    if let Some(line) = save.luck.reveal(PURPLE, shimmer, "a shimmer crystal") {
        speak(&line, pointer());
    }
}

/// The sweep reaches nook `i`: picks the mushroom, sets the crystal into the bench, or helps a growing nook along.
fn sweep_one(save: &mut Save, i: usize) -> Option<Hit> {
    match save.caves.nooks[i].bud {
        Some(Bud::Crystal(c)) => save.bench_crystal(i).map(|(k, shimmer)| {
            reveal_shimmer(save, shimmer);
            Hit::Set(c, k)
        }),
        Some(Bud::Plant(_)) => save.caves.pick(i, &mut save.garden).map(|s| {
            super::garden::teach(save, Bud::Plant(s));
            Hit::Picked(s)
        }),
        None => None,
    }
    .or_else(|| save.caves.help(i, &mut save.garden).then_some(Hit::Helped))
}

/// A press on a ripe mushroom, dragged along the picker row, picks every ripe mushroom the finger crosses (#615). One
/// that starts on a crystal also sets every grown crystal into the bench (#691) and helps every growing nook along with
/// violet (#688), each with a float on its locket, and plays the first crystal's bench moment once the finger lifts; a
/// swipe that starts elsewhere (a growing nook too) still turns the page.
fn sweep_nooks(save: &mut Save, store: &Store, shelf: &parts::Shelf, idle: bool) {
    let mut sweep = SWEEP.take();
    let starting = sweep.is_none();
    let press = idle && crate::pressed();
    if starting && press {
        MUSHROOM_SWEEP.set(shelf.index_at(pointer()).is_some_and(|i| (CRYSTAL_NOOKS..NOOKS).contains(&i)));
    }
    let counts: Vec<bool> = (0..NOOKS)
        .map(|i| if MUSHROOM_SWEEP.get() { ripe_mushroom(save, i) } else if starting { starts_sweep(save, i) } else { sweeps(save, i) })
        .collect();
    let over = |p: Vec2| shelf.index_at(p).filter(|&i| counts.get(i) == Some(&true));
    let f = sweep::drive(&mut sweep, press, pointer(), sweep::finger_down(), shelf.pitch(), over, |i| {
        if let Some(hit) = sweep_one(save, i) {
            crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
            // shortcut: only pop-1 (A) and pop-2 (B) are in key; swap in a rising E F# A B E' set once the sound agent makes it
            let pop = ["pop-1", "pop-2"][POPS.with_borrow(Vec::len).min(1)];
            POPS.with_borrow_mut(|p| p.push((get_time(), i)));
            if let Hit::Picked(s) = hit {
                // a picked crop plays its pop as it lifts, 0.08 s apart down the sweep
                CROPS.with_borrow_mut(|v| {
                    PickedCrop::record(v, Bud::Plant(s), vec2(shelf.x(i), Mock::new().p(0.0, 648.0).y), 32.0);
                    PickedCrop::pop_last(v, pop);
                });
            } else {
                sfx::play(pop);
            }
            let (word, rushed, set) = marks(&hit);
            RUSHED.set(RUSHED.get() + rushed);
            if let (None, Some((c, k))) = (SET.get(), set) {
                SET.set(Some((i, c, k)));
            }
            if let Some(w) = word {
                FLOATS.with_borrow_mut(|f| f.push((get_time(), i, w)));
            }
            store.write(save);
        }
        true
    });
    if f.began {
        POPS.with_borrow_mut(Vec::clear);
        SET.set(None);
        RUSHED.set(0);
        FLOATS.with_borrow_mut(Vec::clear);
    }
    if f.lifted == Some(true) && !save.swiped {
        save.swiped = true;
        store.write(save); // the hint must not replay if she is killed before some later write
    }
    if f.lifted == Some(true) && RUSHED.get() > 0 {
        crate::log::log("rush", &format!("n={} via=sweep", RUSHED.take()));
    }
    if sweep.as_ref().is_some_and(Sweep::sweeping) {
        parts::shelf_cancel();
    }
    if let (Some(true), Some((i, c, k))) = (f.lifted, SET.get()) {
        MOMENT.set(Some((get_time(), i, c, k)));
    }
    SWEEPING.set(f.active);
    SWEEP.set(sweep);
}

/// The melt's clock and what it pays, while it runs: (seconds in, starshine paid, balance before).
fn melt_t() -> Option<(f32, u32, u32)> {
    let (start, paid, old) = MELT.get()?;
    let t = CLOCK.with_borrow(|c| c.pinned).unwrap_or((get_time() - start) as f32 + CHOOSE);
    if t >= CHIP_OUT && CLOCK.with_borrow(|c| c.pinned).is_none() {
        MELT.set(None);
        return None;
    }
    Some((t, paid, old))
}

/// The "melt it" plate on nook `i`: the grown crystal melts into starshine at the moon forge and grows again.
fn melt(save: &mut Save, store: &Store, i: usize) {
    let Some(Bud::Crystal(c)) = save.caves.nooks[i].bud else { return };
    let Some((paid, shimmer)) = save.melt_crystal(i) else { return };
    reveal_shimmer(save, shimmer);
    crate::log::log("melt", &format!("crystal={c:?} paid={paid} shimmer={shimmer}"));
    store.write(save);
    MELT.set(Some((get_time(), paid, save.starshine - paid)));
    MOMENT.set(Some((get_time(), i, c, caves::charm_of(c))));
}

/// The balance the chip shows `t` seconds into a melt: the old one until shards land, then a share of `paid` per shard.
fn chip_count(t: f32, old: u32, paid: u32) -> u32 {
    let landed = (0..SHARDS).filter(|&j| t >= POUR_AT + 0.12 * j as f32 + 0.8).count() as u32;
    old + paid * landed / SHARDS as u32
}

/// Why the bench refuses crystal `c`: no unlocked charm for it comes before a full satchel.
fn refusal(save: &Save, c: Crystal) -> &'static str {
    if caves::charm_for(c, &save.satchel.unlocked).is_none() { "no_charm" } else { "satchel_full" }
}

/// The plate (or a tap on the hero) on nook `i`: grow or plant it, set its magic into the bench, or pick it.
fn act(save: &mut Save, store: &Store, i: usize) -> Option<Event> {
    let level = save.progress.level();
    let (bud, ready) = (save.caves.nooks[i].bud, save.caves.ready(i));
    match (bud, ready) {
        (None, _) => {
            let roll = (miniquad::date::now() * 1000.0) as u64;
            if save.caves.plant(i, &mut save.garden, roll, level, &save.satchel.unlocked).is_some() {
                sfx::play("pour-mana");
                SWITCHED.set(get_time());
                store.write(save);
            } else if i >= CRYSTAL_NOOKS && !save.garden.seeds.iter().any(|s| s.grows_in_caves()) {
                crate::log::log("plate_refused", "reason=no_seed");
                why_not("win a level for a chance at a mushroom seed \u{2728}");
            } else {
                crate::log::log("plate_refused", "reason=short_on_pour");
                return Some(Event::OpenLevel); // the plate says "play": a level makes the purple (#1360)
            }
        }
        // #691: the bench is the only use that works, so the plate goes straight to its moment (no menu to dismiss)
        (Some(Bud::Crystal(c)), true) => match save.bench_crystal(i) {
            Some((k, shimmer)) => {
                reveal_shimmer(save, shimmer);
                store.write(save);
                MOMENT.set(Some((get_time(), i, c, k)));
            }
            None => {
                let reason = refusal(save, c);
                crate::log::log("plate_refused", &format!("reason={reason}"));
                if reason == "no_charm" {
                    why_not(&format!("the charm bench is napping till level {} \u{2728}", caves::charms_wake()));
                } else {
                    why_not(&format!("satchel full \u{b7} use a charm or melt it to {STARSHINE_NAME} \u{2728}"));
                }
            }
        },
        (Some(Bud::Plant(_)), true) => pick_mushroom(save, store, i, Mock::new().p(195.0, 360.0), 160.0),
        _ => {} // growing: nothing to do (the sweep helps it along)
    }
    None
}

/// Picks the ripe mushroom in nook `i` and sends it flying from `from` into the pantry.
fn pick_mushroom(save: &mut Save, store: &Store, i: usize, from: Vec2, height: f32) {
    if let Some(s) = save.caves.pick(i, &mut save.garden) {
        super::garden::teach(save, Bud::Plant(s));
        store.write(save);
        CROPS.with_borrow_mut(|v| {
            PickedCrop::record(v, Bud::Plant(s), from, height);
            PickedCrop::pop_last(v, "pop-1"); // plays as it lifts, like the sweep (#1265)
        });
        crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
    }
}

/// Whether `p` is inside the arch `pts` (a convex lancet), `pad` in from its edge.
pub(super) fn inside(pts: &[Vec2], p: Vec2, pad: f32) -> bool {
    let c = pts.iter().fold(Vec2::ZERO, |a, &q| a + q) / pts.len() as f32;
    pts.iter().zip(pts.iter().cycle().skip(1)).all(|(&a, &b)| {
        let n = (b - a).perp().normalize_or_zero();
        (p - a).dot(n) * n.dot(c - a).signum() >= pad
    })
}

/// The hero: a cave in the arch `r`, lit by what grows on its ledge. Only the drip, the spores, the wall glints and the
/// nook itself move. `magic` is the magic moment's clock (the crystal lifts, gives its magic, settles back a baby);
#[allow(clippy::too_many_arguments)]
fn cave(jw: &Jewels, k: &Mock, r: Rect, art: [&Plants; 3], bud: Option<Bud>, stage: Stage, magic: Option<f32>, e: f32, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let tint = tint_of(bud);
    let ledge = vec2(r.center().x, r.bottom() - 96.0 * m);
    let heart = ledge - vec2(0.0, 70.0 * m);
    let pulse = 0.85 + 0.15 * (now * 1.3).sin() + magic.map_or(0.0, |t| (1.0 - ((t - 0.4) / 0.5).abs()).max(0.0) * 0.6);
    jw.glow(r.center(), r.w * 0.95, fade(tint, 0.14));
    // the rock: near black at the walls, lit in the nook's colour round the ledge
    let rock = |p: Vec2| {
        let lit = (1.0 - p.distance(heart) / (r.h * 0.62)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        mix(mix(CAVE_TOP, CAVE_LOW, y), mix(CAVE_LIT, tint, 0.25), 0.8 * lit * pulse.min(1.2))
    };
    let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, rock(p));
    let vertices = std::iter::once(v(heart)).chain(pts.iter().map(|&p| v(p))).collect();
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    // strata: faint curved lines in the rock
    for j in 0..5 {
        let y = r.y + (190.0 + 42.0 * j as f32) * m;
        draw_arc(r.center().x, y + 300.0 * m, 32, 300.0 * m, 250.0 + 4.0 * j as f32, 1.0 * m, 40.0 - 8.0 * j as f32, fade(CAVE_ARC, 0.5));
    }
    // the walls: rough rock bulging in from both sides below the shoulder, lit along their inner edge
    let shoulder = r.y + r.w * 0.62;
    for side in [-1.0f32, 1.0] {
        let edge = |y: f32| {
            let u = (y - shoulder) / (r.bottom() - shoulder);
            (22.0 + 18.0 * (u * 7.0 + side).sin() + 10.0 * (u * 17.0).sin()) * m
        };
        let x0 = if side < 0.0 { r.x + 2.0 * m } else { r.right() - 2.0 * m };
        for j in 0..18 {
            let (ya, yb) = (shoulder + (r.bottom() - shoulder) * j as f32 / 18.0, shoulder + (r.bottom() - shoulder) * (j + 1) as f32 / 18.0);
            let (xa, xb) = (x0 - side * edge(ya), x0 - side * edge(yb));
            draw_triangle(vec2(x0, ya), vec2(xa, ya), vec2(xb, yb), CAVE_SHELF);
            draw_triangle(vec2(x0, ya), vec2(xb, yb), vec2(x0, yb), CAVE_SHELF);
            draw_line(xa, ya, xb, yb, 1.6 * m, fade(mix(CAVE_EDGE, tint, 0.3), 0.8));
        }
    }
    // stalactites: each base is a chord between two of the arch's own points, so none can poke outside it
    for (n, &i) in [5usize, 8, 11, 13, 19, 21, 24, 27].iter().enumerate() {
        let (a, b) = (pts[i - 1], pts[i + 1]);
        let p = (a + b) / 2.0;
        let tip = p + vec2((r.center().x - p.x) * 0.06, (40.0 + 40.0 * jewel::hash(330, n as u32)) * m);
        draw_triangle(a, b, tip, STALACTITE);
        draw_triangle(p, b, tip, STALACTITE_LIT);
        draw_line(p.x, p.y, tip.x, tip.y, 1.2 * m, fade(tint, 0.5));
        draw_circle(tip.x, tip.y, 1.4 * m, fade(mix(tint, WHITE, 0.5), 0.7));
    }
    // a slow drip every 2.6 s from one stalactite into the pool, with two ripples
    let pool = vec2(r.x + 80.0 * m, r.bottom() - 26.0 * m);
    let src = pts[8] + vec2((r.center().x - pts[8].x) * 0.06, 40.0 * m);
    let drip = (now / 2.6).fract();
    if drip < 0.35 {
        let p = src.lerp(vec2(src.x, pool.y), (drip / 0.35).powi(2));
        draw_circle(p.x, p.y, 2.2 * m, fade(DRIP, 0.8));
    }
    let fl = r.bottom() - 52.0 * m;
    quad(vec2(r.right() - 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, r.bottom()), vec2(r.x + 3.0 * m, fl), vec2(r.right() - 3.0 * m, fl), FLOOR_FRONT, FLOOR_BACK);
    draw_ellipse(pool.x, pool.y, 48.0 * m, 11.0 * m, 0.0, OUTLINE);
    draw_ellipse(pool.x, pool.y, 46.0 * m, 9.0 * m, 0.0, POOL);
    draw_ellipse(pool.x + 6.0 * m, pool.y - 1.0 * m, 22.0 * m, 3.0 * m, 0.0, fade(tint, 0.35 * pulse));
    if drip >= 0.35 {
        let u = (drip - 0.35) / 0.65;
        for (lag, d) in [(0.0, 1.0), (0.25, 0.7)] {
            let uu = (u - lag).max(0.0);
            draw_ellipse_lines(pool.x, pool.y, 40.0 * m * uu, 8.0 * m * uu, 0.0, 1.2 * m, fade(DRIP, 0.6 * d * (1.0 - uu)));
        }
    }
    // three stalagmites on the right floor, set in from the edge
    for (dx, h) in [(-50.0, 30.0), (-34.0, 46.0), (-19.0, 22.0)] {
        let b = vec2(r.right() + dx * m, r.bottom() - 6.0 * m);
        draw_triangle(b - vec2(9.0 * m, 0.0), b + vec2(9.0 * m, 0.0), b - vec2(0.0, h * m), STALAGMITE);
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
    // the ledge: a rock shelf with a lit top and moss beads along its front; mushrooms get a soil patch
    let lw = 112.0 * m;
    draw_ellipse(ledge.x, ledge.y + 20.0 * m, lw + 2.0 * m, 30.0 * m, 0.0, OUTLINE);
    draw_ellipse(ledge.x, ledge.y + 18.0 * m, lw, 28.0 * m, 0.0, LEDGE_SIDE);
    draw_rectangle(ledge.x - lw, ledge.y, lw * 2.0, 18.0 * m, LEDGE_SIDE);
    draw_ellipse(ledge.x, ledge.y, lw + 2.0 * m, 22.0 * m, 0.0, OUTLINE);
    draw_ellipse(ledge.x, ledge.y, lw, 20.0 * m, 0.0, ROCK);
    draw_ellipse(ledge.x - 10.0 * m, ledge.y - 3.0 * m, lw * 0.8, 13.0 * m, 0.0, mix(LEDGE_HI, tint, 0.25));
    for i in 0..12 {
        let ang = i as f32 / 12.0 * TAU;
        if ang.sin() < 0.1 {
            continue;
        }
        let p = ledge + vec2(ang.cos() * (lw / m - 4.0), ang.sin() * 19.0) * m;
        draw_circle(p.x, p.y, 4.0 * m, MOSS);
        draw_circle(p.x - 1.0 * m, p.y - 1.5 * m, 2.6 * m, MOSS_HI);
    }
    if matches!(bud, Some(Bud::Plant(_))) {
        draw_ellipse(ledge.x, ledge.y - 1.0 * m, 62.0 * m, 11.0 * m, 0.0, SOIL_DEEP);
        draw_ellipse(ledge.x, ledge.y - 2.0 * m, 56.0 * m, 8.0 * m, 0.0, SOIL);
    }
    // the nook breathes and glows; picking another pops it in with sparkles. In the magic the crystal lifts and gives
    // up its magic, then settles back as a baby
    let su = ((get_time() - SWITCHED.get()) / 0.32).clamp(0.0, 1.0) as f32;
    let arrive = pop(e, 0.45, 0.45).min(pop(su, 0.0, 1.0));
    let (lift, give) = magic.map_or((0.0, 0.0), |t| (ease((t - 1.7) / 0.4) * (1.0 - ease((t - 2.8) / 0.3)) * 26.0, ((t - 1.9) / 0.9).clamp(0.0, 1.0)));
    let settle = |t: f32, at: f32| if t < at { 1.0 } else if t < at + 0.1 { 1.0 - (t - at) / 0.1 } else { pop(t, at + 0.1, 0.35) };
    let regrow = magic.map_or(1.0, |t| settle(t, 3.0));
    // a tap on the hero presses it down (0.96 for 80 ms, #701); with nothing to do it also wiggles
    let (tap, nothing) = HERO.get();
    let (press, wiggle) = place::press(tap, nothing);
    let seat = ledge + vec2(wiggle * m, -(2.0 + lift) * m);
    jw.glow(heart - vec2(0.0, lift * m), 110.0 * m * pulse, fade(tint, if bud.is_some() { 0.45 } else { 0.2 }));
    if give > 0.0 && give < 1.0 {
        jw.glow(heart - vec2(0.0, lift * m), 60.0 * m, fade(WHITE, 0.6 * (give * std::f32::consts::PI).sin()));
    }
    let h = 160.0 * m * (1.0 + (now * 1.4).sin() * 0.008) * arrive * regrow * press;
    match bud {
        Some(b) if h > 1.0 => grown(art, b, stage, seat, super::cup::bloom_h_fit(art, b, h, 220.0 * m)),
        Some(_) => {}
        None => jewel::sparkle(heart, 16.0 * m * (0.7 + 0.3 * (now * 2.0).sin()) * arrive, now * 20.0, fade(WHITE, 0.85)),
    }
    for (u, dy) in [(su, -80.0), (magic.map_or(1.0, |t| ((t - 3.05) / 0.6).clamp(0.0, 1.0)), -40.0)] {
        if u > 0.0 && u < 1.0 {
            for i in 0..8 {
                let q = ledge + vec2(0.0, dy * m) + Vec2::from_angle(i as f32 * TAU / 8.0) * (40.0 + 50.0 * u) * m;
                jewel::sparkle(q, 7.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
            }
        }
    }
    // spores rising slowly from the moss, in mint and the nook's colour; any outside the arch are skipped
    for i in 0..14 {
        let u = (now * 0.04 * (1.0 + jewel::hash(340, i)) + jewel::hash(341, i)) % 1.0;
        let p = vec2(r.x + r.w * (0.12 + 0.76 * jewel::hash(342, i)) + (now * 0.6 + i as f32).sin() * 8.0 * m, r.bottom() - 40.0 * m - u * 300.0 * m);
        if !inside(&pts, p, 10.0 * m) {
            continue;
        }
        let a = (u * std::f32::consts::PI).sin();
        let col = if i % 3 == 0 { tint } else { MINT_GLOW };
        jw.glow(p, 7.0 * m, fade(col, 0.4 * a));
        draw_circle(p.x, p.y, 1.3 * m, fade(mix(col, WHITE, 0.5), 0.8 * a));
    }
    place::hero_frame(jw, &pts, VIOLET, m, now);
}

/// The tunnel that ends the picker row: a dark mouth in the rock with faint glints, where new nooks are found.
fn tunnel(jw: &Jewels, c: Vec2, r: f32, m: f32, now: f32) {
    locket(jw, c, r, m, 0.6, None, false);
    let mouth = Rect::new(c.x - r * 0.5, c.y - r * 0.55, r, r * 1.1);
    let pts = lancet_pts(mouth);
    crate::blockers::fan(mouth.center(), &pts, CAVE_MOUTH);
    for w in pts.windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, fade(SILVER_PALE, 0.6));
    }
    for i in 0..3 {
        let q = mouth.center() + vec2(jewel::hash(350, i) - 0.5, jewel::hash(351, i) - 0.3) * r * 0.6;
        let tw = 0.5 + 0.5 * (now * 1.7 + i as f32 * 2.1).sin();
        jw.glow(q, 5.0 * m, fade(GEMS[VIOLET], 0.6 * tw));
        draw_circle(q.x, q.y, 1.0 * m, fade(WHITE, tw));
    }
    place::caption(c, r, "tunnel", false, 0.6, m);
}

/// "Use its magic" over the hero `r`: the crystal hums, it lifts and pours a stream of liquid starlight into the charm
/// bench, which fills and bursts out its "+1" `charm`, and the crystal settles back as a baby.
fn magic_moment(jw: &Jewels, k: &Mock, r: Rect, save: &Save, charm: usize, t: f32, now: f32) {
    let m = k.m;
    let heart = vec2(r.center().x, r.bottom() - 166.0 * m);
    if t < 1.2 {
        for j in 0..3 {
            let u = ((t - 0.15 * j as f32) / 0.8).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                draw_circle_lines(heart.x, heart.y, 30.0 * m + 90.0 * m * ease(u), 2.0 * m * (1.0 - u), fade(GEMS[VIOLET], 0.8 * (1.0 - u)));
            }
        }
    }
    let bench = k.p(USE_AT.0, USE_AT.1);
    let t0 = 0.59;
    let s = pop(t, t0, 0.4);
    let brim = ease((t - 2.0) / 0.8);
    let burst = pop(t, 2.85, 0.25) - ease((t - 3.1) / 0.3);
    let gone = ease((t - 3.4) / 0.3);
    let rr = 24.0 * m * s * (1.0 + 0.2 * burst) * (1.0 - gone);
    if s > 0.0 && rr > 0.5 {
        let p = heart.lerp(bench, ease((t - t0) / 0.4));
        let awake = save.satchel.unlocked[charm];
        let why = format!("the {} is napping till level {} \u{2728}", NAMES[charm], UNLOCK_AT[charm]);
        let state = if awake { State::Normal } else { State::Locked { why: &why, at_level: None } };
        // nothing waits for a tap here, so the bench stays asleep: it must not squash or tick mid-pour (#877)
        control::asleep(true, || Locket::new(p, rr, 2).ring(t > 1.4).state(state).draw(jw, &|q| jw.item(charm, q, rr * 0.72, now)));
        if brim > 0.0 {
            jw.glow(p, rr * 2.2, fade(STARSHINE, 0.5 * brim));
            draw_arc(p.x, p.y, 40, rr + 5.0 * m, -90.0, 2.6 * m, 360.0 * brim, STARSHINE);
        }
        let label = if awake { USES.to_string() } else { format!("{USES} \u{b7} level {}", UNLOCK_AT[charm]) };
        // the bench's label steps aside for its "+1" as it bursts
        let la = ease((t - t0 - 0.2) / 0.3) * (1.0 - ease((t - 2.7) / 0.2));
        text(Style::Caption.px(12.0 * m).tint(fade(if awake { SILVER } else { LABEL }, la)), &label, vec2(p.x, p.y + rr + 18.0 * m), 0.5);
        if (1.3..1.7).contains(&t) {
            let u = (t - 1.3) / 0.4;
            draw_circle_lines(p.x, p.y, rr + 4.0 * m + 18.0 * m * u, 2.4 * m * (1.0 - u), fade(WHITE, 1.0 - u));
        }
    }
    // the stream of liquid starlight from the crystal up into the bench
    if (1.9..3.0).contains(&t) {
        let from = heart - vec2(0.0, 26.0 * m);
        let fade_in = ((t - 1.9) / 0.2).min(1.0) * ((3.0 - t) / 0.2).min(1.0);
        for i in 0..26 {
            let u = ((t - 1.9) * 1.6 + i as f32 / 26.0).fract();
            let wob = (u * 9.0 + now * 6.0 + i as f32).sin() * 7.0 * m * (u * std::f32::consts::PI).sin();
            let q = from.lerp(bench, u) + vec2(wob, 0.0);
            draw_circle(q.x, q.y, (2.8 - 1.2 * u) * m, fade(STARSHINE, 0.9 * fade_in));
            if i % 5 == 0 {
                jewel::sparkle(q, 6.0 * m * fade_in, 0.0, fade(WHITE, fade_in));
            }
        }
    }
    // the burst: the bench's charm pops out big with a ring of stars, and "+1 <charm>" rises under it
    let bu = (t - 2.9) / 1.1;
    if (0.0..1.0).contains(&bu) {
        for i in 0..12 {
            let q = bench + Vec2::from_angle(i as f32 / 12.0 * TAU + 0.3) * 70.0 * m * ease(bu) + vec2(0.0, 20.0 * m * bu);
            draw_poly(q.x, q.y, 5, 5.0 * m * (1.0 - bu * 0.6), -90.0 + bu * 200.0, fade(STARSHINE, 1.0 - bu));
            jewel::sparkle(q, 6.0 * m * (1.0 - bu), 0.0, fade(WHITE, 1.0 - bu));
        }
        let a = (1.0 - bu) * ease(bu * 5.0);
        jw.glow(bench, 40.0 * m, fade(STARSHINE, 0.6 * a));
        jw.item(charm, bench, 22.0 * m * pop(t, 2.9, 0.3) * (1.0 - 0.3 * bu), now);
        text(Style::Number.px(17.0 * m).tint(fade(STARSHINE, a)), &format!("+1 {}", NAMES[charm]), vec2(bench.x - 30.0 * m, bench.y + (60.0 - 16.0 * bu) * m), 0.5);
    }
}

/// The melt over the hero `r` (#444): the crystal's light flows up into the moon forge, the starshine chip slides in
/// under the mana count with the old balance, at `POUR_AT` shards spill out (four tumble, five arc into the chip on
/// faint trails) as "+N" rises, and the chip counts up as they land, glows once and settles. Reduced motion has no
/// flight: the count just goes up.
fn melt_moment(jw: &Jewels, k: &Mock, r: Rect, t: f32, paid: u32, old: u32, now: f32) {
    let m = k.m;
    let calm = ui::motion::reduced();
    let heart = vec2(r.center().x, r.bottom() - 166.0 * m);
    let forge = vec2(r.center().x, r.y + 110.0 * m);
    let chip = k.p(CHIP_AT.0, CHIP_AT.1);
    let tip = chip + vec2(-24.0 * m, 0.0); // the shard in the chip
    // the chip slides in from the header, rests, and leaves
    let a = ease((t - 1.3) / 0.4) * (1.0 - ease((t - CHIP_OUT + 0.3) / 0.3));
    let c = chip - vec2(0.0, if calm { 0.0 } else { (1.0 - ease((t - 1.3) / 0.4)) * 14.0 * m });
    let land_end = if calm { POUR_AT + 0.6 } else { LAND };
    let glow = (1.0 - ((t - land_end - 0.25) / 0.5).abs()).max(0.0);
    let shown = if calm { old + (paid as f32 * ease((t - POUR_AT) / 0.6)) as u32 } else { chip_count(t, old, paid) };
    let shown = if t >= land_end { old + paid } else { shown };
    if a > 0.0 {
        control::starshine_chip(jw, c, m, shown, glow, a);
    }
    if t > LAND && !calm {
        return; // the forge and shards are done; only the chip and its "+N" linger
    }
    let up = pop(t, 1.3, 0.4) * (1.0 - ease((t - 3.8) / 0.3));
    if up > 0.0 {
        let rr = 24.0 * m * up;
        control::asleep(true, || Locket::new(forge, rr, 2).ring(true).draw(jw, &|q| icon::draw(Icon::Moon(icon::Phase::CRESCENT), q, rr * 1.1, fade(LAMP, 1.0))));
        text(Style::Caption.px(12.0 * m).tint(fade(SILVER, ease((t - 1.6) / 0.3) * (1.0 - ease((t - 2.7) / 0.2)))), "moon forge", vec2(forge.x, forge.y + rr + 18.0 * m), 0.5);
        jw.glow(forge, rr * 2.2, fade(STARSHINE, 0.3 * up));
    }
    // the crystal's light flows up into the forge
    if !calm && (1.7..POUR_AT).contains(&t) {
        let fade_in = ((t - 1.7) / 0.2).min(1.0) * ((POUR_AT - t) / 0.2).min(1.0);
        for i in 0..18 {
            let u = ((t - 1.7) * 1.5 + i as f32 / 18.0).fract();
            let q = (heart - vec2(0.0, 26.0 * m)).lerp(forge, u) + vec2((u * 9.0 + now * 6.0 + i as f32).sin() * 5.0 * m * (u * std::f32::consts::PI).sin(), 0.0);
            jw.glow(q, (4.0 - 1.5 * u) * m, fade(STARSHINE, 0.9 * fade_in));
        }
    }
    // the pour: four shards tumble around the forge, five arc into the chip, each on a faint trail
    let pu = (t - POUR_AT) / 1.0;
    if !calm && (0.0..1.0).contains(&pu) {
        for j in 0..4 {
            let dir = Vec2::from_angle(j as f32 * TAU / 4.0 + 0.7);
            let q = forge + dir * 34.0 * m * ease(pu) + vec2(0.0, 36.0 * m * pu * pu);
            icon::shard(q, 4.5 * m, false, 1.0 - pu * pu);
        }
    }
    if !calm {
        for j in 0..SHARDS {
            let u = (t - POUR_AT - 0.12 * j as f32) / 0.8;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let at = |u: f32| forge.lerp(tip, ease(u)) - vec2(0.0, 20.0 * m * (u * std::f32::consts::PI).sin());
            for back in 1..=3 {
                let tu = u - 0.06 * back as f32;
                if tu > 0.0 {
                    let q = at(tu);
                    jw.glow(q, (5.0 - back as f32 * 0.9) * m, fade(SHARD_FACET, 0.5 / back as f32));
                }
            }
            icon::shard(at(u), 8.0 * m, false, 1.0);
        }
    }
    // "+N" in lamp gold rises beside the forge
    let bu = (t - POUR_AT) / 1.1;
    if (0.0..1.0).contains(&bu) {
        let a = (1.0 - bu) * ease(bu * 5.0);
        text(Style::Number.px(20.0 * m).tint(fade(LAMP, a)), &format!("+{paid}"), vec2(forge.x + 48.0 * m, forge.y - (4.0 + 18.0 * bu * if calm { 0.0 } else { 1.0 }) * m), 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::caves::Nook;
    use coven_meta::garden::Species;

    #[test]
    fn a_full_satchel_with_no_charm_for_the_crystal_says_no_charm() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        s.satchel.uses = [caves::BENCH_CAP; coven_meta::satchel::ITEMS];
        assert!(caves::satchel_full(&s.satchel));
        assert_eq!(refusal(&s, Crystal::Ruby), "no_charm", "#1244: the napping bench comes first");
        s.satchel.unlock(u32::MAX);
        assert_eq!(refusal(&s, Crystal::Ruby), "satchel_full");
    }

    #[test]
    fn the_chip_counts_up_as_shards_land_and_settles_on_the_new_balance() {
        let _serial = crate::ui::local::serial();
        let counts: Vec<u32> = (0..60).map(|i| chip_count(i as f32 * 0.1, 340, 30)).collect();
        assert_eq!((counts[0], counts[59]), (340, 370));
        assert!(counts.windows(2).all(|w| w[0] <= w[1]) && counts.contains(&352), "it climbs shard by shard");
    }

    #[test]
    fn the_plaque_and_plate_say_what_each_nook_is_doing() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        assert_eq!((todo(&s, 0), todo(&s, 3)), (None, None), "no charm and no mushroom seeds yet: both nooks nap");
        assert_eq!(plaque_text(&s, 3).1, format!("napping till moon {} \u{b7} {} more focus minutes \u{2728}", caves::mushrooms_wake(), coven_meta::xp::xp_for(caves::mushrooms_wake()).div_ceil(coven_meta::xp::XP_PER_MINUTE)));
        s.satchel.unlock(u32::MAX);
        s.satchel.uses = Default::default(); // the free uses would fill the bench's cap
        s.progress.xp = coven_meta::xp::xp_for(caves::mushrooms_wake());
        assert_eq!(plaque_text(&s, 3).1, "win a level for a chance at a mushroom seed \u{2728}");
        assert_eq!(plaque_text(&s, 0).0, "crystal nook");
        assert_eq!((todo(&s, 0), todo(&s, 3)), (Some("grow a crystal"), Some("plant a mushroom")));
        s.caves.nooks[0] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[3] = Nook { bud: Some(Bud::Plant(Species::Enoki)), grown: 5, regrowing: true, ..Default::default() };
        assert_eq!(plaque_text(&s, 0), ("ruby".into(), format!("grown \u{b7} set it in a charm or melt it to {STARSHINE_NAME}")));
        assert_eq!(todo(&s, 0), Some("use its magic"));
        s.satchel.uses[0] = caves::BENCH_CAP;
        assert_eq!(plaque_text(&s, 0).1, format!("satchel full \u{b7} melt it to {STARSHINE_NAME}"));
        assert!(!starts_sweep(&s, 0), "the full bench takes nothing");
        assert_eq!(todo(&s, 0), None, "no plate for an action the full bench refuses");
        assert!(melts(&s, 0), "a full satchel still offers the melt");
        s.satchel.uses[0] = 0;
        assert_eq!(plaque_text(&s, 3).1, format!("{} focused min to grow again", caves::MUSHROOM_MIN - 5));
        assert_eq!(todo(&s, 3), None, "no violet to help");
        s.garden.mana[VIOLET] = 1;
        assert_eq!(todo(&s, 3), None, "a growing nook has no plate, the sweep helps it (#688)");
        assert!(sweeps(&s, 3));
        assert!(matches!(stage(&s.caves, 0), Stage::Bloom) && matches!(stage(&s.caves, 3), Stage::Sprout));
    }

    fn grown_save() -> Save {
        let mut s = Save::new();
        s.satchel.unlock(u32::MAX);
        s.satchel.uses = Default::default(); // the free uses would fill the bench's cap
        s.caves.nooks[1] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[2] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[3] = Nook { bud: Some(Bud::Plant(coven_meta::garden::Species::Enoki)), grown: 5, ..Default::default() };
        s.caves.nooks[4] = Nook { bud: Some(Bud::Plant(coven_meta::garden::Species::Enoki)), grown: caves::MUSHROOM_MIN, ..Default::default() };
        s
    }

    #[test]
    fn it_opens_on_the_first_nook_with_something_ready() {
        let _serial = crate::ui::local::serial();
        let s = grown_save();
        assert_eq!(first_ready(&s.caves, 3), 1);
        assert_eq!(first_ready(&Save::new().caves, 3), 3, "nothing ready keeps the last pick");
    }

    #[test]
    fn a_hero_tap_has_the_plates_job_on_a_grown_crystal_or_mushroom_and_none_while_growing() {
        let _serial = crate::ui::local::serial();
        let s = grown_save();
        assert_eq!((todo(&s, 1), todo(&s, 4), todo(&s, 3)), (Some("use its magic"), Some("pick it"), None));
    }

    #[test]
    fn the_plate_says_play_only_while_the_purple_is_short() {
        let _serial = crate::ui::local::serial();
        let mut s = grown_save();
        s.progress.xp = coven_meta::xp::xp_for(caves::mushrooms_wake().max(caves::wakes()) + 30);
        s.garden.mana[VIOLET] = 0;
        assert!(purple_short(&s, 0), "a crystal nook short of purple points at a level");
        assert!(!purple_short(&s, 1), "a grown nook is not an empty plate");
        s.garden.mana[VIOLET] = POUR;
        assert!(!purple_short(&s, 0), "enough purple: the plate grows it");
        s.garden.mana[VIOLET] = 0;
        s.garden.seeds.clear();
        assert!(!purple_short(&s, NOOKS - 1) || s.garden.seeds.iter().any(|x| x.grows_in_caves()), "no seed: the no_seed bubble stays");
    }

    #[test]
    fn a_food_sweep_passes_crystals_and_growing_mushrooms() {
        let _serial = crate::ui::local::serial();
        let mut s = grown_save();
        s.garden.mana[VIOLET] = 1;
        assert_eq!((0..NOOKS).filter(|&i| ripe_mushroom(&s, i)).collect::<Vec<_>>(), [4]);
        assert!(matches!(sweep_one(&mut s, 4), Some(Hit::Picked(_))));
        assert!(!ripe_mushroom(&s, 4) && s.caves.nooks[4].regrowing);
    }

    #[test]
    fn a_sweep_sets_every_crystal_picks_mushrooms_and_helps_growing_nooks() {
        let _serial = crate::ui::local::serial();
        let mut s = grown_save();
        s.garden.mana[VIOLET] = 1;
        s.rewards.rng = 3; // no shimmer crystal in this one (#447)
        let before: u32 = s.satchel.uses.iter().sum();
        assert!((1..=4).all(|i| sweeps(&s, i)) && !sweeps(&s, 0));
        assert!(matches!(sweep_one(&mut s, 1), Some(Hit::Set(..))) && matches!(sweep_one(&mut s, 2), Some(Hit::Set(..))));
        assert!(matches!(sweep_one(&mut s, 4), Some(Hit::Picked(_))) && matches!(sweep_one(&mut s, 3), Some(Hit::Helped)));
        assert!(sweep_one(&mut s, 3).is_none(), "once a growth");
        assert_eq!(s.satchel.uses.iter().sum::<u32>() - before, 2, "two charms set");
    }

    #[test]
    fn a_crystal_only_sweep_floats_one_plus_one_per_crystal_sets_the_first_and_rushes_nothing() {
        let _serial = crate::ui::local::serial();
        let mut s = grown_save();
        s.caves.nooks[3] = Nook::default();
        s.caves.nooks[4] = Nook::default();
        let counts: Vec<bool> = (0..NOOKS).map(|i| sweeps(&s, i)).collect();
        let over = |p: Vec2| (p.x >= 0.0).then(|| (p.x / 100.0) as usize).filter(|&i| counts.get(i) == Some(&true));
        let (mut slot, mut got) = (None, vec![]);
        sweep::drive(&mut slot, true, vec2(150.0, 0.0), true, 100.0, over, |_| true);
        sweep::drive(&mut slot, false, vec2(290.0, 0.0), true, 100.0, over, |i| {
            got.push((i, marks(&sweep_one(&mut s, i).unwrap())));
            true
        });
        let f = sweep::drive(&mut slot, false, vec2(290.0, 0.0), false, 100.0, over, |_| true);
        assert_eq!(f.lifted, Some(true), "a lift after a sweep starts the moment and logs `rush`");
        let k = got[0].1 .2.unwrap().1;
        assert_eq!(got, vec![(1, (Some("+1"), 0, Some((Crystal::Ruby, k)))), (2, (Some("+1"), 0, got[1].1 .2))]);
        assert_eq!(got.iter().map(|g| g.1 .1).sum::<u32>(), 0, "no nook rushed, so no `rush n=` line");
        assert_eq!(marks(&Hit::Helped), (Some("+5 min"), 1, None));
    }

    #[test]
    fn a_swipe_from_a_growing_nook_turns_the_page_but_a_running_sweep_helps_it() {
        let _serial = crate::ui::local::serial();
        let mut s = grown_save();
        s.garden.mana[VIOLET] = 1;
        assert!(!starts_sweep(&s, 3) && sweeps(&s, 3), "growing: no sweep starts there, but one crossing it helps");
        assert!(starts_sweep(&s, 1) && starts_sweep(&s, 4));
    }
}
