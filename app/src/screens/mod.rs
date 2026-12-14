//! The Focus, Home, Care and First-run screens, one module each (design/ui/README.md).
//! Each `draw` paints its screen to the mockup and returns the tap it saw; routes live in `screen.rs`.
//! Pieces only these screens share live here; the house frame and goal art are in `ui/frame.rs` and `ui/goal.rs`.
use crate::*;

pub mod apps;
pub mod bank_empty;
pub mod barn;
pub mod bloom;
pub mod board;
pub mod body_charms;
pub mod break_over;
pub mod caves;
pub mod create;
pub mod editor;
pub mod feed;
pub mod focus_done;
pub mod focus_run;
pub mod focus_setup;
pub mod gallery;
mod last_cast;
mod parts;
pub mod road;
pub use parts::*;
pub mod garden;
pub mod herbarium;
pub mod hud;
pub mod house_map;
pub mod intro;
pub mod journal;
pub mod kitchen;
pub mod level_start;
pub mod lose;
pub mod main_screen;
pub mod pause;
pub mod onboard;
pub mod place;
pub mod poke;
pub mod pot_sheet;
pub mod reunion;
pub mod settings;
pub mod stop_nudge;
pub mod stats;
pub mod sweep;
pub mod thoughts;
pub mod win;

pub use coven_meta::garden::{name as colour_name, GEM_NAMES, MANA};
pub use crate::ui::voice::*;

/// A filled quad whose near edge `a`–`b` is `ca` and far edge `c`–`d` is `cd` (corners in order a, b, c, d).
fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, ca: Color, cd: Color) {
    let v = |p: Vec2, col: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col);
    draw_mesh(&Mesh { vertices: vec![v(a, ca), v(b, ca), v(c, cd), v(d, cd)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

/// The spec's plate: a radial gradient centred 36% down, out to the farthest corner (CSS `circle` default).
pub fn plate() {
    let (w, h) = (screen_width(), screen_height());
    let c = vec2(w / 2.0, h * 0.36);
    let far = vec2(w / 2.0, h * 0.64).length();
    let stops = [(0.0, PLATE_GLOW), (0.42, PILL_DARK), (0.75, PLATE_DEEP), (1.0, PLATE_EDGE)];
    let n = 48;
    for s in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (s[0], s[1]);
        for i in 0..n {
            let (a, b) = (Vec2::from_angle(i as f32 * TAU / n as f32), Vec2::from_angle((i + 1) as f32 * TAU / n as f32));
            quad(c + a * far * t0, c + b * far * t0, c + b * far * t1, c + a * far * t1, c0, c1);
        }
    }
}

/// An `.sv` panel turned `deg` about its centre (`written`'s card).
fn sv_turned(r: Rect, rad: f32, m: f32, deg: f32) {
    let (c, rot) = (r.center(), Vec2::from_angle(deg.to_radians()));
    let turn = |pts: Vec<Vec2>| -> Vec<Vec2> { pts.into_iter().map(|p| c + rot.rotate(p - c)).collect() };
    let fill = |pts: &[Vec2], col: Color| {
        for i in 0..pts.len() {
            draw_triangle(c, pts[i], pts[(i + 1) % pts.len()], col);
        }
    };
    fill(&turn(rrect_points(r, rad)), PANEL);
    star_edge(r, rad, m, false, deg); // a note is never a screen's hero frame, so no corner sparkles (#601)
}

/// Something written down (the journal recall on Main), never her speech, which is `voice::cloud` (#405): a turned
/// frame holding left-aligned lines. `lines` are (style, text, size, colour, baseline below the top), in mockup px.
pub fn written(k: &Mock, r: Rect, deg: f32, lines: &[(Style, &str, f32, Color, f32)]) {
    let m = k.m;
    sv_turned(r, 16.0 * m, m, deg);
    for &(style, s, size, col, dy) in lines {
        ui::text::text_turned(style.px(size * m).tint(col), s, r.center(), vec2(-r.w / 2.0 + 11.0 * m, -r.h / 2.0 + dy * m), deg);
    }
}

/// Bumbleina's want (#14) in her words, from assets/bumbleina.txt.
pub fn wish(me: &coven_meta::copy::Bumbleina, lines: &coven_meta::journal::Lines, save: &coven_meta::Save) -> String {
    save.want.map(|w| me.fill(&lines.want(w))).unwrap_or_default()
}

/// Bumbleina's arched picture frame: a `.sv` with a round top and a lavender glow inside.
fn arch(jw: &Jewels, r: Rect, m: f32) {
    sv(r, r.w / 2.0, m);
    jw.glow(vec2(r.center().x, r.y + r.h * 0.35), r.w * 0.75, GLOW_LAVENDER.with_alpha(0.3));
}

/// Light rays turning about `at` once every 60s (Bloom, ElementIntro).
fn rays(at: Vec2, width: f32, len: f32, now: f32) {
    for i in 0..9 {
        let a = (i as f32 * 40.0).to_radians() + now * TAU / 60.0;
        let (d, n) = (Vec2::from_angle(a + TAU / 4.0), Vec2::from_angle(a) * width / 2.0);
        quad(at - n, at + n, at + n + d * len, at - n + d * len, SILVER_LINE.with_alpha(0.22), SILVER_LINE.with_alpha(0.0));
    }
}

/// A bottom sheet whose top edge is at mockup y `top`; it runs past the bottom so only its top corners show.
fn sheet(k: &Mock, top: f32) {
    sv(k.r(0.0, top, 390.0, 900.0 - top), 28.0 * k.m, k.m);
}

/// A tap on the dimmed area above a sheet whose top edge is `top` (mockup px) closes it like the ×, unless something
/// is mid-edit (a half-done pick). `pressed()` is false while the sheet slides in, so the opening tap can't close it.
/// That leans on `tap_now()` in main.rs holding taps while `SHOWN.get().1` (a transition is busy); change one, check the other.
/// Taps in `keep` (screen px, e.g. Bumbleina's poke area) don't count.
fn outside_tap(k: &Mock, top: f32, mid_edit: bool, keep: Rect) -> bool {
    !mid_edit && pressed() && outside(pointer(), k.p(0.0, top).y, keep)
}

fn outside(p: Vec2, sheet_y: f32, keep: Rect) -> bool {
    p.y < sheet_y && !keep.contains(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_is_the_dimmed_area_minus_keep() {
        let none = Rect::default();
        assert!(outside(vec2(10.0, 99.0), 100.0, none));
        assert!(!outside(vec2(10.0, 100.0), 100.0, none));
        let her = Rect::new(135.0, 46.0, 120.0, 50.0); // a tap on her pokes, never closes (#278)
        assert!(!outside(vec2(195.0, 70.0), 100.0, her));
        assert!(outside(vec2(20.0, 70.0), 100.0, her));
    }

    /// WCAG contrast ratio of two opaque colours.
    fn contrast(a: Color, b: Color) -> f32 {
        let lum = |c: Color| {
            let f = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn selected_pill_text_is_readable() {
        assert!(contrast(WHITE, TAB_TOP) >= 4.5, "{}", contrast(WHITE, TAB_TOP));
        assert!(contrast(WHITE, TAB_BOT) >= 4.5);
    }
}

/// `n` cream rays `len` long, turning slowly about `c`.
pub fn cream_rays(c: Vec2, len: f32, n: usize, a: f32, t: f32) {
    for i in 0..n {
        let ang = i as f32 * TAU / n as f32 + t * 0.08;
        let (d, side) = (Vec2::from_angle(ang), Vec2::from_angle(ang + TAU / 4.0) * len * 0.06);
        draw_triangle(c + side, c - side, c + d * len * (0.8 + 0.2 * (t * 1.3 + i as f32).sin()), fade(CREAM_GLOW, a * 0.22));
    }
}
