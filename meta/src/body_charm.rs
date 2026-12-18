//! Body charms (#301): small real-life actions on a garland (water, stretch, breathe, walk...). A tap logs one for
//! today (the day starts at 6am) and pays its mana colour into the garden's mana, the store the board pays.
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

/// When a charm shows on a break list (#1471): `Morning` 5-11, `Night` 19-2, local time. No part: always.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Part {
    Morning,
    Night,
}

impl Part {
    pub fn open(self, hour: u32) -> bool {
        match self {
            Part::Morning => (5..11).contains(&hour),
            Part::Night => !(2..19).contains(&hour),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BodyCharm {
    pub name: String,
    pub glyph: Glyph,
    /// Its mana colour, a gem index (rose, amber, sun, mint, sky, violet).
    pub gem: u8,
    /// The part of the day its break list shows it in; none = any time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
}

impl BodyCharm {
    pub fn new(name: &str, glyph: Glyph, gem: u8) -> BodyCharm {
        BodyCharm { name: name.into(), glyph, gem, part: None }
    }
    pub fn at(mut self, part: Option<Part>) -> BodyCharm {
        self.part = part;
        self
    }
    /// What hangs under its locket: a journey charm's "after I wake: water" is "water"; the full name stays for roomy cards.
    pub fn label(&self) -> &str {
        self.name.split_once(": ").map_or(&self.name, |(_, short)| short)
    }
    /// Its label after the break, "what did you do?": the defaults in the past tense, any other as it is.
    pub fn past(&self) -> &str {
        match self.name.as_str() {
            "water" => "drank water",
            "stretch" => "stretched",
            "breathe" => "breathed",
            "walk" => "walked",
            "eat something" => "eaten in the last 3 hours?",
            _ => self.label(),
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

/// `charms` without the ones whose part of the day is closed at `now` (+ `off`).
pub fn open(mut charms: Vec<BodyCharm>, now: u64, off: i32) -> Vec<BodyCharm> {
    let hour = ((now as i64 + off as i64).rem_euclid(86_400) / 3600) as u32;
    charms.retain(|c| c.part.is_none_or(|p| p.open(hour)));
    charms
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

/// A goal journey (#1085, #1462): a vow, a few one-time setup jobs and three charms that join the garland as she logs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Journey {
    Body,
    People,
    Mornings,
    Nights,
    Move,
    Rest,
}

pub const JOURNEYS: [Journey; 6] = [Journey::Body, Journey::People, Journey::Mornings, Journey::Nights, Journey::Move, Journey::Rest];
/// Different days of logging a journey needs before its next charm joins, and (after the third) before it ends.
const STEP_DAYS: usize = 3;
/// Charms a journey brings.
const STEPS: u8 = 3;
/// How long "not now" rests every offer.
const REST_DAYS: u64 = 7;
const DAYS_KEPT: usize = 30;
const WEEK: u64 = 7 * 86_400;
/// Seconds after which "eat something" rises, and the focus sessions in a row after which stretch or the sun rise.
const HUNGRY_SECS: u64 = 4 * 3600;
const SESSIONS_IN_A_ROW: u8 = 3;

impl Journey {
    /// The level that opens it (Body is there from the start).
    pub fn moon(self) -> u32 {
        match self {
            Journey::Body => 0,
            Journey::People => 3,
            Journey::Mornings => 4,
            Journey::Nights => 5,
            Journey::Move => 6,
            Journey::Rest => 7,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Journey::Body => "listen to your body",
            Journey::People => "stay close",
            Journey::Mornings => "gentle mornings",
            Journey::Nights => "soft nights",
            Journey::Move => "move a little",
            Journey::Rest => "rest & reset",
        }
    }
    /// What it is for, as the card says it.
    pub fn goal(self) -> &'static str {
        match self {
            Journey::Body => "check in with your body",
            Journey::People => "stay close to your people",
            Journey::Mornings => "start the day kindly",
            Journey::Nights => "wind down for sleep",
            Journey::Move => "move your body more",
            Journey::Rest => "rest on purpose",
        }
    }
    /// The promise she holds to begin it.
    pub fn vow(self) -> &'static str {
        match self {
            Journey::Body => "i'll notice my body",
            Journey::People => "i'll reach out",
            Journey::Mornings => "i'll be kind to morning me",
            Journey::Nights => "i'll let the day end",
            Journey::Move => "i'll move a little",
            Journey::Rest => "i'll rest before i'm empty",
        }
    }
    /// Its one-time setup jobs, for the setting-up spell.
    pub fn setup(self) -> &'static [&'static str] {
        match self {
            Journey::Body => &["fill a water bottle and keep it near", "put a snack where you can see it", "turn me face-down"],
            Journey::People => &["pick 3 people", "pin their chats", "write down one thing to tell them"],
            Journey::Mornings => &["water by the bed", "clothes out", "pick an alarm you like"],
            Journey::Nights => &["charger out of the bedroom", "book on the pillow", "a glass of water by the bed"],
            Journey::Move => &["shoes by the door", "pick a short loop you like", "fill a water bottle for the walk"],
            Journey::Rest => &["a mug out", "a comfy spot", "a blanket within reach"],
        }
    }
    /// Its charms, in order.
    pub fn charms(self) -> Vec<BodyCharm> {
        let c = BodyCharm::new;
        match self {
            Journey::Body => vec![c("water", Glyph::Drop, garden::SKY), c("eat something", Glyph::Plate, garden::GREEN), c("stretch", Glyph::Stretch, garden::SUN)],
            Journey::People => vec![c("text a friend", Glyph::Bubble, garden::PURPLE), c("say hi", Glyph::Hi, garden::ROSE), c("call someone", Glyph::Phone, garden::PURPLE)],
            // a bottle for water (the drop is Body's) and the window for the curtains
            Journey::Mornings => vec![c("after I wake: water", Glyph::Bottle, garden::SKY), c("after I wake: brush teeth", Glyph::Tooth, garden::SKY), c("after I wake: open the curtains", Glyph::Window, garden::SUN)].into_iter().map(|c| c.at(Some(Part::Morning))).collect(),
            // the broom for tidying and the washer for laying out clothes
            Journey::Nights => vec![c("before bed: tidy one thing", Glyph::Broom, garden::GREEN), c("before bed: lay out clothes", Glyph::Washer, garden::AMBER), c("before bed: phone down", Glyph::PhoneDown, garden::PURPLE)].into_iter().map(|c| c.at(Some(Part::Night))).collect(),
            Journey::Move => vec![c("walk", Glyph::Steps, garden::GREEN), c("go outside", Glyph::Sun, garden::SUN), c("dance", Glyph::Dance, garden::ROSE)],
            Journey::Rest => vec![c("breathe", Glyph::Breath, garden::AMBER), c("rest eyes", Glyph::RestEyes, garden::SKY), c("tea", Glyph::Tea, garden::AMBER)],
        }
    }
}

/// What a break's cue offers (#1085): open journeys to start (`Open`), or a started journey's next charm (`Walk`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Offer {
    Open(Vec<Journey>),
    Walk(Journey),
}

/// A journey being walked: how many of its charms have joined, whether the setting-up spell is done, and the day of the
/// last step (the vow's day to start with).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Active {
    pub journey: Journey,
    pub charms_joined: u8,
    pub spell_done: bool,
    pub last_step_day: u64,
    /// Begun by her (`begin`), not the Body journey every save starts with: only a vowed journey offers its spell (#1468).
    #[serde(default)]
    pub vowed: bool,
}

/// Where the journeys stand (#1465): one active, some paused with their progress, some done (and how many times walked).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Journeys {
    pub active: Option<Active>,
    pub paused: Vec<Active>,
    pub done: Vec<(Journey, u8)>,
    rest_until: Option<u64>,
    offered_day: Option<u64>,
    /// Graduated charms: habits now, off the garland and unpaid.
    pub learned: Vec<BodyCharm>,
    /// A journey that just ended: the next FocusDone shows its constellation completing, then clears this (#1470).
    pub ending: Option<Journey>,
    /// A journey's first ending, waiting for Main to settle its constellation into the sky (#1480 builds that side).
    pub pending_settle: Option<Journey>,
    /// The day Bumbleina last spoke about the journey, so she does it at most once a day.
    encouraged: Option<u64>,
}

impl Default for Journeys {
    /// Body is active with water joined, so an old save is offered "eat something" next, never a repeat.
    fn default() -> Journeys {
        let body = Active { journey: Journey::Body, charms_joined: 1, spell_done: false, last_step_day: 0, vowed: false };
        Journeys { active: Some(body), paused: vec![], done: vec![], rest_until: None, offered_day: None, learned: vec![], ending: None, pending_settle: None, encouraged: None }
    }
}

impl Journeys {
    fn is_default(&self) -> bool {
        *self == Journeys::default()
    }
}

fn is_zero(n: &u8) -> bool {
    *n == 0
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
    /// Every log of the last week, (name, time) (#1471): the break list's order and the hunger rise read it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    logs: Vec<(String, u64)>,
    /// Each charm's last paid day (`bonus::day`, #1498): a charm pays its colour once a day, on the first paid tap.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    paid: Vec<(String, u64)>,
    /// Focus sessions begun since any charm was last logged.
    #[serde(default, skip_serializing_if = "is_zero")]
    since_break: u8,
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
    /// A nice day (#1473, set each frame from `Weather`): the sun charm glows and rises a slot. Never saved.
    #[serde(skip)]
    pub sunny: bool,
}

impl Default for BodyCharms {
    fn default() -> BodyCharms {
        BodyCharms { garland: defaults(), day: None, today: vec![], picks: vec![], recent: vec![], days: vec![], logs: vec![], paid: vec![], since_break: 0, journeys: Journeys::default(), dropped: vec![], owned: vec![], fresh: vec![], sunny: false }
    }
}

impl BodyCharms {
    /// Logs `c` for today and, given `mana` and its first paid tap today, pays its colour into it (a glowing charm pays more). Returns whether it paid.
    pub fn log(&mut self, c: &BodyCharm, now: u64, off: i32, mana: Option<&mut [u32; 6]>) -> bool {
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
        self.logs.retain(|l| l.1 + WEEK > now);
        self.logs.push((c.name.clone(), now));
        self.since_break = 0;
        let pays = mana.is_some() && !self.paid.contains(&(c.name.clone(), d));
        if let Some(mana) = mana.filter(|_| pays) {
            mana[c.gem as usize % 6] += 1 + self.glowing(c) as u32; // a journey's joined charms glow: 2x
            self.paid.retain(|p| p.0 != c.name);
            self.paid.push((c.name.clone(), d));
        }
        self.end_if_due();
        pays
    }

    /// Whether `c` is one of the active journey's joined charms (#1465): it pays double while the journey runs. One
    /// garland charm per joined charm: the one by its name, else the first with its icon, so her "sunshine" glows for "go
    /// outside" but a "meds" on the drop doesn't glow beside the real water.
    pub fn glowing(&self, c: &BodyCharm) -> bool {
        let Some(a) = &self.journeys.active else { return false };
        let held = |j: &BodyCharm| self.garland.iter().find(|g| g.name == j.name).or_else(|| self.garland.iter().find(|g| g.glyph == j.glyph));
        a.journey.charms().iter().take(a.charms_joined as usize).any(|j| held(j).is_some_and(|g| g.name == c.name))
    }

    /// Logs on `STEP_DAYS` different days since `last` (a day number).
    fn stepped(&self, last: u64) -> bool {
        self.days.iter().filter(|&&d| d > last).count() >= STEP_DAYS
    }

    /// After the third charm, logs on 3 more days end the journey: it moves to `done`, its charms stay on the garland.
    fn end_if_due(&mut self) {
        let Some(a) = self.journeys.active.filter(|a| a.charms_joined >= STEPS && self.stepped(a.last_step_day)) else { return };
        self.journeys.active = None;
        self.journeys.ending = Some(a.journey);
        match self.journeys.done.iter_mut().find(|d| d.0 == a.journey) {
            Some(d) => d.1 = d.1.saturating_add(1), // walking it again: the completion replays, no new keepsake
            None => {
                self.journeys.done.push((a.journey, 1));
                self.journeys.pending_settle = Some(a.journey);
            }
        }
    }

    /// The garland charms that glow now, by name (what `BodyLocket` lights).
    pub fn glow_names(&self) -> Vec<String> {
        self.garland.iter().filter(|c| self.glowing(c) || self.sunny && c.glyph == Glyph::Sun).map(|c| c.name.clone()).collect()
    }

    /// A focus session began: counts toward "3 in a row with no break charm".
    pub fn note_session(&mut self) {
        self.since_break = self.since_break.saturating_add(1);
    }

    /// `charms` as a break list shows them at `now` (#1471): the ones whose part of the day is closed hidden, then 1) the
    /// journey's glowing charms, 2) "eat something" once 4+ hours since it was logged, 3) stretch or the sun after 3
    /// sessions with no charm logged, 4) the rest, most logged this week first.
    pub fn order(&self, charms: Vec<BodyCharm>, now: u64, off: i32) -> Vec<BodyCharm> {
        self.rank(open(charms, now, off), now)
    }

    /// `order`'s sort alone: `Save::begin` ranks the break list once, so a tap never moves a charm mid-session.
    pub fn rank(&self, mut charms: Vec<BodyCharm>, now: u64) -> Vec<BodyCharm> {
        let last = |c: &BodyCharm| self.logs.iter().rev().find(|l| l.0 == c.name).map(|l| l.1);
        let rank = |c: &BodyCharm| match c.glyph {
            _ if self.glowing(c) => 0,
            Glyph::Plate if last(c).is_some_and(|t| now.saturating_sub(t) >= HUNGRY_SECS) => 1,
            Glyph::Stretch | Glyph::Sun if self.since_break >= SESSIONS_IN_A_ROW => 2,
            _ => 3,
        };
        let week = |c: &BodyCharm| self.logs.iter().filter(|l| l.0 == c.name && l.1 + WEEK > now).count();
        charms.sort_by_key(|c| (rank(c), std::cmp::Reverse(week(c))));
        if let Some(i) = charms.iter().position(|c| c.glyph == Glyph::Sun).filter(|&i| self.sunny && i > 0) {
            charms.swap(i, i - 1); // a nice day (#1473): one slot up
        }
        charms
    }

    /// The first open journey she could walk next (its moon reached, not done, not resting): the card FocusDone offers.
    pub fn next_open(&self, level: u32) -> Option<Journey> {
        let js = &self.journeys;
        JOURNEYS.into_iter().find(|&j| j.moon() <= level && js.done.iter().all(|d| d.0 != j) && js.paused.iter().all(|p| p.journey != j) && js.active.is_none_or(|a| a.journey != j))
    }

    /// Bumbleina's one line a day about the active journey, tied to the step she is on and never a guilt (#1470); None
    /// once she has said it today. The caller holds the line for the rest of the break.
    pub fn encourage(&mut self, day: u64) -> Option<&'static str> {
        let a = self.journeys.active.filter(|_| self.journeys.encouraged != Some(day))?;
        self.journeys.encouraged = Some(day);
        let lit = 1 + a.spell_done as usize + a.charms_joined as usize;
        Some(match 5usize.saturating_sub(lit) {
            0 => "your last star is near ✨",
            1 => "one more star ✨",
            2 => "two more stars ✨",
            3 => "three more stars ✨",
            _ => "four more stars ✨",
        })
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

    /// The name of her charm that stands in for journey charm `c`: same icon, other name ("dishes" on the Plate).
    pub fn stand_in(&self, c: &BodyCharm) -> Option<&str> {
        let mut hers = self.garland.iter().chain(&self.journeys.learned);
        if hers.clone().any(|g| g.name == c.name) {
            return None;
        }
        hers.find(|g| g.glyph == c.glyph).map(|g| g.name.as_str())
    }

    /// What the break's cue offers today, if anything (#1085): with no journey active, the open ones to begin; with one,
    /// its next charm after logs on 3 different days. None the day one was answered, or while "not now" rests. `moon` is
    /// the player level, `day` is `bonus::day`.
    pub fn offer(&self, moon: u32, day: u64) -> Option<Offer> {
        let js = &self.journeys;
        if js.offered_day == Some(day) || js.rest_until.is_some_and(|r| day < r) {
            return None;
        }
        match js.active {
            // a garland she filled by hand mid-journey waits for room: a step never asks her to graduate one
            Some(a) => (a.charms_joined < STEPS && self.stepped(a.last_step_day) && self.charm_for(a.journey).is_some_and(|c| self.taken(&c) || self.garland.len() < MAX)).then_some(Offer::Walk(a.journey)),
            None => {
                let open: Vec<Journey> = JOURNEYS.into_iter().filter(|&j| j.moon() <= moon && self.can_begin(j) && js.done.iter().all(|d| d.0 != j)).collect();
                (!open.is_empty()).then_some(Offer::Open(open))
            }
        }
    }

    /// Whether `j` could begin now: nothing else active, and `j` isn't waiting paused (that one resumes).
    fn can_begin(&self, j: Journey) -> bool {
        self.journeys.active.is_none() && self.journeys.paused.iter().all(|p| p.journey != j)
    }

    /// The charm that taking `j` would join next: the active journey's next, or the first of one that could begin.
    pub fn charm_for(&self, j: Journey) -> Option<BodyCharm> {
        let n = match self.journeys.active {
            Some(a) if a.journey == j => a.charms_joined,
            _ if self.can_begin(j) => 0,
            _ => return None,
        };
        j.charms().into_iter().nth(n as usize)
    }

    /// Joins `c` to the garland and the break list; a charm she already has (by name or icon) just counts. False when
    /// the garland is full.
    fn join(&mut self, c: BodyCharm) -> bool {
        self.taken(&c) || self.make(c, true)
    }

    /// Whether the garland has room for every charm of `j` she doesn't hold yet.
    pub fn fits(&self, j: Journey) -> bool {
        self.garland.len() + j.charms().iter().filter(|c| !self.taken(c)).count() <= MAX
    }

    /// Begins `j` (the vow, #1465): its first charm joins the garland now. When the garland lacks room for all of `j`'s
    /// charms, `graduate` (a garland charm that becomes a habit, #1085) leaves it first, one per call; None until it fits,
    /// so graduation runs here and never mid-journey. Also None when another journey is active or `j` is paused. A done
    /// journey begins again with its stars lit afresh.
    pub fn begin(&mut self, j: Journey, day: u64, graduate: Option<&str>) -> Option<BodyCharm> {
        let c = self.charm_for(j).filter(|_| self.journeys.active.is_none())?;
        if !self.fits(j) {
            let at = self.garland.iter().position(|g| Some(g.name.as_str()) == graduate)?;
            let g = self.garland.remove(at);
            self.picks.retain(|p| *p != g.name);
            self.journeys.learned.push(g);
            self.fits(j).then_some(())?;
        }
        self.join(c.clone()).then_some(())?;
        self.journeys.active = Some(Active { journey: j, charms_joined: 1, spell_done: false, last_step_day: day, vowed: true });
        self.journeys.offered_day = Some(day);
        Some(c)
    }

    /// Joins the active journey's next charm on `day`; `begin` made room for it, so a step never graduates one.
    fn step(&mut self, day: u64) -> Option<BodyCharm> {
        let a = self.journeys.active?;
        let c = self.charm_for(a.journey)?;
        self.join(c.clone()).then_some(())?;
        self.journeys.active = Some(Active { charms_joined: a.charms_joined + 1, last_step_day: day, ..a });
        self.journeys.offered_day = Some(day);
        Some(c)
    }

    /// What a tap on `j`'s locket does: begins it when none is active (`graduate` as in `begin`), or joins its next charm
    /// when it is the active one.
    pub fn take(&mut self, j: Journey, day: u64, graduate: Option<&str>) -> Option<BodyCharm> {
        match self.journeys.active {
            Some(a) if a.journey == j => self.step(day),
            _ => self.begin(j, day, graduate),
        }
    }

    /// Pauses the active journey, its progress kept.
    pub fn pause(&mut self) {
        if let Some(a) = self.journeys.active.take() {
            self.journeys.paused.push(a);
        }
    }

    /// Makes paused `j` the active journey again; false when one is already active, `j` isn't paused, or the garland
    /// lacks room for the rest of its charms (she frees a hook first; resuming never graduates one).
    pub fn resume(&mut self, j: Journey) -> bool {
        let at = self.journeys.paused.iter().position(|p| p.journey == j).filter(|_| self.journeys.active.is_none() && self.fits(j));
        if let Some(i) = at {
            self.journeys.active = Some(self.journeys.paused.remove(i));
        }
        at.is_some()
    }

    /// The setting-up spell is done (#1465): star 2 lights whenever, and charm steps never waited on it.
    pub fn spell_done(&mut self) {
        if let Some(a) = &mut self.journeys.active {
            a.spell_done = true;
        }
    }

    /// "not now" still rests the offers on `day` (#1633: a journeys visit waits it out).
    pub fn resting(&self, day: u64) -> bool {
        self.journeys.rest_until.is_some_and(|r| day < r)
    }

    /// "not now": every offer rests a week.
    pub fn rest_offers(&mut self, day: u64) {
        (self.journeys.rest_until, self.journeys.offered_day) = (Some(day + REST_DAYS), Some(day));
    }

    /// A learned charm comes back onto the garland, if there's room.
    pub fn relearn(&mut self, name: &str) -> bool {
        let Some(at) = self.journeys.learned.iter().position(|c| c.name == name) else { return false };
        let ok = self.hang(self.journeys.learned[at].clone());
        if ok {
            self.journeys.learned.remove(at);
        }
        ok
    }

    /// Whether hanging `c` would take a hook the active journey still needs for a charm she doesn't hold (#1465).
    /// Pausing or ending the journey frees them.
    pub fn saved_hook(&self, c: &BodyCharm) -> bool {
        let Some(a) = &self.journeys.active else { return false };
        let needed = a.journey.charms().iter().filter(|j| !self.taken(j) && j.name != c.name && j.glyph != c.glyph).count();
        self.garland.len() + needed >= MAX
    }

    /// Hangs `c` on the first open hook; false when the garland is full, a hook is saved for the journey, or it already
    /// has one by that name.
    pub fn hang(&mut self, c: BodyCharm) -> bool {
        let ok = self.garland.len() < MAX && !self.saved_hook(&c) && !c.name.trim().is_empty() && self.garland.iter().all(|g| g.name != c.name);
        if ok {
            self.dropped.retain(|n| *n != c.name);
            self.fresh.push(c.name.clone());
            self.garland.push(c);
        }
        ok
    }

    /// Follows a shelf rename: every place a charm is kept by name (the garland, learned, picks, today's taps, logs, paid).
    pub fn rename(&mut self, old: &str, new: &str) {
        let swap = |n: &mut String| if n == old { *n = new.into() };
        self.garland.iter_mut().chain(&mut self.journeys.learned).for_each(|c| swap(&mut c.name));
        self.picks.iter_mut().chain(&mut self.recent).for_each(swap);
        self.today.iter_mut().for_each(|(n, _)| swap(n));
        self.logs.iter_mut().for_each(|(n, _)| swap(n));
        self.paid.iter_mut().for_each(|(n, _)| swap(n));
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
    fn journey_charms_hang_a_short_label() {
        let label = |n: &str| BodyCharm::new(n, Glyph::Drop, 0).label().to_string();
        assert_eq!((label("after I wake: water"), label("before bed: phone down"), label("walk")), ("water".into(), "phone down".into(), "walk".into()));
        assert_eq!(label("a: b: c"), "b: c", "only the first \": \" splits");
    }

    #[test]
    fn rename_follows_the_log_history() {
        let mut c = BodyCharms::default();
        let water = c.garland[0].clone();
        c.log(&water, T0, 0, Some(&mut [0; 6]));
        c.rename("water", "sip");
        assert!(c.logs.iter().all(|(n, _)| n == "sip") && !c.logs.is_empty());
        let sip = BodyCharm::new("sip", Glyph::Drop, 0);
        assert!(!c.log(&sip, T0, 0, Some(&mut [0; 6])), "rename keeps today's pay");
    }

    #[test]
    fn past_tense_for_defaults_only() {
        let past = |n: &str| BodyCharm::new(n, Glyph::Drop, 0).past().to_string();
        assert_eq!((past("water"), past("breathe"), past("laundry")), ("drank water".into(), "breathed".into(), "laundry".into()));
        assert_eq!(past("after I wake: water"), "water", "a journey charm is its label");
    }

    #[test]
    fn a_tap_pays_one_of_its_colour_and_counts_for_today() {
        let mut s = Save::new();
        let water = s.body_charms.garland[0].clone();
        s.body_charms.log(&water, T0, 0, Some(&mut s.garden.mana));
        s.body_charms.log(&water, T0 + 60, 0, Some(&mut s.garden.mana));
        assert_eq!(s.garden.mana, [0, 0, 0, 0, 2, 0], "water pays sky once a day, and glows 2x on Body");
        assert_eq!(s.body_charms.count("water", T0 + 60, 0), 2);
        assert_eq!(s.body_charms.count("walk", T0 + 60, 0), 0);
    }

    #[test]
    fn the_count_starts_over_at_6am_local() {
        let off = -8 * 3600;
        let six_am = (T0 / 86_400 + 1) * 86_400 + 6 * 3600 + 8 * 3600;
        let mut c = BodyCharms::default();
        let water = c.garland[0].clone();
        c.log(&water, six_am - 1, off, Some(&mut [0; 6]));
        assert_eq!(c.count("water", six_am - 1, off), 1);
        assert_eq!(c.count("water", six_am, off), 0, "a new day");
        c.log(&water, six_am, off, Some(&mut [0; 6]));
        assert_eq!(c.count("water", six_am, off), 1);
    }

    #[test]
    fn the_garland_holds_six_and_no_repeats() {
        let mut c = BodyCharms::default();
        c.journeys.active = None; // no journey saving a hook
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
        c.journeys.active = None; // no journey saving a hook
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
        c.journeys.active = None; // no journey saving a hook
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
            c.log(&water, T0 + i * DAY, 0, Some(&mut [0; 6]));
        }
        (c, crate::bonus::day(T0 + n * DAY, 0))
    }

    #[test]
    fn the_journeys_open_at_their_levels_and_hold_the_spec_charms() {
        assert_eq!(JOURNEYS.map(Journey::moon), [0, 3, 4, 5, 6, 7]);
        let names: Vec<Vec<String>> = JOURNEYS.iter().map(|j| j.charms().into_iter().map(|c| c.name).collect()).collect();
        assert_eq!(names[0], ["water", "eat something", "stretch"]);
        assert_eq!(names[1], ["text a friend", "say hi", "call someone"]);
        assert_eq!(names[2], ["after I wake: water", "after I wake: brush teeth", "after I wake: open the curtains"]);
        assert!(JOURNEYS.iter().all(|j| j.charms().len() == 3 && (3..=5).contains(&j.setup().len()) && !j.vow().is_empty() && !j.goal().is_empty()));
        assert_eq!(Journey::Body.setup()[2], "turn me face-down");
        assert_eq!(BodyCharm::new("eat something", Glyph::Plate, 3).past(), "eaten in the last 3 hours?");
    }

    #[test]
    fn vows_are_lowercase() {
        // the vow pill and journey card draw vows as written (#598)
        assert!(JOURNEYS.iter().all(|j| !j.vow().chars().any(char::is_uppercase)), "{:?}", JOURNEYS.map(|j| j.vow()));
    }

    #[test]
    fn body_is_active_on_a_new_save_with_water_on_the_garland() {
        let c = BodyCharms::default();
        assert_eq!(c.journeys.active, Some(Active { journey: Journey::Body, charms_joined: 1, spell_done: false, last_step_day: 0, vowed: false }));
        assert!(c.garland.iter().any(|g| g.name == "water") && c.journeys.paused.is_empty() && c.journeys.done.is_empty());
    }

    #[test]
    fn the_vow_starts_a_journey_and_its_first_charm_joins_at_once() {
        let (mut c, _) = logged(0);
        c.journeys.active = None;
        assert_eq!(c.begin(Journey::People, 5, None).unwrap().name, "text a friend");
        assert!(c.garland.iter().any(|g| g.name == "text a friend") && c.picked().iter().any(|g| g.name == "text a friend"));
        assert_eq!(c.journeys.active, Some(Active { journey: Journey::People, charms_joined: 1, spell_done: false, last_step_day: 5, vowed: true }));
        c.spell_done();
        assert!(c.journeys.active.unwrap().spell_done);
    }

    #[test]
    fn only_one_journey_is_active_at_a_time() {
        let mut c = BodyCharms::default();
        assert_eq!(c.begin(Journey::People, 5, None), None, "Body is active");
        assert_eq!(c.take(Journey::People, 5, None), None);
        assert_eq!(c.charm_for(Journey::People), None);
        assert_eq!(c.journeys.active.unwrap().journey, Journey::Body);
    }

    #[test]
    fn pausing_keeps_progress_and_resuming_makes_it_active_again() {
        let (mut c, day) = logged(3);
        c.take(Journey::Body, day, None).unwrap();
        c.pause();
        assert!(c.journeys.active.is_none());
        assert_eq!(c.begin(Journey::Body, day, None), None, "paused: resume it instead");
        assert_eq!(c.begin(Journey::People, day, None).unwrap().name, "text a friend");
        assert!(!c.resume(Journey::Body), "People is active");
        c.pause();
        assert!(c.resume(Journey::Body) && c.journeys.paused.len() == 1);
        let a = c.journeys.active.unwrap();
        assert_eq!((a.journey, a.charms_joined, a.last_step_day), (Journey::Body, 2, day));
    }

    #[test]
    fn the_third_charm_and_three_more_days_end_the_journey_and_it_can_be_walked_again() {
        let (mut c, _) = logged(3);
        let on = |i: u64| crate::bonus::day(T0 + i * DAY, 0);
        c.take(Journey::Body, on(2), None).unwrap();
        let water = c.garland[0].clone();
        for i in 3..6 {
            c.log(&water, T0 + i * DAY, 0, Some(&mut [0; 6]));
        }
        assert_eq!(c.offer(1, on(6)), Some(Offer::Walk(Journey::Body)));
        assert_eq!(c.take(Journey::Body, on(5), None).unwrap().name, "stretch");
        assert!(c.journeys.active.is_some() && c.offer(1, on(6)).is_none());
        for i in 6..8 {
            c.log(&water, T0 + i * DAY, 0, Some(&mut [0; 6]));
        }
        assert!(c.journeys.active.is_some(), "two days is not three");
        c.log(&water, T0 + 8 * DAY, 0, Some(&mut [0; 6]));
        assert!(c.journeys.active.is_none() && c.journeys.done == [(Journey::Body, 1)]);
        assert!(c.garland.iter().any(|g| g.name == "stretch"), "its charms stay");
        assert!(!c.glowing(&water), "and stop glowing");
        assert_eq!((c.journeys.ending, c.journeys.pending_settle), (Some(Journey::Body), Some(Journey::Body)), "the completion and the settle wait");
        c.journeys.ending = None;
        c.journeys.pending_settle = None;
        assert_eq!(c.begin(Journey::Body, on(8), None).unwrap().name, "water", "walk again: stars re-light");
        assert_eq!(c.journeys.active.unwrap().charms_joined, 1);
        for i in 9..12 {
            c.log(&water, T0 + i * DAY, 0, Some(&mut [0; 6]));
        }
        c.take(Journey::Body, on(11), None).unwrap();
        c.take(Journey::Body, on(11), None).unwrap();
        for i in 12..15 {
            c.log(&water, T0 + i * DAY, 0, Some(&mut [0; 6]));
        }
        assert_eq!(c.journeys.done, [(Journey::Body, 2)], "times counts the walks");
        assert_eq!((c.journeys.ending, c.journeys.pending_settle), (Some(Journey::Body), None), "a re-walk replays the completion, no new keepsake");
    }

    #[test]
    fn a_nice_day_lifts_go_outside_one_slot_and_lights_it() {
        let mut c = BodyCharms::default();
        c.journeys.active = None;
        let list = vec![BodyCharm::new("water", Glyph::Drop, 0), BodyCharm::new("walk", Glyph::Steps, 1), BodyCharm::new("go outside", Glyph::Sun, 2)];
        let names = |c: &BodyCharms| c.rank(list.clone(), 0).into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names(&c), ["water", "walk", "go outside"]);
        c.garland = list.clone();
        c.sunny = true;
        assert_eq!(names(&c), ["water", "go outside", "walk"]);
        assert_eq!(c.glow_names(), ["go outside"]);
    }

    #[test]
    fn break_lists_filter_by_window_and_rise_by_need() {
        let day = 1_700_006_400; // midnight UTC
        let (am, pm) = (day + 7 * 3600, day + 21 * 3600);
        let mut c = BodyCharms::default();
        c.journeys.active = None;
        let mut list = vec![BodyCharm::new("water", Glyph::Drop, 0), BodyCharm::new("eat something", Glyph::Plate, 1), BodyCharm::new("stretch", Glyph::Stretch, 2), BodyCharm::new("coffee", Glyph::Tea, 3).at(Some(Part::Morning)), BodyCharm::new("teeth", Glyph::Tooth, 4).at(Some(Part::Night))];
        let names = |v: Vec<BodyCharm>| v.into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names(c.order(list.clone(), am, 0)), ["water", "eat something", "stretch", "coffee"], "07:00 hides the night charm");
        assert_eq!(names(c.order(list.clone(), pm, 0)), ["water", "eat something", "stretch", "teeth"], "21:00 hides the morning one");
        // window edges: night is 19-01, morning 05-10; a negative offset crosses UTC midnight
        let at = |h: u64, m: u64, off| names(c.order(list.clone(), day + h * 3600 + m * 60, off));
        assert_eq!((at(1, 59, 0).contains(&"teeth".into()), at(2, 0, 0).contains(&"teeth".into())), (true, false));
        assert_eq!((at(10, 59, 0).contains(&"coffee".into()), at(11, 0, 0).contains(&"coffee".into())), (true, false));
        assert!(!at(4, 59, 0).contains(&"coffee".into()));
        assert!(at(3, 0, -5 * 3600).contains(&"teeth".into()) && !at(3, 0, -5 * 3600).contains(&"coffee".into()), "03:00 UTC is 22:00 local");
        // the most logged this week first; hunger needs a log 4+ hours old
        c.log(&list[1], am, 0, Some(&mut [0; 6]));
        for i in 0..2 {
            c.log(&list[2], am + i, 0, Some(&mut [0; 6]));
        }
        assert_eq!(names(c.order(list.clone(), am + 3 * 3600, 0))[..3], ["stretch", "eat something", "water"]);
        assert_eq!(names(c.order(list.clone(), am + 5 * 3600, 0))[..2], ["eat something", "stretch"], "4+ hours: eat rises");
        // three sessions with nothing logged lift stretch over the rest
        let mut c = BodyCharms::default();
        c.journeys.active = None;
        list.swap(0, 2);
        for _ in 0..3 {
            c.note_session();
        }
        assert_eq!(names(c.order(list.clone(), am, 0))[0], "stretch");
        c.log(&list[1], am, 0, Some(&mut [0; 6]));
        assert_eq!(names(c.order(list, am, 0))[0], "eat something", "a log ends the run: back to most-logged");
    }

    #[test]
    fn a_tap_never_moves_a_charm_within_a_session() {
        let mut s = Save::new();
        s.body_charms.journeys.active = None;
        s.begin(T0, crate::focus::DEFAULT_PRESET);
        let names = |s: &Save| s.session_charms(T0 + 60, 0).into_iter().map(|c| c.name).collect::<Vec<_>>();
        let before = names(&s);
        assert!(before.len() >= 3);
        for c in s.session_charms(T0 + 60, 0).into_iter().rev() {
            s.log_charm(&c, T0 + 60, 0, true);
            assert_eq!(names(&s), before, "{} stays put", c.name);
        }
    }

    #[test]
    fn a_window_survives_garland_to_shelf_and_back() {
        let mut s = Save::new();
        let phone = BodyCharm::new("phone down", Glyph::Phone, 0).at(Some(Part::Night));
        assert!(s.body_charms.hang(phone));
        s.sync_shelf();
        s.body_charms.garland.retain(|c| c.name != "phone down"); // dragged off in the editor
        s.sync_shelf();
        let back = s.shelf.by_name("phone down").unwrap().charm();
        assert_eq!(back.part, Some(Part::Night));
        assert_eq!(s.body_charms.pool().iter().find(|c| c.name == "phone down").unwrap().part, Some(Part::Night));
        assert!(s.body_charms.hang(back));
        assert_eq!(s.body_charms.garland.last().unwrap().part, Some(Part::Night));
    }

    #[test]
    fn glowing_charms_lead_and_encouragement_comes_once_a_day() {
        let mut c = BodyCharms::default(); // Body active: water glows
        let list = c.garland.iter().rev().cloned().collect::<Vec<_>>();
        assert_eq!(c.order(list, T0, 0)[0].name, "water");
        assert_eq!(c.glow_names(), ["water"]);
        assert_eq!(c.encourage(5), Some("three more stars ✨"));
        assert_eq!(c.encourage(5), None, "once a day");
        assert!(c.encourage(6).is_some());
        c.journeys.active = None;
        assert_eq!(c.encourage(7), None, "no journey, no line");
    }

    #[test]
    fn glow_doubles_pay_only_for_the_active_journeys_joined_charms() {
        let mut c = BodyCharms::default();
        let (mut mana, stretch) = ([0; 6], c.garland[1].clone());
        let water = c.garland[0].clone();
        c.log(&water, T0, 0, Some(&mut mana));
        c.log(&stretch, T0, 0, Some(&mut mana));
        assert_eq!((mana[4], mana[2]), (2, 1), "water glows, stretch isn't joined yet");
        c.pause();
        c.log(&water, T0 + 86_400, 0, Some(&mut mana));
        assert_eq!(mana[4], 3, "no active journey, no glow");
    }

    #[test]
    fn an_old_save_loads_with_body_active_and_its_garland_unchanged() {
        let old: BodyCharms = serde_json::from_str(r#"{"garland":[{"name":"water","glyph":"Drop","gem":4},{"name":"walk","glyph":"Steps","gem":3}],"journeys":{"started":[["Move",2,5]],"rest_until":null,"offered_day":null,"learned":[]}}"#).unwrap();
        assert_eq!(old.journeys.active.unwrap().journey, Journey::Body);
        assert_eq!(old.garland.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["water", "walk"]);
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
        (c.journeys.active, c.journeys.done) = (None, vec![(Journey::Body, 1)]);
        assert_eq!(c.offer(2, day), None);
        assert_eq!(c.offer(3, day), Some(Offer::Open(vec![Journey::People])));
        assert_eq!(c.offer(6, day), Some(Offer::Open(vec![Journey::People, Journey::Mornings, Journey::Nights, Journey::Move])));
        assert_eq!(c.take(Journey::People, day, None).unwrap().name, "text a friend");
        assert_eq!(c.picked().last().unwrap().name, "text a friend", "it shows on the break list at once");
        assert_eq!(c.offer(3, day + 1), None, "one is active now");
    }

    #[test]
    fn not_now_rests_every_offer_for_seven_days() {
        let (mut c, day) = logged(1);
        c.journeys.active = None;
        c.rest_offers(day);
        assert!((day..day + 7).all(|d| c.offer(6, d).is_none()));
        assert!(c.offer(6, day + 7).is_some());
    }

    #[test]
    fn a_full_garland_graduates_at_begin_until_every_journey_charm_fits_and_a_step_never_asks() {
        let mut c = BodyCharms::default();
        c.journeys.active = None;
        c.hang(BodyCharm::new("laundry", Glyph::Washer, 0));
        let unheld = Journey::People.charms().iter().filter(|j| !c.taken(j)).count();
        assert!(c.garland.len() < MAX && c.garland.len() + unheld > MAX, "room for the vow's charm, not the whole journey");
        assert_eq!(c.begin(Journey::People, 5, None), None, "it asks which one is a habit");
        assert_eq!(c.begin(Journey::People, 5, Some("nope")), None);
        let mut names = c.garland.iter().map(|g| g.name.clone()).collect::<Vec<_>>().into_iter();
        let mut first = None;
        while first.is_none() {
            first = c.begin(Journey::People, 5, names.next().as_deref());
        }
        assert_eq!(first.unwrap().name, "text a friend");
        assert!(c.journeys.learned.iter().any(|g| g.name == "water"));
        assert!(c.pool().iter().all(|g| g.name != "water"), "a learned charm is off the break list");
        assert!(c.fits(Journey::People));
        for d in 1..4 {
            c.log(&c.garland[0].clone(), T0 + d * DAY, 0, Some(&mut [0; 6]));
        }
        let day = crate::bonus::day(T0 + 4 * DAY, 0);
        assert_eq!(c.offer(3, day), Some(Offer::Walk(Journey::People)));
        assert!(c.take(Journey::People, day, None).is_some() && c.take(Journey::People, day, None).is_some(), "every step fits without asking");
        assert_eq!(c.journeys.active.unwrap().charms_joined, STEPS);
        assert!(c.garland.len() <= MAX);
    }

    #[test]
    fn a_step_with_no_room_waits_instead_of_asking() {
        let (mut c, day) = logged(3);
        let more: Vec<_> = shelf(&c.garland).into_iter().chain([BodyCharm::new("laundry", Glyph::Washer, 0), BodyCharm::new("cat", Glyph::Cat, 0)]).filter(|s| s.name != "eat something").take(MAX - 1).collect();
        c.garland.extend(more); // a save filled before hooks were saved for the journey
        assert_eq!(c.garland.len(), MAX);
        assert_eq!(c.offer(1, day), None, "she filled it by hand mid-journey: no step until there's room");
        assert_eq!(c.take(Journey::Body, day, Some("water")), None);
        assert!(c.journeys.learned.is_empty(), "nothing graduates mid-journey");
    }

    #[test]
    fn hand_made_charms_leave_the_journeys_hook_and_its_step_still_comes() {
        let mut c = BodyCharms::default();
        let cat = BodyCharm::new("cat", Glyph::Cat, 0);
        assert!(c.hang(BodyCharm::new("laundry", Glyph::Washer, 0)));
        assert!(c.saved_hook(&cat) && !c.hang(cat.clone()), "the last hook is saved for eat something");
        let mut paused = BodyCharms::default();
        paused.hang(BodyCharm::new("laundry", Glyph::Washer, 0));
        paused.pause();
        assert!(paused.hang(cat.clone()), "pausing frees the hook");
        c.journeys.learned.push(cat.clone());
        assert!(!c.relearn("cat") && c.journeys.learned.len() == 1, "a refused relearn keeps the habit");
        let mut c = BodyCharms::default();
        c.hang(BodyCharm::new("laundry", Glyph::Washer, 0));
        c.hang(cat);
        let water = c.garland[0].clone();
        for d in 0..3 {
            c.log(&water, T0 + d * DAY, 0, Some(&mut [0; 6]));
        }
        let day = crate::bonus::day(T0 + 3 * DAY, 0);
        assert_eq!(c.offer(1, day), Some(Offer::Walk(Journey::Body)));
        assert_eq!(c.take(Journey::Body, day, None).unwrap().name, "eat something");
    }

    #[test]
    fn only_the_journeys_water_glows_not_meds_on_the_drop() {
        let mut c = BodyCharms::default();
        let meds = BodyCharm::new("take my meds", Glyph::Drop, 0);
        assert!(c.hang(meds.clone()));
        assert!(c.glowing(&c.garland[0].clone()) && !c.glowing(&meds));
    }

    #[test]
    fn a_charm_held_by_its_icon_glows() {
        let sun = BodyCharm::new("sunshine", Glyph::Sun, 1);
        let mut c = BodyCharms { garland: vec![sun.clone()], ..Default::default() };
        c.journeys.active = None;
        c.begin(Journey::Move, 1, None).unwrap();
        assert_eq!(c.take(Journey::Move, 2, None).unwrap().name, "go outside");
        let mut mana = [0; 6];
        c.log(&sun, T0, 0, Some(&mut mana));
        assert_eq!(mana[1], 2, "her sunshine is the journey's go outside");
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
        s.body_charms.journeys.active = None;
        s.body_charms.hang(BodyCharm::new("laundry", Glyph::Washer, 0));
        s.body_charms.hang(BodyCharm::new("cat", Glyph::Cat, 0));
        s.begin(T0, crate::focus::DEFAULT_PRESET);
        let names = |s: &Save| s.session_charms(T0, 0).into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert!(names(&s).contains(&"water".to_string()));
        let day = crate::bonus::day(T0, 0);
        s.body_charms.journeys.active = None;
        assert_eq!(s.body_charms.take(Journey::Move, day, Some("water")), None, "Move needs two hooks: one more to go");
        assert_eq!(s.body_charms.take(Journey::Move, day, Some("cat")).unwrap().name, "walk");
        assert!(!names(&s).contains(&"water".to_string()));
        let mut mana = [0; 6];
        for c in s.session_charms(T0, 0) {
            s.body_charms.log(&c, T0 + 60, 0, Some(&mut mana));
        }
        assert_eq!(mana[4], 0, "water's colour");
    }

    #[test]
    fn a_charm_she_already_has_joins_without_a_duplicate() {
        let mut c = BodyCharms::default();
        c.journeys.active = None;
        c.garland.truncate(2);
        c.hang(BodyCharm::new("text a friend", Glyph::Bubble, 5));
        assert_eq!(c.begin(Journey::People, 1, None).unwrap().name, "text a friend");
        assert_eq!(c.garland.iter().filter(|g| g.name == "text a friend").count(), 1);
        c.garland.retain(|g| g.name != "walk");
        c.hang(BodyCharm::new("sunshine", Glyph::Sun, 2));
        c.journeys.active = None;
        c.journeys.paused.clear();
        c.begin(Journey::Move, 2, None).unwrap();
        c.journeys.active.as_mut().unwrap().charms_joined = 1;
        let before = c.garland.len();
        assert_eq!(c.take(Journey::Move, 3, None).unwrap().name, "go outside", "sunshine is go outside (Sun)");
        assert_eq!(c.garland.len(), before);
    }

    #[test]
    fn a_wake_takes_the_moment_and_the_offer_waits_for_the_next() {
        // the app skips the offer when `wake::take` came out with a wake (#1131 rule 2)
        let mut s = Save::fresh();
        s.rewards.sessions = 3;
        s.progress.xp = crate::xp::xp_for(3);
        s.body_charms.journeys.active = None;
        s.woke = vec![wake::Wake::Moon, wake::Wake::Garden, wake::Wake::Feed, wake::Wake::Journal, wake::Wake::House, wake::Wake::Caves, wake::Wake::Cart, wake::Wake::Study];
        let day = 20_000;
        assert!(s.body_charms.offer(s.progress.level(), day).is_some(), "moon 3 opens people");
        assert_eq!(wake::take(&mut s, Moment::FocusDone, day), Some(wake::Wake::Ward), "the ward takes this moment");
        assert_eq!(wake::take(&mut s, Moment::FocusDone, day), None, "the next break is free for the offer");
    }

    #[test]
    fn days_keep_the_last_thirty_and_old_saves_load_with_body_active() {
        let (c, _) = logged(40);
        assert_eq!(c.days.len(), DAYS_KEPT);
        let old: BodyCharms = serde_json::from_str(r#"{"garland":[{"name":"water","glyph":"Drop","gem":4}]}"#).unwrap();
        assert!(old.days.is_empty() && old.journeys == Journeys::default() && old.journeys.active.unwrap().journey == Journey::Body);
        let back: BodyCharms = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn resume_refuses_on_a_full_garland_and_graduates_nothing() {
        let mut c = BodyCharms::default();
        c.pause();
        c.garland = shelf(&[]).into_iter().take(MAX).collect();
        let (garland, learned) = (c.garland.clone(), c.journeys.learned.clone());
        assert!(!c.resume(Journey::Body) && c.journeys.active.is_none());
        assert_eq!((&c.garland, &c.journeys.learned), (&garland, &learned));
        c.garland.truncate(2);
        assert!(c.resume(Journey::Body));
    }

    #[test]
    fn an_own_charm_on_a_journey_icon_is_named_as_its_stand_in() {
        let mut c = BodyCharms { garland: vec![BodyCharm::new("dishes", Glyph::Plate, 0)], ..Default::default() };
        let plate = Journey::Body.charms()[1].clone();
        assert_eq!(c.stand_in(&plate), Some("dishes"));
        c.garland.push(plate.clone());
        assert_eq!(c.stand_in(&plate), None, "the real one is hung");
        assert_eq!(c.stand_in(&Journey::Body.charms()[0]), None);
    }
}
