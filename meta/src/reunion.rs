//! The reunion (PRODUCT.md section 4, #15): back after 3+ days away (`bonus::Rewards::touch`), Bumbleina shares a
//! diary line about a trinket she saved, beside the one return gift (`bonus::RETURN`, paid by the next full session).
//! A cloud-bunny naps in one pot until the next session with a focused minute. Copy never counts the time away.
use crate::want::{Want, WishStep};
use crate::Save;
use serde::{Deserialize, Serialize};

/// The return gift the screen shows. It is `bonus::RETURN`, never a second payout.
pub const GIFT: u32 = crate::bonus::RETURN;

/// (diary line, the trinket it saved). Templates for `copy::Bumbleina::fill`.
pub const ENTRIES: [(&str, &str); 6] = [
    ("the garden kept your buds safe. i found a shiny button by the moon pond and saved it for you!", "shiny button"),
    ("a cloud-bunny came to nap in the garden! i found a star-shaped pebble and kept it in my pocket for you.", "star pebble"),
    ("i told the buds all about you. then i found a tiny silver bell in the moss, just for you!", "silver bell"),
    ("the stars twinkled extra bright while you were out. a moon moth left a feather, so i saved it for you!", "moth feather"),
    ("everything waited, cosy and safe. i found a ribbon tangled in the sweet peas and tied a bow for you!", "pink ribbon"),
    ("i practised a new spell and it made a little glass marble. it's yours!", "glass marble"),
];

/// The screen's other words, kept here so the copy test sees them.
pub const HEADING: &str = "You're back!";
pub const FROM: &str = "from {name}'s diary";
pub const GIFT_WAITS: &str = "comes with your next full focus";
pub const GIFT_PAID: &str = "in your bank";
pub const GO: &str = "To the Garden";
pub const TRINKET_LINE: &str = "{they} saved it just for you ✨";

/// What the "+N moves" locket on Reunion says when tapped: waiting while the gift is due, else already paid (#470).
pub fn reunion_gift_line(return_due: bool) -> &'static str {
    if return_due { "waiting after your next full focus ✨" } else { "already in your bank ✨" }
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Reunion {
    /// A return waits to be shown. The screen clears it with `seen` as it opens, so each return shows once.
    pub due: bool,
    /// This return's line in `ENTRIES`.
    pub entry: usize,
    /// The pot a cloud-bunny naps in. One at most: a second return moves it, never adds one.
    pub mess: Option<usize>,
}

impl Reunion {
    pub fn entry(&self) -> (&'static str, &'static str) {
        ENTRIES[self.entry % ENTRIES.len()]
    }

    /// The card has shown: clear `due` so each return shows once. True when it was due, so the caller saves.
    pub fn seen(&mut self) -> bool {
        std::mem::take(&mut self.due)
    }
}

impl Save {
    /// Call once per launch in place of `rewards.touch`. After 3+ days away (and once she exists) a reunion is due,
    /// with a fresh line and the cloud-bunny in a pot. True when this launch is a return.
    pub fn open(&mut self, now: u64, local_offset: i32) -> bool {
        let first = self.rewards.rng == 0; // `Save::new` picked its want before the RNG was seeded
        let back = self.rewards.touch(now);
        if first {
            self.want = None; // else `next_want` leaves the unseeded pick out of the draw
            self.want = Some(self.next_want(self.rewards.rng));
        }
        let today = crate::bonus::day(now, local_offset);
        // judge by progress, not the card: held food reads as Seed before the House/Table wakes (#1640)
        let seed_step = match self.wish() {
            Some(Want::Dish(d)) => self.kitchen.dishes[d as usize] == 0 && self.dish_step(d) == WishStep::Seed,
            _ => self.garden.wish_step(&self.caves, self.want) == WishStep::Seed,
        };
        if seed_step && self.wish_day.is_some_and(|d| today > d + 1) {
            self.roll_wish(); // still no seed after more than a bonus day (#1488); a wish she is working on stays
        }
        self.wish_day.get_or_insert(today);
        if back && self.bumbleina.is_some() {
            let r = self.rewards.next();
            let n = ENTRIES.len();
            let pots = self.garden.pots.len();
            // never the same line twice running
            self.reunion = Reunion { due: true, entry: (self.reunion.entry + 1 + (r % (n as u64 - 1)) as usize) % n, mess: (pots > 0).then(|| (r >> 32) as usize % pots) };
        }
        back
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::DEFAULT_PRESET;

    const T0: u64 = 1_700_000_000;
    const DAY: u64 = 86_400;

    #[test]
    fn first_wishes_differ_by_launch_time_and_an_old_save_keeps_its_want() {
        let wants: Vec<_> = (0..20).map(|i| { let mut s = Save::new(); s.open(T0 + i * 1000, 0); s.want }).collect();
        assert!(wants.iter().any(|w| *w != wants[0]));
        let mut s = Save::new();
        s.open(T0, 0);
        let kept = s.want;
        s.open(T0 + 1000, 0);
        assert_eq!(s.want, kept);
    }

    #[test]
    fn every_start_seed_can_be_a_first_wish() {
        let seen: Vec<_> = (0..200).map(|i| { let mut s = Save::new(); s.open(T0 + i * 1000, 0); s.want.unwrap() }).collect();
        assert!(crate::xp::START_SEEDS.iter().all(|k| seen.contains(k)), "{seen:?}");
    }

    fn met() -> Save {
        let mut s = Save::new();
        s.meet(Default::default());
        s.rewards.rng = 7;
        assert!(!s.open(T0, 0));
        s
    }

    /// A full 25-minute session from `start`, settled at its end.
    fn focus(s: &mut Save, start: u64) {
        s.begin(start, DEFAULT_PRESET);
        s.focus.as_mut().unwrap().recalc(start + 25 * 60, &mut s.bank, &[]);
        assert!(s.settle(start + 25 * 60, 0));
    }

    #[test]
    fn a_planted_wish_survives_three_days() {
        let mut s = Save::new();
        s.open(T0, 0);
        s.dish_want = None;
        s.want = Some(crate::garden::Species::Kale);
        s.garden.seeds = vec![crate::garden::Species::Kale]; // seed won: no longer at the Seed step
        s.open(T0 + 3 * DAY, 0);
        assert_eq!(s.want, Some(crate::garden::Species::Kale));
    }

    #[test]
    fn held_food_before_the_house_wakes_keeps_its_wish() {
        let mut s = Save::new();
        s.ladder = true; // the House has not woken
        s.open(T0, 0);
        s.dish_want = None;
        s.want = Some(crate::garden::Species::Kale);
        s.garden.food = vec![crate::garden::Species::Kale]; // harvested: the card still says play
        s.open(T0 + 3 * DAY, 0);
        assert_eq!(s.want, Some(crate::garden::Species::Kale));
    }

    #[test]
    fn a_dish_wish_with_its_first_plant_held_and_the_second_growing_survives_three_days() {
        use crate::garden::{Bud, Species::*};
        let mut s = Save::new();
        s.ladder = true;
        s.open(T0, 0);
        s.dish_want = Some(crate::kitchen::Dish::CornMuffins);
        s.garden.food = vec![Corn];
        s.garden.pots[0] = Some(Bud::Plant(Blueberry));
        s.open(T0 + 3 * DAY, 0);
        assert_eq!(s.dish_want, Some(crate::kitchen::Dish::CornMuffins));
    }

    #[test]
    fn a_return_is_due_once_and_a_short_gap_is_not_one() {
        let mut s = met();
        assert!(!s.open(T0 + 2 * DAY, 0));
        assert!(!s.reunion.due);
        assert!(s.open(T0 + 5 * DAY, 0));
        assert!(s.reunion.due && s.reunion.mess.is_some());
        s.reunion.due = false; // the screen opened
        assert!(!s.open(T0 + 5 * DAY + 3600, 0));
        assert!(!s.reunion.due);
    }

    #[test]
    fn the_gift_is_the_one_capped_return_bonus_whatever_the_time_away() {
        for away in [3 * DAY, 30 * DAY, 3000 * DAY] {
            let mut s = met();
            s.open(T0 + away, 0);
            s.open(T0 + 2 * away, 0); // away again before any session: still one gift
            let before = s.bank.moves;
            focus(&mut s, T0 + 2 * away + 60);
            let b = s.focus.as_ref().unwrap().bonus.clone().unwrap();
            assert_eq!(b.comeback, GIFT);
            assert_eq!(s.bank.moves - before, 25 + b.first_ever + b.first_day + GIFT, "away {away}s");
            // and only once
            focus(&mut s, T0 + 2 * away + 3600);
            assert_eq!(s.focus.unwrap().bonus.unwrap().comeback, 0);
        }
    }

    #[test]
    fn the_mess_never_stacks_and_one_session_clears_it() {
        let mut s = met();
        s.open(T0 + 4 * DAY, 0);
        let first = s.reunion.clone();
        s.open(T0 + 8 * DAY, 0); // back again with the bunny still there
        assert!(s.reunion.mess.is_some());
        assert_ne!(s.reunion.entry, first.entry);
        // a session stopped before a focused minute leaves the bunny napping
        s.begin(T0 + 8 * DAY + 60, DEFAULT_PRESET);
        s.focus.as_mut().unwrap().stop(T0 + 8 * DAY + 90);
        s.settle(T0 + 8 * DAY + 90, 0);
        assert!(s.reunion.mess.is_some());
        focus(&mut s, T0 + 8 * DAY + 3600);
        assert_eq!(s.reunion.mess, None);
    }

    #[test]
    fn no_copy_counts_days_or_misses() {
        let mut all = vec![HEADING, FROM, GIFT_WAITS, GIFT_PAID, GO, TRINKET_LINE, reunion_gift_line(true), reunion_gift_line(false)];
        all.extend(crate::copy::REUNION_POKES);
        all.extend(ENTRIES.iter().flat_map(|&(a, b)| [a, b]));
        for line in all {
            let l = line.to_lowercase();
            assert!(!l.contains("day") && !l.contains("missed"), "{line}");
        }
    }

    #[test]
    fn old_saves_load_without_a_reunion() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert_eq!(s.reunion, Reunion::default());
        let mut s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5},\"reunion\":{\"due\":true}}").unwrap();
        assert!(s.reunion.due && s.reunion.mess.is_none());
        s.reunion.mess = Some(1);
        assert_eq!(Save::from_json(&s.to_json()).unwrap().reunion, s.reunion);
    }
}
