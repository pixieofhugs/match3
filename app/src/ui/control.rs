//! UI kit 4 (#403): one of each control. A control is a small struct whose `draw` paints it and returns a `Response`,
//! and every one answers taps through `tap`, so the tick and the hit size (at least `MIN_HIT` mock px) match on every
//! screen. `header` is the one screen header (#594). A guard test (`app/tests/controls_only_in_kit.rs`) keeps hand-made
//! buttons, titles and raw tap rects from growing in the screens.
use crate::screens::why_not;
use crate::*;

/// What a control saw this frame: `tapped` when a tap landed and it acts, `blocked` when a tap landed but it can't (it
/// has already said why, #230).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Response {
    pub tapped: bool,
    pub blocked: bool,
}

/// The smallest a tap target gets each way, in mock px (README: "Tap targets").
pub const MIN_HIT: f32 = 44.0;

/// `r` grown about its centre to at least `min` each way.
pub fn min_hit(r: Rect, min: f32) -> Rect {
    let (w, h) = (r.w.max(min), r.h.max(min));
    Rect::new(r.center().x - w / 2.0, r.center().y - h / 2.0, w, h)
}

thread_local!(static ASLEEP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Runs `f` with every tap asleep while `on`: a popup that lets a moment pass before it listens.
pub fn asleep<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = ASLEEP.replace(on);
    let t = f();
    ASLEEP.set(was);
    t
}

/// The one tap path: a press on `r`, grown to `MIN_HIT`. It ticks (#91); with `why` it can't act, and says why instead.
pub fn tap(r: Rect, why: Option<&str>) -> Response {
    if ASLEEP.get() || !(pressed() &&
 min_hit(r, MIN_HIT * Mock::new().m).contains(pointer())) {
        return Response::default();
    }
    match why {
        Some(why) => {
            why_not(why);
            Response { tapped: false, blocked: true }
        }
        None => {
            TICK.set(true);
            Response { tapped: true, blocked: false }
        }
    }
}

/// A tap on `r` that acts. True when tapped.
pub fn tapped(r: Rect) -> bool {
    tap(r, None).tapped
}

/// A tap on `r` that can't act: says `why`. True when it was tapped.
pub fn blocked(r: Rect, why: &str) -> bool {
    tap(r, Some(why)).blocked
}

/// The square a round button answers taps in.
pub fn round_hit(c: Vec2, r: f32) -> Rect {
    Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r)
}

/// The one header (#594): the back locket at the left (left out on a screen with no way back), the title centred in
/// Cinzel capitals, and an optional counter at the right: a mana rune and its count. True when back is tapped.
pub fn header(jw: &Jewels, k: &Mock, title: &str, back: bool, counter: Option<(u8, u32)>) -> bool {
    let (m, now) = (k.m, get_time() as f32);
    let tap = back && RoundButton::back(k.p(40.0, 45.0)).draw(jw).tapped;
    let title = title.to_lowercase(); // Cinzel Decorative's lower case is its even capitals; its upper case has swash initials
    text(Style::ScreenTitle.fit(&title, 230.0 * m), &title, k.p(195.0, 56.0), 0.5);
    if let Some((mana, n)) = counter {
        let rune = k.p(326.0, 45.0);
        jw.glow(rune, 30.0 * m, fade(LIGHT[mana as usize], 0.35 + 0.1 * (now * 2.0).sin()));
        jw.draw(mana, rune, 14.0 * m, now, 0, Pose::default());
        text(Style::Body.px(20.0 * m).tint(SILVER), &n.to_string(), vec2(k.p(352.0, 45.0).x, k.p(0.0, 52.0).y), 0.5);
    }
    tap
}

/// Back and Close: the blue gem locket (#431) with the icon on its face, one size everywhere. Back sits at the left of
/// every full screen (in `header`); Close only on the popups over the board.
pub struct RoundButton {
    c: Vec2,
    icon: Icon,
}

impl RoundButton {
    /// The radius, mock px.
    pub const R: f32 = 21.0;
    pub fn back(c: Vec2) -> Self {
        RoundButton { c, icon: Icon::Back }
    }
    pub fn close(c: Vec2) -> Self {
        RoundButton { c, icon: Icon::Close }
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let r = Self::R * Mock::new().m;
        stage::forced(|| Locket::new(self.c, r, Gem::SKY).draw(jw, &|c| icon::draw(self.icon, c, 0.85 * r, SILVER)))
    }
}

/// The spec's pill buttons: `primary` is pink with a lip and a shimmer, `secondary` dark with a silver stroke. The label
/// shrinks to fit. A blocked pill is dimmed and says why when tapped.
pub struct Pill<'a> {
    r: Rect,
    label: &'a str,
    primary: bool,
    scale: f32,
    why: Option<&'a str>,
}

impl<'a> Pill<'a> {
    pub fn primary(r: Rect, label: &'a str) -> Self {
        Pill { r, label, primary: true, scale: 1.0, why: None }
    }
    pub fn secondary(r: Rect, label: &'a str) -> Self {
        Pill { primary: false, ..Pill::primary(r, label) }
    }
    /// Draws at `s` times the mock size (lip, rings and label): the small "go" pills in bubbles and popovers.
    pub fn scale(self, s: f32) -> Self {
        Pill { scale: s, ..self }
    }
    /// Can't act now: dimmed, and a tap says `why`.
    pub fn blocked(self, why: Option<&'a str>) -> Self {
        Pill { why, ..self }
    }
    pub fn draw(&self) -> Response {
        self.paint();
        tap(self.r, self.why)
    }
    /// The pill without its tap, for a button whose tap is taken elsewhere (a bubble's go).
    pub fn paint(&self) {
        let (r, m, now) = (self.r, Mock::new().m * self.scale, get_time() as f32);
        let rad = r.h / 2.0;
        let dark = OUTLINE;
        if self.primary {
            rrect_fill(Rect::new(r.x - 4.5 * m, r.y - 4.5 * m + 5.0 * m, r.w + 9.0 * m, r.h + 9.0 * m), rad + 4.5 * m, |_| dark); // the lip
        }
        outline(&rrect_points(grow(r, 3.75 * m), rad + 3.75 * m), 1.5 * m, SILVER_LINE.with_alpha(if self.primary { 0.6 } else { 0.5 }));
        rrect_fill(grow(r, 3.0 * m), rad + 3.0 * m, |_| dark);
        if self.primary {
            rrect_fill(r, rad, |t| if t < 0.45 { mix(PINK_HI, PINK, t / 0.45) } else { mix(PINK, PINK_LO, (t - 0.45) / 0.55) });
            // the shimmer sweeps across every 3.6s
            let sweep = (now / 3.6).fract() * 1.6 - 0.3;
            let (x0, x1) = ((r.x + r.w * sweep).max(r.x + rad), (r.x + r.w * (sweep + 0.08)).min(r.right() - rad - r.h * 0.3));
            if x1 > x0 {
                let (t, b, k) = (r.y + r.h * 0.1, r.y + r.h * 0.9, r.h * 0.3); // a slanted band
                let c = WHITE.with_alpha(0.22);
                draw_triangle(vec2(x0 + k, t), vec2(x1 + k, t), vec2(x0, b), c);
                draw_triangle(vec2(x1 + k, t), vec2(x1, b), vec2(x0, b), c);
            }
        } else {
            rrect_fill(r, rad, |_| PILL_DARK);
        }
        outline(&rrect_points(r, rad), 2.0 * m, if self.primary { WHITE } else { SILVER });
        let pen = if self.primary { Style::Button.px(18.0 * m) } else { Style::Body.px(17.0 * m).tint(SILVER) };
        text_mid(pen.fit(self.label, r.w - 48.0 * m), self.label, r.center(), 0.5);
        if self.why.is_some() {
            rrect_fill(grow(r, 5.0 * m), r.h / 2.0 + 5.0 * m, |_| HALO_DARK.with_alpha(0.55));
        }
    }
}

/// The main action (#363): the house ribbon on a soft pink glow, a white sparkle drifting along it every 3.2s. Below
/// full `lit` it is darkened, glowless and can't be tapped (a Cast fading up, #458).
pub struct Ribbon<'a> {
    r: Rect,
    label: &'a str,
    pen: Pen,
    lit: f32,
}

impl<'a> Ribbon<'a> {
    pub fn new(r: Rect, label: &'a str) -> Self {
        Ribbon { r, label, pen: Style::Ribbon.into(), lit: 1.0 }
    }
    pub fn pen(self, pen: Pen) -> Self {
        Ribbon { pen, ..self }
    }
    pub fn lit(self, lit: f32) -> Self {
        Ribbon { lit, ..self }
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let (r, m, now) = (self.r, Mock::new().m, get_time() as f32);
        if self.lit < 1.0 {
            ribbon_lit(r, self.label, self.pen, self.lit);
            return Response::default();
        }
        jw.glow(r.center(), 150.0 * m, GLOW_PINK.with_alpha(0.25));
        ribbon(r, self.label, self.pen);
        // the popup's arrival ends with a soft white band sweeping across the button (#358)
        let sh = stage::shine();
        if sh > 0.0 && sh < 1.0 {
            let (bw, x0) = (r.w * 0.3, r.x - r.w * 0.3 + (r.w * 1.3) * sh);
            let (a, b) = (x0.max(r.x), (x0 + bw).min(r.right()));
            if b > a {
                draw_rectangle(a, r.y + 2.0 * m, b - a, r.h - 4.0 * m, WHITE.with_alpha(0.35 * (sh * std::f32::consts::PI).sin()));
            }
        }
        let u = (now / 3.2).fract();
        let a = (u * std::f32::consts::PI).sin();
        jewel::sparkle(vec2(r.x + r.w * (0.18 + 0.64 * u), r.y + r.h * 0.28), 7.0 * m * a, 0.0, WHITE.with_alpha(0.9 * a));
        tap(r, None)
    }
}

/// A pink banner with notched ends and its title in Cinzel (the spec's `.ribbon`): a title, not a button.
pub fn ribbon(r: Rect, label: &str, pen: impl Into<Pen>) {
    ribbon_lit(r, label, pen, 1.0);
}

/// `ribbon` at `lit` 0 (darkened) to 1 (full colour), for one that fades up.
pub fn ribbon_lit(r: Rect, label: &str, pen: impl Into<Pen>, lit: f32) {
    let n = r.w * 0.07;
    let (l, y) = (r.x, r.center().y);
    let shade = |c: Color| mix(c, PILL_DARK, 0.6 * (1.0 - lit));
    let (top, bot) = (shade(PINK), shade(PINK_LO));
    // one mesh, so the notched ends are clean triangles; colour runs top to bottom
    let v = |x: f32, vy: f32, c: Color| Vertex::new(x, vy, 0.0, 0.0, 0.0, c);
    let (rr, b, mid) = (r.right(), r.bottom(), mix(top, bot, 0.5));
    let vertices = vec![v(l, r.y, top), v(rr, r.y, top), v(rr - n, y, mid), v(rr, b, bot), v(l, b, bot), v(l + n, y, mid)];
    draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 5, 5, 2, 3, 5, 3, 4], texture: None });
    text_mid(pen.into().tint(shade(WHITE)).drop_tint(shade(PINK_DROP)), label, r.center(), 0.5);
}

/// What a charm's face shows. Add a kind here for a new charm; its gem tint and glyph live in `Charm::draw`.
#[derive(Clone, Copy, PartialEq)]
pub enum CharmKind {
    /// Sky, with pause bars, or a play triangle while paused.
    Pause(bool),
    /// Violet, with a sealed sparkle.
    End,
    /// Mint, with a white leaf.
    Leaf,
    /// Sky, with a star wand.
    Wand,
    /// A satchel item's own art (LevelStart's charms).
    Item(usize),
    /// An empty, locked satchel slot.
    Slot,
}

/// A round silver charm hanging from a garland at `hook` on a short thread, swaying a little, with a shine and its
/// caption under it. Every charm sways the same: change it here and Pause, Lose, BankEmpty, FocusRun, FocusDone and
/// LevelStart all change.
pub struct Charm<'a> {
    kind: CharmKind,
    hook: Vec2,
    r: f32,
    label: &'a str,
    phase: f32,
    why: Option<&'a str>,
}

impl<'a> Charm<'a> {
    pub fn new(kind: CharmKind, hook: Vec2, r: f32, label: &'a str) -> Self {
        Charm { kind, hook, r, label, phase: 0.0, why: None }
    }
    /// A satchel item `k` as a charm, captioned with its name.
    pub fn item(k: usize, hook: Vec2, r: f32) -> Self {
        Charm::new(CharmKind::Item(k), hook, r, NAMES[k])
    }
    /// Its sway and twinkle start `phase` radians along, so a row doesn't swing in step.
    pub fn phase(self, phase: f32) -> Self {
        Charm { phase, ..self }
    }
    /// Can't act now: a tap says `why`.
    pub fn blocked(self, why: Option<&'a str>) -> Self {
        Charm { why, ..self }
    }
    /// Where its face hangs this frame.
    pub fn centre(&self) -> Vec2 {
        let (m, t) = (Mock::new().m, get_time() as f32);
        self.hook + vec2((t * 1.3 + self.phase).sin() * 2.0 * m, 14.0 * m + self.r)
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let (m, t, r, hook) = (Mock::new().m, get_time() as f32, self.r, self.hook);
        let c = self.centre();
        draw_line(hook.x, hook.y, c.x, c.y - r - 6.0 * m, 1.5 * m, fade(SILVER, 0.8));
        draw_circle_lines(c.x, c.y - r - 3.5 * m, 3.5 * m, 1.5 * m, SILVER); // the jump ring
        let face = match self.kind {
            CharmKind::Pause(_) | CharmKind::Wand => GEMS[4],
            CharmKind::End => GEMS[5],
            CharmKind::Leaf => GEMS[3],
            CharmKind::Item(_) | CharmKind::Slot => SILVER,
        };
        match self.kind {
            CharmKind::Item(k) => jw.item(k, c, r, t),
            CharmKind::Slot => {
                draw_circle(c.x, c.y, r, SLOT_DARK.with_alpha(0.9));
                dotted(&circle_pts(c, r, 64), 4.0 * m, 0.75 * m, fade(SILVER, 0.6));
                icon::draw(Icon::Locked, c, 1.26 * r, WHITE);
            }
            _ => {
                jw.glow(c, r * 1.6, fade(face, 0.35));
                draw_circle(c.x, c.y, r + 4.5 * m, OUTLINE);
                draw_circle(c.x, c.y, r + 2.5 * m, SILVER_PALE);
                draw_circle(c.x, c.y, r, NIGHT_FACE);
                draw_circle(c.x - 0.18 * r, c.y - 0.22 * r, r * 0.7, fade(mix(NIGHT_FACE, face, 0.35), 0.9));
                draw_circle_lines(c.x, c.y, r - 3.0 * m, 1.0 * m, fade(face, 0.6));
                glyph(self.kind, c, face, m);
                draw_arc(c.x, c.y, 32, r - 5.0 * m, 205.0, 2.5 * m, 50.0, fade(WHITE, 0.6)); // its shine
            }
        }
        jewel::sparkle(c + vec2(0.72, -0.72) * r, 6.0 * m, 0.0, fade(WHITE, 0.6 + 0.4 * (t * 2.4 + self.phase).sin()));
        let pen = Style::CharmLabel.px(14.0 * m).tint(SILVER);
        text(pen.fit(self.label, 2.0 * r + 40.0 * m), self.label, vec2(c.x, c.y + r + 22.0 * m), 0.5);
        tap(Rect::new(c.x - r - 8.0 * m, c.y - r - 10.0 * m, 2.0 * r + 16.0 * m, 2.0 * r + 40.0 * m), self.why) // narrower than the satchel's 75 px hooks
    }
}

/// A metal charm's white glyph on its face `c` (tinted `face`).
fn glyph(f: CharmKind, c: Vec2, face: Color, m: f32) {
    match f {
        CharmKind::Pause(false) => {
            for dx in [-6.0, 6.0] {
                let x = c.x + dx * m;
                draw_line(x, c.y - 9.0 * m, x, c.y + 9.0 * m, 5.0 * m, WHITE);
                draw_circle(x, c.y - 9.0 * m, 2.5 * m, WHITE);
                draw_circle(x, c.y + 9.0 * m, 2.5 * m, WHITE);
            }
        }
        CharmKind::Pause(true) => draw_triangle(c + vec2(-6.0, -10.0) * m, c + vec2(-6.0, 10.0) * m, c + vec2(11.0, 0.0) * m, WHITE),
        CharmKind::End => {
            jewel::sparkle(c, 13.0 * m, 0.0, WHITE);
            draw_circle(c.x, c.y, 2.5 * m, face);
        }
        CharmKind::Leaf => {
            // a leaf: two arcs from the stem to the tip, with a midrib
            let (base, tip) = (c + vec2(-8.0, 10.0) * m, c + vec2(9.0, -11.0) * m);
            let (mid, n) = ((base + tip) / 2.0, vec2(0.7, 0.7) * 7.0 * m);
            let side = |sgn: f32, u: f32| base.lerp(tip, u) + n * sgn * (u * std::f32::consts::PI).sin();
            for sgn in [-1.0, 1.0] {
                for j in 0..8 {
                    let (a, b) = (side(sgn, j as f32 / 8.0), side(sgn, (j + 1) as f32 / 8.0));
                    draw_triangle(mid, a, b, WHITE);
                }
            }
            draw_line(base.x - 3.0 * m, base.y + 3.0 * m, tip.x, tip.y, 1.5 * m, face);
        }
        CharmKind::Wand => {
            let (a, b) = (c + vec2(-9.0, 10.0) * m, c + vec2(4.0, -3.0) * m);
            draw_line(a.x, a.y, b.x, b.y, 3.0 * m, WHITE);
            jewel::sparkle(c + vec2(6.0, -6.0) * m, 13.0 * m, 0.0, WHITE);
        }
        CharmKind::Item(_) | CharmKind::Slot => {}
    }
}

/// A round action locket of radius `r` at `c`, lit in `GEMS[gem]`: a breathing glow, a ring of tiny stars turning round
/// it (`ring`, on by default: a picker row wears it only on its picked one), a silver rim, the gem-tinted face with
/// `inside` drawn on it, a shine, and its label under.
#[derive(Clone, Copy)]
pub struct Locket<'a> {
    c: Vec2,
    r: f32,
    gem: usize,
    ring: bool,
    label: &'a str,
}

impl<'a> Locket<'a> {
    pub fn new(c: Vec2, r: f32, gem: usize) -> Self {
        Locket { c, r, gem, ring: true, label: "" }
    }
    pub fn ring(self, ring: bool) -> Self {
        Locket { ring, ..self }
    }
    pub fn label(self, label: &'a str) -> Self {
        Locket { label, ..self }
    }
    pub fn draw(&self, jw: &Jewels, inside: &dyn Fn(Vec2)) -> Response {
        let (Locket { c, r, gem, ring, label }, m, now) = (*self, Mock::new().m, get_time() as f32);
        let breathe = 0.9 + 0.1 * (now * 1.8 + c.x * 0.01).sin();
        jw.glow(c, r * if ring { 2.2 } else { 1.8 } * breathe, fade(LIGHT[gem], if ring { 0.5 } else { 0.3 }));
        for i in 0..if ring { 8 } else { 0 } {
            let q = c + Vec2::from_angle(i as f32 * TAU / 8.0 + now * 0.35) * (r + if r < 30.0 * m { 6.0 } else { 9.0 } * m);
            draw_circle(q.x, q.y, if i % 2 == 0 { 1.6 } else { 1.0 } * m, fade(WHITE, 0.55 + 0.35 * (now * 2.0 + i as f32).sin()));
        }
        draw_circle(c.x, c.y, r + 3.0 * m, OUTLINE);
        draw_circle(c.x, c.y, r + 1.5 * m, SILVER_PALE);
        draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, GEMS[gem], 0.28));
        draw_circle(c.x - 0.2 * r, c.y - 0.25 * r, r * 0.66, fade(mix(NIGHT_FACE, GEMS[gem], 0.45), 0.9));
        draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT[gem], 0.6));
        inside(c);
        draw_arc(c.x, c.y, 32, r - 4.0 * m, 200.0, 2.2 * m, 55.0, fade(WHITE, 0.55)); // its shine
        if !label.is_empty() {
            text(Style::CharmLabel.px(if r > 50.0 * m { 16.0 } else { 14.0 } * m).tint(SILVER), label, vec2(c.x, c.y + r + 24.0 * m), 0.5);
        }
        tap(round_hit(c, r + 10.0 * m), None)
    }
}

/// A place's picker row of lockets (`screens/place.rs`): the centre of slot `i`, 74 mock px apart from x 46.
pub fn lockets(k: &Mock, i: usize) -> Vec2 {
    k.p(46.0 + i as f32 * 74.0, 648.0)
}

/// The lit/unlit look (#403): a round socket lit in `gem`'s colour with a glow and a sparkle when `on`, dark and
/// glowless when off. Here as the sound charms of Pause and Settings; `Toggle::face` and `Toggle::glow` give the same
/// look to other shapes (PotSheet's mana drops, the Apps sockets).
#[derive(Clone, Copy)]
pub struct Toggle<'a> {
    c: Vec2,
    icon: Icon,
    gem: usize,
    label: &'a str,
    on: bool,
    phase: f32,
}

impl<'a> Toggle<'a> {
    pub fn new(c: Vec2, icon: Icon, gem: usize, label: &'a str, on: bool) -> Self {
        Toggle { c, icon, gem, label, on, phase: 0.0 }
    }
    /// Its glow and sparkle breathe `phase` radians along.
    pub fn phase(self, phase: f32) -> Self {
        Toggle { phase, ..self }
    }
    /// The fill of a socket lit in `gem` when `on`.
    pub fn face(on: bool, gem: usize) -> Color {
        if on {
            mix(OUTLINE, GEMS[gem], 0.45)
        } else {
            SOCKET_OFF
        }
    }
    /// The soft light round a lit socket of radius `r` at `c`, breathing `phase` along; none when off.
    pub fn glow(jw: &Jewels, c: Vec2, r: f32, on: bool, gem: usize, phase: f32) {
        if on {
            jw.glow(c, r * (2.08 + 0.16 * (get_time() as f32 * 2.0 + phase).sin()), fade(LIGHT[gem], 0.7));
        }
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let (Toggle { c, icon, gem, label, on, phase }, m, t) = (*self, Mock::new().m, get_time() as f32);
        Toggle::glow(jw, c, 25.0 * m, on, gem, phase);
        draw_circle(c.x, c.y, 25.0 * m, Toggle::face(on, gem));
        draw_circle_lines(c.x, c.y, 25.0 * m, 2.0 * m, fade(SILVER, if on { 1.0 } else { 0.45 }));
        draw_circle_lines(c.x, c.y, 20.5 * m, 0.8 * m, fade(SILVER, if on { 0.6 } else { 0.25 }));
        icon::draw(icon, c, 24.0 * m, if on { WHITE } else { fade(SILVER, 0.4) });
        if on {
            jewel::sparkle(c + vec2(18.0, -18.0) * m, 8.0 * m * (0.8 + 0.2 * (t * 3.0 + phase).sin()), 0.0, WHITE);
        }
        text(Style::CharmLabel.px(14.0 * m).tint(if on { SILVER } else { fade(LABEL, 0.6) }), label, vec2(c.x, c.y + 44.0 * m), 0.5);
        tap(round_hit(c, 34.0 * m), None)
    }
}

/// A card you pick from a set (Create's outfits, the Herbarium's specimens): the picked one glows; `inside` draws the
/// card's own face, told whether it is picked.
pub struct Tile {
    r: Rect,
    picked: bool,
}

impl Tile {
    pub fn new(r: Rect, picked: bool) -> Self {
        Tile { r, picked }
    }
    pub fn draw(&self, jw: &Jewels, inside: &dyn Fn(Rect, bool)) -> Response {
        if self.picked {
            jw.glow(self.r.center(), 85.0 * Mock::new().m, GLOW_PICK.with_alpha(0.35));
        }
        inside(self.r, self.picked);
        tap(self.r, None)
    }
}

/// A row of tabs in a star-border panel, one picked: Create's pronouns, title and hair. Returns the tab tapped.
pub struct Segmented<'a> {
    panel: Rect,
    options: &'a [&'a str],
    on: usize,
}

impl<'a> Segmented<'a> {
    pub fn new(panel: Rect, options: &'a [&'a str], on: usize) -> Self {
        Segmented { panel, options, on }
    }
    pub fn draw(&self) -> Option<usize> {
        let (p, m) = (self.panel, Mock::new().m);
        sv(p, p.h / 2.0, m);
        let slot = (p.w - 4.0 * m) / self.options.len() as f32;
        let mut hit = None;
        for (i, opt) in self.options.iter().enumerate() {
            let r = Rect::new(p.x + 4.0 * m + i as f32 * slot, p.y + (p.h - 40.0 * m) / 2.0, slot - 4.0 * m, 40.0 * m);
            tab(r, opt, i == self.on, m, 1.0);
            if tap(r, None).tapped {
                hit = Some(i);
            }
        }
        hit
    }
}

/// One on/off pill in a star-border well (Create's "plural"): pink when on.
pub struct Switch<'a> {
    r: Rect,
    label: &'a str,
    on: bool,
}

impl<'a> Switch<'a> {
    pub fn new(r: Rect, label: &'a str, on: bool) -> Self {
        Switch { r, label, on }
    }
    pub fn draw(&self) -> Response {
        let m = Mock::new().m;
        sv(self.r, self.r.h / 2.0, m);
        tab(grow(self.r, -3.0 * m), self.label, self.on, m, 1.0);
        tap(self.r, None)
    }
}

/// A tab or segment pill: pink when `on`, otherwise dark with a soft silver edge; `a` dims a locked one.
fn tab(r: Rect, label: &str, on: bool, m: f32, a: f32) {
    let rad = r.h / 2.0;
    if on {
        rrect_fill(r, rad, |t| mix(TAB_TOP, TAB_BOT, t));
        outline(&rrect_points(r, rad), 2.0 * m, WHITE);
        text_mid(Style::Tab, label, r.center(), 0.5);
    } else {
        text_mid(Style::Tab.tint(fade(LABEL, a)).drop(Drop::None), label, r.center(), 0.5);
    }
}

/// What a Settings row shows at its far end.
#[derive(Clone, Copy)]
pub enum Tail<'a> {
    /// A value in a colour, then a chevron when the row opens something.
    Value(&'a str, Color, bool),
    /// Not made yet: a moon and "soon", and a tap says so.
    Soon,
}

/// A Settings row, 46 mock px tall with its top at mock `ry`: its section's gem, the label, and its `Tail`.
pub struct Row<'a> {
    ry: f32,
    gem: usize,
    label: &'a str,
    tail: Tail<'a>,
}

impl<'a> Row<'a> {
    pub fn new(ry: f32, gem: usize, label: &'a str, tail: Tail<'a>) -> Self {
        Row { ry, gem, label, tail }
    }
    pub fn draw(&self, jw: &Jewels, k: &Mock) -> Response {
        let (m, now, ry) = (k.m, get_time() as f32, self.ry);
        let soon = matches!(self.tail, Tail::Soon);
        let dot = k.p(36.0, ry + 23.0);
        if !soon {
            jw.glow(dot, 14.0 * m, fade(GEMS[self.gem], 0.45));
        }
        jw.draw(self.gem as u8, dot, 5.0 * m, now, 4600 + ry as u32, Pose { alpha: if soon { 0.3 } else { 1.0 }, ..Default::default() });
        text(Style::Body.px(16.0 * m).tint(fade(SILVER, if soon { 0.55 } else { 1.0 })), self.label, vec2(k.p(52.0, 0.0).x, k.p(0.0, ry + 29.0).y), 0.0);
        let y = k.p(0.0, ry + 28.0).y;
        match self.tail {
            Tail::Value(value, col, go) => {
                text(Style::Body.px(14.0 * m).tint(col), value, vec2(k.p(344.0, 0.0).x, y), 1.0);
                if go {
                    icon::draw(Icon::Chevron, k.p(356.0, ry + 23.0), 18.0 * m, SILVER);
                }
            }
            Tail::Soon => {
                icon::draw(Icon::Moon(icon::Phase::CRESCENT), k.p(352.0, ry + 23.0), 12.0 * m, MOON_GLOW);
                text(Style::Caption.px(12.0 * m).tint(fade(LABEL, 0.55)), "soon", vec2(k.p(340.0, 0.0).x, y), 1.0);
            }
        }
        tap(k.r(16.0, ry, 358.0, 46.0), soon.then_some("I'm still making that one! ✨"))
    }
}

/// Underlined pink link text at `at` (its baseline), `size` px, `align` 0 left to 1 right.
pub struct Link<'a> {
    s: &'a str,
    at: Vec2,
    size: f32,
    align: f32,
}

impl<'a> Link<'a> {
    pub fn new(s: &'a str, at: Vec2, size: f32, align: f32) -> Self {
        Link { s, at, size, align }
    }
    /// The rect it answers taps in.
    pub fn rect(&self) -> Rect {
        let w = measure(Style::Body.px(self.size), self.s);
        link_hit(self.at.x - w * self.align, self.at.y, self.size, w, Mock::new().m)
    }
    pub fn draw(&self) -> Response {
        let (m, w) = (Mock::new().m, measure(Style::Body.px(self.size), self.s));
        let x0 = self.at.x - w * self.align;
        text(Style::Body.px(self.size).tint(BLUSH), self.s, vec2(x0, self.at.y), 0.0);
        draw_line(x0, self.at.y + 3.0 * m, x0 + w, self.at.y + 3.0 * m, 1.0 * m, BLUSH);
        tap(self.rect(), None)
    }
}

/// A link's tap rect: text size + 24 tall, but never under 44 mockup px, centred on the text.
pub fn link_hit(x0: f32, y: f32, size: f32, w: f32, m: f32) -> Rect {
    let h = (size + 24.0 * m).max(44.0 * m);
    let mid = y - size / 2.0;
    Rect::new(x0 - 8.0 * m, mid - h / 2.0, w + 16.0 * m, h)
}

/// A place to type (Create's name and pronouns, the Journal's answer). The screen draws the words; this draws the box
/// (`boxed` gives a star-border box of that corner radius), the gold focus ring and blinking caret while `typing`, and
/// takes the tap. `caret` is where the words end, on their baseline, `size` their px size.
pub struct TextField {
    r: Rect,
    boxed: Option<f32>,
    typing: bool,
    caret: Vec2,
    size: f32,
    ink: Color,
}

impl TextField {
    pub fn new(r: Rect, typing: bool, caret: Vec2, size: f32) -> Self {
        TextField { r, boxed: None, typing, caret, size, ink: WHITE }
    }
    pub fn boxed(self, rad: f32) -> Self {
        TextField { boxed: Some(rad), ..self }
    }
    pub fn ink(self, ink: Color) -> Self {
        TextField { ink, ..self }
    }
    /// The box, drawn under the words.
    pub fn back(&self) {
        let m = Mock::new().m;
        if let Some(rad) = self.boxed {
            sv(self.r, rad, m);
        }
    }
    /// The focus ring and caret over the words, and the tap.
    pub fn draw(&self) -> Response {
        let m = Mock::new().m;
        if self.typing {
            if let Some(rad) = self.boxed {
                outline(&rrect_points(grow(self.r, 4.5 * m), rad + 4.5 * m), 1.5 * m, SUN_GOLD);
            }
            if (get_time() * 2.0).fract() < 0.5 {
                let c = self.caret;
                draw_line(c.x, c.y - self.size * 0.85, c.x, c.y + 3.0 * m, 1.5 * m, self.ink);
            }
        }
        tap(self.r, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_targets_grow_to_the_minimum_about_their_centre() {
        let r = min_hit(Rect::new(10.0, 20.0, 20.0, 60.0), 44.0);
        assert_eq!((r.w, r.h), (44.0, 60.0), "only the short side grows");
        assert_eq!(r.center(), vec2(20.0, 50.0));
        let big = Rect::new(0.0, 0.0, 100.0, 50.0);
        assert_eq!(min_hit(big, 44.0), big, "a big target is left alone");
    }

    #[test]
    fn link_hit_rects_are_44_mockup_px_tall() {
        for m in [0.8, 1.0, 2.0] {
            for size in [13.0, 15.0, 17.0] {
                let r = link_hit(10.0, 100.0, size * m, 80.0, m);
                assert!(r.h >= 44.0 * m - 1e-3, "{} < {}", r.h, 44.0 * m);
                assert!((r.center().y - (100.0 - size * m / 2.0)).abs() < 1e-3, "centred on the text");
            }
        }
    }

    #[test]
    fn the_picker_row_is_74_apart() {
        let k = Mock { o: vec2(10.0, 20.0), m: 2.0 };
        assert_eq!(lockets(&k, 0), vec2(102.0, 1316.0));
        assert_eq!(lockets(&k, 3) - lockets(&k, 2), vec2(148.0, 0.0));
    }
}
