//! `cargo run -p coven-meta --example readout -- events.log [utc_offset_hours]`: one line per day of the focus/break lifecycle.
use coven_meta::readout::readout;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let text = std::fs::read_to_string(a.first().expect("usage: readout events.log [utc_offset_hours]")).expect("read the log");
    let offset = a.get(1).map_or(0, |h| (h.parse::<f64>().expect("hours") * 3600.0) as i64);
    for (day, d) in readout(&text, offset) {
        if d.sessions == 0 {
            continue;
        }
        let share = 100 * d.down_secs / d.set_secs.max(1);
        println!("day {day}: {} sessions, {} focus min, {share}% face-down, break set {} min, back gaps {:?} s, {} charms", d.sessions, d.focus_min, d.break_min, d.back_gaps, d.charms);
    }
}
