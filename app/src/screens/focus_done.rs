//! "FocusDone": the spell she finished and its last cast, one total, her moon, one message in her cloud and three
//! Main-style lockets, the big one the place most worth tapping next (#986).
use crate::frame::Kit;
use crate::dev::dev;
use super::*;
use coven_meta::focus::Phase;
use coven_meta::next::Step;
use coven_meta::xp::{self, Progress, Row, Unlock};
pub use coven_meta::xp::Place;
use coven_meta::Save;
use coven_meta::body_charm::{Journey, Offer};
use ui::control::{BodyLocket, Lit, Link};
use ui::local::Local;

/// What the app does with a place a focus session fills (#683): Kitchen (House), Caves and Barn (Map).
pub trait PlaceExt {
    fn event(self) -> Event;
    fn ready(self, s: &Save) -> bool;
}

impl PlaceExt for Place {
    fn event(self) -> Event {
        [Event::OpenKitchen, Event::OpenCaves, Event::OpenBarn][self as usize]
    }

    /// Something waits there to collect, among the burners, nooks and animals its screen opens on.
    fn ready(self, s: &Save) -> bool {
        match self {
            Place::Kitchen => s.kitchen_ready(),
            Place::Caves => s.caves_ready(),
            Place::Barn => s.barn_ready(),
        }
    }
}

/// How an unlock is named: `Short` on the level-up card and the progress line, `Sentence` in Main's locket.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Short,
    Sentence,
}

/// An unlock's name in one form.
pub fn unlock_name(u: Unlock, form: Form) -> String {
    let long = form == Form::Sentence;
    let (mana, colour) = (coven_meta::garden::MANA, |c| coven_meta::garden::name(c));
    match u {
        Unlock::Pot => "a new pot".into(),
        Unlock::Colour(c) => format!("{} {mana}", colour(c)),
        Unlock::Seeds(n, _) => format!("{n} seeds"),
        Unlock::Place(p) if long => format!("the {} wakes", p.name()),
        Unlock::Place(p) => format!("the {}", p.name()),
        Unlock::Animal(coven_meta::barn::Animal::Hen) if long => "the hen comes with the barn".into(),
        Unlock::Animal(a) if long => format!("the {} blueprint opens", a.name()),
        Unlock::Animal(a) => format!("the {}", a.name()),
        Unlock::Burner if long => "a 3rd burner in the kitchen".into(),
        Unlock::Burner => "a new burner".into(),
    }
}

/// Whether the player can ever get `u`: the bees need a hive built from flowers, and no flower can be grown yet (#1344);
/// an animal arrives only once the Barn is built (`barn`, #1601); a mushroom seed only once the Caves are (`caves`, #1131).
fn gettable(u: Unlock, barn: bool, caves: bool) -> bool {
    match u {
        Unlock::Seeds(_, list) if !caves && list.iter().all(|s| s.grows_in_caves()) => false,
        Unlock::Animal(coven_meta::barn::Animal::Bees) if !coven_meta::garden::Category::Flowers.unlocked(u32::MAX) => false,
        Unlock::Animal(_) => barn,
        _ => true,
    }
}

/// The level-up card's words (#856): the first place that woke leads ("the kitchen woke!"), else her level number; the rest of
/// the rows follow, leaving out any she can't get. With the place's event for its button, if a place woke. The Barn, the
/// Caves and violet are studied, not levelled (#1545), so no row names them.
pub fn level_up_words(all: &[Row], barn: bool, caves: bool) -> (String, Vec<String>, Option<(Place, &'static str)>) {
    let news: Vec<Row> = all.iter().copied().filter(|r| gettable(r.1, barn, caves)).collect();
    let place = news.iter().find_map(|r| match r.1 {
        Unlock::Place(p) => Some((p, p.name())),
        _ => None,
    });
    let title = match place {
        Some((_, p)) => format!("the {p} woke!"),
        None => format!("level {}!", all.last().map_or(1, |r| r.0)),
    };
    let rest = news.iter().filter(|r| place.is_none_or(|(p, _)| r.1 != Unlock::Place(p))).map(|r| unlock_name(r.1, Form::Short)).collect();
    (title, rest, place)
}

/// The level-up card (#856) in Bumbleina's cloud `r` (Speech, #827): what woke. Returns its button's label and event
/// ("yay!" and none when no place woke); the caller draws the button and marks the news told. A woken place's light
/// drawing (the House/Map art) sits at the end of the title row.
pub fn level_up(news: &[Row], barn: bool, caves: bool, k: &Mock, r: Rect, toward: Vec2) -> (String, Option<Event>) {
    let m = k.m;
    let (title, rest, place) = level_up_words(news, barn, caves);
    let mut lines = vec![title];
    if !rest.is_empty() {
        lines.extend(wrap(Style::Body.px(14.0 * m), &format!("& {}", rest.join(", ")), r.w - 40.0 * m).into_iter().take(2));
    }
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    let r = Rect::new(r.x, r.y, r.w, (40.0 + 19.0 * lines.len() as f32) * m);
    super::cloud(k, r, &words, r.y + 8.0 * m, toward);
    if let Some((_, p)) = place {
        let col = crate::ui::theme::mix(super::house_map::colour(p), PLUM, 0.45);
        for st in super::house_map::strokes(p, vec2(r.x + r.w - 30.0 * m, r.y + 16.0 * m), 0.3 * m) {
            crate::ui::light::ink(&st, col, m);
        }
    }
    (place.map_or("yay!".to_string(), |(_, p)| format!("open the {p}")), place.map(|(p, _)| p.event()))
}

/// The moon’s fill and the time until the next player level. The badge draws the level number separately.
pub fn moon_line(p: &Progress) -> (f32, String) {
    let lv = p.level();
    let (from, to) = (xp::xp_for(lv), xp::xp_for(lv + 1));
    let min = to.saturating_sub(p.xp).div_ceil(xp::XP_PER_MINUTE);
    (p.xp.saturating_sub(from) as f32 / (to - from).max(1) as f32, format!("full in {min} focused min"))
}

/// The line under the moon: at rest it names her level too, since no title lands in the spell (#1336).
fn moon_label(p: &Progress, leveled: bool) -> String {
    let line = moon_line(p).1;
    if leveled { line } else { format!("level {} · {line}", p.level()) }
}

/// Leave a beat of stillness at full moon before the shell bursts and the level shows through.
fn level_reveal(since: f32) -> (f32, f32, f32) {
    let grow = motion::in_out(motion::win(since, 0.16, 0.50));
    let burst = motion::win(since, 0.94, 0.84);
    let title = motion::win(since, 1.00, 0.38);
    (grow, burst, title)
}

/// A wave of gold crosses the runes first. The shell scatters through it, followed by fine stardust.
fn moonburst(jw: &Jewels, c: Vec2, radius: f32, burst: f32) {
    let out = motion::out(burst);
    let light = 1.0 - burst;
    jw.glow(c, radius * (1.2 + out), fade(GLOW_SUN, 0.75 * light));
    ui::moon::burst(c, radius, burst);
    ui::light::ring(c, radius * (1.0 + 2.25 * out), radius * 0.065 * light, fade(MOON_CORE, light * light));
    for i in 0..30 {
        let seed = ((i * 13) % 31) as f32 / 31.0;
        let angle = i as f32 * TAU / 30.0 + 0.11 * seed;
        let dir = Vec2::from_angle(angle);
        let tip = c + (dir * (0.82 + out * (0.85 + seed * 1.72))
            + dir.perp() * (seed - 0.5) * burst + vec2(0.0, 0.65 * burst * burst)) * radius;
        let color = [STAR_GOLD, MOON_EDGE, BLUSH][i % 3];
        let tail = tip - dir * radius * 0.53 * light;
        ui::light::line(tail, tip, (0.018 + seed * 0.015) * radius, fade(color, 0.65 * light));
        ui::light::dot(tip, radius * (0.025 + 0.028 * seed) * light, fade(CREAM, light));
    }
}

/// Only a session that leveled plays the moon's grow, burst and title (#1336); any other draws her moon at rest.
fn reveal(leveled: bool, since: f32) -> Option<(f32, f32, f32)> {
    leveled.then(|| level_reveal(since))
}

/// The reveal's clock: from the cast's landing when a seal was cast (#1374), else from the page opening.
fn reveal_clock(arrived: f32, landed_ago: Option<f32>) -> f32 {
    landed_ago.unwrap_or(arrived)
}

/// A tap finished the staging (#1455): the cast is in and the moon rests, level shown. Cleared as the page opens.
static SKIPPED: Local<bool> = Local::new(false);
/// Seconds after the cast lands (or the page opens) that the level reveal still plays.
const REVEAL_SECS: f32 = 2.4;

fn level_indicator(jw: &Jewels, progress: &Progress, leveled: bool, landed_ago: Option<f32>, spell: Vec2, spell_radius: f32, m: f32) {
    let (since, leaving) = motion::arrival();
    let since = if leaving || motion::reduced() || SKIPPED.get() { f32::INFINITY } else { reveal_clock(since, landed_ago) };
    let Some((grow, burst, title)) = reveal(leveled, since) else {
        ui::moon::draw(spell, 0.47 * spell_radius, moon_line(progress).0);
        return;
    };
    let r = 0.47 * spell_radius * grow;
    if burst == 0.0 && grow > 0.0 {
        ui::moon::draw(spell, r, 1.0);
        for (x, y, size) in [(-0.46, -0.22, 0.14), (-0.26, -0.40, 0.07), (0.33, 0.35, 0.18)] {
            let c = spell + vec2(x, y) * r;
            ui::light::dot(c + vec2(0.0, 0.025 * r), size * r, fade(CREAM, 0.32));
            ui::light::dot(c, size * r, fade(MOON_NIGHT, 0.12));
        }
    } else if burst > 0.0 && burst < 1.0 {
        moonburst(jw, spell, r, burst);
    }
    // A few knots of the original spell catch the light after the fast debris has passed.
    let afterglow = motion::win(since, 1.20, 1.12);
    if afterglow > 0.0 && afterglow < 1.0 {
        for i in 0..9 {
            let seed = ((i * 5) % 9) as f32 / 9.0;
            let t = motion::win(afterglow, seed * 0.46, 0.52);
            let shine = (std::f32::consts::PI * t).sin().max(0.0);
            let dir = Vec2::from_angle(i as f32 * TAU / 9.0 + seed * 0.25);
            let p = spell + dir * r * (1.45 + 0.65 * seed + 0.45 * t);
            jw.glow(p, r * 0.42 * shine, fade(LAMP, 0.64 * shine));
            super::last_cast::knot(p, r * (0.12 + 0.16 * seed) * shine, 22.0 * seed + 12.0 * t, fade(MOON_CORE, shine));
        }
    }
    if title > 0.0 {
        let pop = (std::f32::consts::PI * title).sin();
        let level = format!("level {}", progress.level());
        let size = (spell_radius * 0.40).min(35.0 * m);
        let size = size * (0.8 * spell_radius / measure(Style::BigNumber.px(size), &level)).min(1.0); // the orb's inner width is about one radius (#1319)
        let pen = Style::BigNumber.px(size * (0.77 + 0.23 * motion::out(title) + 0.22 * pop))
            .tint(fade(CREAM, motion::out(title))).drop(ui::text::Drop::Mana(2.5));
        jw.glow(spell, r * 1.28, fade(NIGHT, 0.92 * title));
        text_mid(pen, &level, spell, 0.5);
    }
}

/// Local UTC offset in seconds, for the 6am day start.
pub fn local_offset(now: u64) -> i32 {
    #[cfg(unix)]
    {
        // SAFETY: localtime_r only writes into the zeroed tm we hand it.
        let (t, mut tm) = (now as libc::time_t, unsafe { std::mem::zeroed::<libc::tm>() });
        if !unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
            return tm.tm_gmtoff as i32;
        }
    }
    0
}

/// Pays the session's one-time bonuses, blooms the buds and grants its XP once it's past its focus; true when the save changed.
pub fn settle(save: &mut Save, now: u64) -> bool {
    let changed = save.settle(now, local_offset(now));
    let idle = std::mem::take(&mut save.barn.idle_min);
    if idle > 0 {
        crate::log::log("barn_idle_minutes", &format!("min={idle}"));
    }
    changed
}

/// The moves the session paid: its minutes at its rate, its bonuses, and `roll` (as far as the cast has landed).
fn paid(s: Option<&coven_meta::focus::Session>, b: &coven_meta::bonus::Bonus, roll: u32) -> u32 {
    s.map_or(0, |s| coven_meta::focus::moves_for(s.paid_min, s.rate)) + b.first_ever + b.first_day + b.comeback + roll
}

/// The one quiet line under the moves (#986): where they came from, only the parts that happened. Never XP, never the bank.
fn breakdown(mins: u32, wandered: u32, bonuses: &[(&str, u32)], sigils: &[u32]) -> String {
    let mut parts = vec![];
    if mins > 0 {
        parts.push(format!("{mins} min focused"));
    }
    if wandered > 0 {
        parts.push(format!("{wandered} wandered"));
    }
    parts.extend(bonuses.iter().filter(|b| b.1 > 0).map(|(label, n)| format!("+{n} {label}")));
    let lit = sigils.iter().filter(|&&n| n >= coven_meta::bonus::SIGIL_MANA).count();
    if lit > 0 {
        parts.push(format!("+{} {} each in {lit} colour{}", coven_meta::bonus::SIGIL_MANA, coven_meta::garden::MANA, if lit == 1 { "" } else { "s" }));
    }
    if sigils.get(coven_meta::garden::PURPLE as usize).is_some_and(|&n| n > 0 && n < coven_meta::bonus::SIGIL_MANA) {
        parts.push(format!("+1 {} {}", coven_meta::garden::name(coven_meta::garden::PURPLE), coven_meta::garden::MANA));
    }
    parts.join(" · ")
}

/// Her one message (#986), by priority: a level-up, then a bloom, then an early end (#980), then the task's end line
/// (#1324; she's away doing the task when FocusRun says it) over the usual "back to your body?". With
/// where a tap on the cloud goes, only when the message leads somewhere.
fn cloud_says(leveled: &[Row], barn: bool, caves: bool, blooms: usize, early: bool, task_end: Option<&str>) -> (Vec<String>, Option<Event>) {
    let say = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
    if !leveled.is_empty() {
        let (title, rest, place) = level_up_words(leveled, barn, caves);
        let more = if rest.len() > 1 { " & more" } else { "" };
        let lines = std::iter::once(title).chain(rest.first().map(|r| format!("& {r}{more}"))).collect();
        return (lines, place.map(|(p, _)| p.event()));
    }
    match (blooms, early) {
        (1, _) => (say("a bud bloomed!", "come and see?"), Some(Event::OpenBloom)),
        (2.., _) => (say("buds bloomed!", "come and see?"), Some(Event::OpenBloom)),
        (0, true) => (say("that's okay!", "stretch with me?"), None),
        (0, false) => (say(task_end.unwrap_or("break time!"), "back to your body?"), None),
    }
}

/// What an attuned focus found (#449) as its charm, ringed and lit in its colour; veiled like the lockets until the seal (#1135).
fn find_charm<'a>(found: Option<(coven_meta::focus::Find, u8)>, label: &'a str, waiting: bool, c: Vec2, r: f32) -> Option<(Locket<'a>, icon::Stars, Event)> {
    let (find, g) = found?;
    let (face, go) = match find {
        coven_meta::focus::Find::Bloom => (icon::Stars::Leaf, Event::Garden),
        coven_meta::focus::Find::Study => (icon::Stars::House, Event::OpenResearch),
    };
    Some((Locket::new(c, r, g as usize).lit(true).dim(waiting).label(label), face, go))
}

/// The find charm's caption names the colour poured: "mint shimmer bloom!" (#1460).
fn find_label(found: Option<(coven_meta::focus::Find, u8)>) -> String {
    found.map_or(String::new(), |(find, g)| {
        let what = match find {
            coven_meta::focus::Find::Bloom => "shimmer bloom!",
            coven_meta::focus::Find::Study => "bright idea!",
        };
        format!("{} {what}", coven_meta::garden::name(g))
    })
}

/// The big centre locket (#986): a place that just woke, else Play (none).
fn big_place(leveled: &[Row]) -> Option<Place> {
    level_up_words(leveled, false, true).2.map(|(p, _)| p)
}

/// The page's layout in mock px (#986): her box and her cloud (x, y, w, h), the spell (x, y, r), the lockets' row
/// (x of left, centre and right; y) and their radii (side, big). Their tap rects must not overlap.
const HER: (f32, f32, f32, f32) = (0.0, 412.0, 150.0, 160.0);
const CLOUD: (f32, f32, f32, f32) = (160.0, 440.0, 214.0, 68.0);
const SPELL: (f32, f32, f32) = (195.0, 206.0, 92.0);
const LOCKETS: ([f32; 3], f32) = ([57.0, 195.0, 333.0], 686.0);
const LOCKET_R: (f32, f32) = (35.0, 56.0);
/// The breakdown line's top and the moon label's middle (mock y); the stamp row sits between them (#1638).
const BREAKDOWN_Y: f32 = 353.0;
const MOON_Y: f32 = 389.0;
/// The stamp row: gem radius, "+2" size and the row's middle (mock px), clear of both lines' ink. The "+2" is the
/// Body ladder's smallest step: `Style::Label.px` never draws under 13.
const STAMP_R: f32 = 5.0;
const STAMP_PX: f32 = 13.0;
const STAMP_Y: f32 = 376.5;

/// Where stamp `i` of `len` sits (mock offset from the centre x, mock y): the gem's centre. The flights leave from here.
fn stamp_at(i: usize, len: usize) -> (f32, f32) {
    ((i as f32 - (len as f32 - 1.0) / 2.0) * 40.0 - 7.0, STAMP_Y)
}

/// When a tap on a dimmed locket asked for the seal (#1135): the seal breathes and the hand points at it for a moment.
static NUDGED: Local<Option<f32>> = Local::new(None);
/// When the uncast seal / the unpicked suggested charm first showed with its lesson due.
static SINCE: Local<[Option<f32>; 2]> = Local::new([None; 2]);

/// Whether lesson slot `i` (0 the seal, 1 the charm) has been showing for `after` seconds; `on` false resets it.
fn waited(i: usize, on: bool, now: f32, after: f32) -> bool {
    let mut a = SINCE.get();
    a[i] = on.then(|| a[i].unwrap_or(now));
    SINCE.set(a);
    a[i].is_some_and(|t| now - t >= after)
}

/// The first break's line under "lay me face-down" (#903), one time: the phone buzzes when it's time to flip back.
fn buzz_line(save: &Save) -> Option<&'static str> {
    (coven_meta::tutorial::due(save, "focus:buzz") && save.sounds[2]).then_some("i'll buzz when it's time to flip me back ✨")
}

/// The break's lessons are over, whether or not she tapped a charm (#902, #903).
pub fn taught(save: &mut Save) {
    for id in ["focus:break", "focus:buzz"] {
        coven_meta::tutorial::seen(save, id);
    }
}

/// Today's journey line, held so it stays up for the whole break (#1470).
/// Her once-a-week gentle line after sad days (#1472), held for the rest of the break.
static TRUST_LINE: Local<Option<(u64, [&'static str; 2])>> = Local::new(None);
static JOURNEY_LINE: Local<Option<(u64, &'static str)>> = Local::new(None);

/// The journey whose full-garland question ("is one a habit now?") is up (#1085).
static ASKING: Local<Option<Journey>> = Local::new(None);

/// Her cloud's line for a journey offer (#1085).
fn offer_line(offer: &Offer, asking: bool) -> &'static [&'static str] {
    match (offer, asking) {
        (_, true) => &["your garland's full:", "is one a habit now?"],
        (Offer::Open(_), _) => &["a new path! ✨"],
        _ => &["one more charm? ✨"],
    }
}

/// The break's charm row hangs from this mock y (#301).
const CHARMS_Y: f32 = 486.0;
/// The journey offer (#1085) in mock px: its lockets' row y and radius, "not now" (x, baseline), and how far the
/// face-down handoff moves down while an offer is up, so the row sits between the charm row's labels and it.
const OFFER: (f32, f32) = (620.0, 20.0);
const NOT_NOW: (f32, f32) = (330.0, 708.0);
const OFFER_DY: f32 = 32.0;
/// Where offer locket `i` of `n` sits: a pitch no tighter than its tap box, so 6 lockets fit without touching.
fn offer_at(i: usize, n: usize) -> (f32, f32) {
    let pitch = (372.0 / n as f32).min(80.0);
    (195.0 + pitch * (i as f32 - (n as f32 - 1.0) / 2.0), OFFER.0)
}

/// The journey offer's lockets and "not now" (#1085): one locket per open journey (a tap opens its card, #1466), or the next charm of a
/// started one. Beginning a journey the garland lacks room for turns a tap into "is one a habit now?", the garland's
/// charms the choices, until every charm of it fits (#1465); a step never asks.
fn journey_offer(save: &mut Save, store: &crate::store::Store, jw: &Jewels, k: &Mock, offer: &Offer, day: u64) -> Option<Event> {
    let (m, asking) = (k.m, ASKING.get());
    let opts: Vec<(Journey, coven_meta::body_charm::BodyCharm, String)> = match offer {
        Offer::Open(js) => js.iter().filter_map(|&j| Some((j, save.body_charms.charm_for(j)?, j.name().to_string()))).collect(),
        Offer::Walk(j) => save.body_charms.charm_for(*j).map(|c| (*j, c.clone(), c.label().to_string())).into_iter().collect(),
    };
    let kind = if asking.is_some() { "graduate" } else if matches!(offer, Offer::Open(_)) { "open" } else { "walk" };
    let at = |i: usize, n: usize| k.p(offer_at(i, n).0, offer_at(i, n).1);
    let (mut chose, mut grad) = (None, None);
    match asking {
        Some(j) => {
            let g = save.body_charms.garland.clone();
            for (i, c) in g.iter().enumerate() {
                if BodyLocket::new(at(i, g.len()), OFFER.1 * m, c).lit(Lit::Suggested).draw(jw).tapped {
                    (chose, grad) = (Some(j), Some(c.name.clone()));
                }
            }
        }
        None => {
            for (i, (j, c, label)) in opts.iter().enumerate() {
                if BodyLocket::new(at(i, opts.len()), OFFER.1 * m, c).lit(Lit::Suggested).label(label).draw(jw).tapped {
                    chose = Some(*j);
                }
            }
        }
    }
    if let (Offer::Open(_), None, Some(j)) = (offer, asking, chose) {
        super::journeys::open_card(j); // a tap shows the path's card; Begin lives there (#1466)
        return Some(Event::OpenCharms);
    }
    let log_offer = |name: &str, took: u8, kind: &str| crate::log::log("charm_offer", &format!("kind={kind} name={} took={took}", name.replace(' ', "_")));
    if Link::new("not now", k.p(NOT_NOW.0, NOT_NOW.1), 13.0 * m, 0.5).draw().tapped {
        let name = opts.first().map_or(String::new(), |o| o.1.name.clone());
        log_offer(&name, 0, kind);
        save.body_charms.rest_offers(day);
        ASKING.set(None);
        store.write(save);
    } else if let Some(j) = chose.filter(|&j| grad.is_some() || matches!(offer, Offer::Walk(_)) || save.body_charms.fits(j)) {
        let learned = save.body_charms.journeys.learned.len();
        let took = save.take_journey(j, day, grad.as_deref());
        let graduated = save.body_charms.journeys.learned.len() > learned;
        if let Some(g) = grad.as_ref().filter(|_| graduated) {
            crate::log::log("charm_graduate", &format!("name={}", g.replace(' ', "_")));
        }
        if let Some(c) = &took {
            log_offer(&c.name, 1, if graduated { "graduate" } else if matches!(offer, Offer::Open(_)) { "open" } else { "walk" });
        }
        if graduated || took.is_some() {
            store.write(save);
        }
        ASKING.set(chose.filter(|_| graduated && took.is_none())); // still no room: ask for another
    } else if chose.is_some() {
        ASKING.set(chose);
    }
    None
}

/// The break begins (#301), once the cast has landed: the spell small with its moves, Bumbleina sending her off the
/// phone, her body charms (one suggested, a new one each break), "lay me face-down" and the break's moons. No Play,
/// Garden or Focus again here: the break is off the phone.
fn cue(save: &mut Save, store: &crate::store::Store, at: u64, total: u32, jw: &Jewels, bee: crate::chibi::Art, wake_now: bool) -> Option<Event> {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let s = save.focus.as_ref()?;
    let n = s.stars();
    let (brk, left) = (s.break_secs, (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at)));
    let centre = k.p(195.0, 128.0);
    spell(jw, centre, 54.0 * m, n, n, Spell::Lit, t, m);
    text(Style::BigNumber.px(26.0 * m).tint(STAR_GOLD), &format!("+{total} moves"), k.p(195.0, 222.0), 0.5);
    let leveled = !save.news().is_empty();
    level_indicator(jw, &save.progress, leveled, None, centre, 54.0 * m, m);
    text_mid(Style::Label, &moon_label(&save.progress, leveled), k.p(195.0, 242.0), 0.5);
    chibi::draw(bee, chibi::Act::FocusDone, k.r(7.0, 260.0, 210.0, 210.0));
    let say = k.r(186.0, 256.0, 188.0, 108.0);
    let words = super::body_charms::said();
    let first = coven_meta::tutorial::due(save, "focus:break");
    let mut words: Vec<&str> = words.as_ref().map_or(vec!["come back to", "your body!"], |w| w.iter().map(String::as_str).collect());
    if first && words.len() == 2 && words[0] == "come back to" {
        words = vec!["go do one for real,", "then tap it when", "you're back! ✨"]; // replaces her usual line, once (#902)
    } else {
        words.push("what sounds good?");
    }
    let off = local_offset(at);
    // a journey offer (#1085), only once the seal is cast (this is the post-cast cue), and never on a moment a wake or a level-up card took
    let day = coven_meta::bonus::day(at, off);
    let offer = (!wake_now && !first && save.news().is_empty()).then(|| save.body_charms.offer(save.progress.level(), day)).flatten();
    // she left mid-question and the offer moved on: don't open the next one straight into graduation
    if ASKING.get().is_some_and(|j| !offer.as_ref().is_some_and(|o| matches!(o, Offer::Open(js) if js.contains(&j)) || matches!(o, Offer::Walk(w) if *w == j))) {
        ASKING.set(None);
    }
    if let (Some(o), false) = (&offer, first) { // the first break keeps its one-time #902 line
        words = offer_line(o, ASKING.get().is_some()).to_vec();
    }
    // Bumbleina's one line a day about the journey, when nothing else is new this moment and her cloud has nothing to say
    let tapped_nothing = super::body_charms::said().is_none();
    let today = JOURNEY_LINE.get().filter(|l| l.0 == day).or_else(|| {
        let l = (offer.is_none() && !first && !wake_now && save.news().is_empty() && tapped_nothing).then(|| save.body_charms.encourage(day)).flatten()?;
        store.write(save);
        JOURNEY_LINE.set(Some((day, l)));
        Some((day, l))
    });
    if let (Some((_, l)), None, false, true) = (today, &offer, first, tapped_nothing) {
        words = vec![l, "what sounds good?"];
    }
    let trust = TRUST_LINE.get().filter(|l| l.0 == day).or_else(|| {
        let l = (offer.is_none() && !first && !wake_now && save.news().is_empty() && tapped_nothing).then(|| save.mood.trust_line(day)).flatten()?;
        store.write(save);
        TRUST_LINE.set(Some((day, l)));
        Some((day, l))
    });
    if let (Some((_, l)), None, false, true) = (trust, &offer, first, tapped_nothing) {
        words = vec![l[0], l[1], "what sounds good?"];
    }
    cloud(&k, say, &words, say.y + 19.0 * m, her_face().unwrap_or(k.p(150.0, 300.0)));
    let charms = save.session_charms(at, off);
    let suggest = save.rewards.sessions as usize % charms.len().max(1); // a new one each break
    let done = |i: usize| save.body_charms.count(&charms[i].name, at, off);
    let logged = (0..charms.len()).any(|i| done(i) > 0);
    let look = |i: usize| if done(i) > 0 { Lit::Done } else if i == suggest { Lit::Suggested } else { Lit::Idle };
    if let Some((i, c)) = super::body_charms::row(jw, &k, CHARMS_Y, &charms, &look, &|i| charms[i].label().to_string(), &done) {
        super::body_charms::log(save, store, &charms[i], c, at);
        coven_meta::tutorial::seen(save, "focus:break");
    }
    if first && waited(1, !logged, t, 2.0) && !charms.is_empty() {
        let bob = 6.0 * m * (t * 3.0).sin().abs();
        ui::control::hand(super::body_charms::charm_at(&k, CHARMS_Y, charms.len(), suggest) + vec2(20.0 * m, 14.0 * m + bob), 30.0 * m);
    }
    super::body_charms::rises(jw, m);
    let go = offer.as_ref().and_then(|o| journey_offer(save, store, jw, &k, o, day)); // above the face-down handoff, which stays
    let dy = if offer.is_some() { OFFER_DY } else { 0.0 };
    icon::lay_down(k.p(195.0, 672.0 + dy), m, t);
    text(Style::Label.px(14.0 * m).tint(SILVER), "lay me face-down", k.p(195.0, 736.0 + dy), 0.5);
    if let Some(line) = buzz_line(save) {
        text(Style::Small.px(11.0 * m).tint(LABEL), line, k.p(195.0, 752.0 + dy), 0.5);
    }
    waning_moons(k.p(195.0, 770.0 + dy), (brk / 60).clamp(1, 10) as usize, left, 26.0 * m, m);
    text(Style::Small.px(11.0 * m).tint(LABEL), &format!("your break · {} min", (brk / 60).max(1)), k.p(195.0, 800.0 + dy), 0.5);
    go
}

/// What the big centre locket leads to, with its name, whether it wears the House and whether the Feed heart: a place that
/// just woke, else wherever next_step leads (#904), else None (Play). None until the garden wakes (#1135).
fn centre(garden_woke: bool, place: Option<Place>, next: Step, plate: (String, Event)) -> Option<(Event, String, bool, bool)> {
    match (place, next) {
        _ if !garden_woke => None,
        (Some(p), _) => Some((p.event(), p.name().to_string(), p == Place::Kitchen, false)),
        (None, Step::Play) => None,
        (None, s) => Some((plate.1, plate.0, matches!(s, Step::Kitchen | Step::Cook), s == Step::Feed)),
    }
}

/// While the seal waits (#1135) the lockets are veiled: a tap on one is swallowed, only the cloud's own goes through, and
/// the swallowed tap asks for the seal (the second value).
fn gate(ev: Option<Event>, from_cloud: Option<Event>, waiting: bool) -> (Option<Event>, bool) {
    if waiting { (from_cloud, ev != from_cloud) } else { (ev, false) }
}

/// The level reveal is playing, so a tap on bare page skips it (#1455): there is one (`due`), nobody skipped it, motion is on, and its clock has not run out.
fn reveal_playing(due: bool, skipped: bool, reduced: bool, clock: f32) -> bool {
    due && !skipped && !reduced && clock < REVEAL_SECS
}

pub fn draw(kit: &Kit, save: &mut Save, at: u64, me: &coven_meta::copy::Bumbleina, wake_now: bool) -> Option<Event> {
    let Kit { store, jw, bee, art } = *kit;
    // after the cast (#301): the break begins with the cue, and once it has run out, the welcome back
    let s = save.focus.as_ref().filter(|s| s.bonus.as_ref().is_some_and(|b| !b.roll_due)); // cast, or no seal to cast
    let b = s.and_then(|s| s.bonus.clone()).unwrap_or_default();
    if let Some(s) = s.filter(|_| b.roll.is_none() || super::last_cast::landed(get_time() as f32) >= 1.0) {
        if s.phase(at) == Phase::OnBreak {
            house_map::show(Step::Play); // the break is off the phone: the arrival's plate (under the seal) was never live (#1633)
            if let Some(j) = save.body_charms.journeys.ending.filter(|_| !wake_now && save.news().is_empty()) {
                let again = save.body_charms.journeys.done.iter().any(|d| d.0 == j && d.1 > 1);
                return super::journey_end::draw(kit, save, j, again, coven_meta::bonus::day(at, local_offset(at))); // the constellation completes (#1470)
            }
            super::journey_end::START.set(None); // the ending was not shown: a break that ran out mid-ending leaves no clock (#1561)
            let total = paid(Some(s), &b, b.roll.unwrap_or(0));
            return cue(save, store, at, total, jw, bee, wake_now);
        }
        if s.break_over(at) && !s.welcomed {
            taught(save);
            return Some(Event::Back); // FocusDone holds a due card; Back lands on it (screen::card)
        }
    }
    let seal_due = coven_meta::tutorial::due(save, "focus:seal");
    let leveled = save.news();
    let next = house_map::held(save, false, None);
    let next_plate = house_map::step_plate(save, next);
    let play_label = house_map::step_plate(save, Step::Play).0; // "play for mint" when a restart is short of it (#1633)
    let garden_woke = coven_meta::wake::woken(save, coven_meta::wake::Wake::Garden); // the first break has no place to go (#1135)
    let (barn_built, caves_built) = (save.built_barn().is_some(), save.caves_built());
    let Save { bank, focus, rewards, garden, hints, shelf, .. } = save;
    let session = focus.as_ref();
    let task_end = session.and_then(|s| s.task).and_then(|id| shelf.item(id)).map(coven_meta::task_lines::end);
    let found = session.and_then(|s| s.found.zip(s.attune));
    let early = session.is_some_and(|s| s.ended.is_some_and(|e| s.active_secs(e) < s.focus_secs)); // #980
    let b = session.and_then(|s| s.bonus.clone()).unwrap_or_default();
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    header(jw, &k, if early { "a little spell" } else { "all done!" }, false, None);
    // the move bank top-right, drawn as Main's
    icon::draw(Icon::Moves, k.p(334.0, 45.0), 24.0 * m, WHITE);
    text(Style::Body.px(17.0 * m).tint(SILVER), &bank.moves.to_string(), k.p(351.0, 51.0), 0.0);

    // the hero: the spell she just cast, its gathered magic waiting in the centre for the last cast (none after an early finish or a mostly-wandered session, #128)
    let n = session.map_or(25, |s| s.stars());
    let (mins, wandered) = session.map_or((0, 0), |s| (s.paid_min, s.wandered_min));
    let pinned = dev().sealt.is_some();
    let waiting = (b.roll_due && b.roll.is_none()) || pinned; // the seal not cast yet: dim runes, an empty orb
    let sc = k.p(SPELL.0, SPELL.1);
    // a first-timer's uncast seal: after 1.5 s the guide hand taps it and it breathes in time (#902)
    let nudged = NUDGED.get().is_some_and(|t| now - t < 2.0);
    let beat = if nudged || waited(0, seal_due && waiting, now, 1.5) { (now * 2.5).sin().abs() } else { 0.0 };
    spell(jw, sc, SPELL.2 * m * (1.0 + 0.06 * beat), n, (mins as usize * session.map_or(1, |s| coven_meta::focus::stars_per_min((s.focus_secs / 60) as usize))).min(n), if waiting { Spell::Unlit(None) } else { Spell::Lit }, now, m);
    let (mut land, mut landed_ago) = (1.0, None);
    if motion::arrival().0 < 0.05 {
        SKIPPED.set(false);
    }
    let mut staging = super::last_cast::running(now); // before this frame's tap, which starts the cast
    let mut fresh = false;
    if b.roll_due || b.roll.is_some() || pinned {
        let tap = super::last_cast::hero(jw, sc, SPELL.2 * m, k.p(195.0, 330.0), b.roll, now, m);
        if beat > 0.0 {
            ui::control::hand(sc + vec2(18.0 * m, 26.0 * m + 10.0 * m * (1.0 - beat)), 34.0 * m);
        }
        fresh = tap && b.roll.is_none();
        if fresh {
            if seal_due {
                hints.push("focus:seal".to_string());
            }
            if let Some(s) = focus.as_mut() {
                rewards.reveal(s, bank, &mut garden.mana); // rolls once and credits; the cast carries the amount down
                // each lit sigil's gem flies from its stamp into Main's crown (#1505, #1638)
                let stamps = super::win::mana_stamps(coven_meta::bonus::sigil_mana(s.paid_min));
                for (i, (g, n)) in stamps.iter().enumerate() {
                    let (dx, dy) = stamp_at(i, stamps.len());
                    super::body_charms::fly(*g as usize, vec2(cx + dx * m, y(dy)), format!("+{n}"), 0.6 + 0.12 * i as f64, true);
                }
            }
        }
        land = super::last_cast::landed(now);
        landed_ago = Some(super::last_cast::since_landed(now));
    }
    staging |= reveal_playing(!fresh && !leveled.is_empty() && !waiting, SKIPPED.get(), motion::reduced(), reveal_clock(motion::arrival().0, landed_ago));

    // one number, then one quiet line that says where it came from; the roll joins them as the cast lands
    let roll = b.roll.unwrap_or(if pinned { 12 } else { 0 });
    let landing = (land * std::f32::consts::PI).sin();
    let total = paid(focus.as_ref(), &b, (roll as f32 * land).round() as u32);
    if landing > 0.01 {
        jw.glow(vec2(cx, y(330.0)), 90.0 * m, fade(GLOW_SUN, 0.4 * landing));
    }
    text(Style::BigNumber.px(30.0 * m * (1.0 + 0.12 * landing)).tint(CREAM), &format!("+{total} moves"), vec2(cx, y(342.0)), 0.5);
    let sigils = if pinned { coven_meta::bonus::sigil_mana(30) } else { b.sigils }; // pinned: a shot's stand-in, like the roll
    let shown = |n: u32| if land > 0.0 { n } else { 0 };
    let bonuses = [("first ever", b.first_ever), ("first today", b.first_day), ("welcome back", b.comeback), ("cast", shown(roll))];
    let stamped = !waiting || fresh || pinned; // pinned: the shots' stand-in row (#1658)
    let say = breakdown(mins, wandered, &bonuses, &if stamped { [0; 6] } else { sigils.map(shown) }); // the stamps say the sigils' mana, so the words don't (#1658)
    if let Some(seed) = b.seed.or(pinned.then_some(coven_meta::garden::Species::Edamame)).filter(|_| land > 0.0) { // pinned: a shot's stand-in
        // the full session's rolled seed (#885), a packet stamp beside the number (#1070)
        screens::garden::packet(jw, art, vec2(cx + 112.0 * m, y(336.0)), 0.3 * m * super::place::ease(land), seed, 0.0);
    }
    if stamped {
        // the stamps stay put from the tap: one gem per lit colour with its "+2", where the flights leave from (#1638)
        let stamps = super::win::mana_stamps(sigils);
        for (i, (g, n)) in stamps.iter().enumerate() {
            let (dx, dy) = stamp_at(i, stamps.len());
            let at = vec2(cx + dx * m, y(dy));
            jw.draw(*g, at, STAMP_R * m, now, 4700 + *g as u32, Default::default());
            text_mid(Style::Label.px(STAMP_PX * m).tint(CREAM), &format!("+{n}"), at + vec2(16.0 * m, 0.0), 0.5);
        }
    }
    if !say.is_empty() {
        let (pen, w) = (Style::Label.fit(&say, 358.0 * m), 358.0 * m);
        if measure(Style::Label, &say) <= w {
            text_box(Style::Label, &say, Rect::new(cx - w / 2.0, y(BREAKDOWN_Y), w, 13.0 * m * 1.2), 0.5);
        } else {
            text(pen, &say, vec2(cx, y(BREAKDOWN_Y) + pen.size), 0.5); // one line: shrinks past the ladder (text_box would wrap) (#1176)
        }
    }
    if !waiting && (b.roll.is_none() || land >= 1.0) { // not over the seal's knot while it waits (#1319); `waiting` holds `pinned`
        level_indicator(jw, &save.progress, !leveled.is_empty(), landed_ago, sc, SPELL.2 * m, m);
    }
    text_mid(Style::Label, &moon_label(&save.progress, !leveled.is_empty()), k.p(195.0, MOON_Y), 0.5);

    // Bumbleina cheering, and one message in her cloud; it takes a tap only when its message leads somewhere
    let her = k.r(HER.0, HER.1, HER.2, HER.3);
    chibi::draw(bee, chibi::Act::FocusDone, her);
    super::poke::at(me, her);
    let blooms = garden.blooms.iter().filter(|b| !b.seen).count();
    let (lines, go) = cloud_says(leveled, barn_built, caves_built, blooms, early, task_end);
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    let cloud_r = k.r(CLOUD.0, CLOUD.1, CLOUD.2, CLOUD.3);
    super::cloud(&k, cloud_r, &words, cloud_r.y + if words.len() > 1 { 14.0 } else { 26.0 } * m, super::her_face().unwrap_or(k.p(74.0, 452.0)));
    if go.is_some() && tapped(cloud_r) {
        ev = go;
    }

    // three Main-style lockets; the one most worth tapping next is big in the centre: a woken place, else Play
    let ([lx, mx, rx], ly) = LOCKETS;
    let (sr, br) = (LOCKET_R.0 * m, LOCKET_R.1 * m);
    let (left, big) = (k.p(lx, ly), k.p(mx, ly));
    let play = |c: Vec2, r: f32, label: &str| Locket::new(c, r, Gem::VIOLET).dim(waiting).label(label).draw(jw, &|c| screens::spell(jw, c, r / 1.08, 10, 0, screens::Spell::Door, now, m)).tapped;
    let big_label = |name: &str| text(Style::CharmLabel.px(18.0 * m).tint(WHITE), name, vec2(big.x, big.y + br + 24.0 * m), 0.5);
    // a place that just woke, else wherever next_step leads (#904), else Play
    let from_cloud = ev;
    let place = big_place(leveled);
    if place.is_some() || !garden_woke {
        house_map::show(Step::Play); // the centre shows a woken place or Play, not the held step (#1633)
    }
    let go = centre(garden_woke, place, next, next_plate);
    if let Some((go, name, house, feed)) = go {
        if !waiting {
            jw.glow(big, (120.0 + 8.0 * (now * 1.4).sin()) * m, fade(LAMP, 0.28));
        }
        // These shortcuts open their destination directly: the amber house marks the kitchen, the mint map other places.
        let (gem, face) = if house { (Gem::AMBER, icon::Stars::House) } else { (Gem::MINT, icon::Stars::Map) };
        // Feed has its own rose heart showing Bumbleina's energy.
        let gem = if feed { Gem::ROSE } else { gem };
        let draw = |c: Vec2| if feed { screens::star_heart(jw, c + vec2(0.0, -1.0) * m, 0.62 * br / LOCKET_R.0, garden.energy, &|_| 0.0, now) } else { icon::stars(face, c, br / LOCKET_R.0) };
        if Locket::new(big, br, gem).bright().dim(waiting).draw(jw, &draw).tapped {
            ev = Some(go);
        }
        big_label(&name);
        if play(left, sr, "play") {
            ev = Some(Event::OpenLevel);
        }
    } else {
        if play(big, br, "") {
            ev = Some(Event::OpenLevel);
        }
        big_label(&play_label);
        if garden_woke && Locket::new(left, sr, Gem::MINT).dim(waiting).label("garden").draw(jw, &|c| icon::stars(icon::Stars::Leaf, c, m)).tapped {
            ev = Some(Event::Garden);
        }
        if garden_woke && blooms > 0 {
            screens::notify_dot(jw, left + vec2(26.0, -26.0) * m, 9.0 * m, "", now);
        }
    }
    if Locket::new(k.p(rx, ly), sr, Gem::SKY).dim(waiting).label("focus again").draw(jw, &|c| icon::stars(icon::Stars::Focus, c, m)).tapped {
        ev = Some(Event::OpenFocus);
    }
    // what an attuned focus found (#449): a third charm opposite the bank; a tap opens that place
    if let Some((charm, face, go)) = find_charm(found, &find_label(found), waiting, k.p(56.0, 52.0), 26.0 * m) {
        if charm.draw(jw, &|c| icon::stars(face, c, 0.7 * m)).tapped {
            ev = Some(go);
        }
    }
    let (gated, nudge) = gate(ev, from_cloud, waiting);
    if nudge {
        NUDGED.set(Some(now));
    }
    ev = gated;
    if staging && ev.is_none() && ui::control::any_tap() {
        // a tap on bare page while the cast or the level reveal plays finishes it at once (#1455)
        super::last_cast::finish();
        SKIPPED.set(true);
    }
    if let (Some(Event::OpenFocus), Some(s)) = (ev, focus.as_mut()) {
        s.stop(at); // ends the break, which cancels its bell (#106)
    }
    if ev.is_some() && !leveled.is_empty() {
        save.told_news(); // shown, and acted on or left: no longer news
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::{next, Screen};

    #[test]
    fn a_tap_skips_only_a_reveal_that_is_playing() {
        let _serial = crate::ui::local::serial();
        assert!(reveal_playing(true, false, false, 0.5), "playing: skippable");
        assert!(!reveal_playing(true, true, false, 0.5), "already skipped");
        assert!(!reveal_playing(true, false, true, 0.5), "reduced motion plays none");
        assert!(!reveal_playing(true, false, false, REVEAL_SECS), "ran out");
        assert!(!reveal_playing(false, false, false, 0.5), "no level, or waiting");
    }

    #[test]
    fn the_flights_leave_from_the_stamps() {
        let _serial = crate::ui::local::serial();
        // the draw and the tap both place stamp i through stamp_at; the row is centred and 40 apart
        let row: Vec<_> = (0..3).map(|i| stamp_at(i, 3)).collect();
        assert_eq!(row, [(-47.0, STAMP_Y), (-7.0, STAMP_Y), (33.0, STAMP_Y)]);
        assert_eq!(stamp_at(0, 1), (-7.0, STAMP_Y), "one stamp sits under the number");
    }

    #[test]
    fn the_stamp_row_clears_the_breakdown_and_the_moon_label() {
        let _serial = crate::ui::local::serial();
        let (label, cap, desc) = (13.0, 0.75, 0.25); // Style::Label px; the lint box's cap height up, a quarter down
        let breakdown_ink = BREAKDOWN_Y + label + desc * label; // text_box's first baseline is one size below the top
        let moon_cap_top = MOON_Y - cap * label / 2.0; // text_mid centres the caps
        let row_top = (STAMP_Y - STAMP_R).min(STAMP_Y - cap * STAMP_PX / 2.0);
        let row_bottom = (STAMP_Y + STAMP_R).max(STAMP_Y + cap * STAMP_PX / 2.0);
        assert!(row_top - breakdown_ink >= 2.0, "{row_top} under the breakdown's descenders at {breakdown_ink}");
        assert!(moon_cap_top - row_bottom >= 2.0, "{row_bottom} over the moon label's caps at {moon_cap_top}");
    }

    #[test]
    fn an_unlock_has_a_short_form_and_a_sentence() {
        let _serial = crate::ui::local::serial();
        assert_eq!(unlock_name(Unlock::Burner, Form::Short), "a new burner");
        assert_eq!(unlock_name(Unlock::Burner, Form::Sentence), "a 3rd burner in the kitchen");
        assert_eq!(unlock_name(Unlock::Place(Place::Kitchen), Form::Short), "the kitchen");
        assert_eq!(unlock_name(Unlock::Place(Place::Kitchen), Form::Sentence), "the kitchen wakes");
    }

    #[test]
    fn the_total_at_rate_15_is_what_the_bank_got() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        let (t0, before) = (1_000_000, s.bank.moves);
        let mut f = coven_meta::focus::Session::start(t0, coven_meta::focus::DEFAULT_PRESET);
        f.rate = 15;
        for m in 1..=25 {
            f.recalc(t0 + m * 60, &mut s.bank, &[]);
        }
        s.focus = Some(f);
        s.settle(t0 + 26 * 60, 0);
        let Save { bank, focus, rewards, garden, .. } = &mut s;
        let roll = rewards.reveal(focus.as_mut().unwrap(), bank, &mut garden.mana).unwrap_or(0);
        let b = s.focus.as_ref().unwrap().bonus.clone().unwrap();
        assert!(b.first_ever > 0, "first ever pays too");
        assert_eq!(paid(s.focus.as_ref(), &b, roll), s.bank.moves - before);
    }

    fn moon_6() -> Save {
        Save { progress: Progress { xp: xp::xp_for(6), ..Default::default() }, told: 5, ..Save::new() }
    }

    #[test]
    fn a_level_up_names_the_place_first_and_every_other_row() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        coven_meta::xp::grant_xp(&mut s, 60 + 25); // SIGILS_XP=60 and a 25-minute session: levels 2 and 3 at once
        let (title, rest, place) = level_up_words(s.news(), false, true);
        assert_eq!((title.as_str(), place), ("the kitchen woke!", Some((Place::Kitchen, "kitchen"))));
        assert_eq!(rest, ["edamame seeds", "bok choy seeds", "pumpkin seeds", "tomato seeds"], "the barn is studied (#1545), so no animal yet (#1601)");
        let (_, built, _) = level_up_words(s.news(), true, true);
        assert_eq!(built.last().map(String::as_str), Some("the hen"), "the hen is announced once the barn is built");
        assert_eq!(next(Screen::FocusDone, Place::Kitchen.event(), false).0, Screen::KitchenPlace);
        assert_eq!(next(Screen::Journal, Place::Kitchen.event(), false).0, Screen::KitchenPlace, "the journal's card opens it too");
    }

    #[test]
    fn the_mushroom_row_waits_for_the_caves() {
        let _serial = crate::ui::local::serial();
        let s = moon_6();
        let named = |caves| level_up_words(s.news(), true, caves).1.iter().any(|r| r.contains("mushrooms"));
        assert!(!named(false), "no Caves, no mushroom seeds to name (#1637)");
        assert!(named(true));
    }

    #[test]
    fn a_full_session_stamps_violet_s_plus_one_and_the_words_dont_repeat_it() {
        let _serial = crate::ui::local::serial();
        let full = coven_meta::bonus::sigil_mana(25);
        assert!(crate::screens::win::mana_stamps(full).contains(&(coven_meta::garden::PURPLE, 1)), "violet's +1 has its stamp");
        let (mana, violet) = (coven_meta::garden::MANA, coven_meta::garden::name(coven_meta::garden::PURPLE));
        assert!(breakdown(25, 0, &[], &full).ends_with(&format!("+2 {mana} each in 5 colours · +1 {violet} {mana}")), "with no row, the words say it");
        assert_eq!(breakdown(25, 0, &[], &[0; 6]), "25 min focused", "with the row up, the page passes no sigils, so the words don't repeat it (#1658)");
    }

    #[test]
    fn no_level_up_card_names_what_she_cant_get() {
        let _serial = crate::ui::local::serial();
        let mut s = Save { told: 4, ..Save::new() };
        coven_meta::xp::grant_xp(&mut s, xp::xp_for(5));
        assert!(s.news().iter().any(|r| r.1 == Unlock::Animal(coven_meta::barn::Animal::Bees)), "the bees' row is still in the table");
        let (title, rest, _) = level_up_words(s.news(), false, true);
        assert_eq!(title, "level 5!");
        assert!(!rest.iter().any(|r| r.contains("bees")), "no flowers, so no hive and no bees (#1344): {rest:?}");
        assert!(!rest.iter().any(|r| r.contains("caves") || r.contains("violet") || r.contains("barn")), "{rest:?}");
    }

    #[test]
    fn no_place_woke_says_her_moon() {
        let _serial = crate::ui::local::serial();
        let s = moon_6();
        let (title, _, place) = level_up_words(s.news(), false, true);
        assert_eq!((title.as_str(), place), ("level 6!", None));
    }

    #[test]
    fn full_moon_holds_then_bursts_before_the_level_appears() {
        let _serial = crate::ui::local::serial();
        assert_eq!(level_reveal(0.0), (0.0, 0.0, 0.0));
        assert_eq!(level_reveal(0.75), (1.0, 0.0, 0.0));
        let (grow, burst, title) = level_reveal(0.97);
        assert_eq!((grow, title), (1.0, 0.0));
        assert!(burst > 0.0 && burst < 1.0);
        assert_eq!(level_reveal(2.6), (1.0, 1.0, 1.0));
        assert_eq!(level_reveal(f32::INFINITY), (1.0, 1.0, 1.0));
    }

    #[test]
    fn her_moon_fills_toward_the_next() {
        let _serial = crate::ui::local::serial();
        let p = Progress { xp: xp::xp_for(5) + 135, ..Default::default() }; // moon 5 runs 275..450
        let (fill, line) = moon_line(&p);
        assert_eq!(line, "full in 40 focused min");
        assert!((fill - 135.0 / 175.0).abs() < 1e-6);
        assert_eq!(moon_line(&Progress::default()), (0.0, "full in 10 focused min".to_string()));
    }

    #[test]
    fn a_seal_sessions_reveal_starts_when_the_cast_lands() {
        let _serial = crate::ui::local::serial();
        // page open 5 s, cast landed just now: the moon has not grown yet
        assert_eq!(reveal(true, reveal_clock(5.0, Some(0.0))), Some((0.0, 0.0, 0.0)));
        assert_eq!(reveal_clock(5.0, Some(-0.4)), -0.4, "still landing");
        assert_eq!(reveal_clock(5.0, Some(0.75)), 0.75);
        assert_eq!(reveal_clock(0.75, None), 0.75, "no seal: from the page opening");
    }

    #[test]
    fn only_a_level_up_plays_the_reveal() {
        let _serial = crate::ui::local::serial();
        for since in [1.0, 2.0, 3.5] {
            assert_eq!(reveal(false, since), None);
            assert_eq!(reveal(true, since), Some(level_reveal(since)));
        }
        let p = Progress { xp: xp::xp_for(5) + 135, ..Default::default() };
        assert_eq!(moon_label(&p, false), format!("level {} · full in 40 focused min", p.level()));
        assert!(!moon_label(&p, true).contains("level "));
    }

    #[test]
    fn the_big_locket_is_a_woken_place_else_play() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        coven_meta::xp::grant_xp(&mut s, 25);
        assert_eq!(big_place(s.news()), Some(Place::Kitchen));
        assert_eq!(big_place(moon_6().news()), None, "moon 6 wakes no place: play");
        assert_eq!(big_place(&[]), None);
        for p in [Place::Kitchen, Place::Caves, Place::Barn] {
            assert_eq!(next(Screen::FocusDone, p.event(), false).0, [Screen::KitchenPlace, Screen::CavesPlace, Screen::BarnPlace][p as usize]);
        }
    }

    #[test]
    fn the_find_charm_waits_for_the_seal() {
        let _serial = crate::ui::local::serial();
        let found = Some((coven_meta::focus::Find::Bloom, 2));
        assert!(find_charm(found, "", true, Vec2::ZERO, 26.0).unwrap().0.is_dim(), "veiled before the seal");
        let (charm, _, go) = find_charm(found, "", false, Vec2::ZERO, 26.0).unwrap();
        assert!(!charm.is_dim(), "lit after it");
        assert_eq!(go, Event::Garden);
        let (_, _, study) = find_charm(Some((coven_meta::focus::Find::Study, 2)), "", false, Vec2::ZERO, 26.0).unwrap();
        assert_ne!(next(Screen::FocusDone, study, false).0, Screen::FocusDone, "every find leads off FocusDone (#1331)");
        assert!(find_charm(None, "", false, Vec2::ZERO, 26.0).is_none());
        assert!(find_label(found).contains(coven_meta::garden::name(2)), "the caption names the colour");
    }

    #[test]
    fn her_cloud_says_one_thing_by_priority() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        coven_meta::xp::grant_xp(&mut s, 25 + 60);
        let lines = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
        assert_eq!(cloud_says(s.news(), false, true, 2, true, None), (lines("the kitchen woke!", "& edamame seeds & more"), Some(Event::OpenKitchen)), "a level-up first");
        assert_eq!(cloud_says(moon_6().news(), false, true, 0, false, None).1, None, "her moon alone leads nowhere new");
        assert_eq!(cloud_says(&[], false, true, 1, true, None), (lines("a bud bloomed!", "come and see?"), Some(Event::OpenBloom)), "then a bloom");
        assert_eq!(cloud_says(&[], false, true, 0, true, None), (lines("that's okay!", "stretch with me?"), None), "then an early end (#980)");
        assert_eq!(cloud_says(&[], false, true, 0, false, None), (lines("break time!", "back to your body?"), None));
        let mut shelf = coven_meta::shelf::Shelf::default();
        let laundry = shelf.items.iter().find(|i| i.starter && i.id == 6).unwrap();
        let end = Some(coven_meta::task_lines::end(laundry));
        assert_eq!(cloud_says(&[], false, true, 0, false, end), (lines("everything smells like clouds now", "back to your body?"), None), "the task's end line leads (#1324)");
        assert_eq!(cloud_says(&[], false, true, 0, true, end).0, lines("that's okay!", "stretch with me?"), "an early end outranks it");
        assert!(shelf.add("my own task", coven_meta::body_charm::Glyph::Initial, 0, false));
        let custom_end = Some(coven_meta::task_lines::end(shelf.items.last().unwrap()));
        assert_eq!(cloud_says(&[], false, true, 0, false, custom_end), (lines("you did it, i'm proud of you", "back to your body?"), None));
        assert_eq!(next(Screen::FocusDone, Event::OpenBloom, false).0, Screen::GardenPlace);
        assert_eq!(next(Screen::FocusDone, Event::Garden, false).0, Screen::GardenPlace);
    }

    #[test]
    fn no_xp_bank_or_footer_on_the_page() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        coven_meta::xp::grant_xp(&mut s, 25 + 60);
        let mut said = vec![breakdown(25, 3, &[("first ever", 15), ("first today", 5), ("cast", 12)], &[2, 0, 2, 0, 0, 0]), breakdown(0, 0, &[], &[]), moon_line(&s.progress).1];
        let six = moon_6();
        for (up, blooms, early) in [(s.news(), 0, false), (six.news(), 0, false), (&[][..], 1, false), (&[][..], 0, true), (&[][..], 0, false)] {
            said.extend(cloud_says(up, false, true, blooms, early, None).0);
        }
        assert_eq!(said[0], format!("25 min focused · 3 wandered · +15 first ever · +5 first today · +12 cast · +2 {} each in 2 colours", coven_meta::garden::MANA));
        assert_eq!(said[1], "", "nothing happened: no line");
        for t in &said[..2] {
            assert!(!t.to_lowercase().contains("level"), "{t:?} names the player level in the where-it-came-from line");
        }
        for t in &said {
            for no in ["xp", "bank", "focused today", "played today", "moon "] {
                assert!(!t.to_lowercase().contains(no), "{t:?} says {no:?}");
            }
        }
    }

    #[test]
    fn the_first_break_teaches_once() {
        let _serial = crate::ui::local::serial();
        let mut s = Save::new();
        assert!(buzz_line(&s).is_some() && coven_meta::tutorial::due(&s, "focus:break"));
        taught(&mut s);
        assert!(buzz_line(&s).is_none() && !coven_meta::tutorial::due(&s, "focus:break"));
        let mut off = Save::new();
        off.tutorial = false;
        assert!(buzz_line(&off).is_none(), "tutorial off: silent");
        let mut quiet = Save::new();
        quiet.sounds[2] = false;
        assert!(buzz_line(&quiet).is_none(), "buzz off: no promise");
    }

    #[test]
    fn a_lesson_hand_waits_before_it_shows() {
        let _serial = crate::ui::local::serial();
        assert!(!waited(0, true, 10.0, 1.5));
        assert!(!waited(0, true, 11.4, 1.5));
        assert!(waited(0, true, 11.5, 1.5));
        assert!(!waited(0, false, 12.0, 1.5), "gone resets it");
        assert!(!waited(0, true, 12.1, 1.5));
    }

    #[test]
    fn veiled_lockets_swallow_taps_and_nudge() {
        let _serial = crate::ui::local::serial();
        assert!(gate(Some(Event::Garden), None, true) == (None, true), "a veiled tap is swallowed and nudges");
        assert!(gate(Some(Event::Garden), Some(Event::Garden), true) == (Some(Event::Garden), false), "the cloud's own tap goes through");
        assert!(gate(None, None, true) == (None, false), "no tap, no nudge");
        assert!(gate(Some(Event::OpenLevel), None, false) == (Some(Event::OpenLevel), false), "no veil, no gate");
    }

    #[test]
    fn the_centre_is_play_until_the_garden_wakes() {
        let _serial = crate::ui::local::serial();
        let plate = |s: Step| house_map::step_plate(&Save::new(), s);
        assert!(centre(false, Some(Place::Barn), Step::Kitchen, plate(Step::Kitchen)).is_none(), "forced to Play before the garden wakes");
        assert!(centre(true, None, Step::Play, plate(Step::Play)).is_none());
        assert!(centre(true, Some(Place::Barn), Step::Play, plate(Step::Play)).is_some_and(|c| !c.2));
        assert!(centre(true, None, Step::Kitchen, plate(Step::Kitchen)).is_some_and(|c| c.2));
    }

    #[test]
    fn tap_rects_do_not_overlap() {
        let _serial = crate::ui::local::serial();
        let sq = |x: f32, y: f32, r: f32| Rect::new(x - r, y - r, 2.0 * r, 2.0 * r);
        let ([lx, mx, rx], ly) = LOCKETS;
        let (sr, br) = (LOCKET_R.0 + 10.0, LOCKET_R.1 + 10.0); // a locket answers 10 px past its radius
        let rects = [
            ("her", Rect::new(HER.0, HER.1, HER.2, HER.3)),
            ("cloud", Rect::new(CLOUD.0, CLOUD.1, CLOUD.2, CLOUD.3)),
            ("spell", sq(SPELL.0, SPELL.1, SPELL.2)),
            ("left", sq(lx, ly, sr)),
            ("centre", sq(mx, ly, br)),
            ("right", sq(rx, ly, sr)),
        ];
        for (i, a) in rects.iter().enumerate() {
            assert!(a.1.x >= 0.0 && a.1.right() <= 390.0 && a.1.bottom() <= 844.0, "{} leaves the page", a.0);
            for b in &rects[i + 1..] {
                assert!(!a.1.overlaps(&b.1), "{} overlaps {}", a.0, b.0);
            }
        }
    }

    #[test]
    fn offer_tap_rects_do_not_overlap() {
        let _serial = crate::ui::local::serial();
        let sq = |(x, y): (f32, f32), r: f32| Rect::new(x - r, y - r, 2.0 * r, 2.0 * r);
        // a break charm hangs 46 under the garland, which sags 22 at its middle (body_charms::charm_at); r 24 + 10
        let charm = |j: usize, n: usize| {
            let u = (j as f32 + 0.5) / n as f32;
            sq((30.0 + 330.0 * u, CHARMS_Y + 46.0 + 22.0 * 4.0 * u * (1.0 - u)), 34.0)
        };
        let fixed = [
            ("not now", control::link_hit(NOT_NOW.0 - 30.0, NOT_NOW.1, 13.0, 60.0, 1.0)), // "not now" is under 60 px at 13
            ("face-down", Rect::new(150.0, 672.0 + OFFER_DY - 40.0, 115.0, 80.0)),      // its tipping phone, dots and cushion
        ];
        // 6 lockets: the full garland's question; 5: the most open journeys
        for n in [1, 5, 6] {
            let mut rects: Vec<(String, Rect)> = (0..n).map(|i| (format!("offer {i}/{n}"), sq(offer_at(i, n), OFFER.1 + 10.0))).collect();
            rects.extend(fixed.iter().map(|(s, r)| (s.to_string(), *r)));
            for (i, a) in rects.iter().enumerate() {
                assert!(a.1.x >= 0.0 && a.1.right() <= 390.0 && a.1.bottom() <= 844.0, "{} leaves the page", a.0);
                assert!(a.1.y >= OFFER.0 - OFFER.1 - 10.0, "{} climbs into the charm row", a.0);
                for b in &rects[i + 1..] {
                    assert!(!a.1.overlaps(&b.1), "{} overlaps {}", a.0, b.0);
                }
            }
            for c in 1..=6 {
                for j in 0..c {
                    for a in &rects {
                        assert!(!a.1.overlaps(&charm(j, c)), "{} overlaps charm {j}/{c}", a.0);
                    }
                }
            }
        }
    }
}
