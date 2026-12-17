//! The charms shelf (#1302): one shared list of items. Any item can be a body charm or the session's focus task, so
//! charms and tasks are the same thing. Also the per-item history: every session and every ticked charm, forever.
use crate::body_charm::{BodyCharm, BodyCharms, Glyph, Part};
use crate::bonus::day;
use crate::garden;
use serde::{Deserialize, Serialize};

/// The most items the shelf holds.
pub const CAP: usize = 16;
/// How many days "recent" looks back, today included.
pub const WEEK: u64 = 7;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Item {
    /// Stable across renames; history refers to it.
    pub id: u32,
    pub name: String,
    pub glyph: Glyph,
    /// Its mana colour, a gem index; what a paid tap gives.
    pub gem: u8,
    /// A task she does on her feet: the focus skips face-down.
    pub moving: bool,
    pub hidden: bool,
    /// The last focus length used with it as the task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    /// A starter item can be renamed and hidden but never deleted.
    pub starter: bool,
    /// Its charm's part of the day (#1471), kept while it is off the garland.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
}

impl Item {
    /// The body charm this item is when it hangs on the garland.
    pub fn charm(&self) -> BodyCharm {
        BodyCharm::new(&self.name, self.glyph, self.gem).at(self.part)
    }
}

/// One line of history: a session (its task, or none for "just focus") or a ticked charm (1 minute).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub item: Option<u32>,
    pub min: u32,
    /// `bonus::day`.
    pub day: u64,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Shelf {
    pub items: Vec<Item>,
    /// The focus task the next session carries; the last pick is remembered. None is "just focus".
    #[serde(default)]
    pub task: Option<u32>,
    #[serde(default)]
    pub history: Vec<Entry>,
}

/// The starters, in shelf order: (id, name, glyph, gem, moving). Ids are explicit and never shift: 1 and 3 were water and
/// breathe, which are ordinary items now (#1317), so old saves keep them; the three new starters took 11-13.
const STARTERS: [(u32, &str, Glyph, u8, bool); 11] = [
    (2, "stretch", Glyph::Stretch, garden::SUN, false),
    (4, "walk", Glyph::Steps, garden::GREEN, false),
    (5, "tidy", Glyph::Broom, garden::GREEN, true),
    (6, "laundry", Glyph::Washer, garden::SKY, true),
    (7, "cook", Glyph::Kettle, garden::AMBER, true),
    (8, "read", Glyph::Book, garden::PURPLE, false),
    (9, "make", Glyph::Yarn, garden::ROSE, false),
    (10, "work", Glyph::Pencil, garden::SUN, false),
    (11, "meditate", Glyph::Meditate, garden::SKY, false),
    (12, "study", Glyph::Journal, garden::ROSE, false),
    (13, "socialize", Glyph::Phone, garden::AMBER, false),
];

/// True while a starter still wears its own name: a renamed one is her own task now (#1315).
pub fn is_starter_named(item: &Item) -> bool {
    item.starter && STARTERS.iter().any(|s| s.0 == item.id && s.1 == item.name)
}

fn starter_item(i: usize) -> Item {
    let (id, name, glyph, gem, moving) = STARTERS[i];
    Item { id, name: name.into(), glyph, gem, moving, hidden: false, minutes: None, starter: true, part: None }
}

impl Default for Shelf {
    fn default() -> Shelf {
        Shelf { items: (0..STARTERS.len()).map(starter_item).collect(), task: None, history: vec![] }
    }
}

impl Shelf {
    /// Brings an old save's shelf to the current starters (#1317): water and breathe (ids 1, 3) stay, history and all, as
    /// ordinary items, hidden unless they hang on `garland`; each missing starter is added (past the cap), and an item
    /// sitting on its id moves to a free one. Returns the (old, new) id moves, so the caller can follow a running session's task.
    pub fn migrate(&mut self, garland: &[BodyCharm]) -> Vec<(u32, u32)> {
        let mut moved = vec![];
        for i in self.items.iter_mut().filter(|i| (i.id == 1 || i.id == 3) && i.starter) {
            i.starter = false;
            i.hidden |= garland.iter().all(|c| c.name != i.name); // off the task shelf unless she hangs it, still there to unhide
        }
        for k in 0..STARTERS.len() {
            let new = starter_item(k);
            if self.items.iter().any(|i| i.id == new.id && i.starter) || self.by_name(&new.name).is_some_and(|i| i.id != new.id) {
                continue; // there already, or her own item has the name (it keeps it)
            }
            if self.items.iter().any(|i| i.id == new.id) {
                let free = self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
                self.items.iter_mut().filter(|i| i.id == new.id).for_each(|i| i.id = free);
                self.history.iter_mut().filter(|e| e.item == Some(new.id)).for_each(|e| e.item = Some(free));
                if self.task == Some(new.id) {
                    self.task = Some(free);
                }
                moved.push((new.id, free));
            }
            self.items.push(new);
        }
        // `hidden` above skips set_hidden's rule: a task that is now hidden is no task
        if self.task.and_then(|t| self.item(t)).is_some_and(|i| i.hidden) {
            self.task = None;
        }
        moved
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn by_name(&self, name: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.name == name)
    }
    /// The items she hasn't hidden.
    pub fn shown(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|i| !i.hidden)
    }
    fn edit(&mut self, id: u32, f: impl FnOnce(&mut Item)) -> bool {
        self.items.iter_mut().find(|i| i.id == id).map(f).is_some()
    }

    /// Adds her own item; false when the shelf is full, the name is empty or taken. A name a *hidden* item has shows
    /// that item again instead (its own icon and colour stay), so typing "kitchen" is never a dead end.
    pub fn add(&mut self, name: &str, glyph: Glyph, gem: u8, moving: bool) -> bool {
        if self.shown().count() >= CAP {
            return false;
        }
        match self.by_name(name.trim()).map(|i| (i.id, i.hidden)) {
            Some((id, true)) => self.edit(id, |i| i.hidden = false),
            _ => self.put(name, glyph, gem, moving, false),
        }
    }
    /// `add` without the cap: what absorb uses, so no charm she can tap is ever left off.
    fn put(&mut self, name: &str, glyph: Glyph, gem: u8, moving: bool, hidden: bool) -> bool {
        let name = name.trim();
        let ok = !name.is_empty() && self.by_name(name).is_none();
        if ok {
            let id = self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
            self.items.push(Item { id, name: name.into(), glyph, gem, moving, hidden, minutes: None, starter: false, part: None });
        }
        ok
    }
    /// False for an empty name, one another item has, or an unknown id.
    pub fn rename(&mut self, id: u32, name: &str) -> bool {
        let name = name.trim();
        let ok = !name.is_empty() && self.items.iter().all(|i| i.id == id || i.name != name);
        ok && self.edit(id, |i| i.name = name.into())
    }
    pub fn set_glyph(&mut self, id: u32, glyph: Glyph) -> bool {
        self.edit(id, |i| i.glyph = glyph)
    }
    pub fn set_moving(&mut self, id: u32, moving: bool) -> bool {
        self.edit(id, |i| i.moving = moving)
    }
    /// Hiding the focus task clears it; showing one is refused when `CAP` are already shown.
    pub fn set_hidden(&mut self, id: u32, hidden: bool) -> bool {
        if !hidden && self.item(id).is_some_and(|i| i.hidden) && self.shown().count() >= CAP {
            return false;
        }
        if hidden && self.task == Some(id) {
            self.task = None;
        }
        self.edit(id, |i| i.hidden = hidden)
    }
    /// Deletes her own item (its history stays, unlisted); a starter can't go, so false.
    pub fn remove(&mut self, id: u32) -> bool {
        let at = self.items.iter().position(|i| i.id == id && !i.starter);
        if let Some(at) = at {
            self.items.remove(at);
            if self.task == Some(id) {
                self.task = None;
            }
        }
        at.is_some()
    }

    /// Sets the next session's task (None is "just focus"); false for an item that isn't on the shelf or is hidden.
    pub fn set_task(&mut self, id: Option<u32>) -> bool {
        let ok = id.is_none_or(|i| self.shown().any(|s| s.id == i));
        if ok {
            self.task = id;
        }
        ok
    }
    pub fn task(&self) -> Option<&Item> {
        self.task.and_then(|id| self.item(id))
    }
    /// The length to wind to when `id` becomes the task: the last one used with it.
    pub fn minutes(&self, id: u32) -> Option<u32> {
        self.item(id).and_then(|i| i.minutes)
    }
    pub fn moving(&self, id: u32) -> bool {
        self.item(id).is_some_and(|i| i.moving)
    }

    /// A session began on `task` for `min` minutes: it's now that item's remembered length.
    pub fn began(&mut self, task: Option<u32>, min: u32) {
        if let Some(t) = task {
            self.edit(t, |i| i.minutes = Some(min));
        }
    }
    /// Records a settled session: its task and the minutes it paid, on `day`.
    pub fn record_session(&mut self, task: Option<u32>, min: u32, day: u64) {
        self.history.push(Entry { item: task, min, day });
    }
    /// Records one ticked charm: 1 minute of that item.
    pub fn record_tick(&mut self, name: &str, day: u64) {
        if let Some(id) = self.by_name(name.trim()).map(|i| i.id) {
            self.history.push(Entry { item: Some(id), min: 1, day });
        }
    }
    /// Minutes per item over the last 7 days (today included), items with none left out, in shelf order.
    pub fn last7(&self, now: u64, off: i32) -> Vec<(u32, u32)> {
        let today = day(now, off);
        let mut per: Vec<(u32, u32)> = self.items.iter().map(|i| (i.id, 0)).collect();
        for e in self.history.iter().filter(|e| e.day <= today && e.day + WEEK > today) {
            if let Some(p) = per.iter_mut().find(|p| Some(p.0) == e.item) {
                p.1 += e.min;
            }
        }
        per.retain(|p| p.1 > 0);
        per
    }

    /// Makes sure every charm she can tap is on the shelf (an old save's own, a learned one, a break-list extra, one
    /// just made), so every tick reaches the history: added by name, past the cap, all hidden but her own garland charms.
    /// `fresh` names just hung on the garland: an item already there hidden (a pool extra) is shown, since she can tap it now.
    pub fn absorb(&mut self, b: &BodyCharms, fresh: &[String]) {
        let pool = b.pool();
        let extra = b.journeys.learned.iter().chain(&pool).map(|c| (c, true));
        for (c, hidden) in b.garland.iter().map(|c| (c, false)).chain(extra) {
            self.put(&c.name, c.glyph, c.gem, false, hidden);
            if let Some(i) = self.items.iter_mut().find(|i| i.name == c.name.trim()) {
                // the garland is the truth for its window; learned and pool extras only fill a gap
                i.part = if hidden { i.part.or(c.part) } else { c.part };
            }
        }
        self.items.iter_mut().filter(|i| fresh.contains(&i.name)).for_each(|i| i.hidden = false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: u64 = 1_700_000_000;
    const DAY: u64 = 86_400;

    #[test]
    fn eleven_starters_with_ids_that_never_shift() {
        let s = Shelf::default();
        let got: Vec<_> = s.items.iter().map(|i| (i.id, i.name.as_str())).collect();
        assert_eq!(got, [(2, "stretch"), (4, "walk"), (5, "tidy"), (6, "laundry"), (7, "cook"), (8, "read"), (9, "make"), (10, "work"), (11, "meditate"), (12, "study"), (13, "socialize")]);
        assert_eq!(s.items.iter().filter(|i| i.moving).map(|i| i.name.as_str()).collect::<Vec<_>>(), ["tidy", "laundry", "cook"]);
        assert_eq!((s.by_name("meditate").unwrap().glyph, s.by_name("study").unwrap().glyph, s.by_name("socialize").unwrap().glyph), (Glyph::Meditate, Glyph::Journal, Glyph::Phone));
    }

    #[test]
    fn add_rename_hide_remove_and_the_cap() {
        let mut s = Shelf::default();
        assert!(!s.add("walk", Glyph::Drop, 0, false) && !s.add("  ", Glyph::Drop, 0, false));
        assert!(["plants", "cat", "tea", "bath", "bed"].iter().all(|n| s.add(n, Glyph::Sprout, 3, false)));
        assert!(!s.add("one more", Glyph::Star, 0, false), "full at 16");
        let id = s.by_name("plants").unwrap().id;
        assert!(s.rename(id, "watering plants") && !s.rename(id, "walk") && !s.rename(id, ""));
        assert!(s.set_task(Some(id)) && s.set_hidden(id, true) && s.task.is_none(), "hiding the task clears it");
        assert!(!s.set_task(Some(id)), "hidden: not pickable");
        assert!(!s.remove(2) && s.remove(id) && s.item(id).is_none());
    }

    #[test]
    fn a_fresh_save_shows_water_hides_breathe_and_takes_her_own() {
        let mut s = crate::Save::fresh();
        assert_eq!(s.shelf.shown().count(), 12, "the eleven starters and water, her one garland charm");
        let (water, breathe) = (s.shelf.by_name("water").unwrap(), s.shelf.by_name("breathe").unwrap());
        assert!(!water.hidden && breathe.hidden && !water.starter && !breathe.starter, "breathe is off the garland, so hidden");
        let id = water.id;
        assert!(s.shelf.add("plants", Glyph::Sprout, 3, false), "room under the cap");
        assert!(s.shelf.remove(id), "water is deletable");
        assert!(crate::Save::new().shelf.shown().count() <= CAP, "a new save's whole garland fits");
    }

    #[test]
    fn the_task_is_remembered_with_its_length() {
        let mut s = Shelf::default();
        assert!(s.set_task(Some(5)) && !s.set_task(Some(99)));
        s.began(s.task, 40);
        assert_eq!((s.task().unwrap().name.as_str(), s.minutes(5), s.minutes(2)), ("tidy", Some(40), None));
        assert!(s.set_task(None) && s.task().is_none());
    }

    #[test]
    fn last7_sums_sessions_and_ticks_per_item_over_seven_days() {
        let mut s = Shelf::default();
        let d = day(T0, 0);
        s.record_session(Some(5), 25, d - 7); // too old
        s.record_session(Some(5), 25, d - 6);
        s.record_session(Some(5), 10, d);
        s.record_session(None, 25, d); // just focus: no item
        s.record_tick("stretch", d);
        s.record_tick("stretch", d - 1);
        s.record_tick("nope", d);
        assert_eq!(s.last7(T0, 0), [(2, 2), (5, 35)]);
        assert!(s.last7(T0 + 7 * DAY, 0).is_empty(), "a week on, all of it has rolled off");
    }

    #[test]
    fn absorb_keeps_her_own_charms_and_hides_learned_ones() {
        let mut b = BodyCharms::default();
        b.garland.push(BodyCharm::new("dishes", Glyph::Plate, 0));
        b.journeys.learned.push(BodyCharm::new("tea", Glyph::Tea, 1));
        let mut s = Shelf::default();
        s.absorb(&b, &[]);
        s.absorb(&b, &[]);
        assert_eq!(s.items.len(), 19, "no repeats: 11 starters, water, breathe, dishes, tea, 4 break-list extras");
        assert!(s.by_name("tea").unwrap().hidden && !s.by_name("dishes").unwrap().hidden);
    }

    #[test]
    fn the_garland_sets_a_window_and_can_clear_it() {
        let mut b = BodyCharms::default();
        b.garland.push(BodyCharm::new("dishes", Glyph::Plate, 0).at(Some(Part::Night)));
        let mut s = Shelf::default();
        s.absorb(&b, &[]);
        assert_eq!(s.by_name("dishes").unwrap().part, Some(Part::Night));
        b.garland.last_mut().unwrap().part = None;
        s.absorb(&b, &[]);
        assert_eq!(s.by_name("dishes").unwrap().part, None, "an any-time charm clears the window");
    }

    #[test]
    fn making_a_pick_the_task_frees_its_slot_and_keeps_one_charm() {
        let mut s = crate::Save::new();
        let names = |s: &crate::Save| s.body_charms.picked().into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names(&s).len(), 4);
        s.body_charms.make_task("walk");
        assert_eq!(names(&s).len(), 3);
        assert!(s.body_charms.add_pick("say hi"), "the task no longer counts against the four");
        for n in names(&s).into_iter().skip(1) {
            s.body_charms.drop_pick(&n);
        }
        let only = names(&s)[0].clone();
        s.body_charms.make_task(&only);
        assert!(names(&s).len() == 1 && names(&s)[0] != only, "the only pick makes room for another");
    }

    #[test]
    fn a_task_the_migration_hides_is_cleared() {
        let mut s = Shelf::default();
        let breathe = s.by_name("stretch").unwrap().id;
        s.items.iter_mut().find(|i| i.id == breathe).unwrap().id = 3;
        s.items.iter_mut().find(|i| i.id == 3).unwrap().name = "breathe".into();
        s.task = Some(3);
        s.migrate(&[]);
        assert!(s.item(3).unwrap().hidden && s.task.is_none());
    }

    #[test]
    fn a_journey_charm_that_was_a_hidden_extra_shows_when_it_lands_on_the_garland() {
        let mut s = crate::Save::new();
        assert!(s.shelf.by_name("text a friend").unwrap().hidden);
        s.body_charms.pause();
        s.take_journey(crate::body_charm::Journey::People, 1, Some("walk")); // four charms + three to come: one graduates
        let back = crate::Save::from_json(&s.to_json()).unwrap(); // the app closes before any other sync
        assert!(!back.shelf.by_name("text a friend").unwrap().hidden, "shown after a reload");
        assert!(!s.shelf.by_name("text a friend").unwrap().hidden);
        let id = s.shelf.by_name("text a friend").unwrap().id;
        s.shelf.set_hidden(id, true);
        s.sync_shelf();
        assert!(s.shelf.by_name("text a friend").unwrap().hidden, "her own hide on a garland charm sticks");
        s.body_charms.journeys.learned.push(BodyCharm::new("tea", Glyph::Tea, 1));
        s.sync_shelf();
        s.body_charms.pause(); // People's saved hooks free up
        assert!(s.shelf.by_name("tea").unwrap().hidden && s.relearn("tea"));
        let back = crate::Save::from_json(&s.to_json()).unwrap();
        assert!(!back.shelf.by_name("tea").unwrap().hidden, "a relearned charm is shown after a reload too");
    }

    #[test]
    fn adding_a_hidden_name_shows_it_again_unless_the_shelf_is_full() {
        let mut s = Shelf::default();
        let id = s.by_name("work").unwrap().id;
        s.set_hidden(id, true);
        assert!(s.add("work", Glyph::Star, 0, false) && !s.item(id).unwrap().hidden && s.items.len() == 11);
        assert!(!s.add("work", Glyph::Star, 0, false), "shown already: taken");
    }

    #[test]
    fn rename_and_remove_follow_the_garland_so_they_stay_done() {
        let mut s = crate::Save::new();
        let id = s.shelf.by_name("water").unwrap().id;
        assert!(s.rename_item(id, "sip"));
        s.sync_shelf();
        assert!(s.shelf.by_name("water").is_none() && s.body_charms.garland[0].name == "sip");
        let c = s.body_charms.garland[0].clone();
        s.log_charm(&c, T0, 0, true);
        assert_eq!(s.shelf.last7(T0, 0), [(id, 1)], "the tap lands on the renamed item");
        assert!(s.remove_item(id));
        s.sync_shelf();
        assert!(s.shelf.item(id).is_none() && s.body_charms.garland.iter().all(|c| c.name != "sip"));
        let back = crate::Save::from_json(&s.to_json()).unwrap();
        assert!(back.shelf.by_name("sip").is_none() && back.shelf.by_name("water").is_none(), "gone after a reload");
    }

    #[test]
    fn a_deleted_or_renamed_pool_extra_stays_gone() {
        let mut s = crate::Save::new();
        let kitchen = s.shelf.by_name("kitchen").unwrap().id;
        assert!(s.remove_item(kitchen));
        s.sync_shelf();
        assert!(s.shelf.by_name("kitchen").is_none() && s.body_charms.pool().iter().all(|c| c.name != "kitchen"));
        let back = crate::Save::from_json(&s.to_json()).unwrap();
        assert!(back.shelf.by_name("kitchen").is_none(), "gone after a reload");
        let hi = s.shelf.by_name("say hi").unwrap().id;
        assert!(s.rename_item(hi, "wave"));
        s.sync_shelf();
        assert!(s.shelf.by_name("say hi").is_none() && s.shelf.item(hi).unwrap().name == "wave", "no duplicate under the old name");
        assert!(s.body_charms.hang(BodyCharm::new("kitchen", Glyph::Kettle, 1)), "hanging it again brings it back");
        s.sync_shelf();
        assert!(!s.shelf.by_name("kitchen").unwrap().hidden);
    }

    #[test]
    fn thirteen_learned_charms_all_land_and_the_13th_records_a_tick() {
        let mut s = crate::Save::new();
        for n in 0..14 {
            s.body_charms.journeys.learned.push(BodyCharm::new(&format!("learned {n}"), Glyph::Star, 0));
        }
        s.sync_shelf();
        assert!((0..14).all(|n| s.shelf.by_name(&format!("learned {n}")).is_some_and(|i| i.hidden)), "past the cap, hidden");
        let c = s.body_charms.journeys.learned[12].clone();
        s.log_charm(&c, T0, 0, true);
        assert_eq!(s.shelf.last7(T0, 0), [(s.shelf.by_name("learned 12").unwrap().id, 1)]);
    }

    #[test]
    fn every_charm_the_break_list_can_hold_records_a_tick() {
        let mut s = crate::Save::new();
        s.body_charms.garland = ["water", "eat something", "stretch", "go outside", "dance", "text a friend"].map(|n| BodyCharm::new(n, Glyph::Star, 0)).to_vec();
        s.body_charms.journeys.learned.push(BodyCharm::new("tea", Glyph::Tea, 1));
        let pool = s.body_charms.pool();
        assert!(pool.iter().any(|c| c.name == "say hi"), "has pool extras");
        for c in &pool {
            s.log_charm(c, T0, 0, true);
        }
        let ids: Vec<u32> = pool.iter().map(|c| s.shelf.by_name(&c.name).unwrap().id).collect();
        let got = s.shelf.last7(T0, 0);
        assert!(ids.iter().all(|id| got.contains(&(*id, 1))), "{got:?}");
        assert_eq!(got.len(), pool.len());
        assert!(s.shelf.by_name("say hi").unwrap().hidden && !s.shelf.by_name("dance").unwrap().hidden);
    }

    #[test]
    fn a_session_carries_its_task_and_settles_into_history() {
        let mut s = crate::Save::new();
        s.shelf.set_task(Some(5));
        s.begin(T0, crate::focus::DEFAULT_PRESET);
        assert_eq!((s.focus.as_ref().unwrap().task, s.shelf.minutes(5)), (Some(5), Some(25)));
        s.focus.as_mut().unwrap().recalc(T0 + 26 * 60, &mut s.bank, &[]);
        s.settle(T0 + 26 * 60, 0);
        assert_eq!(s.shelf.last7(T0 + 26 * 60, 0), [(5, 25)]);
        s.settle(T0 + 27 * 60, 0);
        assert_eq!(s.shelf.history.len(), 1, "settled once");
    }

    #[test]
    fn a_tick_outside_focus_logs_but_pays_nothing() {
        let mut s = crate::Save::new();
        let water = s.body_charms.garland[0].clone();
        let id = s.shelf.by_name("water").unwrap().id;
        s.log_charm(&water, T0, 0, false);
        assert_eq!((s.garden.mana, s.body_charms.count("water", T0, 0), s.shelf.last7(T0, 0)), ([0; 6], 1, vec![(id, 1)]));
        s.log_charm(&water, T0, 0, true);
        assert_eq!(s.garden.mana[4], 2, "a paid tap still pays (water glows 2x on Body)");
    }

    #[test]
    fn a_charm_pays_once_a_day() {
        let mut s = crate::Save::new();
        s.body_charms.journeys.active = None;
        let water = s.body_charms.garland[0].clone();
        let paid = (0..30).filter(|&i| s.log_charm(&water, T0 + i, 0, true)).count();
        assert_eq!((paid, s.garden.mana[4], s.body_charms.count("water", T0 + 29, 0)), (1, 1, 30), "30 taps give 1 sky");
        assert!(s.log_charm(&water, T0 + 86_400, 0, true), "the next day pays again");
        let six_am = (T0 / 86_400 + 3) * 86_400 + 6 * 3600; // two days after the T0 + 1 day tap
        assert!(s.log_charm(&water, six_am - 60, 0, true) && s.log_charm(&water, six_am + 60, 0, true), "05:59 and 06:01 are different days");
    }
}
