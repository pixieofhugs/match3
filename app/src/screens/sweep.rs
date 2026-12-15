//! A drag along a row of lockets (#615): which ones the finger crossed, and when a press turns from a tap into a sweep.
//! Pure, so sweep-to-plant (#616) reuses it: the caller says which lockets count (`over` returns None for the rest).
use super::*;

/// How far (in cells) a press moves before it is a sweep, as on the board.
const THRESHOLD: f32 = 0.3;

pub struct Sweep {
    from: Vec2,
    last: Vec2,
    cell: f32,
    sweeping: bool,
    crossed: Vec<usize>,
}

impl Sweep {
    /// A press at `at` on a locket that counts (`over` is Some there); None if it isn't on one. `cell` is one locket's pitch.
    pub fn start(at: Vec2, cell: f32, over: impl Fn(Vec2) -> Option<usize>) -> Option<Sweep> {
        over(at).map(|_| Sweep { from: at, last: at, cell, sweeping: false, crossed: vec![] })
    }

    /// Whether the press has become a sweep (and stays one until release).
    pub fn sweeping(&self) -> bool {
        self.sweeping
    }

    /// The finger is now at `at`: the lockets newly crossed, in order. Nothing until the press has moved past the
    /// threshold, then the one it started on first. Samples along the way so a fast flick skips none.
    pub fn feed(&mut self, at: Vec2, over: impl Fn(Vec2) -> Option<usize>) -> Vec<usize> {
        if !self.sweeping {
            if at.distance(self.from) <= THRESHOLD * self.cell {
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

/// The locket under `p` that counts (`on[i]`: a ready dinner, a full basket); `centre(i)` is locket i's middle.
pub fn over_locket(on: &[bool], p: Vec2, centre: impl Fn(usize) -> Vec2, reach: f32) -> Option<usize> {
    (0..on.len()).find(|&i| on[i] && p.distance(centre(i)) <= reach)
}

/// Whether the finger is down: a held mouse button, which on a phone also needs a touch.
pub fn finger_down() -> bool {
    crate::drag_held() || is_mouse_button_down(MouseButton::Left) && (cfg!(not(target_os = "android")) || !touches().is_empty())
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(s.feed(vec2(90.0, 0.0), over), vec![0]);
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
