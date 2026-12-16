//! A drag along a row of lockets (#615): which ones the finger crossed, and when a press turns from a tap into a sweep.
//! A press is a sweep only once it leaves the locket it began on, so a rub in place (#1250) never acts as one.
//! Pure, so sweep-to-plant (#616) reuses it: the caller says which lockets count (`over` returns None for the rest).
use super::*;

/// How far (in cells) a press moves before it is a sweep, as on the board.
const THRESHOLD: f32 = 0.3;

pub struct Sweep {
    from: Vec2,
    last: Vec2,
    cell: f32,
    home: usize,
    sweeping: bool,
    crossed: Vec<usize>,
}

impl Sweep {
    /// A press at `at` on a locket that counts (`over` is Some there); None if it isn't on one. `cell` is one locket's pitch.
    pub fn start(at: Vec2, cell: f32, over: impl Fn(Vec2) -> Option<usize>) -> Option<Sweep> {
        over(at).map(|i| Sweep { from: at, last: at, cell, home: i, sweeping: false, crossed: vec![] })
    }

    /// Whether the press has become a sweep (and stays one until release).
    pub fn sweeping(&self) -> bool {
        self.sweeping
    }

    /// The finger is now at `at`: the lockets newly crossed, in order. Nothing until the press has moved past the
    /// threshold and off the locket it began on, then that one first. Samples along the way so a fast flick skips none.
    pub fn feed(&mut self, at: Vec2, over: impl Fn(Vec2) -> Option<usize>) -> Vec<usize> {
        if !self.sweeping {
            if at.distance(self.from) <= THRESHOLD * self.cell || over(at) == Some(self.home) {
                return vec![];
            }
            self.sweeping = true;
            self.last = self.from;
        }
        let steps = (self.last.distance(at) / (self.cell * 0.25)).ceil().max(1.0) as usize;
        let mut fresh = vec![];
        for s in 0..=steps {
            if let Some(i) = over(self.last.lerp(at, s as f32 / steps as f32)).filter(|i| !self.crossed.contains(i)) {
                self.crossed.push(i);
                fresh.push(i);
            }
        }
        self.last = at;
        fresh
    }
}

/// A slow rub (#1250): the finger going back and forth in place. It counts direction changes along either axis, each after
/// at least `step` of travel, and fires on the second inside `RUB_WINDOW` seconds. A sweep is one direction, so it never
/// fires; a rub stays on its locket, so it never starts a sweep (`Sweep::feed`), and callers drop it once one runs.
pub struct Rub {
    edge: [f32; 2],
    dir: [i8; 2],
    turns: Vec<f64>,
}

const RUB_WINDOW: f64 = 1.2;

impl Rub {
    pub fn new(at: Vec2) -> Rub {
        Rub { edge: at.to_array(), dir: [0; 2], turns: vec![] }
    }

    /// The finger is at `at` at time `now`. True when this makes the second turn in the window (then the count starts over).
    pub fn feed(&mut self, at: Vec2, now: f64, step: f32) -> bool {
        for a in 0..2 {
            let d = at[a] - self.edge[a];
            if d.abs() < step {
                continue;
            }
            let s = d.signum() as i8;
            if self.dir[a] != 0 && s != self.dir[a] {
                self.turns.push(now);
            }
            (self.dir[a], self.edge[a]) = (s, at[a]);
        }
        self.turns.retain(|&t| now - t <= RUB_WINDOW);
        let done = self.turns.len() >= 2;
        if done {
            self.turns.clear();
        }
        done
    }
}

/// The locket under `p` that counts (`on[i]`: a ready dinner, a full basket); `centre(i)` is locket i's middle.
pub fn over_locket(on: &[bool], p: Vec2, centre: impl Fn(usize) -> Vec2, reach: f32) -> Option<usize> {
    (0..on.len()).find(|&i| on[i] && p.distance(centre(i)) <= reach)
}

/// Whether the finger is down: a held mouse button, which on a phone also needs a touch.
pub fn finger_down() -> bool {
    crate::drag_held() || is_mouse_button_down(MouseButton::Left) && (cfg!(not(target_os = "android")) || !touches().is_empty())
}

/// Seconds a held breath takes to fill: onboarding's spell and a journey's vow.
pub const HOLD_SECS: f32 = 4.0;

/// Whether a finger that went down within `r` of `c` is still down.
pub fn held_on(c: Vec2, r: f32) -> bool {
    finger_down() && control::press_origin().is_some_and(|p| p.distance(c) < r)
}

/// A held breath's fill after `dt` more seconds; letting go early keeps what it had.
pub fn fill_step(fill: f32, held: bool, dt: f32) -> f32 {
    if held { (fill + dt / HOLD_SECS).min(1.0) } else { fill }
}

/// What one frame of `drive` did.
pub struct Frame {
    /// A press just started a sweep.
    pub began: bool,
    /// The finger lifted this frame: Some(true) if the press had become a sweep, Some(false) if it was a tap.
    pub lifted: Option<bool>,
    /// A sweep is running, or ended this frame (so a count that waits on it doesn't flicker on the lift).
    pub active: bool,
}

/// One frame of the start / feed / release routine for the sweep in `slot`. `press` says a new press may begin one;
/// `pick(i)` acts on each locket the finger newly crosses and returns false to end the sweep there. `at` and `down`
/// are the pointer and `finger_down()`, passed in so tests can drive it.
pub fn drive(slot: &mut Option<Sweep>, press: bool, at: Vec2, down: bool, cell: f32, over: impl Fn(Vec2) -> Option<usize>, mut pick: impl FnMut(usize) -> bool) -> Frame {
    let mut f = Frame { began: false, lifted: None, active: false };
    if slot.is_none() && press {
        *slot = Sweep::start(at, cell, &over);
        f.began = slot.is_some();
        if f.began {
            crate::ui::control::claim_press(); // a press on a locket acts, so its tap is never dead
        }
    } else if let Some(sw) = slot.as_mut() {
        let fresh = if down { sw.feed(at, &over) } else { vec![] };
        let stop = fresh.into_iter().any(|i| !pick(i));
        f.lifted = (!down).then(|| sw.sweeping());
        if stop || !down {
            *slot = None;
        }
    }
    f.active = slot.is_some() || f.lifted.is_some();
    f
}

/// A whole press along `path` (one point a frame, 0.1 s apart) as the Barn and Garden run it (#1250): the sweep, then
/// the rub (on whatever `body` finds), which only counts while no sweep runs and drops the sweep when it fires.
/// (lockets picked, whether it petted).
#[cfg(test)]
pub fn gesture(path: &[Vec2], cell: f32, over: impl Fn(Vec2) -> Option<usize>, body: impl Fn(Vec2) -> Option<usize>) -> (Vec<usize>, bool) {
    let (mut slot, mut rub, mut got, mut petted) = (None, Rub::new(path[0]), vec![], false);
    for (k, &at) in path.iter().enumerate() {
        drive(&mut slot, k == 0, at, true, cell, &over, |i| {
            got.push(i);
            true
        });
        if !slot.as_ref().is_some_and(Sweep::sweeping) && rub.feed(at, k as f64 * 0.1, cell * 0.1) && body(at).is_some() {
            (petted, slot) = (true, None);
        }
    }
    drive(&mut slot, false, path[path.len() - 1], false, cell, &over, |i| {
        got.push(i);
        true
    });
    (got, petted)
}

/// A rub path: from `c`, `reach` out and back along x, twice, ending on `c`.
#[cfg(test)]
pub fn rub_path(c: Vec2, reach: f32) -> Vec<Vec2> {
    [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0].iter().map(|&u| c + vec2(u * reach, 0.0)).collect()
}

/// A straight path from `a` to `b` in ten steps.
#[cfg(test)]
pub fn line_path(a: Vec2, b: Vec2) -> Vec<Vec2> {
    (0..=10).map(|k| a.lerp(b, k as f32 / 10.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rub_past_the_threshold_only_pets_and_a_straight_drag_only_sweeps() {
        let _serial = crate::ui::local::serial();
        assert_eq!(gesture(&rub_path(vec2(50.0, 0.0), 40.0), 100.0, over, over), (vec![], true), "40 px strokes stay on locket 0");
        assert_eq!(gesture(&line_path(vec2(50.0, 0.0), vec2(480.0, 0.0)), 100.0, over, over), (vec![0, 1, 3, 4], false));
    }

    #[test]
    fn a_rub_is_two_turns_inside_a_second_or_so_and_a_sweep_or_a_slow_wander_is_not() {
        let _serial = crate::ui::local::serial();
        let rub = |pts: &[(f32, f64)]| {
            let mut r = Rub::new(vec2(0.0, 0.0));
            pts.iter().any(|&(x, t)| r.feed(vec2(x, 0.0), t, 10.0))
        };
        assert!(rub(&[(15.0, 0.1), (0.0, 0.3), (15.0, 0.5)]), "out, back, out again: two turns");
        assert!(!rub(&[(15.0, 0.1), (0.0, 0.3)]), "one turn is only a flick");
        assert!(!rub(&[(100.0, 0.1), (200.0, 0.3), (300.0, 0.5)]), "a sweep keeps one direction");
        assert!(!rub(&[(15.0, 0.1), (0.0, 0.9), (15.0, 2.2)]), "turns more than 1.2 s apart do not add up");
        assert!(!rub(&[(3.0, 0.1), (0.0, 0.3), (3.0, 0.5)]), "jitter under the step is no stroke");
    }

    // lockets 0..5 on a row, 100 px apart; 2 is not ready
    fn over(p: Vec2) -> Option<usize> {
        let i = (p.x / 100.0).floor();
        (0.0..5.0).contains(&i).then_some(i as usize).filter(|&i| i != 2)
    }

    #[test]
    fn a_press_must_start_on_a_counting_locket() {
        let _serial = crate::ui::local::serial();
        assert!(Sweep::start(vec2(250.0, 0.0), 100.0, over).is_none());
        assert!(Sweep::start(vec2(50.0, 0.0), 100.0, over).is_some());
    }

    #[test]
    fn a_small_move_stays_a_tap_and_a_big_one_sweeps_from_the_start() {
        let _serial = crate::ui::local::serial();
        let mut s = Sweep::start(vec2(50.0, 0.0), 100.0, over).unwrap();
        assert!(s.feed(vec2(70.0, 0.0), over).is_empty() && !s.sweeping());
        assert!(s.feed(vec2(90.0, 0.0), over).is_empty() && !s.sweeping(), "past the threshold but still on its locket: maybe a rub");
        assert_eq!(s.feed(vec2(110.0, 0.0), over), vec![0, 1]);
        assert!(s.sweeping());
    }

    #[test]
    fn a_sweep_collects_each_counting_locket_once_skipping_the_rest_even_in_a_flick() {
        let _serial = crate::ui::local::serial();
        let mut s = Sweep::start(vec2(50.0, 0.0), 100.0, over).unwrap();
        assert_eq!(s.feed(vec2(480.0, 0.0), over), vec![0, 1, 3, 4]);
        assert!(s.feed(vec2(60.0, 0.0), over).is_empty(), "back over them gathers nothing twice");
    }

    #[test]
    fn drive_tells_a_tap_from_a_sweep_keeps_active_on_the_lift_and_stops_when_pick_says_so() {
        let _serial = crate::ui::local::serial();
        let (mut slot, mut got) = (None, vec![]);
        let f = drive(&mut slot, true, vec2(50.0, 0.0), true, 100.0, over, |_| true);
        assert!(f.began && f.active && f.lifted.is_none());
        let f = drive(&mut slot, false, vec2(50.0, 0.0), false, 100.0, over, |_| true);
        assert_eq!((f.lifted, f.active, slot.is_none()), (Some(false), true, true), "a tap");
        drive(&mut slot, true, vec2(50.0, 0.0), true, 100.0, over, |_| true);
        drive(&mut slot, false, vec2(480.0, 0.0), true, 100.0, over, |i| {
            got.push(i);
            true
        });
        assert_eq!(got, vec![0, 1, 3, 4]);
        let f = drive(&mut slot, false, vec2(480.0, 0.0), false, 100.0, over, |_| true);
        assert_eq!((f.lifted, f.active, slot.is_none()), (Some(true), true, true), "a sweep: active on the lift frame");
        assert!(!drive(&mut slot, false, vec2(480.0, 0.0), false, 100.0, over, |_| true).active);
        // pick refusing the first locket ends the sweep there: the slot clears, later lockets are not picked
        drive(&mut slot, true, vec2(50.0, 0.0), true, 100.0, over, |_| true);
        got.clear();
        let f = drive(&mut slot, false, vec2(480.0, 0.0), true, 100.0, over, |i| {
            got.push(i);
            false
        });
        assert!(slot.is_none() && !f.active && f.lifted.is_none());
        assert_eq!(got, vec![0], "the later lockets are not picked");
    }
}
