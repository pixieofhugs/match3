//! Wants (#14, PRODUCT.md section 4): Bumbleina wishes for one plant at a time. The wish waits forever, through days and
//! restarts; giving her that harvested food grants it for a bonus, and she picks a new wish from what can grow now.
//! Plants keep their natural colours (PRODUCT.md section 5), so a want names a species, not a colour.
use crate::garden::{pick, Species};
use crate::Save;

/// Moves granting a want pays: more than the day's-first bonus (+10), less than a return (+20).
pub const WANT_MOVES: u32 = 15;

impl Save {
    /// Gives Bumbleina one `food` she wished for: pays `WANT_MOVES`, uses up the food and picks her next want.
    /// None, and nothing changes, if `food` isn't her want or there's none to give.
    pub fn grant(&mut self, food: Species) -> Option<u32> {
        let at = self.garden.food.iter().position(|&f| f == food).filter(|_| self.want == Some(food))?;
        self.garden.food.remove(at);
        self.bank.credit(WANT_MOVES);
        let roll = self.rewards.next();
        self.want = Some(self.next_want(roll));
        Some(WANT_MOVES)
    }

    /// A new want, drawn by `roll`: any species open at the player level, never the one just wished for while another is.
    pub(crate) fn next_want(&self, roll: u64) -> Species {
        let level = self.progress.level();
        let pool: Vec<(Species, u64)> = Species::ALL.into_iter().filter(|&s| crate::xp::seed_open(s, level) && Some(s) != self.want).map(|s| (s, 1)).collect();
        pick(roll, &pool).or(self.want).unwrap_or(Species::Kale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::DEFAULT_PRESET;

    const T0: u64 = 1_700_000_000;

    #[test]
    fn a_new_save_wants_something_it_can_grow() {
        let s = Save::new();
        assert!(s.want.is_some_and(|w| crate::xp::seed_open(w, 1)));
    }

    #[test]
    fn a_want_survives_a_day_roll_and_a_restart() {
        let mut s = Save::new();
        s.want = Some(Species::Peach);
        // a session a day later settles, then the app restarts
        let later = T0 + 86_400;
        s.begin(later, DEFAULT_PRESET);
        s.focus.as_mut().unwrap().recalc(later + 25 * 60, &mut s.bank, &[]);
        s.settle(later + 25 * 60, 0);
        s.rewards.touch(later + 30 * 86_400);
        let back = Save::from_json(&s.to_json()).unwrap();
        assert_eq!(back.want, Some(Species::Peach));
    }

    #[test]
    fn old_saves_load_with_a_want() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5}}").unwrap();
        assert!(s.want.is_some());
    }

    #[test]
    fn granting_the_match_pays_and_clears() {
        let mut s = Save::new();
        s.want = Some(Species::Corn);
        s.garden.food = vec![Species::Kale, Species::Corn, Species::Corn];
        assert_eq!(s.grant(Species::Corn), Some(WANT_MOVES));
        assert_eq!((s.bank.moves, s.garden.food.clone()), (WANT_MOVES, vec![Species::Kale, Species::Corn]));
        assert!(s.want.is_some_and(|w| w != Species::Corn), "a new, different want");
    }

    #[test]
    fn a_non_match_does_nothing() {
        let mut s = Save::new();
        s.want = Some(Species::Corn);
        s.garden.food = vec![Species::Kale];
        let before = s.clone();
        assert_eq!(s.grant(Species::Kale), None, "not her want");
        assert_eq!(s.grant(Species::Corn), None, "her want, but no corn harvested");
        assert_eq!(s, before);
    }

    #[test]
    fn new_wants_come_only_from_unlocked_species() {
        for xp in [0, 200, 2_000, 100_000] {
            let mut s = Save::new();
            s.progress.xp = xp;
            let level = s.progress.level();
            for roll in 0..300 {
                let w = s.next_want(roll);
                assert!(crate::xp::seed_open(w, level), "{w:?} at level {level}");
                s.want = Some(w);
            }
        }
    }
}
