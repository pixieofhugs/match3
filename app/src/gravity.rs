//! The board resolves a gravity wave in 220 ms. Short drops can touch down and
//! start settling while their taller neighbours are still in flight.
use crate::jewel::{keys, Pose};
use coven_core::Step;
use macroquad::prelude::*;

pub const WAVE: f32 = 0.22;

#[derive(Clone)]
pub struct Paths {
    pub offsets: Vec<Vec2>,
    pub shuffle: bool,
}

/// Starting offsets in cells, indexed by destination. New pieces enter a column
/// in their final order, one row apart. A shuffle can also move sideways or up.
pub fn paths(step: &Step, width: usize) -> Paths {
    let tile = |i: usize| vec2((i % width) as f32, (i / width) as f32);
    let mut offsets = vec![Vec2::ZERO; step.after.len()];
    for &(from, to) in &step.falls {
        offsets[to] = tile(from) - tile(to);
    }
    let mut new_per_column = vec![0; width];
    for &i in &step.spawned {
        new_per_column[i % width] += 1;
    }
    for &i in &step.spawned {
        offsets[i].y = -(new_per_column[i % width] as f32);
    }
    // A teacup twirl also permutes the board, but only an automatic reshuffle
    // has the reshuffled flag. Every nontrivial permutation moves a piece back.
    let shuffle = step.reshuffled || step.falls.iter().any(|&(from, to)| from > to);
    Paths { offsets, shuffle }
}

fn flight(rows: f32) -> f32 {
    (0.11 * rows.sqrt()).min(WAVE)
}

#[derive(Clone, Copy)]
pub struct Landing {
    pub age: f32,
    // Zero uses the original pop for a newly created power piece or a reshuffle.
    rows: f32,
}

impl Landing {
    pub fn pop(age: f32) -> Self {
        Self { age, rows: 0.0 }
    }

    pub fn on_contact(rows: f32, wave_time: f32) -> Self {
        Self {
            rows,
            age: (wave_time - flight(rows)).max(0.0),
        }
    }

    pub fn pose(self, calm: bool) -> Pose {
        let mut pose = Pose::default();
        let u = self.age / 0.32;
        if self.rows == 0.0 {
            pose.sx = keys(u, &[(0.0, 1.2), (0.35, 0.92), (0.7, 1.03), (1.0, 1.0)]);
            pose.sy = keys(u, &[(0.0, 0.78), (0.35, 1.1), (0.7, 0.98), (1.0, 1.0)]);
        } else if !calm {
            let depth = (0.06 + 0.065 * self.rows).min(0.36);
            let squash = depth
                * keys(
                    u,
                    &[
                        (0.0, 0.0),
                        (0.10, 1.0),
                        (0.38, -0.36),
                        (0.68, 0.08),
                        (1.0, 0.0),
                    ],
                );
            pose.sy = 1.0 - squash;
            pose.sx = 1.0 + squash * 0.86;
        }
        pose
    }
}

/// Offset in cells and pose at this instant of the wave.
pub fn sample(start: Vec2, t: f32, shuffle: bool, calm: bool) -> (Vec2, Pose) {
    if start == Vec2::ZERO {
        return (start, Pose::default());
    }
    if shuffle {
        let u = (t / WAVE).clamp(0.0, 1.0);
        return (
            start * (1.0 - u * u),
            Pose {
                sx: 0.9,
                sy: 1.12,
                ..Default::default()
            },
        );
    }
    let rows = -start.y;
    let duration = flight(rows);
    if t >= duration {
        return (Vec2::ZERO, Landing::on_contact(rows, t).pose(calm));
    }
    let u = t / duration;
    let mut pose = Pose::default();
    if !calm {
        // Speed rises throughout the fall. Release the stretch just before contact.
        let speed = 2.0 * rows * u / duration;
        let stretch =
            (0.0048 * speed).min(0.29) * (1.0 - crate::ui::light::ease((u - 0.84) / 0.16));
        pose.sy += stretch;
        pose.sx = pose.sy.recip();
    }
    (start * (1.0 - u * u), pose)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_teacup_twirl_keeps_its_sideways_paths_and_new_gems_enter_in_column_order() {
        let _serial = crate::ui::local::serial();
        let mut step = Step {
            after: vec![coven_core::Cell::Empty; 9],
            ..Default::default()
        };
        step.falls = vec![(7, 3), (3, 7)];
        let twirl = paths(&step, 3);
        assert!(twirl.shuffle);
        assert_eq!(twirl.offsets[3], vec2(1.0, 1.0));
        step.falls = vec![(1, 7)];
        step.spawned = vec![4, 1, 0];
        let drops = paths(&step, 3);
        assert!(!drops.shuffle);
        assert_eq!(drops.offsets[1], drops.offsets[4]);
        assert_eq!(
            (drops.offsets[0].y, drops.offsets[4].y, drops.offsets[7].y),
            (-1.0, -2.0, -2.0)
        );
    }

    #[test]
    fn a_short_drop_is_settling_while_a_tall_one_is_still_falling() {
        let _serial = crate::ui::local::serial();
        let (short, soft) = sample(-Vec2::Y, 0.142, false, false);
        let (tall, stretch) = sample(-4.0 * Vec2::Y, 0.142, false, false);
        assert_eq!(short, Vec2::ZERO);
        assert!(tall.y < -1.0 && stretch.sy > 1.0);
        assert!(Landing::on_contact(4.0, WAVE + 0.032).pose(false).sy < soft.sy && soft.sy < 1.0);
        let at_end = sample(-Vec2::Y, WAVE, false, false).1;
        assert_eq!(at_end.sy, Landing::on_contact(1.0, WAVE).pose(false).sy);
        assert_eq!(sample(-4.0 * Vec2::Y, 0.142, false, true).1.sy, 1.0);
    }
}
