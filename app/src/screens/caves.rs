//! Crystal crevices and mushroom beds share one cave. The tray feeds the nooks; a lifted crystal chooses its workstation.
use crate::frame::Kit;
use super::garden::{bud_name, draw_harvests, grown, locket_ground, PickedCrop};
use super::place::{self, ease, pop, PlaceClock};
use super::sweep::{self, Sweep};
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::caves::{self, Caves, Melt, CRYSTAL_NOOKS, NOOKS};
use coven_meta::garden::Species;
use coven_meta::garden::{Bud, Crystal, POUR, PURPLE};
use coven_meta::satchel::{NAMES, UNLOCK_AT};
use coven_meta::Save;

const VIOLET: usize = PURPLE as usize;
/// The magic moment's clock: a crystal's moment starts `CHOOSE` seconds in (the bench, or a melt into mana); it ends at `MAGIC_END`.
const CHOOSE: f32 = 1.3;
const MAGIC_END: f32 = 4.0;
/// The charm bench the magic moment pours into: its label and where it sits on the mock.
const USES: &str = "charm bench";
const USE_AT: (f32, f32) = (286.0, 262.0);

/// The melt moment's clock (seconds in, counting `CHOOSE`): the forge rises, the pour starts at 60% of the crystal's
/// moment, the last mote lands at `LAND`, and the colour counter returns at `MELT_END`.
const POUR_AT: f32 = 2.9;
const MOTES: usize = 5;
const LAND: f32 = POUR_AT + 0.12 * (MOTES - 1) as f32 + 0.8;
const MELT_END: f32 = 5.4;

/// A crystal's magic moment running: (when, its nook, the crystal, the charm it made).
type Running = (f64, usize, Crystal, usize);

/// Mushrooms picked, flying into the pantry.
// A second press on the raised crystal can be swished towards either workstation.
/// The screen just opened: the first frame picks the first nook with something ready.
/// The Caves' screen state, owned by main and handed in each frame (#1107).
pub struct CavesUi {
    /// A melt into mana in progress (#444): (when it began, mana deposited). It outlives the crystal's
    /// moment until `MELT_END`, when the header returns to violet.
    melt: Option<(f64, Melt)>,
    /// The chosen diamond nook waits, still ripe, until a mana locket is tapped.
    diamond: Option<usize>,
    pick: usize,
    clock: PlaceClock,
    moment: Option<Running>,
    /// Mushrooms picked, flying into the pantry.
    crops: Vec<PickedCrop>,
    sweeping: bool,
    helping: bool,
    helped: Vec<(usize, f64)>,
    sweep: Option<Sweep>,
    lifted: Option<usize>,
    /// A second press on the raised crystal can be swished towards either workstation.
    lift_press: Option<(Vec2, Vec2)>,
    planted: Option<(f64, usize, Vec2)>,
    /// The screen just opened: the first frame picks the first nook with something ready.
    fresh: bool,
}

impl Default for CavesUi {
    fn default() -> Self {
        Self { melt: None, diamond: None, pick: 0, clock: PlaceClock::new(), moment: None, crops: Vec::new(), sweeping: false, helping: false, helped: Vec::new(), sweep: None, lifted: None, lift_press: None, planted: None, fresh: false }
    }
}

impl CavesUi {
    /// A fresh visit releases any finger or lifted crystal still in the cave.
    pub fn open(&mut self, held: Option<f32>) {
        self.clock.open(held);
        self.fresh = true;
        self.diamond = None;
        self.sweep = None;
        self.sweeping = false;
        self.helped.clear();
        self.lifted = None;
        self.lift_press = None;
        self.planted = None;
    }

    /// Desktop testing: holds the magic moment `t` seconds in, to shoot it.
    pub fn pin_moment(&mut self, t: f32) {
        self.clock.pin(t);
    }

    /// Desktop testing: the pinned moment is a melt of the first crystal (one violet pour) rather than the bench.
    pub fn pin_melt(&mut self, save: &Save) {
        self.melt = Some((f64::MAX, Melt { colour: PURPLE, paid: POUR, before: save.garden.mana[VIOLET], shimmer: false }));
    }
}

/// The nook to open on: the first with something ready (a grown crystal or a bloomed mushroom), else `last`.
fn first_ready(c: &Caves, last: usize) -> usize {
    (0..NOOKS).find(|&i| c.ready(i)).unwrap_or(last)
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
    if f >= 1.0 {
        Stage::Bloom
    } else if f < 0.34 {
        Stage::Sprout
    } else {
        Stage::Bud
    }
}

/// Tapping a sleeping, empty or growing seat explains how it wakes or grows.
fn nook_note(save: &Save, i: usize) -> String {
    let caves = &save.caves;
    if let Some(level) = caves.sleeps_till(i, save.progress.level(), &save.satchel.unlocked) {
        if i < CRYSTAL_NOOKS {
            return format!("napping till Challenge {level} ✨");
        }
        let mins = coven_meta::xp::xp_for(level).saturating_sub(save.progress.xp).div_ceil(coven_meta::xp::XP_PER_MINUTE);
        return format!("napping till level {level} · {mins} more focus minutes ✨");
    }
    match caves.left(i) {
        Some(left) if caves.nooks[i].regrowing => format!("{left} focused min to grow again"),
        Some(left) => format!("{left} focused min to grow"),
        None if i < CRYSTAL_NOOKS => format!("pour {POUR} {} {MANA} to grow a crystal", colour_name(PURPLE)),
        None if save.garden.seeds.iter().any(|s| s.grows_in_caves()) => "plant a spore packet here".into(),
        None => "win a challenge for a chance at a mushroom seed ✨".into(),
    }
}

/// The magic moment running, as (seconds in, its nook, the crystal, the charm it made).
fn moment(ui: &mut CavesUi, save: &Save) -> Option<(f32, usize, Crystal, usize)> {
    if let Some(t) = ui.clock.pinned {
        let Some(Bud::Crystal(c)) = save.caves.nooks[ui.pick].bud else { return None };
        return Some((t, ui.pick, c, caves::charm_of(c)));
    }
    let (start, i, bud, charm) = ui.moment?;
    let t = (get_time() - start) as f32 + CHOOSE;
    if t >= MAGIC_END {
        ui.moment = None;
        return None;
    }
    Some((t, i, bud, charm))
}

fn nook_seat(k: &Mock, i: usize) -> Vec2 {
    k.p(118.0 + 77.0 * (i % CRYSTAL_NOOKS) as f32, if i < CRYSTAL_NOOKS { 372.0 } else { 478.0 })
}

fn nook_at(k: &Mock, p: Vec2) -> Option<usize> {
    (0..NOOKS).find(|&i| round_hit(nook_seat(k, i) - vec2(0.0, 19.0 * k.m), 35.0 * k.m).contains(p))
}

/// A drop on the matching ledge names that nook. Else the first empty nook of the right kind receives it.
fn open_nook(save: &Save, mushroom: bool, aim: Option<usize>) -> Option<usize> {
    let level = save.progress.level();
    let aim = aim.filter(|&i| (i >= CRYSTAL_NOOKS) == mushroom);
    (0..NOOKS).find(|&i| {
        (i >= CRYSTAL_NOOKS) == mushroom
            && aim.is_none_or(|at| at == i)
            && save.caves.nooks[i].bud.is_none()
            && save.caves.sleeps_till(i, level, &save.satchel.unlocked).is_none()
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum TrayAction {
    Planted(usize),
    Open(Event),
    Refused,
}

/// A packet reserves its species. A short pour sends her to a level without taking that packet.
fn grow_from_tray(save: &mut Save, spore: Option<Species>, aim: Option<usize>, roll: u64) -> TrayAction {
    let Some(i) = open_nook(save, spore.is_some(), aim) else { return TrayAction::Refused };
    if spore.is_some_and(|s| !save.garden.seeds.contains(&s)) {
        return TrayAction::Refused;
    }
    if save.garden.mana[VIOLET] < POUR {
        return TrayAction::Open(Event::OpenLevel);
    }
    save.caves
        .plant_with(i, spore, &mut save.garden, roll, save.progress.level(), &save.satchel.unlocked)
        .map_or(TrayAction::Refused, |_| TrayAction::Planted(i))
}

fn flask(c: Vec2, m: f32, amount: u32, alpha: f32) {
    let glass = [(-7.0, -21.0), (7.0, -21.0), (7.0, -9.0), (19.0, 12.0), (16.0, 20.0), (-16.0, 20.0), (-19.0, 12.0), (-7.0, -9.0)];
    let points = glass.map(|(x, y)| c + vec2(x, y) * m);
    crate::blockers::fan(c, &points, fade(CAVE_LIT, alpha));
    let height = (amount as f32 / (POUR * 6) as f32).min(1.0) * 28.0;
    if amount > 0 {
        let y = 17.0 - height;
        let w = (17.0 - (12.0 - y).max(0.0) * 0.50).max(5.0);
        let fill = [(-14.0, 17.0), (-w, y), (w, y), (14.0, 17.0)].map(|(x, y)| c + vec2(x, y) * m);
        crate::blockers::fan((fill[0] + fill[2]) * 0.5, &fill, fade(GEMS[VIOLET], alpha));
    }
    for i in 0..points.len() {
        ui::light::line(points[i], points[(i + 1) % points.len()], m, fade(SILVER, alpha));
    }
    rrect_fill(Rect::new(c.x - 8.0 * m, c.y - 26.0 * m, 16.0 * m, 6.0 * m), m, |_| fade(ROCK_HI, alpha));
}

/// The cream sachet stays folded on the rail. Its printed portrait matches the mushroom it grows.
fn spore_packet(art: [&Plants; 3], c: Vec2, m: f32, seed: Species) {
    let paper = Rect::new(c.x - 21.0 * m, c.y - 28.0 * m, 42.0 * m, 52.0 * m);
    rrect_fill(grow(paper, m), 4.0 * m, |_| BUTTER);
    rrect_fill(paper, 4.0 * m, |t| mix(CREAM, BUTTER, t * 0.53));
    let bud = Bud::Plant(seed);
    let h = super::cup::bloom_h_fit(art, bud, 32.0 * m, 34.0 * m);
    super::cup::draw_stage(art, bud, Stage::Bloom, c + vec2(0.0, 6.0 * m), h);
    text(Style::Handwriting.px(10.0 * m).fit("spores", 31.0 * m).tint(INK), "spores", c + vec2(-3.0 * m, 18.0 * m), 0.5);
}

fn spore_tray(ui: &mut CavesUi, save: &mut Save, jw: &Jewels, k: &Mock, art: [&Plants; 3], store: &Store, idle: bool) -> Option<Event> {
    let spores: Vec<_> = Species::ALL.into_iter().filter(|s| s.grows_in_caves() && save.garden.seeds.contains(s)).collect();
    let mana = save.garden.mana[VIOLET];
    let slots = 1 + spores.len();
    let pitch = 68.0; // each swish target is 68 mock px across
    let area = k.r(0.0, 586.0, (slots as f32 * pitch).min(294.0), 78.0);
    ui::light::line(k.p(14.0, 652.0), k.p(298.0, 652.0), 3.0 * k.m, SUN_GOLD);
    let item = |i: usize, c: Vec2, a: f32, _held: bool| {
        if a <= 0.0 {
            return;
        }
        let scale = k.m * a;
        if i == 0 {
            flask(c, scale, mana, if mana >= POUR { 1.0 } else { 0.45 });
        } else if let Some(&spore) = spores.get(i - 1) {
            spore_packet(art, c, scale, spore);
            let count = save.garden.seeds.iter().filter(|s| **s == spore).count();
            let badge = c + vec2(21.0, 21.0) * scale;
            ui::light::dot(badge, 9.0 * scale, SILVER);
            ui::light::dot(badge, 8.0 * scale, NIGHT_FACE);
            text(Style::Small.px(11.0 * scale).tint(SILVER), &count.to_string(), badge + vec2(0.0, 4.0 * scale), 0.5);
        }
    };
    let used =
        super::swish::tray_rows(jw, k, 3, slots, area, k.r(54.0, 250.0, 282.0, 248.0), true, 1, (k.p(0.0, 626.0).y, 0.0, pitch * k.m), &|_| idle, &item, 0);
    if spores.is_empty() {
        text(Style::Handwriting.px(14.0 * k.m).tint(LABEL), "no spores yet", k.p(180.0, 633.0), 0.5);
    }
    if let Some((i, from, dragged)) = used.filter(|_| idle) {
        let aim = if dragged { nook_at(k, from + vec2(0.0, 34.0 * k.m)).or_else(|| nook_at(k, from)) } else { None };
        let source = if i == 0 { k.p(34.0, 605.0) } else { from };
        let packet = i.checked_sub(1).map(|j| spores[j]);
        let roll = (miniquad::date::now() * 1000.0) as u64;
        match grow_from_tray(save, packet, aim, roll) {
            TrayAction::Planted(nook) => {
                sfx::play("pour-mana");
                store.write(save);
                ui.planted = Some((get_time(), nook, source));
                ui.pick = nook;
            }
            TrayAction::Open(event) => {
                crate::log::log("plate_refused", "reason=short_on_pour");
                return Some(event);
            }
            TrayAction::Refused => {
                if let Some(nook) = aim.filter(|&j| save.caves.sleeps_till(j, save.progress.level(), &save.satchel.unlocked).is_some()) {
                    why_not(&nook_note(save, nook));
                } else {
                    why_not(if packet.is_some() { "spores need an empty patch of moss" } else { "the flask needs an empty crystal crevice" });
                }
                if dragged {
                    super::swish::float_home(i, from);
                }
            }
        }
    } else if !idle {
        super::parts::shelf_cancel();
    }
    None
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Station {
    Forge,
    Bench,
}

fn station_at(k: &Mock, p: Vec2, travel: Option<Vec2>) -> Option<Station> {
    for (at, station) in [(k.p(104.0, 252.0), Station::Forge), (k.p(USE_AT.0, USE_AT.1), Station::Bench)] {
        if p.distance(at) < 40.0 * k.m {
            return Some(station);
        }
    }
    let d = travel?;
    (d.x.abs() > 28.0 * k.m && d.y < 12.0 * k.m).then_some(if d.x < 0.0 { Station::Forge } else { Station::Bench })
}

/// `charms` is true when a crystal is ripe and its charm is awake.
fn stations(jw: &Jewels, k: &Mock, lifted: Option<Crystal>, charms: bool) {
    let m = k.m;
    let a = if lifted.is_some() { 1.0 } else { 0.45 };
    let forge = k.p(104.0, 252.0);
    let bench = k.p(USE_AT.0, USE_AT.1);
    jw.glow(forge, 32.0 * m, fade(LAMP, 0.48 * a));
    jw.glow(bench, 33.0 * m, fade(THREAD_PINK, 0.4 * a));
    let (fw, f) = (70.0 * m, super::barn::prop(super::barn::prop::FORGE));
    draw_texture_ex(&f, forge.x - fw / 2.0, forge.y - fw * 383.0 / 398.0 / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(fw, fw * 383.0 / 398.0)), ..Default::default() });
    // both bench pictures are one table on different canvases: line their table tops up (y 135 of 397, 58 of 318)
    let (bw, bench_art, top) = (74.0 * m, super::barn::prop(super::barn::prop::BENCH + charms as usize), if charms { 58.0 } else { 135.0 });
    let h = bench_art.height() * (bw / bench_art.width());
    draw_texture_ex(&bench_art, bench.x - bw / 2.0, bench.y + 9.0 * m - top * bw / bench_art.width(), WHITE, DrawTextureParams { dest_size: Some(vec2(bw, h)), ..Default::default() });
    if lifted.is_some() {
        ui::light::dot(forge - vec2(0.0, 6.0 * m), 2.0 * m, LAMP);
    }
    if let Some(c) = lifted {
        for (at, word) in [(forge, "moon forge"), (bench, "a charm")] {
            text(Style::Caption.px(12.0 * m).tint(SILVER), word, at + vec2(0.0, 35.0 * m), 0.5);
            let start = k.p(195.0, 283.0);
            let arc: Vec<_> = (0..=16)
                .map(|i| {
                    let u = i as f32 / 16.0;
                    start.lerp(at, u) - vec2(0.0, 15.0 * m * (u * std::f32::consts::PI).sin())
                })
                .collect();
            dotted(&arc, 6.0 * m, m, fade(SILVER, 0.8));
        }
        let reward = caves::forge_colour(c).map_or_else(|| format!("choose {MANA}"), |colour| format!("+{POUR} {}", colour_name(colour)));
        text(Style::Caption.px(12.0 * m).tint(LAMP), &reward, forge + vec2(0.0, 50.0) * m, 0.5);
    }
}

fn use_lifted(ui: &mut CavesUi, save: &mut Save, store: &Store, k: &Mock, i: usize, press: bool) {
    let pointer = pointer();
    let (pos, travel) = if press {
        if pointer.distance(k.p(195.0, 281.0)) < 37.0 * k.m {
            ui.lift_press = Some((pointer, pointer));
            return;
        }
        (pointer, None)
    } else {
        let Some((from, last)) = ui.lift_press else { return };
        if sweep::finger_down() {
            ui.lift_press = Some((from, pointer));
            return;
        }
        ui.lift_press = None;
        (last, Some(last - from))
    };
    ui.lifted = None;
    let Some(Bud::Crystal(c)) = save.caves.nooks[i].bud else { return };
    match use_station(save, i, station_at(k, pos, travel)) {
        Some(CrystalUse::Choose) => ui.diamond = Some(i),
        Some(CrystalUse::Melt(melt)) => finish_melt(ui, save, store, i, c, melt),
        Some(CrystalUse::Charm(charm, shimmer)) => {
            reveal_shimmer(save, shimmer);
            store.write(save);
            ui.moment = Some((get_time(), i, c, charm));
        }
        Some(CrystalUse::Refused) => {
            let reason = refusal(save, c);
            crate::log::log("plate_refused", &format!("reason={reason}"));
            if reason == "no_charm" {
                why_not(&format!("the charm bench is napping till Challenge {}", caves::charms_wake()));
            } else {
                why_not(&format!("satchel full · use a charm or melt it to {MANA}"));
            }
        }
        None => {}
    }
}

fn finish_melt(ui: &mut CavesUi, save: &Save, store: &Store, i: usize, crystal: Crystal, melt: Melt) {
    reveal_shimmer(save, melt.shimmer);
    crate::log::log("melt", &format!("crystal={crystal:?} colour={} paid={} shimmer={}", colour_name(melt.colour), melt.paid, melt.shimmer));
    store.write(save);
    ui.melt = Some((get_time(), melt));
    ui.moment = Some((get_time(), i, crystal, caves::charm_of(crystal)));
}

/// Only the back locket and six colour lockets take input while the diamond is waiting.
fn diamond_choice(ui: &mut CavesUi, save: &mut Save, store: &Store, jw: &Jewels, k: &Mock, art: [&Plants; 3], i: usize) {
    let now = get_time() as f32;
    if header(jw, k, "moon forge", true, None) {
        ui.diamond = None;
        return;
    }
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    cave(jw, k, big, if motion::reduced() { 0.0 } else { now });
    super::cup::draw_stage(art, Bud::Crystal(Crystal::Diamond), Stage::Bloom, k.p(195.0, 372.0), 124.0 * k.m);
    text(Style::Label.px(17.0 * k.m).tint(SILVER), &format!("choose your {MANA}"), k.p(195.0, 572.0), 0.5);
    for colour in 0..6u8 {
        let at = k.p(91.0 + 104.0 * (colour % 3) as f32, 632.0 + 100.0 * (colour / 3) as f32);
        let tap = Locket::new(at, 26.0 * k.m, colour as usize).label(colour_name(colour)).draw(jw, &|c| jw.draw(colour, c, 16.0 * k.m, now, 0, Pose::default())).tapped;
        if tap {
            ui.diamond = None;
            if let Some(melt) = save.melt_crystal(i, colour) {
                finish_melt(ui, save, store, i, Crystal::Diamond, melt);
            }
            return;
        }
    }
}

fn nook_input(ui: &mut CavesUi, save: &mut Save, store: &Store, k: &Mock, press: bool) -> Option<Event> {
    let pos = pointer();
    let mut sweep = ui.sweep.take();
    if let Some(i) = nook_at(k, pos).filter(|_| press && sweep.is_none()) {
        ui.pick = i;
        ui.helping = save.caves.can_help(i, &save.garden);
    }
    let help = ui.helping;
    let eligible: [bool; NOOKS] = std::array::from_fn(|i| if help { save.caves.can_help(i, &save.garden) } else { i >= CRYSTAL_NOOKS && save.caves.ready(i) });
    let over = |p| nook_at(k, p).filter(|&i| eligible[i]);
    let f = sweep::drive(&mut sweep, press, pos, sweep::finger_down(), 77.0 * k.m, over, |i| {
        if help {
            if save.caves.help(i, &mut save.garden) {
                ui.helped.push((i, get_time()));
                sfx::play("pour-mana");
                store.write(save);
            }
        } else {
            pick_mushroom(ui, save, store, i, nook_seat(k, i) - vec2(0.0, 18.0 * k.m), 50.0);
        }
        true
    });
    if f.began && help {
        ui.helped.clear();
    }
    if f.lifted == Some(true) {
        if help {
            let n = ui.helped.len();
            if n > 0 {
                crate::log::log("rush", &format!("n={n} via=sweep"));
            }
        }
        if !save.swiped {
            save.swiped = true;
            store.write(save);
        }
    }
    if f.lifted == Some(false) {
        let i = ui.pick;
        if help {
            why_not(&nook_note(save, i));
        } else {
            pick_mushroom(ui, save, store, i, nook_seat(k, i) - vec2(0.0, 18.0 * k.m), 50.0);
        }
    }
    ui.sweep = sweep;
    ui.sweeping = f.active;
    if let Some(i) = nook_at(k, pos).filter(|&i| press && !eligible[i]) {
        if save.caves.ready(i) {
            ui.lifted = Some(i);
        } else {
            let has_seed = i < CRYSTAL_NOOKS || save.garden.seeds.iter().any(|s| s.grows_in_caves());
            if short_on_pour(has_seed, save.garden.mana[VIOLET]) && open_nook(save, i >= CRYSTAL_NOOKS, Some(i)) == Some(i) {
                crate::log::log("plate_refused", "reason=short_on_pour");
                return Some(Event::OpenLevel);
            }
            if i >= CRYSTAL_NOOKS
                && save.caves.nooks[i].bud.is_none()
                && save.progress.level() >= caves::mushrooms_wake()
                && !save.garden.seeds.iter().any(|s| s.grows_in_caves())
            {
                crate::log::log("plate_refused", "reason=no_seed");
            }
            why_not(&nook_note(save, i));
        }
    }
    None
}

/// A nook tap with something to plant but too little violet sends her to a board to earn it.
fn short_on_pour(has_seed: bool, violet: u32) -> bool {
    has_seed && violet < POUR
}

fn draw_nooks(ui: &CavesUi, save: &Save, jw: &Jewels, k: &Mock, art: [&Plants; 3], moving: Option<(f32, usize, Crystal, usize)>) {
    let m = k.m;
    for i in 0..NOOKS {
        let seat = nook_seat(k, i);
        if i < CRYSTAL_NOOKS {
            draw_ellipse(seat.x, seat.y + 2.0 * m, 20.0 * m, 4.8 * m, 0.0, CAVE_MOUTH);
        } else if save.caves.nooks[i].bud.is_some() {
            locket_ground(seat - vec2(0.0, 10.8 * m), 24.0 * m, false);
        }
        let Some(bud) = save.caves.nooks[i].bud else {
            if let Some(lv) = save.caves.sleeps_till(i, save.progress.level(), &save.satchel.unlocked) {
                icon::draw(Icon::Moon(icon::Phase::CRESCENT), seat - vec2(0.0, 18.0 * m), 16.0 * m, LABEL);
                let gate = if i < CRYSTAL_NOOKS { format!("Challenge {lv}") } else { format!("level {lv}") };
                text(Style::Caption.px(11.0 * m).tint(LABEL).fit(&gate, 67.0 * m), &gate, seat - vec2(0.0, 35.0 * m), 0.5);
                dash_seat(seat, m, LABEL);
            }
            continue;
        };
        let floating = ui.lifted == Some(i) || moving.is_some_and(|(t, j, ..)| i == j && t < 3.0);
        let at = if floating {
            dash_seat(seat, m, LAMP);
            k.p(195.0, 303.0) + ui.lift_press.map_or(Vec2::ZERO, |(from, last)| last - from)
        } else {
            seat
        };
        let height = if i < CRYSTAL_NOOKS { 60.0 } else { 50.0 };
        if save.caves.ready(i) {
            jw.glow(at - vec2(0.0, 16.0 * m), 36.0 * m, fade(tint_of(Some(bud)), 0.55));
            jewel::sparkle(at + vec2(22.0, -34.0) * m, 5.0 * m, 0.0, SILVER);
        }
        let st = if floating { Stage::Bloom } else { stage(&save.caves, i) };
        let landing = ui.planted.filter(|&(start, j, _)| j == i && get_time() - start < 0.75 && !motion::reduced());
        let scale = landing.map_or(1.0, |(start, _, _)| pop((get_time() - start) as f32, 0.42, 0.28));
        if scale > 0.0 {
            grown(art, bud, st, at, scale * super::cup::bloom_h_fit(art, bud, height * m, 55.0 * m));
        }
        if let Some((_, start)) = ui.helped.iter().find(|&&(j, _)| j == i).copied() {
            let u = (get_time() - start) as f32;
            if u < 1.0 {
                text(
                    Style::Body.px(13.0 * m).tint(fade(BUTTER, 1.0 - u)),
                    &format!("+{} min", coven_meta::garden::WATER_MIN),
                    seat - vec2(0.0, (35.0 + 14.0 * u) * m),
                    0.5,
                );
            }
        }
    }
}

fn draw_planting(ui: &CavesUi, save: &Save, jw: &Jewels, k: &Mock, art: [&Plants; 3]) {
    let m = k.m;
    if let Some((start, i, from)) = ui.planted {
        let t = (get_time() - start) as f32;
        if t < 1.8 {
            let to = nook_seat(k, i);
            if t < 0.42 && !motion::reduced() {
                let u = ease(t / 0.42);
                let at = from.lerp(to, u) - vec2(0.0, 40.0 * m * (u * std::f32::consts::PI).sin());
                if let Some(Bud::Plant(s)) = save.caves.nooks[i].bud {
                    spore_packet(art, at, (1.0 - u * 0.6) * m, s);
                } else {
                    let stream: Vec<_> = (0..=20)
                        .map(|j| {
                            let u = j as f32 / 20.0 * u;
                            from.lerp(to, u) - vec2(0.0, 40.0 * m * (u * std::f32::consts::PI).sin())
                        })
                        .collect();
                    dotted(&stream, 6.0 * m, 1.8 * m, mix(GEMS[VIOLET], WHITE, 0.32));
                    jw.glow(at, 18.0 * m, GEMS[VIOLET]);
                }
            }
            if (0.42..0.76).contains(&t) && i >= CRYSTAL_NOOKS && !motion::reduced() {
                crate::ui::plant_fx::soil_puff(jw, to, (t - 0.42) / 0.34, 0.52, m);
            }
            text(Style::Label.px(14.0 * m).tint(SILVER), if i < CRYSTAL_NOOKS { "a crystal starts" } else { "a mushroom starts" }, k.p(195.0, 556.0), 0.5);
        }
    }
}

pub fn draw(kit: &Kit, ui: &mut CavesUi, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, art, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let e = ui.clock.elapsed();
    if std::mem::take(&mut ui.fresh) {
        ui.pick = first_ready(&save.caves, ui.pick);
        let locked = save
            .caves
            .nooks
            .iter()
            .enumerate()
            .filter(|(i, n)| save.caves.ready(*i) && matches!(n.bud,Some(Bud::Crystal(c)) if caves::charm_for(c,&save.satchel.unlocked).is_none()))
            .count();
        if locked > 0 {
            crate::log::log("crystal_ready_locked", &format!("n={locked}"));
        }
    }
    if let Some(i) = ui.diamond {
        diamond_choice(ui, save, store, jw, &k, art, i);
        return None;
    }
    let mut moving = moment(ui, save);
    let mut melting = melt_t(ui);
    let revealing = super::recipe_reveal::showing() && !ui.sweeping && ui.crops.is_empty();
    let idle = moving.is_none() && melting.is_none() && !revealing;
    let lifted = ui.lifted;
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let counter = melting.map_or((PURPLE, save.garden.mana[VIOLET]), |(t, melt)| (melt.colour, forge_count(t, melt.before, melt.paid)));
    let mut ev = header(jw, &k, "the caves", true, Some(counter)).then_some(Event::Back);
    stage::part(1, k.r(8.0, 84.0, 374.0, 496.0));
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    cave(jw, &k, big, if motion::reduced() { 0.0 } else { now });
    let press = idle && crate::pressed();
    if let Some(i) = lifted {
        use_lifted(ui, save, store, &k, i, press);
        moving = moment(ui, save);
        melting = melt_t(ui);
        ev = None;
    } else if idle {
        ev = nook_input(ui, save, store, &k, press).or(ev);
    }
    let crystal = ui.lifted.and_then(|i| save.caves.nooks[i].bud).and_then(|b| if let Bud::Crystal(c) = b { Some(c) } else { None });
    let ripe = save.caves.nooks.iter().enumerate().any(|(i, n)| save.caves.ready(i) && matches!(n.bud, Some(Bud::Crystal(c)) if caves::charm_for(c, &save.satchel.unlocked).is_some()));
    stations(jw, &k, crystal, ripe);
    draw_nooks(ui, save, jw, &k, art, moving);
    if idle && !save.swiped && !ui.sweeping && crystal.is_none() && !motion::reduced() {
        let spots: Vec<_> = (CRYSTAL_NOOKS..NOOKS).filter(|&i| save.caves.ready(i)).map(|i| nook_seat(&k, i) - vec2(0.0, 20.0 * m)).collect();
        place::ghost(jw, &spots, e, m, now);
    }
    if let Some(c) = crystal {
        text(Style::Label.px(14.0 * m).tint(SILVER), &format!("{} · swish it to the forge or the bench", bud_name(Bud::Crystal(c))), k.p(195.0, 556.0), 0.5);
    } else {
        draw_planting(ui, save, jw, &k, art);
    }
    let actions = idle && lifted.is_none() && crystal.is_none();
    stage::part(2, k.r(0.0, 580.0, 390.0, 111.0));
    ev = spore_tray(ui, save, jw, &k, art, store, actions).or(ev);
    let pantry = k.p(350.0, 629.0);
    if draw_harvests(&mut ui.crops, jw, art, pantry, coven_meta::wake::woken(save, coven_meta::wake::Wake::Table).then_some(save.garden.food.len()), None, m) && actions {
        ev = Some(Event::OpenFeed);
    }
    stage::part(3, k.r(8.0, 699.0, 374.0, 123.0));
    if actions && show_play(save) && Plate::new(k.r(20.0, 700.0, 350.0, 52.0), "play", VIOLET).draw(jw).tapped {
        crate::log::log("plate_refused", "reason=short_on_pour");
        ev = Some(Event::OpenLevel);
    }
    if let Some((t, melt)) = melting {
        melt_moment(jw, &k, big, t, melt, now);
    } else if let Some((t, _, _, charm)) = moving {
        magic_moment(jw, &k, big, save, charm, t, now);
    }
    if revealing {
        ui::voice::hush();
        super::recipe_reveal::draw(jw, &k, art, pantry);
        return None;
    }
    ev
}

fn show_play(save: &Save) -> bool {
    save.garden.mana[VIOLET] < POUR && !save.garden.seeds.iter().any(|s| s.grows_in_caves())
}

fn dash_seat(c: Vec2, m: f32, tint: Color) {
    let points: Vec<_> = (0..24).map(|i| c + Vec2::from_angle(i as f32 * TAU / 24.0) * vec2(22.0, 5.0) * m).collect();
    dotted_ring(&points, 4.0 * m, m, tint);
}

/// Her line when a violet-attuned focus's shimmer crystal lands (#449).
fn reveal_shimmer(save: &Save, shimmer: bool) {
    if let Some(line) = save.luck.reveal(PURPLE, shimmer, "a shimmer crystal") {
        speak(&line, pointer());
    }
}

/// The melt's clock and what it pays, while it runs: (seconds in, mana deposited).
fn melt_t(ui: &mut CavesUi) -> Option<(f32, Melt)> {
    let (start, melt) = ui.melt?;
    let t = ui.clock.pinned.unwrap_or((get_time() - start) as f32 + CHOOSE);
    if t >= MELT_END && ui.clock.pinned.is_none() {
        ui.melt = None;
        return None;
    }
    Some((t, melt))
}

#[derive(Debug, PartialEq)]
enum CrystalUse {
    Choose,
    Melt(Melt),
    Charm(usize, bool),
    Refused,
}

/// Dropping a lifted crystal at a station commits its reward once. Cancelling leaves the grown nook as it was.
fn use_station(save: &mut Save, i: usize, station: Option<Station>) -> Option<CrystalUse> {
    match station? {
        Station::Forge => {
            let Bud::Crystal(c) = save.caves.nooks[i].bud.filter(|_| save.caves.ready(i))? else { return None };
            match caves::forge_colour(c) {
                Some(colour) => save.melt_crystal(i, colour).map(CrystalUse::Melt),
                None => Some(CrystalUse::Choose),
            }
        }
        Station::Bench => Some(save.bench_crystal(i).map_or(CrystalUse::Refused, |(charm, shimmer)| CrystalUse::Charm(charm, shimmer))),
    }
}

/// The header keeps its previous balance until the first mote lands, then counts up as each arrives.
fn forge_count(t: f32, old: u32, paid: u32) -> u32 {
    let landed = (0..MOTES).filter(|&j| t >= POUR_AT + 0.12 * j as f32 + 0.8).count() as u32;
    old.saturating_add(paid * landed / MOTES as u32)
}

/// Why the bench refuses crystal `c`: no unlocked charm for it comes before a full satchel.
fn refusal(save: &Save, c: Crystal) -> &'static str {
    if caves::charm_for(c, &save.satchel.unlocked).is_none() {
        "no_charm"
    } else {
        "satchel_full"
    }
}

/// Picks the ripe mushroom in nook `i` and sends it flying from `from` into the pantry.
fn pick_mushroom(ui: &mut CavesUi, save: &mut Save, store: &Store, i: usize, from: Vec2, height: f32) {
    if let Some(s) = save.caves.pick(i, &mut save.garden) {
        super::garden::teach(save, Bud::Plant(s));
        store.write(save);
        let v = &mut ui.crops;
        PickedCrop::record(v, Bud::Plant(s), from, height);
        let pop = if v.len() <= 1 { "pop-1" } else { "pop-2" };
        PickedCrop::pop_last(v, pop); // plays as it lifts, like the sweep (#1265)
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

/// Rock walls, stalactites, spores and the two ledges inside the arch.
fn cave(jw: &Jewels, k: &Mock, r: Rect, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let tint = GEMS[VIOLET];
    let ledge = k.p(195.0, 372.0);
    let heart = ledge - vec2(0.0, 70.0 * m);
    let pulse = 0.85 + 0.15 * (now * 1.3).sin();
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
    let pool = k.p(301.0, 513.0);
    let src = pts[24] + vec2((r.center().x - pts[24].x) * 0.06, 40.0 * m);
    let drip = (now / 2.6).fract();
    if drip < 0.35 {
        let p = src.lerp(pool, (drip / 0.35).powi(2));
        draw_circle(p.x, p.y, 2.2 * m, fade(DRIP, 0.8));
    }
    let fl = r.bottom() - 52.0 * m;
    quad(
        vec2(r.right() - 3.0 * m, r.bottom()),
        vec2(r.x + 3.0 * m, r.bottom()),
        vec2(r.x + 3.0 * m, fl),
        vec2(r.right() - 3.0 * m, fl),
        FLOOR_FRONT,
        FLOOR_BACK,
    );
    // crystal clusters in the walls, twinkling
    for (cx, cy, s, g) in [(0.12f32, 300.0, 1.0, VIOLET), (0.86, 218.0, 0.8, 4), (0.9, 350.0, 0.6, VIOLET), (0.12, 222.0, 0.55, 4)] {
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
    // A rock shelf with a slightly irregular rim, and the moss-covered floor down to the pool.
    let shelf = [
        (64.0, 377.0),
        (78.0, 372.0),
        (122.0, 368.0),
        (164.0, 369.0),
        (210.0, 366.0),
        (270.0, 369.0),
        (326.0, 377.0),
        (320.0, 398.0),
        (276.0, 402.0),
        (209.0, 404.0),
        (136.0, 402.0),
        (70.0, 397.0),
    ]
    .map(|(x, y)| k.p(x, y));
    crate::blockers::fan(k.p(195.0, 385.0), &shelf, LEDGE_SIDE);
    outline(&shelf, m, fade(LEDGE_HI, 0.86));
    let moss = [
        (55.0, 497.0),
        (85.0, 487.0),
        (122.0, 478.0),
        (167.0, 475.0),
        (206.0, 476.0),
        (259.0, 480.0),
        (303.0, 487.0),
        (335.0, 496.0),
        (335.0, 527.0),
        (55.0, 527.0),
    ]
    .map(|(x, y)| k.p(x, y));
    crate::blockers::fan(k.p(195.0, 502.0), &moss, mix(MOSS, STALAGMITE, 0.67));
    for pair in moss[..8].windows(2) {
        ui::light::line(pair[0], pair[1], m, fade(MOSS_HI, 0.55));
    }
    draw_ellipse(pool.x, pool.y, 25.0 * m, 6.0 * m, 0.0, OUTLINE);
    draw_ellipse(pool.x, pool.y, 24.0 * m, 5.0 * m, 0.0, POOL);
    draw_ellipse(pool.x + 6.0 * m, pool.y - 1.0 * m, 11.0 * m, 3.0 * m, 0.0, fade(tint, 0.35 * pulse));
    if drip >= 0.35 {
        let u = (drip - 0.35) / 0.65;
        for (lag, d) in [(0.0, 1.0), (0.25, 0.7)] {
            let uu = (u - lag).max(0.0);
            draw_ellipse_lines(pool.x, pool.y, 23.0 * m * uu, 4.0 * m * uu, 0.0, 1.2 * m, fade(DRIP, 0.6 * d * (1.0 - uu)));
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

/// "Use its magic" over the hero `r`: the crystal hums, it lifts and pours a stream of liquid starlight into the charm
/// bench, which fills and bursts out its "+1" `charm`, and the crystal settles back as a baby.
fn magic_moment(jw: &Jewels, k: &Mock, r: Rect, save: &Save, charm: usize, t: f32, now: f32) {
    let m = k.m;
    let heart = vec2(r.center().x, k.p(0.0, 299.0).y);
    if motion::reduced() {
        let at = k.p(USE_AT.0, USE_AT.1);
        jw.glow(at, 34.0 * m, fade(LAMP, 0.42));
        jw.item(charm, at, 19.0 * m, 0.0);
        text(Style::Caption.px(14.0 * m).tint(LAMP), &format!("+1 {}", NAMES[charm]), at + vec2(0.0, 38.0 * m), 0.5);
        return;
    }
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
        let why = format!("the {} is napping till Challenge {} \u{2728}", NAMES[charm], UNLOCK_AT[charm]);
        let state = if awake { State::Normal } else { State::Locked { why: &why, at_level: None } };
        // nothing waits for a tap here, so the bench stays asleep: it must not squash or tick mid-pour (#877)
        control::asleep(true, || Locket::new(p, rr, 2).ring(t > 1.4).state(state).draw(jw, &|q| jw.item(charm, q, rr * 0.72, now)));
        if brim > 0.0 {
            jw.glow(p, rr * 2.2, fade(STARSHINE, 0.5 * brim));
            draw_arc(p.x, p.y, 40, rr + 5.0 * m, -90.0, 2.6 * m, 360.0 * brim, STARSHINE);
        }
        let label = if awake { USES.to_string() } else { format!("{USES} \u{b7} Challenge {}", UNLOCK_AT[charm]) };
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
        text(
            Style::Number.px(17.0 * m).tint(fade(STARSHINE, a)),
            &format!("+1 {}", NAMES[charm]),
            vec2(bench.x - 30.0 * m, bench.y + (60.0 - 16.0 * bu) * m),
            0.5,
        );
    }
}

/// A mote `u` (0 to 1) along the pour's arc from `from` to `to`: the moon forge's melt, and the jars' thank-you (#1378).
pub(super) fn pour_arc(from: Vec2, to: Vec2, u: f32, m: f32) -> Vec2 {
    from.lerp(to, ease(u)) - vec2(0.0, 20.0 * m * (u * std::f32::consts::PI).sin())
}

/// A crystal pours its mana into the header counter. Calm pages shows the receipt without flying motes.
fn melt_moment(jw: &Jewels, k: &Mock, r: Rect, t: f32, melt: Melt, now: f32) {
    let m = k.m;
    let calm = ui::motion::reduced();
    let heart = vec2(r.center().x, k.p(0.0, 299.0).y);
    let forge = k.p(104.0, 252.0);
    let tip = k.p(326.0, 45.0);
    let tint = LIGHT[melt.colour as usize];
    if t > LAND { return; }
    let up = pop(t, 1.3, 0.4) * (1.0 - ease((t - 3.8) / 0.3));
    if up > 0.0 {
        let rr = 24.0 * m * up;
        control::asleep(true, || {
            Locket::new(forge, rr, 2).ring(true).draw(jw, &|q| icon::draw(Icon::Moon(icon::Phase::CRESCENT), q, rr * 1.1, fade(LAMP, 1.0)))
        });
        text(
            Style::Caption.px(12.0 * m).tint(fade(SILVER, ease((t - 1.6) / 0.3) * (1.0 - ease((t - 2.7) / 0.2)))),
            "moon forge",
            vec2(forge.x, forge.y + rr + 18.0 * m),
            0.5,
        );
        jw.glow(forge, rr * 2.2, fade(tint, 0.3 * up));
    }
    // the crystal's light flows up into the forge
    if !calm && (1.7..POUR_AT).contains(&t) {
        let fade_in = ((t - 1.7) / 0.2).min(1.0) * ((POUR_AT - t) / 0.2).min(1.0);
        for i in 0..18 {
            let u = ((t - 1.7) * 1.5 + i as f32 / 18.0).fract();
            let q =
                (heart - vec2(0.0, 26.0 * m)).lerp(forge, u) + vec2((u * 9.0 + now * 6.0 + i as f32).sin() * 5.0 * m * (u * std::f32::consts::PI).sin(), 0.0);
            jw.glow(q, (4.0 - 1.5 * u) * m, fade(tint, 0.9 * fade_in));
        }
    }
    // the pour: four wisps tumble around the forge, five motes arc into the counter, each on a faint trail
    let pu = (t - POUR_AT) / 1.0;
    if !calm && (0.0..1.0).contains(&pu) {
        for j in 0..4 {
            let dir = Vec2::from_angle(j as f32 * TAU / 4.0 + 0.7);
            let q = forge + dir * 34.0 * m * ease(pu) + vec2(0.0, 36.0 * m * pu * pu);
            jw.glow(q, 5.0 * m, fade(tint, 1.0 - pu * pu));
        }
    }
    if !calm {
        for j in 0..MOTES {
            let u = (t - POUR_AT - 0.12 * j as f32) / 0.8;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let at = |u: f32| pour_arc(forge, tip, u, m);
            for back in 1..=3 {
                let tu = u - 0.06 * back as f32;
                if tu > 0.0 {
                    let q = at(tu);
                    jw.glow(q, (5.0 - back as f32 * 0.9) * m, fade(tint, 0.5 / back as f32));
                }
            }
            jw.draw(melt.colour, at(u), 7.0 * m, now, 0, Pose::default());
        }
    }
    // The coloured payout rises beside the forge.
    let bu = (t - POUR_AT) / 1.1;
    if (0.0..1.0).contains(&bu) {
        let a = (1.0 - bu) * ease(bu * 5.0);
        text(
            Style::Number.px(20.0 * m).tint(fade(tint, a)),
            &format!("+{} {}", melt.paid, colour_name(melt.colour)),
            vec2(forge.x + 48.0 * m, forge.y - (4.0 + 18.0 * bu * if calm { 0.0 } else { 1.0 }) * m),
            0.5,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::caves::Nook;

    #[test]
    fn a_seeded_nook_tap_short_of_violet_opens_a_board() {
        let _serial = crate::ui::local::serial();
        assert!(short_on_pour(true, POUR - 1));
        assert!(!short_on_pour(true, POUR));
        assert!(!short_on_pour(false, 0));
    }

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
    fn the_forge_counts_up_as_shards_land_and_settles_on_the_new_balance() {
        let _serial = crate::ui::local::serial();
        let counts: Vec<u32> = (0..60).map(|i| forge_count(i as f32 * 0.1, 340, 30)).collect();
        assert_eq!((counts[0], counts[59]), (340, 370));
        assert!(counts.windows(2).all(|w| w[0] <= w[1]) && counts.contains(&352), "it climbs mote by mote");
    }

    #[test]
    fn choosing_the_diamond_forge_keeps_it_ripe_until_the_colour_is_tapped() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.caves.receive(Crystal::Diamond);
        let before = save.to_json();
        assert_eq!(use_station(&mut save, 0, Some(Station::Forge)), Some(CrystalUse::Choose));
        assert_eq!(save.to_json(), before, "backing out leaves the entire save intact");
        let melt = save.melt_crystal(0, coven_meta::garden::SUN).unwrap();
        assert_eq!(save.garden.mana[coven_meta::garden::SUN as usize], melt.paid);
        assert!(save.melt_crystal(0, coven_meta::garden::SUN).is_none(), "a second press cannot pay twice");
    }

    #[test]
    fn each_station_uses_the_lifted_crystal_and_a_cancel_leaves_it_ready() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let c = Crystal::Amethyst;
        let mut save = Save::new();
        save.satchel.unlock(u32::MAX);
        save.satchel.uses = Default::default();
        save.caves.nooks[1] = Nook { bud: Some(Bud::Crystal(c)), grown: caves::need(Bud::Crystal(c)), ..Default::default() };

        let initial = save.to_json();
        assert_eq!(use_station(&mut save, 1, station_at(&k, k.p(20.0, 500.0), None)), None);
        assert_eq!(save.to_json(), initial);
        let old = save.starshine;
        let Some(CrystalUse::Melt(melt)) = use_station(&mut save, 1, station_at(&k, k.p(104.0, 252.0), None)) else { panic!("forge tap melts") };
        assert_eq!(save.garden.mana[VIOLET], melt.before + melt.paid);
        assert_eq!(save.starshine, old);
        assert!(save.caves.nooks[1].regrowing && !save.caves.ready(1));

        save.caves.credit(caves::need(Bud::Crystal(c)));
        let charm = caves::charm_of(c);
        let old = save.satchel.uses[charm];
        let Some(CrystalUse::Charm(k, _)) = use_station(&mut save, 1, station_at(&k, k.p(244.0, 259.0), Some(vec2(49.0, -22.0)))) else {
            panic!("right swish sets the charm")
        };
        assert_eq!(k, charm);
        assert!(save.satchel.uses[charm] > old && !save.caves.ready(1));
    }

    #[test]
    fn one_sweep_across_the_moss_picks_both_ripe_mushrooms_and_leaves_the_bud() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let mut s = Save::new();
        let mush = Bud::Plant(Species::Glowcap);
        for (i, nook) in s.caves.nooks.iter_mut().skip(CRYSTAL_NOOKS).enumerate() {
            *nook = Nook { bud: Some(mush), grown: if i == 1 { 1 } else { caves::need(mush) }, ..Default::default() };
        }
        let before = s.garden.food.len();
        let positions = sweep::line_path(k.p(118.0, 459.0), k.p(272.0, 459.0));
        let mut sweep = None;
        for (j, p) in positions.iter().enumerate() {
            let ready: [bool; NOOKS] = std::array::from_fn(|i| i >= CRYSTAL_NOOKS && s.caves.ready(i));
            sweep::drive(
                &mut sweep,
                j == 0,
                *p,
                true,
                77.0,
                |p| nook_at(&k, p).filter(|&i| ready[i]),
                |i| {
                    assert_eq!(s.caves.pick(i, &mut s.garden), Some(Species::Glowcap));
                    true
                },
            );
        }
        assert_eq!(s.garden.food.len(), before + 2);
        assert!(s.caves.nooks[3].regrowing && s.caves.nooks[5].regrowing);
        assert_eq!(s.caves.nooks[4].grown, 1);
    }

    #[test]
    fn play_appears_only_when_the_tray_has_neither_a_pour_nor_a_packet() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.garden.mana[VIOLET] = POUR - 1;
        assert!(show_play(&save));
        save.garden.seeds.push(Species::Glowcap);
        assert!(!show_play(&save));
        save.garden.seeds.clear();
        save.garden.mana[VIOLET] = POUR;
        assert!(!show_play(&save));
    }

    #[test]
    fn tray_targets_only_an_empty_nook_of_the_right_kind() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        s.satchel.unlock(100);
        s.progress.xp = coven_meta::xp::xp_for(caves::mushrooms_wake());
        s.garden.mana[VIOLET] = POUR * 9;
        s.garden.seeds = vec![Species::Glowcap; 4];
        for (seed, indices) in [(None, [0, 2, 1]), (Some(Species::Glowcap), [3, 5, 4])] {
            let before = s.garden.mana[VIOLET];
            for (j, i) in indices.into_iter().enumerate() {
                let aim = match j { 0 => Some(if seed.is_some() { 0 } else { CRYSTAL_NOOKS }), 1 => Some(i), _ => None };
                assert_eq!(grow_from_tray(&mut s, seed, aim, 0), TrayAction::Planted(i));
            }
            assert_eq!(s.garden.mana[VIOLET], before - POUR * 3);
            let inventory = s.garden.clone();
            assert_eq!(grow_from_tray(&mut s, seed, None, 0), TrayAction::Refused);
            assert_eq!(s.garden, inventory);
        }
    }

    #[test]
    fn seeded_mushroom_nook_opens_play_when_short_and_plants_when_paid() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.progress.xp = coven_meta::xp::xp_for(caves::mushrooms_wake());
        let spore = Species::Morel;
        let target = Some(5);
        save.garden.mana[VIOLET] = 0;
        assert_eq!(grow_from_tray(&mut save, Some(spore), target, 0), TrayAction::Refused, "no seed has no Play route");
        save.garden.seeds.push(spore);
        let before = save.to_json();
        assert_eq!(grow_from_tray(&mut save, Some(spore), target, 0), TrayAction::Open(Event::OpenLevel));
        assert_eq!(save.to_json(), before, "keep the packet while she plays");
        save.garden.mana[VIOLET] = POUR;
        assert_eq!(grow_from_tray(&mut save, Some(spore), target, 0), TrayAction::Planted(5));
        assert_eq!(save.caves.nooks[5].bud, Some(Bud::Plant(spore)));
        assert_eq!(save.garden.mana[VIOLET], 0);
        assert!(!save.garden.seeds.contains(&spore));
    }

    #[test]
    fn sleeping_and_regrowing_nooks_explain_their_wait() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        assert_eq!(nook_note(&s, 0), format!("napping till Challenge {} ✨", caves::charms_wake()));
        let mushroom = nook_note(&s, CRYSTAL_NOOKS);
        assert!(mushroom.contains(&format!("level {}", caves::mushrooms_wake())) && mushroom.contains("more focus minutes"));
        s.caves.nooks[3] = Nook { bud: Some(Bud::Plant(Species::Enoki)), grown: 5, regrowing: true, ..Default::default() };
        assert_eq!(nook_note(&s, 3), format!("{} focused min to grow again", caves::MUSHROOM_MIN - 5));
    }
}
