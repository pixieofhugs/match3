//! "Garden" (#408): every garden activity in one place, on the shape the places share (`place`). One wide cloud isle
//! in a night garden holds every plot (#1252); the plate sends growing plots to focus, and any empty plot shows the
//! seed tray instead (#656); the herbarium and the pantry sit bottom right. Taps and sweeps along the bed harvest
//! straight into the pantry.
use crate::frame::Kit;
use crate::dev::dev;
use crate::ui::motion;
use super::place::{self, ease, pop, PlaceClock};
use crate::ui::state::NEVER;
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use crate::ui::plant_fx::{watering_drop, IMPACT, WATER_END};
use coven_meta::garden::{Bud, Category, Garden, Species, BLOOM_MIN, GREEN};
use coven_meta::Save;
use super::sweep::{self, Sweep};
use std::f32::consts::PI;

/// One pick travels on its own so the next plant can be picked at once.
const LIFT: f32 = 0.18;
const PICK_FLIGHT: f32 = 0.62;
const RECEIPT: f32 = 0.78;

#[derive(Clone, Copy)]
pub(super) struct PickedCrop {
    time: f64,
    bud: Bud,
    from: Vec2,
    height: f32, // bloom height at the source, in mock pixels
    quick_picks: usize,
    sounded: bool,
    /// The pop sound, played as the crop lifts (a sweep's crops lift 0.08 s apart, #1252).
    pop: Option<&'static str>,
}

/// How long after the one before a crop lifts, so a sweep's crops fly one after another.
const CROP_GAP: f64 = 0.08;

/// The Garden's screen state, owned by main and handed in each frame (#1107).
pub struct GardenUi {
    /// The plot whose keep tray shows (a shimmer bloom waiting for its choice), and that "come and see" opened on.
    pick: usize,
    clock: PlaceClock,
    crops: Vec<PickedCrop>,
    /// The finger's sweep along the bed, from its press to its release.
    sweep: Option<Sweep>,
    /// What the bed sweep running does, fixed by the plot it started on (#719).
    picks: Picks,
    /// Plots just watered by a sweep, for their "+5 min": (when, plot).
    watered: Vec<(f64, usize)>,
    /// When a plot was last tapped (it presses down for 80 ms) and when it last had nothing to do (it wiggles), with its plot.
    pressed: (f64, usize),
    wiggled: (f64, usize),
    /// Seeds just planted, flying into the soil and then puffing.
    planted: Vec<Planted>,
    /// The seed another screen asked to plant, first in the tray until one is planted.
    lead: Option<Species>,
}

impl Default for GardenUi {
    fn default() -> Self {
        Self { pick: 0, clock: PlaceClock::new(), crops: Vec::new(), sweep: None, picks: Picks::Harvest, watered: Vec::new(), pressed: (NEVER, 0), wiggled: (NEVER, 0), planted: Vec::new(), lead: None }
    }
}

impl GardenUi {
    /// Planting asked for from another screen (Win's "plant <crop>", the wish card, an empty plot): the tray shows
    /// whenever a plot is empty, with `seed` first in it.
    pub fn plant_next(&mut self, seed: Option<Species>) {
        self.lead = seed;
    }

    /// "Come and see": the Garden opens on plot `pot`, or on the first unseen bloom when none is asked for. That plot
    /// (`pick`) shows its keep tray if it is a shimmer bloom, and its ripe glow burns brighter.
    pub fn show(&mut self, g: &Garden, pot: Option<usize>) {
        if let Some(i) = pot.or_else(|| first_look(g)) {
            self.pick = i;
        }
    }

    /// The Garden is opening: its lockets bloom in and its plant pops in from now.
    pub fn open(&mut self) {
        self.sweep = None;
        self.clock.open(None);
    }

    /// Desktop testing: picks plot 0 and holds its flight `t` seconds in, to shoot it.
    pub fn pin_moment(&mut self, g: &mut Garden, t: f32) {
        if let Some(bud) = g.harvest(0) {
            PickedCrop::record(&mut self.crops, bud, Mock::new().p(195.0, 360.0), 150.0);
            self.clock.pin(t);
        }
    }

    /// Whether the Garden is mid sweep or a crop is still flying, so a due card waits for it (#719).
    pub fn busy(&self) -> bool {
        self.sweep.is_some() || !self.crops.is_empty()
    }
}

/// The plot "come and see" opens on: the first unseen bloom, else the first bloom.
fn first_look(g: &Garden) -> Option<usize> {
    g.blooms.iter().find(|b| !b.seen).or(g.blooms.first()).map(|b| b.pot)
}

/// Closing a sheet returns to the screen that opened it (`from.last()`); the Garden's own back returns to the Pause, BankEmpty, Feed or Kitchen that opened it, the Kitchen's to the Barn.
pub fn back_to(from: &[Screen], mode: Screen, to: Screen) -> Screen {
    use Screen::*;
    match (mode, to, from.last().copied()) {
        (Herbarium | FocusSetup, Main, Some(p)) | (Feed | Wardrobe | MothCart, Isle, Some(p)) => p,
        (GardenPlace, Isle, Some(p @ (Pause | BankEmpty | Feed | KitchenPlace))) => p,
        (LevelStart, Main, Some(KitchenPlace)) => KitchenPlace,
        (KitchenPlace, Isle, Some(BarnPlace)) => BarnPlace,
        (Research, Isle, Some(FocusDone)) => FocusDone, // the "bright idea!" charm (#1331)
        (BarnPlace, Isle, Some(Research)) => Research, // a home opened from a finished blueprint
        (BodyCharms, Settings, Some(FocusSetup)) => FocusSetup, // the break list's "new" (#1097)
        (BodyCharms, Settings, Some(Charms)) | (Charms, Main, Some(Settings | FocusDone)) => from.last().copied().unwrap_or(to), // "add a charm"; Settings' charms; the offer's card (#1466)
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
        (_, Herbarium) => place,
        (Main, Wardrobe | MothCart) => true, // her tap on Main (#1347)
        (_, Feed) => place || matches!(mode, Main | Isle), // Back from Feed goes to the Isle unless Main or a place opened it (#1303)
        (GardenPlace | BarnPlace | BankEmpty, FocusSetup) | (FocusDone, Research) | (Pause | BankEmpty, GardenPlace) | (BarnPlace, KitchenPlace) | (Research, BarnPlace) | (FocusSetup, BodyCharms) | (Settings | FocusDone, Charms) | (Charms, BodyCharms) => true,
        (Feed, GardenPlace) => !s.contains(&Feed), // Garden opened from Feed backs to it, but never loops
        (KitchenPlace, GardenPlace) => !s.contains(&KitchenPlace), // the bare pantry's "to the garden" (#1276), same rule
        (KitchenPlace, LevelStart | FocusSetup) => true,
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

/// The first harvest (or Caves pick) of a crop teaches a recipe (#866): its reveal waits for the crops to land.
pub(super) fn teach(save: &mut Save, bud: Bud) {
    if let Bud::Plant(s) = bud {
        if let Some(d) = save.reveal_harvest(s) {
            super::recipe_reveal::push(s, d);
        }
    }
}

/// Picks plot `i` into the pantry and sends its crop flying from `from`; the bed, portrait, sweep and keep tray share it.
fn harvest(ui: &mut GardenUi, save: &mut Save, store: &Store, i: usize, from: Vec2, height: f32) -> bool {
    let shimmer = needs_look(&save.garden, i);
    let Some(bud) = save.garden.harvest(i) else { return false };
    teach(save, bud);
    crate::log::log("harvest", &format!("shimmer={0} kept=0 revealed={0}", shimmer as u8));
    store.write(save);
    crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
    let v = &mut ui.crops;
    PickedCrop::record(v, bud, from, height);
    // shortcut: only pop-1 (A) and pop-2 (B) are in key; swap in a rising E F# A B E' set once the sound agent makes it
    let pop = if rare(bud) { "bloom-reveal" } else if v.len() > 1 { "pop-2" } else { "pop-1" };
    PickedCrop::pop_last(v, pop);
    true
}

/// Marks every bloom seen, once the Garden shows the bed; true when that changed the save.
fn see(g: &mut Garden) -> bool {
    g.blooms.iter_mut().fold(false, |w, b| !std::mem::replace(&mut b.seen, true) | w)
}

/// Which tray shows under the bed: (seed tray, keep tray). They share one shelf and one swish, so the keep
/// tray for a picked shimmer wins and the seed tray waits.
fn trays(g: &Garden, pick: usize) -> (bool, bool) {
    let keep = needs_look(g, pick);
    (!keep && g.pots.iter().any(Option::is_none), keep)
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

/// What a plot needs, in words: the hold card's line and the why-not toast's.
fn line(g: &Garden, i: usize, p: &Plot) -> String {
    match (p.bud, g.minutes_left(i)) {
        (None, _) => "plant here".into(),
        (Some(_), Some(left)) => format!("{left} focused min to bloom"),
        (Some(_), None) => "tap or sweep to harvest".into(),
    }
}

/// The held plot describes the plant currently growing there.
fn plot_card(g: &Garden, i: usize, p: &Plot) -> String {
    let mut card = format!("{}: {} ✨", p.bud.map_or_else(|| "empty plot".into(), bud_name), line(g, i, p));
    if matches!(p.bud, Some(Bud::Plant(_))) && g.minutes_left(i).is_some() && place::loved(g.loved_day.get(i).copied().unwrap_or(0)) {
        card += " · loved today ♡";
    }
    card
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

const ROW_LIFT: f32 = 70.0;
/// A plot's tap and sweep box around its foot, in mock px: the plant standing on it.
const PLOT: [f32; 4] = [-40.0, -110.0, 80.0, 124.0];

/// The soil's ellipse for `rows` rows round a front row at `foot`, dark lip and all, as (middle, half-width, half-height):
/// the hero's SOIL_DEEP, inside the grass and below the fence (#1367).
fn soil(foot: Vec2, rows: usize, m: f32) -> (Vec2, f32, f32) {
    let back = ROW_LIFT * m * (rows - 1) as f32;
    (foot - vec2(0.0, back / 2.0), 114.0 * m, 17.0 * m + back / 2.0)
}

/// A plot's soil mound (`soil_mound`) is `MOUND` mock px from its middle to its side at full size.
const MOUND: f32 = 24.0;

/// The bed's plots (`place::rows`: plots up to 80 mock px apart, rows `ROW_LIFT` apart). A row narrows round the bed's
/// middle until its end plots stand on the soil at their row's depth: the back rows are shallower in perspective (#1342).
fn bed_plots(n: usize, bed: Vec2, m: f32) -> Vec<(Vec2, f32)> {
    let mut spots = place::rows(n, bed, m, 80.0, ROW_LIFT);
    let (mid, hw, hh) = soil(bed, n.div_ceil(3).clamp(1, 3), m);
    let room = |(c, sc): (Vec2, f32)| {
        let dy = ((c.y - mid.y) / hh).abs().min(1.0);
        hw * (1.0 - dy * dy).sqrt() - MOUND * sc * m
    };
    let mut ys: Vec<f32> = spots.iter().map(|s| s.0.y).collect();
    ys.dedup();
    for y in ys {
        let row: Vec<usize> = (0..spots.len()).filter(|&i| spots[i].0.y == y).collect();
        let mid = row.iter().map(|&i| spots[i].0.x).sum::<f32>() / row.len() as f32; // narrowing about it keeps the rows' middles where they were
        let fit = row.iter().map(|&i| ((room(spots[i]) - (mid - bed.x).abs()) / (spots[i].0.x - mid).abs().max(0.01)).clamp(0.0, 1.0)).fold(1.0, f32::min);
        for i in row {
            spots[i].0.x = mid + (spots[i].0.x - mid) * fit;
        }
    }
    spots
}

fn plot_box(spot: (Vec2, f32), m: f32) -> Rect {
    place::spot_box(spot, m, PLOT)
}

/// The plot a sweep finds under `p`: a press starts one only on a plot that `counts`; once `started`, every plot is
/// found, so a plot that stops counting mid-press (ripening, say) is still the press's home and a rub stays a rub (#1250).
fn sweep_over(spots: &[(Vec2, f32)], p: Vec2, m: f32, started: bool, counts: &[bool]) -> Option<usize> {
    plot_at(spots, p, m).filter(|&i| started || counts[i])
}

/// The front-most plot whose box holds `p`.
fn plot_at(spots: &[(Vec2, f32)], p: Vec2, m: f32) -> Option<usize> {
    // a front plant's head is cut off at the back row's foot only where a back plant stands behind it (#1275)
    (0..spots.len()).rev().find(|&i| {
        let cut = spots.iter().any(|&s| s.0.y < spots[i].0.y && p.y < s.0.y && (plot_box(s, m).x..=plot_box(s, m).right()).contains(&p.x));
        !cut && plot_box(spots[i], m).contains(p)
    })
}

pub fn draw(kit: &Kit, ui: &mut GardenUi, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, art, .. } = *kit;
    if !save.garden.visited {
        save.garden.visited = true;
        store.write(save);
    }

    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = ui.clock.elapsed();
    let level = save.progress.level();
    let n = save.garden.pots.len();
    // a reveal waits for the sweep and the crops' landing, then holds the screen till a tap
    let revealing = super::recipe_reveal::showing() && !ui.busy();
    let idle = !revealing;
    let pick = ui.pick.min(n.saturating_sub(1));
    let mut ev = None;
    if see(&mut save.garden) {
        store.write(save); // the bed shows every plot, and showing a bloom is seeing it (#1124)
    }

    // parts (#357): the header, the hero, the sleeping plot, the plate and the lockets under it
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let green = save.garden.mana[GREEN as usize];
    if header(jw, &k, "the garden", true, Some((GREEN, green))) {
        ev = Some(Event::Back);
    }

    let big = k.r(52.0, 100.0, 286.0, 470.0);
    stage::part(1, k.r(40.0, 92.0, 310.0, 520.0));
    let bed = vec2(big.center().x, big.bottom() - 110.0 * m);
    let spots = bed_plots(n, bed, m);
    let target = Rect::new(bed.x - 130.0 * m, bed.y - 170.0 * m, 260.0 * m, 200.0 * m);
    // a seed still flying in leaves its plot looking empty: the sprout waits for the dive
    let flying = in_flight(ui, save.sounds[2]);
    let plot_now = |g: &Garden, i: usize| if flying.contains(&i) { Plot { bud: None, bloomed: false, frac: 0.0 } } else { plot(g, i) };
    let views: Vec<View> = (0..n)
        .map(|i| {
            let p = plot_now(&save.garden, i);
            View {
                i,
                at: spots[i].0,
                sc: spots[i].1,
                bud: p.bud,
                bloomed: p.bloomed,
                stage: p.stage(),
                planting: ui.planted.iter().find(|q| q.pot == i).map(|q| age(q.t) as f32),
                watered: ui.watered.iter().rev().find(|(_, j)| *j == i).map(|(at, _)| (get_time() - at) as f32),
            }
        })
        .collect();
    hero(ui, kit, &k, big, &views, e, now);
    // a ripe plot glows; the one "come and see" opened on glows more, and a new bloom wears a gold sticker (#592)
    let body = |i: usize| spots[i].0 - vec2(0.0, 45.0 * spots[i].1 * m);
    for v in views.iter().filter(|v| v.bloomed) {
        let (c, r) = (body(v.i), 40.0 * v.sc * m);
        jw.glow(c, r * 1.4, fade(GLOW_GOLD, if v.i == pick && n > 1 { 0.5 } else { 0.22 }));
        if let Some(b) = save.garden.bloom_in(v.i) {
            if b.shimmer || v.bud.is_some_and(rare) {
                shimmer(jw, c, r, now);
            }
            if b.new || !b.seen {
                let st = c + vec2(-r * 0.9, -r * 1.1);
                jw.glow(st, 16.0 * m, fade(GLOW_GOLD, 0.6));
                jewel::sparkle(st, 15.0 * m * (0.92 + 0.08 * (now * 2.4).sin()), 0.2, STAR_GOLD);
            }
        }
    }
    // a pet's hearts rise from the middle of the plant as it is drawn at its stage, a sprout lower than a bloom
    let heart_at = |i: usize| {
        let (v, h) = (&views[i], 90.0 * spots[i].1 * m);
        let drawn = v.bud.and_then(|b| super::cup::art_of(art, b).map(|(set, j)| set.size_of(j, v.stage, super::cup::bloom_h_fit(art, b, h, 88.0 * spots[i].1 * m)).y));
        spots[i].0 - vec2(0.0, drawn.unwrap_or(h) / 2.0)
    };
    let crop_from = |i: usize| (body(i), 80.0 * spots[i].1);
    if idle {
        // a slow rub on a plot pets it (#1250): hearts, a squash, a thirsty plant is watered, and its shimmer roll is doubled today
        if let Some(i) = place::rub(pointer(), sweep::finger_down(), ui.sweep.as_ref().is_some_and(Sweep::sweeping), 80.0 * m, |p| plot_at(&spots, p, m)) {
            ui.sweep = None; // a rub is no sweep
            let loved = save.garden.pet(i, place::today());
            let watered = save.garden.water(i);
            if watered {
                crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
                sfx::play("pour-mana");
                ui.watered.push((get_time(), i));
            }
            place::pet(i, heart_at(i), save.sounds[2]);
            sfx::play(sfx::PET_PLANT);
            if loved | watered {
                store.write(save);
            }
        }
        // a tap acts on the plot (a hold shows its card, #619); the sweep below harvests or waters along the bed
        let under = plot_at(&spots, crate::ui::control::press_origin().unwrap_or_else(pointer), m);
        if let Some(i) = under {
            let card = plot_card(&save.garden, i, &plot_now(&save.garden, i));
            if crate::ui::control::tap_or_hold(plot_box(spots[i], m), None, Some(&card)).tapped && !place::petted() {
                ui.pressed = (get_time(), i);
                match act(&save.garden, i) {
                    Act::Focus => {
                        ui.wiggled = (get_time(), i); // nothing to do but wait: show how long
                        why_not(&card);
                    }
                    Act::Harvest => {
                        let (from, h) = crop_from(i);
                        harvest(ui, save, store, i, from, h);
                    }
                    Act::Look => ui.pick = i, // a shimmer bloom: its keep tray shows
                    Act::Plant => {} // the seed tray under the bed is the answer (#656)
                }
            }
        }
    }

    // the sleeping plot, napping under the bed
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let sleeping = coven_meta::xp::next_pot_level(level);
    let cell = 80.0 * m;
    let mut sweep = ui.sweep.take();
    let press = idle && crate::pressed();
    if sweep.is_none() && press {
        ui.picks = plot_at(&spots, pointer(), m).and_then(|i| picks(&save.garden, i)).unwrap_or(Picks::Harvest);
    }
    let kind = ui.picks;
    let counts: Vec<bool> = (0..n).map(|i| sweep_counts(&save.garden, i, kind)).collect();
    let started = sweep.is_some();
    let over = |p: Vec2| sweep_over(&spots, p, m, started, &counts);
    let f = {
        sweep::drive(&mut sweep, press, pointer(), sweep::finger_down(), cell, over, |i| {
            if !counts[i] {
                return true; // crossed, but nothing to do there
            }
            if kind == Picks::Look {
                ui.pick = i; // the sweep began on a bloom that needs a look: its keep tray shows
                if !save.swiped {
                    save.swiped = true; // no lift frame follows, so the ghost hint would replay
                    store.write(save);
                }
                return false;
            }
            match kind {
                Picks::Harvest => {
                    let (from, h) = crop_from(i);
                    harvest(ui, save, store, i, from, h);
                }
                Picks::Water if save.garden.water(i) => {
                    crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
                    sfx::play("pour-mana");
                    ui.watered.push((get_time(), i));
                    store.write(save);
                }
                _ => {}
            }
            true
        })
    };
    if f.began {
        ui.watered.clear();
    }
    if f.lifted == Some(true) {
        let n = ui.watered.len();
        if n > 0 {
            crate::log::log("rush", &format!("n={n} via=sweep"));
        }
    }
    if f.lifted == Some(true) && !save.swiped {
        save.swiped = true;
        store.write(save); // the hint must not replay if she is killed before some later write
    }
    ui.sweep = sweep;
    place::hearts(m);
    place::first_tap(ui.clock.open, spots.iter().map(|&(c, sc)| (c - vec2(0.0, 40.0 * sc * m), 40.0 * sc * m)), m);
    if let (Some(lv), grow) = (sleeping, pop(e, 0.55, 0.35)) {
        if grow > 0.0 {
            place::sleeping(jw, k.p(195.0, 630.0), 22.0 * m * grow, &format!("level {lv}"), true, &format!("this plot is napping till level {lv} \u{2728}"), m);
        }
    }

    if idle && !f.active && intro_shows(save, ui.lead) {
        intro(kit, &k, save, ui.lead, &spots, e);
    }
    if !save.swiped && idle && !f.active {
        let ripe: Vec<Vec2> = (0..n).filter(|&i| sweepable(&save.garden, i) || needs_look(&save.garden, i)).map(body).collect();
        place::ghost(jw, &ripe, e, m, now); // teaches the sweep, the only way to harvest by finger (#768)
    }
    // the plate, the herbarium and the pantry; while any plot is empty the seed tray sits there instead (#656)
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    let (tray, keep) = trays(&save.garden, pick);
    let (tray, keep) = (idle && tray, idle && keep);
    if tray {
        ev = seed_tray(kit, ui, save, &k, &spots, target, e).or(ev);
    }
    if keep {
        keep_tray(kit, ui, save, &k, target, pick, e);
    }
    let growing = views.iter().any(|v| v.bud.is_some() && !v.bloomed);
    if let (true, Some(label), false) = (growing, Act::Focus.label(), tray || keep) {
        if place::plate_w(jw, &k, label, Gem::VIOLET, e, 206.0, State::Normal) {
            ev = Some(Event::OpenFocus); // only a growing plot has plate words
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
        let pinned = ui.clock.pinned;
        if draw_harvests(&mut ui.crops, jw, art, pantry, coven_meta::wake::woken(save, coven_meta::wake::Wake::Table).then_some(save.garden.food.len()), pinned, m) {
            ev = Some(Event::OpenFeed);
        }
    }
    for (at, i) in ui.watered.clone() {
        let u = (get_time() - at) as f32 / 0.9;
        if (0.0..1.0).contains(&u) {
            text(Style::Body.px(15.0 * m).tint(fade(BUTTER, 1.0 - u * u)), &format!("+{} min", coven_meta::garden::WATER_MIN), body(i) + vec2(0.0, -(34.0 + 26.0 * ease(u)) * m), 0.5);
        }
    }
    planted_puffs(ui, jw, art, &spots, m);
    if revealing {
        super::recipe_reveal::draw(jw, &k, art, pantry);
        return None;
    }
    ev
}

impl PickedCrop {
    /// Sets the sound the crop just recorded plays as it lifts.
    pub(super) fn pop_last(crops: &mut [Self], sound: &'static str) {
        if let Some(c) = crops.last_mut() {
            c.pop = Some(sound);
        }
    }

    pub(super) fn record(crops: &mut Vec<Self>, bud: Bud, from: Vec2, height: f32) {
        let time = crops.last().map_or(get_time(), |c| get_time().max(c.time + CROP_GAP));
        let previous = crops.last().filter(|c| time - c.time <= 0.48 && matches!(c.bud, Bud::Plant(_)));
        let quick_picks = previous.map_or(1, |c| c.quick_picks + 1);
        crops.push(Self { time, bud, from, height, quick_picks, sounded: false, pop: None });
    }

    /// Lift straight out of the ground, hang for a beat, then swing into the pantry.
    fn pose(&self, t: f32, pantry: Vec2, m: f32) -> (Vec2, f32) {
        let up = 1.0 - (1.0 - (t / LIFT).clamp(0.0, 1.0)).powi(3);
        let travel = ease((t - LIFT) / (PICK_FLIGHT - LIFT));
        let crest = self.from - vec2(0.0, 54.0 * m * up);
        let centre = crest.lerp(pantry, travel) - vec2(0.0, 52.0 * m * (PI * travel).sin());
        let lifted_h = self.height + (68.0 - self.height) * up;
        (centre, (lifted_h + (19.0 - lifted_h) * travel) * m)
    }

    fn draw(&self, art: [&Plants; 3], jw: &Jewels, t: f32, pantry: Vec2, m: f32) {
        let colour = harvest_colour(self.bud);
        let ground = self.from + vec2(0.0, self.height * 0.40 * m);
        if t < 0.28 {
            crate::ui::plant_fx::soil_puff(jw, ground, t / 0.28, 0.72, m);
        }
        let (p, h) = self.pose(t, pantry, m);
        if rare(self.bud) {
            shimmer(jw, p, h * 0.6, t); // the rare reveal (#1090) rides with the crop
        }
        let tail = std::array::from_fn::<_, 5, _>(|i| self.pose((t - (4 - i) as f32 * 0.016).max(0.0), pantry, m).0);
        crate::ui::light::light(&tail, 1.0, colour, (PI * t / PICK_FLIGHT).sin() * 0.65, m);
        self.picture(art, p, h);
    }

    fn picture(&self, art: [&Plants; 3], p: Vec2, h: f32) {
        if super::cup::art_of(art, self.bud).is_some() {
            let h = super::cup::bloom_h_fit(art, self.bud, h, 1.45 * h);
            grown(art, self.bud, Stage::Bloom, p + vec2(0.0, h * 0.40), h);
        } else {
            produce(p, h * 0.72, 1.0, 0.0, harvest_colour(self.bud));
        }
    }
}

/// Food still in the air, and the latest landed crop with its seconds since landing.
fn pantry_arrivals(crops: &[PickedCrop], since_landing: impl Fn(&PickedCrop) -> f32) -> (usize, Option<(f32, &PickedCrop)>) {
    let mut pending = 0;
    let mut receipt = None;
    for crop in crops.iter().filter(|c| matches!(c.bud, Bud::Plant(_))) {
        let since = since_landing(crop);
        if since < 0.0 {
            pending += 1;
        } else {
            receipt = Some((since, crop));
        }
    }
    (pending, receipt)
}

/// The pantry locket (none while `food` is None) with the crops flying into it: arrivals share one "+n" tally, and each enters the count on its own landing.
pub(super) fn draw_harvests(crops: &mut Vec<PickedCrop>, jw: &Jewels, art: [&Plants; 3], pantry: Vec2, food: Option<usize>, pinned: Option<f32>, m: f32) -> bool {
    let time = get_time();
    let age = |c: &PickedCrop| pinned.unwrap_or((time - c.time) as f32);
    // no pantry yet (no Table): the crops settle where they were picked, as under reduced motion, with no landing sound
    let calm = motion::reduced() || food.is_none();
    let duration = if calm { 0.0 } else { PICK_FLIGHT };
    crops.retain(|c| age(c) < duration + RECEIPT);
    // one quiet landing closes a handful; a late frame after leaving the Garden stays silent
    if let Some(last) = crops.last_mut() {
        let since = age(last) - duration;
        if !last.sounded && since >= 0.0 {
            last.sounded = true;
            if !calm && pinned.is_none() && since < 0.12 {
                sfx::play("land");
            }
        }
    }
    for c in crops.iter_mut().filter(|c| age(c) >= 0.0) {
        if let Some(s) = c.pop.take().filter(|_| pinned.is_none()) {
            sfx::play(s);
        }
    }
    let (pending, receipt) = pantry_arrivals(crops, |c| age(c) - duration);
    let pulse = receipt.filter(|_| !calm).map(|(since, _)| (since, false));
    // the pantry opens the tea table, so it stays hidden until the table wakes (#1441)
    let tapped = food.is_some_and(|food| place::pantry_locket(jw, pantry, food.saturating_sub(pending) as u32, pulse.as_slice(), m, time as f32, &|c, w| {
        if let Some((_, crop)) = receipt {
            crop.picture(art, c, w * 1.85);
        } else {
            produce(c, w * 1.1, 1.0, 0.0, GEMS[1]);
        }
    }));
    for crop in crops.iter() {
        let t = age(crop);
        if t < 0.0 {
            continue; // not lifted yet
        }
        if calm {
            jw.glow(crop.from, 56.0 * m, fade(harvest_colour(crop.bud), 0.7 * (1.0 - ease(t / 0.28))));
            if rare(crop.bud) {
                shimmer(jw, crop.from, 40.0 * m, 0.0); // a still shimmer, as the old reveal drew
            }
        } else if t < PICK_FLIGHT {
            crop.draw(art, jw, t, pantry, m);
        }
    }
    if let Some((since, crop)) = receipt {
        let alpha = 1.0 - ease((since - 0.48) / (RECEIPT - 0.48));
        let kick = if calm { 0.0 } else { (1.0 - ease(since / 0.18)) * 4.0 };
        text(Style::Body.px((25.0 + kick) * m).tint(fade(BUTTER, alpha)), &format!("+{}", crop.quick_picks), pantry - vec2(0.0, 37.0 + kick) * m, 0.5);
    }
    tapped
}

/// One plot as the hero draws it: where it stands, what grows, and its seed's fall or watering in progress (seconds in).
struct View {
    i: usize,
    at: Vec2,
    sc: f32,
    bud: Option<Bud>,
    bloomed: bool,
    stage: Stage,
    planting: Option<f32>,
    watered: Option<f32>,
}

/// Only the lit crescent covers the sky, so the halo continues between its tips.
pub(super) fn garden_moon(jw: &Jewels, moon: Vec2, m: f32) {
    let radius = 15.0 * m;
    jw.glow(moon + vec2(-0.16, 0.12) * radius, 45.0 * m, fade(CREAM, 0.42));
    // Intersections of the moon and its offset circular cutout, in coordinates along the offset.
    let offset = vec2(7.0, -5.0) * m;
    let cut = 13.5 * m;
    let distance = offset.length();
    let tip = (radius * radius - cut * cut + distance * distance) / (2.0 * distance);
    let axis = offset / distance;
    let start = (tip / radius).acos();
    let cut_start = ((tip - distance) / cut).acos();
    let mut vertices = Vec::with_capacity(50);
    let mut indices = Vec::with_capacity(144);
    for i in 0..=24u16 {
        let u = i as f32 / 24.0;
        let arc = |a| axis.rotate(Vec2::from_angle(a + (TAU - 2.0 * a) * u));
        let outer = moon + arc(start) * radius;
        let inner = moon + offset + arc(cut_start) * cut;
        vertices.push(Vertex::new(outer.x, outer.y, 0.0, 0.0, 0.0, CREAM));
        vertices.push(Vertex::new(inner.x, inner.y, 0.0, 0.0, 0.0, MOON_FACE));
        if i < 24 {
            let j = 2 * i;
            indices.extend([j, j + 1, j + 2, j + 1, j + 3, j + 2]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// The hero: a night garden inside the arch. Sky, the far isles with the castle, the wide cloud-isle bed with its little
/// fence, every plot's plant, fireflies and the rain cloud. Only the plants, the cloud and the fireflies move.
fn hero(ui: &GardenUi, kit: &Kit, k: &Mock, r: Rect, views: &[View], e: f32, now: f32) {
    let Kit { jw, bee, art, .. } = *kit;
    let m = k.m;
    let pts = lancet_pts(r);
    let foot = vec2(r.center().x, r.bottom() - 110.0 * m);
    let rows = views.len().div_ceil(3).clamp(1, 3);
    let back = ROW_LIFT * m * (rows - 1) as f32; // how far the back row stands behind the front
    let bed = foot - vec2(0.0, back / 2.0); // the isle's middle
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
    garden_moon(jw, moon, m);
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
    let puffs = puffs.map(|(dx, dy, rr)| (dx * 1.25, dy + back / (2.0 * m), rr));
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
    let rim = bed.y - back / 2.0; // the back rim of the soil
    for i in 0..10 {
        let x = bed.x + (-117.0 + 26.0 * i as f32) * m;
        let h = (22.0 + 4.0 * ((i as f32 - 4.5).abs() / 4.5)) * m;
        let y = rim - 8.0 * m - (1.0 - ((i as f32 - 4.5) / 5.0).powi(2)) * 10.0 * m;
        draw_rectangle(x - 3.5 * m, y - h, 7.0 * m, h, PICKET);
        draw_triangle(vec2(x - 3.5 * m, y - h), vec2(x + 3.5 * m, y - h), vec2(x, y - h - 5.0 * m), PICKET);
        draw_line(x + 2.0 * m, y - h, x + 2.0 * m, y, 1.4 * m, PICKET_SHADE);
    }
    draw_line(bed.x - 120.0 * m, rim - 28.0 * m, bed.x + 120.0 * m, rim - 28.0 * m, 2.0 * m, PICKET_SHADE);
    // the grass rim, with tufts and little flowers
    let ry = back / 2.0;
    draw_ellipse(bed.x, bed.y + 9.0 * m, 136.0 * m, 30.0 * m + ry, 0.0, OUTLINE);
    draw_ellipse(bed.x, bed.y + 8.0 * m, 134.0 * m, 28.0 * m + ry, 0.0, GRASS_DEEP);
    draw_ellipse(bed.x, bed.y + 3.0 * m, 132.0 * m, 25.0 * m + ry, 0.0, GRASS);
    let (_, hw, hh) = soil(foot, rows, m);
    draw_ellipse(bed.x, bed.y, hw, hh, 0.0, SOIL_DEEP);
    draw_ellipse(bed.x, bed.y - 2.0 * m, 108.0 * m, 13.0 * m + ry, 0.0, SOIL);
    for i in 0..16 {
        let ang = i as f32 / 16.0 * TAU;
        let p = bed + vec2(ang.cos() * 124.0, 4.0 + ang.sin() * 22.0 + ry / m * ang.sin().max(0.0)) * m;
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
    // the plants, back row first: the gentlest breath, each popping in a beat after the one before
    let cc = vec2(r.center().x + 22.0 * m, r.y + 150.0 * m);
    let mut drops = false;
    for v in views {
        let (c, sc) = (v.at, v.sc);
        draw_ellipse(c.x, c.y, 36.0 * sc * m, 9.0 * sc * m, 0.0, SOIL_DEEP);
        draw_ellipse(c.x, c.y - m, 33.0 * sc * m, 7.0 * sc * m, 0.0, SOIL);
        let arrive = pop(e, 0.45 + 0.08 * v.i as f32, 0.45);
        let wu = ((get_time() - ui.wiggled.0) / 0.4) as f32;
        let wiggle = if ui.wiggled.1 == v.i && (0.0..1.0).contains(&wu) { (wu * TAU * 3.0).sin() * 5.0 * m * (1.0 - wu) } else { 0.0 };
        let press = if ui.pressed.1 == v.i && get_time() - ui.pressed.0 < 0.08 { 0.96 } else { 1.0 }; // a plot is a button (#701)
        let press = press * (1.0 - place::pet_squash(v.i)); // a pet squashes its plant
        // Hold on the planted seed for a beat before the rain starts.
        let drop_age = v.planting.map(|t| t - RAIN_START).or(v.watered).filter(|t| (0.0..WATER_END).contains(t));
        let spring = v.planting.map_or(1.0, |t| {
            let since_hit = t - RAIN_START - IMPACT;
            if motion::reduced() { ease(since_hit / 0.20) } else { pop(since_hit, 0.0, 0.38) }
        });
        let dip = if v.planting.is_none() && !motion::reduced() {
            drop_age.map_or(0.0, |t| {
                let u = ((t - IMPACT) / 0.24).clamp(0.0, 1.0);
                (u * std::f32::consts::PI).sin() * 0.12
            })
        } else { 0.0 };
        let base = c - vec2(-wiggle, m);
        let h = 90.0 * sc * m * press * (1.0 + (now * 1.4 + v.i as f32).sin() * 0.008) * arrive * spring * (1.0 - dip);
        match v.bud {
            Some(b) if h > 1.0 => grown(art, b, v.stage, base, super::cup::bloom_h_fit(art, b, h, 88.0 * sc * m)),
            Some(_) => {}
            None if v.planting.is_some() => {}
            None => {
                soil_mound(c + vec2(0.0, -2.0 * m), 24.0 * sc * m, m, now);
                jewel::sparkle(c + vec2(0.0, -26.0 * sc * m), 11.0 * sc * m * (0.7 + 0.3 * (now * 2.0).sin()), now * 20.0, fade(WHITE, 0.85));
            }
        }
        if let Some(t) = drop_age {
            drops = true;
            watering_drop(cc + vec2(-20.0, 28.0) * m, c + vec2(if v.planting.is_some() { 0.0 } else { 15.0 * sc }, -3.0) * m, t, m);
        }
    }
    // fireflies: little green-gold lights wandering round the plant, blinking
    for i in 0..10 {
        let f = i as f32;
        let p = vec2(
            r.center().x + (now * (0.21 + 0.03 * f) + f * 1.3).sin() * (90.0 + 40.0 * jewel::hash(150, i)) * m,
            bed.y - 90.0 * m + (now * (0.17 + 0.02 * f) + f * 2.1).cos() * (60.0 + 30.0 * jewel::hash(151, i)) * m,
        );
        let blink = ((now * 1.1 + jewel::hash(152, i) * 6.0).sin() * 0.5 + 0.5).powi(3);
        jw.glow(p, 12.0 * m, fade(FIREFLY_GLOW, 0.5 * blink));
        draw_circle(p.x, p.y, 1.8 * m, fade(FIREFLY, 0.3 + 0.7 * blink));
    }
    // the rain cloud keeps its spot over the whole bed: asleep over ripe or empty plots, raining while any plot grows
    let raining = views.iter().any(|v| v.planting.map_or(v.bud.is_some() && !v.bloomed, |t| t >= RAIN_START));
    if raining && !drops {
        for i in 0..18 {
            let u = (now * 0.9 + jewel::hash(160, i)) % 1.0;
            let x = r.center().x + (jewel::hash(161, i) - 0.5) * 230.0 * m;
            let y = cc.y + 20.0 * m + u * (foot.y - cc.y - 40.0 * m);
            draw_line(x, y, x - 1.5 * m, y + 7.0 * m, 1.6 * m, fade(DROPLET, 0.7 * (1.0 - u)));
        }
    }
    super::cup::rain_cloud(jw, cc, 0.85 * m, GEMS[GREEN as usize], raining, now);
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

/// A swish up is not aimed: once lifted, a let-go anywhere plants in the first empty plot (back row first, left to
/// right), unless it is over another empty plot (`over`). A tap plants in the first empty plot too.
fn toss(over: Option<usize>, empty: &[bool]) -> Toss {
    let open = |i: usize| empty.get(i) == Some(&true);
    over.filter(|&i| open(i)).or_else(|| empty.iter().position(|&e| e)).map_or(Toss::Home, Toss::Plant)
}

/// Plants `seed` in plot `pot` with the green mana: the plot named, never the first empty one.
/// False, with the why-not line, when the plot is taken or the mana is short.
fn plant_in(ui: &mut GardenUi, save: &mut Save, pot: usize, seed: Species) -> bool {
    let level = save.progress.level();
    if save.garden.pour_at(pot, Some(seed), GREEN, 0, level).is_none() {
        why_not(&if save.garden.pots.get(pot).is_some_and(Option::is_some) { "this plot is growing already \u{2728}".to_string() } else { needs_mana(seed.rarity().pour(), GREEN) });
        return false;
    }
    ui.lead = None;
    // a plant ends the intro even when it leaves no seed or plot for `intro()` to run and mark it (the caller writes the save)
    coven_meta::tutorial::seen(save, INTRO);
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
fn in_flight(ui: &mut GardenUi, buzz: bool) -> Vec<usize> {
    let v = &mut ui.planted;
    v.retain(|p| age(p.t) < f64::from((SEED_LAND + PUFF).max(RAIN_START + WATER_END)));
    for p in v.iter_mut().filter(|p| !p.landed && age(p.t) >= f64::from(SEED_LAND)) {
        p.landed = true;
        sfx::play("pop-1");
        crate::platform::buzz(buzz, crate::platform::Buzz::Pick);
    }
    v.iter().filter(|p| !p.landed).map(|p| p.pot).collect()
}

/// The seeds to offer, one packet per species with its count: the seed asked for, her wish, a found recipe's missing
/// ingredient, then the rest in the order found. (wish, recipe) say which mark a packet wears.
fn tray_seeds(save: &Save, lead: Option<Species>) -> Vec<(Species, usize, bool, bool)> {
    use coven_meta::kitchen::Ingredient;
    let mut v: Vec<(Species, usize, bool, bool)> = vec![];
    for &s in save.garden.seeds.iter().filter(|s| !s.grows_in_caves()) {
        match v.iter_mut().find(|e| e.0 == s) {
            Some(e) => e.1 += 1,
            None => {
                let need = save.kitchen.book.iter().any(|d| d.ingredients().contains(&Ingredient::Plant(s))) && Ingredient::Plant(s).held(&save.garden, &save.barn) == 0;
                v.push((s, 1, save.tray_lead() == Some(s), need));
            }
        }
    }
    v.sort_by_key(|e| (lead != Some(e.0), !e.2, !e.3));
    v
}

/// One packet: the paper pouch in its rarity's colour with the plant printed on its front, the count, and its mark.
#[allow(clippy::too_many_arguments)]
fn tray_packet(kit: &Kit, c: Vec2, s: Species, n: usize, wish: bool, recipe: bool, k: f32, m: f32) {
    let Kit { jw, art, .. } = *kit;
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

/// The seed tray (#656), where the plate sits while any plot is empty: `swish::tray_at` with every let-go used. A swish
/// up on a packet plants it in the first empty plot, a drag let go over an empty plot plants it there, a tap plants it
/// in the first empty plot, and a sideways move turns the shelf's page.
fn seed_tray(kit: &Kit, ui: &mut GardenUi, save: &mut Save, k: &Mock, spots: &[(Vec2, f32)], target: Rect, e: f32) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let m = k.m;
    let seeds = tray_seeds(save, ui.lead);
    if seeds.is_empty() {
        let s = "no seeds yet! win a challenge to find one \u{2728}";
        // fitted to x 12..232, clear of the herbarium locket at 243 (#901)
        text(Style::Label.px(13.0 * m).fit(s, 220.0 * m).tint(LABEL), s, k.p(122.0, 770.0), 0.5);
        return None;
    }
    let n = save.garden.pots.len();
    let empty: Vec<bool> = (0..n).map(|i| save.garden.pots[i].is_none()).collect();
    let near = |h: Vec2| (0..n).rev().find(|&i| empty[i] && plot_box(spots[i], m).contains(h));
    // every empty plot glows softly while a packet is lifted, the one under it bright; the bed is where a swish goes
    let held = super::swish::held(m);
    for i in (0..n).filter(|&i| empty[i] && held.is_some()) {
        jw.glow(spots[i].0 - vec2(0.0, 20.0 * spots[i].1 * m), 40.0 * spots[i].1 * m, fade(BUTTER, if held.and_then(near) == Some(i) { 0.6 } else { 0.22 }));
    }
    // the shelf stops short of the herbarium locket, which always shows (#931)
    // a packet she can't afford sleeps (#1548): dimmed, unliftable, and a tap says what it needs
    let mint = save.garden.mana[GREEN as usize];
    let short = |i: usize| mint < seeds[i].0.rarity().pour();
    // with every packet asleep the tray rides up and a "play" plate sits under it: the way to a challenge (#1548)
    let asleep = all_asleep(&seeds, mint);
    let (x, y, w, h) = tray_area(asleep);
    let area = k.r(x, y, w, h);
    let (x, y, w, h) = PLAY_PLATE;
    let play = asleep && e > 0.4 && Plate::new(k.r(x, y, w, h), "play", Gem::VIOLET).draw(jw).tapped;
    let used = super::swish::tray_at(jw, k, 7, seeds.len(), area, target, true, &|i| !short(i), &|i, c, a, floating| {
        let (s, count, wish, recipe) = seeds[i];
        let g = if floating { 1.0 } else { pop(e, 0.55 + 0.08 * i.min(4) as f32, 0.35) };
        if g <= 0.0 {
            return;
        }
        tray_packet(kit, c, s, count, wish, recipe, (0.51 * a.max(1.0)).min(0.62) * m * g, m);
        if a == 0.0 || short(i) {
            draw_rectangle(c.x - 21.0 * m, c.y - 24.0 * m, 42.0 * m, 52.0 * m, fade(NIGHT_FACE, 0.6)); // a ghost where the lifted one sat, or a sleeping packet
        }
        if !floating {
            place::caption_fit(c + vec2(0.0, 7.0 * m), 22.0 * m, &packet_caption(s, mint), false, 1.0, m, 72.0 * m); // the 78 px pitch less a gap
        }
    });
    if play {
        return Some(Event::OpenLevel);
    }
    let (i, from, lifted) = used?;
    let s = seeds[i].0;
    let over = near(from).filter(|_| lifted);
    match toss(over, &empty) {
        Toss::Plant(pot) if plant_in(ui, save, pot, s) => {
            crate::log::log("plant", &format!("via={} aimed={}", if lifted { "swish" } else { "tap" }, over.is_some_and(|o| o == pot) as u8));
            ui.planted.push(Planted { t: get_time(), pot, seed: s, from, landed: false });
            store.write(save);
        }
        Toss::Home => {
            why_not("no empty plot to plant in \u{2728}");
            super::swish::float_home(i, from);
        }
        Toss::Plant(_) => super::swish::float_home(i, from), // plant_in said why not
    }
    None
}

/// The seed tray's area in mock units; asleep it rides up so its captions and beads clear `PLAY_PLATE`.
fn tray_area(asleep: bool) -> (f32, f32, f32, f32) {
    if asleep { (9.0, 680.0, 232.0, 104.0) } else { (9.0, 708.0, 232.0, 120.0) }
}

/// The "play" plate under a sleeping seed tray, in mock units; it runs 44 tall, to y 836.
const PLAY_PLATE: (f32, f32, f32, f32) = (20.0, 792.0, 206.0, 44.0);

/// Whether the tray has packets and `mint` pays for none of them.
fn all_asleep(seeds: &[(Species, usize, bool, bool)], mint: u32) -> bool {
    !seeds.is_empty() && seeds.iter().all(|e| mint < e.0.rarity().pour())
}

/// A packet's caption: its name and mint price, or what it needs when `mint` is short of that (#1548).
fn packet_caption(s: Species, mint: u32) -> String {
    let cost = s.rarity().pour();
    if mint < cost { format!("needs {cost} {}", colour_name(GREEN)) } else { format!("{} · {cost}", s.name()) }
}

/// The step id for the first-visit intro (#1431), kept in `Save::hints` so it shows once.
const INTRO: &str = "garden:intro";

/// Whether the first-visit intro is on: not yet seen, a seed in the tray and an empty plot to put it in.
fn intro_shows(save: &Save, lead: Option<Species>) -> bool {
    coven_meta::tutorial::due(save, INTRO) && !tray_seeds(save, lead).is_empty() && save.garden.pots.iter().any(Option::is_none)
        && !all_asleep(&tray_seeds(save, lead), save.garden.mana[GREEN as usize])
}

/// The first-visit intro (#1431): a ghost hand swishes the first seed up from the tray into the first empty plot, under one
/// caption. It is done for good once she plants anything, or after it has played a few times.
fn intro(kit: &Kit, k: &Mock, save: &mut Save, lead: Option<Species>, spots: &[(Vec2, f32)], e: f32) {
    let m = k.m;
    if e > 14.0 {
        coven_meta::tutorial::seen(save, INTRO);
        kit.store.write(save);
        return;
    }
    let s = coven_meta::copy::wake::GARDEN_INTRO;
    text(Style::Label.px(14.0 * m).fit(s, 350.0 * m).tint(LABEL), s, k.p(195.0, 692.0), 0.5);
    let Some(pot) = save.garden.pots.iter().position(Option::is_none) else { return };
    let (n, pitch) = (tray_seeds(save, lead).len() as f32, 78.0 * m);
    let from = k.p(9.0, 752.0) + vec2(((232.0 * m - n * pitch) / 2.0).max(0.0) + pitch / 2.0, 0.0);
    let to = spots[pot].0 - vec2(0.0, 40.0 * spots[pot].1 * m);
    if let Some(u) = place::ghost_at(e).filter(|_| !motion::reduced()) {
        place::ghost_between(kit.jw, from, to, u, m, get_time() as f32);
    }
}

/// The shimmer: a soft glow and four sparkles circling `c`, `r` out. Drawn over a shimmer bloom anywhere it shows.
pub fn shimmer(jw: &Jewels, c: Vec2, r: f32, now: f32) {
    let now = if motion::reduced() { 0.0 } else { now }; // every caller rests under reduced motion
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
        icon::draw(Icon::Seeds, c + vec2(0.0, 9.0 * s), 28.0 * s, SILVER);
    }
    crate::ui::plant_fx::packet_flap(jw, c, s, dye, foil, open);
}

/// The keep tray, where the plate sits while the picked plot holds a shimmer bloom: a swish up (or a tap) on "keep it"
/// puts it on the shelf for good, on "to the pantry" eats it, as any harvest does (#656 style).
fn keep_tray(kit: &Kit, ui: &mut GardenUi, save: &mut Save, k: &Mock, target: Rect, pick: usize, e: f32) {
    let Kit { store, jw, art, .. } = *kit;
    let m = k.m;
    let Some(bud) = save.garden.pots.get(pick).copied().flatten() else { return };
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
    let took = if i == 0 {
        let kept = save.garden.keep(pick).is_some();
        if kept {
            crate::log::log("harvest", "shimmer=1 kept=1 revealed=1");
            store.write(save);
        }
        kept
    } else {
        harvest(ui, save, store, pick, from, 50.0)
    };
    if !took {
        super::swish::float_home(i, from);
    }
}

/// Follow the printed packet to the left of its plot, then follow one kernel from its open seam to the soil.
fn planted_puffs(ui: &GardenUi, jw: &Jewels, art: [&Plants; 3], spots: &[(Vec2, f32)], m: f32) {
    let scale = 0.62 * m;
    for p in ui.planted.iter() {
        let Some(&(bed, _)) = spots.get(p.pot) else { continue };
        let packet = bed + vec2(-50.0, -78.0) * m;
        let seam = packet + vec2(10.0, -46.0) * scale;
        let soil = bed - vec2(0.0, 4.0 * m);
        let t = age(p.t) as f32;
        if (SEED_LAND..SEED_LAND + PUFF).contains(&t) {
            crate::ui::plant_fx::soil_puff(jw, bed - vec2(0.0, 20.0 * m), (t - SEED_LAND) / PUFF, 0.5, m);
        }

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
    fn sleeping_tray_captions_and_beads_clear_the_play_plate() {
        let _serial = crate::ui::local::serial();
        let (_, y, _, h) = tray_area(true);
        // packet centre y + 44 (tray_at), caption c + 7 with r 22, baseline + 22 (place::caption_in)
        let baseline = y + 44.0 + 7.0 + 22.0 + 22.0;
        let plate = PLAY_PLATE.1;
        assert!(baseline + 3.0 < plate, "caption baseline {baseline} runs into the plate at {plate}");
        assert!(y + h + 2.0 + 3.0 < plate, "page beads run into the plate");
        assert!(baseline < y + h - 6.0, "the rail stays under the captions");
        assert!(PLAY_PLATE.3 >= 44.0, "the plate is a full-height tap target");
    }

    #[test]
    fn the_first_visit_intro_shows_once_and_only_with_a_seed_and_an_empty_plot() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::fresh();
        save.garden.pots = vec![None, None];
        assert!(!intro_shows(&save, None), "no seed in the tray, nothing to swish");
        save.garden.seeds.push(Species::Kale);
        assert!(!intro_shows(&save, None), "every packet asleep: the plate is the only lesson");
        save.garden.mana[GREEN as usize] = 10;
        assert!(intro_shows(&save, None));
        coven_meta::tutorial::seen(&mut save, INTRO);
        assert!(!intro_shows(&save, None), "seen once, never again");
        let mut save = Save::from_json(&save.to_json()).unwrap();
        assert!(!intro_shows(&save, None), "it survives the save");
        coven_meta::tutorial::set(&mut save, false);
        coven_meta::tutorial::set(&mut save, true);
        assert!(intro_shows(&save, None), "the tutorial switch brings it back");
    }

    #[test]
    fn planting_the_last_seed_before_the_intro_times_out_marks_it_seen() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::fresh();
        save.garden.pots = vec![None];
        save.garden.seeds = vec![Species::Kale];
        save.garden.mana[GREEN as usize] = 10;
        assert!(intro_shows(&save, None));
        assert!(plant_in(&mut GardenUi::default(), &mut save, 0, Species::Kale));
        assert!(!coven_meta::tutorial::due(&save, INTRO), "no seed or plot left, but the intro is still done");
    }

    #[test]
    fn a_plot_shows_its_growth_and_names_what_is_left() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)), None, Some(Bud::Plant(Species::Corn))], mana: [0, 0, 0, 5, 0, 0], ..Default::default() };
        g.bloom(10, || 1);
        assert_eq!((line(&g, 0, &plot(&g, 0)), line(&g, 1, &plot(&g, 1))), ("15 focused min to bloom".into(), "plant here".into()));
        assert!(matches!(plot(&g, 0).stage(), Stage::Bud) && plot(&g, 0).frac == 0.4);
        assert!(g.pet(2, place::today()));
        assert!(plot_card(&g, 2, &plot(&g, 2)).contains("loved today"));
        g.bloom(15, || 1);
        let p = plot(&g, 2);
        assert!(!plot_card(&g, 2, &p).contains("loved today"));
        assert!(p.bloomed && matches!(p.stage(), Stage::Bloom) && line(&g, 2, &p) == "tap or sweep to harvest");
        // a harvest empties the pot: a mound that says where to plant
        g.harvest(2);
        let p = plot(&g, 2);
        assert!(!p.bloomed && p.bud.is_none() && line(&g, 2, &p) == "plant here");
        assert!(!plot_card(&g, 2, &p).contains("loved today"));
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
        assert_eq!(go(&mut st, BarnPlace, Isle), Research);
        assert!(st.is_empty());
        assert_eq!(go(&mut st, BarnPlace, Isle), Isle, "opened from the Isle, it backs to the Isle");
    }

    #[test]
    fn barn_focus_and_the_find_charm_back_to_their_openers() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![];
        go(&mut st, BarnPlace, FocusSetup);
        assert_eq!(go(&mut st, FocusSetup, Main), BarnPlace, "#1346");
        let mut st = vec![];
        go(&mut st, FocusDone, Research);
        assert_eq!(go(&mut st, Research, Isle), FocusDone, "#1331");
        assert_eq!(go(&mut st, Research, Isle), Isle, "opened from the Isle, it backs to the Isle");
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
    fn charms_backs_to_whatever_opened_it_through_add_a_charm() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![];
        go(&mut st, Settings, Charms);
        go(&mut st, Charms, BodyCharms);
        assert_eq!(go(&mut st, BodyCharms, Settings), Charms);
        assert_eq!(go(&mut st, Charms, Main), Settings);
        let mut st = vec![];
        go(&mut st, FocusDone, Charms);
        assert_eq!(go(&mut st, Charms, Main), FocusDone);
    }

    #[test]
    fn feed_and_bloom_close_back_to_the_garden_too() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        for place in [GardenPlace, KitchenPlace, CavesPlace, BarnPlace] {
            for to in [Feed, Herbarium] {
                let mut st = vec![];
                go(&mut st, place, to);
                assert_eq!(go(&mut st, to, if to == Feed { Isle } else { Main }), place);
            }
        }
        // the Isle's table and Main's wish both open Feed and get themselves back (#1303)
        for (opener, back) in [(Isle, Isle), (Main, Main)] {
            let mut st = vec![];
            go(&mut st, opener, Feed);
            assert_eq!(go(&mut st, Feed, Isle), back);
        }
        let mut st = vec![];
        assert_eq!(go(&mut st, FocusDone, Feed), Feed);
        assert_eq!(go(&mut st, Feed, Isle), Isle, "from anywhere else it ends at the Isle");
    }

    #[test]
    fn the_wardrobe_and_cart_return_to_their_opener() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        for (opener, back) in [(Main, Main), (Isle, Isle)] {
            let mut st = vec![];
            for place in [Wardrobe, MothCart] {
                go(&mut st, opener, place);
                assert_eq!(go(&mut st, place, Isle), back);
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
            assert_eq!(go(&mut st, GardenPlace, Isle), opener, "{opener:?}");
        }
        let mut st = vec![];
        go(&mut st, Isle, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Isle), Isle);
        // Feed opened from the Garden: its plate to the Garden leaves no loop
        let mut st = vec![];
        go(&mut st, GardenPlace, Feed);
        go(&mut st, Feed, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Isle), Isle);
        // Feed → Garden → back to Feed: Feed's own back then goes home, not round to the Garden
        let mut st = vec![];
        go(&mut st, Feed, GardenPlace);
        go(&mut st, GardenPlace, Feed);
        assert_eq!(go(&mut st, Feed, Main), Main);
    }

    #[test]
    fn level_start_backs_to_the_kitchen_only_when_it_opened_there() {
        let _serial = crate::ui::local::serial();
        use crate::screen::{next, Event};
        use Screen::*;
        let mut from = Vec::new();
        let mut step = |mode, event| go(&mut from, mode, next(mode, event, false).0);
        assert_eq!(step(BarnPlace, Event::OpenKitchen), KitchenPlace);
        assert_eq!(step(KitchenPlace, Event::OpenLevel), LevelStart);
        assert_eq!(step(LevelStart, Event::Back), KitchenPlace);
        assert_eq!(step(KitchenPlace, Event::Back), BarnPlace);
        assert_eq!(step(KitchenPlace, Event::OpenLevel), LevelStart);
        assert_eq!(step(LevelStart, Event::StartLevel), Play);
        assert!(from.is_empty());
        for opener in [Main, Home, FocusDone, BreakOver] {
            assert_eq!(go(&mut from, opener, next(opener, Event::OpenLevel, false).0), LevelStart);
            assert_eq!(go(&mut from, LevelStart, next(LevelStart, Event::Back, false).0), Main);
        }
    }

    #[test]
    fn the_garden_backs_to_the_kitchen_that_opened_it() {
        let _serial = crate::ui::local::serial();
        use Screen::*;
        let mut st = vec![];
        go(&mut st, KitchenPlace, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Isle), KitchenPlace);
        let mut st = vec![];
        go(&mut st, Isle, GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Isle), Isle);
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
        assert_eq!(go(&mut st, GardenPlace, Isle), Pause);
        assert!(st.is_empty());
        // BankEmpty → Garden → Herbarium → Garden → BankEmpty
        go(&mut st, BankEmpty, GardenPlace);
        go(&mut st, GardenPlace, Herbarium);
        assert_eq!(go(&mut st, Herbarium, Main), GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Isle), BankEmpty);
        // Pause → Garden → focus setup → Garden → Pause
        go(&mut st, Pause, GardenPlace);
        go(&mut st, GardenPlace, FocusSetup);
        assert_eq!(go(&mut st, FocusSetup, Main), GardenPlace);
        assert_eq!(go(&mut st, GardenPlace, Isle), Pause);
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
        assert_eq!(go(&mut st, KitchenPlace, Isle), BarnPlace);
        assert!(st.is_empty());
        // from the Isle, the Kitchen still backs to the Isle
        go(&mut st, Isle, KitchenPlace);
        assert_eq!(go(&mut st, KitchenPlace, Isle), Isle);
    }

    #[test]
    fn showing_a_plot_clears_its_bloom_and_a_rare_bud_is_dewy_or_better() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        assert!(g.blooms.iter().all(|b| !b.seen));
        assert!(see(&mut g) && !see(&mut g), "the bed is marked once");
        assert!(g.blooms.iter().all(|b| b.seen), "every plot on the bed is seen");
        assert_eq!((rare(Bud::Plant(Species::Kale)), rare(Bud::Plant(Species::Edamame))), (false, true));
        g.blooms.iter_mut().for_each(|b| b.seen = false);
        g.blooms[1].seen = true;
        assert_eq!(first_look(&g), Some(0), "the first is unseen: it opens");
        g.blooms[0].seen = true;
        assert_eq!(first_look(&g), Some(2), "the oldest and pot 1 are seen: the next unseen one");
        g.blooms.iter_mut().for_each(|b| b.seen = true);
        assert_eq!(first_look(&g), Some(0), "all seen: the first bloom");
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
    fn a_packet_shows_its_price_or_what_it_needs() {
        let _serial = crate::ui::local::serial();
        let moon = *Species::ALL.iter().find(|s| s.rarity() == coven_meta::garden::Rarity::Moonkissed).unwrap();
        assert_eq!(packet_caption(moon, 5), format!("{} · 5", moon.name()));
        assert_eq!(packet_caption(moon, 4), "needs 5 mint");
    }

    #[test]
    fn a_picked_shimmer_hides_the_seed_tray() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![None, Some(Bud::Plant(Species::Kale))], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        assert_eq!(trays(&g, 0), (true, false), "an empty plot and no shimmer: the seed tray");
        g.blooms[0].shimmer = true;
        assert_eq!(trays(&g, 1), (false, true), "one tray at a time, so one press does one thing");
        assert_eq!(trays(&g, 0), (true, false), "the shimmer not picked: the seed tray");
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
        // a press on one ready locket that drags off it harvests it; a stroke that stays on it (a rub, #1250) does not
        let (mut one, mut all) = (g.clone(), g.clone());
        assert!(run(&mut one.clone(), 50.0, 90.0).is_empty());
        let hit = run(&mut one, 50.0, -10.0);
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
            slot.feed(vec2(if start == 0 { 290.0 } else { 10.0 }, 0.0), over).into_iter().map(|i| (i, match kind { Picks::Harvest => g.harvest(i).map(Some), Picks::Water => g.water(i).then_some(None), Picks::Look => None })).collect::<Vec<_>>()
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
        save.garden.blooms[0].shimmer = true;
        assert_eq!(act(&save.garden, 2), Act::Look, "a shimmer waits for its keep tray");
        assert!(!sweepable(&save.garden, 2), "so a portrait tap selects it instead of picking it");
        save.garden.blooms[0].shimmer = false;
        assert!(sweepable(&save.garden, 2), "a plain bloom's portrait tap picks it");
        assert!(save.garden.harvest(2).is_some() && save.garden.harvest(2).is_none(), "picked once; the plot is free at once");
        assert_eq!(act(&save.garden, 2), Act::Plant);
    }

    #[test]
    fn a_handful_tallies_as_each_crop_lands_even_after_the_first_receipt_expires() {
        let _serial = crate::ui::local::serial();
        let picks = [(0.0, 1), (0.15, 2), (0.32, 3)].map(|(time, quick_picks)| PickedCrop {
            time, from: Vec2::ZERO, height: 32.0, bud: Bud::Plant(Species::Corn), quick_picks, sounded: false, pop: None,
        });
        let tally = |picks: &[PickedCrop], now: f32, flight: f32| {
            let (pending, receipt) = pantry_arrivals(picks, |c| now - c.time as f32 - flight);
            (pending, receipt.map(|(_, crop)| crop.quick_picks))
        };
        assert_eq!(tally(&picks, 0.4, PICK_FLIGHT), (3, None));
        assert_eq!(tally(&picks, 0.8, PICK_FLIGHT), (1, Some(2)));
        assert_eq!(tally(&picks[2..], 1.6, PICK_FLIGHT), (0, Some(3)));
        assert_eq!(tally(&picks, 0.32, 0.0), (0, Some(3)), "calm pages lands them at once");
    }

    #[test]
    fn a_swish_needs_no_aim_and_a_drop_on_a_plot_aims() {
        let _serial = crate::ui::local::serial();
        // plots 0 and 2 empty
        let empty = [true, false, true];
        // let go anywhere off the soil, or a tap, plants in the picked plot
        assert_eq!(toss(None, &empty), Toss::Plant(0));
        // let go over another empty plot, it plants there; over a growing one it still goes to the first empty
        assert_eq!(toss(Some(2), &empty), Toss::Plant(2));
        assert_eq!(toss(Some(1), &empty), Toss::Plant(0));
        // nowhere empty to go: it floats home
        assert_eq!(toss(None, &[false, false]), Toss::Home);
    }

    #[test]
    fn swishes_plant_the_first_empty_plot_in_order_and_a_drop_plants_the_plot_named() {
        let _serial = crate::ui::local::serial();
        let mut save = Save { garden: Garden { pots: vec![None, Some(Bud::Plant(Species::Kale)), None], seeds: vec![Species::Corn], ..Default::default() }, ..Default::default() };
        save.garden.mana[GREEN as usize] = 10;
        assert!(plant_in(&mut GardenUi::default(), &mut save, 2, Species::Corn));
        assert_eq!((save.garden.pots[0], save.garden.pots[2]), (None, Some(Bud::Plant(Species::Corn))));
        // three swishes fill an empty bed left to right with no taps between
        let mut save = Save { garden: Garden { pots: vec![None; 3], seeds: vec![Species::Corn; 3], ..Default::default() }, ..Default::default() };
        save.garden.mana[GREEN as usize] = 30;
        for want in 0..3 {
            let empty: Vec<bool> = save.garden.pots.iter().map(Option::is_none).collect();
            assert_eq!(toss(None, &empty), Toss::Plant(want));
            assert!(plant_in(&mut GardenUi::default(), &mut save, want, Species::Corn));
        }
        assert!(save.garden.pots.iter().all(Option::is_some));
        assert_eq!(toss(None, &[false; 3]), Toss::Home);
    }

    #[test]
    fn win_s_plant_locket_opens_an_empty_plot_with_its_seed_first() {
        let _serial = crate::ui::local::serial();
        let save = Save { garden: Garden { pots: vec![Some(Bud::Plant(Species::Kale)), None], seeds: vec![Species::Kale, Species::Corn, Species::Corn], ..Default::default() }, ..Default::default() };
        let mut ui = GardenUi::default();
        ui.plant_next(Some(Species::Corn));
        let tray = tray_seeds(&save, ui.lead);
        assert_eq!(tray.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(), [(Species::Corn, 2), (Species::Kale, 1)], "one packet per seed, the asked one first");
    }

    #[test]
    fn the_play_plate_shows_only_when_every_packet_sleeps() {
        let _serial = crate::ui::local::serial();
        let pour = Species::Kale.rarity().pour();
        assert!(pour > 0);
        let seeds = [(Species::Kale, 1, false, false), (Species::Corn, 1, false, false)];
        assert!(all_asleep(&seeds, 0));
        assert!(!all_asleep(&seeds, pour.max(Species::Corn.rarity().pour())), "one she can afford keeps the tray alone");
        assert!(!all_asleep(&[], 0), "no seeds is its own line");
    }

    #[test]
    fn the_tray_orders_wish_then_recipe_then_the_rest() {
        let _serial = crate::ui::local::serial();
        let mut save = Save { garden: Garden { seeds: vec![Species::Kale, Species::Pumpkin, Species::Corn], ..Default::default() }, ..Default::default() };
        save.kitchen.book = vec![coven_meta::kitchen::Dish::PumpkinSoup];
        save.want = Some(Species::Corn);
        let ui = GardenUi::default();
        let flags = |s: &Save| tray_seeds(s, ui.lead).iter().map(|e| (e.0, e.2, e.3)).collect::<Vec<_>>();
        assert_eq!(flags(&save), [(Species::Corn, true, false), (Species::Pumpkin, false, true), (Species::Kale, false, false)]);
        // a pumpkin already in the pantry is not missing
        save.garden.food.push(Species::Pumpkin);
        assert_eq!(flags(&save)[2], (Species::Pumpkin, false, false));
        // a wished dish's plant waiting in the tin outranks her crop wish
        save.garden.food.clear();
        save.dish_want = Some(coven_meta::kitchen::Dish::PumpkinSoup);
        assert_eq!(flags(&save)[0], (Species::Pumpkin, true, true));
        assert!(flags(&save).contains(&(Species::Corn, false, false)));
    }

    #[test]
    fn the_bed_puts_three_in_a_row_four_to_six_in_two_and_more_in_three() {
        let _serial = crate::ui::local::serial();
        let rows = |n: usize| {
            let spots = bed_plots(n, vec2(200.0, 400.0), 1.0);
            let mut rows: Vec<(f32, f32, usize)> = vec![];
            for &(c, sc) in &spots {
                match rows.last_mut().filter(|r| r.0 == c.y) {
                    Some(r) => r.2 += 1,
                    None => rows.push((c.y, sc, 1)),
                }
            }
            (spots.len(), rows)
        };
        assert_eq!(rows(1).1, [(400.0, 1.0, 1)]);
        assert_eq!(rows(3).1, [(400.0, 1.0, 3)]);
        // two rows: the back one higher and 85% size, the extra plot in front
        assert_eq!(rows(4).1, [(330.0, 0.85, 2), (400.0, 1.0, 2)]);
        assert_eq!(rows(5).1, [(330.0, 0.85, 2), (400.0, 1.0, 3)]);
        assert_eq!(rows(6).1, [(330.0, 0.85, 3), (400.0, 1.0, 3)]);
        let seven = rows(7).1;
        assert_eq!((seven.len(), seven.iter().map(|r| r.2).sum::<usize>()), (3, 7));
        assert!(seven[0].0 < seven[1].0 && seven[1].0 < seven[2].0 && seven[0].1 < seven[1].1);
        // a row is centred on the bed, left to right in plot order
        let spots = bed_plots(3, vec2(200.0, 400.0), 1.0);
        assert_eq!(spots.iter().map(|s| s.0.x).collect::<Vec<_>>(), [120.0, 200.0, 280.0]);
        // staggered rows lean evenly: the rows' middles average on the bed's middle
        for n in 4..=7 {
            let mut mids: Vec<(f32, f32, usize)> = vec![];
            for &(c, _) in &bed_plots(n, vec2(200.0, 400.0), 1.0) {
                match mids.last_mut().filter(|r| r.0 == c.y) {
                    Some(r) => (r.1, r.2) = (r.1 + c.x, r.2 + 1),
                    None => mids.push((c.y, c.x, 1)),
                }
            }
            let mids: Vec<f32> = mids.iter().map(|r| r.1 / r.2 as f32).collect();
            assert!((mids.iter().sum::<f32>() / mids.len() as f32 - 200.0).abs() < 0.01, "{n}: {mids:?}");
        }
        let four = bed_plots(4, vec2(200.0, 400.0), 1.0);
        assert_eq!(four.iter().map(|s| s.0.x).collect::<Vec<_>>(), [140.0, 220.0, 180.0, 260.0]);
    }

    #[test]
    fn every_plot_of_every_bed_stands_on_the_soil() {
        let _serial = crate::ui::local::serial();
        for n in 1..=coven_meta::xp::pots(u32::MAX).max(6) {
            let bed = vec2(200.0, 400.0);
            let (mid, hw, hh) = soil(bed, n.div_ceil(3).clamp(1, 3), 1.0);
            let spots = bed_plots(n, bed, 1.0);
            for (i, &(c, sc)) in spots.iter().enumerate() {
                let r = MOUND * sc;
                let on = |p: Vec2| ((p.x - mid.x) / hw).powi(2) + ((p.y - mid.y) / hh).powi(2) <= 1.0 + 1e-4;
                for p in [c + vec2(-r, 0.0), c + vec2(r, 0.0)] {
                    assert!(on(p), "{n} plots: plot {i}'s mound reaches {p} off the soil");
                }
            }
            // a row keeps its order and its plots clear of each other's middles
            for w in spots.windows(2).filter(|w| w[0].0.y == w[1].0.y) {
                assert!(w[0].0.x + 20.0 < w[1].0.x, "{n} plots: a row's plots crowd");
            }
        }
    }

    #[test]
    fn one_sweep_across_the_bed_harvests_every_ripe_plot_it_crosses() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        g.blooms.iter_mut().for_each(|b| b.seen = true);
        g.blooms.retain(|b| b.pot != 1); // plot 1 is still growing
        let spots = bed_plots(3, vec2(200.0, 400.0), 1.0);
        let counts: Vec<bool> = (0..3).map(|i| sweep_counts(&g, i, Picks::Harvest)).collect();
        assert_eq!(counts, [true, false, true]);
        let over = |p: Vec2| plot_at(&spots, p, 1.0).filter(|&i| counts[i]);
        let mut s = sweep::Sweep::start(vec2(120.0, 360.0), 80.0, over).unwrap();
        let crossed = s.feed(vec2(290.0, 360.0), over);
        assert_eq!(crossed, vec![0, 2], "the finger skips the growing plot in between");
        crossed.into_iter().for_each(|i| _ = g.harvest(i));
        assert_eq!((g.pots[0], g.pots[1].is_some(), g.pots[2]), (None, true, None));
    }

    #[test]
    fn a_rub_on_a_ripe_or_shimmer_bloom_only_pets_and_a_sweep_still_harvests() {
        let _serial = crate::ui::local::serial();
        let mut g = Garden { pots: vec![Some(Bud::Plant(Species::Kale)); 3], ..Default::default() };
        g.bloom(coven_meta::garden::BLOOM_MIN, || 1);
        g.blooms.iter_mut().for_each(|b| b.seen = true);
        g.blooms[1].shimmer = true;
        let spots = bed_plots(3, vec2(200.0, 400.0), 1.0);
        let run = |start: usize, path: &[Vec2]| {
            let kind = picks(&g, start).unwrap();
            let counts: Vec<bool> = (0..3).map(|i| sweep_counts(&g, i, kind)).collect();
            let started = std::cell::Cell::new(false);
            let (crossed, petted) = sweep::gesture(path, 80.0, |p: Vec2| sweep_over(&spots, p, 1.0, started.replace(true), &counts), |p| plot_at(&spots, p, 1.0));
            (crossed.into_iter().filter(|&i| counts[i]).collect::<Vec<_>>(), petted)
        };
        let c = |i: usize| spots[i].0 - vec2(0.0, 45.0);
        assert_eq!(run(0, &sweep::rub_path(c(0), 30.0)), (vec![], true), "a ripe bloom is petted, not harvested");
        assert_eq!(run(1, &sweep::rub_path(c(1), 30.0)), (vec![], true), "a shimmer bloom is petted; its keep tray stays shut");
        assert_eq!(run(0, &sweep::line_path(c(0), c(2))), (vec![0, 2], false), "a sweep harvests and skips the shimmer");
    }

    #[test]
    fn a_plot_that_stops_counting_mid_press_is_still_rubbed_not_swept() {
        let _serial = crate::ui::local::serial();
        let spots = bed_plots(3, vec2(200.0, 400.0), 1.0);
        let c = spots[0].0 - vec2(0.0, 45.0);
        // plot 0 could be watered when the press began, then ripened under the finger: only the start counts it
        let (then, now) = ([true, false, false], [false, false, false]);
        let started = std::cell::Cell::new(false);
        let over = |p: Vec2| {
            let s = started.replace(true);
            sweep_over(&spots, p, 1.0, s, if s { &now } else { &then })
        };
        assert_eq!(sweep::gesture(&sweep::rub_path(c, 30.0), 80.0, over, |p| plot_at(&spots, p, 1.0)), (vec![], true));
        // and a press on a plot that counts for nothing starts no sweep, so a rub there pets
        let none = |p: Vec2| sweep_over(&spots, p, 1.0, false, &[false; 3]);
        assert_eq!(sweep::gesture(&sweep::rub_path(c, 30.0), 80.0, none, |p| plot_at(&spots, p, 1.0)), (vec![], true));
    }

    #[test]
    fn every_plot_owns_its_pot_and_plant_in_every_bed() {
        let _serial = crate::ui::local::serial();
        // a third row (7+) no longer fits the drawn soil without crowding; no level unlocks it
        for n in 1..=coven_meta::xp::pots(u32::MAX).max(6) {
            let spots = bed_plots(n, vec2(200.0, 400.0), 1.0);
            for (i, &(c, sc)) in spots.iter().enumerate() {
                // a back plant stands over the head of a front one it overlaps (#1275)
                let covered = spots.iter().any(|b| b.0.y < c.y && (b.0.x - c.x).abs() < 40.0 * b.1);
                for up in [8.0, 50.0, 100.0].into_iter().filter(|&u| u < 100.0 || !covered) {
                    assert_eq!(plot_at(&spots, c - vec2(0.0, up * sc), 1.0), Some(i), "{n} plots: plot {i}, {up} up");
                }
            }
        }
    }

    #[test]
    fn names_are_lowercase() {
        let _serial = crate::ui::local::serial();
        assert_eq!(bud_name(Bud::Plant(Species::BokChoy)), "bok choy");
    }
}
