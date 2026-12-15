//! "Garden" (#408): every garden activity in one place, on the shape the places share (`place`). The picked plot is a
//! cloud isle in a night garden; the picker row holds one gem locket per plot and a sleeping plot; the plate sends a
//! growing plot to focus, and an empty one shows the seed tray instead (#656); the herbarium and the pantry sit bottom
//! right. Harvesting plays a moment.
use crate::dev::dev;
use crate::ui::motion;
use super::place::{self, ease, pop, PlaceClock};
use crate::ui::local::Local;
use crate::ui::state::NEVER;
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use crate::ui::plant_fx::{watering_drop, IMPACT, WATER_END};
use coven_meta::garden::{Bud, Category, Garden, Species, BLOOM_MIN, GREEN};
use coven_meta::Save;
use super::sweep::{self, Sweep};

/// Seconds the harvest moment runs.
const MOMENT_LEN: f32 = 3.6;

static PICK: Local<usize> = Local::new(0);
static CLOCK: Local<PlaceClock> = Local::new(PlaceClock::new());
/// When the pick last changed, for the plant popping in with a puff.
static SWITCHED: Local<f64> = Local::new(NEVER);
/// The harvest moment running: (when it began, its plot, what it held).
static MOMENT: Local<Option<(f64, usize, Bud)>> = Local::new(None);
/// What the sweep or harvest running has gathered, in order: one piece each flies to the pantry.
pub(super) static GATHER: Local<Vec<Bud>> = Local::new(Vec::new());
/// The finger's sweep along the picker row, from its press to its release.
static SWEEP: Local<Option<Sweep>> = Local::new(None);
/// What the picker sweep running does, fixed by the locket it started on (#719).
static PICKS: Local<Picks> = Local::new(Picks::Harvest);
/// Plots just picked by a sweep, for their little pop: (when, plot).
static POPS: Local<Vec<(f64, usize)>> = Local::new(Vec::new());
/// Plots just watered by a sweep, for their "+5 min": (when, plot).
static WATERED: Local<Vec<(f64, usize)>> = Local::new(Vec::new());
/// When the hero was last tapped (it presses down for 80 ms) and when it last had nothing to do (it wiggles).
static PRESSED: Local<f64> = Local::new(NEVER);
static WIGGLED: Local<f64> = Local::new(NEVER);
/// Seeds just planted, flying into the soil and then puffing.
static PLANTED: Local<Vec<Planted>> = Local::new(Vec::new());
/// The seed another screen asked to plant, first in the tray until one is planted.
static LEAD: Local<Option<Species>> = Local::new(None);

/// Planting asked for from another screen (Win's "plant <crop>", the wish card, an empty plot): the Garden opens on
/// an empty plot, so the tray shows, with `seed` first in it.
pub fn plant_next(g: &Garden, seed: Option<Species>) {
    if g.pots.get(PICK.get()).is_none_or(Option::is_some) {
        PICK.set(g.free_pot().unwrap_or(PICK.get()));
    }
    LEAD.set(seed);
}

/// "Come and see": the Garden opens on plot `pot`, or on the first bloom when none is asked for.
pub fn show(g: &Garden, pot: Option<usize>) {
    if let Some(i) = pot.or_else(|| g.blooms.first().map(|b| b.pot)) {
        PICK.set(i);
    }
}

/// The Garden is opening: its lockets bloom in and its plant pops in from now.
pub fn open() {
    CLOCK.with_borrow_mut(|c| c.open(None));
}

/// Desktop testing: holds the harvest moment `t` seconds in, to shoot it.
pub fn pin_moment(t: f32) {
    CLOCK.with_borrow_mut(|c| c.pin(t));
}

/// Closing a sheet returns to the screen that opened it (`from.last()`); the Garden's own back returns to the Pause, BankEmpty or Feed that opened it, the Kitchen's to the Barn.
pub fn back_to(from: &[Screen], mode: Screen, to: Screen) -> Screen {
    use Screen::*;
    match (mode, to, from.last().copied()) {
        (Herbarium | Feed | FocusSetup, Main, Some(p)) => p,
        (GardenPlace, Map, Some(p @ (Pause | BankEmpty | Feed))) => p,
        (KitchenPlace, House, Some(BarnPlace)) => BarnPlace,
        (BarnPlace, Map, Some(Research)) => Research, // a home opened from a finished blueprint
        (BodyCharms, Settings, Some(FocusSetup)) => FocusSetup, // the break list's "new" (#1097)
        _ => to,
    }
}

/// The chain of screens that opened the one now showing, nearest last: a place (or Pause, BankEmpty, Feed for the Garden) pushes itself when it opens one, a back onto the opener pops it, and any other route clears it.
pub fn opened_from(from: &[Screen], mode: Screen, to: Screen) -> Vec<Screen> {
    use Screen::*;
    let mut s = from.to_vec();
    let place = matches!(mode, GardenPlace | KitchenPlace | CavesPlace | BarnPlace);
    let keep = to == mode || matches!((mode, to), (FocusSetup, Apps { .. }) | (Apps { .. }, FocusSetup));
    let push = match (mode, to) {
        (_, Herbarium | Feed) => place,
        (GardenPlace | BankEmpty, FocusSetup) | (Pause | BankEmpty, GardenPlace) | (BarnPlace, KitchenPlace) | (Research, BarnPlace) | (FocusSetup, BodyCharms) => true,
        (Feed, GardenPlace) => !s.contains(&Feed), // Garden opened from Feed backs to it, but never loops
        _ => false,
    };
    if keep {
    } else if s.last() == Some(&to) {
        s.pop();
    } else if push {
        s.push(mode);
    } else {
        s.clear();
    }
    s
}

/// Where each art's own ground begins, as a fraction of its height by stage (measured from the PNGs; measure again if
/// the art changes), so it is trimmed off and only the plant hops while the coded soil stays put.
const PLANT_GROUND: [[f32; 3]; 12] = [[0.776, 0.820, 0.839], [0.713, 0.792, 0.814], [0.798, 0.833, 0.837], [0.745, 0.815, 0.845], [0.798, 0.844, 0.854], [0.771, 0.839, 0.861], [0.771, 0.819, 0.845], [0.783, 0.832, 0.849], [0.822, 0.836, 0.846], [0.825, 0.834, 0.848], [0.745, 0.819, 0.855], [0.777, 0.833, 0.843]];
const MUSH_GROUND: [[f32; 3]; 6] = [[0.812, 0.844, 0.842], [0.740, 0.828, 0.833], [0.781, 0.842, 0.842], [0.802, 0.833, 0.847], [0.814, 0.814, 0.793], [0.763, 0.825, 0.857]];
const CRYSTAL_GROUND: [[f32; 3]; 6] = [[0.771, 0.827, 0.848], [0.783, 0.842, 0.846], [0.804, 0.829, 0.844], [0.796, 0.837, 0.848], [0.794, 0.833, 0.846], [0.804, 0.838, 0.845]];

/// A bud with its own ground cut off, the cut line sitting on `seat`; `h` is how tall its bloom would be.
pub(super) fn grown(art: [&Plants; 3], bud: Bud, stage: Stage, seat: Vec2, h: f32) {
    let Some((set, i)) = super::cup::art_of(art, bud) else { return };
    let frac = match bud {
        Bud::Crystal(_) => CRYSTAL_GROUND[i],
        Bud::Plant(s) if matches!(s.info().1, Category::Mushrooms) => MUSH_GROUND[i],
        _ => PLANT_GROUND[i],
    }[stage as usize];
    let size = set.size_of(i, stage, h);
    let keep = Rect::new(-1e6, -1e6, 2e6, seat.y + 1e6);
    set.draw_in(i, stage, seat + vec2(0.0, size.y * (1.0 - frac)), h, 0.0, keep);
}

/// A little ground for a locket's picture to stand on: soil, or rock for a crystal.
pub(super) fn locket_ground(c: Vec2, r: f32, rock: bool) {
    let g = c + vec2(0.0, r * 0.45);
    draw_ellipse(g.x, g.y, r * 0.66, r * 0.17, 0.0, if rock { ROCK } else { SOIL });
    draw_ellipse(g.x - r * 0.1, g.y - r * 0.03, r * 0.4, r * 0.08, 0.0, if rock { ROCK_HI } else { SOIL_HI });
}

/// When the moment's first harvest lands in the pantry; each next one lands `GAP` later.
pub(super) const LAND: f32 = 2.25;
pub(super) const GAP: f32 = 0.12;

/// The pantry's side of a harvest moment `t` seconds in with `n` pieces flying: each landing (seconds since it landed,
/// whether it counts) and how many are still in the air.
pub(super) fn landings(t: f32, n: usize) -> (Vec<(f32, bool)>, u32) {
    let land = |j: usize| LAND + j as f32 * GAP;
    ((0..n).map(|j| (t - land(j), true)).filter(|&(a, _)| a > -0.18).collect(), (0..n).filter(|&j| t < land(j)).count() as u32)
}

/// What one plot is doing: its bud, whether it has bloomed, and how far it has grown (0..1).
struct Plot {
    bud: Option<Bud>,
    bloomed: bool,
    frac: f32,
}

/// Whether a bloom needs a choice before it is eaten: a shimmer, kept on the shelf or sent to the pantry (the keep tray).
fn needs_look(g: &Garden, i: usize) -> bool {
    g.bloom_in(i).is_some_and(|b| b.shimmer)
}

/// Whether a bud is dewy or rarer: its locket glows and its harvest plays the reveal (#1090).
fn rare(b: Bud) -> bool {
    matches!(b, Bud::Plant(s) if s.rarity() != coven_meta::garden::Rarity::Common)
}

/// The first harvest (or Caves pick) of a crop teaches a recipe (#866): its reveal waits for the moment to end.
pub(super) fn teach(save: &mut Save, bud: Bud) {
    if let Bud::Plant(s) = bud {
        if let Some(d) = save.reveal_harvest(s) {
            super::recipe_reveal::push(s, d);
        }
    }
}

/// Starts the harvest moment; a rare bud's plays its reveal sound.
fn begin(pot: usize, bud: Bud) {
    if rare(bud) {
        sfx::play("bloom-reveal");
    }
    MOMENT.set(Some((get_time(), pot, bud)));
}

/// Marks plot `i`'s bloom seen, once the Garden shows it; true when that changed the save.
fn see(g: &mut Garden, i: usize) -> bool {
    g.blooms.iter_mut().find(|b| b.pot == i).is_some_and(|b| !std::mem::replace(&mut b.seen, true))
}

/// The rare reveal over the hero `r` at `t` seconds into the moment: the shimmer swells where the piece pops out. Reduced
/// motion keeps it still (no circling sparkles).
fn reveal(jw: &Jewels, r: Rect, m: f32, t: f32, now: f32) {
    let u = (t - 0.7) / 1.5;
    if (0.0..1.0).contains(&u) {
        let c = vec2(r.center().x - 78.0 * m, r.bottom() - 210.0 * m);
        shimmer(jw, c, 40.0 * m * (u * std::f32::consts::PI).sin().max(0.1), if motion::reduced() { 0.0 } else { now });
    }
}

/// Whether a sweep gathers plot `i`: a bloom that needs no look first (a shimmer waits for its keep tray, #693;
/// a sweep that starts on one picks that plot, `Picks::Look`, #768).
fn sweepable(g: &Garden, i: usize) -> bool {
    plot(g, i).bloomed && !needs_look(g, i)
}

/// What a picker sweep does: one that starts on a thirsty plant only waters, one on a bloom only harvests (#719), and
/// one on a bloom that needs a look picks that plot, to show its keep tray (#768).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Picks {
    Water,
    Harvest,
    Look,
}

/// The kind of sweep a press on locket `i` starts, if any (a growing plant without the green mana only selects).
fn picks(g: &Garden, i: usize) -> Option<Picks> {
    if sweepable(g, i) {
        Some(Picks::Harvest)
    } else if needs_look(g, i) {
        Some(Picks::Look)
    } else {
        g.can_water(i).then_some(Picks::Water)
    }
}

/// Whether a `k` sweep counts plot `i`.
fn sweep_counts(g: &Garden, i: usize, k: Picks) -> bool {
    match k {
        Picks::Water => g.can_water(i),
        Picks::Harvest => sweepable(g, i),
        Picks::Look => needs_look(g, i),
    }
}

/// What a `k` sweep crossing plot `i` did: Some(None) watered it, Some(Some(bud)) harvested it.
fn sweep_pick(g: &mut Garden, i: usize, k: Picks) -> Option<Option<Bud>> {
    match k {
        Picks::Water => g.water(i).then_some(None),
        Picks::Harvest => g.harvest(i).map(Some),
        Picks::Look => None, // the sweep's callback picks the plot instead
    }
}

/// Whether the Garden is mid harvest moment or sweep, so a due card waits for it (#719).
pub fn busy() -> bool {
    MOMENT.get().is_some() || SWEEP.with_borrow(Option::is_some)
}

/// What the picked plot's main action is: the hero tap or the sweep does it, the plate only for a plant or a focus (#701, #768).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Plant,
    Look,
    Harvest,
    /// A growing plot: only focus grows it (watering is the sweep, #688).
    Focus,
}

fn act(g: &Garden, i: usize) -> Act {
    match (plot(g, i), needs_look(g, i)) {
        (Plot { bud: None, .. }, _) => Act::Plant,
        (Plot { bloomed: true, .. }, true) => Act::Look,
        (Plot { bloomed: true, .. }, false) => Act::Harvest,
        _ => Act::Focus,
    }
}

impl Act {
    /// The plate's words; none for a harvest or a look, which are a sweep or a tap on the plant (#768).
    fn label(self) -> Option<&'static str> {
        match self {
            Act::Plant | Act::Look | Act::Harvest => None, // an empty plot's choices are the seed tray (#656)
            Act::Focus => Some("grow it with a focus"), // a growing plot needs focused minutes (#692)
        }
    }
}

/// Does `a` to plot `pick`: the event it opens, or a harvest moment (the caller writes the save after a harvest).
fn perform(save: &mut Save, pick: usize, a: Act, now: f64) -> Option<Event> {
    match a {
        Act::Plant => None, // the tray under the plot is already the answer (#656)
        Act::Look => None, // the keep tray under the plot is already the answer
        Act::Focus => Some(Event::OpenFocus),
        Act::Harvest => {
            let bud = save.garden.harvest(pick)?;
            teach(save, bud);
            crate::log::log("harvest", "shimmer=0 kept=0 revealed=0");
            GATHER.set(vec![bud]);
            MOMENT.set(Some((now, pick, bud)));
            None
        }
    }
}

fn plot(g: &Garden, i: usize) -> Plot {
    let bud = g.pots.get(i).copied().flatten();
    let bloomed = bud.is_some() && g.bloom_in(i).is_some();
    let frac = match (bud, bloomed) {
        (None, _) => 0.0,
        (_, true) => 1.0,
        _ => g.grown.get(i).copied().unwrap_or(0) as f32 / BLOOM_MIN as f32,
    };
    Plot { bud, bloomed, frac }
}

impl Plot {
    fn stage(&self) -> Stage {
        match (self.bloomed, self.frac < 0.34) {
            (true, _) => Stage::Bloom,
            (_, true) => Stage::Sprout,
            _ => Stage::Bud,
        }
    }
}

/// A bud's name, lowercase like every UI word (#598).
pub(super) fn bud_name(bud: Bud) -> String {
    match bud {
        Bud::Plant(s) => s.name(),
        Bud::Crystal(c) => crate::plants::CRYSTALS[c as usize],
    }
    .to_lowercase()
}

/// The plaque's line under a plot's name.
fn line(g: &Garden, i: usize, p: &Plot) -> String {
    match (p.bud, g.minutes_left(i)) {
        (None, _) => "plant here".into(),
        (Some(_), Some(left)) => format!("{left} focused min to bloom"),
        (Some(_), None) => "ready to harvest".into(),
    }
}

/// The colour of a bud's harvest, for the stand-in piece until the faceless harvest art lands (circle-assets item 8).
pub(super) fn harvest_colour(bud: Bud) -> Color {
    match bud {
        Bud::Plant(s) => match s.info().1 {
            Category::Fruits => TAG_FRUIT,
            Category::Mushrooms => TAG_MUSHROOM,
            _ if s == coven_meta::garden::Species::Pumpkin => GEMS[1],
            _ => TAG_VEG,
        },
        Bud::Crystal(_) => TAG_CRYSTAL,
    }
}

/// One colour per piece the running harvest gathered; `bud` (the first) stands in when nothing was recorded.
pub(super) fn gathered_colours(bud: Option<Bud>) -> Vec<Color> {
    let g: Vec<Color> = GATHER.with_borrow(|g| g.iter().map(|&b| harvest_colour(b)).collect());
    if g.is_empty() { bud.map(harvest_colour).into_iter().collect() } else { g }
}

/// The harvest moment running, as (seconds in, its plot, what it held). A real one began at a tap; the pinned one is a shot.
fn moment(g: &Garden) -> Option<(f32, usize, Bud)> {
    if let Some(t) = CLOCK.with_borrow(|c| c.pinned) {
        return Some((t, 0, g.pots.first().copied().flatten()?));
    }
    let (start, pot, bud) = MOMENT.get()?;
    let t = (get_time() - start) as f32;
    if t >= MOMENT_LEN {
        MOMENT.set(None);
        return None;
    }
    Some((t, pot, bud))
}

pub fn draw(save: &mut Save, store: &Store, jw: &Jewels, bee: crate::chibi::Art, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = CLOCK.with_borrow(PlaceClock::elapsed);
    let level = save.progress.level();
    let n = save.garden.pots.len();
    let moving = moment(&save.garden);
    // a reveal waits for the harvest moment and the sweep, then holds the screen till a tap
    let revealing = super::recipe_reveal::showing() && moving.is_none() && SWEEP.with_borrow(Option::is_none);
    let idle = moving.is_none() && !revealing;
    let pick = moving.map_or(PICK.get(), |(_, pot, _)| pot).min(n.saturating_sub(1));
    let mut ev = None;
    if see(&mut save.garden, pick) {
        store.write(save); // showing a plot's bloom is seeing it (#1124)
    }

    // parts (#357): the header, the hero, the picker row, the plate and the lockets under it
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let green = save.garden.mana[GREEN as usize];
    if header(jw, &k, "the garden", true, Some((GREEN, green))) {
        ev = Some(Event::Back);
    }

    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stage::part(1, k.r(40.0, 92.0, 310.0, 520.0));
    // a seed still flying in leaves its plot looking empty: the sprout waits for the dive
    let flying = in_flight(save.sounds[2]);
    let plot_now = |g: &Garden, i: usize| if flying.contains(&i) { Plot { bud: None, bloomed: false, frac: 0.0 } } else { plot(g, i) };
    let shown = plot_now(&save.garden, pick);
    let held = moving.map(|(t, _, bud)| (t, bud));
    let stage_now = if held.is_some_and(|(t, _)| t < 2.9) { Stage::Bloom } else { shown.stage() };
    let bud_now = shown.bud.or(held.filter(|&(t, _)| t < 3.0).map(|(_, b)| b)); // the pot is already empty: the plant tucks away, the mound stays
    let planting = PLANTED.with_borrow(|v| v.iter().find(|p| p.pot == pick).map(|p| age(p.t) as f32));
    let watered = WATERED.with_borrow(|v| v.iter().rev().find(|(_, i)| *i == pick).map(|(at, _)| (get_time() - at) as f32));
    hero(jw, &k, big, bee, art, planting, watered, bud_now, shown.bloomed || held.is_some(), stage_now, held.map(|(t, _)| t), e, now);
    if idle {
        let name = shown.bud.map_or("empty plot".to_string(), bud_name);
        place::plaque(big, &name, &line(&save.garden, pick, &shown), m);
        // the hero does its own main action when tapped; a bloom is also the sweep's job, the plate only plants or focuses (#701, #768)
        let bed = vec2(big.center().x, big.bottom() - 110.0 * m);
        if tapped(Rect::new(bed.x - 80.0 * m, bed.y - 170.0 * m, 160.0 * m, 190.0 * m)) {
            PRESSED.set(get_time());
            match act(&save.garden, pick) {
                Act::Focus => {
                    WIGGLED.set(get_time()); // nothing to do but wait: show how long
                    why_not(&line(&save.garden, pick, &shown));
                }
                a => {
                    ev = perform(save, pick, a, get_time());
                    if a == Act::Harvest {
                        store.write(save);
                    }
                }
            }
        }
    }

    // the picker: one gem locket per plot, then the sleeping plot
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let sleeping = coven_meta::xp::next_pot_level(level);
    let (row, cell) = (k.r(8.0, 606.0, 374.0, 96.0), 74.0 * m);
    let at = |p: Vec2| {
        let i = ((p.x - k.p(9.0, 0.0).x) / cell).floor();
        (row.contains(p) && i >= 0.0).then_some(i as usize)
    };
    let mut sweep = SWEEP.take();
    let press = idle && crate::pressed();
    if sweep.is_none() && press {
        PICKS.set(at(pointer()).filter(|&i| i < n).and_then(|i| picks(&save.garden, i)).unwrap_or(Picks::Harvest));
    }
    let kind = PICKS.get();
    let counts: Vec<bool> = (0..n).map(|i| sweep_counts(&save.garden, i, kind)).collect();
    let over = |p: Vec2| at(p).filter(|&i| counts.get(i) == Some(&true));
    let f = {
        sweep::drive(&mut sweep, press, pointer(), sweep::finger_down(), cell, over, |i| {
            if kind == Picks::Look {
                PICK.set(i); // the sweep began on a bloom that needs a look: its keep tray shows
                if !save.swiped {
                    save.swiped = true; // no lift frame follows, so the ghost hint would replay
                    store.write(save);
                }
                return false;
            }
            match sweep_pick(&mut save.garden, i, kind) {
                Some(None) => {
                    crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
                    sfx::play("pour-mana");
                    WATERED.with_borrow_mut(|w| w.push((get_time(), i)));
                    store.write(save);
                }
                Some(Some(bud)) => {
                    crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
                    // shortcut: only pop-1 (A) and pop-2 (B) are in key; swap in a rising E F# A B E' set once the sound agent makes it
                    sfx::play(["pop-1", "pop-2"][GATHER.with_borrow(Vec::len).min(1)]);
                    POPS.with_borrow_mut(|p| p.push((get_time(), i)));
                    GATHER.with_borrow_mut(|g| g.push(bud));
                    teach(save, bud);
                    store.write(save);
                }
                None => {}
            }
            true
        })
    };
    if f.began {
        GATHER.with_borrow_mut(Vec::clear);
        POPS.with_borrow_mut(Vec::clear);
        WATERED.with_borrow_mut(Vec::clear);
    }
    if f.lifted == Some(true) {
        let n = WATERED.with_borrow(Vec::len);
        if n > 0 {
            crate::log::log("rush", &format!("n={n} via=sweep"));
        }
    }
    if let (Some(true), Some(bud)) = (f.lifted, GATHER.with_borrow(|g| g.first().copied())) {
        begin(POPS.with_borrow(|p| p.first().map_or(0, |q| q.1)), bud);
    }
    let sweeping = f.active;
    if f.lifted == Some(true) && !save.swiped {
        save.swiped = true;
        store.write(save); // the hint must not replay if she is killed before some later write
    }
    SWEEP.set(sweep);
    place::first_tap(CLOCK.with_borrow(|c| c.open), (0..n + sleeping.is_some() as usize).map(|i| (lockets(&k, i), if i == pick { 29.0 } else { 25.0 } * m)), m);
    for i in 0..n + sleeping.is_some() as usize {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = lockets(&k, i);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if i < n {
            let mut p = plot_now(&save.garden, i);
            if moving.is_some_and(|(t, pot, _)| pot == i && t < 2.9) {
                p = Plot { bud: p.bud.or(moving.map(|m| m.2)), bloomed: true, frac: 1.0 }; // the harvest is still in the plant
            }
            let card = format!("{}: {} \u{2728}", p.bud.map_or("empty plot".to_string(), bud_name), line(&save.garden, i, &p)); // a hold says what grows here (#619)
            let tap = Locket::new(c, r, GREEN as usize).ring(chosen).lit(p.bloomed).hold(&card).draw(jw, &|c| match p.bud {
                Some(b) => {
                    locket_ground(c, r, matches!(b, Bud::Crystal(_)));
                    grown(art, b, p.stage(), c + vec2(0.0, r * 0.42), r * match p.stage() { Stage::Bloom => 1.2, Stage::Bud => 1.6, Stage::Sprout => 2.6 })
                }
                None => soil_mound(c + vec2(0.0, r * 0.35), r * 0.9, m, now),
            }).tapped;
            place::progress_ring(c, r, GREEN as usize, p.frac, m);
            if p.bloomed {
                if let Some(b) = save.garden.bloom_in(i) {
                    if b.shimmer || p.bud.is_some_and(rare) {
                        shimmer(jw, c, r * 0.9, now);
                    }
                    if b.new || !b.seen {
                        // a little gold sticker top left, no word (#592)
                        let st = c + vec2(-r * 0.74, -r * 0.74);
                        jw.glow(st, 16.0 * m, fade(GLOW_GOLD, 0.6));
                        jewel::sparkle(st, 15.0 * m * (0.92 + 0.08 * (now * 2.4).sin()), 0.2, STAR_GOLD);
                    }
                }
            }
            place::caption(c, r, &p.bud.map_or("empty".to_string(), bud_name), chosen, 1.0, m);
            if tap && idle && i != pick {
                SWITCHED.set(get_time());
                PICK.set(i);
            }
        } else if let Some(lv) = sleeping {
            place::sleeping(jw, c, r, &format!("moon {lv}"), true, &format!("this plot is napping till moon {lv} \u{2728}"), m);
        }
    }

    if !save.swiped && idle && !f.active {
        let spots: Vec<Vec2> = (0..n).filter(|&i| sweepable(&save.garden, i) || needs_look(&save.garden, i)).map(|i| lockets(&k, i)).collect();
        place::ghost(jw, &spots, e, m, now); // teaches the sweep, the only way to harvest by finger (#768)
    }
    // the plate, the herbarium and the pantry; an empty plot shows the seed tray there instead (#656)
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    let tray = idle && shown.bud.is_none();
    if tray {
        seed_tray(save, store, jw, &k, big, pick, art, e);
    }
    let keep = idle && needs_look(&save.garden, pick);
    if keep {
        keep_tray(save, store, jw, &k, big, pick, art, e);
    }
    let todo = act(&save.garden, pick);
    if let (None, Some(label), false) = (moving, todo.label(), tray || keep) {
        if place::plate_w(jw, &k, label, Gem::VIOLET, e, 206.0, State::Normal) {
            ev = perform(save, pick, todo, get_time());
        }
    }
    let pantry = k.p(338.0, 762.0);
    // the herbarium and the pantry always show, beside the tray too (#931)
    if e > 1.1 {
        let hc = k.p(264.0, 766.0);
        if Locket::new(hc, 21.0 * m, GREEN as usize).ring(false).draw(jw, &|c| icon::draw(Icon::Herbarium, c, 26.0 * m, WHITE)).tapped {
            ev = Some(Event::OpenHerbarium);
        }
        place::caption(hc, 21.0 * m, "herbarium", true, 1.0, m);
        let gathered = gathered_colours(moving.map(|m| m.2));
        let (landings, flying) = held.map_or((vec![], 0), |(t, _)| landings(t, gathered.len()));
        // a sweep's pieces are in the pantry's count already but not yet landed
        let pending = if CLOCK.with_borrow(|c| c.pinned).is_some() { 0 } else if moving.is_some() { flying } else if sweeping { GATHER.with_borrow(Vec::len) as u32 } else { 0 };
        let food = (save.garden.food.len() as u32).saturating_sub(pending);
        let colour = gathered.first().copied().unwrap_or(GEMS[1]);
        if place::pantry_locket(jw, pantry, food, &landings, m, now, &|c, w| produce(c, w * 1.1, 1.0, 0.0, colour)) {
            ev = Some(Event::OpenFeed);
        }
    }
    if let Some((t, _, bud)) = moving {
        harvest_moment(jw, &k, big, pantry, t, &gathered_colours(Some(bud)), now);
        if rare(bud) {
            reveal(jw, big, m, t, now);
        }
    }
    // a little pop on each plot a sweep picks
    for (at, i) in POPS.with_borrow(|p| p.clone()) {
        let u = (get_time() - at) as f32 / 0.45;
        if (0.0..1.0).contains(&u) {
            let c = lockets(&k, i);
            draw_circle_lines(c.x, c.y, (24.0 + 22.0 * ease(u)) * m, 2.5 * m * (1.0 - u), fade(WHITE, 0.9 * (1.0 - u)));
            jewel::sparkle(c + vec2(18.0, -18.0) * m * ease(u), 9.0 * m * (1.0 - u), 0.0, fade(BUTTER, 1.0 - u));
        }
    }
    for (at, i) in WATERED.with_borrow(|w| w.clone()) {
        let u = (get_time() - at) as f32 / 0.9;
        if (0.0..1.0).contains(&u) {
            let c = lockets(&k, i);
            text(Style::Body.px(15.0 * m).tint(fade(BUTTER, 1.0 - u * u)), &format!("+{} min", coven_meta::garden::WATER_MIN), c + vec2(0.0, -(34.0 + 26.0 * ease(u)) * m), 0.5);
        }
    }
    planted_puffs(jw, &k, art, pick, vec2(big.center().x, big.bottom() - 110.0 * m), m);
    if revealing {
        super::recipe_reveal::draw(jw, &k, art, pantry);
        return None;
    }
    ev
}

/// The hero: a night garden inside the arch. Sky, the far isles with the castle, the cloud-isle bed with its little
/// fence, the plant, fireflies and the rain cloud. Only the plant, the cloud and the fireflies move.
#[allow(clippy::too_many_arguments)]
fn hero(jw: &Jewels, k: &Mock, r: Rect, bee: crate::chibi::Art, art: [&Plants; 3], planting: Option<f32>, watered: Option<f32>, bud: Option<Bud>, bloomed: bool, stage: Stage, t: Option<f32>, e: f32, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let bed = vec2(r.center().x, r.bottom() - 110.0 * m);
    jw.glow(r.center(), r.w * 0.95, fade(GEMS[GREEN as usize], 0.16));
    // the sky: deep indigo, lighter toward the horizon, a breath of moonlight top left
    let moon = vec2(r.x + 62.0 * m, r.y + 128.0 * m);
    place::hero_fill(r, &pts, |p| {
        let lit = (1.0 - p.distance(moon) / (r.h * 0.7)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        mix(mix(SKY_TOP, SKY_LOW, y), SKY_MOONLIT, 0.4 * lit)
    });
    for i in 0..22 {
        let q = vec2(r.x + 20.0 * m + (r.w - 40.0 * m) * jewel::hash(140, i), r.y + 40.0 * m + 230.0 * m * jewel::hash(141, i));
        let tw = 0.5 + 0.5 * (now * (1.2 + jewel::hash(142, i)) + i as f32).sin();
        draw_circle(q.x, q.y, (0.7 + 0.7 * tw) * m, fade(WHITE, 0.35 + 0.5 * tw));
    }
    // the crescent moon
    jw.glow(moon, 40.0 * m, fade(CREAM, 0.35));
    draw_circle(moon.x, moon.y, 15.0 * m, MOON_FACE);
    draw_circle(moon.x + 7.0 * m, moon.y - 5.0 * m, 13.5 * m, mix(MOON_SHADOW, SKY_MOONLIT, 0.4));
    // the far isles drifting on the horizon; the way home's castle on the right one, two windows lit
    for (x, y, w, castle) in [(-0.34f32, 298.0, 60.0, false), (0.3, 282.0, 74.0, true)] {
        let c = vec2(r.center().x + r.w * x, r.y + y * m + (now * 0.5 + x * 7.0).sin() * 2.0 * m);
        let w = w * m;
        for (dx, dy, rr) in [(-0.3, 0.12, 0.2), (0.0, 0.2, 0.26), (0.3, 0.12, 0.2)] {
            draw_circle(c.x + w * dx, c.y + w * dy, w * rr, ISLE_FAR);
        }
        draw_ellipse(c.x, c.y, w * 0.55, w * 0.12, 0.0, ISLE_GRASS_FAR);
        if castle {
            let b = c + vec2(0.0, -w * 0.08);
            draw_rectangle(b.x - w * 0.18, b.y - w * 0.28, w * 0.36, w * 0.28, CASTLE_FAR);
            for tx in [-0.18, 0.0, 0.18] {
                let tc = b + vec2(w * tx, -w * if tx == 0.0 { 0.42 } else { 0.32 });
                draw_rectangle(tc.x - w * 0.05, tc.y, w * 0.1, w * 0.2, CASTLE_FAR);
                draw_triangle(tc + vec2(-w * 0.07, 0.0), tc + vec2(w * 0.07, 0.0), tc - vec2(0.0, w * 0.12), CASTLE_ROOF_FAR);
            }
            for wx in [-0.08, 0.08] {
                let p = b + vec2(w * wx, -w * 0.14);
                draw_circle(p.x, p.y, 1.8 * m, WINDOW_LIT);
                jw.glow(p, 6.0 * m, fade(WINDOW_LIT, 0.6));
            }
        }
    }
    // mist under the bed
    for i in 0..3 {
        let x = bed.x + ((now * 0.15 + i as f32 * 0.33).fract() - 0.5) * 260.0 * m;
        draw_ellipse(x, bed.y + (70.0 + 10.0 * i as f32) * m, 60.0 * m, 7.0 * m, 0.0, fade(MIST, 0.12));
    }
    // the cloud isle: a soft cloud underside, lavender in its shadow
    let puffs = [(-98.0, 30.0, 28.0), (-60.0, 46.0, 36.0), (-12.0, 56.0, 42.0), (40.0, 52.0, 40.0), (88.0, 34.0, 30.0), (12.0, 74.0, 28.0)];
    for (dx, dy, rr) in puffs {
        draw_circle(bed.x + dx * m, bed.y + dy * m, (rr + 2.5) * m, OUTLINE);
    }
    for (dx, dy, rr) in puffs {
        draw_circle(bed.x + dx * m, bed.y + dy * m, rr * m, CLOUD_SHADE);
    }
    for (dx, dy, rr) in puffs {
        draw_circle(bed.x + (dx - 3.0) * m, bed.y + (dy - 6.0) * m, (rr - 5.0) * m, CLOUD_TOP);
    }
    // a little picket fence along the back rim
    for i in 0..9 {
        let x = bed.x + (-104.0 + 26.0 * i as f32) * m;
        let h = (22.0 + 4.0 * ((i as f32 - 4.0).abs() / 4.0)) * m;
        let y = bed.y - 8.0 * m - (1.0 - ((i as f32 - 4.0) / 4.5).powi(2)) * 10.0 * m;
        draw_rectangle(x - 3.5 * m, y - h, 7.0 * m, h, PICKET);
        draw_triangle(vec2(x - 3.5 * m, y - h), vec2(x + 3.5 * m, y - h), vec2(x, y - h - 5.0 * m), PICKET);
        draw_line(x + 2.0 * m, y - h, x + 2.0 * m, y, 1.4 * m, PICKET_SHADE);
    }
    draw_line(bed.x - 110.0 * m, bed.y - 28.0 * m, bed.x + 110.0 * m, bed.y - 28.0 * m, 2.0 * m, PICKET_SHADE);
    // the grass rim, with tufts and little flowers
    draw_ellipse(bed.x, bed.y + 9.0 * m, 124.0 * m, 30.0 * m, 0.0, OUTLINE);
    draw_ellipse(bed.x, bed.y + 8.0 * m, 122.0 * m, 28.0 * m, 0.0, GRASS_DEEP);
    draw_ellipse(bed.x, bed.y + 3.0 * m, 120.0 * m, 25.0 * m, 0.0, GRASS);
    draw_ellipse(bed.x, bed.y, 100.0 * m, 17.0 * m, 0.0, SOIL_DEEP);
    draw_ellipse(bed.x, bed.y - 2.0 * m, 94.0 * m, 13.0 * m, 0.0, SOIL);
    for j in 0..3 * bud.is_none() as usize {
        let y = bed.y - 8.0 * m + j as f32 * 6.0 * m;
        let w = (70.0 - 12.0 * (j as f32 - 1.0).abs()) * m;
        draw_arc(bed.x, y - 40.0 * m, 24, 40.0 * m + w * 0.1, 90.0 - w / m * 0.7, 1.2 * m, w / m * 1.4, fade(SOIL_LINE, 0.6));
    }
    for i in 0..14 {
        let ang = i as f32 / 14.0 * TAU;
        let p = bed + vec2(ang.cos() * 112.0, 4.0 + ang.sin() * 22.0) * m;
        if ang.sin() < -0.2 {
            continue; // the back rim is behind the soil
        }
        for d in [-1.0, 0.0, 1.0] {
            draw_triangle(p + vec2(d * 3.0 - 1.5, 0.0) * m, p + vec2(d * 3.0 + 1.5, 0.0) * m, p + vec2(d * 4.0, -7.0 - 2.0 * (d == 0.0) as u32 as f32) * m, TUFT);
        }
        if i % 3 == 0 {
            let col = [PETAL_WHITE, PETAL_PINK, BUTTER][i / 3 % 3];
            for pk in 0..5 {
                let q = p + vec2(5.0, -8.0) * m + Vec2::from_angle(pk as f32 * TAU / 5.0) * 2.2 * m;
                draw_circle(q.x, q.y, 1.7 * m, col);
            }
            draw_circle(p.x + 5.0 * m, p.y - 8.0 * m, 1.2 * m, HONEY);
        }
    }
    // the plant: the gentlest breath; a hop in the harvest; picking another pops it in with a puff of sparkles
    let (hop, squash) = t.map_or((0.0, 0.0), |t| {
        let sq = (1.0 - ((t - 0.5) / 0.2).abs()).max(0.0) * 0.05;
        let hop = ((t - 0.75) / 0.45).clamp(0.0, 1.0);
        let hop2 = ((t - 1.25) / 0.35).clamp(0.0, 1.0);
        ((hop * std::f32::consts::PI).sin() * 12.0 + (hop2 * std::f32::consts::PI).sin() * 5.0, sq)
    });
    let su = ((get_time() - SWITCHED.get()) / 0.32).clamp(0.0, 1.0) as f32;
    let arrive = pop(e, 0.45, 0.45).min(pop(su, 0.0, 1.0));
    // after the harvest the plant tucks away (2.9 to 3.0 s) and leaves the empty mound, with a ring of sparkles
    let tuck = t.map_or(1.0, |t| if t < 2.9 { 1.0 } else if t < 3.0 { 1.0 - (t - 2.9) / 0.1 } else { pop(t, 3.0, 0.35) });
    let wu = ((get_time() - WIGGLED.get()) / 0.4) as f32;
    let wiggle = if (0.0..1.0).contains(&wu) { (wu * TAU * 3.0).sin() * 5.0 * m * (1.0 - wu) } else { 0.0 };
    let press = if get_time() - PRESSED.get() < 0.08 { 0.96 } else { 1.0 }; // the hero is a button (#701)
    // Hold on the planted seed for a beat before the rain starts.
    let drop_age = planting.map(|t| t - RAIN_START).or(watered)
        .filter(|t| (0.0..WATER_END).contains(t));
    let spring = planting.map_or(1.0, |t| {
        let since_hit = t - RAIN_START - IMPACT;
        if motion::reduced() { ease(since_hit / 0.20) } else { pop(since_hit, 0.0, 0.38) }
    });
    let dip = if planting.is_none() && !motion::reduced() {
        drop_age.map_or(0.0, |t| {
            let u = ((t - IMPACT) / 0.24).clamp(0.0, 1.0);
            (u * std::f32::consts::PI).sin() * 0.12
        })
    } else { 0.0 };
    let base = bed - vec2(-wiggle, (1.0 + hop) * m);
    let h = 150.0 * m * press * (1.0 - squash + (now * 1.4).sin() * 0.008) * arrive * tuck * spring * (1.0 - dip);
    match bud {
        Some(b) if h > 1.0 => grown(art, b, stage, base, super::cup::bloom_h_fit(art, b, h, 210.0 * m)),
        Some(_) => {}
        None if planting.is_some() => {}
        None => {
            soil_mound(bed + vec2(0.0, -4.0 * m), 30.0 * m, m, now);
            jewel::sparkle(bed + vec2(0.0, -30.0 * m), 14.0 * m * (0.7 + 0.3 * (now * 2.0).sin()), now * 20.0, fade(WHITE, 0.85));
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
        let blink = ((now * 1.1 + jewel::hash(152, i) * 6.0).sin() * 0.5 + 0.5).powi(3);
        jw.glow(p, 12.0 * m, fade(FIREFLY_GLOW, 0.5 * blink));
        draw_circle(p.x, p.y, 1.8 * m, fade(FIREFLY, 0.3 + 0.7 * blink));
    }
    // the rain cloud keeps its spot: asleep over a bloom or an empty plot, raining over a growing one, and
    // awake for a happy shower in the harvest
    let showering = t.is_some_and(|t| (0.3..1.4).contains(&t));
    let raining = (bud.is_some() && !bloomed) || showering;
    let cc = vec2(r.center().x + 22.0 * m, r.y + 150.0 * m);
    if let Some(t) = drop_age {
        let soil = bed + vec2(if planting.is_some() { 0.0 } else { 15.0 }, -3.0) * m;
        watering_drop(cc + vec2(-20.0, 28.0) * m, soil, t, m);
    }
    if raining && drop_age.is_none() && planting.is_none_or(|t| t >= RAIN_START + WATER_END) {
        for i in 0..14 {
            let u = (now * 0.9 + jewel::hash(160, i)) % 1.0;
            let x = cc.x + (jewel::hash(161, i) - 0.5) * 100.0 * m;
            let y = cc.y + 20.0 * m + u * (bed.y - cc.y - 40.0 * m);
            draw_line(x, y, x - 1.5 * m, y + 7.0 * m, 1.6 * m, fade(DROPLET, 0.7 * (1.0 - u)));
            if showering && i % 3 == 0 {
                jewel::sparkle(vec2(x, y), 5.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
            }
        }
    }
    super::cup::rain_cloud(jw, cc, 0.85 * m, GEMS[GREEN as usize], if let Some(t) = planting { t >= RAIN_START } else { raining }, now);
    chibi::draw(bee, chibi::Act::Garden, k.r(210.0, 173.0, 110.0, 127.0)); // by the rain cloud, watering the plot; every art's wing tip stays inside the arch
    place::hero_frame(jw, &pts, GREEN as usize, m, now);
}

/// An empty plot's mound of soil, with a seed sparkle in it.
fn soil_mound(c: Vec2, w: f32, m: f32, now: f32) {
    draw_ellipse(c.x, c.y, w + 1.5 * m, w * 0.42 + 1.5 * m, 0.0, OUTLINE);
    draw_ellipse(c.x, c.y, w, w * 0.42, 0.0, SOIL);
    draw_ellipse(c.x - w * 0.15, c.y - w * 0.12, w * 0.5, w * 0.16, 0.0, SOIL_HI);
    jewel::sparkle(c - vec2(0.0, w * 0.35), w * 0.4 * (0.7 + 0.3 * (now * 2.4).sin()), 0.0, fade(jewel::LIGHT[3], 0.9));
}

/// A stand-in piece of harvest (a little faceless fruit) centred on `c`, `w` wide, until the faceless harvest art lands.
/// The plant characters stay in the garden; only their harvest goes to the pantry.
pub(super) fn produce(c: Vec2, w: f32, a: f32, tilt: f32, col: Color) {
    let (rx, ry) = (w * 0.5, w * 0.4);
    draw_ellipse(c.x, c.y, rx + 1.6, ry + 1.6, tilt * 57.0, fade(OUTLINE, a));
    draw_ellipse(c.x, c.y, rx, ry, tilt * 57.0, fade(col, a));
    draw_ellipse(c.x, c.y, rx * 0.45, ry * 0.98, tilt * 57.0, fade(mix(col, WHITE, 0.3), a));
    draw_ellipse(c.x - rx * 0.35, c.y - ry * 0.35, rx * 0.18, ry * 0.12, -20.0, fade(WHITE, 0.6 * a));
    let st = c + Vec2::from_angle(tilt - std::f32::consts::FRAC_PI_2) * ry;
    draw_line(st.x, st.y + 2.0, st.x + w * 0.05, st.y - w * 0.16, w * 0.1, fade(GRASS_DEEP, a));
    draw_ellipse(st.x + w * 0.14, st.y - w * 0.08, w * 0.14, w * 0.07, -25.0, fade(LEAF, a));
}

/// A leaf, `l` long, turned `deg`.
fn leaf(c: Vec2, l: f32, deg: f32, col: Color) {
    draw_ellipse(c.x, c.y, l * 0.5, l * 0.22, deg, col);
}

/// The harvest moment over the hero `r`: the rain cloud wakes for a happy shower, the plant stretches and hops, one
/// little harvest pops out beside it with a burst of leaves, a fan of blossoms, then it sails into the pantry leaving a
/// trail of leaves that drift down. Then the plant tucks away and the empty mound is left.
/// `cols` is one colour per piece gathered; they fly one after another.
pub(super) fn harvest_moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, t: f32, cols: &[Color], now: f32) {
    let m = k.m;
    let src = vec2(r.center().x, r.bottom() - 170.0 * m);
    // a fan of blossoms at the hop
    if (0.85..1.9).contains(&t) {
        let u = (t - 0.85) / 1.05;
        for i in 0..6 {
            let ang = -2.45 + i as f32 * 0.38;
            let q = src + vec2(0.0, -40.0 * m) + Vec2::from_angle(ang) * (40.0 + 80.0 * ease(u)) * m;
            let c = fade([PETAL_PINK, PETAL_WHITE, BUTTER][i % 3], 1.0 - u);
            for pk in 0..5 {
                let p = q + Vec2::from_angle(pk as f32 * TAU / 5.0 + now) * 3.4 * m;
                draw_circle(p.x, p.y, 2.6 * m, c);
            }
            draw_circle(q.x, q.y, 1.8 * m, fade(HONEY, 1.0 - u));
        }
    }
    let t0 = 0.7;
    if t < t0 {
        return;
    }
    let rest = src + vec2(-78.0 * m, -40.0 * m);
    let s = pop(t, t0, 0.35);
    // the burst of leaves as it pops: they fly out, spin and flutter down
    let lu = (t - t0) / 0.9;
    if lu < 1.0 {
        for i in 0..8 {
            let ang = -std::f32::consts::PI * (0.05 + 0.9 * i as f32 / 7.0);
            let v = Vec2::from_angle(ang) * (55.0 + 30.0 * jewel::hash(170, i)) * m;
            let q = rest + v * ease(lu) + vec2((lu * 9.0 + i as f32).sin() * 5.0 * m, 50.0 * m * lu * lu);
            leaf(q, 11.0 * m, lu * 400.0 + i as f32 * 40.0, fade(if i % 2 == 0 { LEAF } else { LEAF_PALE }, 1.0 - lu));
        }
        draw_circle_lines(rest.x, rest.y, 36.0 * m * ease(lu), 2.0 * m * (1.0 - lu), fade(jewel::LIGHT[3], 0.8 * (1.0 - lu)));
    }
    // each gathered piece's flight into the pantry: an arc over the top, one after another, the first with a leaf trail
    let f0 = 1.5;
    let n = cols.len();
    for (j, &col) in cols.iter().enumerate() {
        let (gap, land) = (j as f32 * GAP, LAND + j as f32 * GAP);
        let from = rest + vec2((j as f32 - (n as f32 - 1.0) / 2.0) * 30.0 * m, 0.0);
        let fu = ((t - f0 - gap) / (LAND - f0)).clamp(0.0, 1.0);
        let path = |u: f32| {
            let e = ease(u);
            let ctrl = vec2(k.p(320.0, 0.0).x, k.p(0.0, 110.0).y);
            from * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
        };
        // the trail: leaves sprout along the path as it passes, then twirl down and fade
        for i in (0..36).filter(|_| j == 0) {
            let u = i as f32 / 36.0;
            let age = t - (f0 + u * (LAND - f0));
            if !(0.0..1.8).contains(&age) {
                continue;
            }
            let a = 1.0 - age / 1.8;
            let off = vec2(jewel::hash(180, i) - 0.5, jewel::hash(185, i) - 0.5) * 22.0 * m;
            let q = path(u) + off + vec2((age * 3.0 + i as f32).sin() * 6.0 * m, 26.0 * m * age * age);
            leaf(q, 10.0 * m * pop(age, 0.0, 0.25), age * 160.0 + i as f32 * 50.0, fade(if i % 2 == 0 { LEAF } else { LEAF_PALER }, a));
            if i % 4 == 0 {
                jewel::sparkle(q + vec2(6.0, -6.0) * m, 7.0 * m * a, 0.0, fade(WHITE, a));
            }
        }
        if t >= land {
            continue;
        }
        let bob = if fu <= 0.0 { (t * 5.0 + j as f32).sin() * 3.0 * m } else { 0.0 };
        let p = path(fu) + vec2(0.0, bob);
        let w = 34.0 * m * s * (1.0 - 0.5 * ease(fu)) * if n > 1 { 0.8 } else { 1.0 };
        let tilt = if fu > 0.0 { (fu * std::f32::consts::PI * 2.0).sin() * 0.3 } else { (t * 4.0 + j as f32).sin() * 0.1 };
        jw.glow(p, w * 1.8, fade(col, 0.4));
        produce(p, w, 1.0, tilt, col);
        if fu <= 0.0 && s > 0.9 {
            jewel::sparkle(p + vec2(w * 0.6, -w * 0.6), 7.0 * m * (0.6 + 0.4 * (now * 4.0 + j as f32).sin()), 0.0, WHITE);
        }
    }
}

/// A seed just planted: when, in which plot, which seed, where its packet set off from, and whether it has landed.
#[derive(Clone, Copy)]
struct Planted {
    t: f64,
    pot: usize,
    seed: Species,
    from: Vec2,
    landed: bool,
}

// Keep the original 0.52 s landing and 1.42 s finish. The cloud gathers its first drop after contact.
const FLY: f32 = 0.18;
const RELEASE: f32 = FLY + 0.10;
const SEED_LAND: f32 = RELEASE + 0.24;
const RAIN_START: f32 = SEED_LAND;
const PUFF: f32 = 0.90;

/// What a use of a packet does (#656).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Toss {
    Plant(usize),
    /// No empty plot to go to: it floats home.
    Home,
}

/// A swish up is not aimed: once lifted, a let-go anywhere plants in the picked plot, unless it is over another empty
/// plot's locket (`over`). A tap plants in the picked plot too.
fn toss(over: Option<usize>, empty: &[bool], pick: usize) -> Toss {
    let open = |i: usize| empty.get(i) == Some(&true);
    over.filter(|&i| open(i)).or(Some(pick).filter(|&i| open(i))).map_or(Toss::Home, Toss::Plant)
}

/// Plants `seed` in plot `pot` with the green mana and picks that plot: the plot named, never the first empty one.
/// False, with the why-not line, when the plot is taken or the mana is short.
fn plant_in(save: &mut Save, pot: usize, seed: Species) -> bool {
    let level = save.progress.level();
    if save.garden.pour_at(pot, Some(seed), GREEN, 0, level).is_none() {
        why_not(&if save.garden.pots.get(pot).is_some_and(Option::is_some) { "this plot is growing already \u{2728}".to_string() } else { format!("we need more {0} {MANA}! matching {0} gems in a level makes it \u{2728}", colour_name(GREEN)) });
        return false;
    }
    PICK.set(pot);
    LEAD.set(None);
    true
}

/// Seconds since a seed planted at `t`. Desktop testing (numeric SIGILS_BANK): SIGILS_PLANT_T=ms holds every planting
/// that far in, to shoot it.
fn age(t: f64) -> f64 {
    static PIN: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    let pin = PIN.get_or_init(|| dev().plant_t.clone().filter(|_| crate::store::test_bank().is_some()).and_then(|v| v.parse::<f64>().ok()));
    pin.map_or(get_time() - t, |ms| ms / 1000.0)
}

/// Plots whose seed is still flying in, so their sprout waits; a seed reaching the soil this frame pops in, with its
/// sound and the Pick buzz.
fn in_flight(buzz: bool) -> Vec<usize> {
    PLANTED.with_borrow_mut(|v| {
        v.retain(|p| age(p.t) < f64::from((SEED_LAND + PUFF).max(RAIN_START + WATER_END)));
        for p in v.iter_mut().filter(|p| !p.landed && age(p.t) >= f64::from(SEED_LAND)) {
            p.landed = true;
            sfx::play("pop-1");
            crate::platform::buzz(buzz, crate::platform::Buzz::Pick);
        }
        v.iter().filter(|p| !p.landed).map(|p| p.pot).collect()
    })
}

/// The seeds to offer, one packet per species with its count: the seed asked for, her wish, a found recipe's missing
/// ingredient, then the rest in the order found. (wish, recipe) say which mark a packet wears.
fn tray_seeds(save: &Save) -> Vec<(Species, usize, bool, bool)> {
    use coven_meta::kitchen::Ingredient;
    let mut v: Vec<(Species, usize, bool, bool)> = vec![];
    for &s in save.garden.seeds.iter().filter(|s| !s.grows_in_caves()) {
        match v.iter_mut().find(|e| e.0 == s) {
            Some(e) => e.1 += 1,
            None => {
                let need = save.kitchen.book.iter().any(|d| d.ingredients().contains(&Ingredient::Plant(s))) && Ingredient::Plant(s).held(&save.garden, &save.barn) == 0;
                v.push((s, 1, save.want == Some(s), need));
            }
        }
    }
    v.sort_by_key(|e| (LEAD.get() != Some(e.0), !e.2, !e.3));
    v
}

/// One packet: the paper pouch in its rarity's colour with the plant printed on its front, the count, and its mark.
#[allow(clippy::too_many_arguments)]
fn tray_packet(jw: &Jewels, art: [&Plants; 3], c: Vec2, s: Species, n: usize, wish: bool, recipe: bool, k: f32, m: f32) {
    packet(jw, art, c, k, s, 0.0);
    crate::ui::plant_fx::count_badge(c + vec2(36.0 * k, 44.0 * k), n, m);
    let mk = c + vec2(-36.0 * k, -44.0 * k);
    if wish {
        jw.glow(mk, 16.0 * m, fade(PINK, 0.5));
        super::feed::heart(mk, 9.0 * m, PINK);
    } else if recipe {
        super::kitchen::recipe_book(jw, mk, 10.0 * m, m);
    }
}

/// The seed tray (#656), where the plate sits while the picked plot is empty: `swish::tray_at` with every let-go
/// used. A swish up on a packet plants it in the picked plot, a drag let go on another empty plot's locket plants it
/// there, a tap plants it in the picked plot, and a sideways move turns the shelf's page.
#[allow(clippy::too_many_arguments)]
fn seed_tray(save: &mut Save, store: &Store, jw: &Jewels, k: &Mock, big: Rect, pick: usize, art: [&Plants; 3], e: f32) {
    let m = k.m;
    let seeds = tray_seeds(save);
    if seeds.is_empty() {
        let s = "no seeds yet! win a level to find one \u{2728}";
        // fitted to x 12..232, clear of the herbarium locket at 243 (#901)
        text(Style::Label.px(13.0 * m).fit(s, 220.0 * m).tint(LABEL), s, k.p(122.0, 770.0), 0.5);
        return;
    }
    let bed = vec2(big.center().x, big.bottom() - 110.0 * m);
    let n = save.garden.pots.len();
    let empty: Vec<bool> = (0..n).map(|i| save.garden.pots[i].is_none()).collect();
    let near = |h: Vec2| (0..n).find(|&i| empty[i] && h.distance(lockets(k, i)) < 34.0 * m);
    // every empty plot glows softly while a packet is lifted, the one under it bright; the bed is where a swish goes
    let held = super::swish::held(m);
    for i in (0..n).filter(|&i| empty[i] && held.is_some()) {
        jw.glow(lockets(k, i), 38.0 * m, fade(BUTTER, if held.and_then(near) == Some(i) { 0.6 } else { 0.22 }));
    }
    // the shelf stops short of the herbarium locket, which always shows (#931)
    let target = Rect::new(bed.x - 110.0 * m, bed.y - 140.0 * m, 220.0 * m, 170.0 * m);
    let used = super::swish::tray_at(jw, k, 7, seeds.len(), k.r(9.0, 708.0, 232.0, 120.0), target, true, &|_| true, &|i, c, a, floating| {
        let (s, count, wish, recipe) = seeds[i];
        let g = if floating { 1.0 } else { pop(e, 0.55 + 0.08 * i.min(4) as f32, 0.35) };
        if g <= 0.0 {
            return;
        }
        tray_packet(jw, art, c, s, count, wish, recipe, (0.51 * a.max(1.0)).min(0.62) * m * g, m);
        if a == 0.0 {
            draw_rectangle(c.x - 21.0 * m, c.y - 24.0 * m, 42.0 * m, 52.0 * m, fade(NIGHT_FACE, 0.6)); // a ghost where the lifted one sat
        }
        if !floating {
            place::caption_fit(c + vec2(0.0, 7.0 * m), 22.0 * m, s.name(), false, 1.0, m, 72.0 * m); // the 78 px pitch less a gap
        }
    });
    let Some((i, from, lifted)) = used else { return };
    let s = seeds[i].0;
    let over = near(from).filter(|_| lifted);
    match toss(over, &empty, pick) {
        Toss::Plant(pot) if plant_in(save, pot, s) => {
            crate::log::log("plant", &format!("via={} aimed={}", if lifted { "swish" } else { "tap" }, (pot != pick) as u8));
            PLANTED.with_borrow_mut(|p| p.push(Planted { t: get_time(), pot, seed: s, from, landed: false }));
            store.write(save);
        }
        Toss::Home => {
            why_not("no empty plot to plant in \u{2728}");
            super::swish::float_home(i, from);
        }
        Toss::Plant(_) => super::swish::float_home(i, from), // plant_in said why not
    }
}

/// The shimmer: a soft glow and four sparkles circling `c`, `r` out. Drawn over a shimmer bloom anywhere it shows.
pub fn shimmer(jw: &Jewels, c: Vec2, r: f32, now: f32) {
    // at locket size the soft glow vanished into the locket's own glow, so it grows wider and brighter there (#711)
    let (gr, ga) = if r < screen_width() * 0.1 { (2.2, 0.7) } else { (1.6, 0.35) };
    jw.glow(c, r * gr, GLOW_WARM.with_alpha(ga + 0.1 * (now * 2.0).sin()));
    for i in 0..4 {
        let a = now * 0.7 + i as f32 * TAU / 4.0;
        twinkle(jw, c + vec2(a.cos(), a.sin() * 0.8) * r, r * (0.45 + 0.15 * (i % 2) as f32), now, i as f32 * 0.65);
    }
}

/// The crop portrait sits inside a silver oval on the folded paper. The clasp follows the flap as it opens.
pub(crate) fn packet(jw: &Jewels, art: [&Plants; 3], c: Vec2, s: f32, seed: coven_meta::garden::Species, open: f32) {
    use coven_meta::garden::Species::*;
    let dye = match seed {
        Corn | Sunflower | Chanterelle => SUN_GOLD,
        Pumpkin | Peach | Morel => GEMS[1],
        Tomato | Cherry | Strawberry | Rose | Dragonfruit => PINK,
        Blueberry | Lavender | Glowcap | Moonflower => HERB_LAVENDER,
        Edamame | Watermelon | BokChoy => LEAF_PALE,
        _ => TIN_MINT,
    };
    let gem = super::cup::RARITY_GEM[seed.rarity() as usize] as usize;
    let foil = if seed.rarity() == coven_meta::garden::Rarity::Common { SILVER } else { LIGHT[gem] };
    crate::ui::plant_fx::packet_paper(c, s, dye, foil, open);
    let bud = Bud::Plant(seed);
    if let Some((set, i)) = super::cup::art_of(art, bud) {
        let h = set.bloom_h_fit(i, 50.0 * s, 51.0 * s);
        set.draw(i, Stage::Bloom, c + vec2(0.0, 9.0 * s + h * 0.5), h);
    } else {
        icon::draw(Icon::Seeds, c + vec2(0.0, 9.0 * s), 28.0 * s, SHEET_INK);
    }
    crate::ui::plant_fx::packet_flap(jw, c, s, dye, foil, open);
}

/// The keep tray, where the plate sits while the picked plot holds a shimmer bloom: a swish up (or a tap) on "keep it"
/// puts it on the shelf for good, on "to the pantry" eats it, as any harvest does (#656 style).
#[allow(clippy::too_many_arguments)]
fn keep_tray(save: &mut Save, store: &Store, jw: &Jewels, k: &Mock, big: Rect, pick: usize, art: [&Plants; 3], e: f32) {
    let m = k.m;
    let Some(bud) = save.garden.pots.get(pick).copied().flatten() else { return };
    let bed = vec2(big.center().x, big.bottom() - 110.0 * m);
    let target = Rect::new(bed.x - 110.0 * m, bed.y - 140.0 * m, 220.0 * m, 170.0 * m);
    let words = ["keep it", "to the pantry"];
    let used = super::swish::tray_at(jw, k, 8, 2, k.r(9.0, 708.0, 232.0, 120.0), target, true, &|_| true, &|i, c, a, floating| {
        let g = if floating { 1.0 } else { pop(e, 0.55 + 0.08 * i as f32, 0.35) };
        if g <= 0.0 {
            return;
        }
        let r = 25.0 * m * g * a.clamp(1.0, 1.2);
        grown(art, bud, Stage::Bloom, c + vec2(0.0, r * 0.5), r * 1.9);
        if i == 0 {
            shimmer(jw, c, r * 0.9, get_time() as f32);
        }
        if !floating {
            place::caption_fit(c + vec2(0.0, 7.0 * m), 22.0 * m, words[i], false, 1.0, m, 72.0 * m);
        }
    });
    let Some((i, from, _)) = used else { return };
    let ate = if i == 0 { None } else { save.garden.harvest(pick).inspect(|&b| { GATHER.set(vec![b]); begin(pick, b); }) };
    let took = if i == 0 { save.garden.keep(pick).is_some() } else { ate.is_some() };
    if let Some(b) = ate {
        teach(save, b);
    }
    if took {
        crate::log::log("harvest", &format!("shimmer=1 kept={} revealed=1", (i == 0) as u8));
        store.write(save);
    } else {
        super::swish::float_home(i, from);
    }
}

/// Follow the printed packet to the left of the bed, then follow one kernel from its open seam to the soil.
fn planted_puffs(jw: &Jewels, k: &Mock, art: [&Plants; 3], pick: usize, bed: Vec2, m: f32) {
    let packet = bed + vec2(-62.0, -63.0) * m;
    let scale = 0.62 * m;
    let seam = packet + vec2(10.0, -46.0) * scale;
    let soil = bed - vec2(0.0, 4.0 * m);
    for p in PLANTED.with_borrow(|v| v.clone()) {
        let t = age(p.t) as f32;
        if (SEED_LAND..SEED_LAND + PUFF).contains(&t) {
            crate::ui::plant_fx::soil_puff(jw, lockets(k, p.pot), (t - SEED_LAND) / PUFF, 0.5, m);
        }
        if p.pot != pick { continue; }

        let arrive = ease(t / FLY);
        let retreat = ease((t - RELEASE - 0.08) / 0.16);
        if retreat < 1.0 {
            let lift = if motion::reduced() { 0.0 } else { 30.0 * (std::f32::consts::PI * arrive).sin() };
            let at = p.from.lerp(packet, arrive) + vec2(-20.0 * retreat, -lift + 8.0 * retreat) * m;
            let size = scale * (1.0 - retreat);
            let open = ease((t - FLY) / (RELEASE - FLY));
            self::packet(jw, art, at, size, p.seed, open);
        }
        if t >= RELEASE {
            let u = ((t - RELEASE) / (SEED_LAND - RELEASE)).clamp(0.0, 1.0);
            let buried = ease((t - RAIN_START - IMPACT) / 0.14);
            if buried < 1.0 {
                crate::ui::plant_fx::release_seed(jw, seam, soil, u, buried, m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::garden::Species;

    #[test]
    fn a_plot_shows_its_growth_and_names_what_is_left() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)), None, Some(Bud::Plant(Species::Corn))], mana: [0, 0, 0, 5, 0, 0], ..Default::default() };
        g.bloom(10, || 1);
        assert_eq!((line(&g, 0, &plot(&g, 0)), line(&g, 1, &plot(&g, 1))), ("15 focused min to bloom".into(), "plant here".into()));
        assert!(matches!(plot(&g, 0).stage(), Stage::Bud) && plot(&g, 0).frac == 0.4);
        g.bloom(15, || 1);
        let p = plot(&g, 2);
        assert!(p.bloomed && matches!(p.stage(), Stage::Bloom) && line(&g, 2, &p) == "ready to harvest");
        // a harvest empties the pot: a mound that says where to plant
        g.harvest(2);
        let p = plot(&g, 2);
        assert!(!p.bloomed && p.bud.is_none() && line(&g, 2, &p) == "plant here");
    }

    /// One tap along the chain: where it lands and the stack after it.
    fn go(st: &mut Vec<Screen>, mode: Screen, to: Screen) -> Screen {
        let to = back_to(st, mode, to);
        *st = opened_from(st, mode, to);
        to
    }

    #[test]
    fn the_herbarium_closes_back_to_the_garden_that_opened_them() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![];
        go(&mut st, GardenPlace, Herbarium);
        assert_eq!(go(&mut st, Herbarium, Main), GardenPlace);
        assert!(st.is_empty(), "back at the Garden, the memory is spent");
        // opened from Main, or left some other way, they still close to Main
        let mut st = vec![];
        go(&mut st, Main, Herbarium);
        assert_eq!(go(&mut st, Herbarium, Main), Main);
        let mut st = vec![];
        go(&mut st, GardenPlace, Herbarium);
        assert_eq!(go(&mut st, Herbarium, FocusDone), FocusDone);
        assert!(st.is_empty());
    }

    #[test]
    fn a_home_opened_from_research_backs_to_research() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![];
        go(&mut st, Research, BarnPlace);
        assert_eq!(go(&mut st, BarnPlace, Map), Research);
        assert!(st.is_empty());
        assert_eq!(go(&mut st, BarnPlace, Map), Map, "opened from the Map, it backs to the Map");
    }

    #[test]
    fn your_charms_backs_to_the_focus_setup_that_opened_it() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![GardenPlace];
        go(&mut st, FocusSetup, BodyCharms);
        assert_eq!(go(&mut st, BodyCharms, Settings), FocusSetup);
        assert_eq!(st, [GardenPlace], "FocusSetup still backs to the Garden");
        let mut st = vec![];
        go(&mut st, Settings, BodyCharms);
        assert_eq!(go(&mut st, BodyCharms, Settings), Settings);
    }

    #[test]
    fn feed_and_bloom_close_back_to_the_garden_too() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        for place in [GardenPlace, KitchenPlace, CavesPlace, BarnPlace] {
            for to in [Feed, Herbarium] {
                let mut st = vec![];
                go(&mut st, place, to);
                assert_eq!(go(&mut st, to, Main), place);
            }
        }
    }

    #[test]
    fn the_garden_backs_to_the_pause_bank_or_feed_that_opened_it() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        for opener in [Pause, BankEmpty, Feed] {
            let mut st = vec![];
            go(&mut st, opener, GardenPlace);
            assert_eq!(go(&mut st, GardenPlace, Map), opener, "{opener:?}");
        }
        let mut st = vec![];
        go(&mut st, Map, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Map), Map);
        // Feed opened from the Garden: its plate to the Garden leaves no loop
        let mut st = vec![];
        go(&mut st, GardenPlace, Feed);
        go(&mut st, Feed, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Map), Map);
        // Feed → Garden → back to Feed: Feed's own back then goes home, not round to the Garden
        let mut st = vec![];
        go(&mut st, Feed, GardenPlace);
        go(&mut st, GardenPlace, Feed);
        assert_eq!(go(&mut st, Feed, Main), Main);
    }

    #[test]
    fn focus_setup_backs_to_the_garden_or_bank_that_opened_it() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        for opener in [GardenPlace, BankEmpty] {
            let mut st = vec![];
            go(&mut st, opener, FocusSetup);
            go(&mut st, FocusSetup, Apps { from_settings: false });
            go(&mut st, Apps { from_settings: false }, FocusSetup);
            assert_eq!(go(&mut st, FocusSetup, Main), opener, "the app list keeps it");
        }
        let mut st = vec![];
        go(&mut st, Win, FocusSetup);
        assert_eq!(go(&mut st, FocusSetup, Main), Main);
    }

    #[test]
    fn a_trip_through_the_garden_backs_out_the_way_it_came_in() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        // Pause → Garden → back: the paused board
        let mut st = vec![];
        go(&mut st, Pause, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Map), Pause);
        assert!(st.is_empty());
        // BankEmpty → Garden → Herbarium → Garden → BankEmpty
        go(&mut st, BankEmpty, GardenPlace);
        go(&mut st, GardenPlace, Herbarium);
        assert_eq!(go(&mut st, Herbarium, Main), GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Map), BankEmpty);
        // Pause → Garden → focus setup → Garden → Pause
        go(&mut st, Pause, GardenPlace);
        go(&mut st, GardenPlace, FocusSetup);
        assert_eq!(go(&mut st, FocusSetup, Main), GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Map), Pause);
        // leaving the chain another way clears it
        go(&mut st, Pause, GardenPlace);
        go(&mut st, GardenPlace, Main);
        assert!(st.is_empty());
    }

    #[test]
    fn the_pantry_backs_to_the_barn() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![];
        go(&mut st, BarnPlace, KitchenPlace);
        assert_eq!(go(&mut st, KitchenPlace, House), BarnPlace);
        assert!(st.is_empty());
        // from the House, the Kitchen still backs to the House
        go(&mut st, House, KitchenPlace);
        assert_eq!(go(&mut st, KitchenPlace, House), House);
    }

    #[test]
    fn showing_a_plot_clears_its_bloom_and_a_rare_bud_is_dewy_or_better() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        assert!(g.blooms.iter().all(|b| !b.seen));
        assert!(see(&mut g, 1) && !see(&mut g, 1), "the plot shown is marked once");
        assert_eq!(g.blooms.iter().map(|b| b.seen).collect::<Vec<_>>(), [false, true, false], "only the plot shown");
        assert_eq!((rare(Bud::Plant(Species::Kale)), rare(Bud::Plant(Species::Edamame))), (false, true));
    }

    #[test]
    fn the_sweep_leaves_a_shimmer_in_place() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        g.blooms.iter_mut().for_each(|b| b.seen = true);
        g.blooms[1].shimmer = true;
        let ready: Vec<bool> = (0..3).map(|i| sweepable(&g, i)).collect();
        assert_eq!(ready, [true, false, true]);
        let over = |p: Vec2| (p.x >= 0.0).then(|| (p.x / 100.0) as usize).filter(|&i| ready.get(i) == Some(&true));
        let mut s = sweep::Sweep::start(vec2(50.0, 0.0), 100.0, over).unwrap();
        for i in s.feed(vec2(290.0, 0.0), over) {
            g.harvest(i);
        }
        assert_eq!((g.pots[0], g.pots[2], g.blooms.len()), (None, None, 1), "only the shimmer is left");
    }

    #[test]
    fn a_sweep_that_starts_on_a_shimmer_shows_its_keep_tray() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 2], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        g.blooms[1].shimmer = true;
        assert_eq!((picks(&g, 0), picks(&g, 1)), (Some(Picks::Harvest), Some(Picks::Look)));
        assert!(sweep_counts(&g, 1, Picks::Look) && !sweep_counts(&g, 0, Picks::Look));
    }

    #[test]
    fn a_sweep_harvests_one_bloom_or_many_and_no_plate_offers_it() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        g.blooms.iter_mut().for_each(|b| b.seen = true);
        let run = |g: &mut Garden, from: f32, to: f32| {
            let over = |p: Vec2| (p.x >= 0.0).then(|| (p.x / 100.0) as usize).filter(|&i| i < 3 && sweepable(g, i));
            let mut s = sweep::Sweep::start(vec2(from, 0.0), 100.0, over).unwrap();
            s.feed(vec2(to, 0.0), over)
        };
        // a press on one ready locket that only moves past the threshold harvests it
        let (mut one, mut all) = (g.clone(), g.clone());
        let hit = run(&mut one, 50.0, 90.0);
        assert_eq!(hit, vec![0]);
        assert!(one.harvest(0).is_some() && one.bloom_in(0).is_none());
        // a long drag harvests each ready locket it crosses
        assert_eq!(run(&mut all, 50.0, 290.0), vec![0, 1, 2]);
        // harvest and look have no plate words: only the sweep or a tap on the plant does them
        assert_eq!((Act::Harvest.label(), Act::Look.label()), (None, None));
        assert_eq!((Act::Plant.label(), Act::Focus.label().is_some()), (None, true), "an empty plot's plate is the seed tray (#656)");
    }

    #[test]
    fn a_sweep_keeps_the_kind_of_the_locket_it_started_on() {
        let _serial = crate::ui::local::serial();
        // plot 0 a bloom, 1 and 2 growing and unwatered, with mana for one watering
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        g.blooms.retain(|b| b.pot == 0);
        g.blooms.iter_mut().for_each(|b| b.seen = true);
        g.mana[GREEN as usize] = coven_meta::garden::WATER_COST;
        let run = |g: &mut Garden, start: usize| {
            let kind = picks(g, start).unwrap();
            let counts: Vec<bool> = (0..3).map(|i| sweep_counts(g, i, kind)).collect();
            let over = |p: Vec2| (p.x >= 0.0).then(|| (p.x / 100.0) as usize).filter(|&i| counts.get(i) == Some(&true));
            let mut slot = sweep::Sweep::start(vec2(start as f32 * 100.0 + 50.0, 0.0), 100.0, over).unwrap();
            slot.feed(vec2(if start == 0 { 290.0 } else { 10.0 }, 0.0), over).into_iter().map(|i| (i, sweep_pick(g, i, kind))).collect::<Vec<_>>()
        };
        // a harvest sweep from the bloom across the growing plants waters none of them and keeps the mana
        assert_eq!(run(&mut g.clone(), 0), vec![(0, Some(Some(Bud::Plant(Species::Kale))))]);
        // a water sweep from plot 1 back over the bloom waters only plot 1, leaving the bloom
        let mut w = g.clone();
        assert_eq!(picks(&w, 1), Some(Picks::Water));
        assert_eq!(run(&mut w, 1), vec![(1, Some(None))]);
        assert!(w.bloom_in(0).is_some() && w.mana[GREEN as usize] == 0);
        // with no green mana left, a growing locket starts no sweep: a press only selects
        assert_eq!(picks(&w, 2), None);
    }

    #[test]
    fn the_hero_tap_fires_the_same_action_as_the_plate() {
        let _serial = crate::ui::local::serial();
        let mut save = Save { garden: Garden { pots: vec![None, Some(Bud::Plant(Species::Kale)), Some(Bud::Plant(Species::Corn))], ..Default::default() }, ..Default::default() };
        save.garden.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        save.garden.pots[1] = Some(Bud::Plant(Species::Kale));
        save.garden.blooms.retain(|b| b.pot != 1);
        save.garden.blooms.iter_mut().for_each(|b| b.seen = true);
        // the plate's label and the hero's tap both come from `act`, so an empty plot, a growing one and a bloom agree
        assert_eq!((act(&save.garden, 0), act(&save.garden, 1), act(&save.garden, 2)), (Act::Plant, Act::Focus, Act::Harvest));
        assert_eq!(perform(&mut save, 0, Act::Plant, 0.0), None, "the tray is already there: no PotSheet screen (#656)");
        assert_eq!(perform(&mut save, 1, Act::Focus, 0.0), Some(Event::OpenFocus));
        save.garden.blooms[0].shimmer = true;
        assert_eq!(act(&save.garden, 2), Act::Look);
        assert_eq!(perform(&mut save, 2, Act::Look, 0.0), None, "the keep tray under the plot is the answer");
        save.garden.blooms[0].shimmer = false;
        assert_eq!(perform(&mut save, 2, Act::Harvest, 0.0), None);
        assert!(save.garden.pots[2].is_none() && MOMENT.get().is_some(), "a harvest empties the pot and starts the moment");
    }

    #[test]
    fn a_swish_needs_no_aim_and_a_drop_on_a_locket_aims() {
        let _serial = crate::ui::local::serial();
        // plots 0 and 2 empty, plot 2 picked
        let empty = [true, false, true];
        // let go anywhere off the soil, or a tap, plants in the picked plot
        assert_eq!(toss(None, &empty, 2), Toss::Plant(2));
        // let go over another empty plot's locket, it plants there; over a growing one it still goes to the pick
        assert_eq!(toss(Some(0), &empty, 2), Toss::Plant(0));
        assert_eq!(toss(Some(1), &empty, 2), Toss::Plant(2));
        // nowhere empty to go: it floats home
        assert_eq!(toss(None, &[false, false], 1), Toss::Home);
    }

    #[test]
    fn planting_fills_the_plot_named_not_the_first_empty_one() {
        let _serial = crate::ui::local::serial();
        let mut save = Save { garden: Garden { pots: vec![None, Some(Bud::Plant(Species::Kale)), None], seeds: vec![Species::Corn], ..Default::default() }, ..Default::default() };
        save.garden.mana[GREEN as usize] = 10;
        assert!(plant_in(&mut save, 2, Species::Corn));
        assert_eq!((save.garden.pots[0], save.garden.pots[2], PICK.get()), (None, Some(Bud::Plant(Species::Corn)), 2));
    }

    #[test]
    fn win_s_plant_locket_opens_an_empty_plot_with_its_seed_first() {
        let _serial = crate::ui::local::serial();
        let save = Save { garden: Garden { pots: vec![Some(Bud::Plant(Species::Kale)), None], seeds: vec![Species::Kale, Species::Corn, Species::Corn], ..Default::default() }, ..Default::default() };
        PICK.set(0);
        plant_next(&save.garden, Some(Species::Corn));
        assert_eq!(PICK.get(), 1, "the growing plot is left for an empty one");
        let tray = tray_seeds(&save);
        assert_eq!(tray.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(), [(Species::Corn, 2), (Species::Kale, 1)], "one packet per seed, the asked one first");
        LEAD.set(None);
    }

    #[test]
    fn the_tray_orders_wish_then_recipe_then_the_rest() {
        let _serial = crate::ui::local::serial();
        let mut save = Save { garden: Garden { seeds: vec![Species::Kale, Species::Pumpkin, Species::Corn], ..Default::default() }, ..Default::default() };
        save.kitchen.book = vec![coven_meta::kitchen::Dish::PumpkinSoup];
        save.want = Some(Species::Corn);
        LEAD.set(None);
        let flags = |s: &Save| tray_seeds(s).iter().map(|e| (e.0, e.2, e.3)).collect::<Vec<_>>();
        assert_eq!(flags(&save), [(Species::Corn, true, false), (Species::Pumpkin, false, true), (Species::Kale, false, false)]);
        // a pumpkin already in the pantry is not missing
        save.garden.food.push(Species::Pumpkin);
        assert_eq!(flags(&save)[2], (Species::Pumpkin, false, false));
    }

    #[test]
    fn names_are_lowercase() {
        let _serial = crate::ui::local::serial();
        assert_eq!(bud_name(Bud::Plant(Species::BokChoy)), "bok choy");
    }
}
