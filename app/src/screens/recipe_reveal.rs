//! The first-harvest recipe reveal (#866): over the dimmed place her cloud says "new recipe!", the harvested crop and its
//! partners sit as bubbles, threads of gold light join them into the dish and its name settles under it; then the page
//! flies to the pantry locket (#1173). A tap anywhere skips ahead, then closes. Under reduced motion there
//! are no threads and no flight: the picture sits until a tap.
use super::place::{ease, pop};
use super::*;
use crate::plants::Plants;
use crate::ui::motion;
use coven_meta::garden::Species;
use coven_meta::kitchen::Dish;

/// When the page leaves for the book, and how long it flies.
const FLY_AT: f32 = 4.4;
const FLY_LEN: f32 = 0.8;
/// A tap this soon after it opens is the harvest's own and doesn't close it.
const GUARD: f32 = 0.4;

/// The reveal's own state, owned by main and handed in each frame (#1722). The Garden and the Caves both harvest into
/// it and both draw it, so neither owns it.
pub struct RecipeRevealUi {
    /// The reveals waiting, oldest first: the first one shows once the harvest settles.
    queue: Vec<(Species, Dish)>,
    /// When the first one began (negative: not yet).
    start: f64,
    /// Desktop testing: the reveal held `t` seconds in.
    pinned: Option<f32>,
}

impl Default for RecipeRevealUi {
    fn default() -> Self {
        Self { queue: Vec::new(), start: -1.0, pinned: None }
    }
}

/// A first harvest of `s` taught `d`.
pub fn push(ui: &mut RecipeRevealUi, s: Species, d: Dish) {
    ui.queue.push((s, d));
}

/// Desktop testing: holds the reveal of `s`'s recipe `d` `t` seconds in, to shoot it.
pub fn pin(ui: &mut RecipeRevealUi, t: f32, s: Species, d: Dish) {
    ui.pinned = Some(t);
    push(ui, s, d);
}

/// Whether a reveal is waiting or playing.
pub fn showing(ui: &RecipeRevealUi) -> bool {
    !ui.queue.is_empty()
}

/// Ends the reveal at the front of the queue.
fn next(ui: &mut RecipeRevealUi) {
    ui.queue.remove(0);
    ui.start = -1.0;
}

/// What a tap `t` seconds in does: skips ahead to the page's flight (the new `t`), or None to close it. Under reduced
/// motion there is no flight, so a tap closes it.
fn tap(t: f32, still: bool) -> Option<f32> {
    (!still && t < FLY_AT).then_some(FLY_AT)
}

/// Draws the front of the queue over the screen and handles its taps.
pub fn draw(ui: &mut RecipeRevealUi, jw: &Jewels, k: &Mock, art: [&Plants; 3], pantry: Vec2) {
    let Some((_, d)) = ui.queue.first().copied() else { return };
    if ui.start < 0.0 {
        ui.start = get_time();
    }
    let (m, now) = (k.m, get_time() as f32);
    let t = ui.pinned.unwrap_or_else(|| (get_time() - ui.start) as f32);
    let still = motion::reduced();
    let fly = if still { f32::INFINITY } else { FLY_AT };
    let live = ui.pinned.is_none();
    if live && t > GUARD && ui::control::any_tap() {
        ui::control::claim_press();
        match tap(t, still) {
            Some(at) => ui.start = get_time() - at as f64,
            None => next(ui),
        }
        return;
    }
    if live && !still && t >= FLY_AT + FLY_LEN {
        return next(ui);
    }
    let dim = ease(t / 0.3) * if t >= fly { 1.0 - ease((t - fly) / FLY_LEN) } else { 1.0 };
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(SCRIM, 0.8 * dim));

    let ins = d.ingredients();
    let n = ins.len();
    let dish_at = k.p(195.0, 560.0);
    let bub = |j: usize| k.p(195.0 + (j as f32 - (n as f32 - 1.0) / 2.0) * 100.0, 330.0);
    if t < fly {
        // her cloud, the bubbles, the threads, then the dish and its name
        let say = k.r(105.0, 150.0, 180.0, 54.0);
        let g = if still { 1.0 } else { pop(t, 0.2, 0.4) };
        if g > 0.0 {
            let c = say.center();
            let shown = Rect::new(c.x - say.w * g / 2.0, c.y - say.h * g / 2.0, say.w * g, say.h * g);
            super::cloud(k, shown, &["new recipe!"], shown.y + 15.0 * m * g, k.p(195.0, 300.0));
        }
        for (j, &i) in ins.iter().enumerate() {
            let c = bub(j);
            let b = if still { 1.0 } else { pop(t, 0.5 + 0.18 * j as f32, 0.4) };
            if b <= 0.0 {
                continue;
            }
            let r = 32.0 * m * b;
            jw.glow(c, r * 2.0, fade(GLOW_GOLD, 0.25));
            ui::light::dot(c, r + 2.0 * m, fade(WHITE, 0.9));
            ui::light::dot(c, r, PEARL);
            super::kitchen::ingredient(art, i, c, r * 1.5);
            if !still {
                // a thread of gold light from the bubble down to the dish, each a little after the last
                let u = ease(t - 1.0 - 0.12 * j as f32);
                let (from, to) = (c + vec2(0.0, r + 4.0 * m), dish_at - vec2(0.0, 50.0 * m));
                let ctrl = vec2((c.x + dish_at.x) / 2.0, c.y + 110.0 * m);
                let pts: Vec<Vec2> = (0..=16).map(|s| { let v = s as f32 / 16.0; from.lerp(ctrl, v).lerp(ctrl.lerp(to, v), v) }).collect();
                let tip = ui::light::light(&pts, u, STAR_GOLD, 1.0, m);
                if u > 0.0 && u < 1.0 {
                    jewel::sparkle(tip, 8.0 * m, now * 90.0, WHITE);
                }
            }
        }
        let landed = if still { 1.0 } else { pop(t, 2.2, 0.5) };
        if landed > 0.0 {
            jw.glow(dish_at - vec2(0.0, 30.0 * m), 110.0 * m * landed, fade(GLOW_GOLD, 0.3));
            super::kitchen::dish_fit(d, dish_at, 150.0 * m * landed, 120.0 * m * landed, 1.0);
            let a = if still { 1.0 } else { ease((t - 2.5) / 0.5) };
            text(Style::PopupTitle.px(22.0 * m).tint(fade(WHITE, a)), d.name(), dish_at + vec2(0.0, 52.0 * m), 0.5);
        }
    } else if !still {
        // the page, a little cream card with the dish, flies to the pantry's locket, where the screen keeps its recipes
        let bk = pantry;
        let u = ((t - fly) / FLY_LEN).clamp(0.0, 1.0);
        let from = dish_at - vec2(0.0, 20.0 * m);
        let ctrl = vec2(k.p(0.0, 0.0).x + 10.0 * m, dish_at.y + 80.0 * m);
        let p = from.lerp(ctrl, ease(u)).lerp(ctrl.lerp(bk, ease(u)), ease(u));
        let s = 1.0 - 0.6 * ease(u);
        let pg = Rect::new(p.x - 44.0 * s * m, p.y - 56.0 * s * m, 88.0 * s * m, 112.0 * s * m);
        let mount = ease(u / 0.32);
        if mount > 0.0 {
            rrect_fill(Rect::new(pg.x - 1.5 * m, pg.y - 1.5 * m, pg.w + 3.0 * m, pg.h + 3.0 * m), 6.0 * m, |_| fade(OUTLINE, mount));
            rrect_fill(pg, 5.0 * m, |v| fade(mix(PAGE_TOP, PAGE_FOOT, v), mount));
            jewel::sparkle(vec2(pg.right(), pg.y), 9.0 * m, now * 120.0, fade(WHITE, mount));
        }
        // The same plate lifts from its resting place and scales down to its illustration on the page.
        let base = p + vec2(0.0, (20.0 + 8.0 * mount) * s * m);
        super::kitchen::dish_fit(d, base, (150.0 - 74.0 * mount) * s * m, (120.0 - 60.0 * mount) * s * m, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_skips_to_the_flight_then_closes_and_under_reduced_motion_closes_at_once() {
        let mut ui = RecipeRevealUi::default();
        assert_eq!(tap(1.0, false), Some(FLY_AT), "moving: the first tap skips to the page's flight");
        assert_eq!(tap(FLY_AT + 0.1, false), None, "moving: a tap in the flight closes it");
        assert_eq!(tap(1.0, true), None, "reduced motion: a tap closes the still picture");
        push(&mut ui, Species::Corn, Dish::CornChowder);
        assert!(showing(&ui));
        next(&mut ui);
        assert!(!showing(&ui), "closed: it does not come back (the save marked it taught when it was queued)");
        assert!(ui.start < 0.0);
    }
}
