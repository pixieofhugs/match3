//! Body charms (#301): small real-life actions on a garland (water, stretch, breathe, walk...). A tap logs one for
//! today (the day starts at 6am) and pays +1 of its mana colour into the garden's mana, the store the board pays.
//! Plain "charm" is the satchel power-up, so this is always "body charm".
use crate::bonus::day;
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
            n => n,
        }
    }
}

/// The garland a new save starts with: water (sky), stretch (sun), breathe (amber), walk (mint).
pub fn defaults() -> Vec<BodyCharm> {
    vec![BodyCharm::new("water", Glyph::Drop, 4), BodyCharm::new("stretch", Glyph::Stretch, 2), BodyCharm::new("breathe", Glyph::Breath, 1), BodyCharm::new("walk", Glyph::Steps, 3)]
}

/// A real first launch's garland (#1134): water only. The shelf offers the rest.
pub fn starter() -> Vec<BodyCharm> {
    defaults().into_iter().take(1).collect()
}

/// The "more charms" shelf in the editor: stretch, breathe, walk and the extras, minus any already on `garland`.
pub fn shelf(garland: &[BodyCharm]) -> Vec<BodyCharm> {
    let all = [
        BodyCharm::new("stretch", Glyph::Stretch, 2),
        BodyCharm::new("breathe", Glyph::Breath, 1),
        BodyCharm::new("walk", Glyph::Steps, 3),
        BodyCharm::new("say hi", Glyph::Hi, 0),
        BodyCharm::new("kitchen", Glyph::Kettle, 1),
        BodyCharm::new("sunshine", Glyph::Sun, 2),
        BodyCharm::new("text a friend", Glyph::Bubble, 5),
    ];
    all.into_iter().filter(|c| garland.iter().all(|g| g.name != c.name)).collect()
}

/// "just rest", the break's own answer: it counts as an answer but pays nothing and is never on the garland.
pub fn rest() -> BodyCharm {
    BodyCharm::new("just rest", Glyph::Moon, 5)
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
}

impl Default for BodyCharms {
    fn default() -> BodyCharms {
        BodyCharms { garland: defaults(), day: None, today: vec![], picks: vec![], recent: vec![] }
    }
}

impl BodyCharms {
    /// Logs `c` for today and pays +1 of its colour into `mana`.
    pub fn log(&mut self, c: &BodyCharm, now: u64, off: i32, mana: &mut [u32; 6]) {
        let d = day(now, off);
        if self.day != Some(d) {
            (self.day, self.today) = (Some(d), vec![]);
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
        let more = shelf(&self.garland);
        self.garland.iter().cloned().chain(more).collect()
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

    /// Hangs `c` on the first open hook; false when the garland is full or already has one by that name.
    pub fn hang(&mut self, c: BodyCharm) -> bool {
        let ok = self.garland.len() < MAX && !c.name.trim().is_empty() && self.garland.iter().all(|g| g.name != c.name);
        if ok {
            self.garland.push(c);
        }
        ok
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
