//! The constellation page change's drawing side (#357). The current part's arrival (`screen::part`) is a transform
//! these wrappers apply to every shape, so a part fades, shrinks and rises with no camera change (that flushes the
//! batch, #313). Modules that draw import these by name, which shadows macroquad's prelude (as `jewel::draw_circle` does).
#![allow(clippy::disallowed_methods)] // the one place that calls macroquad's draw_* (clippy.toml)
use crate::screen::{self, Part};
use crate::{fade, get_time, Jewels, Mock};
use macroquad::models::Vertex;
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy)]
struct Xf {
    id: bool,
    a: f32,
    s: f32,
    c: Vec2,
    dy: f32,
    trace: f32,
    live: bool,
}
const ID: Xf = Xf { id: true, a: 1.0, s: 1.0, c: Vec2::ZERO, dy: 0.0, trace: 1.0, live: true };

thread_local! {
    /// The popup layer's opacity (`screen::Shown::alpha`), multiplied into every shape. Stage alpha reaches everything a
    /// popup draws (all its primitives come through these wrappers), so the layer fades with no render target and no flush (#396).
    static LAYER: Cell<f32> = const { Cell::new(1.0) };
    /// The popup panel's top-centre (part 0), where its star lands and leaves from, and the part being drawn.
    static PANEL: Cell<Option<Vec2>> = const { Cell::new(None) };
    static CUR: Cell<usize> = const { Cell::new(0) };
    static XF: Cell<Xf> = const { Cell::new(ID) };
    /// Back and Close answer taps whatever their part is doing.
    static FORCE: Cell<bool> = const { Cell::new(false) };
    /// Centres of the parts drawn this frame, and of the screen that was leaving (frozen when its exit began).
    static DECL: RefCell<Vec<Vec2>> = const { RefCell::new(Vec::new()) };
    static FROM: RefCell<Vec<Vec2>> = const { RefCell::new(Vec::new()) };
    static WAS_LEAVING: Cell<bool> = const { Cell::new(false) };
    static SEEN_LEAVE: Cell<bool> = const { Cell::new(false) };
}

/// The current part's transform with the popup layer's alpha folded in.
fn cur() -> Xf {
    let mut t = XF.get();
    let l = LAYER.get();
    if l < 1.0 {
        (t.a, t.id) = (t.a * l, false);
    }
    t
}
/// Fades everything drawn from here to `end` (call between `pose` and `unpose`).
pub fn layer(a: f32) {
    LAYER.set(a.clamp(0.0, 1.0));
}

impl Xf {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.c.x + (x - self.c.x) * self.s, self.c.y + (y - self.c.y) * self.s + self.dy)
    }
    fn col(&self, c: Color) -> Color {
        fade(c, self.a)
    }
}

/// Starts a frame. A Stars screen gets `since` (seconds since it came in, or since its exit began when `leaving`); `reduced`
/// motion and every other screen draw plain. SIGILS_PAGE_T=s (test banks) holds a screen's arrival at s seconds into the
/// page change, to shoot it.
pub fn begin(stars: bool, since: f32, leaving: bool, pin: Option<f32>) {
    DECL.with(|d| d.borrow_mut().clear());
    if !stars {
        // a Stars screen arriving after this one has no old parts to fly from
        FROM.with(|f| f.borrow_mut().clear());
    }
    XF.set(ID);
    LAYER.set(1.0);
    PANEL.set(None);
    screen::set_popup(false);
    screen::set_win(false);
    SEEN_LEAVE.set(SEEN_LEAVE.get() || leaving);
    let since = match pin {
        Some(p) if !leaving && SEEN_LEAVE.get() => (p - screen::PART_EXIT).max(0.0),
        _ => since,
    };
    screen::set_arrival(if stars { since } else { f32::INFINITY }, leaving && stars);
}

/// Makes this frame's screen a popup (#358) `since` seconds in (or into its exit): after `begin`. Reduced motion leaves its
/// parts settled. SIGILS_PAGE_T=s holds the popup that follows a page change at s seconds in.
pub fn popup(since: f32, leaving: bool, pin: Option<f32>) {
    screen::set_popup(true);
    let since = match pin {
        Some(p) if !leaving && SEEN_LEAVE.get() => p,
        _ => since,
    };
    screen::set_arrival(if screen::reduced() { f32::INFINITY } else { since }, leaving);
}

/// Makes this frame's popup Win (#359), after `popup`: its parts follow `screen::win_part_at`.
pub fn win() {
    screen::set_win(true);
}

/// Makes `r` the part drawn next: its arrival becomes the transform, and its centre is where a star lands.
/// Parts go in reading order; calling it again with the same `i` moves that part's rect.
pub fn part(i: usize, r: Rect) {
    part_kind(i, r, false)
}
/// A popup's goal: it pops from nothing, with a ring (`ring`).
pub fn goal(i: usize, r: Rect) {
    part_kind(i, r, true)
}
fn part_kind(i: usize, r: Rect, goal: bool) {
    CUR.set(i);
    if i == 0 {
        PANEL.set(Some(vec2(r.center().x, r.y)));
    }
    DECL.with(|d| {
        let mut d = d.borrow_mut();
        let n = d.len().max(i + 1);
        d.resize(n, r.center());
        d[i] = r.center();
    });
    let Part { alpha, scale, dy, trace } = screen::part_kind(i, goal);
    let m = Mock::new().m;
    XF.set(Xf { id: alpha == 1.0 && scale == 1.0 && dy == 0.0 && trace == 1.0, a: alpha, s: scale, c: r.center(), dy: dy * m, trace, live: screen::part_live(i) });
}

/// The current popup goal's expanding ring, 0 when it isn't running, and the current button's shine sweep, 0..1 (1 when settled).
pub fn ring() -> f32 {
    let (since, leaving) = screen::arrival();
    screen::pop_ring(since, leaving, CUR.get())
}
pub fn shine() -> f32 {
    let (since, leaving) = screen::arrival();
    if !screen::popup() || leaving { 1.0 } else { screen::pop_shine(since, CUR.get()) }
}
/// Back to drawing plain, outside any part.
pub fn plain() {
    XF.set(ID);
}
/// How much of the current part's border is drawn, from top-centre both ways (1 when settled).
pub fn trace() -> f32 {
    cur().trace
}
/// True while the current part is faded, where overlapping shapes would show.
pub fn translucent() -> bool {
    cur().a < 1.0
}
/// True when taps can land: the current part has bloomed (or it is Back/Close, which never wait).
pub fn live() -> bool {
    cur().live || FORCE.get()
}
/// Runs `f` with taps live whatever the part is doing, for Back and Close.
pub fn forced<T>(f: impl FnOnce() -> T) -> T {
    let was = FORCE.replace(true);
    let t = f();
    FORCE.set(was);
    t
}

/// Ends the screen's draw: the stars in flight and their constellation lines, then back to plain drawing.
pub fn end(jw: &Jewels, leaving: bool) {
    XF.set(ID);
    LAYER.set(1.0);
    let (since, _) = screen::arrival();
    if !since.is_finite() {
        return;
    }
    if screen::popup() {
        // Win's lights stand in for the falling star, so only its exit has one
        if screen::win_on() && !leaving {
            return;
        }
        return popup_star(jw, since, leaving);
    }
    let to = DECL.with(|d| d.borrow().clone());
    if leaving && !WAS_LEAVING.get() {
        FROM.with(|f| *f.borrow_mut() = to.clone());
    }
    WAS_LEAVING.set(leaving);
    let from = FROM.with(|f| f.borrow().clone());
    let n = if leaving { from.len() } else { to.len() };
    if from.is_empty() || n == 0 || (!leaving && since > screen::PART_ARRIVE) {
        return;
    }
    let m = Mock::new().m;
    let pts: Vec<(Vec2, f32)> = (0..n)
        .map(|i| {
            let src = from[i % from.len()];
            let (k, a) = screen::star_at(since, leaving, i, i >= from.len());
            if leaving {
                return (src, a);
            }
            let (d, dst) = (to[i] - src, to[i]);
            let len = d.length().max(1.0);
            let bend = (std::f32::consts::PI * k).sin() * (30.0 * m).min(len * 0.3);
            (src.lerp(dst, k) + vec2(-d.y, d.x) / len * bend, a)
        })
        .collect();
    let lav = crate::LAVENDER;
    for w in pts.windows(2) {
        let a = 0.45 * w[0].1.min(w[1].1);
        if a > 0.0 {
            macroquad::shapes::draw_line(w[0].0.x, w[0].0.y, w[1].0.x, w[1].0.y, 0.8 * m, fade(lav, a));
        }
    }
    let t = get_time() as f32;
    for (i, &(p, a)) in pts.iter().enumerate().filter(|(_, (_, a))| *a > 0.0) {
        jw.glow(p, 11.0 * m, fade(lav, 0.5 * a));
        crate::jewel::sparkle(p, 4.5 * m, t * 40.0 + i as f32 * 20.0, fade(WHITE, a));
    }
}

/// The popup's star (#358): in, it falls from above the screen (top-right) to the panel's top-centre, with a white trail,
/// and waits there as the thread's start until the thread is out; out, it shoots up and off to the left, with a trail.
fn popup_star(jw: &Jewels, since: f32, leaving: bool) {
    let Some(top) = PANEL.get() else { return };
    let (win, ease_out, ease_in) = (|s: f32, a: f32, d: f32| ((s - a) / d).clamp(0.0, 1.0), |x: f32| 1.0 - (1.0 - x).powi(3), |x: f32| x * x * x);
    let c = 1.8 * Mock::new().m; // the mock's canvas px
    let (from, off) = (vec2(top.x + 42.0 * c, -12.0 * c), vec2(top.x - 18.0 * c, -20.0 * c));
    let at = |a: Vec2, b: Vec2, k: f32| (a.lerp(b, k), a.lerp(b, (k - 0.4).max(0.0)));
    let (head, tail, glow, trail) = if leaving {
        let k = win(since, 0.25, 0.15);
        if since < 0.22 || k >= 1.0 {
            return;
        }
        let (h, t) = at(top, off, ease_in(k));
        (h, t, 1.0, 1.0 - k)
    } else {
        let fa = 1.0 - win(since, 0.3, 0.15);
        if fa <= 0.0 {
            return;
        }
        let (h, t) = at(from, top, ease_out(win(since, 0.0, 0.14)));
        (h, t, fa, fa * (1.0 - win(since, 0.14, 0.12)))
    };
    if trail > 0.0 {
        macroquad::shapes::draw_line(tail.x, tail.y, head.x, head.y, 2.5 * c, fade(WHITE, 0.6 * trail));
    }
    jw.glow(head, 12.0 * c, fade(WHITE, 0.5 * glow));
    crate::jewel::sparkle(head, 6.0 * c, get_time() as f32 * 90.0, fade(WHITE, glow));
}

pub fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, th: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_line(x1, y1, x2, y2, th, c);
    }
    let (a, b) = (t.p(x1, y1), t.p(x2, y2));
    macroquad::shapes::draw_line(a.0, a.1, b.0, b.1, th * t.s, t.col(c));
}
pub fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_rectangle(x, y, w, h, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_rectangle(a.0, a.1, w * t.s, h * t.s, t.col(c));
}
/// Ignores the part transform and the popup layer, for full-screen scrims that fade by their own alpha.
pub fn draw_rectangle_raw(x: f32, y: f32, w: f32, h: f32, c: Color) {
    macroquad::shapes::draw_rectangle(x, y, w, h, c);
}
#[allow(dead_code)] // the wrappers a Page screen will need
pub fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, th: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_rectangle_lines(x, y, w, h, th, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_rectangle_lines(a.0, a.1, w * t.s, h * t.s, th * t.s, t.col(c));
}
#[allow(dead_code)]
pub fn draw_texture(tex: &Texture2D, x: f32, y: f32, c: Color) {
    draw_texture_ex(tex, x, y, c, DrawTextureParams::default());
}
pub fn draw_text(s: impl AsRef<str>, x: f32, y: f32, size: f32, c: Color) -> TextDimensions {
    draw_text_ex(s, x, y, TextParams { font_size: size as u16, color: c, ..Default::default() })
}
pub fn draw_triangle(a: Vec2, b: Vec2, c: Vec2, col: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_triangle(a, b, c, col);
    }
    let q = |v: Vec2| vec2(t.p(v.x, v.y).0, t.p(v.x, v.y).1);
    macroquad::shapes::draw_triangle(q(a), q(b), q(c), t.col(col));
}
pub fn draw_poly(x: f32, y: f32, sides: u8, r: f32, rot: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_poly(x, y, sides, r, rot, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_poly(a.0, a.1, sides, r * t.s, rot, t.col(c));
}
pub fn draw_poly_lines(x: f32, y: f32, sides: u8, r: f32, rot: f32, th: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_poly_lines(x, y, sides, r, rot, th, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_poly_lines(a.0, a.1, sides, r * t.s, rot, th * t.s, t.col(c));
}
pub fn draw_ellipse(x: f32, y: f32, w: f32, h: f32, rot: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_ellipse(x, y, w, h, rot, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_ellipse(a.0, a.1, w * t.s, h * t.s, rot, t.col(c));
}
pub fn draw_ellipse_lines(x: f32, y: f32, w: f32, h: f32, rot: f32, th: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_ellipse_lines(x, y, w, h, rot, th, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_ellipse_lines(a.0, a.1, w * t.s, h * t.s, rot, th * t.s, t.col(c));
}
#[allow(clippy::too_many_arguments)] // macroquad's own signature
pub fn draw_arc(x: f32, y: f32, sides: u8, r: f32, rot: f32, th: f32, arc: f32, c: Color) {
    let t = cur();
    if t.id {
        return macroquad::shapes::draw_arc(x, y, sides, r, rot, th, arc, c);
    }
    let a = t.p(x, y);
    macroquad::shapes::draw_arc(a.0, a.1, sides, r * t.s, rot, th * t.s, arc, t.col(c));
}
pub fn draw_texture_ex(tex: &Texture2D, x: f32, y: f32, c: Color, mut p: DrawTextureParams) {
    let t = cur();
    if !t.id {
        p.dest_size = Some(p.dest_size.or(p.source.map(|s| s.size())).unwrap_or(tex.size()) * t.s);
        let a = t.p(x, y);
        return macroquad::texture::draw_texture_ex(tex, a.0, a.1, t.col(c), p);
    }
    macroquad::texture::draw_texture_ex(tex, x, y, c, p);
}
pub fn draw_mesh(m: &Mesh) {
    let t = cur();
    if t.id {
        return macroquad::models::draw_mesh(m);
    }
    let vertices = m
        .vertices
        .iter()
        .map(|v| {
            let a = t.p(v.position.x, v.position.y);
            Vertex { position: vec3(a.0, a.1, v.position.z), color: [v.color[0], v.color[1], v.color[2], (v.color[3] as f32 * t.a) as u8], ..*v }
        })
        .collect();
    macroquad::models::draw_mesh(&Mesh { vertices, indices: m.indices.clone(), texture: m.texture.clone() });
}
pub fn draw_text_ex(s: impl AsRef<str>, x: f32, y: f32, mut p: TextParams) -> TextDimensions {
    let t = cur();
    if t.id {
        return macroquad::text::draw_text_ex(s, x, y, p);
    }
    let a = t.p(x, y);
    p.font_scale *= t.s;
    p.color = t.col(p.color);
    macroquad::text::draw_text_ex(s, a.0, a.1, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_without_stars_forgets_the_old_parts() {
        let from = || FROM.with(|f| f.borrow().len());
        FROM.with(|f| *f.borrow_mut() = vec![Vec2::ZERO; 3]);
        begin(true, 0.1, false, None);
        assert_eq!(from(), 3);
        begin(false, 0.1, false, None);
        assert_eq!(from(), 0);
        screen::set_arrival(f32::INFINITY, false);
    }
}
