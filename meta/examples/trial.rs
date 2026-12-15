//! `cargo run -p coven-meta --example trial -- events.log [utc_offset_hours]`: the #906 pay-rate trial, one row per arm.
//! Decision rule: the arm with the most focus minutes a day that doesn't read "wanted more"; ties go to more face-down breaks, not more levels.
use coven_meta::{readout::readout, trial::{arm_days, day_stats}};
use std::collections::BTreeMap;

#[derive(Default)]
struct Arm {
    days: u32,
    sessions: u32,
    focus_min: u32,
    play_min: u64,
    pressure: u32,
    face_down: u32,
    left: u32,
    breaks: u32,
    feel: [u32; 3],
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let text = std::fs::read_to_string(a.first().expect("usage: trial events.log [utc_offset_hours]")).expect("read the log");
    let offset = a.get(1).map_or(0, |h| (h.parse::<f64>().expect("hours") * 3600.0) as i32);
    let mut arms: BTreeMap<u16, Arm> = BTreeMap::new();
    let counted = arm_days(&text, offset);
    for (day, d) in readout(&text, offset as i64) {
        // no sessions, or a day outside the 21-day window or with a session from before `rate=`: in no arm
        if !counted.contains(&day) {
            continue;
        }
        let (Some(rate), 1..) = (d.rate, d.sessions) else { continue };
        let s = day_stats(&text, day, offset);
        let t = arms.entry(rate).or_default();
        t.days += 1;
        t.sessions += d.sessions;
        t.focus_min += d.focus_min;
        t.play_min += s.play_min;
        t.pressure += s.empty + s.after_empty;
        t.face_down += d.face_down_breaks;
        t.left += d.left;
        t.breaks += d.breaks;
        t.feel.iter_mut().zip(s.feel).for_each(|(a, b)| *a += b);
    }
    println!("rate  days  focus min/day  sessions/day  play min per focus min  one-more-turn/day  face-down breaks/day  breaks left early  feel: more / right / too much");
    for (rate, t) in arms {
        let n = t.days as f64;
        println!(
            "{:>4.1}  {:>4}  {:>13.1}  {:>12.1}  {:>22.2}  {:>17.1}  {:>20.1}  {:>5} of {}  {:>9} / {} / {}",
            rate as f64 / 10.0,
            t.days,
            t.focus_min as f64 / n,
            t.sessions as f64 / n,
            t.play_min as f64 / t.focus_min.max(1) as f64,
            t.pressure as f64 / n,
            t.face_down as f64 / n,
            t.left,
            t.breaks,
            t.feel[0],
            t.feel[1],
            t.feel[2]
        );
    }
}
