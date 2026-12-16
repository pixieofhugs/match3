//! UI kit 5 (#404): one look per control state. A control is handed a `State` and calls `paint` with its own shape, so
//! Selected, Disabled, Locked and Soon look the same on a pill, a locket, a tile and a row. Change a look here and
//! every screen follows. A press squashes the control (`squash`); `control::tap` starts it and ticks.
use crate::ui::{icon::{self, MOON_GLOW}, text::Style, theme::*};
use crate::ui::local::Local;
use crate::*;

/// What a control is doing. `Disabled` and `Locked` carry the line a tap says (#230); `Locked` may carry the level that
/// opens it; `Soon` is not made yet.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum State<'a> {
    #[default]
    Normal,
    /// Picked from a set: a rose ring and glow (gold is for earned things, #596).
    Selected,
    /// The 60 ms squash (a live press shows it by itself; this is for a still picture of it).
    Pressed,
    Disabled { why: &'a str },
    Locked { why: &'a str, at_level: Option<u32> },
    /// Locked until her moon (#879) reaches `at`: the same look, worded "level N". Its tap line is the caller's.
    Moon { at: Option<u32> },
    Soon,
}

/// A timestamp for "never happened": far enough back that every fade-out has finished.
pub const NEVER: f64 = -9.0;

/// What a tap on a `Soon` control says.
pub const SOON_WHY: &str = "i'm still making that one! ✨";

/// The outline a state is painted on.
#[derive(Clone, Copy)]
pub enum Shape {
    Round(Vec2, f32),
    Rrect(Rect, f32),
}

impl Shape {
    fn rect(self) -> Rect {
        match self {
            Shape::Round(c, r) => Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r),
            Shape::Rrect(r, _) => r,
        }
    }
    fn grown(self, by: f32) -> Shape {
        match self {
            Shape::Round(c, r) => Shape::Round(c, r + by),
            Shape::Rrect(r, rad) => Shape::Rrect(grow(r, by), rad + by),
        }
    }
    fn fill(self, c: Color) {
        match self {
            Shape::Round(p, r) => draw_circle(p.x, p.y, r, c),
            Shape::Rrect(r, rad) => rrect_fill(r, rad, |_| c),
        }
    }
    fn ring(self, w: f32, c: Color) {
        match self {
            Shape::Round(p, r) => draw_circle_lines(p.x, p.y, r, w, c),
            Shape::Rrect(r, rad) => outline(&rrect_points(r, rad), w, c),
        }
    }
}

impl<'a> State<'a> {
    /// Why a tap can't act, if it can't.
    pub fn why(self) -> Option<&'a str> {
        match self {
            State::Disabled { why } | State::Locked { why, .. } => Some(why),
            State::Soon => Some(SOON_WHY),
            _ => None,
        }
    }
    /// The control's draw scale about its tap centre `c`: the live squash, or a held one for `Pressed`.
    pub fn scale(self, c: Vec2) -> f32 {
        if self == State::Pressed { PRESS_TO } else { squash(c) }
    }
    /// Selected's glow, for a control that draws it under its face (a tile, so the glow doesn't wash its words);
    /// `paint` draws it too when given a `jw`.
    pub fn under(self, jw: Option<&Jewels>, shape: Shape, m: f32) {
        if let (State::Selected, Some(jw)) = (self, jw) {
            let r = shape.rect();
            jw.glow(r.center(), r.w.max(r.h) * 0.9 + 40.0 * m, GLOW_SELECTED.with_alpha(0.4));
        }
    }
    /// Paints this state over a control of `shape` (`jw` for the glow, when the control has one). `Normal` and
    /// `Pressed` draw nothing: the control's own face is their look.
    pub fn paint(self, jw: Option<&Jewels>, shape: Shape, m: f32) {
        match self {
            State::Selected => {
                self.under(jw, shape, m);
                shape.grown(4.5 * m).ring(1.5 * m, SELECTED);
            }
            // the veil is the control's own shape, not a pill laid over it
            State::Disabled { .. } => shape.grown(1.0 * m).fill(HALO_DARK.with_alpha(0.55)),
            State::Locked { .. } | State::Moon { .. } | State::Soon => {
                let r = shape.rect();
                let wide = r.w > 1.6 * r.h;
                shape.grown(1.0 * m).fill(LOCKED_TINT.with_alpha(if wide { 1.0 } else { 0.62 }));
                self.lock_mark(r, m);
            }
            State::Normal | State::Pressed => {}
        }
    }

    /// Draw the glyph and caption on a control whose face is already dimmed in its own shape.
    pub(crate) fn lock_mark(self, r: Rect, m: f32) {
        let (glyph, tint, word) = match self {
            State::Locked { at_level, .. } => (icon::Icon::Locked, WHITE, at_level.map(|n| format!("Challenge {n}"))),
            State::Moon { at } => (icon::Icon::Locked, WHITE, at.map(|n| format!("level {n}"))),
            State::Soon => (icon::Icon::Moon(icon::Phase::CRESCENT), MOON_GLOW, Some("soon".into())),
            _ => return,
        };
        let wide = r.w > 1.6 * r.h;
        let size = 12.0f32.max(12.0 * m); // no text under 12 px
        if wide {
            let g = (r.h * 0.45).max(18.0 * m);
            let w = word.as_ref().map_or(0.0, |w| crate::ui::text::measure(Style::Caption.px(size), w) + 6.0 * m);
            let x = r.center().x - (g + w) * 0.5;
            icon::draw(glyph, vec2(x + g * 0.5, r.center().y), g, tint);
            if let Some(w) = word {
                text(Style::Caption.px(size).tint(WHITE), &w, vec2(x + g + 6.0 * m, r.center().y + size * 0.35), 0.0);
            }
        } else {
            let tall = r.h > 56.0 * m; // a small round face (a locket) keeps the glyph alone
            icon::draw(glyph, r.center() - vec2(0.0, if word.is_some() && tall { 5.0 * m } else { 0.0 }), r.w.min(r.h) * 0.5, tint);
            if let Some(w) = word.filter(|_| tall) {
                text(Style::Caption.px(size).tint(WHITE), &w, vec2(r.center().x, r.bottom() - 7.0 * m), 0.5);
            }
        }
    }
}

/// How far a press squashes a control, and how long the squash takes (#404).
const PRESS_TO: f32 = 0.95;
const SQUASH_SECS: f64 = 0.06;
const SETTLE_SECS: f64 = 0.14;

static PRESS: Local<Option<(Vec2, f64)>> = Local::new(None);

/// A tap landed on the control centred at `c`: its squash starts. Called by `control::tap` only.
pub(crate) fn press(c: Vec2) {
    press_at(c, get_time());
}

pub(super) fn press_at(c: Vec2, time: f64) {
    crate::ui::control::claim_press();
    PRESS.set(Some((c, time)));
}

/// The scale of the control centred at `c` (within a few px: a charm sways): 1 at rest, down to 0.95 over 60 ms, then
/// back with a small overshoot.
pub fn squash(c: Vec2) -> f32 {
    match PRESS.get() {
        Some((p, t0)) if p.distance(c) < 6.0 => squash_at(get_time() - t0),
        _ => 1.0,
    }
}

/// The squash curve, `t` seconds after the press.
pub fn squash_at(t: f64) -> f32 {
    if t < 0.0 {
        1.0
    } else if t < SQUASH_SECS {
        1.0 - (1.0 - PRESS_TO) * (t / SQUASH_SECS) as f32
    } else if t < SQUASH_SECS + SETTLE_SECS {
        let u = ((t - SQUASH_SECS) / SETTLE_SECS) as f32;
        1.0 - (1.0 - PRESS_TO) * (1.0 - u) + 0.03 * (u * std::f32::consts::PI).sin()
    } else {
        1.0
    }
}

/// `r` scaled by `s` about its centre.
pub fn scaled(r: Rect, s: f32) -> Rect {
    Rect::new(r.center().x - r.w * s / 2.0, r.center().y - r.h * s / 2.0, r.w * s, r.h * s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_squashes_to_95_in_60_ms_then_overshoots_and_settles() {
        let _serial = crate::ui::local::serial();
        assert_eq!(squash_at(-1.0), 1.0);
        assert!((squash_at(0.06) - 0.95).abs() < 1e-4);
        assert!(squash_at(0.03) < 1.0 && squash_at(0.03) > 0.95);
        assert!((6..20).any(|i| squash_at(i as f64 / 100.0) > 1.0), "a small overshoot");
        assert!((squash_at(0.2) - 1.0).abs() < 1e-4 && squash_at(5.0) == 1.0);
    }

    #[test]
    fn only_blocked_states_say_why() {
        let _serial = crate::ui::local::serial();
        assert_eq!(State::Normal.why(), None);
        assert_eq!(State::Selected.why(), None);
        assert_eq!(State::Disabled { why: "no" }.why(), Some("no"));
        assert_eq!(State::Locked { why: "lv 3", at_level: Some(3) }.why(), Some("lv 3"));
        assert_eq!(State::Soon.why(), Some(SOON_WHY));
    }
}
