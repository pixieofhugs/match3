//! The big button's next step (#904): the most useful place to go, or Play, so the meta loop (kitchen, garden, feed,
//! barn, caves) is the easy tap instead of a small locket.
use crate::{barn::Animal, caves, garden::Bud, energy, garden, kitchen, research::Study, wake::{self, Wake}, Save};

/// Where the big button leads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Play,
    Kitchen,
    /// The bloom in this pot.
    Harvest(usize),
    Plant,
    Feed,
    Barn,
    Caves,
}

/// What Bumbleina is busy with on Main (#579).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Activity {
    Idle,
    /// A pot is growing.
    Garden,
    /// A burner is cooking.
    Kitchen,
}

/// Wins since her last visit to a place before Win's big plate may lead there.
pub const WINS_BEFORE_PLACE: u32 = 3;

impl Save {
    /// Dinner is ready on a lit burner.
    pub fn kitchen_ready(&self) -> bool {
        (0..kitchen::burners(self.progress.level().max(kitchen::wakes()))).any(|i| self.kitchen.ready(i))
    }

    pub fn caves_ready(&self) -> bool {
        let blocked = |i: usize| matches!(self.caves.nooks[i].bud, Some(Bud::Crystal(_))) && caves::satchel_full(&self.satchel);
        self.research.built(Study::CavesMap) && (0..caves::NOOKS).any(|i| self.caves.ready(i) && !blocked(i))
    }

    /// The Caves are woken (#1512, #1545): the caves map is learned, so the board deals violet, the mana that builds them.
    pub fn caves_awake(&self) -> bool {
        self.research.learned(Study::CavesMap)
    }

    /// The fewest focused minutes each awake place still needs for its next finish (#1442): garden bloom, caves
    /// growth, kitchen dish. None when the place sleeps or has nothing growing.
    pub fn goal_minutes(&self) -> [Option<u32>; 3] {
        let soonest = |left: Vec<Option<u32>>| left.into_iter().flatten().filter(|&l| l > 0).min();
        let level = self.progress.level().max(kitchen::wakes());
        [
            wake::woken(self, Wake::Garden).then(|| soonest((0..self.garden.pots.len()).map(|i| self.garden.minutes_left(i)).collect())).flatten(),
            self.research.built(Study::CavesMap).then(|| soonest((0..caves::NOOKS).map(|i| self.caves.left(i)).collect())).flatten(),
            wake::woken(self, Wake::House).then(|| soonest((0..kitchen::burners(level)).map(|i| self.kitchen.left(i)).collect())).flatten(),
        ]
    }

    /// The Barn is built and an animal awake at her level has something in its basket.
    pub fn barn_ready(&self) -> bool {
        self.research.built(Study::BarnPlans) && self.barn.first_ready(self.progress.level().max(Animal::Hen.arrives())).is_some()
    }

    /// The Caves are built (#1545): mushroom seeds, gifts, wishes and dishes wait for them (#1131).
    pub fn caves_built(&self) -> bool {
        self.research.built(Study::CavesMap)
    }

    /// The Barn once it is built (#1545), else None: its hen lives only in a built Barn (#1131), so her eggs wait for it.
    pub fn built_barn(&self) -> Option<&crate::barn::Barn> {
        self.research.built(Study::BarnPlans).then_some(&self.barn)
    }

    /// The working colours, least mana first (ties in this order): mint always, sky once the study wakes, amber once the
    /// kitchen does, sun once the Barn is built, violet once the Caves are. Never rose. Finale sparks aim down it (#1513).
    pub fn colours_by_need(&self) -> Vec<u8> {
        let on = [(garden::GREEN, true), (garden::SKY, wake::woken(self, Wake::Study)), (garden::AMBER, wake::woken(self, Wake::House)), (garden::SUN, self.built_barn().is_some()), (garden::PURPLE, self.caves_built())];
        let mut by: Vec<u8> = on.into_iter().filter(|c| c.1).map(|c| c.0).collect();
        by.sort_by_key(|&c| self.garden.mana[c as usize]);
        by
    }

    /// The working colour with the least mana (`colours_by_need`): where finale sparks and rose's heart go (#1513, #1610).
    pub fn lowest_colour(&self) -> u8 {
        self.colours_by_need()[0]
    }

    /// The most useful place to go next: a ready dish, a bloom or a seed to plant, food to feed, something to collect; else Play.
    /// shortcut: no `now` parameter, nothing here is on a clock (every timer is focus minutes).
    pub fn next_step(&self) -> Step {
        let g = &self.garden;
        if self.kitchen_ready() {
            Step::Kitchen
        } else if let Some(pot) = g.ready_pot().filter(|_| wake::woken(self, Wake::Garden)) {
            Step::Harvest(pot)
        } else if wake::woken(self, Wake::Garden) && g.free_pot().is_some() && g.seeds.iter().any(|s| !s.grows_in_caves() && g.mana[garden::GREEN as usize] >= s.rarity().pour()) {
            Step::Plant
        } else if wake::woken(self, Wake::Table) && (!g.food.is_empty() || self.kitchen.dishes.iter().any(|&n| n > 0)) && g.energy < energy::FULL {
            Step::Feed
        } else if self.barn_ready() {
            Step::Barn
        } else if self.caves_ready() {
            Step::Caves
        } else {
            Step::Play
        }
    }

    /// What is running that finishes soonest (ties go to the garden); Idle when nothing is. Research waits for #577.
    pub fn doing(&self) -> Activity {
        let g = &self.garden;
        let plant = (0..g.pots.len()).filter_map(|i| g.minutes_left(i)).min().map(|m| (m, Activity::Garden));
        let level = self.progress.level().max(kitchen::wakes());
        let dish = (0..kitchen::burners(level)).filter_map(|i| self.kitchen.left(i)).filter(|&m| m > 0).min().map(|m| (m, Activity::Kitchen));
        [plant, dish].into_iter().flatten().min_by_key(|&(m, _)| m).map_or(Activity::Idle, |(_, a)| a)
    }

    /// Win's big plate: `next_step`, but only once `WINS_BEFORE_PLACE` wins have passed since she visited a place.
    pub fn win_step(&self) -> Step {
        if self.wins_since_place >= WINS_BEFORE_PLACE { self.next_step() } else { Step::Play }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::{Species, BLOOM_MIN};

    #[test]
    fn the_lowest_colour_is_the_emptiest_working_one_and_never_rose() {
        use crate::garden::{AMBER, GREEN, PURPLE, ROSE, SKY, SUN};
        let mut s = Save::new();
        (s.ladder, s.woke) = (true, vec![]);
        s.garden.mana = [0, 0, 0, 50, 0, 0];
        assert_eq!(s.colours_by_need(), vec![GREEN], "a new player works mint alone, however full");
        s.woke.push(Wake::House);
        assert_eq!(s.colours_by_need(), vec![AMBER, GREEN], "the kitchen wakes amber");
        s.woke.push(Wake::Study);
        s.garden.mana = [0, 9, 0, 50, 3, 0];
        assert_eq!(s.colours_by_need(), vec![SKY, AMBER, GREEN]);
        s.research.built.extend([Study::BarnPlans, Study::CavesMap]);
        s.garden.mana = [0, 9, 4, 50, 3, 7];
        assert_eq!(s.colours_by_need(), vec![SKY, SUN, PURPLE, AMBER, GREEN]);
        assert_eq!(s.lowest_colour(), SKY);
        s.garden.mana[SKY as usize] = 80;
        assert_eq!(s.lowest_colour(), SUN);
        assert!(!s.colours_by_need().contains(&ROSE), "rose, at 0, is never aimed at");
    }

    #[test]
    fn a_fresh_save_plays() {
        assert_eq!(Save::new().next_step(), Step::Play);
    }

    #[test]
    fn the_kitchen_beats_the_garden_beats_feeding_beats_collecting() {
        let mut s = Save::new();
        s.progress.reached = 200;
        s.barn.stalls[Animal::Hen as usize].basket = 1;
        assert_eq!(s.next_step(), Step::Play, "the Barn isn't built");
        s.research.grant(Study::BarnPlans);
        assert_eq!(s.next_step(), Step::Barn);
        s.garden.food.push(Species::Daisy);
        assert_eq!(s.next_step(), Step::Feed);
        s.garden.seeds.push(Species::Daisy);
        s.garden.mana[garden::GREEN as usize] = garden::POUR;
        s.garden.pots = vec![None];
        assert_eq!(s.next_step(), Step::Plant);
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        assert_eq!(s.next_step(), Step::Harvest(0));
        s.kitchen.burners[0].dish = Some(kitchen::Dish::ALL[0]);
        s.kitchen.burners[0].done_min = 999;
        assert_eq!(s.next_step(), Step::Kitchen);
    }

    #[test]
    fn she_does_what_finishes_soonest() {
        let mut s = Save::new();
        s.progress.reached = 200;
        assert_eq!(s.doing(), Activity::Idle);
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        assert_eq!(s.doing(), Activity::Garden);
        let d = kitchen::Dish::ALL[0];
        s.kitchen.burners[0] = kitchen::Burner { dish: Some(d), done_min: 0, ..Default::default() };
        let left = s.garden.minutes_left(0).unwrap();
        s.kitchen.burners[0].done_min = d.minutes().saturating_sub(left.saturating_sub(1));
        assert_eq!(s.doing(), Activity::Kitchen);
        s.kitchen.burners[0].done_min = d.minutes(); // dinner is ready, not running
        assert_eq!(s.doing(), Activity::Garden);
        s.kitchen.burners[0].done_min = 0; // the dish has 10 min left
        s.garden.grown = vec![BLOOM_MIN - 5];
        assert_eq!(s.doing(), Activity::Garden, "the plant finishes sooner");
        s.garden.grown = vec![BLOOM_MIN - d.minutes()];
        assert_eq!(s.doing(), Activity::Garden, "a tie goes to the garden");
    }

    #[test]
    fn win_leads_to_a_place_only_after_three_wins_since_the_last_visit() {
        let mut s = Save::new();
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        s.wins_since_place = 2;
        assert_eq!(s.win_step(), Step::Play);
        s.wins_since_place = 3;
        assert_eq!(s.win_step(), Step::Harvest(0));
    }

    #[test]
    fn a_ladder_save_is_not_led_to_what_has_not_woken() {
        let mut s = Save::fresh();
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        s.garden.food.push(Species::Daisy);
        assert_eq!(s.next_step(), Step::Play);
        s.woke = vec![Wake::Garden];
        assert_eq!(s.next_step(), Step::Harvest(0));
        s.garden.blooms.clear();
        assert_eq!(s.next_step(), Step::Play, "food waits for the House wake");
        s.woke.push(Wake::House);
        assert_eq!(s.next_step(), Step::Play, "the tea table waits for its own wake (the first dish)");
        s.woke.push(Wake::Table);
        assert_eq!(s.next_step(), Step::Feed);
    }

    #[test]
    fn a_grown_crystal_does_not_light_the_caves_while_the_satchel_is_full() {
        let mut s = Save::new();
        s.research.grant(Study::CavesMap);
        s.caves.nooks[0] = caves::Nook { bud: Some(Bud::Crystal(crate::garden::Crystal::Ruby)), grown: caves::CRYSTAL_MIN, ..Default::default() };
        s.satchel.uses = Default::default();
        assert!(s.caves_ready());
        s.satchel.uses[0] = caves::BENCH_CAP;
        assert!(!s.caves_ready());
    }
}
