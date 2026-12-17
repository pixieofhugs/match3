//! Focus bonuses (PRODUCT.md section 6): the sealed roll, first of the day, first ever, and the return.
//! Pure like the rest of meta: time and the local UTC offset come in, the roll comes from a seed kept in `Rewards`.
use crate::focus::Session;
use crate::MoveBank;
use serde::{Deserialize, Serialize};

const DAY: u64 = 86_400;
/// Away this long (since the last launch or session) and the next full session pays the return bonus.
const AWAY_SECS: u64 = 3 * DAY;
const FIRST_OF_DAY: u32 = 10;
/// The one return gift (#6): never scaled by time away. Reunion shows it (#15).
pub const RETURN: u32 = 20;
/// (moves, percent), summing to 100.
const TABLE: [(u32, u32); 4] = [(5, 40), (10, 35), (20, 20), (40, 5)];
/// Mana of each lit sigil's colour paid with the seal (#653): one sigil per 5 focused minutes, six at most (30 min).
/// Colour i is the dial's socket i, so violet (5) is the 30-minute sigil.
pub const SIGIL_MANA: u32 = 2;
/// Focused minutes that make a session full enough to roll a seed (#885).
pub const FULL_MIN: u32 = 25;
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
    /// Full sessions already settled (0 means the next one is the first ever).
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
    /// Mana paid per colour with the roll (#653), set when the seal breaks.
    #[serde(default)]
    pub sigils: [u32; 6],
    /// A seed a full session rolled (1 in 3, #885), already in the garden.
    #[serde(default)]
    pub seed: Option<crate::garden::Species>,
}

/// The paid minutes that light `colour`'s sigil: 5 for rose, 10 amber ... 25 sky, and 25 for violet too (#1531).
pub fn sigil_min(colour: u8) -> u32 {
    (5 * (colour as u32 + 1)).min(FULL_MIN)
}

/// The mana the sigils lit by `paid_min` focused minutes pay, per colour: +2 each at 5/10/15/20/25 minutes, and
/// violet (#1531) lights with the fifth, at `FULL_MIN`, paying +1. Nothing more past 25 minutes.
pub fn sigil_mana(paid_min: u32) -> [u32; 6] {
    std::array::from_fn(|i| match (i, paid_min >= sigil_min(i as u8)) {
        (_, false) => 0,
        (5, true) => 1,
        _ => SIGIL_MANA,
    })
}

/// The bonus day (6am to 6am, local) that Unix second `t` falls in.
pub fn day(t: u64, local_offset: i32) -> u64 {
    (t as i64 + local_offset as i64 - 6 * 3600).max(0) as u64 / DAY
}

/// Longer sessions pay more per minute: the roll times (focus_min / 25)^1.5, with focus_min capped at 60.
fn scale(n: u32, focus_min: u64) -> u32 {
    (n as f64 * (focus_min.min(60) as f64 / 25.0).powf(1.5)).round().max(1.0) as u32
}

/// When the session's focus finished (or it was stopped), not when settle noticed.
pub fn finished(s: &Session, now: u64) -> u64 {
    let full = s.active_secs(now) >= s.focus_secs;
    let at = s.wall(s.focus_secs.saturating_sub(1)) + 1;
    if full { at.min(now) } else { s.ended.unwrap_or(now) }
}

impl Rewards {
    /// Call once per launch: seeds the RNG, and flags the return bonus after 3+ days away. True when this launch is such a return.
    pub fn touch(&mut self, now: u64) -> bool {
        if self.rng == 0 {
            self.rng = now | 1;
        }
        let back = self.last_open.is_some_and(|t| now.saturating_sub(t) >= AWAY_SECS);
        self.return_due |= back;
        self.last_open = Some(now);
        back
    }

    /// The save's seeded RNG; blooms draw from it too.
    pub(crate) fn next(&mut self) -> u64 {
        let out = crate::garden::mix(self.rng);
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        out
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
        // when the focus finished, not when we noticed (a session can settle hours later, at launch)
        // the finish is the end of the last active second, so a pause starting right at it falls after (`wall` takes `a <= t`)
        let at = finished(s, now);
        self.last_open = Some(self.last_open.unwrap_or(0).max(at)); // a session counts as being here
        if full && s.paid_min > 0 {
            if self.sessions == 0 {
                b.first_ever = crate::focus::moves_for(s.paid_min, s.rate); // doubles the per-minute pay; an early stop keeps it (#974)
            }
            self.sessions += 1;
            // shortcut: setting the clock back or changing time zone pays first-of-day again (#75), fix if it's ever farmed.
            let day = day(at, local_offset);
            if self.last_day != Some(day) {
                self.last_day = Some(day);
                b.first_day = FIRST_OF_DAY;
            }
            if std::mem::take(&mut self.return_due) {
                b.comeback = RETURN;
            }
            b.roll_due = s.wandered_min <= s.paid_min; // mostly wandered: no sealed roll (#128)
        }
        bank.credit(b.first_ever + b.first_day + b.comeback);
        s.bonus = Some(b);
        true
    }

    /// Breaks the seal: rolls, credits the moves and the sigils' mana, and records the amounts. None when no roll is due.
    pub fn reveal(&mut self, s: &mut Session, bank: &mut MoveBank, mana: &mut [u32; 6]) -> Option<u32> {
        let b = s.bonus.as_mut().filter(|b| b.roll_due)?;
        b.roll_due = false;
        let n = scale(self.roll(), s.paid_min as u64);
        b.roll = Some(n);
        bank.credit(n);
        b.sigils = sigil_mana(s.paid_min);
        for (m, p) in mana.iter_mut().zip(b.sigils) {
            *m += p;
        }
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
    fn each_five_minutes_lights_a_sigil_that_pays_its_colour_up_to_25() {
        let n = SIGIL_MANA;
        assert_eq!(sigil_mana(4), [0; 6]);
        assert_eq!(sigil_mana(10), [n, n, 0, 0, 0, 0]);
        assert_eq!(sigil_mana(24), [n, n, n, n, 0, 0]);
        assert_eq!(sigil_mana(25), [n, n, n, n, n, 1]);
        assert_eq!(sigil_mana(60), sigil_mana(25));
        assert_eq!((0..6).map(sigil_min).collect::<Vec<_>>(), [5, 10, 15, 20, 25, 25]);
        // the seal pays it with the roll, once
        let mut s = full_session(T0);
        s.paid_min = 25;
        let (mut r, mut bank, mut mana) = (Rewards::default(), crate::Save::new().bank, [1; 6]);
        r.settle(&mut s, T0 + 40 * 60, 0, &mut bank);
        r.reveal(&mut s, &mut bank, &mut mana);
        assert_eq!(mana, [1 + n, 1 + n, 1 + n, 1 + n, 1 + n, 2]);
        r.reveal(&mut s, &mut bank, &mut mana);
        assert_eq!(mana, [1 + n, 1 + n, 1 + n, 1 + n, 1 + n, 2]);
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
        let n = back.rewards.reveal(&mut s, &mut back.bank, &mut back.garden.mana).unwrap();
        assert_eq!(back.bank.moves, start + 55 + n);
        assert_eq!(back.rewards.reveal(&mut s, &mut back.bank, &mut back.garden.mana), None);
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
        let paid = save.begin(T0 + 3 * 3600, DEFAULT_PRESET);
        assert_eq!(paid, Some((40, sigil_mana(40)))); // what FocusRun shows
        assert_eq!(save.bank.moves, before + 40);
        assert_eq!(save.rewards.since_big, 0);
        assert!(!save.roll_due());
        // nothing due, nothing paid
        assert_eq!(save.begin(T0 + 4 * 3600, DEFAULT_PRESET), None);
        assert_eq!(save.bank.moves, before + 40);
    }

    #[test]
    fn the_starter_gift_and_the_first_ever_double_pay_apart() {
        let mut save = Save::new();
        assert_eq!(save.bank.moves, 0); // the gift waits for first launch's Cast
        let mut s = full_session(T0);
        save.rewards.settle(&mut s, T0 + 40 * 60, 0, &mut save.bank);
        assert_eq!(save.bank.moves, 25 + 10); // doubled minutes and first-of-day, no gift
        save.meet(crate::copy::Bumbleina::default());
        assert!(save.starter_gift());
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
            let mut s = full_session(t - 25 * 60);
            r.settle(&mut s, t, off, &mut bank);
            s.bonus.unwrap().first_day
        };
        assert_eq!(day_at(six), 10);
        assert_eq!(day_at(six + 3 * 3600), 0);
        assert_eq!(day_at(six + 23 * 3600), 0); // 05:00 next local day is still the same day
        assert_eq!(day_at(six + 24 * 3600 + 60), 10);
    }

    #[test]
    fn a_full_session_with_no_paid_minutes_pays_nothing_extra() {
        let mut r = seeded(9);
        r.return_due = true;
        let mut bank = MoveBank { moves: 0 };
        let mut s = Session::start(T0, DEFAULT_PRESET); // paid_min stays 0: a blocked app was in front throughout
        r.settle(&mut s, T0 + 25 * 60, 0, &mut bank);
        assert_eq!(s.bonus, Some(Bonus::default()));
        assert!(r.return_due && r.last_day.is_none() && bank.moves == 0);
        assert_eq!(r.reveal(&mut s, &mut bank, &mut [0; 6]), None);
    }

    #[test]
    fn a_mostly_wandered_session_gets_no_roll_but_keeps_the_first_of_day() {
        let mut bank = MoveBank { moves: 0 };
        let mut roll_due = |paid, wandered| {
            let (mut r, mut s) = (seeded(9), Session::start(T0, DEFAULT_PRESET));
            (s.paid_min, s.wandered_min) = (paid, wandered);
            r.settle(&mut s, T0 + 25 * 60, 0, &mut bank);
            s.bonus.unwrap()
        };
        let b = roll_due(0, 50);
        assert!(!b.roll_due && b.first_day == 0); // 0 paid pays nothing extra at all (#484)
        let b = roll_due(10, 20);
        assert!(!b.roll_due && b.first_day == FIRST_OF_DAY);
        assert!(roll_due(10, 10).roll_due); // exactly half is not more than half
    }

    #[test]
    fn a_pause_starting_at_the_finish_second_leaves_the_finish_alone() {
        let mut r = seeded(9);
        let mut bank = MoveBank { moves: 0 };
        let mut s = Session::start(T0, DEFAULT_PRESET);
        s.paid_min = 25;
        s.paused.push((T0 + 25 * 60, T0 + 25 * 60 + 900));
        r.settle(&mut s, T0 + 3 * 3600, 0, &mut bank);
        assert_eq!(r.last_open, Some(T0 + 25 * 60));
    }

    #[test]
    fn early_stop_pays_no_roll_no_day_bonus_and_no_first_ever() {
        let mut r = seeded(9);
        let mut bank = MoveBank { moves: 0 };
        let mut s = Session::start(T0, DEFAULT_PRESET);
        s.stop(T0 + 7 * 60);
        s.recalc(T0 + 7 * 60, &mut bank, &[]);
        r.settle(&mut s, T0 + 8 * 60, 0, &mut bank);
        let b = s.bonus.clone().unwrap();
        assert_eq!((b.first_ever, b.first_day, b.roll_due), (0, 0, false));
        assert_eq!(bank.moves, 7);
        assert_eq!(r.reveal(&mut s, &mut bank, &mut [0; 6]), None);
    }

    #[test]
    fn first_of_day_uses_the_finish_time_not_the_settle_time() {
        let mut r = seeded(1);
        let mut bank = MoveBank { moves: 0 };
        let six = T0 - T0 % DAY + 6 * 3600; // 06:00 UTC
        let mut a = full_session(six - 3600 - 25 * 60); // finished 05:00, the old bonus day
        r.settle(&mut a, six + 2 * 3600, 0, &mut bank); // noticed at 08:00
        let mut b = full_session(six + 3600);
        r.settle(&mut b, six + 3 * 3600, 0, &mut bank);
        assert_eq!(b.bonus.unwrap().first_day, 10); // the new day's +10 is still unused
    }

    #[test]
    fn away_counts_from_the_last_session_not_the_last_launch() {
        let mut r = seeded(1);
        let mut bank = MoveBank { moves: 0 };
        r.touch(T0);
        let mut s = full_session(T0 + 2 * DAY);
        r.settle(&mut s, T0 + 2 * DAY + 40 * 60, 0, &mut bank);
        r.touch(T0 + 4 * DAY); // 4 days since launch, 2 since the session
        assert!(!r.return_due);
    }

    #[test]
    fn a_stop_at_zero_minutes_keeps_the_first_ever_double() {
        let mut r = seeded(1);
        let mut bank = MoveBank { moves: 0 };
        let mut s = Session::start(T0, DEFAULT_PRESET);
        s.stop(T0 + 20);
        r.settle(&mut s, T0 + 30, 0, &mut bank);
        assert_eq!(r.sessions, 0);
        let mut s = full_session(T0 + 3600);
        r.settle(&mut s, T0 + 3600 + 40 * 60, 0, &mut bank);
        assert_eq!(s.bonus.unwrap().first_ever, 25);
    }

    #[test]
    fn an_early_stop_keeps_the_first_ever_double_for_the_first_full_session() {
        let mut r = seeded(1);
        let mut bank = MoveBank { moves: 0 };
        let mut s = Session::start(T0, DEFAULT_PRESET);
        s.paid_min = 3;
        s.stop(T0 + 3 * 60);
        r.settle(&mut s, T0 + 3 * 60 + 10, 0, &mut bank);
        assert_eq!((s.bonus.unwrap().first_ever, r.sessions), (0, 0));
        let mut s = full_session(T0 + 3600);
        r.settle(&mut s, T0 + 3600 + 40 * 60, 0, &mut bank);
        assert_eq!((s.bonus.unwrap().first_ever, r.sessions), (25, 1));
    }

    #[test]
    fn the_roll_scales_with_session_length_and_pay_per_minute_rises() {
        assert_eq!([scale(10, 25), scale(10, 15), scale(10, 50), scale(10, 180)], [10, 5, 28, 37]);
        assert!(scale(10, 5) < scale(10, 15));
        assert!(scale(5, 5) >= 1 && scale(1, 1) >= 1, "a short session still shows a +1, never a +0 seal");
        let per_min = |m: u64| {
            let roll: f64 = TABLE.iter().map(|&(n, pct)| scale(n, m) as f64 * pct as f64 / 100.0).sum();
            (m as f64 + roll) / m as f64
        };
        assert!(per_min(5) < per_min(15) && per_min(15) < per_min(25) && per_min(25) < per_min(50));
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
