//! A goal's art (gem or blocker) and the centred gem-and-label line the popups use (#406, from main.rs).
use crate::*;

/// The pitch for `n` items whose centres span at most `span`, never wider than `max`.
pub(crate) fn fit_step(max: f32, n: usize, span: f32) -> f32 {
    max.min(span / n.saturating_sub(1).max(1) as f32)
}
/// The scale that brings a line `w` wide down to `max` (never up).
pub(crate) fn shrink_to(w: f32, max: f32) -> f32 {
    (max / w).min(1.0)
}
/// How wide a `gem_run` line is at `size`, given how wide `tw` says a string is.
pub(crate) fn run_width(tw: &dyn Fn(&str, f32) -> f32, head: &str, items: &[(GoalIcon, String)], size: f32) -> f32 {
    let gap = size * 0.9;
    let hw = if head.is_empty() { -gap } else { tw(head, size) };
    hw + items.iter().map(|(_, s)| gap + size * 1.1 + size * 0.3 + tw(s, size)).sum::<f32>()
}
/// A centred line no wider than `max_w`: `head`, then each goal as its gem sigil and a label.
pub(crate) fn gem_run(jw: &Jewels, at: Vec2, head: &str, items: &[(GoalIcon, String)], pen: Pen, max_w: f32) {
    let width = |size: f32| run_width(&|s, z| measure(pen.px(z), s), head, items, size);
    let size = pen.size * shrink_to(width(pen.size), max_w);
    let pen = pen.px(size);
    let (icon, gap, total) = (size * 1.1, size * 0.9, width(size));
    let hw = if head.is_empty() { -gap } else { measure(pen, head) };
    let mut x = at.x - total / 2.0;
    if !head.is_empty() {
        text(pen, head, vec2(x, at.y), 0.0);
    }
    x += hw + gap;
    for (k, (c, s)) in items.iter().enumerate() {
        goal_icon(jw, *c, vec2(x + icon / 2.0, at.y - size * 0.35), icon / 2.0, get_time() as f32, 4300 + k as u32);
        x += icon + size * 0.3;
        text(pen, s, vec2(x, at.y), 0.0);
        x += measure(pen, s) + gap;
    }
}
/// What a goal looks like: a colour's gem, or a blocker's art.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GoalIcon {
    Gem(u8),
    Blocker(&'static str),
}
/// A goal's art inside a circle of radius `r` (the blocker art is a little larger than its gem).
pub(crate) fn goal_icon(jw: &Jewels, g: GoalIcon, c: Vec2, r: f32, now: f32, seed: u32) {
    let h = r * 1.3;
    match g {
        GoalIcon::Gem(k) => jw.draw(k, c, r, now, seed, Pose::default()),
        GoalIcon::Blocker("clouds") => jw.cloud(c, h * 0.8, 1, now, seed),
        GoalIcon::Blocker("frost") => {
            jw.frost(c, h * 0.8, 2, now, seed);
            for a in 0..3 {
                let t = a as f32 * std::f32::consts::PI / 3.0; // three crossing strokes: a snowflake
                let d = vec2(t.cos(), t.sin()) * h * 0.5;
                blockers::light_path(&[c - d, c + d], (r * 0.09).max(1.0), blockers::ICE, WHITE);
            }
        }
        GoalIcon::Blocker("seeds") => jw.star_seed(c, h, blockers::SEED_SHOWN, now, seed, 1.0),
        GoalIcon::Blocker("ribbons") => {
            jw.draw(5, c, r * 0.7, now, seed, Pose::default());
            jw.ribbon(c, h, now, seed);
        }
        GoalIcon::Blocker("jars") => jw.jar(c, h * 0.95, 3, 3, now, seed),
        GoalIcon::Blocker("stones") => jw.stone(c, h * 0.95, now, seed),
        GoalIcon::Blocker("brambles") => jw.bramble(c, h * 0.95, now, seed),
        // the tower's art hangs below its centre, so lift it
        GoalIcon::Blocker(_) => jw.tower(c - vec2(0.0, r * 0.4), h * 0.6, 8, now, seed),
    }
}
