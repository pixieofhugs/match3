//! cargo run --release --example winrate -- levels/*.txt
fn main() {
    for path in std::env::args().skip(1) {
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| coven_core::parse(&t)) {
            Ok(level) => println!("{path}: bot wins {:.0}% of 200 games", 100.0 * coven_core::win_rate(&level, 200)),
            Err(e) => println!("{path}: {e}"),
        }
    }
}
