//! [RUNS=200] cargo run --release --example winrate -- levels/*.txt
fn main() {
    let runs = std::env::var("RUNS").ok().and_then(|r| r.parse().ok()).unwrap_or(200);
    for path in std::env::args().skip(1) {
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| coven_core::parse(&t)) {
            Ok(level) => println!("{path}: bot wins {:.1}% of {runs} games", 100.0 * coven_core::win_rate(&level, runs)),
            Err(e) => println!("{path}: {e}"),
        }
    }
}
