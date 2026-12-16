//! Body charms (#301): small real-life actions on a garland (water, stretch, breathe, walk...). A tap logs one for
//! today (the day starts at 6am) and pays +1 of its mana colour into the garden's mana, the store the board pays.
//! Plain "charm" is the satchel power-up, so this is always "body charm".
use crate::bonus::day;
use crate::garden;
use serde::{Deserialize, Serialize};

/// Every icon a charm can wear, in the editor's order (`Initial` is only a fallback).
pub const ALL: [Glyph; 44] = [
    Glyph::Drop,
    Glyph::Stretch,
    Glyph::Breath,
    Glyph::Steps,
    Glyph::Vitamins,
    Glyph::Apple,
    Glyph::Tea,
    Glyph::Shower,
    Glyph::Tooth,
    Glyph::RestEyes,
    Glyph::Bath,
    Glyph::Bottle,
    Glyph::Carrot,
    Glyph::Meditate,
    Glyph::Yoga,
    Glyph::Dance,
    Glyph::Bed,
    Glyph::Moon,
    Glyph::PhoneDown,
    Glyph::Candle,
    Glyph::Pray,
    Glyph::Sun,
    Glyph::Tree,
    Glyph::Sprout,
    Glyph::Window,
    Glyph::Bubble,
    Glyph::Hug,
    Glyph::Hi,
    Glyph::Phone,
    Glyph::Cat,
    Glyph::Letter,
    Glyph::Laugh,
    Glyph::Heart,
    Glyph::Star,
    Glyph::Broom,
    Glyph::Kettle,
    Glyph::Plate,
    Glyph::Washer,
    Glyph::Journal,
    Glyph::Book,
    Glyph::Pencil,
    Glyph::Music,
    Glyph::Palette,
    Glyph::Yarn,
];

/// The most body charms the garland holds.
pub const MAX: usize = 6;
/// The most a session's break list holds (#898).
pub const PICKS: usize = 4;

/// A body charm's picture: a built-in glyph, or the first letter of its name for one she wrote.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Glyph {
    Drop,
    Stretch,
    Breath,
    Steps,
    Vitamins,
    Apple,
    Tea,
    Shower,
    Tooth,
    RestEyes,
    Bath,
    Bottle,
    Carrot,
    Meditate,
    Yoga,
    Dance,
    Bed,
    Moon,
    PhoneDown,
    Candle,
    Pray,
    Sun,
    Tree,
    Sprout,
    Window,
    Bubble,
    Hug,
    Hi,
    Phone,
    Cat,
    Letter,
    Laugh,
    Heart,
    Star,
    Broom,
    Kettle,
    Plate,
    Washer,
    Journal,
    Book,
    Pencil,
    Music,
    Palette,
    Yarn,
    /// An old save's own charm with no icon: the first letter of its name. Never offered.
    Initial,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BodyCharm {
    pub name: String,
    pub glyph: Glyph,
    /// Its mana colour, a gem index (rose, amber, sun, mint, sky, violet).
    pub gem: u8,
}

impl BodyCharm {
    pub fn new(name: &str, glyph: Glyph, gem: u8) -> BodyCharm {
        BodyCharm { name: name.into(), glyph, gem }
    }
    /// Its label after the break, "what did you do?": the defaults in the past tense, any other as it is.
    pub fn past(&self) -> &str {
        match self.name.as_str() {
            "water" => "drank water",
            "stretch" => "stretched",
            "breathe" => "breathed",
            "walk" => "walked",
            "eat something" => "eaten in the last 3 hours?",
            n => n,
        }
    }
}

/// The garland a new save starts with: water (sky), stretch (sun), breathe (amber), walk (mint).
pub fn defaults() -> Vec<BodyCharm> {
    vec![
        BodyCharm::new("water", Glyph::Drop, garden::SKY),
        BodyCharm::new("stretch", Glyph::Stretch, garden::SUN),
        BodyCharm::new("breathe", Glyph::Breath, garden::AMBER),
        BodyCharm::new("walk", Glyph::Steps, garden::GREEN),
    ]
}

/// A real first launch's garland (#1134): water only. The shelf offers the rest.
pub fn starter() -> Vec<BodyCharm> {
    defaults().into_iter().take(1).collect()
}

/// The "more charms" shelf in the editor: stretch, breathe, walk and the extras, minus any already on `garland`.
pub fn shelf(garland: &[BodyCharm]) -> Vec<BodyCharm> {
    let all = [
        BodyCharm::new("stretch", Glyph::Stretch, garden::SUN),
        BodyCharm::new("breathe", Glyph::Breath, garden::AMBER),
        BodyCharm::new("walk", Glyph::Steps, garden::GREEN),
        BodyCharm::new("say hi", Glyph::Hi, garden::ROSE),
        BodyCharm::new("kitchen", Glyph::Kettle, garden::AMBER),
        BodyCharm::new("sunshine", Glyph::Sun, garden::SUN),
        BodyCharm::new("text a friend", Glyph::Bubble, garden::PURPLE),
    ];
    all.into_iter().filter(|c| garland.iter().all(|g| g.name != c.name)).collect()
}

/// "just rest", the break's own answer: it counts as an answer but pays nothing and is never on the garland.
pub fn rest() -> BodyCharm {
    BodyCharm::new("just rest", Glyph::Moon, garden::PURPLE)
}

/// A themed path of charms (#1085): the player picks it, a moon opens it, logging walks it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Journey {
    Body,
    People,
    Move,
    Rest,
    Mornings,
}

pub const JOURNEYS: [Journey; 5] = [Journey::Body, Journey::People, Journey::Move, Journey::Rest, Journey::Mornings];
/// Different days of logging a journey needs before its next charm is offered.
const STEP_DAYS: usize = 3;
/// How long "not now" rests every offer.
const REST_DAYS: u64 = 7;
const DAYS_KEPT: usize = 30;

impl Journey {
    /// The moon that opens it (Body is there from the start).
    pub fn moon(self) -> u32 {
        [0, 3, 4, 5, 6][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["body", "people", "move", "rest", "mornings & nights"][self as usize]
    }
    /// Its charms, in order.
    pub fn charms(self) -> Vec<BodyCharm> {
        let c = BodyCharm::new;
        match self {
            Journey::Body => vec![c("water", Glyph::Drop, garden::SKY), c("eat something", Glyph::Plate, garden::GREEN), c("stretch", Glyph::Stretch, garden::SUN)],
            Journey::People => vec![c("text a friend", Glyph::Bubble, garden::PURPLE), c("say hi", Glyph::Hi, garden::ROSE), c("call someone", Glyph::Phone, garden::PURPLE)],
            Journey::Move => vec![c("walk", Glyph::Steps, garden::GREEN), c("go outside", Glyph::Sun, garden::SUN), c("dance", Glyph::Dance, garden::ROSE)],
            Journey::Rest => vec![c("breathe", Glyph::Breath, garden::AMBER), c("rest eyes", Glyph::RestEyes, garden::SKY), c("tea", Glyph::Tea, garden::AMBER)],
            Journey::Mornings => vec![c("after I wake up: brush teeth", Glyph::Tooth, garden::SKY), c("before bed: phone down", Glyph::PhoneDown, garden::PURPLE)],
        }
    }
}

/// What a break's cue offers (#1085): open journeys to start (`Open`), or a started journey's next charm (`Walk`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Offer {
    Open(Vec<Journey>),
    Walk(Journey),
}

/// Where each journey stands, and what she has learned.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Journeys {
    /// Started journeys, oldest first: the next charm's index and the day of the last step.
    started: Vec<(Journey, u8, u64)>,
    rest_until: Option<u64>,
    offered_day: Option<u64>,
    /// Graduated charms: habits now, off the garland and unpaid.
    pub learned: Vec<BodyCharm>,
}

impl Default for Journeys {
    /// Body is started with water done, so an old save is offered "eat something" next, never a repeat.
    fn default() -> Journeys {
        Journeys { started: vec![(Journey::Body, 1, 0)], rest_until: None, offered_day: None, learned: vec![] }
    }
}

impl Journeys {
    fn is_default(&self) -> bool {
        *self == Journeys::default()
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BodyCharms {
    pub garland: Vec<BodyCharm>,
    /// The day `today` counts (`bonus::day`).
    #[serde(default)]
    day: Option<u64>,
    /// Today's taps, by name.
    #[serde(default)]
    today: Vec<(String, u32)>,
    /// The last session's break list, by name; empty until she changes it (then the garland's first `PICKS`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    picks: Vec<String>,
    /// Charms taken off the break list, most recent first (at most `PICKS` * 2): the tray offers them first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    recent: Vec<String>,
    /// Each day she logged, the last `DAYS_KEPT` (#1085).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    days: Vec<u64>,
    /// Skipped while untouched, so a save that never met a journey keeps its old layout.
    #[serde(default, skip_serializing_if = "Journeys::is_default")]
    pub journeys: Journeys,
    /// Shelf extras she deleted or renamed away, so `pool` stops offering them (and absorb stops re-adding them).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    dropped: Vec<String>,
    /// The shelf's shown items that aren't on the garland (#1304), so any of them can be on the break list. Rebuilt
    /// from the shelf by `Save::sync_shelf`, never saved.
    #[serde(skip)]
    pub owned: Vec<BodyCharm>,
    /// Names hung since the last `Save::sync_shelf`, so it can show them on the shelf; never saved.
    #[serde(skip)]
    pub(crate) fresh: Vec<String>,
}

impl Default for BodyCharms {
    fn default() -> BodyCharms {
        BodyCharms { garland: defaults(), day: None, today: vec![], picks: vec![], recent: vec![], days: vec![], journeys: Journeys::default(), dropped: vec![], owned: vec![], fresh: vec![] }
    }
}

impl BodyCharms {
    /// Logs `c` for today and pays +1 of its colour into `mana`.
    pub fn log(&mut self, c: &BodyCharm, now: u64, off: i32, mana: &mut [u32; 6]) {
        let d = day(now, off);
        if self.day != Some(d) {
            (self.day, self.today) = (Some(d), vec![]);
            self.days.push(d);
            self.days.drain(..self.days.len().saturating_sub(DAYS_KEPT));
        }
        match self.today.iter_mut().find(|(n, _)| *n == c.name) {
            Some((_, k)) => *k += 1,
            None => self.today.push((c.name.clone(), 1)),
        }
        mana[c.gem as usize % 6] += 1;
    }

    /// How many times `name` was logged today.
    pub fn count(&self, name: &str, now: u64, off: i32) -> u32 {
        if self.day != Some(day(now, off)) {
            return 0;
        }
        self.today.iter().find(|(n, _)| n == name).map_or(0, |&(_, k)| k)
    }

    /// Every charm a break list can take: the garland, then the shelf's.
    pub fn pool(&self) -> Vec<BodyCharm> {
        let more = shelf(&self.garland).into_iter().filter(|c| self.journeys.learned.iter().all(|g| g.name != c.name) && !self.dropped.contains(&c.name));
        let mut all: Vec<BodyCharm> = self.garland.iter().cloned().chain(more).collect();
        for c in &self.owned {
            if all.iter().all(|a| a.name != c.name) {
                all.push(c.clone());
            }
        }
        all
    }

    /// The charms `names` stand for, at most `PICKS`; a name no longer in the pool is dropped.
    pub fn resolve(&self, names: &[String]) -> Vec<BodyCharm> {
        let pool = self.pool();
        names.iter().filter_map(|n| pool.iter().find(|c| c.name == *n).cloned()).take(PICKS).collect()
    }

    /// What the tray offers: the charms not on the break list, recently taken off first, then the garland, then the shelf.
    pub fn tray(&self) -> Vec<BodyCharm> {
        let on: Vec<String> = self.picked().into_iter().map(|c| c.name).collect();
        let (pool, mut out) = (self.pool(), Vec::<BodyCharm>::new());
        let first = self.recent.iter().filter_map(|n| pool.iter().find(|c| c.name == *n));
        for c in first.chain(pool.iter()) {
            if !on.contains(&c.name) && out.iter().all(|o| o.name != c.name) {
                out.push(c.clone());
            }
        }
        out
    }

    /// The break list a new session starts with: the last picks, or the garland's first `PICKS`.
    pub fn picked(&self) -> Vec<BodyCharm> {
        let p = self.resolve(&self.picks);
        if p.is_empty() { self.garland.iter().take(PICKS).cloned().collect() } else { p }
    }

    /// Adds `name` to the break list; false when it's full, already on it, or not a charm she has.
    pub fn add_pick(&mut self, name: &str) -> bool {
        let mut now: Vec<String> = self.picked().into_iter().map(|c| c.name).collect();
        let ok = now.len() < PICKS && !now.iter().any(|n| n == name) && self.pool().iter().any(|c| c.name == name);
        if ok {
            now.push(name.into());
            self.picks = now;
            self.recent.retain(|n| n != name);
        }
        ok
    }

    /// `name` became the focus task, which is no charm in the break row: off the list, and if it was the only pick another
    /// charm takes its place, so a session keeps one.
    pub fn make_task(&mut self, name: &str) {
        if self.picked().len() == 1 && self.picked()[0].name == name {
            if let Some(c) = self.tray().into_iter().find(|c| c.name != name) {
                self.add_pick(&c.name);
            }
        }
        self.drop_pick(name);
    }

    /// Takes `name` off the break list; the last one stays, so a session always has a list.
    pub fn drop_pick(&mut self, name: &str) -> bool {
        let now: Vec<String> = self.picked().into_iter().map(|c| c.name).collect();
        let ok = now.len() > 1 && now.iter().any(|n| n == name);
        if ok {
            self.picks = now.into_iter().filter(|n| n != name).collect();
            self.recent.retain(|n| n != name);
            self.recent.insert(0, name.into());
            self.recent.truncate(PICKS * 2);
        }
        ok
    }

    /// Whether `c` is already hers: on the garland or learned, by name or icon ("sunshine" is "go outside").
    pub fn taken(&self, c: &BodyCharm) -> bool {
        self.garland.iter().chain(&self.journeys.learned).any(|g| g.name == c.name || g.glyph == c.glyph)
    }

    /// The first charm of `j` at or after index `from` that isn't hers yet, with its index.
    fn next_charm(&self, j: Journey, from: u8) -> Option<(u8, BodyCharm)> {
        j.charms().into_iter().enumerate().skip(from as usize).find(|(_, c)| !self.taken(c)).map(|(i, c)| (i as u8, c))
    }

    /// What the break's cue offers today, if anything (#1085): an opening before a walking step, the oldest journey first;
    /// none the day one was answered, or while "not now" rests. `moon` is the player level, `day` is `bonus::day`.
    pub fn offer(&self, moon: u32, day: u64) -> Option<Offer> {
        let js = &self.journeys;
        if js.offered_day == Some(day) || js.rest_until.is_some_and(|r| day < r) {
            return None;
        }
        let open: Vec<Journey> = JOURNEYS.into_iter().filter(|&j| j.moon() <= moon && js.started.iter().all(|s| s.0 != j) && self.next_charm(j, 0).is_some()).collect();
        if !open.is_empty() {
            return Some(Offer::Open(open));
        }
        let stepped = |last: u64| self.days.iter().filter(|&&d| d > last).count() >= STEP_DAYS;
        js.started.iter().find(|&&(j, n, last)| stepped(last) && self.next_charm(j, n).is_some()).map(|s| Offer::Walk(s.0))
    }

    /// The charm that taking `j` would add.
    pub fn charm_for(&self, j: Journey) -> Option<BodyCharm> {
        let n = self.journeys.started.iter().find(|s| s.0 == j).map_or(0, |s| s.1);
        self.next_charm(j, n).map(|(_, c)| c)
    }

    /// Takes `j`'s next charm (starting `j` if need be) on `day`, onto the garland and the break list. A full garland needs
    /// `graduate`, the name of the charm that becomes a habit and leaves it. None when `j` has none left, or the garland
    /// is full and `graduate` isn't on it.
    pub fn take(&mut self, j: Journey, day: u64, graduate: Option<&str>) -> Option<BodyCharm> {
        let n = self.journeys.started.iter().find(|s| s.0 == j).map_or(0, |s| s.1);
        let (i, c) = self.next_charm(j, n)?;
        if self.garland.len() >= MAX {
            let at = self.garland.iter().position(|g| Some(g.name.as_str()) == graduate)?;
            let g = self.garland.remove(at);
            self.picks.retain(|p| *p != g.name);
            self.journeys.learned.push(g);
        }
        self.make(c.clone(), true);
        match self.journeys.started.iter_mut().find(|s| s.0 == j) {
            Some(s) => (s.1, s.2) = (i + 1, day),
            None => self.journeys.started.push((j, i + 1, day)),
        }
        self.journeys.offered_day = Some(day);
        Some(c)
    }

    /// "not now": every offer rests a week.
    pub fn rest_offers(&mut self, day: u64) {
        (self.journeys.rest_until, self.journeys.offered_day) = (Some(day + REST_DAYS), Some(day));
    }

    /// A learned charm comes back onto the garland, if there's room.
    pub fn relearn(&mut self, name: &str) -> bool {
        let Some(at) = self.journeys.learned.iter().position(|c| c.name == name).filter(|_| self.garland.len() < MAX && self.garland.iter().all(|g| g.name != name)) else { return false };
        let c = self.journeys.learned.remove(at);
        self.hang(c)
    }

    /// Hangs `c` on the first open hook; false when the garland is full or already has one by that name.
    pub fn hang(&mut self, c: BodyCharm) -> bool {
        let ok = self.garland.len() < MAX && !c.name.trim().is_empty() && self.garland.iter().all(|g| g.name != c.name);
        if ok {
            self.dropped.retain(|n| *n != c.name);
            self.fresh.push(c.name.clone());
            self.garland.push(c);
        }
        ok
    }

    /// Follows a shelf rename: every place a charm is kept by name (the garland, learned, picks, today's taps).
    pub fn rename(&mut self, old: &str, new: &str) {
        let swap = |n: &mut String| if n == old { *n = new.into() };
        self.garland.iter_mut().chain(&mut self.journeys.learned).for_each(|c| swap(&mut c.name));
        self.picks.iter_mut().chain(&mut self.recent).for_each(swap);
        self.today.iter_mut().for_each(|(n, _)| swap(n));
        self.drop_name(old);
    }
    /// Follows a shelf delete: off the garland, the learned list and the break list.
    pub fn forget(&mut self, name: &str) {
        self.garland.retain(|c| c.name != name);
        self.journeys.learned.retain(|c| c.name != name);
        self.picks.retain(|n| n != name);
        self.recent.retain(|n| n != name);
        self.drop_name(name);
    }
    fn drop_name(&mut self, name: &str) {
        if !self.dropped.iter().any(|n| n == name) {
            self.dropped.push(name.into());
        }
    }
    /// The day `today` counts and its taps by name, for migrating them into the shelf's history.
    pub fn taps(&self) -> Option<(u64, &[(String, u32)])> {
        self.day.map(|d| (d, &self.today[..]))
    }

    /// Hangs a charm she just made; made from FocusSetup's tray (`list`), it also goes on the break list if there's room (#898).
    pub fn make(&mut self, c: BodyCharm, list: bool) -> bool {
        let name = c.name.clone();
        let ok = self.hang(c);
        if ok && list {
            self.add_pick(&name);
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Save;

    const T0: u64 = 1_700_000_000;

    #[test]
    fn past_tense_for_defaults_only() {
        let past = |n: &str| BodyCharm::new(n, Glyph::Drop, 0).past().to_string();
        assert_eq!((past("water"), past("breathe"), past("laundry")), ("drank water".into(), "breathed".into(), "laundry".into()));
    }

    #[test]
    fn a_tap_pays_one_of_its_colour_and_counts_for_today() {
        let mut s = Save::new();
        let water = s.body_charms.garland[0].clone();
        s.body_charms.log(&water, T0, 0, &mut s.garden.mana);
        s.body_charms.log(&water, T0 + 60, 0, &mut s.garden.mana);
        assert_eq!(s.garden.mana, [0, 0, 0, 0, 2, 0], "water pays sky, no cap");
        assert_eq!(s.body_charms.count("water", T0 + 60, 0), 2);
        assert_eq!(s.body_charms.count("walk", T0 + 60, 0), 0);
    }

    #[test]
    fn the_count_starts_over_at_6am_local() {
        let off = -8 * 3600;
        let six_am = (T0 / 86_400 + 1) * 86_400 + 6 * 3600 + 8 * 3600;
        let mut c = BodyCharms::default();
        let water = c.garland[0].clone();
        c.log(&water, six_am - 1, off, &mut [0; 6]);
        assert_eq!(c.count("water", six_am - 1, off), 1);
        assert_eq!(c.count("water", six_am, off), 0, "a new day");
        c.log(&water, six_am, off, &mut [0; 6]);
        assert_eq!(c.count("water", six_am, off), 1);
    }

    #[test]
    fn the_garland_holds_six_and_no_repeats() {
        let mut c = BodyCharms::default();
        assert!(!c.hang(defaults()[0].clone()), "water is already on it");
        assert!(!c.hang(BodyCharm::new("  ", Glyph::Initial, 0)), "a name is needed");
        for s in shelf(&c.garland).into_iter().take(2) {
            assert!(c.hang(s));
        }
        assert_eq!(c.garland.len(), MAX);
        assert!(!c.hang(shelf(&c.garland)[0].clone()), "full at six");
    }

    #[test]
    fn old_saves_with_the_first_nine_icons_still_load() {
        for g in ["Heart", "Kettle", "Moon", "Initial", "Drop"] {
            let c: BodyCharm = serde_json::from_str(&format!(r#"{{"name":"x","glyph":"{g}","gem":1}}"#)).unwrap();
            assert_eq!(format!("{:?}", c.glyph), g);
        }
        assert!(!ALL.contains(&Glyph::Initial) && ALL.len() == 44);
    }

    #[test]
    fn a_charm_made_from_the_break_list_lands_on_it_while_there_is_room() {
        let mut c = BodyCharms::default();
        c.drop_pick("water");
        assert!(c.make(BodyCharm::new("laundry", Glyph::Drop, 1), true));
        assert_eq!(c.picked().last().unwrap().name, "laundry");
        assert!(c.make(BodyCharm::new("feed cat", Glyph::Drop, 1), true), "full list: it still hangs on the garland");
        assert!(c.picked().len() == PICKS && c.picked().iter().all(|p| p.name != "feed cat"));
        c.garland.pop();
        assert!(c.make(BodyCharm::new("dishes", Glyph::Drop, 1), false) && c.picked().iter().all(|p| p.name != "dishes"));
    }

    #[test]
    fn the_break_list_starts_as_the_first_four_and_holds_four() {
        let mut c = BodyCharms::default();
        assert!(c.hang(shelf(&c.garland)[0].clone()) && c.hang(shelf(&c.garland)[0].clone()));
        assert_eq!(c.picked().len(), PICKS, "the garland's first four");
        assert!(!c.add_pick("say hi"), "full at four");
        assert!(c.drop_pick("water") && c.add_pick("say hi"));
        assert_eq!(c.picked().iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["stretch", "breathe", "walk", "say hi"]);
        let names: Vec<String> = c.pool().into_iter().map(|c| c.name).collect();
        assert_eq!(c.resolve(&names).len(), PICKS, "a list is capped at four");
        assert_eq!(c.tray()[0].name, "water", "the one just taken off comes first in the tray");
        assert_eq!(c.tray().len(), 4, "water, kitchen, sunshine, text a friend: no picked one, no repeat");
        assert!(c.drop_pick("stretch") && c.drop_pick("breathe") && c.drop_pick("walk"));
        assert!(!c.drop_pick("say hi"), "the last pick stays");
    }

    #[test]
    fn the_defaults_and_their_past_tense() {
        let d = defaults();
        assert_eq!(d.iter().map(BodyCharm::past).collect::<Vec<_>>(), ["drank water", "stretched", "breathed", "walked"]);
        assert_eq!(defaults().iter().map(|c| c.gem).collect::<Vec<_>>(), [4, 2, 1, 3], "sky, sun, amber, mint");
    }
}

#[cfg(test)]
mod journey_tests {
    use super::*;
    use crate::wake::{self, Moment};
    use crate::Save;

    const T0: u64 = 1_700_000_000;
    const DAY: u64 = 86_400;

    /// A water-only garland, logged on `n` different days, and the day after the last.
    fn logged(n: u64) -> (BodyCharms, u64) {
        let mut c = BodyCharms { garland: defaults().into_iter().take(1).collect(), ..Default::default() };
        let water = c.garland[0].clone();
        for i in 0..n {
            c.log(&water, T0 + i * DAY, 0, &mut [0; 6]);
        }
        (c, crate::bonus::day(T0 + n * DAY, 0))
    }

    #[test]
    fn the_journeys_open_at_their_moons_and_hold_the_spec_charms() {
        assert_eq!(JOURNEYS.map(Journey::moon), [0, 3, 4, 5, 6]);
        let names: Vec<Vec<String>> = JOURNEYS.iter().map(|j| j.charms().into_iter().map(|c| c.name).collect()).collect();
        assert_eq!(names[0], ["water", "eat something", "stretch"]);
        assert_eq!(names[1], ["text a friend", "say hi", "call someone"]);
        assert_eq!(names[4], ["after I wake up: brush teeth", "before bed: phone down"]);
        assert_eq!(BodyCharm::new("eat something", Glyph::Plate, 3).past(), "eaten in the last 3 hours?");
    }

    #[test]
    fn body_offers_eat_something_after_logs_on_three_different_days() {
        let (c, day) = logged(2);
        assert_eq!(c.offer(1, day), None, "two days is not interest yet");
        let (mut c, day) = logged(3);
        assert_eq!(c.offer(1, day), Some(Offer::Walk(Journey::Body)));
        assert_eq!(c.take(Journey::Body, day, None).unwrap().name, "eat something");
        assert_eq!(c.garland.len(), 2);
        assert_eq!(c.offer(1, day), None, "one offer a day");
        assert_eq!(c.offer(1, day + 1), None, "and the three days count again from the step");
    }

    #[test]
    fn a_player_who_never_logs_is_never_offered_a_step() {
        let c = BodyCharms { garland: defaults().into_iter().take(1).collect(), ..Default::default() };
        assert_eq!(c.offer(2, 20_000), None);
    }

    #[test]
    fn moon_3_opens_people_and_the_pick_starts_it() {
        let (mut c, day) = logged(1);
        assert_eq!(c.offer(2, day), None);
        assert_eq!(c.offer(3, day), Some(Offer::Open(vec![Journey::People])));
        assert_eq!(c.offer(6, day), Some(Offer::Open(vec![Journey::People, Journey::Move, Journey::Rest, Journey::Mornings])));
        assert_eq!(c.take(Journey::People, day, None).unwrap().name, "text a friend");
        assert_eq!(c.picked().last().unwrap().name, "text a friend", "it shows on the break list at once");
        assert_eq!(c.offer(3, day + 1), None, "started: no longer on offer");
    }

    #[test]
    fn not_now_rests_every_offer_for_seven_days() {
        let (mut c, day) = logged(1);
        c.rest_offers(day);
        assert!((day..day + 7).all(|d| c.offer(6, d).is_none()));
        assert!(c.offer(6, day + 7).is_some());
    }

    #[test]
    fn a_full_garland_turns_the_offer_into_graduation() {
        let (mut c, day) = logged(3);
        for s in shelf(&c.garland).into_iter().chain([BodyCharm::new("laundry", Glyph::Washer, 0), BodyCharm::new("cat", Glyph::Cat, 0)]) {
            c.hang(s);
        }
        assert_eq!(c.garland.len(), MAX);
        assert_eq!(c.take(Journey::Body, day, None), None, "it asks which one is a habit");
        assert_eq!(c.take(Journey::Body, day, Some("nope")), None);
        assert_eq!(c.take(Journey::Body, day, Some("water")).unwrap().name, "eat something");
        assert!(c.garland.iter().all(|g| g.name != "water") && c.garland.len() == MAX);
        assert_eq!(c.journeys.learned.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["water"]);
        assert!(c.pool().iter().all(|g| g.name != "water"), "a learned charm is off the break list");
        assert!(!c.relearn("water"), "the garland is full");
        c.garland.pop();
        assert!(c.relearn("water") && c.journeys.learned.is_empty());
    }

    #[test]
    fn a_learned_charm_stays_learned_when_a_hand_made_one_has_its_name() {
        let mut c = BodyCharms { garland: vec![BodyCharm::new("water", Glyph::Plate, 3)], ..Default::default() };
        c.journeys.learned.push(BodyCharm::new("water", Glyph::Drop, 4));
        assert!(!c.relearn("water"));
        assert_eq!(c.journeys.learned.len(), 1);
    }

    #[test]
    fn a_graduated_charm_pays_nothing_on_the_session_that_listed_it() {
        let mut s = Save::new();
        s.body_charms.hang(BodyCharm::new("laundry", Glyph::Washer, 0));
        s.body_charms.hang(BodyCharm::new("cat", Glyph::Cat, 0));
        s.begin(T0, crate::focus::DEFAULT_PRESET);
        let names = |s: &Save| s.session_charms().into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert!(names(&s).contains(&"water".to_string()));
        let day = crate::bonus::day(T0, 0);
        assert_eq!(s.body_charms.take(Journey::Body, day, Some("water")).unwrap().name, "eat something");
        assert!(!names(&s).contains(&"water".to_string()));
        let mut mana = [0; 6];
        for c in s.session_charms() {
            s.body_charms.log(&c, T0 + 60, 0, &mut mana);
        }
        assert_eq!(mana[4], 0, "water's colour");
    }

    #[test]
    fn an_old_save_with_four_charms_never_gets_a_duplicate() {
        let mut c = BodyCharms::default();
        c.hang(BodyCharm::new("text a friend", Glyph::Bubble, 5));
        assert_eq!(c.charm_for(Journey::People).unwrap().name, "say hi", "text a friend is already hers");
        assert_eq!(c.charm_for(Journey::Rest).unwrap().name, "rest eyes", "breathe is on the garland");
        assert_eq!(c.charm_for(Journey::Move).unwrap().name, "go outside", "walk is");
        assert_eq!(c.charm_for(Journey::Body).unwrap().name, "eat something");
    }

    #[test]
    fn a_charm_counts_as_taken_by_name_or_icon() {
        let mut c = BodyCharms::default();
        c.garland.retain(|g| g.name != "walk");
        c.hang(BodyCharm::new("sunshine", Glyph::Sun, 2));
        assert_eq!(c.charm_for(Journey::Move).unwrap().name, "walk");
        c.hang(BodyCharm::new("walk", Glyph::Steps, 3));
        assert_eq!(c.charm_for(Journey::Move).unwrap().name, "dance", "sunshine is go outside (Sun)");
    }

    #[test]
    fn a_wake_takes_the_moment_and_the_offer_waits_for_the_next() {
        // the app skips the offer when `wake::take` came out with a wake (#1131 rule 2)
        let mut s = Save::fresh();
        s.rewards.sessions = 3;
        s.progress.xp = crate::xp::xp_for(3);
        s.woke = vec![wake::Wake::Moon, wake::Wake::Garden, wake::Wake::Feed, wake::Wake::Journal, wake::Wake::House, wake::Wake::Caves];
        let day = 20_000;
        assert!(s.body_charms.offer(s.progress.level(), day).is_some(), "moon 3 opens people");
        assert_eq!(wake::take(&mut s, Moment::FocusDone, day), Some(wake::Wake::Ward), "the ward takes this moment");
        assert_eq!(wake::take(&mut s, Moment::FocusDone, day), None, "the next break is free for the offer");
    }

    #[test]
    fn days_keep_the_last_thirty_and_old_saves_load_with_body_started() {
        let (c, _) = logged(40);
        assert_eq!(c.days.len(), DAYS_KEPT);
        let old: BodyCharms = serde_json::from_str(r#"{"garland":[{"name":"water","glyph":"Drop","gem":4}]}"#).unwrap();
        assert!(old.days.is_empty() && old.journeys == Journeys::default() && old.journeys.started == [(Journey::Body, 1, 0)]);
        let back: BodyCharms = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }
}
