//! `cargo run -p coven-meta --example month -- --days 30 --per-day 3 --away 10..17`
//! Also: --preset 15|25|50  --levels-per-day N  --seed N  --pre-hard N  --in-close N  --melt-nooks N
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
            "--levels-per-day" => sc.levels_per_day = n(),
            "--pre-hard" => sc.pre_hard = n(),
            "--in-close" => sc.in_close = n(),
            "--melt-nooks" => sc.melt_nooks = n() as usize,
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
    println!("{:<6}{:>8}{:>8}{:>6}{:>7}{:>7}{:>8}{:>7}{:>7}{:>7}{:>9}", "week", "minute", "roll", "day1", "first", "back", "spent", "bank", "away", "blooms", "shimmers");
    let mut wins = 0;
    for (i, w) in r.days.chunks(7).enumerate() {
        let mut e = Earned::default();
        w.iter().for_each(|d| {
            e.per_minute += d.earned.per_minute;
            e.roll += d.earned.roll;
            e.first_day += d.earned.first_day;
            e.first_ever += d.earned.first_ever + d.earned.gift;
            e.comeback += d.earned.comeback;
        });
        let spent: u32 = w.iter().map(|d| d.spent).sum();
        let away = w.iter().filter(|d| d.away).count();
        let (blooms, shimmers): (u32, u32) = (w.iter().map(|d| d.blooms).sum(), w.iter().map(|d| d.shimmers).sum());
        wins += w.iter().map(|d| d.wins).sum::<u32>();
        let l = w.last().unwrap();
        println!("{:<6}{:>8}{:>8}{:>6}{:>7}{:>7}{:>8}{:>7}{:>7}{:>7}{:>9}   xp {} lv {} wins {wins}", i + 1, e.per_minute, e.roll, e.first_day, e.first_ever, e.comeback, spent, l.bank_end, away, blooms, shimmers, l.xp, l.level);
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
    println!("earned {} = minutes {} + rolls {} + first-of-day {} + first-ever {} + gift {} + return {}", t.total(), t.per_minute, t.roll, t.first_day, t.first_ever, t.gift, t.comeback);
    println!("spent {}  final bank {}", r.spent, r.days.last().map_or(0, |d| d.bank_end));
    let (blooms, shimmers): (u32, u32) = (r.days.iter().map(|d| d.blooms).sum(), r.days.iter().map(|d| d.shimmers).sum());
    println!("blooms {blooms}  shimmers {shimmers}");
    println!("\nthe circle, by day (#441): hearts and the charms they gave, bench charms, free uses at unlock, spent pre-level / in-level, held, then dishes, perfect, golden produce, forged mana");
    println!("{:<5}{:>7}{:>8}{:>7}{:>6}{:>5}{:>5}{:>6}{:>8}{:>9}{:>8}{:>10}", "day", "hearts", "charms", "bench", "free", "pre", "in", "held", "dishes", "perfect", "golden", "forged mana");
    for d in &r.days {
        let c = d.circle;
        println!("{:<5}{:>7}{:>8}{:>7}{:>6}{:>5}{:>5}{:>6}{:>8}{:>9}{:>8}{:>10}", d.day + 1, c.gifts, c.gift_charms, c.bench, c.free, c.spent_pre, c.spent_in, if d.away { "away".into() } else { c.held.to_string() }, c.dishes, c.perfect, c.golden, c.forged_mana);
    }
    let c = r.circle;
    println!("{:<5}{:>7}{:>8}{:>7}{:>6}{:>5}{:>5}{:>6}{:>8}{:>9}{:>8}{:>10}", "total", c.gifts, c.gift_charms, c.bench, c.free, c.spent_pre, c.spent_in, c.held, c.dishes, c.perfect, c.golden, c.forged_mana);
    let played = r.days.iter().filter(|d| !d.away).count() as f64;
    println!("{:.2} hearts a played day; held ranged {}..{}", c.gifts as f64 / played, r.days.iter().filter(|d| !d.away).map(|d| d.circle.held).min().unwrap_or(0), r.days.iter().map(|d| d.circle.held).max().unwrap_or(0));
}
