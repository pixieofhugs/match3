//! Research (#577): sky mana starts a study in a test tube, paid focus minutes finish it (the one clock, #443).
//! A study makes one animal-home blueprint; each is learned once, in any order. Building the home is the Barn's (#448).
use crate::barn::Animal;
use crate::garden::{Category, Garden, SKY};
use serde::{Deserialize, Serialize};

/// Sky mana a study costs to start, and the focus minutes a blueprint takes.
pub const COST: u32 = 5;
pub const STUDY_MIN: u32 = 50;
/// Tubes: one at first, the second at this player level.
pub const TUBES: usize = 2;
pub const SECOND_TUBE_LEVEL: u32 = 5;

/// A blueprint to study: an animal's home.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Study {
    Coop,
    Stall,
    Hive,
    CloudPen,
}

impl Study {
    pub const ALL: [Study; 4] = [Study::Coop, Study::Stall, Study::Hive, Study::CloudPen];

    /// The animal whose home it draws.
    pub fn animal(self) -> Animal {
        Animal::ALL[self as usize]
    }

    /// Why it can't be studied yet at `level`: its animal hasn't arrived, or (the hive) no flowers can be grown to build it.
    pub fn locked(self, level: u32) -> Option<Lack> {
        if level < self.animal().arrives() {
            Some(Lack::Level(self.animal().arrives()))
        } else if self == Study::Hive && !Category::Flowers.unlocked(level) {
            Some(Lack::Flowers)
        } else {
            None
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
    /// Its animal arrives at this level.
    Level(u32),
    /// No flowers can be grown yet, so the hive couldn't be built.
    Flowers,
    Mana,
}

/// The test tubes and the learned blueprints. Old saves have none.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Research {
    #[serde(deserialize_with = "crate::lenient")]
    pub tubes: [Tube; TUBES],
    pub learned: Vec<Study>,
    /// The last study to finish that the desk hasn't drawn whole yet, so an app restart keeps its done step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh: Option<Study>,
}

impl Research {
    /// Whether tube `i` is awake at `level`.
    pub fn awake(i: usize, level: u32) -> bool {
        i == 0 || level >= SECOND_TUBE_LEVEL
    }

    /// Pours sky into tube `i` to study `s`: costs `COST`. Refused, nothing spent, if the tube sleeps or is busy,
    /// the blueprint is learned or already running in the other tube, its animal or flowers aren't open (`Study::locked`),
    /// or the sky is short.
    pub fn start(&mut self, i: usize, s: Study, g: &mut Garden, level: u32) -> Result<(), Lack> {
        if !Self::awake(i, level) {
            return Err(Lack::Asleep);
        }
        if self.tubes[i].study.is_some() {
            return Err(Lack::Busy);
        }
        if self.learned.contains(&s) {
            return Err(Lack::Learned);
        }
        if self.tubes.iter().any(|t| t.study == Some(s)) {
            return Err(Lack::Running);
        }
        if let Some(l) = s.locked(level) {
            return Err(l);
        }
        if g.mana[SKY as usize] < COST {
            return Err(Lack::Mana);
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

    /// A finished study's attuned bonus (#449): one more blueprint, the first neither learned nor running; with none
    /// left, half a study's minutes on the other tube. False when there was nothing to give.
    pub fn bonus(&mut self) -> bool {
        let running = |r: &Research, s: Study| r.tubes.iter().any(|t| t.study == Some(s));
        if let Some(s) = Study::ALL.into_iter().find(|&s| !self.learned(s) && !running(self, s)) {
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Save;

    fn rich() -> Garden {
        let mut g = Garden::default();
        g.mana[SKY as usize] = 20;
        g
    }

    #[test]
    fn starting_costs_six_sky_and_fails_without_it() {
        let (mut r, mut g) = (Research::default(), Garden::default());
        assert_eq!(r.start(0, Study::Coop, &mut g, 3), Err(Lack::Mana));
        assert_eq!(r.tubes[0].study, None);
        g.mana[SKY as usize] = COST + 1;
        assert_eq!(r.start(0, Study::Coop, &mut g, 3), Ok(()));
        assert_eq!((g.mana[SKY as usize], r.tubes[0].study), (1, Some(Study::Coop)));
    }

    #[test]
    fn minutes_finish_a_study_and_it_is_learned_once() {
        let (mut r, mut g) = (Research::default(), rich());
        r.start(0, Study::Stall, &mut g, 4).unwrap();
        r.credit(STUDY_MIN - 1);
        assert!(!r.learned(Study::Stall) && r.tubes[0].done_min == STUDY_MIN - 1, "early stops keep minutes");
        assert_eq!(r.fresh, None);
        r.credit(1);
        assert!(r.learned(Study::Stall) && r.tubes[0] == Tube::default());
        assert_eq!(r.fresh, Some(Study::Stall));
        assert_eq!(r.start(0, Study::Stall, &mut g, 4), Err(Lack::Learned));
        r.credit(500);
        assert_eq!(r.learned, [Study::Stall]);
        assert_eq!(g.mana[SKY as usize], 20 - COST);
    }

    #[test]
    fn order_is_free_and_a_study_runs_in_one_tube() {
        let (mut r, mut g) = (Research::default(), rich());
        r.start(0, Study::CloudPen, &mut g, 6).unwrap();
        assert_eq!(r.start(1, Study::CloudPen, &mut g, 6), Err(Lack::Running));
        assert_eq!(r.start(0, Study::Coop, &mut g, 6), Err(Lack::Busy));
        r.start(1, Study::Stall, &mut g, 6).unwrap();
        r.credit(STUDY_MIN);
        assert_eq!(r.learned, [Study::CloudPen, Study::Stall]);
    }

    #[test]
    fn the_second_tube_wakes_at_level_five() {
        let (mut r, mut g) = (Research::default(), rich());
        assert_eq!(r.start(1, Study::Coop, &mut g, SECOND_TUBE_LEVEL - 1), Err(Lack::Asleep));
        assert_eq!(g.mana[SKY as usize], 20, "nothing spent");
        assert_eq!(r.start(1, Study::Coop, &mut g, SECOND_TUBE_LEVEL), Ok(()));
    }

    #[test]
    fn a_blueprint_waits_for_its_animal_and_the_hive_for_flowers() {
        let (mut r, mut g) = (Research::default(), rich());
        let cow = Animal::Cow.arrives();
        assert_eq!(r.start(0, Study::Stall, &mut g, cow - 1), Err(Lack::Level(cow)));
        assert_eq!(r.start(0, Study::Hive, &mut g, 99), Err(Lack::Flowers), "no flowers can be grown yet");
        assert_eq!(g.mana[SKY as usize], 20, "nothing spent");
        assert_eq!(r.start(0, Study::Stall, &mut g, cow), Ok(()));
    }

    #[test]
    fn old_saves_load_with_an_empty_study_and_new_ones_round_trip() {
        let old = Save::from_json(r#"{"version":1,"bank":{"moves":1},"kitchen":{"dishes":[1]}}"#).unwrap();
        assert_eq!(old.research, Research::default());
        let s = Save::from_json(r#"{"version":1,"bank":{"moves":1},"research":{"tubes":[{"study":"cloud_pen","done_min":9}],"learned":["coop"]}}"#).unwrap();
        assert_eq!((s.research.tubes[0].study, s.research.tubes[1], s.research.learned.clone()), (Some(Study::CloudPen), Tube::default(), vec![Study::Coop]));
        assert_eq!(s.research.fresh, None, "a save from before the field has nothing unseen");
        let f = Save::from_json(r#"{"version":1,"bank":{"moves":1},"research":{"fresh":"hive"}}"#).unwrap();
        assert_eq!(f.research.fresh, Some(Study::Hive));
    }
}
