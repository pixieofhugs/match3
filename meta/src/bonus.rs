//! Focus bonuses (PRODUCT.md section 6): the sealed roll, first of the day, first ever, and the return.
//! Pure like the rest of meta: time and the local UTC offset come in, the roll comes from a seed kept in `Rewards`.
use crate::focus::Session;
use crate::MoveBank;
use serde::{Deserialize, Serialize};

const DAY: u64 = 86_400;
/// Away this long (since the last launch) and the next full session pays the return bonus.
const AWAY_SECS: u64 = 3 * DAY;
const FIRST_OF_DAY: u32 = 10;
const RETURN: u32 = 20;
/// (moves, percent), summing to 100.
const TABLE: [(u32, u32); 4] = [(5, 40), (10, 35), (20, 20), (40, 5)];
/// The 15th roll without a +40 is a +40.
const PITY: u32 = 14;

/// Long-lived bonus state. Every field defaults, so older saves load untouched.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Rewards {
    /// RNG state; 0 until the first launch seeds it from the clock.
    #[serde(default)]
    pub rng: u64,
    /// Rolls since the last +40.
    #[serde(default)]
    pub since_big: u32,
    /// Sessions already settled (0 means the next one is the first ever).
    #[serde(default)]
    pub sessions: u32,
    /// The bonus day (6am-to-6am, local) of the last full session.
    #[serde(default)]
    pub last_day: Option<u64>,
    #[serde(default)]
    pub last_open: Option<u64>,
    /// Set at launch after 3+ days away; paid by the next full session.
    #[serde(default)]
    pub return_due: bool,
}

/// What one finished session earned beyond its per-minute pay. The three one-time amounts are already
/// credited; `roll_due` waits for the seal to be broken, then `roll` holds the amount.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Bonus {
    pub first_ever: u32,
    pub first_day: u32,
    pub comeback: u32,
    pub roll_due: bool,
    pub roll: Option<u32>,
}

impl Rewards {
    /// Call once per launch: seeds the RNG, and flags the return bonus after 3+ days away.
    pub fn touch(&mut self, now: u64) {
        if self.rng == 0 {
            self.rng = now | 1;
        }
        if self.last_open.is_some_and(|t| now.saturating_sub(t) >= AWAY_SECS) {
            self.return_due = true;
        }
        self.last_open = Some(now);
    }

    fn next(&mut self) -> u64 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// One roll of the table; the 15th without a +40 is a +40.
    pub fn roll(&mut self) -> u32 {
        let r = (self.next() % 100) as u32;
        let (mut acc, mut pick) = (0, TABLE[0].0);
        for (n, pct) in TABLE {
            acc += pct;
            if r < acc {
                pick = n;
                break;
            }
        }
        if self.since_big >= PITY {
            pick = 40;
        }
        self.since_big = if pick == 40 { 0 } else { self.since_big + 1 };
        pick
    }

    /// Call every frame: once a session is past its focus (or stopped) it pays its one-time bonuses, exactly once.
    /// `local_offset` is the local UTC offset in seconds. Returns true when it changed anything.
    pub fn settle(&mut self, s: &mut Session, now: u64, local_offset: i32, bank: &mut MoveBank) -> bool {
        let full = s.active_secs(now) >= s.focus_secs;
        if s.bonus.is_some() || !full && s.ended.is_none() {
            return false;
        }
        let mut b = Bonus::default();
        if self.sessions == 0 {
            b.first_ever = s.paid_min; // doubles the per-minute pay
        }
        self.sessions += 1;
        if full {
            let day = (now as i64 + local_offset as i64 - 6 * 3600).max(0) as u64 / DAY;
            if self.last_day != Some(day) {
                self.last_day = Some(day);
                b.first_day = FIRST_OF_DAY;
            }
            if std::mem::take(&mut self.return_due) {
                b.comeback = RETURN;
            }
            b.roll_due = true;
        }
        bank.credit(b.first_ever + b.first_day + b.comeback);
        s.bonus = Some(b);
        true
    }

    /// Breaks the seal: rolls, credits and records the amount. None when no roll is due.
    pub fn reveal(&mut self, s: &mut Session, bank: &mut MoveBank) -> Option<u32> {
        let b = s.bonus.as_mut().filter(|b| b.roll_due)?;
        b.roll_due = false;
        let n = self.roll();
        b.roll = Some(n);
        bank.credit(n);
        Some(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::DEFAULT_PRESET;
    use crate::Save;

    const T0: u64 = 1_700_000_000;

    fn seeded(seed: u64) -> Rewards {
        Rewards { rng: seed, ..Default::default() }
    }

    #[test]
    fn roll_distribution_matches_the_table() {
        let mut r = seeded(12345);
        let (mut counts, n) = ([0u32; 4], 100_000);
        for _ in 0..n {
            r.since_big = 0; // the pity rule is tested on its own
            let v = r.roll();
            counts[TABLE.iter().position(|t| t.0 == v).unwrap()] += 1;
        }
        for (i, (_, pct)) in TABLE.iter().enumerate() {
            let got = counts[i] as f64 * 100.0 / n as f64;
            assert!((got - *pct as f64).abs() < 0.5, "+{} got {got}%", TABLE[i].0);
        }
    }

    #[test]
    fn a_40_always_lands_within_15_rolls() {
        for seed in 1..50 {
            let mut r = seeded(seed);
            let mut gap = 0;
            for _ in 0..2000 {
                gap = if r.roll() == 40 { 0 } else { gap + 1 };
                assert!(gap < 15, "seed {seed}: 15 rolls without +40");
            }
        }
    }

    #[test]
    fn pity_forces_40_on_the_15th_whatever_the_seed() {
        for seed in 1..200 {
            let mut r = seeded(seed);
            r.since_big = PITY;
            assert_eq!(r.roll(), 40);
            assert_eq!(r.since_big, 0);
        }
    }

    fn full_session(t: u64) -> Session {
        let mut s = Session::start(t, DEFAULT_PRESET);
        s.paid_min = 25;
        s
    }

    #[test]
    fn one_time_bonuses_pay_once_and_survive_a_round_trip() {
        let mut save = Save::new();
        save.rewards.touch(T0);
        save.rewards.touch(T0 + 4 * DAY); // back after 4 days
        assert!(save.rewards.return_due);
        let start = save.bank.moves;
        let end = T0 + 4 * DAY + 100_000;
        let mut s = full_session(end - 40 * 60);
        assert!(save.rewards.settle(&mut s, end, 0, &mut save.bank));
        let b = s.bonus.clone().unwrap();
        assert_eq!((b.first_ever, b.first_day, b.comeback, b.roll_due), (25, 10, 20, true));
        assert_eq!(save.bank.moves, start + 55);
        // settling again, even after saving and loading, pays nothing
        save.focus = Some(s);
        let mut back = Save::from_json(&save.to_json()).unwrap();
        let mut s = back.focus.take().unwrap();
        assert!(!back.rewards.settle(&mut s, end + 5, 0, &mut back.bank));
        assert_eq!(back.bank.moves, start + 55);
        // the seal pays once and never rerolls
        let n = back.rewards.reveal(&mut s, &mut back.bank).unwrap();
        assert_eq!(back.bank.moves, start + 55 + n);
        assert_eq!(back.rewards.reveal(&mut s, &mut back.bank), None);
        // the next full session the same day pays no first-of-day, first-ever or return
        let mut s2 = full_session(end + 3600);
        back.rewards.settle(&mut s2, end + 3600 + 40 * 60, 0, &mut back.bank);
        let b2 = s2.bonus.unwrap();
        assert_eq!((b2.first_ever, b2.first_day, b2.comeback), (0, 0, 0));
    }

    #[test]
    fn a_finished_session_that_gets_replaced_still_pays_its_roll() {
        let mut save = Save::new();
        save.rewards.rng = 7;
        save.rewards.since_big = PITY; // so the lost roll would be the +40
        let mut s = full_session(T0);
        save.rewards.settle(&mut s, T0 + 40 * 60, 0, &mut save.bank);
        save.focus = Some(s);
        assert!(save.roll_due());
        let before = save.bank.moves;
        save.begin(T0 + 3 * 3600, DEFAULT_PRESET);
        assert_eq!(save.bank.moves, before + 40);
        assert_eq!(save.rewards.since_big, 0);
        assert!(!save.roll_due());
        // nothing due, nothing paid
        save.begin(T0 + 4 * 3600, DEFAULT_PRESET);
        assert_eq!(save.bank.moves, before + 40);
    }

    #[test]
    fn the_starter_gift_and_the_first_ever_double_pay_apart() {
        let mut save = Save::new();
        assert_eq!(save.bank.moves, 0); // the gift waits for Create
        let mut s = full_session(T0);
        save.rewards.settle(&mut s, T0 + 40 * 60, 0, &mut save.bank);
        assert_eq!(save.bank.moves, 25 + 10); // doubled minutes and first-of-day, no gift
        assert!(save.meet(crate::copy::Bumbleina::default()));
        assert_eq!(save.bank.moves, 35 + crate::STARTER_GIFT);
        assert_eq!(save.rewards.sessions, 1); // meeting doesn't touch the bonus count
    }

    #[test]
    fn the_day_starts_at_6am_local() {
        let mut r = seeded(1);
        let mut bank = MoveBank { moves: 0 };
        let midnight = T0 - T0 % DAY; // 00:00 UTC; at -8h that is 16:00 the day before
        let off = -8 * 3600;
        let six = midnight + 14 * 3600; // 06:00 local
        let mut day_at = |t: u64| {
            let mut s = full_session(t - 40 * 60);
            r.settle(&mut s, t, off, &mut bank);
            s.bonus.unwrap().first_day
        };
        assert_eq!(day_at(six), 10);
        assert_eq!(day_at(six + 3 * 3600), 0);
        assert_eq!(day_at(six + 23 * 3600), 0); // 05:00 next local day is still the same day
        assert_eq!(day_at(six + 24 * 3600 + 60), 10);
    }

    #[test]
    fn early_stop_pays_no_roll_and_no_day_bonus_but_doubles_the_first_ever() {
        let mut r = seeded(9);
        let mut bank = MoveBank { moves: 0 };
        let mut s = Session::start(T0, DEFAULT_PRESET);
        s.stop(T0 + 7 * 60);
        s.recalc(T0 + 7 * 60, &mut bank, &[]);
        r.settle(&mut s, T0 + 8 * 60, 0, &mut bank);
        let b = s.bonus.clone().unwrap();
        assert_eq!((b.first_ever, b.first_day, b.roll_due), (7, 0, false));
        assert_eq!(bank.moves, 14);
        assert_eq!(r.reveal(&mut s, &mut bank), None);
    }

    #[test]
    fn under_three_days_away_pays_no_return() {
        let mut r = seeded(1);
        r.touch(T0);
        r.touch(T0 + 3 * DAY - 1);
        assert!(!r.return_due);
        r.touch(T0 + 6 * DAY - 1); // exactly 3 days since the last launch
        assert!(r.return_due);
    }

    #[test]
    fn old_saves_without_rewards_load() {
        let s = Save::from_json("{\"version\":1,\"bank\":{\"moves\":5},\"focus\":{\"start\":1,\"focus_secs\":60,\"break_secs\":60,\"paused\":[],\"paused_since\":null,\"ended\":null,\"paid_min\":0}}").unwrap();
        assert_eq!(s.rewards, Rewards::default());
        assert_eq!(s.focus.unwrap().bonus, None);
    }
}
