//! Research (#577): sky mana starts a study in a test tube, paid focus minutes finish it (the one clock, #443).
//! A study makes one blueprint, learned once: the barn plans first, then any animal home or place (#1545). Building an
//! animal home is the Barn's (#448); a place is built here, for its `Study::cost` in mana.
use crate::barn::Animal;
use crate::garden::{Category, Garden, AMBER, GREEN, PURPLE, ROSE, SKY, SUN};
use serde::{Deserialize, Serialize};

/// Sky mana a study costs to start (#1548), and the focus minutes a blueprint takes.
pub const COST: u32 = 10;
pub const STUDY_MIN: u32 = 50;
/// Tubes: one at first, the second at this player level.
pub const TUBES: usize = 2;
pub const SECOND_TUBE_LEVEL: u32 = 5;

/// A blueprint to study: an animal's home, or a place (the barn, the caves, the wardrobe, the record room).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Study {
    Coop,
    Stall,
    Hive,
    CloudPen,
    BarnPlans,
    CavesMap,
    PatternBook,
    RecordRoom,
}

impl Study {
    pub const ALL: [Study; 8] =
        [Study::Coop, Study::Stall, Study::Hive, Study::CloudPen, Study::BarnPlans, Study::CavesMap, Study::PatternBook, Study::RecordRoom];

    /// The animal whose home it draws; None for a place.
    pub fn animal(self) -> Option<Animal> {
        match self {
            Study::Coop => Some(Animal::Hen),
            Study::Stall => Some(Animal::Cow),
            Study::Hive => Some(Animal::Bees),
            Study::CloudPen => Some(Animal::Sheep),
            _ => None,
        }
    }

    /// What building a place costs once it is learned, as (mana colour, count) (#1545, Molly 2026-12-17). Empty for an
    /// animal home: the Barn's `Animal::needs` build those.
    pub fn cost(self) -> &'static [(u8, u32)] {
        match self {
            Study::BarnPlans => &[(SUN, 6), (GREEN, 3)],
            Study::CavesMap => &[(PURPLE, 6)],
            Study::PatternBook => &[(ROSE, 6), (AMBER, 4)],
            Study::RecordRoom => &[(AMBER, 6), (ROSE, 4)],
            _ => &[],
        }
    }
}

/// One test tube: the study running in it and the focus minutes done. Stopping early keeps them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Tube {
    pub study: Option<Study>,
    pub done_min: u32,
}

/// Why a study can't start.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lack {
    Asleep,
    Busy,
    Learned,
    Running,
    /// The barn plans come first: nothing else opens until they are learned.
    Plans,
    /// No flowers can be grown yet, so the hive couldn't be built.
    Flowers,
    Mana,
    /// Building a place: its blueprint isn't learned, or it is an animal home (the Barn builds those).
    Blueprint,
    Built,
}

/// The test tubes and the learned blueprints. Old saves have none.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Research {
    #[serde(deserialize_with = "crate::lenient")]
    pub tubes: [Tube; TUBES],
    pub learned: Vec<Study>,
    /// The places built from their blueprints (#1545). A save from before the field gets its old places in `Save::from_json`.
    pub built: Vec<Study>,
    /// The last study to finish that the desk hasn't drawn whole yet, so an app restart keeps its done step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh: Option<Study>,
}

impl Research {
    /// Whether tube `i` is awake at `level`.
    pub fn awake(i: usize, level: u32) -> bool {
        i == 0 || level >= SECOND_TUBE_LEVEL
    }

    /// Why `s` can't be studied yet: the barn plans aren't learned, or (the hive) no flowers can be grown at `level` to build it.
    pub fn locked(&self, s: Study, level: u32) -> Option<Lack> {
        if s != Study::BarnPlans && !self.learned(Study::BarnPlans) {
            Some(Lack::Plans)
        } else if s == Study::Hive && !Category::Flowers.unlocked(level) {
            Some(Lack::Flowers)
        } else {
            None
        }
    }

    /// Why `start` would refuse (nothing spent), or None when it would work.
    pub fn why_not(&self, i: usize, s: Study, g: &Garden, level: u32) -> Option<Lack> {
        if !Self::awake(i, level) {
            Some(Lack::Asleep)
        } else if self.tubes[i].study.is_some() {
            Some(Lack::Busy)
        } else if self.learned.contains(&s) {
            Some(Lack::Learned)
        } else if self.tubes.iter().any(|t| t.study == Some(s)) {
            Some(Lack::Running)
        } else if let Some(l) = self.locked(s, level) {
            Some(l)
        } else {
            (g.mana[SKY as usize] < COST).then_some(Lack::Mana)
        }
    }

    /// Pours sky into tube `i` to study `s`: costs `COST`. Refused, nothing spent, if the tube sleeps or is busy,
    /// the blueprint is learned or already running in the other tube, it is `locked`,
    /// or the sky is short.
    pub fn start(&mut self, i: usize, s: Study, g: &mut Garden, level: u32) -> Result<(), Lack> {
        if let Some(l) = self.why_not(i, s, g, level) {
            return Err(l);
        }
        g.mana[SKY as usize] -= COST;
        self.tubes[i] = Tube { study: Some(s), done_min: 0 };
        Ok(())
    }

    /// A settled session's paid minutes: every running tube studies; a finished one learns its blueprint and empties.
    /// Returns how many finished.
    pub fn credit(&mut self, min: u32) -> usize {
        let mut done = 0;
        for t in self.tubes.iter_mut() {
            let Some(s) = t.study else { continue };
            t.done_min = t.done_min.saturating_add(min);
            if t.done_min >= STUDY_MIN {
                *t = Tube::default();
                done += 1;
                if !self.learned.contains(&s) {
                    self.learned.push(s);
                }
                self.fresh = Some(s);
            }
        }
        done
    }

    /// A finished study's attuned bonus (#449): one more blueprint, the first open one neither learned nor running; with none
    /// left, half a study's minutes on the other tube. False when there was nothing to give.
    pub fn bonus(&mut self) -> bool {
        let running = |r: &Research, s: Study| r.tubes.iter().any(|t| t.study == Some(s));
        if let Some(s) = Study::ALL.into_iter().find(|&s| !self.learned(s) && !running(self, s) && self.locked(s, u32::MAX) != Some(Lack::Plans)) {
            self.learned.push(s);
            return true;
        }
        let busy = self.tubes.iter().any(|t| t.study.is_some());
        if busy {
            self.credit(STUDY_MIN / 2);
        }
        busy
    }

    /// The Barn's hook (#448): whether `s`'s home can be built.
    pub fn learned(&self, s: Study) -> bool {
        self.learned.contains(&s)
    }

    /// Whether the place `s` is built (`build`).
    pub fn built(&self, s: Study) -> bool {
        self.built.contains(&s)
    }

    /// Builds the learned place `s`, paying its `Study::cost` from `g`. Nothing is spent when it isn't a learned place,
    /// is built already, or the mana is short.
    pub fn build(&mut self, s: Study, g: &mut Garden) -> Result<(), Lack> {
        if s.cost().is_empty() || !self.learned(s) {
            return Err(Lack::Blueprint);
        }
        if self.built(s) {
            return Err(Lack::Built);
        }
        if s.cost().iter().any(|&(c, n)| g.mana[c as usize] < n) {
            return Err(Lack::Mana);
        }
        s.cost().iter().for_each(|&(c, n)| g.mana[c as usize] -= n);
        self.built.push(s);
        Ok(())
    }

    /// Learns and builds `s` with nothing spent: an old save's place (`Save::from_json`), a test or a shot.
    pub fn grant(&mut self, s: Study) {
        for v in [&mut self.learned, &mut self.built] {
            if !v.contains(&s) {
                v.push(s);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Save;

    /// Past the barn plans, so every other study is open.
    fn planned() -> Research {
        Research { learned: vec![Study::BarnPlans], ..Default::default() }
    }

    fn rich() -> Garden {
        let mut g = Garden::default();
        g.mana[SKY as usize] = 20;
        g
    }

    #[test]
    fn starting_costs_six_sky_and_fails_without_it() {
        let (mut r, mut g) = (planned(), Garden::default());
        assert_eq!(r.start(0, Study::Coop, &mut g, 3), Err(Lack::Mana));
        assert_eq!(r.tubes[0].study, None);
        g.mana[SKY as usize] = COST + 1;
        assert_eq!(r.start(0, Study::Coop, &mut g, 3), Ok(()));
        assert_eq!((g.mana[SKY as usize], r.tubes[0].study), (1, Some(Study::Coop)));
    }

    #[test]
    fn minutes_finish_a_study_and_it_is_learned_once() {
        let (mut r, mut g) = (planned(), rich());
        r.start(0, Study::Stall, &mut g, 4).unwrap();
        r.credit(STUDY_MIN - 1);
        assert!(!r.learned(Study::Stall) && r.tubes[0].done_min == STUDY_MIN - 1, "early stops keep minutes");
        assert_eq!(r.fresh, None);
        r.credit(1);
        assert!(r.learned(Study::Stall) && r.tubes[0] == Tube::default());
        assert_eq!(r.fresh, Some(Study::Stall));
        assert_eq!(r.start(0, Study::Stall, &mut g, 4), Err(Lack::Learned));
        r.credit(500);
        assert_eq!(r.learned, [Study::BarnPlans, Study::Stall]);
        assert_eq!(g.mana[SKY as usize], 20 - COST);
    }

    #[test]
    fn order_is_free_and_a_study_runs_in_one_tube() {
        let (mut r, mut g) = (planned(), rich());
        r.start(0, Study::CloudPen, &mut g, 6).unwrap();
        assert_eq!(r.start(1, Study::CloudPen, &mut g, 6), Err(Lack::Running));
        assert_eq!(r.start(0, Study::Coop, &mut g, 6), Err(Lack::Busy));
        r.start(1, Study::Stall, &mut g, 6).unwrap();
        r.credit(STUDY_MIN);
        assert_eq!(r.learned, [Study::BarnPlans, Study::CloudPen, Study::Stall]);
    }

    #[test]
    fn the_second_tube_wakes_at_level_five() {
        let (mut r, mut g) = (planned(), rich());
        assert_eq!(r.start(1, Study::Coop, &mut g, SECOND_TUBE_LEVEL - 1), Err(Lack::Asleep));
        assert_eq!(g.mana[SKY as usize], 20, "nothing spent");
        assert_eq!(r.start(1, Study::Coop, &mut g, SECOND_TUBE_LEVEL), Ok(()));
    }

    #[test]
    fn the_barn_plans_come_first_then_any_study_at_any_level_and_the_hive_waits_for_flowers() {
        let (mut r, mut g) = (Research::default(), rich());
        for s in Study::ALL.into_iter().filter(|&s| s != Study::BarnPlans) {
            assert_eq!(r.start(0, s, &mut g, 99), Err(Lack::Plans), "{s:?}");
        }
        assert_eq!(g.mana[SKY as usize], 20, "nothing spent");
        r.learned.push(Study::BarnPlans);
        assert_eq!(r.start(0, Study::Hive, &mut g, 99), Err(Lack::Flowers), "no flowers can be grown yet");
        assert_eq!(r.start(0, Study::Stall, &mut g, 1), Ok(()), "no level gate");
        r.tubes[0] = Tube::default();
        assert_eq!(r.start(0, Study::CavesMap, &mut g, 1), Ok(()));
    }

    #[test]
    fn a_learned_place_is_built_once_for_its_mana() {
        let (mut r, mut g) = (Research::default(), Garden::default());
        assert_eq!(r.build(Study::BarnPlans, &mut g), Err(Lack::Blueprint));
        r.learned = vec![Study::BarnPlans, Study::Coop];
        assert_eq!(r.build(Study::Coop, &mut g), Err(Lack::Blueprint), "an animal home is the Barn's");
        g.mana[SUN as usize] = 6;
        assert_eq!(r.build(Study::BarnPlans, &mut g), Err(Lack::Mana), "no mint");
        g.mana[GREEN as usize] = 4;
        assert_eq!(r.build(Study::BarnPlans, &mut g), Ok(()));
        assert!(r.built(Study::BarnPlans) && g.mana[SUN as usize] == 0 && g.mana[GREEN as usize] == 1);
        assert_eq!(r.build(Study::BarnPlans, &mut g), Err(Lack::Built));
        assert!(Study::ALL.iter().all(|s| s.animal().is_some() == s.cost().is_empty()), "every place has a cost");
    }

    #[test]
    fn old_saves_load_with_an_empty_study_and_new_ones_round_trip() {
        let old = Save::from_json(r#"{"version":1,"bank":{"moves":1},"kitchen":{"dishes":[1]}}"#).unwrap();
        let rooms = vec![Study::PatternBook, Study::RecordRoom]; // an old save had every room awake (#1545)
        assert_eq!(old.research, Research { learned: rooms.clone(), built: rooms, ..Default::default() });
        let s = Save::from_json(r#"{"version":1,"bank":{"moves":1},"research":{"tubes":[{"study":"cloud_pen","done_min":9}],"learned":["coop"]}}"#).unwrap();
        assert_eq!((s.research.tubes[0].study, s.research.tubes[1], s.research.learned.clone()), (Some(Study::CloudPen), Tube::default(), vec![Study::Coop, Study::PatternBook, Study::RecordRoom]));
        assert_eq!(s.research.fresh, None, "a save from before the field has nothing unseen");
        let f = Save::from_json(r#"{"version":1,"bank":{"moves":1},"research":{"fresh":"hive"}}"#).unwrap();
        assert_eq!(f.research.fresh, Some(Study::Hive));
    }
}
