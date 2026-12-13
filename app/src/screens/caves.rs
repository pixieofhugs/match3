//! "Caves" (#439): the nooks of crystals and mushrooms on the shape the places share (`place`). The picked nook sits on
//! a rock ledge in a cave lit by what grows there: stalactites built from the arch's own outline, a dripping pool,
//! crystal clusters in the walls, spores rising. A grown crystal's "use its magic" goes straight to the charm bench
//! moment (#691); only the bench works yet, so the three-use menu (the outfit #446 and the moon forge #444 sleep) is
//! bypassed until a second use ships. A ripe mushroom is picked into the pantry with the Garden's harvest moment.
use super::garden::{GATHER, bud_name, gathered_colours, grown, harvest_moment, landings, locket_ground, produce};
use super::place::{self, ease, pop};
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::caves::{self, Caves, CRYSTAL_NOOKS, NOOKS};
use coven_meta::garden::{Bud, Crystal, POUR, PURPLE};
use coven_meta::satchel::{NAMES, UNLOCK_AT};
use coven_meta::Save;
use std::cell::{Cell, RefCell};
use super::sweep::{self, Sweep};

const VIOLET: usize = PURPLE as usize;
/// The magic moment's clock: its uses have bloomed and wait for a pick by `CHOOSE`; it ends at `MAGIC_END`.
const CHOOSE: f32 = 1.3;
const MAGIC_END: f32 = 4.0;
/// The mushroom's harvest moment (it lands in the pantry as the Garden's does).
const PICK_LEN: f32 = 3.6;
/// The three uses, as the moment fans them out: her mirror (#446), the moon forge (#444), the charm bench.
const USES: [&str; 3] = ["outfit", "moon forge", "charm bench"];
const USE_AT: [(f32, f32); 3] = [(112.0, 230.0), (195.0, 196.0), (278.0, 230.0)];
const BENCH: usize = 2;

/// A moment running: (when, its nook, what it held, the charm it made; None is a mushroom picked).
type Running = (f64, usize, Bud, Option<usize>);

thread_local! {
    static PICK: Cell<usize> = const { Cell::new(0) };
    /// When the screen opened (a launch straight into it counts as long ago, so it shows settled).
    static OPEN: Cell<f64> = const { Cell::new(-9.0) };
    static SWITCHED: Cell<f64> = const { Cell::new(-9.0) };
    /// "Use its magic" is open on the picked crystal: when its uses began to bloom (not opened while the bench is the only use).
    static MENU: Cell<Option<f64>> = const { Cell::new(None) };
    static MOMENT: Cell<Option<Running>> = const { Cell::new(None) };
    /// The finger's sweep along the picker row, from its press to its release.
    static SWEEPING: Cell<bool> = const { Cell::new(false) };
    static SWEEP: RefCell<Option<Sweep>> = const { RefCell::new(None) };
    /// Nooks just picked by a sweep, for their little pop: (when, nook).
    static POPS: RefCell<Vec<(f64, usize)>> = const { RefCell::new(Vec::new()) };
    /// The first crystal a sweep set into the bench: (its nook, the crystal, the charm it made).
    static SET: Cell<Option<(usize, Crystal, usize)>> = const { Cell::new(None) };
    /// Little floats a sweep leaves on the lockets it crossed ("+1" a charm set, "+5 min" a nook helped): (when, nook, text).
    static FLOATS: RefCell<Vec<(f64, usize, &'static str)>> = const { RefCell::new(Vec::new()) };
    /// Nooks the running sweep helped along, for the `rush` log line.
    static RUSHED: Cell<u32> = const { Cell::new(0) };
    /// The screen just opened: the first frame picks the first nook with something ready.
    static FRESH: Cell<bool> = const { Cell::new(false) };
    /// The last tap on the hero: (when, whether it had nothing to do and so wiggles).
    static HERO: Cell<(f64, bool)> = const { Cell::new((-9.0, false)) };
    /// Desktop testing: the magic moment held at this many seconds in, on the picked nook.
    static PINNED: Cell<Option<f32>> = const { Cell::new(None) };
    /// Desktop testing: the opening held at this many seconds in (SIGILS_PAGE_T).
    static HELD: Cell<Option<f32>> = const { Cell::new(None) };
}

/// The Caves are opening: their lockets bloom in and the nook pops in from now (or held `held` seconds in, for shots).
pub fn open(held: Option<f32>) {
    OPEN.set(get_time());
    HELD.set(held);
    MENU.set(None);
    FRESH.set(true);
}

/// The nook to open on: the first with something ready (a grown crystal or a bloomed mushroom), else `last`.
fn first_ready(c: &Caves, last: usize) -> usize {
    (0..NOOKS).find(|&i| c.ready(i)).unwrap_or(last)
}

/// Desktop testing: holds the magic moment `t` seconds in, to shoot it.
pub fn pin_moment(t: f32) {
    PINNED.set(Some(t));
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
    let name = n.bud.map_or(if i < CRYSTAL_NOOKS { "Crystal Nook" } else { "Mushroom Nook" }.to_string(), bud_name);
    if let Some(lv) = c.sleeps_till(i, save.progress.level(), &save.satchel.unlocked) {
        // a crystal nook waits on the map level a charm wakes at, a mushroom nook on her (focus) level
        return (name, format!("napping till {}level {lv} \u{2728}", if i < CRYSTAL_NOOKS { "map " } else { "" }));
    }
    let line = match (n.bud, c.left(i)) {
        (None, _) if i < CRYSTAL_NOOKS => format!("pour {} {MANA} to grow a crystal", colour_name(PURPLE)),
        (None, _) if save.garden.seeds.iter().any(|s| s.grows_in_caves()) => "plant a mushroom seed".into(),
        (None, _) => "win a level for a chance at a mushroom seed \u{2728}".into(),
        (Some(Bud::Crystal(_)), Some(0)) => "grown \u{b7} full of magic".into(),
        (_, Some(0)) => "ready to pick".into(),
        (_, Some(left)) if n.regrowing => format!("{left} focused min to grow again"),
        (_, left) => format!("{} focused min to grow", left.unwrap_or(0)),
    };
    (name, line)
}

/// `todo`'s word for a grown mushroom: it has no ribbon, so the ribbon filters on this one name.
const PICK_IT: &str = "pick it";

/// The ribbon's job on nook `i`, if it has one. A tap on the hero does the same job.
fn todo(save: &Save, i: usize) -> Option<&'static str> {
    let c = &save.caves;
    match (c.nooks[i].bud, c.left(i)) {
        (None, _) if c.sleeps_till(i, save.progress.level(), &save.satchel.unlocked).is_some() => None,
        (None, _) if i < CRYSTAL_NOOKS => Some("grow a crystal"),
        (None, _) => Some("plant a mushroom"),
        (Some(Bud::Crystal(_)), Some(0)) => Some("use its magic"),
        (_, Some(0)) => Some(PICK_IT),
        _ => None, // growing: the rush is a sweep along the picker row (#688), not a ribbon
    }
}

/// The moment running, as (seconds in, its nook, what it held, the charm it made). The magic moment's clock runs
/// from its menu: it holds at `CHOOSE` until a use is picked.
fn moment(save: &Save, pick: usize) -> Option<(f32, usize, Bud, Option<usize>)> {
    if let Some(t) = PINNED.get() {
        let Some(Bud::Crystal(c)) = save.caves.nooks[pick].bud else { return None };
        return Some((t, pick, Bud::Crystal(c), Some(caves::charm_of(c))));
    }
    if let Some(start) = MENU.get() {
        let bud = save.caves.nooks[pick].bud?;
        return Some((((get_time() - start) as f32).min(CHOOSE), pick, bud, None));
    }
    let (start, i, bud, charm) = MOMENT.get()?;
    let t = (get_time() - start) as f32 + if charm.is_some() { CHOOSE } else { 0.0 };
    if t >= if charm.is_some() { MAGIC_END } else { PICK_LEN } {
        MOMENT.set(None);
        return None;
    }
    Some((t, i, bud, charm))
}

pub fn draw(save: &mut Save, store: &Store, jw: &Jewels, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = HELD.get().unwrap_or_else(|| OPEN.with(place::opened));
    let moving = moment(save, PICK.get());
    let pick = moving.map_or(PICK.get(), |(_, i, ..)| i);
    let magic = moving.filter(|mv| matches!(mv.2, Bud::Crystal(_)));
    let picking = moving.filter(|m| matches!(m.2, Bud::Plant(_)));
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
    let bud = save.caves.nooks[pick].bud.or(moving.map(|m| m.2));
    // through a moment the nook shows grown until it settles back (a pinned shot changed nothing)
    let shown = match moving {
        Some((t, ..)) if t < if magic.is_some() { 3.0 } else { 2.9 } => Stage::Bloom,
        Some(_) if PINNED.get().is_some() => Stage::Sprout,
        _ => stage(&save.caves, pick),
    };
    cave(jw, &k, big, art, bud, shown, magic.map(|m| m.0), picking.map(|m| m.0), e, now);
    if moving.is_none() {
        let (name, line) = plaque_text(save, pick);
        place::plaque(big, &name, &line, m, now);
    }

    // the picker: one gem locket per nook (crystals, then mushrooms), then the tunnel deeper in; it swipes by pages
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let shelf = parts::shelf(3, k.r(9.0, 604.0, 370.0, 100.0), NOOKS + 1, 74.0 * m, pick);
    place::first_tap(OPEN.get(), (0..=NOOKS).filter(|&i| shelf.shown(i)).map(|i| (vec2(shelf.x(i), k.p(0.0, 648.0).y), if i == pick { 29.0 } else { 25.0 } * m)), m);
    sweep_nooks(save, store, &shelf, moving.is_none());
    let sweeping = SWEEPING.get();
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
            if shelf.tapped(round_hit(c, r + 10.0 * m)) {
                why_not("ooh, the tunnel goes deeper! more nooks wait down there \u{2728}");
            }
            continue;
        }
        if let Some(lv) = save.caves.sleeps_till(i, level, &save.satchel.unlocked) {
            let why = if i < CRYSTAL_NOOKS { format!("crystals start growing once a charm wakes at map level {lv} \u{2728}") } else { format!("mushroom seeds start at lv {lv}, so this nook naps till then \u{2728}") };
            place::sleeping(jw, c, r, &if i < CRYSTAL_NOOKS { format!("map lv {lv}") } else { format!("lv {lv}") }, &why, m);
            continue;
        }
        let n = save.caves.nooks[i];
        let st = if moving.is_some_and(|(t, j, ..)| j == i && t < 3.0) { Stage::Bloom } else { stage(&save.caves, i) };
        crate::ui::control::lit_next(lantern_on() && matches!(st, Stage::Bloom));
        Locket::new(c, r, VIOLET).ring(chosen).draw(jw, &|c| {
            locket_ground(c, r, i < CRYSTAL_NOOKS);
            match n.bud.or(moving.filter(|mv| mv.1 == i).map(|mv| mv.2)) {
                Some(b) => grown(art, b, st, c + vec2(0.0, r * 0.42), r * match st { Stage::Bloom => 1.2, Stage::Bud => 1.6, Stage::Sprout => 2.6 }),
                None => jewel::sparkle(c + vec2(0.0, r * 0.1), r * 0.4 * (0.7 + 0.3 * (now * 2.2 + i as f32).sin()), 0.0, fade(tint_of(None), 0.9)),
            }
        });
        let f = if moving.is_some_and(|(t, j, ..)| j == i && t < 3.0) { 1.0 } else { frac(&save.caves, i) };
        place::progress_ring(c, r, VIOLET, f, m);
        if f >= 1.0 {
            if !lantern_on() { notify_dot(jw, c + vec2(r * 0.74, -r * 0.74), 7.5 * m, "", now) }
        }
        let label = n.bud.map_or(if i < CRYSTAL_NOOKS { "crystal" } else { "mushroom" }.to_string(), |b| bud_name(b).to_lowercase());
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
        if shelf.tapped(round_hit(c, r + 10.0 * m)) && moving.is_none() && i != pick {
            SWITCHED.set(get_time());
            PICK.set(i);
        }
    }
    shelf.unclip();
    shelf.dots(jw, k.p(195.0, 0.0).x, k.p(0.0, 714.0).y, m, now);

    // a tap on the thing in the window does the ribbon's job, or says why it can't (#701)
    if moving.is_none() && tapped(big) {
        let job = todo(save, pick).is_some();
        HERO.set((get_time(), !job));
        if job {
            act(save, store, pick);
        } else {
            why_not(&plaque_text(save, pick).1);
        }
    }

    // the ribbon and the pantry
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    if !save.swiped && moving.is_none() && !SWEEPING.get() {
        let spots: Vec<Vec2> = (0..NOOKS).filter(|&i| shelf.shown(i) && starts_sweep(save, i)).map(|i| vec2(shelf.x(i), k.p(0.0, 648.0).y)).collect();
        place::ghost(jw, &spots, e, m, now); // teaches the sweep, the way to pick by finger (#768)
    }
    // "pick it" is the hero tap and the sweep, never a ribbon (#768)
    if let (None, Some(label)) = (moving, todo(save, pick).filter(|&l| l != PICK_IT)) {
        if place::ribbon(jw, &k, label, e) {
            act(save, store, pick);
        }
    }
    let pantry = k.p(330.0, 762.0);
    if e > 1.1 {
        let cols = gathered_colours(picking.map(|m| m.2));
        let (landings, flying) = picking.map_or((vec![], 0), |m| landings(m.0, cols.len()));
        // a sweep's pieces are in the pantry's count already but not yet landed
        let pending = if picking.is_some() { flying } else if sweeping { GATHER.with_borrow(Vec::len) as u32 } else { 0 };
        let food = (save.garden.food.len() as u32).saturating_sub(pending);
        let col = cols.first().copied().unwrap_or(GEMS[1]);
        if place::pantry_locket(jw, pantry, food, &landings, m, now, &|c, w| produce(c, w * 1.1, 1.0, 0.0, col)) {
            ev = Some(Event::OpenFeed);
        }
    }
    if let Some((t, ..)) = picking {
        let cols_now = gathered_colours(picking.map(|m| m.2));
        harvest_moment(jw, &k, big, pantry, t, &cols_now, now);
    }
    if let Some((t, i, Bud::Crystal(c), made)) = magic {
        if let Some(chose) = magic_moment(jw, &k, big, save, c, made, t, now) {
            if chose == BENCH && MENU.get().is_some() {
                if let Some(k) = save.caves.bench(i, &mut save.satchel) {
                    store.write(save);
                    MENU.set(None);
                    MOMENT.set(Some((get_time(), i, Bud::Crystal(c), Some(k))));
                }
            }
        }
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
        Some(Bud::Crystal(k)) => caves::charm_for(k, &save.satchel.unlocked).is_some(),
        None => false,
    }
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

/// The sweep reaches nook `i`: picks the mushroom, sets the crystal into the bench, or helps a growing nook along.
fn sweep_one(save: &mut Save, i: usize) -> Option<Hit> {
    match save.caves.nooks[i].bud {
        Some(Bud::Crystal(c)) => save.caves.bench(i, &mut save.satchel).map(|k| Hit::Set(c, k)),
        Some(Bud::Plant(_)) => save.caves.pick(i, &mut save.garden).map(Hit::Picked),
        None => None,
    }
    .or_else(|| save.caves.help(i, &mut save.garden).then_some(Hit::Helped))
}

/// A press on a grown mushroom or crystal, dragged along the picker row, picks every grown mushroom (#615), sets
/// every grown crystal into the bench (#691) and helps every growing nook along with violet (#688) the finger
/// crosses, each with a float on its locket; a swipe that starts elsewhere (a growing nook too) still turns the page.
/// One moment runs once the finger lifts: the harvest, else the first crystal's bench.
fn sweep_nooks(save: &mut Save, store: &Store, shelf: &parts::Shelf, idle: bool) {
    let mut sweep = SWEEP.take();
    let starting = sweep.is_none();
    let counts: Vec<bool> = (0..NOOKS).map(|i| if starting { starts_sweep(save, i) } else { sweeps(save, i) }).collect();
    let over = |p: Vec2| shelf.index_at(p).filter(|&i| counts.get(i) == Some(&true));
    let f = sweep::drive(&mut sweep, idle && crate::pressed(), pointer(), sweep::finger_down(), shelf.pitch(), over, |i| {
        if let Some(hit) = sweep_one(save, i) {
            crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
            // shortcut: only pop-1 (A) and pop-2 (B) are in key; swap in a rising E F# A B E' set once the sound agent makes it
            sfx::play(["pop-1", "pop-2"][(GATHER.with_borrow(Vec::len) + POPS.with_borrow(Vec::len)).min(1)]);
            POPS.with_borrow_mut(|p| p.push((get_time(), i)));
            if let Hit::Picked(s) = hit {
                GATHER.with_borrow_mut(|g| g.push(Bud::Plant(s)));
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
        GATHER.with_borrow_mut(Vec::clear);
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
    if let (Some(true), Some(bud)) = (f.lifted, GATHER.with_borrow(|g| g.first().copied())) {
        MOMENT.set(Some((get_time(), POPS.with_borrow(|p| p.first().map_or(0, |q| q.1)), bud, None)));
    } else if let (Some(true), Some((i, c, k))) = (f.lifted, SET.get()) {
        MOMENT.set(Some((get_time(), i, Bud::Crystal(c), Some(k))));
    }
    SWEEPING.set(f.active);
    SWEEP.set(sweep);
}

/// The ribbon (or a tap on the hero) on nook `i`: grow or plant it, set its magic into the bench, or pick it.
fn act(save: &mut Save, store: &Store, i: usize) {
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
                crate::log::log("ribbon_refused", "reason=no_seed");
                why_not("win a level for a chance at a mushroom seed \u{2728}");
            } else {
                crate::log::log("ribbon_refused", "reason=short_on_pour");
                why_not(&format!("this nook needs {POUR} {} {MANA} and we have {}! {} gems show up on some levels now \u{2728}", colour_name(PURPLE), save.garden.mana[VIOLET], colour_name(PURPLE)));
            }
        }
        // #691: the bench is the only use that works, so the ribbon goes straight to its moment (no menu to dismiss)
        (Some(Bud::Crystal(c)), true) => match save.caves.bench(i, &mut save.satchel) {
            Some(k) => {
                store.write(save);
                MOMENT.set(Some((get_time(), i, Bud::Crystal(c), Some(k))));
            }
            None => {
                crate::log::log("ribbon_refused", "reason=no_charm");
                why_not(&format!("the charm bench is napping till map level {} \u{2728}", caves::charms_wake()));
            }
        },
        (Some(b), true) if save.caves.pick(i, &mut save.garden).is_some() => {
            GATHER.set(vec![b]);
            store.write(save);
            MOMENT.set(Some((get_time(), i, b, None)));
        }
        _ => {} // growing: nothing to do (the sweep helps it along)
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
/// `picked` the mushroom's harvest moment.
#[allow(clippy::too_many_arguments)]
fn cave(jw: &Jewels, k: &Mock, r: Rect, art: [&Plants; 3], bud: Option<Bud>, stage: Stage, magic: Option<f32>, picked: Option<f32>, e: f32, now: f32) {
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
    // up its magic, then settles back as a baby; a picked mushroom tucks down and grows again
    let su = ((get_time() - SWITCHED.get()) / 0.32).clamp(0.0, 1.0) as f32;
    let arrive = pop(e, 0.45, 0.45).min(pop(su, 0.0, 1.0));
    let (lift, give) = magic.map_or((0.0, 0.0), |t| (ease((t - 1.7) / 0.4) * (1.0 - ease((t - 2.8) / 0.3)) * 26.0, ((t - 1.9) / 0.9).clamp(0.0, 1.0)));
    let settle = |t: f32, at: f32| if t < at { 1.0 } else if t < at + 0.1 { 1.0 - (t - at) / 0.1 } else { pop(t, at + 0.1, 0.35) };
    let regrow = magic.map_or(1.0, |t| settle(t, 3.0)) * picked.map_or(1.0, |t| settle(t, 2.8));
    let hop = picked.map_or(0.0, |t| (((t - 0.75) / 0.45).clamp(0.0, 1.0) * std::f32::consts::PI).sin() * 12.0);
    // a tap on the hero presses it down (0.96 for 80 ms, #701); with nothing to do it also wiggles
    let (tap, nothing) = HERO.get();
    let (press, wiggle) = place::press(tap, nothing);
    let seat = ledge + vec2(wiggle * m, -(2.0 + lift + hop) * m);
    jw.glow(heart - vec2(0.0, lift * m), 110.0 * m * pulse, fade(tint, if bud.is_some() { 0.45 } else { 0.2 }));
    if give > 0.0 && give < 1.0 {
        jw.glow(heart - vec2(0.0, lift * m), 60.0 * m, fade(WHITE, 0.6 * (give * std::f32::consts::PI).sin()));
    }
    let h = 160.0 * m * (1.0 + (now * 1.4).sin() * 0.008) * arrive * regrow * press;
    match bud {
        Some(b) if h > 1.0 => grown(art, b, stage, seat, super::pot_sheet::bloom_h_fit(art, b, h, 220.0 * m)),
        Some(_) => {}
        None => jewel::sparkle(heart, 16.0 * m * (0.7 + 0.3 * (now * 2.0).sin()) * arrive, now * 20.0, fade(WHITE, 0.85)),
    }
    for (u, dy) in [(su, -80.0), (magic.map_or(1.0, |t| ((t - 3.05) / 0.6).clamp(0.0, 1.0)), -40.0), (picked.map_or(1.0, |t| ((t - 2.85) / 0.6).clamp(0.0, 1.0)), -40.0)] {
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

/// One of a crystal's three uses drawn in its locket: her hand mirror (an outfit), the moon forge (a crucible under a
/// crescent) or, for the bench, the very charm it will make.
fn use_icon(jw: &Jewels, which: usize, charm: usize, c: Vec2, r: f32, m: f32, now: f32) {
    match which {
        0 => {
            draw_ellipse(c.x, c.y - r * 0.12, r * 0.36, r * 0.44, 0.0, OUTLINE);
            draw_ellipse(c.x, c.y - r * 0.12, r * 0.3, r * 0.38, 0.0, CAP_PALE);
            draw_ellipse(c.x - r * 0.08, c.y - r * 0.22, r * 0.1, r * 0.18, -20.0, fade(WHITE, 0.9));
            draw_line(c.x, c.y + r * 0.3, c.x, c.y + r * 0.62, 3.0 * m, SILVER_PALE);
        }
        1 => {
            draw_circle(c.x + r * 0.05, c.y - r * 0.3, r * 0.26, MOON_FACE);
            draw_circle(c.x + r * 0.17, c.y - r * 0.38, r * 0.23, mix(NIGHT_FACE, GEMS[VIOLET], 0.28));
            let b = Rect::new(c.x - r * 0.38, c.y - r * 0.02, r * 0.76, r * 0.5);
            draw_ellipse(b.center().x, b.y + b.h * 0.6, r * 0.4, r * 0.32, 0.0, OUTLINE);
            draw_ellipse(b.center().x, b.y + b.h * 0.6, r * 0.36, r * 0.28, 0.0, CAP_SHADOW);
            draw_ellipse(b.center().x, b.y + b.h * 0.25, r * 0.34, r * 0.09, 0.0, STARSHINE);
        }
        _ => jw.item(charm, c, r * 0.72, now),
    }
}

/// "Use its magic" over the hero `r`. The crystal hums and its three uses bloom out of it onto an arc, each labelled;
/// the outfit and the moon forge sleep ("soon"), and the bench is locked until `c`'s charm wakes. Until `CHOOSE` the
/// player picks one (returned), or taps away to fold them back. Once the bench is chosen (`made` is its charm) the
/// others fold back into the crystal, it lifts and pours a stream of liquid starlight into the bench, which fills and
/// bursts out its "+1" charm, and the crystal settles back as a baby.
#[allow(clippy::too_many_arguments)]
fn magic_moment(jw: &Jewels, k: &Mock, r: Rect, save: &Save, c: Crystal, made: Option<usize>, t: f32, now: f32) -> Option<usize> {
    let m = k.m;
    let heart = vec2(r.center().x, r.bottom() - 166.0 * m);
    let charm = made.unwrap_or_else(|| caves::charm_of(c));
    let awake = save.satchel.unlocked[charm];
    let choosing = made.is_none() && PINNED.get().is_none();
    if t < 1.2 {
        for j in 0..3 {
            let u = ((t - 0.15 * j as f32) / 0.8).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                draw_circle_lines(heart.x, heart.y, 30.0 * m + 90.0 * m * ease(u), 2.0 * m * (1.0 - u), fade(GEMS[VIOLET], 0.8 * (1.0 - u)));
            }
        }
    }
    let after = t > CHOOSE || made.is_some();
    let bench = k.p(USE_AT[BENCH].0, USE_AT[BENCH].1);
    let mut chose = None;
    let mut hit_any = false;
    for (i, &(x, y)) in USE_AT.iter().enumerate() {
        let t0 = 0.35 + 0.12 * i as f32;
        let s = pop(t, t0, 0.4);
        let fold = if i == BENCH || !after { 0.0 } else { ease((t - 1.5) / 0.3) };
        if s <= 0.0 || fold >= 1.0 || (i != BENCH && made.is_some()) {
            continue;
        }
        let p = heart.lerp(k.p(x, y), ease((t - t0) / 0.4) * (1.0 - fold));
        let on = i == BENCH && after;
        let brim = if on { ease((t - 2.0) / 0.8) } else { 0.0 };
        let burst = if on { pop(t, 2.85, 0.25) - ease((t - 3.1) / 0.3) } else { 0.0 };
        let gone = if on { ease((t - 3.4) / 0.3) } else { 0.0 };
        let rr = 24.0 * m * s * (1.0 - fold) * (1.0 + 0.2 * burst) * (1.0 - gone);
        if rr <= 0.5 {
            continue;
        }
        let asleep = i != BENCH || !awake;
        Locket::new(p, rr, if on { 2 } else { VIOLET }).ring(on && t > 1.4).draw(jw, &|q| {
            use_icon(jw, i, charm, q, rr, m, now);
            if asleep {
                draw_circle(q.x, q.y, rr - 1.0 * m, SHADOW.with_alpha(0.6));
            }
            if i == BENCH && !awake {
                icon::draw(Icon::Locked, q, rr * 1.1, WHITE);
            }
        });
        if i != BENCH {
            // the house's "soon": a sleeping crescent on the locket's shoulder
            let mc = p + vec2(rr * 0.62, -rr * 0.62);
            icon::draw(Icon::Moon(icon::Phase::CRESCENT), mc, rr * 0.6, BLANK);
        }
        if brim > 0.0 {
            jw.glow(p, rr * 2.2, fade(STARSHINE, 0.5 * brim));
            draw_arc(p.x, p.y, 40, rr + 5.0 * m, -90.0, 2.6 * m, 360.0 * brim, STARSHINE);
        }
        let label = match (i, asleep) {
            (BENCH, false) => USES[i].to_string(),
            (BENCH, true) => format!("{} \u{b7} map lv {}", USES[i], UNLOCK_AT[charm]),
            _ => format!("{} \u{b7} soon", USES[i]),
        };
        // the bench's label steps aside for its "+1" as it bursts
        let la = (1.0 - fold) * ease((t - t0 - 0.2) / 0.3) * (1.0 - if on { ease((t - 2.7) / 0.2) } else { 0.0 });
        text(Style::Caption.px(12.0 * m).tint(fade(if asleep { LABEL } else { SILVER }, la)), &label, vec2(p.x, p.y + rr + 18.0 * m), 0.5);
        if on && (1.3..1.7).contains(&t) {
            let u = (t - 1.3) / 0.4;
            draw_circle_lines(p.x, p.y, rr + 4.0 * m + 18.0 * m * u, 2.4 * m * (1.0 - u), fade(WHITE, 1.0 - u));
        }
        if choosing && t >= 0.9 {
            let hit = round_hit(p, rr + 10.0 * m);
            hit_any |= pressed() && hit.contains(pointer());
            let why = match i {
                0 => "I'm still dreaming up outfit magic! soon \u{2728}".to_string(),
                1 => "I'm still building the moon forge! soon \u{2728}".to_string(),
                _ => format!("the {} is napping till map level {} \u{2728}", NAMES[charm], UNLOCK_AT[charm]),
            };
            if asleep {
                blocked(hit, &why);
            } else if tapped(hit) {
                chose = Some(i);
            }
        }
    }
    // a tap anywhere else folds the uses back into the crystal
    if choosing && t >= 0.9 && pressed() && !hit_any {
        MENU.set(None);
    }
    if !after {
        return chose;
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
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::caves::Nook;
    use coven_meta::garden::Species;

    #[test]
    fn the_plaque_and_ribbon_say_what_each_nook_is_doing() {
        let mut s = Save::new();
        assert_eq!((todo(&s, 0), todo(&s, 3)), (None, None), "no charm and no mushroom seeds yet: both nooks nap");
        assert_eq!(plaque_text(&s, 3).1, format!("napping till level {} \u{2728}", caves::mushrooms_wake()));
        s.satchel.unlock(u32::MAX);
        s.progress.xp = coven_meta::xp::xp_for(caves::mushrooms_wake());
        assert_eq!(plaque_text(&s, 3).1, "win a level for a chance at a mushroom seed \u{2728}");
        assert_eq!(plaque_text(&s, 0).0, "Crystal Nook");
        assert_eq!((todo(&s, 0), todo(&s, 3)), (Some("grow a crystal"), Some("plant a mushroom")));
        s.caves.nooks[0] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[3] = Nook { bud: Some(Bud::Plant(Species::Enoki)), grown: 5, regrowing: true, ..Default::default() };
        assert_eq!(plaque_text(&s, 0), ("Ruby".into(), "grown \u{b7} full of magic".into()));
        assert_eq!(todo(&s, 0), Some("use its magic"));
        assert_eq!(plaque_text(&s, 3).1, format!("{} focused min to grow again", caves::MUSHROOM_MIN - 5));
        assert_eq!(todo(&s, 3), None, "no violet to help");
        s.garden.mana[VIOLET] = 1;
        assert_eq!(todo(&s, 3), None, "a growing nook has no ribbon, the sweep helps it (#688)");
        assert!(sweeps(&s, 3));
        assert!(matches!(stage(&s.caves, 0), Stage::Bloom) && matches!(stage(&s.caves, 3), Stage::Sprout));
    }

    fn grown_save() -> Save {
        let mut s = Save::new();
        s.satchel.unlock(u32::MAX);
        s.caves.nooks[1] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[2] = Nook { bud: Some(Bud::Crystal(Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.caves.nooks[3] = Nook { bud: Some(Bud::Plant(coven_meta::garden::Species::Enoki)), grown: 5, ..Default::default() };
        s.caves.nooks[4] = Nook { bud: Some(Bud::Plant(coven_meta::garden::Species::Enoki)), grown: caves::MUSHROOM_MIN, ..Default::default() };
        s
    }

    #[test]
    fn it_opens_on_the_first_nook_with_something_ready() {
        let s = grown_save();
        assert_eq!(first_ready(&s.caves, 3), 1);
        assert_eq!(first_ready(&Save::new().caves, 3), 3, "nothing ready keeps the last pick");
    }

    #[test]
    fn a_hero_tap_has_the_ribbons_job_on_a_grown_crystal_or_mushroom_and_none_while_growing() {
        let s = grown_save();
        assert_eq!((todo(&s, 1), todo(&s, 4), todo(&s, 3)), (Some("use its magic"), Some("pick it"), None));
    }

    #[test]
    fn a_sweep_sets_every_crystal_picks_mushrooms_and_helps_growing_nooks() {
        let mut s = grown_save();
        s.garden.mana[VIOLET] = 1;
        let before: u32 = s.satchel.uses.iter().sum();
        assert!((1..=4).all(|i| sweeps(&s, i)) && !sweeps(&s, 0));
        assert!(matches!(sweep_one(&mut s, 1), Some(Hit::Set(..))) && matches!(sweep_one(&mut s, 2), Some(Hit::Set(..))));
        assert!(matches!(sweep_one(&mut s, 4), Some(Hit::Picked(_))) && matches!(sweep_one(&mut s, 3), Some(Hit::Helped)));
        assert!(sweep_one(&mut s, 3).is_none(), "once a growth");
        assert_eq!(s.satchel.uses.iter().sum::<u32>() - before, 2, "two charms set");
    }

    #[test]
    fn a_crystal_only_sweep_floats_one_plus_one_per_crystal_sets_the_first_and_rushes_nothing() {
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
        let mut s = grown_save();
        s.garden.mana[VIOLET] = 1;
        assert!(!starts_sweep(&s, 3) && sweeps(&s, 3), "growing: no sweep starts there, but one crossing it helps");
        assert!(starts_sweep(&s, 1) && starts_sweep(&s, 4));
    }
}
