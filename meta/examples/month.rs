//! `cargo run -p coven-meta --example month -- --days 30 --per-day 3 --away 10..17`
//! Also: --preset 15|25|50  --level-moves N  --win-pct N  --levels-per-day N  --seed N
use coven_meta::focus::PRESETS;
use coven_meta::sim::{days_to_unlock, run, Earned, Scenario};

fn main() {
    let mut sc = Scenario::default();
    let a: Vec<String> = std::env::args().skip(1).collect();
    for w in a.chunks(2) {
        let v = w.get(1).unwrap_or_else(|| panic!("{} needs a value", w[0]));
        let n = || v.parse::<u32>().unwrap_or_else(|_| panic!("{} wants a number", w[0]));
        match w[0].as_str() {
            "--days" => sc.days = n(),
            "--per-day" => sc.per_day = n(),
            "--level-moves" => sc.level_moves = n(),
            "--win-pct" => sc.win_pct = n(),
            "--levels-per-day" => sc.levels_per_day = n(),
            "--seed" => sc.seed = n() as u64,
            "--preset" => sc.preset = *PRESETS.iter().find(|p| p.focus_min == n()).expect("preset is 15, 25 or 50"),
            "--away" => {
                let (x, y) = v.split_once("..").expect("--away wants a..b");
                sc.away = x.parse().unwrap()..y.parse().unwrap();
            }
            o => panic!("unknown option {o}"),
        }
    }
    let r = run(&sc);
    println!("{sc:?}\n");
    println!("{:<6}{:>8}{:>8}{:>6}{:>7}{:>7}{:>7}{:>8}{:>7}{:>7}{:>7}{:>9}", "week", "minute", "roll", "day1", "first", "back", "refund", "spent", "bank", "away", "blooms", "shimmers");
    let mut wins = 0;
    for (i, w) in r.days.chunks(7).enumerate() {
        let mut e = Earned::default();
        w.iter().for_each(|d| {
            e.per_minute += d.earned.per_minute;
            e.roll += d.earned.roll;
            e.first_day += d.earned.first_day;
            e.first_ever += d.earned.first_ever + d.earned.gift;
            e.comeback += d.earned.comeback;
            e.refunds += d.earned.refunds;
        });
        let spent: u32 = w.iter().map(|d| d.spent).sum();
        let away = w.iter().filter(|d| d.away).count();
        let (blooms, shimmers): (u32, u32) = (w.iter().map(|d| d.blooms).sum(), w.iter().map(|d| d.shimmers).sum());
        wins += w.iter().map(|d| d.wins).sum::<u32>();
        let l = w.last().unwrap();
        println!("{:<6}{:>8}{:>8}{:>6}{:>7}{:>7}{:>7}{:>8}{:>7}{:>7}{:>7}{:>9}   xp {} lv {} wins {wins}", i + 1, e.per_minute, e.roll, e.first_day, e.first_ever, e.comeback, e.refunds, spent, l.bank_end, away, blooms, shimmers, l.xp, l.level);
    }
    for d in r.days.iter().filter(|d| !d.unlocked.is_empty()) {
        println!("day {:>2}: level {} unlocks {:?}", d.day + 1, d.level, d.unlocked);
    }
    println!("\nday each place and animal wakes, by sessions a day");
    let by: Vec<_> = [1, 3, 5].map(days_to_unlock).to_vec();
    println!("{:<22}{:>6}{:>6}{:>6}", "", 1, 3, 5);
    for (i, (u, _)) in by[0].iter().enumerate() {
        println!("{:<22}{:>6}{:>6}{:>6}", format!("{u:?}"), by[0][i].1.map_or("-".into(), |d| d.to_string()), by[1][i].1.map_or("-".into(), |d| d.to_string()), by[2][i].1.map_or("-".into(), |d| d.to_string()));
    }
    let t = r.totals;
    println!("\n(first = starter gift + first-ever double; away = days not launched)");
    println!("earned {} = minutes {} + rolls {} + first-of-day {} + first-ever {} + gift {} + return {} + refunds {}", t.total(), t.per_minute, t.roll, t.first_day, t.first_ever, t.gift, t.comeback, t.refunds);
    println!("spent {}  final bank {}", r.spent, r.days.last().map_or(0, |d| d.bank_end));
    let (blooms, shimmers): (u32, u32) = (r.days.iter().map(|d| d.blooms).sum(), r.days.iter().map(|d| d.shimmers).sum());
    println!("blooms {blooms}  shimmers {shimmers}");
}
