//! The big button's next step (#904): the most useful place to go, or Play, so the meta loop (kitchen, garden, feed,
//! barn, caves) is the easy tap instead of a small locket.
use crate::{barn::{self, Animal}, caves, garden::{Bud, Species}, energy, garden, kitchen::{self, Dish, Kitchen}, research::{self, Study}, wake::{self, Wake}, want::Want, Save};

/// Where the big button leads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Play,
    /// A place that woke and has not been visited (#1615): the Isle, with the guide hand on its room.
    See(Wake),
    Kitchen,
    /// The bloom in this pot.
    Harvest(usize),
    Plant,
    Feed,
    Barn,
    Caves,
    /// A start step (#1614): each is offered only when it can be paid in full, so the place never answers "not enough".
    Cook,
    Light,
    Sow,
    Study,
    /// A learned place she can pay for in full (#1635): built on the study screen.
    Build,
}

impl Step {
    /// The screen that holds this step's place, if one does (#1633): a step in the hub she is in keeps her there.
    pub fn hub(self) -> Option<Hub> {
        use Step::*;
        match self {
            Kitchen | Barn | Caves | Cook | Light | Sow | Study | Build | Feed => Some(Hub::Isle),
            See(w) => w.is_place().then_some(Hub::Isle),
            Play | Harvest(_) | Plant => None,
        }
    }

    /// A chore (tiers 2 and 3): collecting or starting a loop. Meeting a place and playing are not.
    pub fn is_chore(self) -> bool {
        !matches!(self, Step::Play | Step::See(_))
    }

    /// The step's kind, whatever pot it names: what "skipped twice today" counts. Each `See` has its own (#1689); 1 is retired.
    pub fn kind(self) -> u8 {
        use Step::*;
        match self {
            Play => 0, See(w) => 13 + w as u8, Kitchen => 2, Harvest(_) => 3, Plant => 4, Feed => 5, Barn => 6, Caves => 7, Cook => 8, Light => 9, Sow => 10, Study => 11, Build => 12,
        }
    }
}

/// A screen that holds several places (#1633): from inside it, the big button prefers a step in the same hub.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hub {
    /// The Isle: the rooms of the house and the outdoor places.
    Isle,
}

/// Chore steps in a row before the big button plays (#1633).
pub const CHORE_LIMIT: u32 = 3;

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

    /// A free burner and a `cook_dish` the pantry and the amber can pay for (#1614).
    fn can_cook(&self) -> bool {
        let level = self.progress.level();
        wake::woken(self, Wake::House) && level >= kitchen::wakes() && self.kitchen.free(level).is_some() && self.cook_dish().is_some()
    }

    /// An animal living in the built Barn has a dark lantern and there is sun to light it (#1614).
    fn can_light(&self) -> bool {
        self.built_barn().is_some_and(|b| b.first_dark(self.progress.level()).is_some()) && self.garden.mana[garden::SUN as usize] >= barn::LIGHT_COST
    }

    /// An awake empty nook can be planted now (#1614).
    fn can_sow(&self) -> bool {
        wake::woken(self, Wake::Caves) && self.caves_built()
            && (0..caves::NOOKS).any(|i| self.caves.can_plant(i, &self.garden, self.progress.level(), &self.satchel.unlocked))
    }

    /// The dish the Cook step names: her dish wish if she can pay for it, else the first two-or-more dish she can, else
    /// the first snack she can (#1633, #1665).
    pub fn cook_dish(&self) -> Option<Dish> {
        let pay = |d: &Dish| Kitchen::can_pay(*d, &self.garden, &self.barn);
        self.dish_want.filter(pay)
            .or_else(|| Dish::NAMED.into_iter().find(|d| d.ingredients().len() > 1 && pay(d)))
            .or_else(|| Dish::NAMED.into_iter().find(pay))
    }

    /// The seed the Plant step names, and the tray opens with: the tray's lead if it can go in now, else her crop wish, else
    /// the first that can (#1633, #1690).
    pub fn plant_seed(&self) -> Option<Species> {
        let g = &self.garden;
        let ok = |s: &Species| !s.grows_in_caves() && g.mana[garden::GREEN as usize] >= s.rarity().pour();
        let wished = self.tray_lead().into_iter().chain(self.want).find(|s| g.seeds.contains(s) && ok(s));
        wished.or_else(|| g.seeds.iter().copied().find(ok)).filter(|_| wake::woken(self, Wake::Garden) && g.free_pot().is_some())
    }

    /// A study she can start in an idle tube now (#1614).
    fn startable(&self, s: Study) -> bool {
        wake::woken(self, Wake::Study) && (0..research::TUBES).any(|i| self.research.why_not(i, s, &self.garden, self.progress.level()).is_none())
    }

    /// The startable study a place she lacks needs: what she is chasing (#1633).
    pub fn place_study(&self) -> Option<Study> {
        [Study::BarnPlans, Study::CavesMap, Study::RecordRoom, Study::PatternBook].into_iter().find(|&s| self.startable(s))
    }

    /// The study the Study step names: the one her next place needs, else the first she can start (#1633).
    pub fn study_to_start(&self) -> Option<Study> {
        self.place_study().or_else(|| Study::ALL.into_iter().find(|&s| self.startable(s)))
    }

    /// The learned, unbuilt place the Build step names: the first she can pay for in full (#1635).
    pub fn build_place(&self) -> Option<Study> {
        let r = &self.research;
        Study::ALL.into_iter().find(|&s| !s.cost().is_empty() && r.learned(s) && !r.built(s) && s.cost().iter().all(|&(c, n)| self.garden.mana[c as usize] >= n))
    }

    /// The step a tier offers, in tier order, before the chore limit and skipping take their turn. See `next_step`.
    fn tiers(&self) -> Vec<Step> {
        let g = &self.garden;
        let mut out = vec![];
        // MEET: a place she has not entered, never over the level-up card; the first not skipped wins (#1689)
        if self.news().is_empty() {
            out.extend(wake::to_meet(self).map(Step::See));
        }
        // UNSTICK: something finished is blocking its loop
        let level = self.progress.level();
        out.extend((self.kitchen_ready() && (self.kitchen.free(level).is_none() || !self.can_cook() || self.today.skipped(Step::Cook.kind()))).then_some(Step::Kitchen)); // a Cook collects it unless skipped (#1665, #1699)
        out.extend(g.ready_pot().filter(|_| wake::woken(self, Wake::Garden)).map(Step::Harvest));
        let table = wake::woken(self, Wake::Table) && g.energy < energy::FULL;
        out.extend((table && self.kitchen.dishes.iter().any(|&n| n > 0)).then_some(Step::Feed)); // a dish is finished; raw food is the kitchen's (#1665)
        out.extend(self.barn_ready().then_some(Step::Barn));
        out.extend(self.caves_ready().then_some(Step::Caves));
        // RESTART: what she is chasing first, then the fixed order (shortcut: fixed, not "idle longest"; upgrade if a playtest shows one loop starving)
        let (cook, plant) = (self.can_cook(), self.plant_seed().is_some());
        match self.wish() {
            Some(Want::Crop(_)) if plant && self.plant_seed() == self.want => out.push(Step::Plant),
            Some(Want::Dish(d)) if cook && self.cook_dish() == Some(d) => out.push(Step::Cook),
            _ => {}
        }
        out.extend(self.build_place().map(|_| Step::Build));
        out.extend(self.place_study().map(|_| Step::Study));
        out.extend(cook.then_some(Step::Cook));
        out.extend((table && !cook && !g.food.is_empty()).then_some(Step::Feed));
        out.extend(self.can_light().then_some(Step::Light));
        out.extend(plant.then_some(Step::Plant));
        out.extend(self.can_sow().then_some(Step::Sow));
        out.extend(Study::ALL.into_iter().any(|s| self.startable(s)).then_some(Step::Study));
        out
    }

    /// The one tiered next step (#1633): REST (no step while a spell runs: FocusDone keeps cast then break), MEET a place
    /// she has not entered, UNSTICK what is finished, RESTART an idle loop she can pay for in full, EARN (plain Play, named by
    /// `earn_colour`), else Play. `here` is the hub she is in (None on Main, Win and BreakOver): then only a step in that hub
    /// counts, else Play ("back to play"). After `CHORE_LIMIT` chores in a row, or a step kind skipped twice today, it plays.
    /// shortcut: no `now` parameter, nothing here is on a clock (every timer is focus minutes); the day is `today`'s.
    pub fn next_step(&self, here: Option<Hub>) -> Step {
        let chored = self.chores_in_row >= CHORE_LIMIT;
        self.tiers().into_iter()
            .filter(|s| !(chored && s.is_chore()) && !self.today.skipped(s.kind()))
            .find(|s| here.is_none() || s.hub() == here)
            .unwrap_or(Step::Play)
    }

    /// The colour a restart is short of when the big button plays for it (#1633, #1513): the neediest of the blocked ones.
    pub fn earn_colour(&self) -> Option<u8> {
        let (g, level) = (&self.garden, self.progress.level());
        let mut blocked = vec![];
        let free_burner = wake::woken(self, Wake::House) && level >= kitchen::wakes() && self.kitchen.free(level).is_some();
        if free_burner && Dish::NAMED.into_iter().any(|d| matches!(Kitchen::lacking(d, g, &self.barn), Some(kitchen::Lack::Amber(_)))) {
            blocked.push(garden::AMBER);
        }
        if wake::woken(self, Wake::Garden) && g.free_pot().is_some() && g.seeds.iter().any(|s| !s.grows_in_caves()) && self.plant_seed().is_none() {
            blocked.push(garden::GREEN);
        }
        if self.built_barn().is_some_and(|b| b.first_dark(level).is_some()) && g.mana[garden::SUN as usize] < barn::LIGHT_COST {
            blocked.push(garden::SUN);
        }
        if wake::woken(self, Wake::Caves) && self.caves_built() && (0..caves::NOOKS).any(|i| self.caves.could_plant(i, g, level, &self.satchel.unlocked)) && g.mana[garden::PURPLE as usize] < garden::POUR {
            blocked.push(garden::PURPLE);
        }
        let study = wake::woken(self, Wake::Study) && (0..research::TUBES).any(|i| Study::ALL.into_iter().any(|s| self.research.why_not(i, s, g, level) == Some(research::Lack::Mana)));
        if study {
            blocked.push(garden::SKY);
        }
        // a place she has learned but can't pay for names its first short colour, working or not (violet before the Caves) (#1635)
        let r = &self.research;
        let build = Study::ALL.into_iter().filter(|&s| r.learned(s) && !r.built(s)).find_map(|s| s.cost().iter().find(|&&(c, n)| g.mana[c as usize] < n).map(|&(c, _)| c));
        self.colours_by_need().into_iter().find(|c| blocked.contains(c)).or(build)
    }

    /// A chore step was taken from the big button (#1633): it counts toward `CHORE_LIMIT`.
    pub fn chore_taken(&mut self, step: Step) {
        if step.is_chore() {
            self.chores_in_row += 1;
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

    /// Win's big plate: `next_step`, but only once `WINS_BEFORE_PLACE` wins have passed since she visited a place (a new place to see waits for none).
    pub fn win_step(&self) -> Step {
        match self.next_step(None) {
            s @ Step::See(_) => s, // MEET skips the wait
            s if self.wins_since_place >= WINS_BEFORE_PLACE => s,
            _ => Step::Play,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::{Species, BLOOM_MIN};

    /// A ladder save past the House wake, level 8 (the kitchen at its level, a study desk), nothing else due.
    fn ladder() -> Save {
        let mut s = Save::fresh();
        s.woke = vec![Wake::Moon, Wake::Garden, Wake::House, Wake::Study];
        s.met = s.woke.clone();
        s.progress.xp = crate::xp::xp_for(8);
        s.told_news(); // the level-up card has been shown
        s
    }

    #[test]
    fn a_cook_step_needs_a_free_burner_a_dish_she_can_pay_for_and_amber() {
        let mut s = ladder();
        assert_eq!(s.next_step(None), Step::Play, "nothing in the pantry");
        s.garden.food.push(Species::Kale);
        s.garden.food.push(Species::Corn);
        assert_eq!(s.next_step(None), Step::Play, "no amber for the fire");
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        assert_eq!(s.next_step(None), Step::Cook);
        s.kitchen.burners.iter_mut().for_each(|b| b.dish = Some(Dish::ALL[0]));
        assert_eq!(s.next_step(None), Step::Play, "every burner is busy");
    }

    #[test]
    fn the_start_steps_wait_until_they_can_be_paid_and_come_after_the_finishing_ones() {
        let mut s = ladder();
        s.research.grant(Study::BarnPlans);
        s.research.grant(Study::CavesMap);
        s.woke.push(Wake::Caves);
        s.met.push(Wake::Caves);
        s.garden.mana[garden::SKY as usize] = research::COST;
        assert_eq!(s.next_step(None), Step::Study);
        s.garden.mana[garden::SKY as usize] = 0;
        s.garden.mana[garden::SUN as usize] = barn::LIGHT_COST;
        s.research.built.push(Study::BarnPlans);
        s.progress.xp = crate::xp::xp_for(Animal::Hen.arrives());
        assert_eq!(s.next_step(None), Step::Light, "the hen's lantern is dark");
        s.satchel.unlocked = [true; crate::satchel::ITEMS];
        s.research.built.push(Study::CavesMap);
        s.garden.mana[garden::PURPLE as usize] = garden::POUR;
        s.barn.stalls[Animal::Hen as usize].lit = 1;
        assert_eq!(s.next_step(None), Step::Sow, "the lantern is lit; sowing comes before studying");
        s.garden.mana[garden::PURPLE as usize] = 0;
        s.garden.mana[garden::SKY as usize] = research::COST;
        assert_eq!(s.next_step(None), Step::Study, "violet short; the study her next place needs");
        s.barn.stalls[Animal::Hen as usize].basket = 1;
        assert_eq!(s.next_step(None), Step::Barn, "a finishing step first");
    }

    #[test]
    fn a_place_that_just_woke_is_seen_once_first_of_all() {
        let mut s = ladder();
        s.met = vec![Wake::Study];
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        assert_eq!(s.next_step(None), Step::See(Wake::House), "above a ready harvest");
        s.wins_since_place = 0;
        assert_eq!(s.win_step(), Step::See(Wake::House), "Win doesn't wait for three wins");
        wake::meet(&mut s, Wake::House);
        assert_eq!(s.next_step(None), Step::Harvest(0));
        assert!(Save::new().met.is_empty() && wake::to_meet(&Save::new()).next().is_none(), "an old save has nothing to meet");
    }

    #[test]
    fn met_places_are_stored_and_an_old_save_loads_without_them() {
        let mut s = ladder();
        s.met = vec![Wake::House];
        assert_eq!(Save::from_json(&s.to_json()).unwrap().met, vec![Wake::House]);
        let mut v: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        v.as_object_mut().unwrap().remove("met");
        let old = v.to_string();
        assert_eq!(Save::from_json(&old).unwrap().met, s.woke, "an old save has met what it woke");
    }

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
    fn a_just_woken_study_is_seen_first_and_only_by_entering_it() {
        let mut s = ladder();
        s.met = vec![Wake::House];
        assert_eq!(s.next_step(None), Step::See(Wake::Study));
        assert_eq!(s.next_step(Some(Hub::Isle)), Step::See(Wake::Study), "it is a room in the Isle hub");
        wake::meet(&mut s, Wake::Study);
        assert_eq!(s.next_step(None), Step::Play);
    }

    const T0: u64 = 19_675 * 86_400;

    #[test]
    fn the_journeys_are_seen_once_charms_woke_and_the_not_now_week_has_passed() {
        let mut s = ladder();
        s.woke.push(Wake::Charms);
        s.met = vec![Wake::House, Wake::Study];
        assert_eq!(s.next_step(None), Step::See(Wake::Charms));
        assert_eq!(s.next_step(Some(Hub::Isle)), Step::Play, "the Charms page is no part of the Isle");
        s.today.tick(T0 + 10 * 86_400, 0, false);
        let day = s.today.day().unwrap();
        s.body_charms.rest_offers(day);
        assert_eq!(s.next_step(None), Step::Play, "resting");
        s.today.tick(T0 + 18 * 86_400, 0, false);
        assert_eq!(s.next_step(None), Step::See(Wake::Charms));
        wake::meet(&mut s, Wake::Charms);
        assert_eq!(s.next_step(None), Step::Play);
    }

    #[test]
    fn skipping_one_see_twice_leaves_the_next_places_meet() {
        let mut s = ladder();
        s.met = vec![Wake::House];
        s.woke.push(Wake::Charms);
        for _ in 0..2 {
            s.today.skip(Step::See(Wake::Charms).kind());
        }
        assert_eq!(s.next_step(None), Step::See(Wake::Study));
    }

    #[test]
    fn skipping_one_places_meet_twice_leaves_the_next_place_and_the_journeys() {
        let mut s = ladder();
        s.met = vec![Wake::House];
        s.woke.extend([Wake::Cart, Wake::Charms]);
        for _ in 0..2 {
            s.today.skip(Step::See(Wake::Study).kind());
        }
        assert_eq!(s.next_step(None), Step::See(Wake::Cart));
        wake::meet(&mut s, Wake::Cart);
        assert_eq!(s.next_step(None), Step::See(Wake::Charms), "the journeys behind a skipped place");
    }

    #[test]
    fn a_meet_waits_while_the_level_up_card_is_due() {
        let mut s = ladder();
        s.met = vec![Wake::House];
        s.told = 1;
        assert!(!s.news().is_empty());
        assert_eq!(s.next_step(None), Step::Play);
        s.told_news();
        assert_eq!(s.next_step(None), Step::See(Wake::Study));
    }

    #[test]
    fn three_chores_in_a_row_play_until_a_win_or_a_spell_resets_them() {
        let mut s = ladder();
        s.garden.food.push(Species::Kale);
        s.garden.food.push(Species::Corn);
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        assert_eq!(s.next_step(None), Step::Cook);
        (0..CHORE_LIMIT).for_each(|_| s.chore_taken(Step::Cook));
        assert_eq!(s.next_step(None), Step::Play);
        s.chores_in_row = 0;
        assert_eq!(s.next_step(None), Step::Cook);
        s.chore_taken(Step::See(Wake::House));
        assert_eq!(s.chores_in_row, 0, "a meet is no chore");
    }

    #[test]
    fn a_step_kind_skipped_twice_in_a_day_drops_below_play_until_the_day_rolls() {
        let mut s = ladder();
        s.garden.food.push(Species::Kale);
        s.garden.food.push(Species::Corn);
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        s.today.tick(T0, 0, false);
        s.today.skip(Step::Cook.kind());
        assert_eq!(s.next_step(None), Step::Cook);
        s.today.skip(Step::Cook.kind());
        assert_eq!(s.next_step(None), Step::Play);
        s.today.tick(T0 + 86_400, 0, false);
        assert_eq!(s.next_step(None), Step::Cook);
    }

    #[test]
    fn the_plate_and_the_tray_lead_with_one_seed() {
        let mut s = ladder();
        s.garden.mana[garden::GREEN as usize] = garden::POUR * 4;
        s.garden.seeds = vec![Species::Moonflower, Species::Pumpkin];
        s.garden.pots = vec![None];
        s.want = Some(Species::Moonflower);
        s.dish_want = Dish::NAMED.into_iter().find(|d| d.ingredients().contains(&kitchen::Ingredient::Plant(Species::Pumpkin)));
        assert!(s.dish_want.is_some());
        assert_eq!(s.tray_lead(), Some(Species::Pumpkin));
        assert_eq!(s.plant_seed(), s.tray_lead());
    }

    #[test]
    fn restart_leads_with_what_she_is_chasing_then_the_fixed_order() {
        let mut s = ladder();
        s.garden.food.push(Species::Kale);
        s.garden.food.push(Species::Corn);
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        s.garden.mana[garden::GREEN as usize] = garden::POUR * 4;
        s.garden.seeds = vec![Species::Daisy, Species::Kale];
        s.garden.pots = vec![None];
        s.want = Some(Species::Kale);
        s.dish_want = None;
        assert_eq!(s.next_step(None), Step::Plant, "her crop wish before the fixed Cook");
        assert_eq!(s.plant_seed(), Some(Species::Kale));
        s.want = Some(Species::Daisy);
        s.dish_want = Dish::NAMED.into_iter().find(|&d| Kitchen::can_pay(d, &s.garden, &s.barn));
        assert!(s.dish_want.is_some());
        assert_eq!(s.next_step(None), Step::Cook, "her dish wish");
        s.dish_want = None;
        s.want = None;
        assert_eq!(s.next_step(None), Step::Cook, "else Cook before Plant");
    }

    #[test]
    fn a_restart_she_cannot_pay_for_never_shows_and_earn_names_the_blocked_colour() {
        let mut s = ladder();
        s.woke.retain(|&w| w != Wake::Study);
        s.garden.food.push(Species::Kale);
        s.garden.food.push(Species::Corn);
        assert_eq!(s.next_step(None), Step::Play);
        assert_eq!(s.earn_colour(), Some(garden::AMBER), "the fire is short of amber");
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        assert_eq!(s.earn_colour(), None, "nothing is blocked once it can be paid");
        s.garden.food.clear();
        assert_eq!(s.earn_colour(), None, "no ingredient: mana is not what is missing");
    }

    #[test]
    fn inside_a_hub_the_button_stays_in_the_hub_else_goes_back_to_play() {
        let mut s = ladder();
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        assert_eq!(s.next_step(None), Step::Harvest(0));
        assert_eq!(s.next_step(Some(Hub::Isle)), Step::Play, "the Garden is not in the Isle hub");
        s.garden.food.push(Species::Kale);
        s.garden.food.push(Species::Corn);
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        assert_eq!(s.next_step(Some(Hub::Isle)), Step::Cook);
    }

    #[test]
    fn raw_food_goes_to_the_kitchen_before_the_snack_bowl() {
        let mut s = ladder();
        s.woke.push(Wake::Table);
        s.met.push(Wake::Table);
        s.garden.food.push(Species::Kale);
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(1);
        s.garden.energy = 0;
        assert_eq!(s.next_step(None), Step::Cook, "kale is the kitchen's");
        s.garden.food.push(Species::Corn);
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(2);
        assert_eq!((s.next_step(None), s.cook_dish()), (Step::Cook, Some(Dish::GardenFritters)), "a two-ingredient dish before the snack");
        s.kitchen.dishes[0] = 1;
        assert_eq!(s.next_step(None), Step::Feed, "a dish held is finished");
        s.kitchen.dishes[0] = 0;
        s.kitchen.burners.iter_mut().for_each(|b| b.dish = Some(Dish::ALL[0]));
        assert_eq!(s.next_step(None), Step::Feed, "no free burner: the pantry is snacks");
    }

    #[test]
    fn a_ready_dish_with_a_free_burner_unsticks_unless_a_cook_collects_it() {
        let mut s = ladder();
        s.woke.push(Wake::Table);
        s.met.push(Wake::Table);
        s.garden.food.push(Species::Kale);
        s.garden.energy = 0;
        s.kitchen.burners[0].dish = Some(Dish::ALL[0]);
        s.kitchen.burners[0].done_min = 999;
        assert!(s.kitchen.free(s.progress.level()).is_some());
        assert_eq!(s.next_step(None), Step::Kitchen, "nothing cookable: the ready dish, not raw kale");
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(1);
        assert_eq!(s.next_step(None), Step::Cook, "the Cook collects it");
        s.today.tick(T0, 0, false);
        s.today.skip(Step::Cook.kind());
        s.today.skip(Step::Cook.kind());
        assert_eq!(s.next_step(None), Step::Kitchen, "Cook is skipped today: no Cook will collect it (#1699)");
    }

    #[test]
    fn kale_alone_names_amber_until_the_fire_is_paid() {
        let mut s = ladder();
        s.woke.retain(|&w| w != Wake::Study);
        s.garden.food.push(Species::Kale);
        assert_eq!(s.earn_colour(), Some(garden::AMBER), "one ingredient and no amber");
        s.garden.mana[garden::AMBER as usize] = kitchen::fire_cost(1);
        assert_eq!(s.next_step(None), Step::Cook);
    }

    #[test]
    fn a_learned_place_she_can_pay_for_is_a_build_step_even_with_every_study_learned() {
        let mut s = ladder();
        s.research.learned = Study::ALL.to_vec();
        s.research.built.push(Study::BarnPlans);
        s.barn.stalls[Animal::Hen as usize].lit = 1;
        s.garden.mana[garden::PURPLE as usize] = 5;
        assert_eq!(s.next_step(None), Step::Play);
        assert_eq!(s.earn_colour(), Some(garden::PURPLE), "play for violet: the caves aren't built, so violet isn't a working colour yet");
        s.garden.mana[garden::PURPLE as usize] = 6;
        assert_eq!((s.next_step(None), s.build_place()), (Step::Build, Some(Study::CavesMap)));
        s.research.build(Study::CavesMap, &mut s.garden).unwrap();
        assert_eq!(s.build_place(), None);
    }

    #[test]
    fn a_fresh_save_plays() {
        assert_eq!(Save::new().next_step(None), Step::Play);
    }

    #[test]
    fn the_kitchen_beats_the_garden_beats_feeding_beats_collecting() {
        let mut s = Save::new();
        s.progress.reached = 200;
        s.barn.stalls[Animal::Hen as usize].basket = 1;
        assert_eq!(s.next_step(None), Step::Play, "the Barn isn't built");
        s.research.grant(Study::BarnPlans);
        assert_eq!(s.next_step(None), Step::Barn);
        s.kitchen.dishes[0] = 1;
        assert_eq!(s.next_step(None), Step::Feed, "a dish waiting unsticks");
        s.garden.seeds.push(Species::Daisy);
        s.garden.mana[garden::GREEN as usize] = garden::POUR;
        s.garden.pots = vec![None];
        assert_eq!(s.next_step(None), Step::Feed, "she is fed before the seed goes in");
        s.kitchen.dishes[0] = 0;
        assert_eq!(s.next_step(None), Step::Barn, "collecting unsticks before a restart");
        s.barn.stalls[Animal::Hen as usize].basket = 0;
        assert_eq!(s.next_step(None), Step::Plant);
        s.garden.pots = vec![Some(Bud::Plant(Species::Daisy))];
        s.garden.blooms.push(crate::bloom::Bloom { pot: 0, shimmer: false, new: false, seen: false });
        assert_eq!(s.next_step(None), Step::Harvest(0));
        s.kitchen.burners[0].dish = Some(kitchen::Dish::ALL[0]);
        s.kitchen.burners[0].done_min = 999;
        assert_eq!(s.next_step(None), Step::Kitchen, "a burner is free but nothing to cook: the ready dish still unsticks");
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
        assert_eq!(s.next_step(None), Step::Play);
        s.woke = vec![Wake::Garden];
        assert_eq!(s.next_step(None), Step::Harvest(0));
        s.garden.blooms.clear();
        assert_eq!(s.next_step(None), Step::Play, "food waits for the House wake");
        s.woke.push(Wake::House);
        assert_eq!(s.next_step(None), Step::See(Wake::House), "the new room is seen first");
        s.met.push(Wake::House);
        assert_eq!(s.next_step(None), Step::Play, "the tea table waits for its own wake (the first dish)");
        s.woke.push(Wake::Table);
        s.met.push(Wake::Table);
        assert_eq!(s.next_step(None), Step::Feed);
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
