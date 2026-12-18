//! Bug Bot tool (loop-balance 2026-12-13). Three checks, all through the real Save API and LEVEL_PAY:
//! 1. per-level net bank change of a win under the app's rule (swaps draw; before #853 a win also credited moves_left, column 2L-M) vs sim.rs's rule
//!    (the level's whole limit drawn, leftovers refunded);
//! 2. how far a player gets on the starter gift alone, no focus ever;
//! 3. days to each player level at 1/2/3 sessions a day, with puzzle level reached that day, under both rules,
//!    and optionally with XP per win (arg: xp_per_win, step).
//!    cargo run --release -q -p coven-meta --example loopcheck_curve -- [levels_per_day] [xp_per_win] [step_override_unused]
use coven_meta::focus::DEFAULT_PRESET;
use coven_meta::garden::{Purse, GREEN, ROSE};
use coven_meta::level_pay::LEVEL_PAY;
use coven_meta::{copy::Bumbleina, xp, Save, STARTER_GIFT};

const DAY: u64 = 86_400;
const T0: u64 = 19_675 * DAY;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Plays one attempt at the next level. `app_rule`: draws only swaps used (since #853 a win credits no moves, only spare-spark mana).
/// Returns Some(won) or None when the bank can't finish it (pauses: "go focus").
fn attempt(s: &mut Save, rng: &mut Rng, app_rule: bool, xp_per_win: u32) -> Option<bool> {
    let at = (s.progress.reached as usize).min(LEVEL_PAY.len() - 1);
    let p = &LEVEL_PAY[at];
    let won = rng.next() % 100 < p.win_pct as u64;
    let used = if won { p.moves - p.left } else { p.moves };
    let need = if app_rule { used } else { p.moves };
    if s.bank.moves < need {
        return None;
    }
    (0..need).for_each(|_| assert!(s.bank.draw()));
    if won {
        let (mut pay, mut fin) = (p.weighted, p.finale); // rose is wild: its gems fill the lowest colour (#1610)
        let low = s.lowest_colour() as usize;
        if low != ROSE as usize {
            for g in [&mut pay, &mut fin] {
                g[low] += g[ROSE as usize];
                g[ROSE as usize] = 0.0;
            }
        }
        let (seed, _) = s.level_won_par(at, &Purse::from_pay(pay, fin), rng.next(), false, false);
        s.garden.pour(Some(seed), GREEN, 0, s.progress.level());
        if xp_per_win > 0 {
            xp::grant_xp(s, xp_per_win);
        }
    } else {
        s.garden.lose_purse(&Purse::from_level(p.cleared, s.lowest_colour()));
    }
    Some(won)
}

fn focus(s: &mut Save, start: u64) {
    s.begin(start, DEFAULT_PRESET);
    let end = start + (DEFAULT_PRESET.focus_min + DEFAULT_PRESET.break_min) as u64 * 60 + 600;
    s.focus.as_mut().unwrap().recalc(end, &mut s.bank, &[]);
    s.settle(end, 0);
    let f = s.focus.as_mut().unwrap();
    s.rewards.reveal(f, &mut s.bank, &mut s.garden.mana);
    for b in s.garden.blooms.clone() {
        s.garden.harvest(b.pot);
    }
}

fn main() {
    let a: Vec<u32> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let lpd = a.first().copied().unwrap_or(15);
    let xpw = a.get(1).copied().unwrap_or(0);

    println!("== 1. net bank change per win, levels 1-30 (Fair bot means)");
    println!("lvl limit win% left  app(2L-M)  sim(L-M)  app/attempt");
    let (mut sa, mut ss) = (0i32, 0i32);
    for (i, p) in LEVEL_PAY.iter().take(30).enumerate() {
        let (m, l, w) = (p.moves as i32, p.left as i32, p.win_pct as f64 / 100.0);
        let app = 2 * l - m;
        let per_try = w * app as f64 + (1.0 - w) * -(m as f64);
        sa += app;
        ss += l - m;
        println!("{:>3} {:>5} {:>4} {:>4} {:>10} {:>9} {:>12.1}", i + 1, m, p.win_pct, l, app, l - m, per_try);
    }
    println!("sum over one win each: app {sa:+}, sim {ss:+}");

    println!("\n== 2. starter gift only ({STARTER_GIFT} moves), never focusing: furthest level, 200 seeds");
    for app_rule in [true, false] {
        let mut reach = vec![];
        for seed in 1..=200u64 {
            let mut s = Save::new();
            s.meet(Bumbleina::default());
            s.starter_gift();
            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let mut tries = 0;
            while tries < 2000 && attempt(&mut s, &mut rng, app_rule, 0).is_some() {
                tries += 1;
            }
            reach.push((s.progress.reached, s.bank.moves, s.progress.xp));
        }
        reach.sort();
        let med = reach[100];
        println!("{} rule: furthest level min {} / median {} / max {}  (median bank left {}, xp {})", if app_rule { "app" } else { "sim" }, reach[0].0, med.0, reach[199].0, med.1, med.2);
    }

    println!("\n== 3. days to each player level, {lpd} level attempts a day max, xp per win {xpw}");
    for app_rule in [true, false] {
        println!("-- {} rule", if app_rule { "app" } else { "sim" });
        println!("{:>8} {:>22} {:>22} {:>22}", "plv", "1 session/day", "2 sessions/day", "3 sessions/day");
        let mut cols: Vec<Vec<String>> = vec![];
        for per_day in [1u32, 2, 3] {
            let mut s = Save::new();
            s.rewards.rng = 3;
            let mut rng = Rng(0x2545_F491_4F6C_DD1D);
            let mut first = vec![String::from("-"); 8];
            for d in 0..60u32 {
                let day0 = T0 + d as u64 * DAY;
                s.rewards.touch(day0 + 9 * 3600);
                if d == 0 {
                    s.meet(Bumbleina::default());
                    s.starter_gift();
                }
                // she plays first (the game opens on the board), then focuses when the bank runs dry, then plays again
                let step = (DEFAULT_PRESET.focus_min + DEFAULT_PRESET.break_min) as u64 * 60 + 600;
                let mut done = 0;
                let mut k = 0;
                loop {
                    while done < lpd && attempt(&mut s, &mut rng, app_rule, xpw).is_some() {
                        done += 1;
                    }
                    if k == per_day {
                        break;
                    }
                    focus(&mut s, day0 + 9 * 3600 + k as u64 * step);
                    k += 1;
                }
                let lv = s.progress.level() as usize;
                for f in first.iter_mut().take(lv.min(7) + 1).skip(2).filter(|f| *f == "-") {
                    *f = format!("day {:>2} @ puzzle {:>3}", d + 1, s.progress.reached);
                }
            }
            cols.push(first);
        }
        for l in 2..=7 {
            println!("{:>8} {:>22} {:>22} {:>22}", format!("lv {l}"), cols[0][l], cols[1][l], cols[2][l]);
        }
    }
    println!("\nxp_for: {:?}", (2..=7).map(xp::xp_for).collect::<Vec<_>>());
}
