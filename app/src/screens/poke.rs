//! Tapping Bumbleina wherever a screen draws her (#234, #278): a face swap (`bumbleina::poke`), sparkles round her,
//! a soft chime and one line in the shared bubble. Taps inside the cooldown get the sparkles and nothing else.
use super::*;
use coven_meta::copy::{Bumbleina, POKES};

/// Seconds between lines.
const COOLDOWN: f32 = 3.0;
/// How long a sparkle burst lasts.
const BURST: f32 = 1.2;

#[derive(Default)]
struct State {
    /// Line numbers not yet said this round; refilled when empty.
    bag: Vec<usize>,
    /// The last line said and when.
    last: Option<(usize, f32)>,
    /// When the current sparkle burst began, and a count that varies its scatter.
    burst: Option<(f32, u32)>,
}

impl State {
    const fn new() -> Self {
        Self { bag: Vec::new(), last: None, burst: None }
    }
}

static POKE: Local<State> = Local::new(State::new());

/// The next line of `n`: each once per round in a shuffled order, and never the one just said at a round's seam.
/// `roll(k)` picks 0..k.
fn next_line(bag: &mut Vec<usize>, n: usize, last: Option<usize>, mut roll: impl FnMut(usize) -> usize) -> usize {
    if bag.is_empty() {
        *bag = (0..n).collect();
    }
    let mut i = roll(bag.len());
    if bag.len() == n && n > 1 && Some(bag[i]) == last {
        i = (i + 1) % n; // a fresh round never opens with the line that closed the last
    }
    bag.swap_remove(i)
}

/// Call once a frame on any screen that draws her, after the screen is drawn. `figure` is the part of her a tap can
/// reach, in screen px (keep it clear of buttons); the bubble and sparkles are placed from it.
pub fn at(me: &Bumbleina, figure: Rect) {
    at_with(me, figure, &POKES);
}

/// `at` with this screen's own lines (#470).
pub fn at_with(me: &Bumbleina, figure: Rect, lines: &[&str]) {
    let now = get_time() as f32;
    if control::hotspot(figure) {
        POKE.with(|s| {
            let s = &mut *s.borrow_mut();
            s.burst = Some((now, s.burst.map_or(0, |b| b.1 + 1)));
            if s.last.is_some_and(|l| now - l.1 < COOLDOWN) {
                hold_bubble(); // only the sparkle: her line stays up
                return;
            }
            s.bag.retain(|&i| i < lines.len()); // a bag left by a screen with more lines
            let n = next_line(&mut s.bag, lines.len(), s.last.map(|l| l.0), |k| rand::gen_range(0, k));
            s.last = Some((n, now));
            bumbleina::poke(now);
            sfx::play("tap-reaction");
            speak(&me.cleaned().fill(lines[n]), vec2(figure.right() + 60.0 * Mock::new().m, figure.y + 0.75 * figure.h)); // the bubble sits right of her (mock SpeechBubbleB)
        });
    }
    sparkles(now, figure);
}

fn sparkles(now: f32, figure: Rect) {
    let Some((at, seed)) = POKE.with(|s| s.borrow().burst) else { return };
    let u = (now - at) / BURST;
    if u >= 1.0 {
        return;
    }
    let size = (figure.h / (265.0 * Mock::new().m)).max(0.6); // Main's old mirror figure (265 mock px) is the reference
    for i in 0..9u32 {
        let (a, b) = (jewel::hash(seed * 31 + i, 1), jewel::hash(seed * 31 + i, 2));
        let local = ((u - a * 0.3) / 0.7).clamp(0.0, 1.0); // staggered starts
        let grow = (local * std::f32::consts::PI).sin(); // 0 -> 1 -> 0
        let ang = (i as f32 + b) / 9.0 * TAU;
        let c = figure.center() + vec2(ang.cos() * 0.61 * figure.w, ang.sin() * 0.42 * figure.h);
        jewel::sparkle(c - vec2(0.0, 10.0 * local * size * Mock::new().m), (10.0 + 10.0 * b) * grow * size * Mock::new().m, 45.0 * local, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_once_per_round_and_no_repeat_at_the_seam() {
        let _serial = crate::ui::local::serial();
        for seed in 0..40usize {
            let (mut bag, mut said, mut x) = (vec![], Vec::<usize>::new(), seed * 7 + 1);
            let mut roll = |k: usize| {
                x = x.wrapping_mul(1103515245).wrapping_add(12345);
                (x >> 8) % k
            };
            for _ in 0..4 * 9 {
                let last = said.last().copied();
                said.push(next_line(&mut bag, 9, last, &mut roll));
            }
            for round in said.chunks(9) {
                let mut r = round.to_vec();
                r.sort();
                assert_eq!(r, (0..9).collect::<Vec<_>>(), "a round repeated a line: {said:?}");
            }
            assert!(said.windows(2).all(|w| w[0] != w[1]), "back-to-back repeat: {said:?}");
        }
    }
}
