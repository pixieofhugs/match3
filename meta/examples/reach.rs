//! The recipe web's reach (#866): how many recipes are cookable at each player level, and how often 3 random crops from
//! the seeds open when the Kitchen wakes cook one of them. `cargo run -q -p coven-meta --example reach`
use coven_meta::barn::{Animal, Barn, Stage};
use coven_meta::garden::Species;
use coven_meta::kitchen::{wakes, Dish, Ingredient};
use coven_meta::xp::seed_open;

fn main() {
    // every animal moved in the level it arrived
    let grown = |l: u32| Barn { stages: Animal::ALL.map(|a| if l >= a.arrives() { Stage::Home } else { Stage::Empty }), ..Default::default() };
    let recipes: Vec<Dish> = Dish::ALL.into_iter().filter(|d| !d.ingredients().is_empty()).collect();
    println!("{} recipes", recipes.len());
    for level in 1..=10 {
        println!("level {level:>2}: {:>2} cookable", recipes.iter().filter(|d| d.open(level, Some(&grown(level)), true)).count());
    }
    let level = wakes();
    let pool: Vec<Species> = Species::ALL.into_iter().filter(|&s| seed_open(s, level, true)).collect();
    let open: Vec<&Dish> = recipes.iter().filter(|d| d.open(level, Some(&grown(level)), true)).collect();
    let n = pool.len();
    let hits = (0..n * n * n)
        .filter(|&k| {
            let held = [pool[k % n], pool[k / n % n], pool[k / n / n]];
            open.iter().any(|d| d.ingredients().iter().all(|i| matches!(i, Ingredient::Plant(s) if held.contains(s))))
        })
        .count();
    println!("level {level} (the Kitchen wakes): {n} seeds open; 3 random crops cook a plant-only recipe {:.0}% of the time", 100.0 * hits as f64 / (n * n * n) as f64);
}
