//! The House and the Map (#578, #839): the places live here now that Main has no lane. Each place is a line drawing in
//! light, in its mana colour, that draws itself in as the page opens. On the Map a path of stars links the places up to
//! the mist; the House is a cottage on a cloud with a witch-hat roof and a lit window per room. A place opens its
//! screen, sleeps dotted until its level, or breathes a lantern glow when something there is ready (#592).
use crate::ui::motion;
use super::*;
use crate::ui::local::Local;
use crate::ui::light::{self, arc, ease, light};
use coven_meta::shop::{visit, Visit};
use coven_meta::xp::{level_of, Place, Unlock};
use focus_done::PlaceExt;
use std::f32::consts::PI;

/// A spot: the place's name, its drawing's centre in mock px, and the drawing's scale.
pub type Spot = (&'static str, f32, f32, f32);
/// The Map's places: the garden at the bottom, the barn, the caves; the mist of places to come is drawn past them. The
/// moth tailor's cart (#913) sits in the open sky right of the caves, off the path of stars.
pub const MAP: [Spot; 4] = [("garden", 118.0, 630.0, 1.35), ("barn", 275.0, 470.0, 1.25), ("caves", 112.0, 318.0, 1.25), (MOTH, 310.0, 292.0, 1.0)];
/// The cart's spot name.
pub const MOTH: &str = "moth tailor";
/// The House's rooms: research in the attic (#577), the wardrobe (#851) and the record player (#852) upstairs, the
/// kitchen and its tea table (#1303, Feed's home) downstairs side by side.
pub const HOUSE: [Spot; 5] = [
    ("research", 195.0, 206.0, 0.6),
    ("wardrobe", 122.0, 382.0, 0.8),
    ("record player", 268.0, 382.0, 0.8),
    ("table", 124.0, 588.0, 0.8),
    ("kitchen", 245.0, 588.0, 0.95),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Which {
    Map,
    House,
}

/// The screen a spot opens; none for one not built yet.
pub fn opens(name: &str) -> Option<Event> {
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
pub fn ready(name: &str, s: &coven_meta::Save) -> bool {
    let g = &s.garden;
    match name {
        "garden" => g.ready_pot().is_some(),
        "kitchen" => Place::Kitchen.ready(s),
        "caves" => Place::Caves.ready(s),
        "barn" => Place::Barn.ready(s),
        "table" => s.next_step() == coven_meta::next::Step::Feed,
        _ => false,
    }
}

/// The big plate's word and tap for `step` (#904); Play is the caller's own "next level" or "play".
pub fn step_plate(step: coven_meta::next::Step) -> (&'static str, Event) {
    use coven_meta::next::Step::*;
    match step {
        Play => ("play", Event::OpenLevel),
        Kitchen => ("collect dinner", Event::OpenKitchen),
        Harvest(pot) => ("harvest", Event::OpenPotBloom(pot)),
        Plant => ("plant", Event::OpenPot),
        Feed => ("feed", Event::OpenFeed),
        Barn => ("collect", Event::OpenBarn),
        Caves => ("collect", Event::OpenCaves),
    }
}

/// Main's Map dot (#592): something is ready at an awake place outside.
pub fn outside_ready(s: &coven_meta::Save) -> bool {
    MAP.iter().any(|&(name, ..)| awake(name, s) && ready(name, s))
}

fn awake(name: &'static str, s: &coven_meta::Save) -> bool {
    if name == "caves" {
        return s.caves_awake();
    }
    Place::by_name(name).and_then(|p| level_of(Unlock::Place(p))).is_none_or(|lv| s.progress.level() >= lv)
}

/// Drawn at all (#1133): a new save draws only what is awake; an old save draws every spot, as before.
pub(crate) fn shown(name: &'static str, s: &coven_meta::Save) -> bool {
    if name == MOTH {
        return !s.ladder || s.starshine > 0 || s.shop.bought(); // the cart comes once she has starshine to spend
    }
    // the House wakes at the first harvest with only its table; the rooms upstairs come with the kitchen (#1303)
    let room = matches!(name, "research" | "wardrobe" | "record player");
    !s.ladder || (awake(name, s) && opens(name).is_some() && (!room || awake("kitchen", s)))
}

/// The draw-in's clock: when this page opened, and which page it was.
static OPENED: Local<(f64, Option<Which>)> = Local::new((0.0, None));

/// Seconds since this page opened: its page change restarts the draw-in each time it comes in. Reduced motion skips
/// the draw-in.
fn since_open(which: Which) -> f32 {
    let now = get_time();
    let (mut start, was) = OPENED.get();
    match motion::arrival() {
        (since, false) if since.is_finite() => start = now - since as f64,
        _ if was != Some(which) => start = now,
        _ => {}
    }
    OPENED.set((start, Some(which)));
    if motion::reduced() { 1e3 } else { (now - start) as f32 }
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
            0 if g.seeds.is_empty() => "win a level for a seed".into(),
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
        "wardrobe" => format!("wearing {}", super::wardrobe::name_of(chibi::Art::worn(&s.bumbleina.clone().unwrap_or_default()))),
        "record player" => format!("{} records", s.records.stack(coven_meta::records::HOME).len()),
        _ => "all quiet".into(),
    }
}

/// The arrived animals whose lantern is dark: they earn nothing until it is lit (#1026).
fn dark_lanterns(s: &coven_meta::Save) -> Vec<coven_meta::barn::Animal> {
    let lv = s.progress.level().max(coven_meta::barn::Animal::Hen.arrives());
    s.barn.living(lv).filter(|&a| s.barn.stall(a).lit == 0).collect()
}

/// Some empty Caves nook could be planted right now with what she holds.
fn nook_fillable(s: &coven_meta::Save) -> bool {
    (0..coven_meta::caves::NOOKS).any(|i| s.caves.clone().plant(i, &mut s.garden.clone(), 0, s.progress.level(), &s.satchel.unlocked).is_some())
}

/// The Barn's lantern is dark and she has the sun to light it, so the Map lights the Barn like a ready one.
fn lightable(name: &str, s: &coven_meta::Save) -> bool {
    name == "barn" && s.garden.mana[coven_meta::barn::SUN as usize] >= coven_meta::barn::LIGHT_COST && !dark_lanterns(s).is_empty()
}

/// A sleeping place's tap bubble: how far off it is (one XP a focused minute), never the "wakes at moon N" label.
fn wake_why(lv: u32, xp: u32, focus_min: u32) -> String {
    match coven_meta::xp::xp_for(lv).saturating_sub(xp) {
        n if n <= focus_min => "one more focus wakes it \u{2728}".into(),
        n => format!("{n} more focused minutes \u{2728}"),
    }
}

/// One place: its drawing (drawn in by `u`), its glow, name and status; tapped, it opens. `wakes`: the level it
/// sleeps until; a place that opens nothing sleeps as "soon".
fn place(jw: &Jewels, (name, x, y, sc): Spot, u: f32, s: &coven_meta::Save, day: u64, ev: &mut Option<Event>) {
    let k = Mock::new();
    let (m, now, c) = (k.m, get_time() as f32, k.p(x, y));
    let wakes = Place::by_name(name).and_then(|p| level_of(Unlock::Place(p))).filter(|_| !awake(name, s));
    // the moth tailor's cart sleeps dotted while he is away (#913)
    let away = Some(name).filter(|&n| n == MOTH).and_then(|_| match visit(day) {
        Visit::Away { back_in } => Some(back_in),
        Visit::Here { .. } => None,
    });
    let go = opens(name).filter(|_| wakes.is_none() && away.is_none());
    let col = if go.is_some() { colour(name) } else { SILVER };
    let lit = go.is_some() && (ready(name, s) || lightable(name, s));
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
            light(st, ease(v), col, 1.0, m);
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
        jewel::sparkle(c + vec2(46.0, -44.0) * sc * m, 12.0 * m * u * (0.7 + 0.3 * (now * 2.6).sin()), 0.0, LAMP);
    }
    // the attic's round window is 38 tall: its name sits 16 below that, not on the outline
    let (ty, t) = (c.y + if name == "research" { 54.0 } else { 64.0 * sc } * m, ease((u - 0.5) / 0.4));
    let (shown_name, name_col) = if name == MOTH { ("the moth tailor", LAMP) } else { (name, CREAM) };
    text(Style::SectionLabel.px(15.0 * m).tint(fade(if go.is_some() { name_col } else { SILVER }, t)), shown_name, vec2(c.x, ty), 0.5);
    let line = match (wakes, go) {
        (Some(lv), _) => format!("wakes at moon {lv}"),
        _ if away.is_some() => format!("back in {} night{}", away.unwrap_or(0), if away == Some(1) { "" } else { "s" }),
        _ if name == MOTH => "visiting tonight".into(),
        (_, None) => "soon".into(),
        _ => status(name, s, lit && ready(name, s)),
    };
    text(Style::Label.px(12.0 * m).tint(fade(if lit || wakes.is_some() { LAMP } else { LABEL }, t)), &line, vec2(c.x, ty + 17.0 * m), 0.5);
    if go.is_none() && away.is_none() {
        icon::draw(Icon::Moon(icon::Phase::CRESCENT), c + vec2(40.0, -40.0) * sc * m, 14.0 * m * t, fade(MOON_GLOW, t));
    }
    let r = Rect::new(c.x - 60.0 * sc * m, c.y - 60.0 * sc * m, 120.0 * sc * m, 140.0 * sc * m);
    let why = match (wakes, go) {
        (Some(lv), _) => Some(wake_why(lv, s.progress.xp, super::focus_setup::last_length(s))),
        _ if away.is_some() => Some("he always comes back \u{2728}".to_string()),
        (_, None) => Some(crate::ui::state::SOON_WHY.to_string()),
        _ => None,
    };
    if control::tap(r, why.as_deref()).tapped && go.is_some() {
        *ev = go;
    }
}

/// The Map: the castle far off, the mist, the path of stars, each place on its cloud of light.
fn map(jw: &Jewels, k: &Mock, t: f32, s: &coven_meta::Save, day: u64, ev: &mut Option<Event>) {
    let (m, now) = (k.m, get_time() as f32);
    // the castle, far off, in faint light: three towers on a cloud
    let cs = |x: f32, y: f32| k.p(300.0 + x, 150.0 + y);
    let cu = ease((t - 1.2) / 0.8);
    jw.glow(cs(0.0, 0.0), 60.0 * m, fade(MOON_PALE, 0.12 * cu));
    let towers = [(-26.0, 14.0), (-26.0, -6.0), (-20.0, -16.0), (-14.0, -6.0), (-14.0, 0.0), (-6.0, 0.0), (-6.0, -14.0), (0.0, -28.0), (6.0, -14.0), (6.0, 0.0), (14.0, 0.0), (14.0, -6.0), (20.0, -16.0), (26.0, -6.0), (26.0, 14.0)];
    light(&towers.map(|(x, y)| cs(x, y)), cu, PINK, 0.55, m);
    dotted(&arc(cs(0.0, 16.0), 38.0 * m, 9.0 * m, 0.0, PI, 14), 5.0 * m, 1.0 * m, fade(SILVER, 0.4 * cu));
    if control::tap(k.r(300.0 - 34.0, 150.0 - 34.0, 68.0, 60.0), None).tapped {
        popover(vec2(k.p(195.0, 0.0).x, k.p(0.0, 200.0).y), &main_screen::way_home_lines(), None);
    }
    // the path of stars from the garden up through each place to the mist, twinkling on in order
    let mist = k.p(230.0, 200.0);
    let spots: Vec<Spot> = MAP.into_iter().filter(|&(name, ..)| shown(name, s)).collect();
    let way: Vec<Vec2> = spots.iter().filter(|sp| sp.0 != MOTH).map(|sp| k.p(sp.1, sp.2)).chain([mist]).collect();
    let n = 9;
    for (i, w) in way.windows(2).enumerate() {
        let mid = (w[0] + w[1]) / 2.0 + vec2(if i % 2 == 0 { -30.0 } else { 30.0 }, 0.0) * m;
        for j in 1..n {
            let f = j as f32 / n as f32;
            let q = w[0].lerp(mid, f).lerp(mid.lerp(w[1], f), f);
            let show = ease((t - 0.2 - (i * n + j) as f32 * 0.03) / 0.2);
            let tw = 0.7 + 0.3 * (now * 1.5 + (i * n + j) as f32 * 1.7).sin();
            jw.glow(q, 9.0 * m * show, fade(MOON_PALE, 0.35 * show * tw));
            icon::draw(Icon::Sparkle, q, 11.0 * m * show * tw, fade(SILVER_PALE, 0.95 * show));
        }
    }
    // the mist: places to come
    let fog = ease((t - 1.0) / 0.6);
    for (i, (dx, dy, r)) in [(-26.0, 4.0, 22.0), (0.0, -6.0, 28.0), (28.0, 4.0, 20.0)].into_iter().enumerate() {
        let c = mist + vec2(dx, dy + (now * 0.6 + i as f32).sin() * 2.0) * m;
        dotted(&arc(c, r * m, r * 0.7 * m, PI, 2.0 * PI, 14), 5.0 * m, 1.0 * m, fade(SILVER, 0.4 * fog));
    }
    text(Style::SectionLabel.px(15.0 * m).tint(fade(SILVER, 0.6 * fog)), "? ? ?", mist + vec2(0.0, 18.0 * m), 0.5);
    control::tap(Rect::new(mist.x - 50.0 * m, mist.y - 24.0 * m, 100.0 * m, 58.0 * m), Some("more places wake as you climb ✨"));
    for (i, &spot) in spots.iter().enumerate() {
        // its isle: a soft cloud of light under it
        let sc = spot.3;
        let base = k.p(spot.1, spot.2) + vec2(0.0, 34.0 * sc * m);
        let cu = ease((t - 0.1 - i as f32 * 0.25) / 0.6);
        for (dx, rx) in [(-34.0, 22.0), (0.0, 30.0), (34.0, 22.0)] {
            dotted(&arc(base + vec2(dx * sc * m, 0.0), rx * sc * m, 9.0 * sc * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.45 * cu));
        }
        place(jw, spot, ((t - 0.15 - i as f32 * 0.25) / 0.9).clamp(0.0, 1.0), s, day, ev);
    }
}

/// The House: a cottage on a cloud, drawn in light. A witch-hat roof with curled tips and scalloped trim, a star on its
/// peak, a chimney, research in the round attic window, two floors, a door with its lantern.
fn house(jw: &Jewels, k: &Mock, t: f32, s: &coven_meta::Save, day: u64, ev: &mut Option<Event>) {
    let (m, now) = (k.m, get_time() as f32);
    let px = |x: f32, y: f32| k.p(x, y);
    let (l, r, eave, floor) = (48.0, 342.0, 300.0, 744.0);
    let u = |d: f32, len: f32| ease((t - d) / len);
    let bez = |a: Vec2, c: Vec2, b: Vec2, n: usize| -> Vec<Vec2> { (0..=n).map(|i| i as f32 / n as f32).map(|f| a.lerp(c, f).lerp(c.lerp(b, f), f)).collect() };
    // walls and floors: the floors meet the walls
    light(&[px(l, eave), px(l, floor), px(r, floor), px(r, eave)], u(0.0, 0.9), SILVER, 0.9, m);
    light(&[px(l - 10.0, eave), px(r + 10.0, eave)], u(0.3, 0.6), SILVER, 0.75, m);
    light(&[px(l, 492.0), px(r, 492.0)], u(0.5, 0.6), SILVER, 0.6, m);
    // the roof: concave slopes up to the peak, the tips curling out past the walls
    let (left, right) = (bez(px(l - 22.0, eave - 6.0), px(118.0, 240.0), px(195.0, 112.0), 18), bez(px(195.0, 112.0), px(272.0, 240.0), px(r + 22.0, eave - 6.0), 18));
    let mut roof = arc(px(l - 30.0, eave - 6.0), 8.0 * m, 8.0 * m, 0.5 * PI, 2.0 * PI, 8);
    roof.extend(&left);
    roof.extend(&right);
    roof.extend(arc(px(r + 30.0, eave - 6.0), 8.0 * m, 8.0 * m, PI, -0.5 * PI, 8));
    light(&roof, u(0.2, 1.0), PINK, 0.85, m);
    // scallops under the eaves, from each tip up toward the peak
    let su = u(0.9, 0.5);
    for slope in [left.clone(), right.iter().rev().copied().collect()] {
        for i in 0..6 {
            dotted(&arc(slope[2 + i * 3] + vec2(0.0, 6.0 * m), 7.0 * m, 5.0 * m, 0.0, PI, 6), 3.5 * m, 1.0 * m, fade(PINK, 0.6 * su));
        }
    }
    // the star on its peak
    let st = u(1.1, 0.4);
    jw.glow(px(195.0, 98.0), 26.0 * m * st, fade(STAR_GOLD, 0.4));
    icon::draw(Icon::Sparkle, px(195.0, 98.0), 22.0 * m * st * (0.85 + 0.15 * (now * 2.0).sin()), STAR_GOLD);
    // a chimney standing on the right slope, and its dotted wisp of smoke
    let on = |x: f32| right.iter().copied().min_by(|a, b| (a.x - px(x, 0.0).x).abs().total_cmp(&(b.x - px(x, 0.0).x).abs())).unwrap_or(px(x, 0.0));
    light(&[on(262.0), px(264.0, 140.0), px(290.0, 144.0), on(288.0)], u(0.8, 0.5), SILVER, 0.85, m);
    light(&[px(259.0, 139.0), px(295.0, 144.0)], u(1.0, 0.3), SILVER, 0.85, m);
    let smoke: Vec<Vec2> = (0..12).map(|i| px(278.0 + (now * 1.2 + i as f32 * 0.6).sin() * 6.0 + i as f32 * 1.5, 134.0 - i as f32 * 5.0)).collect();
    dotted(&smoke, 6.0 * m, 1.6 * m, fade(SILVER_PALE, 0.35 * u(1.2, 0.5)));
    // the front door, arched, with its knob, and its lantern beside it
    let mut door = vec![px(70.0, floor), px(70.0, 704.0)];
    door.extend(arc(px(88.0, 704.0), 18.0 * m, 18.0 * m, PI, 2.0 * PI, 10));
    door.push(px(106.0, floor));
    light(&door, u(0.9, 0.5), SILVER, 0.7, m);
    light(&arc(px(100.0, 724.0), 1.2 * m, 1.2 * m, 0.0, 2.0 * PI, 6), u(1.2, 0.3), SILVER_PALE, 1.0, m);
    jw.glow(px(122.0, 690.0), 22.0 * m, fade(LAMP, 0.5 * u(1.3, 0.4) * (0.85 + 0.15 * (now * 1.9).sin())));
    light(&[px(116.0, 682.0), px(128.0, 682.0), px(126.0, 698.0), px(118.0, 698.0), px(116.0, 682.0)], u(1.3, 0.3), LAMP, 0.9, m);
    // the cloud it sits on
    let cu = u(0.6, 0.6);
    for (dx, rx) in [(-110.0, 50.0), (-40.0, 60.0), (40.0, 60.0), (110.0, 50.0)] {
        dotted(&arc(px(195.0 + dx, floor + 4.0), rx * m, 16.0 * m, 0.0, PI, 14), 5.0 * m, 1.2 * m, fade(SILVER_PALE, 0.45 * cu));
    }
    // the rooms: research in the round attic window, the rest each in an arched window
    for (i, &spot) in HOUSE.iter().enumerate().filter(|(_, sp)| shown(sp.0, s)) {
        let (c, sc, wu) = (px(spot.1, spot.2), spot.3, u(0.5 + i as f32 * 0.2, 0.6));
        if i == 0 {
            light(&arc(c, 38.0 * m, 38.0 * m, -0.5 * PI, 1.5 * PI, 28), wu, SILVER, 0.4, m);
        } else {
            let (hw, wt, wb, ry) = (65.0 * sc * m, c.y - 67.0 * sc * m, c.y + 46.0 * sc * m, 29.0 * sc * m);
            let mut win = vec![vec2(c.x - hw, wb), vec2(c.x - hw, wt + ry)];
            win.extend(arc(vec2(c.x, wt + ry), hw, ry, PI, 2.0 * PI, 16));
            win.extend([vec2(c.x + hw, wb), vec2(c.x - hw, wb)]);
            light(&win, wu, SILVER, 0.35, m);
        }
        place(jw, spot, ((t - 0.4 - i as f32 * 0.2) / 0.9).clamp(0.0, 1.0), s, day, ev);
    }
}

/// Draws the House or the Map; returns the tap.
pub fn draw(which: Which, s: &coven_meta::Save, jw: &Jewels, day: u64) -> Option<Event> {
    let k = Mock::new();
    let t = since_open(which);
    let mut ev = None;
    match which {
        Which::Map => map(jw, &k, t, s, day, &mut ev),
        Which::House => house(jw, &k, t, s, day, &mut ev),
    }
    if header(jw, &k, if which == Which::Map { "the map" } else { "the house" }, true, None) {
        ev = Some(Event::Back);
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::xp::UNLOCKS;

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
        assert_eq!(status("record player", &s, false), "9 records", "a new save starts without the two records only the moth tailor sells for home");
        assert_eq!(status("kitchen", &s, false), "all quiet");
        s.kitchen.burners[0].dish = Some(coven_meta::kitchen::Dish::ALL[0]);
        assert_eq!(status("kitchen", &s, false), "1 cooking");
        assert_eq!(status("garden", &s, false), "win a level for a seed");
        s.garden.seeds.push(coven_meta::garden::Species::Daisy);
        assert_eq!(status("garden", &s, false), "plant a seed");
    }

    #[test]
    fn the_barn_and_caves_say_what_waits() {
        let _serial = crate::ui::local::serial();
        use coven_meta::barn::{Animal, LIGHT_COST, SUN};
        let mut s = coven_meta::Save::new();
        s.progress.xp = coven_meta::xp::xp_for(Animal::Cow.arrives());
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
        s.progress.xp = coven_meta::xp::xp_for(coven_meta::caves::wakes());
        assert_eq!(status("caves", &s, false), "a nook is empty");
    }

    #[test]
    fn every_place_that_wakes_is_a_spot_on_one_screen() {
        let _serial = crate::ui::local::serial();
        for (_, u) in UNLOCKS {
            if let Unlock::Place(p) = u {
                let name = p.name();
                let on = |spots: &[Spot]| spots.iter().filter(|s| s.0 == name).count();
                assert_eq!(on(&MAP) + on(&HOUSE), 1, "{name} must be a spot on exactly one of the Map and the House");
                assert!(opens(name).is_some(), "{name}'s spot opens nothing");
            }
        }
        assert_eq!(opens("garden"), Some(Event::OpenGarden), "the garden is on the Map");
        for (room, ev) in [("table", Event::OpenFeed), ("wardrobe", Event::OpenWardrobe), ("record player", Event::OpenRecords), ("research", Event::OpenResearch)] {
            assert!(HOUSE.iter().any(|s| s.0 == room), "the {room} is a room in the House");
            assert_eq!(opens(room), Some(ev), "the {room} is awake (#851, #852)");
        }
    }

    #[test]
    fn a_new_save_draws_only_what_is_awake_and_an_old_save_everything() {
        let _serial = crate::ui::local::serial();
        let mut s = coven_meta::Save::fresh();
        let seen = |s: &coven_meta::Save| MAP.iter().chain(&HOUSE).filter(|sp| shown(sp.0, s)).map(|sp| sp.0).collect::<Vec<_>>();
        assert_eq!(seen(&s), ["garden", "table"], "no barn, caves, kitchen or the rooms upstairs");
        s.progress.xp = coven_meta::xp::xp_for(2);
        assert_eq!(seen(&s), ["garden", "research", "wardrobe", "record player", "table", "kitchen"], "the kitchen brings the upstairs rooms (#1303)");
        s.progress.xp = coven_meta::xp::xp_for(coven_meta::caves::wakes());
        assert!(!seen(&s).contains(&"caves"), "moon 4 alone leaves the caves asleep");
        s.satchel.unlocked[0] = true;
        assert_eq!(seen(&s), ["garden", "barn", "caves", "research", "wardrobe", "record player", "table", "kitchen"]);
        s.credit_starshine(1);
        assert!(seen(&s).contains(&MOTH), "the moth tailor's cart comes once she has starshine (#913)");
        assert_eq!(opens(MOTH), Some(Event::OpenMoth), "his cart is on the Map, not Main");
        assert!(MAP.iter().any(|sp| sp.0 == MOTH) && !HOUSE.iter().any(|sp| sp.0 == MOTH));
        let old = coven_meta::Save::new();
        assert_eq!(seen(&old).len(), MAP.len() + HOUSE.len(), "old saves draw sleeping places as before");
    }
}
