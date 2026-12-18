//! The isle (#1387): one road of stars joins the rooms of the house to the outdoor places.
use crate::ui::motion;
use super::*;
use crate::ui::local::Local;
use crate::ui::light::{self, arc, ease, light};
use coven_meta::wake::{woken, Wake};
use coven_meta::research::Study;
use coven_meta::xp::{level_of, Place, Unlock};
use focus_done::PlaceExt;
use std::f32::consts::PI;

/// A spot: the place's name, its drawing's centre in mock px, and the drawing's scale.
type Spot = (&'static str, f32, f32, f32);
const OUTDOORS: [Spot; 4] = [
    ("garden", 318.0, 742.0, 1.14), ("barn", 304.0, 432.0, 1.0),
    ("caves", 92.0, 252.0, 0.92), (MOTH, 84.0, 434.0, 0.85),
];
const MOTH: &str = "moth tailor";
const ROOMS: [Spot; 5] = [
    ("research", 126.0, 576.0, 0.56),
    ("wardrobe", 71.0, 649.0, 0.53), ("record player", 181.0, 649.0, 0.54),
    ("table", 71.0, 737.0, 0.58), ("kitchen", 181.0, 737.0, 0.57),
];

/// The screen a spot opens; none for one not built yet.
fn opens(name: &str) -> Option<Event> {
    match name {
        "garden" => Some(Event::OpenGarden),
        "barn" => Some(Event::OpenBarn),
        "caves" => Some(Event::OpenCaves),
        "moth tailor" => Some(Event::OpenMoth),
        "kitchen" => Some(Event::OpenKitchen),
        "wardrobe" => Some(Event::OpenWardrobe),
        "record player" => Some(Event::OpenRecords),
        "research" => Some(Event::OpenResearch),
        "table" => Some(Event::OpenFeed),
        _ => None,
    }
}

/// Something waits to collect at the place `name`.
fn ready(name: &str, s: &coven_meta::Save) -> bool {
    let g = &s.garden;
    match name {
        "garden" => g.ready_pot().is_some(),
        "kitchen" => Place::Kitchen.ready(s),
        "caves" => Place::Caves.ready(s),
        "barn" => Place::Barn.ready(s),
        "table" => s.next_step(None) == coven_meta::next::Step::Feed,
        _ => false,
    }
}

/// The big plate's word and tap for `step` (#904, #1633): it names the real thing. Play is the caller's own "next challenge" or
/// "play", but says what it plays for when a restart is short of mana.
pub fn step_plate(save: &coven_meta::Save, step: coven_meta::next::Step) -> (String, Event) {
    use coven_meta::next::Step::*;
    match step {
        Play => (save.earn_colour().map_or("play".to_string(), |c| format!("play for {}", colour_name(c))), Event::OpenLevel),
        Kitchen => ("collect dinner".to_string(), Event::OpenKitchen),
        Harvest(pot) => ("harvest".to_string(), Event::OpenPotBloom(pot)),
        Plant => (save.plant_seed().map_or("plant".to_string(), |s| format!("plant {}", a_an(s.name()))), Event::OpenPot),
        Feed => ("give a snack".to_string(), Event::OpenFeed),
        Barn => ("collect eggs and more".to_string(), Event::OpenBarn),
        Caves => ("collect from the caves".to_string(), Event::OpenCaves),
        See(Wake::Charms) => ("come see your journeys".to_string(), Event::OpenCharms),
        See(w) => (format!("come see {}", match w { Wake::House => "the kitchen", Wake::Cart => "the moth cart", Wake::Table => "the tea table", Wake::Study => super::coop_study::THE_STUDY_NAME, Wake::Records => "the records", Wake::Wardrobe => "the wardrobe", _ => "the caves" }), Event::OpenIsle),
        Cook => (save.cook_dish().map_or("cook".to_string(), |d| format!("cook {}", d.name())), Event::OpenKitchen),
        // shortcut: FeedAnimals (#1548) isn't built, so Light stands in for it
        Light => ("light a lantern".to_string(), Event::OpenBarn),
        Sow => ("plant in the caves".to_string(), Event::OpenCaves),
        Study => (save.study_to_start().map_or("study".to_string(), |s| format!("study the {}", super::coop_study::title(s))), Event::OpenResearch),
        Build => (save.build_place().map_or("build".to_string(), |s| format!("build the {}", super::coop_study::title(s))), Event::OpenResearch),
    }
}

/// The step the big plate on the screen she is on holds (#1633): taken once, on the screen's first frame, and kept until she
/// leaves so the plate never changes under her finger. `win` asks for Win's `win_step`.
static HELD: Local<Option<coven_meta::next::Step>> = Local::new(None);

///
/// REST (#1687): with `now`, a spell or its break still running holds Play, no chore. FocusDone and BreakOver pass `None`: they
/// are the break itself, and their plates stay.
pub fn held(save: &coven_meta::Save, win: bool, now: Option<u64>) -> coven_meta::next::Step {
    HELD.with_borrow_mut(|h| *h.get_or_insert_with(|| match () {
        _ if now.is_some_and(|n| resting(save, n)) => coven_meta::next::Step::Play,
        _ if win => save.win_step(),
        _ => save.next_step(None),
    }))
}

/// A focus spell or its break is still running (#1687).
pub(crate) fn resting(save: &coven_meta::Save, now: u64) -> bool {
    save.focus.as_ref().is_some_and(|s| s.phase(now) != coven_meta::focus::Phase::Done)
}

/// The plate shows something else in place of the held step (Win's next challenge or focus, FocusDone's woken place):
/// hold what it shows, so leaving never counts a step she didn't see.
pub fn show(step: coven_meta::next::Step) {
    HELD.set(Some(step));
}

/// Whether `evs` tap the held step's plate (#1688): the frame notes it before the route runs, so a due card that swaps the
/// destination, or the Isle in between, doesn't change what she took.
pub fn plate_tapped(save: &coven_meta::Save, evs: &[Event]) -> bool {
    HELD.with_borrow(|h| h.is_some_and(|step| evs.contains(&step_plate(save, step).1)))
}

/// Leaving a screen: the step it held, if it took one, and forget it.
pub fn release() -> Option<coven_meta::next::Step> {
    HELD.take()
}

/// The wake a screen is the door of (#1633): entering it meets that place.
pub fn door(to: crate::screen::Screen) -> Option<Wake> {
    use crate::screen::Screen::*;
    Some(match to {
        KitchenPlace => Wake::House, MothCart => Wake::Cart, Feed => Wake::Table, Research => Wake::Study,
        Records => Wake::Records, Wardrobe => Wake::Wardrobe, CavesPlace => Wake::Caves,
        _ => return None,
    })
}

/// "a moonflower", "an apple": the article for a plant's name.
fn a_an(name: &str) -> String {
    format!("{} {name}", if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
}

/// A place's own big plate once its own job is done (#1633): the next step in the Isle, else back to play. None while the step
/// would only reopen the place itself (`own`).
pub fn place_plate(save: &coven_meta::Save, own: Event, now: u64) -> Option<(String, Event)> {
    let step = if resting(save, now) { coven_meta::next::Step::Play } else { save.next_step(Some(coven_meta::next::Hub::Isle)) };
    let (label, ev) = step_plate(save, step);
    (ev != own).then_some((label, ev))
}

/// A ready room or outdoor destination lights the Isle locket.
pub fn isle_ready(s: &coven_meta::Save) -> bool {
    OUTDOORS.iter().chain(&ROOMS).any(|&(name, ..)| awake(name, s) && ready(name, s))
}

fn wake_level(name: &str) -> Option<u32> {
    let place = match name {
        "research" => Place::Kitchen,
        _ => Place::by_name(name)?,
    };
    level_of(Unlock::Place(place))
}

/// The study that wakes the place `name` (#1545): learned, then built.
fn study_of(name: &str) -> Option<Study> {
    match name {
        "barn" => Some(Study::BarnPlans),
        "caves" => Some(Study::CavesMap),
        "wardrobe" => Some(Study::PatternBook),
        "record player" => Some(Study::RecordRoom),
        _ => None,
    }
}

pub(super) fn awake(name: &str, s: &coven_meta::Save) -> bool {
    match name {
        MOTH => coven_meta::shop::cart_open(s),
        "research" if !s.ladder => true,
        "table" => woken(s, Wake::Table),
        "research" => woken(s, Wake::Study),
        "record player" => woken(s, Wake::Records) && s.research.built(Study::RecordRoom),
        "wardrobe" => woken(s, Wake::Wardrobe) && s.research.built(Study::PatternBook),
        "garden" => woken(s, Wake::Garden),
        "caves" => woken(s, Wake::Garden) && woken(s, Wake::Caves) && s.research.built(Study::CavesMap),
        "kitchen" if !woken(s, Wake::House) => false,
        "barn" => woken(s, Wake::Garden) && s.research.built(Study::BarnPlans),
        _ => wake_level(name).is_none_or(|at| s.progress.level() >= at),
    }
}

/// Drawn at all (#1133): a ladder save draws only what has woken; an old save draws every spot, dotted when asleep.
fn shown(name: &str, s: &coven_meta::Save) -> bool {
    !s.ladder || awake(name, s)
}

static OPENED: Local<Option<f64>> = Local::new(None);

fn since_open() -> f32 {
    if motion::reduced() { return 1e3; }
    let now = get_time();
    let start = match motion::arrival() {
        (since, false) if since.is_finite() => now - since as f64,
        _ => OPENED.get().unwrap_or(now),
    };
    OPENED.set(Some(start));
    (now - start) as f32
}

/// A place's drawing as strokes about `c`, `s` screen px per drawing unit.
pub(crate) fn strokes(name: &str, c: Vec2, s: f32) -> Vec<Vec<Vec2>> {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match name {
        // the garden: its lancet arch, a little fence, a sprout
        "garden" => {
            let mut arch = vec![p(-34.0, 30.0), p(-34.0, -6.0)];
            arch.extend(arc(p(0.0, -6.0), 34.0 * s, 44.0 * s, PI, 2.0 * PI, 16));
            arch.push(p(34.0, 30.0));
            let mut v = vec![arch, vec![p(-46.0, 30.0), p(46.0, 30.0)]];
            for x in [-26.0, -13.0, 13.0, 26.0] {
                v.push(vec![p(x, 30.0), p(x, 16.0), p(x + 2.5, 12.0)]);
            }
            v.push(vec![p(-26.0, 22.0), p(26.0, 22.0)]);
            v.push(vec![p(0.0, 30.0), p(0.0, 0.0)]);
            v.push(arc(p(-8.0, 4.0), 8.0 * s, 6.0 * s, 0.0, -PI, 8));
            v.push(arc(p(8.0, 0.0), 8.0 * s, 7.0 * s, PI, 2.0 * PI, 8));
            v
        }
        // the barn: gambrel roof, the hayloft's round window, the big X door
        "barn" => vec![
            vec![p(-38.0, 32.0), p(-38.0, -6.0), p(-26.0, -28.0), p(0.0, -40.0), p(26.0, -28.0), p(38.0, -6.0), p(38.0, 32.0), p(-38.0, 32.0)],
            arc(p(0.0, -16.0), 7.0 * s, 7.0 * s, 0.0, 2.0 * PI, 14),
            vec![p(-16.0, 32.0), p(-16.0, 4.0), p(16.0, 4.0), p(16.0, 32.0)],
            vec![p(-16.0, 4.0), p(16.0, 32.0)],
            vec![p(16.0, 4.0), p(-16.0, 32.0)],
        ],
        // the caves: a dome of rock with three crystals growing inside
        "caves" => {
            let mut dome = arc(p(0.0, 30.0), 46.0 * s, 58.0 * s, PI, 2.0 * PI, 20);
            dome.push(p(-46.0, 30.0));
            let gem = |x: f32, h: f32, w: f32| vec![p(x - w, 30.0), p(x - w, 30.0 - h * 0.7), p(x, 30.0 - h), p(x + w, 30.0 - h * 0.7), p(x + w, 30.0), p(x - w, 30.0)];
            vec![dome, gem(-14.0, 30.0, 7.0), gem(4.0, 44.0, 9.0), gem(22.0, 24.0, 6.0)]
        }
        // the kitchen: a pot over three flames, with steam
        "kitchen" => {
            let mut pot = arc(p(0.0, -2.0), 24.0 * s, 20.0 * s, 0.0, PI, 14);
            pot.insert(0, p(26.0, -4.0));
            pot.push(p(-26.0, -4.0));
            let flame = |x: f32| vec![p(x - 6.0, 30.0), p(x - 4.0, 24.0), p(x, 18.0), p(x + 4.0, 24.0), p(x + 6.0, 30.0)];
            let steam = [arc(p(-6.0, -20.0), 4.0 * s, 6.0 * s, 0.0, PI, 6), arc(p(8.0, -24.0), 4.0 * s, 6.0 * s, PI, 2.0 * PI, 6)];
            let mut v = vec![pot, vec![p(-30.0, -4.0), p(30.0, -4.0)], flame(-12.0), flame(0.0), flame(12.0)];
            v.extend(steam);
            v
        }
        // the tea table: a round top on a pedestal, a teapot and a cup with steam
        "table" => {
            let mut pot = arc(p(-8.0, 4.0), 12.0 * s, 10.0 * s, PI, 2.0 * PI, 10);
            pot.insert(0, p(-20.0, 14.0));
            pot.push(p(4.0, 14.0));
            let cup = vec![p(14.0, 4.0), p(16.0, 14.0), p(26.0, 14.0), p(28.0, 4.0)];
            let steam = arc(p(21.0, -6.0), 3.0 * s, 5.0 * s, 0.0, PI, 6);
            vec![
                vec![p(-40.0, 14.0), p(40.0, 14.0)],
                vec![p(-34.0, 14.0), p(-34.0, 20.0), p(34.0, 20.0), p(34.0, 14.0)],
                vec![p(0.0, 20.0), p(0.0, 32.0)],
                vec![p(-18.0, 34.0), p(-8.0, 32.0), p(8.0, 32.0), p(18.0, 34.0)],
                pot,
                cup,
                steam,
            ]
        }
        // research: three test tubes in a rack
        "research" => {
            let tube = |x: f32| {
                let mut t = vec![p(x - 5.0, -26.0), p(x - 5.0, 18.0)];
                t.extend(arc(p(x, 18.0), 5.0 * s, 6.0 * s, PI, 0.0, 6));
                t.push(p(x + 5.0, -26.0));
                t
            };
            vec![tube(-14.0), tube(0.0), tube(14.0), vec![p(-26.0, -10.0), p(26.0, -10.0)], vec![p(-14.0, 6.0), p(-9.0, 6.0)], vec![p(-5.0, 0.0), p(5.0, 0.0)], vec![p(9.0, 10.0), p(19.0, 10.0)]]
        }
        // the wardrobe: a dress on its hanger, a star on the skirt
        "wardrobe" => {
            let mut hook = vec![p(0.0, -24.0), p(0.0, -29.0)];
            hook.extend(arc(p(4.0, -29.0), 4.0 * s, 4.0 * s, PI, 2.0 * PI, 6));
            let mut collar = arc(p(0.0, -12.0), 10.0 * s, 6.0 * s, 0.0, PI, 8);
            collar.reverse();
            vec![
                hook,
                vec![p(-26.0, -12.0), p(0.0, -24.0), p(26.0, -12.0), p(-26.0, -12.0)],
                vec![p(-10.0, -12.0), p(-15.0, -2.0), p(-8.0, 4.0), p(-26.0, 32.0), p(26.0, 32.0), p(8.0, 4.0), p(15.0, -2.0), p(10.0, -12.0)],
                collar,
                vec![p(-8.0, 4.0), p(8.0, 4.0)],
                vec![p(0.0, 12.0), p(2.0, 17.0), p(7.0, 19.0), p(2.0, 21.0), p(0.0, 26.0), p(-2.0, 21.0), p(-7.0, 19.0), p(-2.0, 17.0), p(0.0, 12.0)],
            ]
        }
        // the record player: a turntable, its record and label, the tone arm resting on it, a note rising
        "record player" => {
            let mut note = vec![p(18.0, -24.0), p(18.0, -40.0), p(26.0, -36.0)];
            note.splice(0..0, arc(p(15.0, -24.0), 3.5 * s, 2.8 * s, 0.0, 2.0 * PI, 8));
            vec![
                vec![p(-34.0, -14.0), p(34.0, -14.0), p(34.0, 30.0), p(-34.0, 30.0), p(-34.0, -14.0)],
                arc(p(-6.0, 8.0), 18.0 * s, 18.0 * s, 0.0, 2.0 * PI, 24),
                arc(p(-6.0, 8.0), 5.0 * s, 5.0 * s, 0.0, 2.0 * PI, 10),
                vec![p(26.0, -8.0), p(26.0, 14.0), p(8.0, 20.0)],
                note,
            ]
        }
        // the moth tailor's cart: a domed canopy over the lantern shelf, two spoked wheels, a tongue, the moth perched on top
        "moth tailor" => {
            let mut canopy = arc(p(0.0, -6.0), 40.0 * s, 28.0 * s, PI, 2.0 * PI, 18);
            canopy.insert(0, p(-40.0, -6.0));
            canopy.push(p(40.0, -6.0));
            let wheel = |x: f32| arc(p(x, 30.0), 8.0 * s, 8.0 * s, 0.0, 2.0 * PI, 12);
            let wings = |side: f32| arc(p(side * 7.0, -38.0), 7.0 * s, 4.0 * s, 0.0, 2.0 * PI, 10);
            vec![
                canopy,
                vec![p(-40.0, -6.0), p(-40.0, 22.0), p(40.0, 22.0), p(40.0, -6.0)],
                vec![p(-40.0, 10.0), p(40.0, 10.0)],
                vec![p(40.0, 16.0), p(60.0, 8.0)],
                wheel(-22.0),
                wheel(22.0),
                vec![p(-22.0, 22.0), p(-22.0, 38.0)],
                vec![p(22.0, 22.0), p(22.0, 38.0)],
                wings(-1.0),
                wings(1.0),
                vec![p(0.0, -44.0), p(0.0, -32.0)],
            ]
        }
        _ => vec![],
    }
}

/// The place's colour.
pub(crate) fn colour(name: &str) -> Color {
    GEMS[match name {
        "garden" => Gem::MINT,
        "barn" => Gem::SUN,
        "kitchen" => Gem::AMBER,
        "research" => Gem::SKY,
        "wardrobe" | "record player" => Gem::SKY,
        "table" => Gem::ROSE,
        "moth tailor" => Gem::ROSE,
        _ => Gem::VIOLET,
    }]
}

/// The live status line under an awake place.
fn status(name: &str, s: &coven_meta::Save, lit: bool) -> String {
    let g = &s.garden;
    match name {
        "garden" if lit => format!("{} ready to pick", (0..g.pots.len()).filter(|&i| g.pots[i].is_some() && g.bloom_in(i).is_some()).count()),
        "garden" => match g.pots.iter().filter(|p| p.is_some()).count() {
            0 if g.seeds.is_empty() => "win a challenge for a seed".into(),
            0 => "plant a seed".into(),
            n => format!("{n} growing"),
        },
        "kitchen" if lit => "dinner's ready".into(),
        "kitchen" => match s.kitchen.burners.iter().filter(|b| b.dish.is_some()).count() {
            0 => "all quiet".into(),
            n => format!("{n} cooking"),
        },
        "barn" | "caves" if ready(name, s) => "ready to collect".into(),
        "barn" => match dark_lanterns(s).as_slice() {
            [] => "all quiet".into(),
            [a] => format!("{}'s lantern is dark", super::barn::NAMES[*a as usize]),
            d => format!("{} lanterns dark", d.len()),
        },
        "caves" if nook_fillable(s) => "a nook is empty".into(),
        "table" if lit => "snack time".into(),
        "table" => "tea time".into(),
        "research" => match s.research.tubes.iter().filter(|t| t.study.is_some()).map(|t| coven_meta::research::STUDY_MIN - t.done_min).min() {
            Some(n) => format!("studying · {n} min to go"),
            None => "all quiet".into(),
        },
        "wardrobe" => format!("wearing {}", super::wardrobe::name_of(&s.bumbleina.clone().unwrap_or_default())),
        "record player" => {
            let owned = (0..coven_meta::records::TRACK_COUNT).filter(|&track| s.owns_record(track)).count();
            format!("{owned} records")
        },
        _ => "all quiet".into(),
    }
}

/// The arrived animals whose lantern is dark: they earn nothing until it is lit (#1026).
fn dark_lanterns(s: &coven_meta::Save) -> Vec<coven_meta::barn::Animal> {
    let lv = s.progress.level().max(coven_meta::barn::Animal::Hen.arrives());
    s.built_barn().map_or(vec![], |b| b.living(lv).filter(|&a| b.stall(a).lit == 0).collect())
}

/// Some empty Caves nook could be planted right now with what she holds.
fn nook_fillable(s: &coven_meta::Save) -> bool {
    (0..coven_meta::caves::NOOKS).any(|i| s.caves.clone().plant(i, &mut s.garden.clone(), 0, s.progress.level(), &s.satchel.unlocked).is_some())
}

/// The Barn's lantern is dark and she has the sun to light it, so the Isle lights the Barn like a ready one.
fn lightable(name: &str, s: &coven_meta::Save) -> bool {
    name == "barn" && s.garden.mana[coven_meta::barn::SUN as usize] >= coven_meta::barn::LIGHT_COST && !dark_lanterns(s).is_empty()
}

/// A sleeping place's tap bubble: how far off it is (one XP a focused minute), never the "wakes at level N" label.
fn wake_why(lv: u32, xp: u32, focus_min: u32) -> String {
    match coven_meta::xp::xp_for(lv).saturating_sub(xp) {
        n if n <= focus_min => "one more focus wakes it \u{2728}".into(),
        n => format!("{n} more focused minutes \u{2728}"),
    }
}

/// Draw and hit-test one named door, including its live collection or wake status.
fn place(jw: &Jewels, (name, x, y, sc): Spot, u: f32, s: &coven_meta::Save, ev: &mut Option<Event>) {
    let k = Mock::new();
    let (m, c) = (k.m, k.p(x, y));
    let now = if motion::reduced() { 0.0 } else { get_time() as f32 };
    let go = opens(name).filter(|_| awake(name, s));
    let can_collect = go.is_some() && ready(name, s);
    let col = if go.is_some() { colour(name) } else { SILVER };
    let lit = can_collect || (go.is_some() && lightable(name, s));
    if go.is_some() {
        jw.glow(c, 70.0 * sc * m, fade(col, 0.22 * (0.85 + 0.15 * (now * 1.3 + c.x * 0.05).sin()) * u));
    }
    if lit {
        // lantern = ready: a warm lamp glow breathing over it, a lamp sparkle at its top right
        jw.glow(c - vec2(0.0, 10.0 * m), (95.0 + 8.0 * (now * 2.2).sin()) * sc * m, fade(LAMP, 0.55 * u));
    }
    for (j, st) in strokes(name, c, sc * m).iter().enumerate() {
        let v = ((u - j as f32 * 0.05) / 0.7).clamp(0.0, 1.0);
        if go.is_some() {
            light(st, ease(v), col, 1.0, m * sc.min(0.78));
        } else {
            dotted(st, 5.0 * m, 1.1 * m, fade(SILVER, 0.5 * v));
        }
    }
    if name == MOTH && go.is_some() {
        // three lit lanterns under a rose scalloped canopy
        for x in [-30.0, -15.0, 0.0, 15.0, 30.0] {
            dotted(&arc(c + vec2(x, -6.0) * sc * m, 7.5 * sc * m, 5.0 * sc * m, 0.0, PI, 6), 3.5 * m, 1.0 * m, fade(PINK, 0.7 * u));
        }
        for x in [-18.0, 0.0, 18.0] {
            let at = c + vec2(x, 2.0) * sc * m;
            jw.glow(at, 12.0 * sc * m, fade(LAMP, 0.55 * u));
            light::dot(at, 3.0 * sc * m, fade(LAMP, u));
        }
    }
    if lit {
        jewel::sparkle(c + vec2(37.0, -44.0) * sc * m, 7.0 * m * u * (0.7 + 0.3 * (now * 2.6).sin()), 0.0, LAMP);
    }
    let room = ROOMS.iter().any(|sp| sp.0 == name);
    let (tx, ty, width) = match name {
        "research" => (178.0, y + 7.0, 66.0),
        "garden" => (x, 808.0, 138.0),
        "caves" => (x, 311.0, 150.0),
        "barn" => (x, 502.0, 150.0),
        MOTH => (x, 490.0, 136.0),
        _ => (x, y + 26.0, 86.0),
    };
    let a = ease((u - 0.4) / 0.6);
    let shown_name = match name { MOTH => "the moth tailor", "research" => super::coop_study::STUDY_NAME, "record player" => "records", "table" => "tea table", _ => name };
    let label = |y, size, line: &str, col| {
        let p = k.p(tx, y);
        if line.is_empty() { return; }
        let pen = Style::Label.px(size * m).fit(line, width * m);
        text(pen.drop(crate::ui::text::Drop::Mana(1.6)).drop_tint(NIGHT_FACE).tint(fade(col, a)), line, p, 0.5);
    };
    label(ty, 13.0, shown_name, if name == MOTH { PINK_HI } else { SILVER });
    let why = if go.is_some() { None } else if let Some(lv) = wake_level(name).filter(|lv| *lv > s.progress.level()) {
        Some((format!("wakes at level {lv}"), wake_why(lv, s.progress.xp, super::focus_setup::last_length(s))))
    } else {
        let condition = match (study_of(name), name) {
            (Some(w), _) => super::thoughts::study_step(s, w),
            (_, "table") => "harvest a plant".into(),
            (_, "garden") => "finish a focus".into(),
            _ => "soon".into(),
        };
        Some((condition.clone(), condition))
    };
    let line = match &why {
        Some((line, _)) => line.clone(),
        None if name == MOTH => String::new(),
        None => status(name, s, can_collect),
    };
    label(ty + if room { 12.0 } else { 15.0 }, if room { 10.0 } else { 13.0 }, &line, if lit { LAMP } else { LABEL });
    let hit = match name {
        "research" => k.r(99., 550., 120., 58.),
        _ if room => k.r(x - 49., y - 28., 98., 77.),
        _ => {
            let top = y - 50.;
            k.r(x - 57., top, 114., ty + 18. - top)
        }
    };
    if control::tap(hit, why.as_ref().map(|(_, why)| why.as_str())).tapped {
        *ev = go;
    }
}

fn castle(jw: &Jewels, k: &Mock, t: f32) {
    let m = k.m;
    // the castle, far off, in faint light: three towers on a cloud
    let cs = |x: f32, y: f32| k.p(300.0 + x, 142.0 + y);
    let cu = ease((t - 1.2) / 0.8);
    jw.glow(cs(0.0, 0.0), 52.0 * m, fade(MOON_PALE, 0.08 * cu));
    let towers = [(-26.0, 14.0), (-26.0, -6.0), (-20.0, -16.0), (-14.0, -6.0), (-14.0, 0.0), (-6.0, 0.0), (-6.0, -14.0), (0.0, -28.0), (6.0, -14.0), (6.0, 0.0), (14.0, 0.0), (14.0, -6.0), (20.0, -16.0), (26.0, -6.0), (26.0, 14.0)];
    draw_ellipse(cs(0., 28.).x, cs(0., 28.).y, 44. * m, 9. * m, 0., fade(SILVER, 0.08 * cu));
    light(&towers.map(|(x, y)| cs(x, y * 0.72)), cu, PINK, 0.4, 0.65 * m);
    dotted(&arc(cs(0.0, 16.0), 38.0 * m, 9.0 * m, 0.0, PI, 14), 5.0 * m, 1.0 * m, fade(SILVER, 0.4 * cu));
    if control::tap(k.r(300.0 - 34.0, 142.0 - 34.0, 68.0, 60.0), None).tapped {
        popover(vec2(k.p(195.0, 0.0).x, k.p(0.0, 200.0).y), &main_screen::way_home_lines(), None);
    }
}

/// A cubic segment in the homestead drawing, sampled in mock coordinates.
fn cubic(a: Vec2, b: Vec2, c: Vec2, d: Vec2, u: f32) -> Vec2 {
    let v = 1.0 - u;
    a * v.powi(3) + b * (3.0 * v * v * u) + c * (3.0 * v * u * u) + d * u.powi(3)
}

/// Hills extend past the mock's sides on short, wide screens.
fn landscape(jw: &Jewels, k: &Mock, t: f32) {
    let u = ease(t / 0.8);
    let hill = |start: (f32, f32), segments: &[[(f32, f32); 3]], col: Color, rims: &[(f32, f32)]| {
        let mut a = Vec2::from(start);
        let mut prev = vec2(0., k.p(a.x, a.y).y);
        let mut strip = |p: Vec2, rim: bool| {
            let (l, r) = (vec2(prev.x, screen_height()), vec2(p.x, screen_height()));
            draw_triangle(prev, p, l, fade(col, u));
            draw_triangle(p, r, l, fade(col, u));
            if rim { light::line(prev, p, k.m, fade(SILVER, 0.27 * u)); }
            prev = p;
        };
        strip(k.p(a.x, a.y), false);
        for &[b, c, d] in segments {
            let (b, c, d) = (Vec2::from(b), Vec2::from(c), Vec2::from(d));
            for i in 1..=24 {
                let p = cubic(a, b, c, d, i as f32 / 24.);
                strip(k.p(p.x, p.y), rims.iter().any(|&(x0,x1)| (x0..x1).contains(&p.x)));
            }
            a = d;
        }
        strip(vec2(screen_width(), k.p(a.x, a.y).y), false);
    };
    hill((0.,300.), &[[(60.,268.), (130.,262.), (190.,286.)], [(250.,308.), (320.,290.), (390.,276.)]],
        fade(TWO_WAY_TROUGH, 0.55), &[(150.,320.)]);
    hill((0.,500.), &[[(70.,470.), (150.,468.), (210.,486.)], [(260.,500.), (300.,458.), (390.,452.)]],
        fade(PLATE_GLOW, 0.60), &[(0.,70.), (150.,236.)]);
    hill((0.,784.), &[[(120.,770.), (260.,772.), (390.,782.)]], fade(SOCKET, 0.70), &[]);
    for (x, y) in [(220., 300.), (360., 286.), (30., 296.), (180., 484.), (240., 492.), (24., 790.), (280., 786.), (370., 784.)] {
        for dx in [-3., 0., 3.] {
            light::line(k.p(x + dx, y), k.p(x + dx * 1.4, y - 7.0 + dx.abs() / 2.), k.m, fade(GEMS[Gem::MINT], u * 0.6));
        }
    }
    super::garden::garden_moon(jw, k.p(62., 135.), 1.3 * k.m);
    for (x, y, r) in [(182., 98., 2.5), (202., 102., 2.0), (327., 130., 3.), (198., 150., 2.5), (353., 179., 3.5)] {
        icon::draw(Icon::Sparkle, k.p(x, y), 2.0 * r * k.m, fade(SILVER, 0.65 * u));
    }
}

/// Cubic segments of the star road in the approved homestead drawing.
fn star_road(jw: &Jewels, k: &Mock, t: f32) {
    let mut a = vec2(240., 786.);
    // The first star sits on the doorstep. Carry unused distance across the curves.
    let mut distance = 15.0;
    let mut n = 0;
    for [c1, c2, end] in [
        [(256., 791.), (272., 792.), (290., 792.)],
        [(369., 792.), (378., 782.), (378., 708.)],
        [(378., 642.), (379., 570.), (376., 530.)],
        [(371., 496.), (337., 480.), (280., 480.)],
        [(220., 470.), (160., 478.), (128., 472.)],
        [(92., 475.), (60., 473.), (47., 469.)],
        [(23., 462.), (22., 423.), (22., 390.)],
        [(22., 340.), (32., 306.), (50., 292.)],
        [(86., 282.), (122., 282.), (156., 286.)],
        [(230., 270.), (270., 220.), (296., 176.)],
    ] {
        let (b, c, d) = (Vec2::from(c1), Vec2::from(c2), Vec2::from(end));
        let mut last = a;
        for step in 1..=40 {
            let u = step as f32 / 40.;
            let p = cubic(a, b, c, d, u);
            distance += p.distance(last);
            if distance >= 15.0 {
                distance -= 15.0;
                let show = ease((t - n as f32 * 0.012) / 0.3);
                let r = if n & 1 == 0 { 4.2 } else { 2.8 };
                let at = k.p(p.x, p.y);
                jw.glow(at, 2.5 * r * k.m, fade(LAMP, show * 0.38));
                jewel::sparkle_keep(at, r * k.m, 0., fade(LAMP, show));
                light::dot(at, r * 0.22 * k.m, fade(LAMP, show));
                n += 1;
            }
            last = p;
        }
        a = d;
    }
}

fn cottage(k: &Mock, t: f32, s: &coven_meta::Save) {
    let p = |x, y| k.p(x, y);
    let u = ease(t / 0.9);
    let path = |pts: &[(f32, f32)], col, a| light(&pts.iter().map(|&(x, y)| p(x, y)).collect::<Vec<_>>(), u, col, a, k.m);
    let bg = PILL_DARK;
    path(&[(178., 557.), (178., 528.), (196., 528.), (196., 574.)], PINK, 0.9);
    let room = k.r(16., 614., 220., 176.);
    draw_rectangle(room.x, room.y, room.w, room.h, fade(bg, u));
    draw_triangle(p(4., 614.), p(126., 510.), p(248., 614.), fade(bg, u));
    path(&[(16., 790.), (16., 614.), (236., 614.), (236., 790.)], PINK, 0.95);
    path(&[(0., 610.), (4., 614.), (126., 510.), (248., 614.), (254., 609.)], PINK, 0.95);
    path(&[(16., 702.), (236., 702.)], SILVER, 0.5);
    path(&[(126., 614.), (126., 790.)], SILVER, 0.5);
    path(&[(236., 790.), (236., 763.), (240., 754.), (248., 752.)], PINK, 0.8);
    if s.kitchen.burners.iter().any(|b| b.dish.is_some()) {
        let now = if motion::reduced() { 0.0 } else { get_time() as f32 };
        let smoke: Vec<_> = (0..16).map(|i| p(187.0 + (now + i as f32 * 0.3).sin() * 3.0, 524.0 - i as f32)).collect();
        light(&smoke, u, SILVER, 0.65, k.m);
        if ready("kitchen", s) {
            super::feed::heart(p(187., 503.), 8. * k.m, fade(LAMP, u));
        }
    }
    light(&arc(p(126., 576.), 25. * k.m, 25. * k.m, 0., TAU, 28), u, GEMS[Gem::SKY], 0.85, k.m);
    for &(_, x, y, _) in &ROOMS[1..] {
        let (top, bottom) = (y - 10.0, y + 44.);
        let mut window = vec![p(x - 46., bottom), p(x - 46., top)];
        window.extend(arc(p(x, top), 46. * k.m, 15. * k.m, PI, TAU, 18));
        window.extend([p(x + 46., bottom), p(x - 46., bottom)]);
        light(&window, u, SILVER, 0.53, k.m * 0.55);
    }
    let fence = |x0: i32, x1: i32, y: i32, col| {
        for dy in [10., 18.] {
            path(&[(x0 as f32, y as f32 - dy), (x1 as f32, y as f32 - dy)], col, 0.55);
        }
        for x in (x0..x1).step_by(9) {
            let (x, y) = (x as f32, y as f32);
            path(&[(x, y), (x, y - 22.), (x + 2., y - 25.), (x + 4., y - 22.), (x + 4., y)], col, 0.6);
        }
    };
    fence(246, 262, 790, GEMS[Gem::MINT]);
    if !shown("barn", s) { return; }
    fence(352, 384, 479, GEMS[Gem::SUN]);
    light(&arc(p(254., 471.), 11. * k.m, 9. * k.m, PI, TAU, 12), u, GEMS[Gem::SUN], 0.75, 0.7 * k.m);
    path(&[(247., 467.), (261., 467.)], GEMS[Gem::SUN], 0.55);
    path(&[(243., 471.), (265., 471.)], GEMS[Gem::SUN], 0.75);
}

/// Where a woken place's drawing sits on screen, if it is drawn.
fn spot_of(w: Wake, s: &coven_meta::Save, k: &Mock) -> Option<Vec2> {
    let name = match w {
        Wake::House => "kitchen", Wake::Cart => MOTH, Wake::Table => "table", Wake::Study => "research",
        Wake::Records => "record player", Wake::Wardrobe => "wardrobe", _ => "caves",
    };
    OUTDOORS.iter().chain(&ROOMS).find(|sp| sp.0 == name && shown(sp.0, s)).map(|&(_, x, y, _)| k.p(x, y))
}

pub fn draw(s: &coven_meta::Save, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let t = since_open();
    let mut ev = None;
    landscape(jw, &k, t);
    star_road(jw, &k, t);
    castle(jw, &k, t);
    cottage(&k, t, s);
    for (i, &spot) in OUTDOORS.iter().chain(&ROOMS).filter(|sp| shown(sp.0, s)).enumerate() {
        place(jw, spot, ((t - 0.12 - i as f32 * 0.06) / 0.82).clamp(0., 1.), s, &mut ev);
    }
    // a place that woke since her last visit glows, and the hand points at the first she has not skipped twice (#1615, #1689)
    let first = coven_meta::wake::unmet(s).find(|&w| !s.today.skipped(coven_meta::next::Step::See(w).kind()));
    for w in coven_meta::wake::unmet(s) {
        if let Some(c) = spot_of(w, s, &k) {
            jw.glow(c, 62.0 * k.m, fade(LAMP, 0.55));
            if Some(w) == first && s.tutorial {
                crate::ui::control::hand(c + vec2(18.0, 26.0) * k.m, 34.0 * k.m);
            }
        }
    }
    // and she says its one line in the sky, clear of the places, dots toward it (#1615)
    if let Some((w, c)) = first.and_then(|w| Some((w, spot_of(w, s, &k)?))) {
        cloud_line(&k, 28.0, 88.0, 232.0, w.meet_line().unwrap_or_default(), c);
    }
    let now = if motion::reduced() { 0.0 } else { get_time() as f32 };
    for (i, (x, y)) in [(277., 745.), (365., 724.), (288., 708.), (351., 756.)].into_iter().enumerate() {
        let beat = now * 0.9 + i as f32 * 2.;
        let c = k.p(x + beat.sin() * 1.5, y + beat.cos() * 2.);
        jw.glow(c, 4.2 * k.m, fade(GEMS[Gem::MINT], 0.4));
        light::dot(c, 1.1 * k.m, fade(GEMS[Gem::MINT], 0.65));
    }
    if header(jw, &k, "the isle", true, None) {
        ev = Some(Event::Back);
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::xp::UNLOCKS;

    #[test]
    fn a_place_that_just_woke_opens_the_isle_once_from_every_big_plate() {
        let _serial = crate::ui::local::serial();
        use crate::screen::{next, Screen};
        use coven_meta::next::Step;
        let mut s = coven_meta::Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House];
        s.told_news();
        let step = s.next_step(None);
        assert_eq!(step, Step::See(Wake::House));
        let (label, ev) = step_plate(&s, step);
        assert_eq!((label.as_str(), ev), ("come see the kitchen", Event::OpenIsle));
        for from in [Screen::FocusDone, Screen::BreakOver, Screen::Win] {
            assert_eq!(next(from, ev, false).0, Screen::Isle, "{from:?}");
        }
        assert_eq!(door(Screen::KitchenPlace), Some(Wake::House));
        coven_meta::wake::meet(&mut s, Wake::House);
        assert_eq!(s.next_step(None), Step::Play, "one visit to its door and it is gone");
    }

    #[test]
    fn plates_name_the_real_thing_and_a_done_place_points_on_or_back_to_play() {
        let _serial = crate::ui::local::serial();
        use coven_meta::next::Step;
        let mut s = coven_meta::Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House];
        s.met = s.woke.clone();
        s.told_news();
        s.garden.food.extend([coven_meta::garden::Species::Kale, coven_meta::garden::Species::Corn]);
        s.garden.mana[coven_meta::garden::AMBER as usize] = coven_meta::kitchen::fire_cost(2);
        s.progress.xp = coven_meta::xp::xp_for(8);
        s.told_news();
        let (label, ev) = step_plate(&s, Step::Cook);
        assert!(label.starts_with("cook ") && label.len() > 5, "{label}");
        assert_eq!(ev, Event::OpenKitchen);
        assert_eq!(place_plate(&s, Event::OpenKitchen, 0), None, "the kitchen's own next job is not a plate");
        s.garden.food.clear();
        let (label, ev) = place_plate(&s, Event::OpenKitchen, 0).expect("back to play");
        assert_eq!((label.as_str(), ev), ("play", Event::OpenLevel));
    }

    #[test]
    fn a_running_break_holds_play_and_a_done_one_gives_the_chore_back() {
        let _serial = crate::ui::local::serial();
        use coven_meta::{focus::{Preset, Session}, next::Step};
        let mut s = coven_meta::Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House];
        s.met = s.woke.clone();
        s.told_news();
        s.garden.food.extend([coven_meta::garden::Species::Kale, coven_meta::garden::Species::Corn]);
        s.garden.mana[coven_meta::garden::AMBER as usize] = coven_meta::kitchen::fire_cost(2);
        s.progress.xp = coven_meta::xp::xp_for(8);
        s.told_news();
        s.focus = Some(Session::start(0, Preset { focus_min: 1, break_min: 1 }));
        release();
        assert_eq!(held(&s, false, Some(90)), Step::Play, "on her break");
        assert_eq!(place_plate(&s, Event::OpenLevel, 90), None, "the kitchen plate is Play too");
        release();
        assert_eq!(held(&s, false, Some(30)), Step::Play, "mid-spell");
        release();
        assert_eq!(held(&s, false, Some(90)), Step::Play);
        release();
        assert_eq!(held(&s, false, None), Step::Cook, "FocusDone and BreakOver keep their plate");
        release();
        assert_eq!(held(&s, false, Some(200)), Step::Cook, "the break is Done");
        release();
    }

    #[test]
    fn every_start_step_plate_leaves_win_and_focus_done() {
        let _serial = crate::ui::local::serial();
        use crate::screen::{next, Screen};
        use coven_meta::next::Step::*;
        for step in [Cook, Light, Sow, Study, Build] {
            let ev = step_plate(&coven_meta::Save::new(), step).1;
            for from in [Screen::FocusDone, Screen::BreakOver, Screen::Win] {
                assert_ne!(next(from, ev, false).0, from, "{step:?} from {from:?}");
            }
        }
    }

    #[test]
    fn a_sleeping_places_bubble_says_the_distance_not_the_label() {
        let _serial = crate::ui::local::serial();
        let (lv, xp_lv) = (3, coven_meta::xp::xp_for(3));
        assert_eq!(wake_why(lv, xp_lv - 22, 25), "one more focus wakes it \u{2728}");
        assert_eq!(wake_why(lv, xp_lv - 60, 25), "60 more focused minutes \u{2728}");
        assert_eq!(wake_why(lv, xp_lv - 20, 5), "20 more focused minutes \u{2728}", "a 5-minute dial needs more than one focus");
        for xp in [0, xp_lv - 60, xp_lv - 22] {
            assert!(!wake_why(lv, xp, 25).contains("wakes at"), "the label says that");
        }
    }

    #[test]
    fn status_lines_say_something_true() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::new();
        assert_eq!(status("wardrobe", &s, false), "wearing star dress");
        assert_eq!(status("record player", &s, false), "3 records", "one starter for each place");
        assert_eq!(status("kitchen", &s, false), "all quiet");
        s.kitchen.burners[0].dish = Some(coven_meta::kitchen::Dish::ALL[0]);
        assert_eq!(status("kitchen", &s, false), "1 cooking");
        assert_eq!(status("garden", &s, false), "win a challenge for a seed");
        s.garden.seeds.push(coven_meta::garden::Species::Daisy);
        assert_eq!(status("garden", &s, false), "plant a seed");
    }

    #[test]
    fn the_barn_and_caves_say_what_waits() {
        let _serial = crate::ui::local::serial();
        use coven_meta::barn::{Animal, LIGHT_COST, SUN};
        let mut s = coven_meta::Save::new();
        s.progress.xp = coven_meta::xp::xp_for(Animal::Cow.arrives());
        s.barn.stages[Animal::Cow as usize] = coven_meta::barn::Stage::Home;
        assert!(dark_lanterns(&s).is_empty(), "no lantern is dark in an unbuilt Barn (#1131)");
        s.barn.stages[Animal::Cow as usize] = coven_meta::barn::Stage::Empty;
        s.research.grant(coven_meta::research::Study::BarnPlans);
        s.barn.stalls[Animal::Hen as usize].lit = 3;
        assert_eq!(status("barn", &s, false), "all quiet", "the cow's level alone doesn't bring her (#448)");
        s.barn.stages[Animal::Cow as usize] = coven_meta::barn::Stage::Home;
        assert_eq!(status("barn", &s, false), "Clover's lantern is dark");
        assert!(!lightable("barn", &s), "no sun, no promise");
        s.garden.mana[SUN as usize] = LIGHT_COST;
        assert!(lightable("barn", &s));
        s.barn.stalls[Animal::Cow as usize].lit = 3;
        assert_eq!(status("barn", &s, false), "all quiet");
        s.barn.stalls[Animal::Hen as usize].lit = 0;
        s.barn.stalls[Animal::Cow as usize].lit = 0;
        s.progress.xp = coven_meta::xp::xp_for(Animal::Bees.arrives());
        s.barn.stages[Animal::Bees as usize] = coven_meta::barn::Stage::Home;
        assert_eq!(status("barn", &s, false), "3 lanterns dark");
        assert_eq!(status("caves", &s, false), "all quiet");
        s.garden.mana[coven_meta::garden::PURPLE as usize] = coven_meta::garden::POUR;
        s.satchel.unlocked[0] = true;
        assert_eq!(status("caves", &s, false), "a nook is empty");
    }

    #[test]
    fn every_place_that_wakes_is_a_spot_on_one_screen() {
        let _serial = crate::ui::local::serial();
        for (_, u) in UNLOCKS {
            if let Unlock::Place(p) = u {
                let name = p.name();
                let on = |spots: &[Spot]| spots.iter().filter(|s| s.0 == name).count();
                assert_eq!(on(&OUTDOORS) + on(&ROOMS), 1, "{name} must have exactly one door on the Isle");
                assert!(opens(name).is_some(), "{name}'s spot opens nothing");
            }
        }
        assert_eq!(opens("garden"), Some(Event::OpenGarden), "the garden is on the Isle");
        for (room, ev) in [("table", Event::OpenFeed), ("wardrobe", Event::OpenWardrobe), ("record player", Event::OpenRecords), ("research", Event::OpenResearch)] {
            assert!(ROOMS.iter().any(|s| s.0 == room), "the {room} is a room in the House");
            assert_eq!(opens(room), Some(ev), "the {room} is awake (#851, #852)");
        }
    }

    #[test]
    fn doors_show_the_existing_wake_conditions() {
        let _serial = crate::ui::local::serial();
        let mut legacy = coven_meta::Save::new();
        assert!(awake("research", &legacy) && !awake("wardrobe", &legacy) && !awake("barn", &legacy), "a place waits to be built (#1545)");
        [Study::BarnPlans, Study::CavesMap, Study::PatternBook, Study::RecordRoom].into_iter().for_each(|w| legacy.research.grant(w));
        assert!(awake("wardrobe", &legacy) && awake("record player", &legacy) && awake("barn", &legacy) && awake("caves", &legacy));
        let mut s = coven_meta::Save::fresh();
        let seen = |s: &coven_meta::Save| OUTDOORS.iter().chain(&ROOMS).filter(|sp| shown(sp.0, s)).map(|sp| sp.0).collect::<Vec<_>>();
        assert!(seen(&s).is_empty());
        assert_eq!(seen(&legacy).len(), OUTDOORS.len() + ROOMS.len(), "old saves draw sleeping places as before");
        assert!(!awake(MOTH, &s));
        assert!(!awake("table", &s));
        assert!(!awake("garden", &s));
        s.woke.extend([Wake::Moon, Wake::Garden]);
        assert_eq!(seen(&s), ["garden"], "the first reachable Isle");
        s.progress.xp = coven_meta::xp::xp_for(2);
        s.woke.push(Wake::House);
        assert!(awake("kitchen", &s) && awake("garden", &s) && !awake("table", &s));
        assert!(!awake("wardrobe", &s) && !awake("research", &s) && !awake("record player", &s));
        assert_eq!(seen(&s), ["garden", "kitchen"], "no table, barn, caves or the rooms upstairs");
        s.woke.extend([Wake::Table, Wake::Study, Wake::Records, Wake::Wardrobe]);
        assert!(awake("table", &s) && awake("research", &s) && !awake("record player", &s) && !awake("barn", &s));
        s.research.grant(Study::RecordRoom);
        s.research.grant(Study::BarnPlans);
        assert!(awake("record player", &s) && awake("barn", &s));
        s.research.grant(Study::CavesMap);
        assert!(!awake("caves", &s), "built, waiting for its wake on Main");
        s.woke.push(Wake::Caves);
        assert!(awake("caves", &s));
    }
}
