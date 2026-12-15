//! Headless autoplayer and invariant fuzzer.
//! `cargo test` plays every level a few times with every bot and fails on any broken board invariant.
//! Full report: RUNS=100 [WHO=greedy,fair] cargo test --release --test autoplay -- --ignored --nocapture
//! Bots: random, greedy (peeks at refills), planner (two moves deep), items (spends items at random),
//! fair (judges a move by its first wave only, so it never sees the refill).
use coven_core::{parse, Cell, Game, Level, Power, Step};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Player {
    Random,
    Greedy,
    Planner,
    Items,
    /// greedy without peeking: judges a move only by its first wave, which doesn't depend on the refill
    Fair,
}

#[derive(Default, Clone)]
struct Tally {
    wins: u32,
    games: u32,
    moves_left_on_win: u32,
    dead_losses: u32,  // lost with moves left: no legal move
    redeals: u32,      // board changed after the last Step with no Step for it
    max_waves: usize,
    long_moves: u32,   // a move with more than 25 waves
    violations: Vec<String>,
}

fn left(g: &Game) -> u32 {
    g.goals.iter().map(|x| x.1).sum::<u32>() + g.blockers_left()
}

/// Open cells under each star seed (smaller = closer to collected).
fn drop(g: &Game) -> usize {
    let below = |i: usize| (i + g.w..g.cells.len()).step_by(g.w).filter(|&j| !g.cells[j].is_fixed()).count();
    (0..g.cells.len()).filter(|&i| g.cells[i] == Cell::Seed).map(below).sum()
}

fn powers(g: &Game) -> usize {
    g.cells.iter().filter(|c| matches!(c, Cell::Special(..))).count()
}

/// A ready-made match of 3 (or a 2x2 square) on the settled board.
fn has_match(g: &Game) -> bool {
    let col = |x: usize, y: usize| g.cells[y * g.w + x].color();
    for y in 0..g.h {
        for x in 0..g.w {
            let Some(c) = col(x, y) else { continue };
            if x + 2 < g.w && col(x + 1, y) == Some(c) && col(x + 2, y) == Some(c) {
                return true;
            }
            if y + 2 < g.h && col(x, y + 1) == Some(c) && col(x, y + 2) == Some(c) {
                return true;
            }
            if x + 1 < g.w && y + 1 < g.h && col(x + 1, y) == Some(c) && col(x, y + 1) == Some(c) && col(x + 1, y + 1) == Some(c) {
                return true;
            }
        }
    }
    false
}

fn pick(g: &Game, who: Player, rng: &mut coven_core::Rng) -> Option<(usize, usize)> {
    let moves = g.legal_moves();
    if moves.is_empty() {
        return None;
    }
    match who {
        Player::Random | Player::Items => Some(moves[rng.below(moves.len() as u32) as usize]),
        Player::Greedy => moves.into_iter().max_by_key(|&(a, b)| {
            let mut t = g.clone();
            t.swap(a, b);
            std::cmp::Reverse((left(&t), drop(&t)))
        }),
        Player::Fair => g.fair_move(),
        Player::Planner => {
            // one move ahead, then the best follow-up: values goal progress, then power pieces kept for later
            let score = |t: &Game| -> i64 { -(left(t) as i64) * 100 - drop(t) as i64 * 3 + powers(t) as i64 * 12 };
            moves.into_iter().max_by_key(|&(a, b)| {
                let mut t = g.clone();
                t.swap(a, b);
                if t.won() {
                    return i64::MAX;
                }
                let now = score(&t);
                let next = t.legal_moves().into_iter().take(40).map(|(c, d)| {
                    let mut u = t.clone();
                    u.swap(c, d);
                    if u.won() { i64::MAX / 2 } else { score(&u) }
                });
                now.max(next.max().unwrap_or(now) - 30)
            })
        }
    }
}

/// Checks after one action. `cost` = moves it should have used.
fn check(before: &Game, after: &Game, steps: &[Step], cost: u32, what: &str, out: &mut Vec<String>) {
    let mut bad = |m: String| out.push(format!("{what}: {m}"));
    if after.cells.contains(&Cell::Empty) {
        bad("an Empty cell after settling".into());
    }
    if has_match(after) && !after.won() {
        bad("a ready-made match left on the settled board".into());
    }
    if before.moves_left - after.moves_left != cost {
        bad(format!("used {} moves, expected {cost}", before.moves_left - after.moves_left));
    }
    for (k, (b, a)) in before.goals.iter().zip(&after.goals).enumerate() {
        if a.1 > b.1 {
            bad(format!("goal {k} went up {} -> {}", b.1, a.1));
        }
        let got = after.cleared[a.0 as usize] - before.cleared[a.0 as usize];
        if b.1 - a.1 != got.min(b.1) {
            bad(format!("goal {k} (colour {}) fell by {} but {got} of that colour were cleared", a.0, b.1 - a.1));
        }
    }
    for c in 0..6 {
        if after.cleared[c] < before.cleared[c] {
            bad(format!("cleared[{c}] went down"));
        }
    }
    let grew = steps.iter().filter(|s| s.grew.is_some()).count() as u32;
    if after.blockers_left() > before.blockers_left() + grew {
        bad(format!("blockers went up {} -> {} with {grew} growth", before.blockers_left(), after.blockers_left()));
    }
    if after.seeds_collected < before.seeds_collected || (after.seed_goal > 0 && after.seeds_collected > after.seed_goal) {
        bad(format!("seeds collected {} -> {} of {}", before.seeds_collected, after.seeds_collected, after.seed_goal));
    }
    let holes = |g: &Game| g.cells.iter().filter(|&&c| c == Cell::Hole).count();
    if holes(before) != holes(after) {
        bad("hole count changed".into());
    }
    // towers: every Tower cell belongs to a whole 2x2 with one shared hit count
    for i in 0..after.cells.len() {
        if let Cell::Tower(h, 0) = after.cells[i] {
            let ok = i % after.w + 1 < after.w
                && i + after.w + 1 < after.cells.len()
                && [(1, 1), (after.w, 2), (after.w + 1, 3)].iter().all(|&(d, k)| after.cells[i + d] == Cell::Tower(h, k));
            if !ok {
                bad(format!("broken tower at {i}"));
            }
        }
    }
    let n_tower_cells = after.cells.iter().filter(|c| matches!(c, Cell::Tower(..))).count();
    let n_tops = after.cells.iter().filter(|c| matches!(c, Cell::Tower(_, 0))).count();
    if n_tower_cells != 4 * n_tops {
        bad(format!("{n_tower_cells} tower cells for {n_tops} towers"));
    }
    if let Some(last) = steps.last() {
        if last.after.len() != after.cells.len() {
            bad("last Step.after has the wrong size".into());
        }
    }
}

fn play(level: &Level, seed: u64, who: Player, t: &mut Tally) {
    let mut g = Game::new(level, seed);
    let mut rng = coven_core::Rng::new(seed ^ 0xB06);
    let mut log: Vec<String> = Vec::new();
    let mut v = Vec::new();
    if g.cells.contains(&Cell::Empty) || has_match(&g) {
        v.push("fresh deal has an Empty cell or a ready-made match".to_string());
    }
    if g.legal_moves().is_empty() {
        v.push("fresh deal has no legal move".to_string());
    }
    let mut actions = 0;
    while !g.over() && actions < 400 {
        actions += 1;
        let before = g.clone();
        // the item player spends an item one action in five, at random
        let (steps, cost, what) = if who == Player::Items && rng.below(5) == 0 {
            let n = g.cells.len() as u32;
            let i = rng.below(n) as usize;
            match rng.below(5) {
                0 => (g.pin(i), 0, format!("pin {i}")),
                1 => {
                    let j = if rng.below(2) == 0 { i + 1 } else { i + g.w };
                    (g.fairy_swap(i, j.min(g.cells.len() - 1)), 0, format!("fairy {i} {j}"))
                }
                2 => (g.shooting_star(i), 0, format!("star {i}")),
                3 => (g.twirl(), 0, "twirl".to_string()),
                _ => {
                    let p = [Power::Row, Power::Bomb, Power::Star][rng.below(3) as usize];
                    (g.charm(p).map(|_| Vec::new()), 0, format!("charm {p:?}"))
                }
            }
        } else {
            let Some((a, b)) = pick(&g, who, &mut rng) else { break };
            let s = g.swap(a, b);
            if s.is_none() {
                v.push(format!("legal move ({a},{b}) was refused by swap"));
                break;
            }
            (s, 1, format!("swap {a} {b}"))
        };
        log.push(what.clone());
        let Some(steps) = steps else {
            if g.cells != before.cells || g.moves_left != before.moves_left {
                v.push(format!("{what}: returned None but changed the board"));
            }
            continue;
        };
        t.max_waves = t.max_waves.max(steps.len());
        if steps.len() > 25 {
            t.long_moves += 1;
        }
        if let Some(last) = steps.last() {
            if last.after != g.cells && !g.won() {
                t.redeals += 1;
            }
        }
        check(&before, &g, &steps, cost, &what, &mut v);
        if !v.is_empty() {
            break;
        }
    }
    if actions >= 400 {
        v.push("over 400 actions without the game ending".into());
    }
    t.games += 1;
    if g.won() {
        t.wins += 1;
        t.moves_left_on_win += g.moves_left;
    } else if g.moves_left > 0 && v.is_empty() {
        t.dead_losses += 1;
    }
    for m in v {
        let tail: Vec<_> = log.iter().rev().take(4).rev().cloned().collect();
        t.violations.push(format!("{who:?} seed {seed}: {m} (last: {})", tail.join(", ")));
    }
}

/// Determinism: the same seed and moves replay to the same board.
fn replay_check(level: &Level, seed: u64) -> Option<String> {
    let run = || {
        let mut g = Game::new(level, seed);
        let mut rng = coven_core::Rng::new(seed);
        for _ in 0..15 {
            if g.over() {
                break;
            }
            let m = g.legal_moves();
            let (a, b) = m[rng.below(m.len() as u32) as usize];
            g.swap(a, b);
        }
        g.cells
    };
    (run() != run()).then(|| format!("seed {seed} replays to a different board"))
}

/// Completeness: every adjacent swap the game accepts is in legal_moves, and vice versa.
fn legal_check(level: &Level, seed: u64) -> Option<String> {
    let mut g = Game::new(level, seed);
    let mut rng = coven_core::Rng::new(seed);
    for turn in 0..20 {
        if g.over() {
            return None;
        }
        let listed = g.legal_moves();
        for a in 0..g.cells.len() {
            for b in [a + 1, a + g.w] {
                if b >= g.cells.len() || (b == a + 1 && b % g.w == 0) {
                    continue;
                }
                let ok = g.clone().swap(a, b).is_some();
                if ok != listed.contains(&(a, b)) {
                    return Some(format!("seed {seed} turn {turn}: swap ({a},{b}) {:?}/{:?} accepted={ok} listed={}", g.cells[a], g.cells[b], !ok));
                }
            }
        }
        let (a, b) = listed[rng.below(listed.len() as u32) as usize];
        g.swap(a, b);
    }
    None
}

const ALL: [Player; 5] = [Player::Random, Player::Greedy, Player::Planner, Player::Items, Player::Fair];

/// Focus minutes per win at 1.44 min a move: every try costs its moves (a win keeps `left` back), spread over the win rate. None at p = 0.
fn min_per_win(p: f32, moves: u32, left: f32) -> Option<f32> {
    let m = moves as f32;
    (p > 0.0).then(|| (p * (m - left) + (1.0 - p) * m) / p / 1.44)
}

#[test]
fn min_per_win_is_worked_by_hand() {
    // p 0.5, 20 moves, 4 left: (0.5*16 + 0.5*20) / 0.5 / 1.44 = 36 / 1.44 = 25
    assert!((min_per_win(0.5, 20, 4.0).unwrap() - 25.0).abs() < 1e-4);
    assert_eq!(min_per_win(0.0, 20, 0.0), None);
}

/// Plays one level `runs` times per bot: a report row and every violation found.
fn run_level(path: &str, runs: u64, who: &[Player]) -> (String, Vec<String>) {
    let text = std::fs::read_to_string(path).unwrap();
    let tag = text.lines().next().unwrap_or("").to_string();
    let level = match parse(&text) {
        Ok(l) => l,
        Err(e) => return (format!("{path}: PARSE {e}"), vec![format!("{path}: PARSE {e}")]),
    };
    let mut row = format!("{path} | {tag}");
    let mut all = Vec::new();
    for &who in who {
        let n = if who == Player::Planner { runs.div_ceil(2) } else { runs };
        let mut t = Tally::default();
        for seed in 0..n {
            let r = catch_unwind(AssertUnwindSafe(|| play(&level, seed, who, &mut t)));
            if let Err(e) = r {
                let msg = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                t.violations.push(format!("{who:?} seed {seed}: PANIC {msg}"));
            }
        }
        let avg = if t.wins > 0 { t.moves_left_on_win as f32 / t.wins as f32 } else { 0.0 };
        row += &format!(
            " | {who:?} {:.0}% left{avg:.1} dead{} redeal{} waves{}{}",
            100.0 * t.wins as f32 / t.games.max(1) as f32,
            t.dead_losses,
            t.redeals,
            t.max_waves,
            if t.long_moves > 0 { format!(" LONG{}", t.long_moves) } else { String::new() }
        );
        if who == Player::Fair {
            let p = t.wins as f32 / t.games.max(1) as f32;
            let cost = min_per_win(p, level.moves, avg).map_or("-".to_string(), |c| format!("{c:.1}"));
            let flag = if min_per_win(p, level.moves, avg).is_some_and(|c| c > 15.0) && band(&text).0 != "HARD" { " OVER15" } else { "" };
            row += &format!(" min/win {cost}{flag}");
        }
        all.extend(t.violations);
    }
    for seed in 0..runs.min(10) {
        if let Some(m) = legal_check(&level, seed) {
            all.push(m);
            break;
        }
    }
    all.extend(replay_check(&level, 7));
    let all: Vec<String> = all.into_iter().map(|m| format!("{path}: {m}")).collect();
    (row, all)
}

/// Runs every level on all cores, in level order.
fn run_all(runs: u64, who: &[Player]) -> Vec<(String, Vec<String>)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
    let mut paths: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path().display().to_string()).filter(|p| p.ends_with(".txt")).filter(|p| std::env::var("ONLY").map_or(true, |o| o.split(',').any(|n| p.ends_with(&format!("{:0>4}.txt", n.trim()))))).collect(); // ONLY=50,51 plays just those
    paths.sort();
    let threads = std::thread::available_parallelism().map_or(8, |n| n.get());
    let chunks: Vec<Vec<String>> = (0..threads).map(|k| paths.iter().skip(k).step_by(threads).cloned().collect()).collect();
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|mine| {
            let who = who.to_vec();
            std::thread::spawn(move || mine.into_iter().map(|p| (p.clone(), run_level(&p, runs, &who))).collect::<Vec<_>>())
        })
        .collect();
    let mut out: Vec<_> = handles.into_iter().flat_map(|h| h.join().unwrap()).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.into_iter().map(|x| x.1).collect()
}

#[test]
fn every_level_keeps_its_invariants() {
    let bad: Vec<String> = run_all(2, &[Player::Random, Player::Greedy, Player::Items, Player::Fair]).into_iter().flat_map(|x| x.1).collect();
    assert!(bad.is_empty(), "{} violations:\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the long report: RUNS=100 cargo test --release --test autoplay -- --ignored --nocapture"]
fn report() {
    let runs: u64 = std::env::var("RUNS").ok().and_then(|r| r.parse().ok()).unwrap_or(100);
    let who: Vec<Player> = match std::env::var("WHO") {
        Ok(w) => w.split(',').map(|n| match n { "random" => Player::Random, "greedy" => Player::Greedy, "planner" => Player::Planner, "items" => Player::Items, _ => Player::Fair }).collect(),
        Err(_) => ALL.to_vec(),
    };
    for (row, bad) in run_all(runs, &who) {
        println!("{row} | violations {}", bad.len());
        for m in bad.iter().take(5) {
            println!("    ! {m}");
        }
    }
}

/// A level's tier from its file: the `hard` line, else "medium" in the header, else easy (intro, practice, relief).
/// The Fair win band each tier must sit in (design/levels.md § Win rates), and the slack for a small RUNS.
fn band(text: &str) -> (&'static str, f32, f32) {
    let hard = text.lines().any(|l| l.trim() == "hard");
    if hard { ("HARD", 0.45, 0.65) } else if text.lines().next().unwrap_or("").contains("medium") { ("medium", 0.70, 0.88) } else { ("easy", 0.85, 1.0) }
}

#[test]
#[ignore = "slow: RUNS=100 cargo test --release --test autoplay tier_matches_fair_band -- --ignored --nocapture"]
fn tier_matches_fair_band() {
    let runs: u64 = std::env::var("RUNS").ok().and_then(|r| r.parse().ok()).unwrap_or(100);
    let slack = 2.5 * 0.5 / (runs as f32).sqrt(); // 2.5 standard errors at 50% (SE = 0.5/sqrt(n))
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../levels");
    let mut bad = Vec::new();
    for n in 14..=100 { // 1-13 were tuned with the greedy bot and have no Fair band yet
        let text = std::fs::read_to_string(format!("{dir}/{n:04}.txt")).unwrap();
        let level = parse(&text).unwrap();
        let mut t = Tally::default();
        (0..runs).for_each(|seed| play(&level, seed, Player::Fair, &mut t));
        let (tier, lo, hi) = band(&text);
        let w = t.wins as f32 / runs as f32;
        if w < lo - slack || w > hi + slack {
            bad.push(format!("level {n} is {tier} (Fair band {:.0}-{:.0}%) but wins {:.0}%", lo * 100.0, hi * 100.0, w * 100.0));
        }
    }
    assert!(bad.is_empty(), "{} levels off their tier:\n{}", bad.len(), bad.join("\n"));
}
