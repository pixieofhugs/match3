//! UI kit 4 (#403): one of each control. A control is a small struct whose `draw` paints it and returns a `Response`,
//! and every one answers taps through `tap`, so the tick and the hit size (at least `MIN_HIT` mock px) match on every
//! screen. `header` is the one screen header (#594). A guard test (`app/tests/controls_only_in_kit.rs`) keeps hand-made
//! buttons, titles and raw tap rects from growing in the screens.
use crate::dev::dev;
use crate::screens::why_not;
use crate::ui::local::Local;
use crate::ui::state::{self, scaled, Shape, State};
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

static ASLEEP: Local<bool> = Local::new(false);

/// Runs `f` with every tap asleep while `on`: a popup that lets a moment pass before it listens.
pub fn asleep<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = ASLEEP.replace(on);
    let t = f();
    ASLEEP.set(was);
    t
}

/// The one tap path: a press on `r`, grown to `MIN_HIT`. It ticks (#91); with `why` it can't act, and says why instead.
pub fn tap(r: Rect, why: Option<&str>) -> Response {
    if ASLEEP.get() || !(pressed() && min_hit(r, MIN_HIT * Mock::new().m).contains(pointer())) {
        return Response::default();
    }
    land(r, why)
}

/// What a tap on `r` does once it has landed: ticks, or says `why` it can't act.
fn land(r: Rect, why: Option<&str>) -> Response {
    match why {
        Some(why) => {
            state::press(r.center()); // it squashes but doesn't tick: why_not plays its own sound
            why_not(why);
            Response { tapped: false, blocked: true }
        }
        None => {
            landed(r);
            Response { tapped: true, blocked: false }
        }
    }
}

/// A two-way pill (about 145x21 mock px) centred on `cx` at mock y `y`: the picked half filled and lamp-lit, the other
/// dim (#899). Returns the new pick (`right` or not) when the other half is tapped.
pub fn two_way(k: &Mock, cx: f32, y: f32, labels: [&str; 2], right: bool) -> Option<bool> {
    let (m, w, h) = (k.m, 145.0, 21.0);
    let r = k.r(cx - w / 2.0, y - h / 2.0, w, h);
    rrect_fill(r, r.h / 2.0, |_| TWO_WAY_TROUGH);
    let half = |d: bool| Rect::new(r.x + if d { r.w / 2.0 } else { 0.0 }, r.y, r.w / 2.0, r.h);
    let on = grow(half(right), -m);
    rrect_fill(on, on.h / 2.0, |_| TWO_WAY_PICKED);
    outline(&rrect_points(on, on.h / 2.0), 1.4 * m, LAMP);
    for (d, label) in [(false, labels[0]), (true, labels[1])] {
        let c = half(d).center();
        text(Style::SectionLabel.px(12.0 * m).tint(if d == right { LAMP } else { fade(SILVER, 0.55) }), label, vec2(c.x, c.y + 4.0 * m), 0.5);
    }
    [false, true].into_iter().find(|&d| d != right && tap(half(d), None).tapped)
}

/// How long a press rests before it is a hold, in seconds (#619).
pub const HOLD_S: f64 = 0.45;
/// How far (mock px) a press moves before it is a drag or sweep instead of a tap or a hold. (A shelf's own tap gives up
/// at 12 screen px, so on a phone it can drop a drift while a hold here is still pending: harmless, nothing double-fires.)
pub const HOLD_MOVE: f32 = 12.0;

/// What a press is, `held` seconds in, having strayed `moved` mock px at most. A press that strays is a drag for good;
/// one that rests `HOLD_S` is a hold, which on lifting is no tap; one lifted before that is a tap.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Pending,
    Card,
    Tap,
    Drag,
    Closed,
}

pub fn phase(held: f64, moved: f32, down: bool, shown: bool) -> Phase {
    if moved > HOLD_MOVE {
        Phase::Drag
    } else if down {
        if held >= HOLD_S { Phase::Card } else { Phase::Pending }
    } else if shown {
        Phase::Closed
    } else {
        Phase::Tap
    }
}

/// The press in flight: where it began, when, how far it strayed, and whether a card was ever up for it.
#[derive(Clone, Copy)]
struct Track {
    from: Vec2,
    t0: f64,
    far: f32,
    shown: bool,
}

/// This frame's verdict on the press, and whether a hold's lift is this frame (its release is no tap).
#[derive(Clone, Copy)]
struct Verdict {
    from: Vec2,
    scale: f32,
    fill: f32,
    phase: Phase,
    ate: bool,
}

// A hit may act on press or on lift; retain its claim across the intervening frames.
static CLAIMED: Local<bool> = Local::new(false);

/// Call when a raw `pressed()` or `tap_now()` hit test handles input outside a kit control, so the
/// release is counted as handled even when the action stays on this screen.
pub(crate) fn claim_press() {
    CLAIMED.set(true);
}

pub(crate) fn unclaimed_tap() -> Option<Vec2> {
    VERDICT.get().filter(|v| v.phase == Phase::Tap && !CLAIMED.get()).map(|v| v.from)
}

static TRACK: Local<Option<Track>> = Local::new(None);
static VERDICT: Local<Option<Verdict>> = Local::new(None);
static CARD_UP: Local<bool> = Local::new(false);
static OPENED: Local<bool> = Local::new(false);

/// Called once a frame before any screen draws: follows the press (`pressed` the frame it starts, `down` while the
/// finger is on) and settles what it is. A press and lift in one frame (a made-up tap) is a tap at once.
pub fn hold_frame(at: Vec2, pressed: bool, down: bool, now: f64, m: f32) {
    let mut t = TRACK.get();
    if pressed {
        CLAIMED.set(false);
        FIRED.set(false); // a hold that removed its own tile never saw its lift
        t = Some(Track { from: at, t0: now, far: 0.0, shown: false });
        SWALLOW.set(false); // a new press is its own; a sheet opening on it swallows it after this
    }
    let Some(mut t) = t else { return VERDICT.set(None) };
    t.far = t.far.max(at.distance(t.from));
    let p = phase(now - t.t0, t.far / m, down, t.shown);
    let p = if pressed && !down { Phase::Tap } else { p }; // a made-up tap has no lift to wait for
    t.shown |= p == Phase::Card;
    if p != Phase::Card {
        CARD_UP.set(false);
    }
    let fill = ((now - t.t0) / HOLD_S).clamp(0.0, 1.0) as f32;
    VERDICT.set(Some(Verdict { from: t.from, scale: m, fill, phase: p, ate: !down && t.shown }));
    TRACK.set(down.then_some(t));
}

/// Whether a card opened this frame (the caller buzzes once for it).
pub fn card_opened() -> bool {
    OPENED.take()
}

/// Where the press in flight began, if one is.
pub fn press_origin() -> Option<Vec2> {
    VERDICT.get().map(|v| v.from)
}

/// Whether this frame's lift ends a hold: a release-driven tap (a shelf's, a sweep's) must not count it.
pub fn hold_ended() -> bool {
    VERDICT.get().is_some_and(|v| v.ate)
}

/// A tap on `r` that waits for the lift, so a hold on it can show `card` instead. While the press rests on `r` the
/// card is up in Bumbleina's bubble; lifting from a hold closes it and is no tap; moving past `HOLD_MOVE` is a drag, for
/// whatever draws the drag. Without a card it is the plain `tap`. With `why` it can't act and says why on the tap.
pub fn tap_or_hold(r: Rect, why: Option<&str>, card: Option<&str>) -> Response {
    let Some(card) = card else { return tap(r, why) };
    if held(r, card) == Some(Phase::Tap) { land(r, why) } else { Response::default() }
}

/// Like `tap_or_hold` for a target that takes holds only: a quick tap does nothing (no tick, no squash).
pub fn hold(r: Rect, card: &str) -> Response {
    held(r, card);
    Response::default()
}

/// What a press on a tile that makes something of a long hold is doing (#1304): `fill` is how far its ring has come (0 to
/// 1, while the finger rests on it), `held` is true the one frame the hold completes, `tapped` the frame a quick press lifts.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct HoldTap {
    pub fill: f32,
    pub held: bool,
    pub tapped: bool,
}

/// Whether this press's hold has already fired, so it fires once and its lift is no tap.
static FIRED: Local<bool> = Local::new(false);
/// Set when a sheet opens on a press: `hold_or_tap` ignores that press and its lift (every tile, not just the first one
/// asked), so it can't land on a tile under the finger. The next press clears it in `hold_frame`.
static SWALLOW: Local<bool> = Local::new(false);

/// The press in flight (the one that opened a sheet, or skipped its tutorial) is no hold or tap for `hold_or_tap`.
pub fn swallow_press() {
    SWALLOW.set(true);
    FIRED.set(false);
}

/// A tile with two answers: a quick tap, or a hold of `HOLD_S` that fires while the finger is still down. A press that
/// moves past `HOLD_MOVE` is neither (a swipe). It ticks on the tap only; the caller buzzes and sparkles the hold.
pub fn hold_or_tap(r: Rect) -> HoldTap {
    if SWALLOW.get() {
        return HoldTap::default();
    }
    let on = |v: &Verdict| !ASLEEP.get() && crate::stage::live() && min_hit(r, MIN_HIT * v.scale).contains(v.from);
    let Some(v) = VERDICT.get().filter(on) else { return HoldTap::default() };
    let mut out = HoldTap::default();
    match v.phase {
        Phase::Pending | Phase::Card => {
            out.fill = v.fill;
            out.held = v.phase == Phase::Card && !FIRED.replace(true);
        }
        Phase::Tap => {
            FIRED.set(false);
            out.tapped = land(r, None).tapped;
        }
        Phase::Closed | Phase::Drag => FIRED.set(false),
    }
    out
}

/// A tap on `r` that fires once, on the lift, when the press stayed within `HOLD_MOVE` however long it rested (a hold's
/// lift counts), and never while the finger is down: a rest that becomes a drag never acts.
pub fn tap_on_lift(r: Rect) -> bool {
    let on = |v: &Verdict| !SWALLOW.get() && !ASLEEP.get() && crate::stage::live() && min_hit(r, MIN_HIT * v.scale).contains(v.from);
    VERDICT.get().filter(on).is_some_and(|v| matches!(v.phase, Phase::Tap | Phase::Closed)) && land(r, None).tapped
}

/// Whether a press that began on `r` is still down and resting: a hold-to-buy's finger (lifting or straying ends it).
pub fn pressing(r: Rect) -> bool {
    VERDICT.get().is_some_and(|v| !ASLEEP.get() && crate::stage::live() && matches!(v.phase, Phase::Pending | Phase::Card) && min_hit(r, MIN_HIT * v.scale).contains(v.from))
}

static PULLED: Local<bool> = Local::new(false);

/// A press that began in `r` and has been pulled down `dist` mock px: a swipe down to close a sheet. True once per press.
pub fn pulled_down(r: Rect, dist: f32) -> bool {
    let Some(t) = TRACK.get().filter(|_| !ASLEEP.get()) else { PULLED.set(false); return false };
    r.contains(t.from) && pointer().y - t.from.y > dist * Mock::new().m && !PULLED.replace(true)
}

/// The shared hold detector: shows `card` while the press that began on `r` rests; gives that press's phase.
fn held(r: Rect, card: &str) -> Option<Phase> {
    let v = VERDICT.get().filter(|v| !ASLEEP.get() && crate::stage::live() && min_hit(r, MIN_HIT * v.scale).contains(v.from))?;
    if v.phase == Phase::Card {
        crate::screens::card(card, vec2(r.center().x, r.y));
        if !CARD_UP.replace(true) {
            OPENED.set(true);
        }
    }
    Some(v.phase)
}

/// A tap on `r` that its caller already hit-tested (a bubble's go, a scrolled shelf's item): ticks and starts the squash.
/// The only place a tick is set, so every tap sounds and moves alike (a hold-aware target reaches it from `tap_or_hold`, on the lift).
pub fn landed(r: Rect) {
    TICK.set(true);
    state::press(r.center());
}

/// A tap on an area with no control drawn in it (Bumbleina's figure, a gift): ticks like any tap. True when tapped.
pub fn hotspot(r: Rect) -> bool {
    tap(r, None).tapped
}

/// Any tap this frame, on whatever: for a note that goes when she taps elsewhere. It never consumes the tap, so a
/// control drawn before or after it still gets its own. Asleep like every tap.
pub fn any_tap() -> bool {
    !ASLEEP.get() && pressed()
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
/// Display, lowercase, and an optional counter at the right: a mana rune and its count. True when back is tapped.
pub fn header(jw: &Jewels, k: &Mock, title: &str, back: bool, counter: Option<(u8, u32)>) -> bool {
    let (m, now) = (k.m, get_time() as f32);
    let tap = back && RoundButton::back(k.p(40.0, 45.0)).draw(jw).tapped;
    let title = title.to_lowercase(); // titles stay lowercase (#598)
    text(Style::ScreenTitle.fit(&title, 230.0 * m), &title, k.p(195.0, 56.0), 0.5);
    if let Some((mana, n)) = counter {
        let rune = k.p(326.0, 45.0);
        jw.glow(rune, 30.0 * m, fade(LIGHT[mana as usize], 0.35 + 0.1 * (now * 2.0).sin()));
        jw.draw(mana, rune, 14.0 * m, now, 0, Pose::default());
        text(Style::Body.px(20.0 * m).tint(SILVER), &n.to_string(), vec2(k.p(352.0, 45.0).x, k.p(0.0, 52.0).y), 0.5);
    }
    tap
}

/// The starshine chip (#444): the shop balance beside its shard on a pill, faded to
/// `a`, with a one-off `glow` (0 to 1) as it settles. It appears where purchases happen. Returns its rect for balance taps.
pub fn starshine_chip(jw: &Jewels, c: Vec2, m: f32, shown: u32, glow: f32, a: f32) -> Rect {
    let r = Rect::new(c.x - 48.0 * m, c.y - 13.0 * m, 96.0 * m, 26.0 * m);
    if glow > 0.0 {
        jw.glow(c, 70.0 * m, fade(LAMP, 0.5 * glow * a));
    }
    crate::ui::frame::rrect_fill(r, r.h / 2.0, |_| fade(NIGHT_DISC, a));
    crate::ui::frame::outline(&crate::ui::frame::rrect_points(r, r.h / 2.0), 1.5 * m, fade(SILVER_PALE, a));
    icon::shard(vec2(r.x + 24.0 * m, c.y), 7.0 * m, false, a);
    text(Style::Body.px(18.0 * m).tint(fade(SILVER, a)), &shown.to_string(), vec2(r.x + 66.0 * m, c.y + 0.5 * m), 0.5);
    r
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
/// shrinks to fit. A blocked pill is dimmed.
pub struct Pill<'a> {
    r: Rect,
    label: &'a str,
    primary: bool,
    scale: f32,
    state: State<'a>,
}

impl<'a> Pill<'a> {
    pub fn primary(r: Rect, label: &'a str) -> Self {
        Pill { r, label, primary: true, scale: 1.0, state: State::Normal }
    }
    pub fn secondary(r: Rect, label: &'a str) -> Self {
        Pill { primary: false, ..Pill::primary(r, label) }
    }
    /// Draws at `s` times the mock size (lip, rings and label): the small "go" pills in bubbles and popovers.
    pub fn scale(self, s: f32) -> Self {
        Pill { scale: s, ..self }
    }
    pub fn state(self, state: State<'a>) -> Self {
        Pill { state, ..self }
    }
    /// The pill without its tap, for a button whose tap is taken elsewhere (a bubble's go); a main action is a `Plate`.
    pub fn paint(&self) {
        let s = self.state.scale(self.r.center());
        let (r, m, now) = (scaled(self.r, s), Mock::new().m * self.scale * s, get_time() as f32);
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
        self.state.paint(None, Shape::Rrect(grow(r, 3.0 * m), rad + 3.0 * m), m);
    }
}

/// The main action, the spell plate (#595): a dark glass bar edged in the moonlit light line, lit in the mana `gem` it
/// spends, that mana's rune at its left end and a lantern glow breathing behind it. A blocked plate (Disabled, Locked,
/// Soon) is unavailable: barely tinted, its line faint, rune veiled, no glow, and a tap says why. Below full `lit` it
/// fades up from that look and can't be tapped (a Cast waking, #458).
pub struct Plate<'a> {
    r: Rect,
    label: &'a str,
    gem: usize,
    lit: f32,
    slop: f32,
    state: State<'a>,
}

impl<'a> Plate<'a> {
    pub fn new(r: Rect, label: &'a str, gem: usize) -> Self {
        Plate { r, label, gem, lit: 1.0, slop: 0.0, state: State::Normal }
    }
    /// Normal, Selected, or a state with a why (unavailable). Locked and Soon show no padlock or moon.
    pub fn state(self, state: State<'a>) -> Self {
        Plate { state, ..self }
    }
    pub fn lit(self, lit: f32) -> Self {
        Plate { lit, ..self }
    }
    /// A touch margin around the drawn plate that still counts as a tap.
    pub fn slop(self, slop: f32) -> Self {
        Plate { slop, ..self }
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let now = get_time() as f32;
        let r = scaled(self.r, self.state.scale(self.r.center()));
        let why = self.state.why();
        // SIGILS_BTNOFF=1: every plate drawn unavailable, for desktop shots
        let on = if why.is_some() || dev().btnoff.is_some() { 0.0 } else { self.lit.clamp(0.0, 1.0) };
        plate(jw, r, self.label, self.gem, on, now);
        if on < 1.0 {
            return if why.is_some() { tap(grow(self.r, 8.0 * Mock::new().m), why) } else { Response::default() };
        }
        let (m, rad) = (r.h / 52.0, r.h / 2.0);
        let u = (now / 3.2).fract();
        let a = (u * std::f32::consts::PI).sin();
        jewel::sparkle(vec2(r.x + r.w * (0.25 + 0.6 * u), r.y + r.h * 0.28), 7.0 * m * a, 0.0, WHITE.with_alpha(0.9 * a));
        self.state.paint(Some(jw), Shape::Rrect(r, rad), Mock::new().m);
        tap(grow(self.r, self.slop), None)
    }
}

/// Moonlight catches the curved upper lip. The mana rune lights its own end of the glass.
fn plate_glass(r: Rect, gem: usize, on: f32) {
    const ROWS: u16 = 24;
    let sweep = stage::shine();
    let sweeping = on >= 1.0 && sweep > 0.0 && sweep < 1.0;
    let cols: u16 = if sweeping { 25 } else { 9 };
    let radius = r.h / 2.0;
    let mut vertices = Vec::with_capacity(((ROWS + 1) * cols) as usize);
    let mut indices = Vec::with_capacity((ROWS * (cols - 1) * 6) as usize);
    for row in 0..=ROWS {
        let angle = std::f32::consts::PI * row as f32 / ROWS as f32;
        let depth = (1.0 - angle.cos()) * 0.5;
        let inset = radius * (1.0 - angle.sin());
        let lip = (1.0 - depth).powi(6);
        for col in 0..cols {
            let u = col as f32 / (cols - 1) as f32;
            let x = r.x + inset + (r.w - 2.0 * inset) * u;
            let y = r.y + r.h * depth;
            let distance = vec2(x - (r.x + radius), y - r.center().y).length();
            let pool = (1.0 - distance / (3.0 * radius)).clamp(0.0, 1.0);
            let tint = 0.035 + on * (0.08 + 0.36 * pool * pool);
            let reflection = lip * (0.06 + 0.32 * on) * (1.0 - 0.65 * u);
            let mut color = mana_glass(gem, tint, reflection);
            if sweeping {
                // The arrival reflection travels under the lettering and fades out against the curved ends.
                let centre = 1.4 * sweep - 0.2 + 0.08 * (0.5 - depth);
                let edge = (1.0 - ((x - r.x) / r.w - centre).abs() / 0.16).clamp(0.0, 1.0);
                color = mix(color, LIGHT[gem], 0.3 * edge * edge);
            }
            vertices.push(Vertex::new(x, y, 0.0, 0.0, 0.0, color));
            if row < ROWS && col + 1 < cols {
                let i = row * cols + col;
                indices.extend([i, i + 1, i + cols, i + 1, i + cols + 1, i + cols]);
            }
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// The plate's look at `on`, 0 (unavailable) to 1 (lit). Sizes go by its height, 52 being the mock's.
fn plate(jw: &Jewels, r: Rect, label: &str, gem: usize, on: f32, now: f32) {
    let (m, rad) = (r.h / 52.0, r.h / 2.0);
    if on > 0.0 {
        jw.glow(r.center(), r.w * 0.55, fade(LIGHT[gem], on * (0.22 + 0.05 * (now * 2.0).sin())));
    }
    plate_glass(r, gem, on);
    let a = 0.3 + 0.7 * on;
    for (width, color) in [(11.0, fade(LIGHT[gem], 0.16 * a)), (4.0, fade(LIGHT[gem], 0.9 * a)), (1.0, fade(WHITE, 0.7 * a))] {
        super::frame::rrect_rim(r, rad, width * m, color);
    }
    let rune = vec2(r.x + rad, r.center().y);
    jw.draw(gem as u8, rune, 12.0 * m, now, 0, Pose::default());
    if on < 1.0 {
        draw_circle(rune.x, rune.y, 15.0 * m, fade(NIGHT_FACE, 0.6 * (1.0 - on))); // the night veil
    }
    let label = label.to_lowercase(); // #598
    let (left, right) = plate_label_span(r);
    let pen = Style::Ribbon.px(17.0 * m).fit(&label, right - left).tint(fade(mix(SILVER, SILVER_PALE, on), 0.45 + 0.55 * on));
    text_mid(pen, &label, vec2((left + right) / 2.0, r.center().y), 0.5);
}

/// The x span a plate's label may fill: clear of the rune (radius 12·m, drawn at `r.x + rad`) by 8·m, up to the right cap.
pub(crate) fn plate_label_span(r: Rect) -> (f32, f32) {
    let (m, rad) = (r.h / 52.0, r.h / 2.0);
    (r.x + rad + 20.0 * m, r.right() - rad * 0.6)
}

/// A tinted glass face with reflected moonlight inside the silver rim.
fn locket_glass(jw: &Jewels, c: Vec2, r: f32, tint: Color, body: f32) {
    draw_circle(c.x, c.y, r, mix(NIGHT_FACE, tint, body));
    jw.glow(c + crate::ui::theme::MOONLIGHT * (0.38 * r), 0.62 * r, fade(mix(tint, SILVER_PALE, 0.38), 0.72));
}

/// What a charm's face shows. Add a kind here for a new charm; its gem tint and glyph live in `Charm::draw`.
#[derive(Clone, Copy, PartialEq)]
pub enum CharmKind {
    /// Sky, with pause bars, or a play triangle while paused.
    Pause(bool),
    /// Mint, with a white leaf.
    Leaf,
    /// Sky, with a star wand.
    Wand,
    /// A satchel item's own art (LevelStart's charms).
    Item(usize),
}

/// A round silver charm hanging from a garland at `hook` on a short thread, swaying a little, with a shine and its
/// caption under it. Every charm sways the same: change it here and Pause, Lose, BankEmpty, FocusDone and
/// LevelStart all change.
pub struct Charm<'a> {
    kind: CharmKind,
    hook: Vec2,
    r: f32,
    label: &'a str,
    /// The width its label fits, when not the charm's own.
    label_w: Option<f32>,
    /// A caption size shared by a whole row, when not its own fitted one.
    label_px: Option<f32>,
    phase: f32,
    state: State<'a>,
}

impl<'a> Charm<'a> {
    pub fn new(kind: CharmKind, hook: Vec2, r: f32, label: &'a str) -> Self {
        Charm { kind, hook, r, label, label_w: None, label_px: None, phase: 0.0, state: State::Normal }
    }
    /// A satchel item `k` as a charm, captioned with its name.
    pub fn item(k: usize, hook: Vec2, r: f32) -> Self {
        Charm::new(CharmKind::Item(k), hook, r, NAMES[k])
    }
    /// Its label shrinks to fit `w` screen px (default: its width plus 40 mock px).
    pub fn label_w(self, w: f32) -> Self {
        Charm { label_w: Some(w), ..self }
    }
    /// The size its caption fits at: a row takes the smallest, so it reads as one set.
    pub fn label_size(&self) -> f32 {
        let m = Mock::new().m;
        Style::CharmLabel.px(14.0 * m).fit(self.label, self.label_w.unwrap_or(2.0 * self.r + 40.0 * m)).size
    }
    /// Its caption drawn at `px` screen px, not fitted on its own.
    pub fn label_px(self, px: f32) -> Self {
        Charm { label_px: Some(px), ..self }
    }
    /// The caption's pen: `label_px` as given, else fitted to its own width.
    fn caption_pen(&self, r: f32, m: f32) -> Pen {
        match self.label_px {
            Some(px) => {
                let mut p = Style::CharmLabel.at_scale(m).tint(SILVER); // not px(): it would snap a size under the ladder floor back up
                p.size = px;
                p
            }
            None => Style::CharmLabel.px(14.0 * m).tint(SILVER).fit(self.label, self.label_w.unwrap_or(2.0 * r + 40.0 * m)),
        }
    }
    /// Its sway starts `phase` radians along, so a row doesn't swing in step.
    pub fn phase(self, phase: f32) -> Self {
        Charm { phase, ..self }
    }
    /// Its state: Disabled, Locked and Soon say why on a tap, Selected is the rose pick look.
    pub fn state(self, state: State<'a>) -> Self {
        Charm { state, ..self }
    }
    /// Where its face hangs this frame.
    pub fn centre(&self) -> Vec2 {
        let (m, t) = (Mock::new().m, get_time() as f32);
        self.hook + vec2((t * 1.3 + self.phase).sin() * 2.0 * m, 14.0 * m + self.r)
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let (m, t, hook) = (Mock::new().m, get_time() as f32, self.hook);
        let c = self.centre();
        let hit = Rect::new(c.x - self.r - 8.0 * m, c.y - self.r - 10.0 * m, 2.0 * self.r + 16.0 * m, 2.0 * self.r + 40.0 * m); // narrower than the satchel's 75 px hooks
        let r = self.r * self.state.scale(hit.center());
        draw_line(hook.x, hook.y, c.x, c.y - r - 6.0 * m, 1.5 * m, fade(SILVER, 0.8));
        draw_circle_lines(c.x, c.y - r - 3.5 * m, 3.5 * m, 1.5 * m, SILVER); // the jump ring
        let face = match self.kind {
            CharmKind::Pause(_) | CharmKind::Wand => GEMS[4],
            CharmKind::Leaf => GEMS[3],
            CharmKind::Item(_) => SILVER,
        };
        match self.kind {
            CharmKind::Item(k) => jw.item(k, c, r, t),
            _ => {
                jw.glow(c, r * 1.6, fade(face, 0.35));
                draw_circle(c.x, c.y, r + 4.5 * m, OUTLINE);
                draw_circle(c.x, c.y, r + 2.5 * m, SILVER_PALE);
                locket_glass(jw, c, r, face, 0.06);
                draw_circle_lines(c.x, c.y, r - 3.0 * m, 1.0 * m, fade(face, 0.6));
                glyph(self.kind, c, face, m);
                draw_arc(c.x, c.y, 32, r - 5.0 * m, 205.0, 2.5 * m, 50.0, fade(WHITE, 0.6)); // its shine
            }
        }
        let pen = self.caption_pen(r, m);
        text(pen, self.label, vec2(c.x, c.y + r + 22.0 * m), 0.5);
        self.state.paint(Some(jw), Shape::Round(c, r), m);
        tap(hit, self.state.why())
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
            jewel::sparkle_keep(c + vec2(6.0, -6.0) * m, 13.0 * m, 0.0, WHITE);
        }
        CharmKind::Item(_) => {}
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
    bright: bool,
    lit: bool,
    dim: bool,
    label: &'a str,
    state: State<'a>,
    card: Option<&'a str>,
}

impl<'a> Locket<'a> {
    pub fn new(c: Vec2, r: f32, gem: usize) -> Self {
        Locket { c, r, gem, ring: true, bright: false, lit: false, dim: false, label: "", state: State::Normal, card: None }
    }
    /// Lit from inside like a lantern: the ready state of a place's locket (#592), in place of a notify dot.
    pub fn lit(self, lit: bool) -> Self {
        Locket { lit, ..self }
    }
    /// Put out for now (#1135): no glow or sparkle ring, the face veiled to about a third. Its tap is the caller's.
    pub fn dim(self, dim: bool) -> Self {
        Locket { dim, ..self }
    }
    #[cfg(test)]
    pub fn is_dim(&self) -> bool {
        self.dim
    }
    /// A brighter face: amber mixed into the night at the usual strength reads brown (#578).
    pub fn bright(self) -> Self {
        Locket { bright: true, ..self }
    }
    pub fn state(self, state: State<'a>) -> Self {
        Locket { state, ..self }
    }
    pub fn ring(self, ring: bool) -> Self {
        Locket { ring, ..self }
    }
    pub fn label(self, label: &'a str) -> Self {
        Locket { label, ..self }
    }
    pub fn draw(&self, jw: &Jewels, inside: &dyn Fn(Vec2)) -> Response {
        let (Locket { c, r, gem, ring, bright, lit, dim, label, state, card }, m, now) = (*self, Mock::new().m, get_time() as f32);
        let (ring, lit) = (ring && !dim, lit && !dim);
        let hit = r;
        let r = r * state.scale(c);
        let breathe = 0.9 + 0.1 * (now * 1.8 + c.x * 0.01).sin();
        if lit {
            jw.glow(c, r * 2.6 * breathe, fade(GEMS[gem], 0.55));
        }
        if !dim {
            jw.glow(c, r * if ring { 2.2 } else { 1.8 } * breathe, fade(LIGHT[gem], if ring { 0.5 } else { 0.3 }));
        }
        for i in 0..if ring { 8 } else { 0 } {
            let q = c + Vec2::from_angle(i as f32 * TAU / 8.0 + now * 0.35) * (r + if r < 30.0 * m { 6.0 } else { 9.0 } * m);
            draw_circle(q.x, q.y, if i % 2 == 0 { 1.6 } else { 1.0 } * m, fade(WHITE, 0.55 + 0.35 * (now * 2.0 + i as f32).sin()));
        }
        draw_circle(c.x, c.y, r + 3.0 * m, OUTLINE);
        draw_circle(c.x, c.y, r + 1.5 * m, SILVER_PALE);
        if lit {
            // the light goes behind the art, so the art stays crisp
            draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, mix(GEMS[gem], CREAM_GLOW, 0.35), 0.62));
            jw.glow(c + vec2(0.0, r * 0.15), r * breathe, fade(mix(GEMS[gem], CREAM_GLOW, 0.7), 0.9));
        } else {
            locket_glass(jw, c, r - m, GEMS[gem], if bright { 0.38 } else { 0.20 });
            draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT[gem], 0.6));
        }
        inside(c);
        if lit {
            draw_circle_lines(c.x, c.y, r + 2.0 * m, 2.4 * m, fade(mix(GEMS[gem], WHITE, 0.6), 0.95));
            for i in 0..3 {
                // three motes drift up through the glass on a ~3 s loop, offset per locket, fading in and out
                let u = (now * 0.35 + i as f32 / 3.0 + c.x * 0.003).fract();
                let p = c + vec2((i as f32 - 1.0) * r * 0.45 + (now * 1.3 + i as f32 * 2.0).sin() * r * 0.08, r * (0.6 - 1.2 * u));
                draw_circle(p.x, p.y, r * 0.05, fade(mix(GEMS[gem], WHITE, 0.75), (1.0 - u) * (u * 4.0).min(1.0)));
            }
        }
        draw_arc(c.x, c.y, 32, r - 4.0 * m, 200.0, 2.2 * m, 55.0, fade(WHITE, 0.55)); // its shine
        if !label.is_empty() {
            text(Style::CharmLabel.px(if r > 50.0 * m { 16.0 } else { 14.0 } * m).tint(SILVER), label, vec2(c.x, c.y + r + 24.0 * m), 0.5);
        }
        state.paint(Some(jw), Shape::Round(c, r), m);
        if dim {
            draw_circle(c.x, c.y, r + 3.0 * m, fade(NIGHT_FACE, 0.65));
        }
        // a labelled locket's glow, ring and label are tappable (#1455); unlabelled ones sit tight in pickers, so keep 10
        let zone = if label.is_empty() {
            round_hit(c, hit + 10.0 * m)
        } else {
            labelled_zone(c, hit, measure(Style::CharmLabel.px(if r > 50.0 * m { 16.0 } else { 14.0 } * m), label), m)
        };
        tap_or_hold(zone, state.why(), card)
    }
}

/// A labelled locket's tap zone (#1552): as wide as its ring or its label (`label_w`) plus 4, so it stays clear of a
/// neighbour such as Play; down to the label's foot.
pub(crate) fn labelled_zone(c: Vec2, hit: f32, label_w: f32, m: f32) -> Rect {
    let mut zone = round_hit(c, hit.max(label_w / 2.0) + 4.0 * m);
    zone.h = c.y + hit + 32.0 * m - zone.y;
    zone
}

/// A place's picker row of lockets (`screens/place.rs`): the centre of slot `i`, 74 mock px apart from x 46.
pub fn lockets(k: &Mock, i: usize) -> Vec2 {
    k.p(46.0 + i as f32 * 74.0, 648.0)
}

/// The lit/unlit look (#403): a round socket lit in `gem`'s colour with a glow and a sparkle when `on`, dark and
/// glowless when off. Here as the sound charms of Pause and Settings; `Toggle::face` and `Toggle::glow` give the same
/// look to other shapes (the Cup's mana drops, the Apps sockets).
#[derive(Clone, Copy)]
pub struct Toggle<'a> {
    c: Vec2,
    icon: Icon,
    gem: usize,
    label: &'a str,
    on: bool,
    phase: f32,
    state: State<'a>,
}

impl<'a> Toggle<'a> {
    pub fn new(c: Vec2, icon: Icon, gem: usize, label: &'a str, on: bool) -> Self {
        Toggle { c, icon, gem, label, on, phase: 0.0, state: State::Normal }
    }
    pub fn state(self, state: State<'a>) -> Self {
        Toggle { state, ..self }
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
        let (Toggle { c, icon, gem, label, on, phase, state }, m, t) = (*self, Mock::new().m, get_time() as f32);
        let (s, ms) = (state.scale(c), m * state.scale(c));
        Toggle::glow(jw, c, 25.0 * ms, on, gem, phase);
        draw_circle(c.x, c.y, 25.0 * ms, Toggle::face(on, gem));
        draw_circle_lines(c.x, c.y, 25.0 * ms, 2.0 * m, fade(SILVER, if on { 1.0 } else { 0.45 }));
        draw_circle_lines(c.x, c.y, 20.5 * ms, 0.8 * m, fade(SILVER, if on { 0.6 } else { 0.25 }));
        icon::draw(icon, c, 24.0 * ms, if on { WHITE } else { fade(SILVER, 0.4) });
        if on {
            jewel::sparkle(c + vec2(18.0, -18.0) * m, 8.0 * m * (0.8 + 0.2 * (t * 3.0 + phase).sin()), 0.0, WHITE);
        }
        text(Style::CharmLabel.px(14.0 * m).tint(if on { SILVER } else { fade(LABEL, 0.6) }), label, vec2(c.x, c.y + 44.0 * m), 0.5);
        state.paint(Some(jw), Shape::Round(c, 25.0 * m * s), m);
        tap(round_hit(c, 34.0 * m), state.why())
    }
}

/// A card you pick from a set (Create's outfits, the Herbarium's specimens): the picked one glows; `inside` draws the
/// card's own face, told whether it is picked.
pub struct Tile<'a> {
    r: Rect,
    state: State<'a>,
    card: Option<&'a str>,
}

impl<'a> Tile<'a> {
    pub fn new(r: Rect, picked: bool) -> Self {
        Tile { r, state: if picked { State::Selected } else { State::Normal }, card: None }
    }
    pub fn state(self, state: State<'a>) -> Self {
        Tile { state, ..self }
    }
    /// Holding it shows `card` (#619); its tap then lands on the lift.
    pub fn hold(self, card: &'a str) -> Self {
        Tile { card: Some(card), ..self }
    }
    pub fn draw(&self, jw: &Jewels, inside: &dyn Fn(Rect, bool)) -> Response {
        let m = Mock::new().m;
        let r = scaled(self.r, self.state.scale(self.r.center()));
        let shape = Shape::Rrect(r, 16.0 * m);
        self.state.under(Some(jw), shape, m);
        inside(r, self.state == State::Selected);
        self.state.paint(None, shape, m);
        tap_or_hold(self.r, self.state.why(), self.card)
    }
}

/// A row of tabs in a star-border panel, the picked one ringed in rose (`State::Selected`): Create's title. Returns the tab tapped.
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
            let on = i == self.on;
            text_mid(Style::Tab.tint(if on { WHITE } else { LABEL }).drop(Drop::None), opt, r.center(), 0.5);
            if on {
                State::Selected.paint(None, Shape::Rrect(r, r.h / 2.0), m); // the rose ring, not a filled pill
            }
            if tap(r, None).tapped {
                hit = Some(i);
            }
        }
        hit
    }
}

/// What a Settings row shows at its far end.
#[derive(Clone, Copy)]
pub enum Tail<'a> {
    /// A value in a colour, then a chevron when the row opens something.
    Value(&'a str, Color, bool),
}

/// A Settings row, 46 mock px tall with its top at mock `ry`: its section's gem, the label, and its `Tail`.
pub struct Row<'a> {
    ry: f32,
    gem: usize,
    label: &'a str,
    tail: Tail<'a>,
    state: State<'a>,
}

impl<'a> Row<'a> {
    pub fn new(ry: f32, gem: usize, label: &'a str, tail: Tail<'a>) -> Self {
        Row { ry, gem, label, tail, state: State::Normal }
    }
    pub fn state(self, state: State<'a>) -> Self {
        Row { state, ..self }
    }
    pub fn draw(&self, jw: &Jewels, k: &Mock) -> Response {
        let (m, now, ry) = (k.m, get_time() as f32, self.ry);
        let state = self.state;
        let row = k.r(18.0, ry, 354.0, 46.0); // inside the panel's silver border, never across it
        // a press squashes the whole row about its middle
        let (mid, s) = (row.center(), state.scale(row.center()));
        let at = |p: Vec2| mid + (p - mid) * s;
        let dot = at(k.p(36.0, ry + 23.0));
        jw.glow(dot, 14.0 * m * s, fade(GEMS[self.gem], 0.45));
        jw.draw(self.gem as u8, dot, 5.0 * m * s, now, 4600 + ry as u32, Pose::default());
        text(Style::Body.px(16.0 * m * s).tint(SILVER), self.label, at(vec2(k.p(52.0, 0.0).x, k.p(0.0, ry + 29.0).y)), 0.0);
        let y = k.p(0.0, ry + 28.0).y;
        let Tail::Value(value, col, go) = self.tail;
        text(Style::Body.px(14.0 * m * s).tint(col), value, at(vec2(k.p(344.0, 0.0).x, y)), 1.0);
        if go {
            icon::draw(Icon::Chevron, at(k.p(356.0, ry + 23.0)), 18.0 * m * s, SILVER);
        }
        state.paint(Some(jw), Shape::Rrect(scaled(row, s), 12.0 * m * s), m);
        tap(row, state.why())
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

/// A place to type (Create's name, the Journal's answer). The screen draws the words; this draws the box
/// (`boxed` gives a star-border box of that corner radius), the rose focus ring and blinking caret while `typing`, and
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
                State::Selected.paint(None, Shape::Rrect(self.r, rad), m); // the focus ring is the pick ring
            }
            if (get_time() * 2.0).fract() < 0.5 {
                let c = self.caret;
                draw_line(c.x, c.y - self.size * 0.85, c.x, c.y + 3.0 * m, 1.5 * m, self.ink);
            }
        }
        tap(self.r, None)
    }
}

/// The charms of the active journey that glow (#1470), by name; main sets it each frame so every `BodyLocket` can look.
static GLOWING: Local<Vec<String>> = Local::new(Vec::new());

pub fn set_glow(names: Vec<String>) {
    GLOWING.set(names);
}

/// How a body charm's locket is lit (#301): suggested glows in its colour, done is gold, idle is silver at 0.7.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lit {
    Idle,
    Suggested,
    Done,
}

/// A body charm (#301) on the shared `locket`, hanging on a string from `hook` when it has one: its glyph at 1.4·r,
/// its label 17 under, and today's count as a small badge at its top right from 1 up. Every screen with body charms
/// draws them with this, so FocusRun, the break and the editor match.
pub struct BodyLocket<'a> {
    c: Vec2,
    r: f32,
    charm: &'a coven_meta::body_charm::BodyCharm,
    lit: Lit,
    label: &'a str,
    column: Option<f32>,
    hook: Option<Vec2>,
    count: u32,
}

impl<'a> BodyLocket<'a> {
    pub fn new(c: Vec2, r: f32, charm: &'a coven_meta::body_charm::BodyCharm) -> Self {
        BodyLocket { c, r, charm, lit: Lit::Idle, label: charm.label(), column: None, hook: None, count: 0 }
    }
    pub fn lit(self, lit: Lit) -> Self {
        BodyLocket { lit, ..self }
    }
    pub fn label(self, label: &'a str) -> Self {
        BodyLocket { label, ..self }
    }
    /// Confine the caption and tap target to this shelf column.
    pub fn column(self, width: f32) -> Self {
        BodyLocket { column: Some(width), ..self }
    }
    pub fn hook(self, hook: Vec2) -> Self {
        BodyLocket { hook: Some(hook), ..self }
    }
    pub fn count(self, count: u32) -> Self {
        BodyLocket { count, ..self }
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let (BodyLocket { c, r, charm, lit, label, column, hook, count }, m, t) = (self, Mock::new().m, get_time() as f32);
        let (c, r) = (*c, *r * State::Normal.scale(*c));
        if let Some(h) = hook {
            draw_line(h.x, h.y, c.x, c.y - r, 1.0 * m, fade(SILVER, 0.6));
        }
        if GLOWING.with_borrow(|g| g.contains(&charm.name)) {
            // a journey's joined charm: a soft star-gold halo that breathes, each on its own clock
            let breath = 0.5 + 0.5 * (t * 1.8 + c.x * 0.05).sin();
            jw.glow(c, r * (2.6 + 0.4 * breath), fade(GLOW_GOLD, 0.5 + 0.25 * breath));
        }
        let gem = charm.gem as usize % 6;
        let (glow, col, a) = match lit {
            Lit::Done => (Some(STAR_GOLD), STAR_GOLD, 1.0),
            Lit::Suggested => (Some(LIGHT[gem]), LIGHT[gem], 1.0),
            Lit::Idle => (None, fade(SILVER, 0.75), 0.7),
        };
        crate::screens::locket(jw, c, r, m, a, glow, false);
        let initial: String = charm.label().chars().take(1).collect();
        icon::body(charm.glyph, &initial, c, r * 1.4, col, *lit != Lit::Idle);
        if *lit == Lit::Done {
            jewel::sparkle(c + vec2(r * 0.7, -r * 0.7), 8.0 * m * (0.8 + 0.2 * (t * 3.0 + c.x).sin()), 0.0, STAR_GOLD);
        }
        if !label.is_empty() {
            let pen = Style::Label.px(12.5 * m).tint(if *lit == Lit::Done { STAR_GOLD } else { SILVER });
            let width = column.map_or(2.0 * r + 36.0 * m, |w| w - 2.0 * m);
            let base = c + vec2(0.0, r + 17.0 * m);
            match (column.is_some() && measure(pen, label) > width).then(|| crate::ui::text::wrap_whole(pen, label, width, 2)).flatten() {
                Some((ls, wrapped)) => {
                    for (i, line) in ls.iter().enumerate() {
                        text(wrapped, line, base + vec2(0.0, i as f32 * 14.0 * m), 0.5);
                    }
                }
                None => text(pen.fit(label, width), label, base, 0.5),
            }
        }
        if *count > 0 {
            let b = c + vec2(r * 0.75, -r * 0.75);
            draw_circle(b.x, b.y, 8.0 * m, PILL_DARK);
            draw_circle_lines(b.x, b.y, 8.0 * m, 1.2 * m, fade(SILVER, 0.8));
            text(Style::Small.px(10.0 * m).tint(SILVER), &count.to_string(), b + vec2(0.0, 3.5 * m), 0.5);
        }
        let mut hit = round_hit(c, r + 10.0 * m);
        if let Some(width) = column {
            hit.w = hit.w.min(*width);
            hit.x = c.x - hit.w / 2.0;
        }
        tap(hit, None)
    }
}

/// An open slot for a body charm (#898): a dotted ring with a "+", its string from `hook` and "add" under it, lamp-lit while `lit`.
/// Taps on its circle.
pub fn add_slot(c: Vec2, r: f32, hook: Vec2, lit: bool) -> Response {
    let m = Mock::new().m;
    let tone = if lit { LAMP } else { SILVER };
    dotted(&[hook, c - vec2(0.0, r)], 4.0 * m, 0.7 * m, fade(SILVER, 0.5));
    dotted_ring(&circle_pts(c, r, 40), 5.0 * m, 1.0 * m, fade(tone, 0.85));
    text_mid(Style::Heading.px(24.0 * m).tint(tone), "+", c, 0.5);
    text(Style::Label.px(12.5 * m).tint(tone), "add", vec2(c.x, c.y + r + 17.0 * m), 0.5);
    tap(round_hit(c, r + 10.0 * m), None)
}

/// "Tap here" (#603): two soft rings breathing out from `c` every 1.6 s. Taps on its circle.
pub struct Beckon {
    c: Vec2,
    r: f32,
}

impl Beckon {
    pub fn new(c: Vec2, r: f32) -> Self {
        Beckon { c, r }
    }
    pub fn draw(&self) -> Response {
        let (Beckon { c, r }, t) = (self, get_time() as f32);
        for k in 0..2 {
            let u = (t / 1.6 + k as f32 * 0.5).fract();
            draw_circle_lines(c.x, c.y, r * (1.0 + 0.8 * u), 2.0 * (1.0 - u), fade(WHITE, 0.7 * (1.0 - u)));
        }
        tap(round_hit(*c, r * 1.4), None)
    }
}

/// A tap anywhere on the screen: a story beat waiting for any tap (#603).
pub fn anywhere() -> bool {
    tapped(Rect::new(0.0, 0.0, screen_width(), screen_height()))
}

/// A paper tag on a garland (#603): cream paper with an eyelet, hung on a silver string from `hook`, its word in
/// Speech 15 plum (a `\n` starts a second line). Picked, it lifts to 14 below the hook with a rose outline, glow and a
/// corner sparkle; unpicked, the paper dims toward violet and its outline fades.
pub struct Tag<'a> {
    hook: Vec2,
    word: &'a str,
    on: bool,
    phase: f32,
    /// Written in this hand, not her picked one (the handwriting picker).
    hand: Option<usize>,
}

/// A tag's look: (drop below the hook in mock px, paper, outline).
fn tag_look(on: bool) -> (f32, Color, Color) {
    if on {
        (14.0, CREAM_PALE, SELECTED)
    } else {
        (22.0, mix(CREAM_PALE, DIM_VIOLET, 0.35), fade(PLUM, 0.5))
    }
}

impl<'a> Tag<'a> {
    pub fn new(hook: Vec2, word: &'a str, on: bool) -> Self {
        Tag { hook, word, on, phase: 0.0, hand: None }
    }
    /// Written in hand `i` (`text::HANDS`).
    pub fn hand(self, i: usize) -> Self {
        Tag { hand: Some(i), ..self }
    }
    /// Its own sway clock, so a row doesn't swing in step.
    pub fn phase(self, phase: f32) -> Self {
        Tag { phase, ..self }
    }
    pub fn draw(&self, jw: &Jewels) -> Response {
        let (Tag { hook, word, on, phase, hand }, m, t) = (self, Mock::new().m, get_time() as f32);
        let (drop, paper, line) = tag_look(*on);
        let pen = Style::Speech.px(15.0 * m);
        let pen = hand.map_or(pen, |i| pen.hand(i));
        let w = word.lines().map(|l| measure(pen, l)).fold(0.0, f32::max) + 18.0 * m;
        let top = *hook + vec2((t * 1.1 + phase).sin() * 1.2 * m, drop * m);
        let r = Rect::new(top.x - w / 2.0, top.y, w, (30.0 + 19.0 * (word.lines().count().max(1) - 1) as f32) * m);
        draw_line(hook.x, hook.y, top.x, top.y + 5.0 * m, m, fade(SILVER, 0.7));
        if *on {
            jw.glow(r.center(), w * 0.9, fade(GLOW_SELECTED, 0.55));
        }
        tag_paper(r, word, pen.tint(if *on { PLUM } else { fade(PLUM, 0.75) }), (paper, line, 1.6), *on, m, t);
        draw_circle(top.x, top.y + 6.0 * m, 2.4 * m, line); // the eyelet
        tap(r, None)
    }
}

/// A tag's paper: `(fill, outline, outline width)`, its lines in `pen`, the last on its baseline 8 above the
/// bottom and each one 19 above the next, and a corner sparkle when `lit`.
fn tag_paper(r: Rect, word: &str, pen: Pen, (paper, line, lw): (Color, Color, f32), lit: bool, m: f32, t: f32) {
    rrect_fill(r, 8.0 * m, |_| paper);
    outline(&rrect_points(r, 8.0 * m), lw * m, line);
    let n = word.lines().count();
    for (i, l) in word.lines().enumerate() {
        text(pen, l, vec2(r.center().x, r.bottom() - (8.0 + 19.0 * (n - 1 - i) as f32) * m), 0.5);
    }
    if lit {
        jewel::sparkle(vec2(r.right() - 2.0 * m, r.y + 2.0 * m), 7.0 * m * (0.8 + 0.2 * (t * 3.0).sin()), 0.0, WHITE);
    }
}

/// A name tag over `at`, a cell's top centre (#192: a new board element's name): the paper tag 28 tall with a pink
/// outline, its top 40 above `at`, bobbing 2 px, a pointer under it toward the cell.
pub fn name_tag(at: Vec2, word: &str) {
    let (m, t) = (Mock::new().m, get_time() as f32);
    let w = measure(Style::Speech.px(15.0 * m), word) + 26.0 * m;
    let bob = 2.0 * m * (t * 2.0).sin().abs();
    let r = Rect::new(at.x - w / 2.0, at.y - 40.0 * m - bob, w, 28.0 * m);
    draw_triangle(vec2(at.x - 6.0 * m, r.bottom() - 1.0), vec2(at.x + 6.0 * m, r.bottom() - 1.0), vec2(at.x, r.bottom() + 7.0 * m), CREAM_PALE);
    tag_paper(r, word, Style::Speech.px(15.0 * m).tint(PLUM), (CREAM_PALE, PINK, 1.4), true, m, t);
}

/// A garland across the screen at mock `y` holding `words` as tags, `on` the picked one. The tag tapped, if any.
pub fn tags(jw: &Jewels, k: &Mock, y: f32, words: &[&str], on: usize) -> Option<usize> {
    garland_tags(jw, k, y, words, on, false)
}

/// `tags`, but tag `j` is written in hand `j`: the handwriting picker (#647).
pub fn hand_tags(jw: &Jewels, k: &Mock, y: f32, words: &[&str], on: usize) -> Option<usize> {
    garland_tags(jw, k, y, words, on, true)
}

fn garland_tags(jw: &Jewels, k: &Mock, y: f32, words: &[&str], on: usize, hands: bool) -> Option<usize> {
    let gp = crate::screens::garland(k.p(22.0, y), k.p(368.0, y), 16.0 * k.m, 20, 4, k.m);
    let mut hit = None;
    for (j, w) in words.iter().enumerate() {
        let tag = Tag::new(gp((j as f32 + 0.5) / words.len() as f32), w, j == on).phase(j as f32);
        if if hands { tag.hand(j) } else { tag }.draw(jw).tapped {
            hit = hit.or(Some(j)); // the first tag under the tap, not the last one drawn
        }
    }
    hit
}

/// A cream paper card (#603: the name tag): a plum line inset 6, a rose ribbon loop at its top
/// centre, on a lavender glow.
pub fn paper(jw: &Jewels, r: Rect, m: f32) {
    jw.glow(r.center(), r.w * 0.7, fade(GLOW_LAVENDER, 0.3));
    rrect_fill(r, 14.0 * m, |_| CREAM_PALE);
    outline(&rrect_points(Rect::new(r.x + 6.0 * m, r.y + 6.0 * m, r.w - 12.0 * m, r.h - 12.0 * m), 10.0 * m), m, fade(PLUM, 0.35));
    draw_circle_lines(r.center().x, r.y - 2.0 * m, 9.0 * m, 3.0 * m, PINK);
}

/// A way down from `from` to screen y `floor` (#192: the star seed's path): gold dots every 9, a sparkle running them
/// every 1.6 s, and a chevron at the floor.
pub fn way_down(from: Vec2, floor: f32) {
    let (m, t) = (Mock::new().m, get_time() as f32);
    let mut y = from.y;
    while y < floor {
        draw_circle(from.x, y, 1.6 * m, fade(STAR_GOLD, 0.8));
        y += 9.0 * m;
    }
    jewel::sparkle(vec2(from.x, from.y + (floor - from.y) * (t / 1.6).fract()), 8.0 * m, 0.0, STAR_GOLD);
    for side in [-8.0, 8.0] {
        draw_line(from.x + side * m, floor - 8.0 * m, from.x, floor, 2.0 * m, STAR_GOLD);
    }
}

/// The tutorial's white pointing hand, its fingertip at `tip`, `s` px long (the board's guide, the first spell's orb).
pub fn hand(tip: Vec2, s: f32) {
    let (fw, palm) = (s * 0.26, Rect::new(tip.x - s * 0.2, tip.y + s * 0.45, s * 0.62, s * 0.55));
    for (grow, col) in [(s * 0.06, INK), (0.0, WHITE)] {
        draw_circle(tip.x, tip.y + fw / 2.0, fw / 2.0 + grow, col);
        draw_rectangle(tip.x - fw / 2.0 - grow, tip.y + fw / 2.0, fw + 2.0 * grow, s * 0.6, col);
        rrect_fill(Rect::new(palm.x - grow, palm.y - grow, palm.w + 2.0 * grow, palm.h + 2.0 * grow), s * 0.18, |_| col);
    }
}

/// Desktop preview (SIGILS_GALLERY=controls, or controls2): every kit control in every state, one band per state.
/// Page 0 has the pills, the plate and the settings row; page 1 the lockets, toggle, charm and tile.
pub fn gallery(jw: &Jewels, page: usize) {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, NIGHT);
    let (lv, soon) = (State::Locked { why: "", at_level: Some(5) }, State::Soon);
    let states = [("normal", State::Normal), ("selected", State::Selected), ("pressed", State::Pressed), ("disabled", State::Disabled { why: "" }), ("locked", lv), ("soon", soon)];
    for (i, (name, s)) in states.into_iter().enumerate() {
        let y = 30.0 + i as f32 * 134.0;
        text(Style::Caption.px(12.0f32.max(13.0 * m)).tint(LABEL), &format!("{} · {name}", ["pills, plate, row", "lockets, toggle, charm, tile"][page]), k.p(16.0, y), 0.0);
        if page == 0 {
            Pill::primary(k.r(16.0, y + 14.0, 100.0, 36.0), "go").state(s).paint();
            Pill::secondary(k.r(130.0, y + 14.0, 100.0, 36.0), "later").state(s).paint();
            Plate::new(k.r(244.0, y + 12.0, 130.0, 40.0), "begin", Gem::SKY).state(s).draw(jw);
            Row::new(y + 66.0, 3, "sound", Tail::Value("on", SILVER, false)).state(s).draw(jw, &k);
        } else {
            Locket::new(k.p(48.0, y + 46.0), 22.0 * m, Gem::SKY).label("").state(s).draw(jw, &|c| icon::draw(Icon::Back, c, 18.0 * m, SILVER));
            Toggle::new(k.p(120.0, y + 40.0), Icon::Sound, 3, "sound", true).state(s).draw(jw);
            Charm::new(CharmKind::Leaf, k.p(196.0, y + 16.0), 18.0 * m, "").state(s).phase(now).draw(jw);
            Tile::new(k.r(256.0, y + 18.0, 118.0, 84.0), false).state(s).draw(jw, &|r, _| {
                sv(r, 16.0 * m, m);
                jw.draw(0, r.center(), 12.0 * m, now, 0, Pose::default());
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_label_clears_its_rune_by_the_gap() {
        let _serial = crate::ui::local::serial();
        let r = Rect::new(10.0, 0.0, 300.0, 52.0); // m = 1, rune at x = 36, radius 12
        let (left, right) = plate_label_span(r);
        assert!(left >= 36.0 + 12.0 + 8.0, "left {left}");
        assert!(right > left && right <= r.right());
    }

    #[test]
    fn a_shared_caption_size_below_the_ladder_floor_is_kept() {
        let _serial = crate::ui::local::serial();
        let ch = Charm::new(CharmKind::Item(0), vec2(0.0, 0.0), 27.0, "x").label_px(10.0);
        assert_eq!(ch.caption_pen(27.0, 1.0).size, 10.0, "a fitted size under 13 must not snap back up (6924faab)");
    }

    #[test]
    fn small_targets_grow_to_the_minimum_about_their_centre() {
        let _serial = crate::ui::local::serial();
        let r = min_hit(Rect::new(10.0, 20.0, 20.0, 60.0), 44.0);
        assert_eq!((r.w, r.h), (44.0, 60.0), "only the short side grows");
        assert_eq!(r.center(), vec2(20.0, 50.0));
        let big = Rect::new(0.0, 0.0, 100.0, 50.0);
        assert_eq!(min_hit(big, 44.0), big, "a big target is left alone");
    }

    #[test]
    fn link_hit_rects_are_44_mockup_px_tall() {
        let _serial = crate::ui::local::serial();
        for m in [0.8, 1.0, 2.0] {
            for size in [13.0, 15.0, 17.0] {
                let r = link_hit(10.0, 100.0, size * m, 80.0, m);
                assert!(r.h >= 44.0 * m - 1e-3, "{} < {}", r.h, 44.0 * m);
                assert!((r.center().y - (100.0 - size * m / 2.0)).abs() < 1e-3, "centred on the text");
            }
        }
    }

    #[test]
    fn a_picked_tag_lifts_in_rose_and_an_unpicked_one_dims() {
        let _serial = crate::ui::local::serial();
        let ((up, paper_on, line_on), (down, paper_off, line_off)) = (tag_look(true), tag_look(false));
        assert_eq!((up, down), (14.0, 22.0), "picked hangs 14 below its hook, unpicked 22");
        assert_eq!((paper_on, line_on), (CREAM_PALE, SELECTED));
        assert_eq!(paper_off, mix(CREAM_PALE, DIM_VIOLET, 0.35));
        assert_eq!(line_off, fade(PLUM, 0.5));
    }

    #[test]
    fn the_picker_row_is_74_apart() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: vec2(10.0, 20.0), m: 2.0 };
        assert_eq!(lockets(&k, 0), vec2(102.0, 1316.0));
        assert_eq!(lockets(&k, 3) - lockets(&k, 2), vec2(148.0, 0.0));
    }

    #[test]
    fn a_press_is_a_tap_a_hold_or_a_drag_by_time_and_distance() {
        let _serial = crate::ui::local::serial();
        assert_eq!(phase(0.1, 0.0, true, false), Phase::Pending);
        assert_eq!(phase(0.2, 3.0, false, false), Phase::Tap); // lifted early, barely moved
        assert_eq!(phase(0.45, 3.0, true, false), Phase::Card); // rested long enough
        assert_eq!(phase(0.9, 0.0, false, true), Phase::Closed); // lifting from a hold is no tap
        assert_eq!(phase(0.2, 30.0, true, false), Phase::Drag); // strayed first: a drag
        assert_eq!(phase(2.0, 30.0, true, false), Phase::Drag); // and a long drag is never a hold
        assert_eq!(phase(0.9, 30.0, false, true), Phase::Drag); // a card that was strayed from is no tap either
    }

    #[test]
    fn the_press_that_opened_a_sheet_is_no_hold_and_no_tap() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016"); // a fixed clock, so no GL context is needed
        let r = Rect::new(0.0, 0.0, 100.0, 100.0);
        let at = r.center();
        for duration in [HOLD_S / 2.0, HOLD_S + 0.5] {
            hold_frame(at, true, true, 0.0, 1.0);
            swallow_press();
            hold_frame(at, false, true, duration, 1.0);
            assert_eq!(hold_or_tap(r), HoldTap::default());
            hold_frame(at, false, false, duration + 0.01, 1.0);
            assert_eq!(hold_or_tap(r), HoldTap::default(), "the lift is swallowed too");
            assert_eq!(hold_or_tap(r), HoldTap::default(), "even for the next tile asked");
        }
        hold_frame(at, true, true, 1.0, 1.0);
        hold_frame(at, false, false, 1.1, 1.0);
        assert!(hold_or_tap(r).tapped, "the next quick press is its own");
    }

    #[test]
    fn the_tile_fills_then_fires_once_while_held_and_ignores_the_lift() {
        let _serial = crate::ui::local::serial();
        let tile = Rect::new(0.0, 0.0, 44.0, 44.0);
        let frame = |pressed, down, now| {
            hold_frame(tile.center(), pressed, down, now, 1.0);
            hold_or_tap(tile)
        };
        assert_eq!(frame(true, true, 0.0), HoldTap::default());
        assert_eq!(frame(false, true, HOLD_S / 2.0), HoldTap { fill: 0.5, ..Default::default() });
        assert_eq!(frame(false, true, HOLD_S), HoldTap { fill: 1.0, held: true, tapped: false });
        assert_eq!(frame(false, true, HOLD_S + 0.1), HoldTap { fill: 1.0, ..Default::default() });
        assert_eq!(frame(false, false, HOLD_S + 0.2), HoldTap::default());
    }

    #[test]
    fn a_new_press_fires_again_after_a_hold_whose_tile_vanished() {
        let _serial = crate::ui::local::serial();
        let tile = Rect::new(0.0, 0.0, 44.0, 44.0);
        let frame = |pressed: bool, down: bool, now: f64, ask: bool| {
            hold_frame(tile.center(), pressed, down, now, 1.0);
            if ask { hold_or_tap(tile) } else { HoldTap::default() }
        };
        frame(true, true, 0.0, true);
        assert!(frame(false, true, HOLD_S, true).held);
        frame(false, false, HOLD_S + 0.1, false); // lifts with the tile gone: nothing asks
        frame(true, true, 5.0, true);
        assert!(frame(false, true, 5.0 + HOLD_S, true).held, "the new hold fires again");
    }

    #[test]
    fn tap_on_lift_waits_for_the_lift_and_ignores_a_rest_that_becomes_a_drag() {
        let _serial = crate::ui::local::serial();
        std::env::set_var("SIGILS_STEP", "0.016");
        let r = Rect::new(0.0, 0.0, 100.0, 100.0);
        let at = r.center();
        hold_frame(at, true, true, 0.0, 1.0);
        assert!(!tap_on_lift(r), "not while down");
        hold_frame(at, false, true, 0.6, 1.0);
        assert!(!tap_on_lift(r), "not while resting past HOLD_S");
        hold_frame(at + vec2(40.0, 0.0), false, true, 0.7, 1.0);
        assert!(!tap_on_lift(r));
        hold_frame(at + vec2(40.0, 0.0), false, false, 0.8, 1.0);
        assert!(!tap_on_lift(r), "a rest then a 40 px move fires nothing");
        hold_frame(at, true, true, 1.0, 1.0);
        hold_frame(at, false, true, 1.6, 1.0);
        hold_frame(at, false, false, 1.7, 1.0);
        assert!(tap_on_lift(r), "a rest then a lift in place fires");
        hold_frame(at, false, false, 1.8, 1.0);
        assert!(!tap_on_lift(r), "once");
    }

    #[test]
    fn a_hold_ends_without_a_tap_and_a_quick_press_taps() {
        let _serial = crate::ui::local::serial();
        let at = vec2(50.0, 50.0);
        hold_frame(at, true, true, 0.0, 1.0);
        assert_eq!(VERDICT.get().unwrap().phase, Phase::Pending);
        hold_frame(at, false, true, 0.5, 1.0);
        assert_eq!(VERDICT.get().unwrap().phase, Phase::Card);
        hold_frame(at, false, false, 0.7, 1.0);
        assert!(hold_ended() && VERDICT.get().unwrap().phase == Phase::Closed);
        hold_frame(at, true, true, 1.0, 1.0);
        hold_frame(at, false, false, 1.1, 1.0);
        assert!(!hold_ended() && VERDICT.get().unwrap().phase == Phase::Tap);
    }

    #[test]
    fn dead_taps_exclude_control_hits_holds_and_drags() {
        let _serial = crate::ui::local::serial();
        let at = vec2(30.0, 40.0);
        hold_frame(at, true, true, 0.0, 1.0);
        state::press_at(at, 0.0);
        hold_frame(at, false, false, 0.1, 1.0);
        assert_eq!(unclaimed_tap(), None);
        hold_frame(at, true, true, 1.0, 1.0);
        hold_frame(at + vec2(20.0, 0.0), false, true, 1.1, 1.0);
        hold_frame(at, false, false, 1.2, 1.0);
        assert_eq!(unclaimed_tap(), None);
        hold_frame(at, true, true, 2.0, 1.0);
        hold_frame(at, false, true, 2.6, 1.0);
        hold_frame(at, false, false, 2.7, 1.0);
        assert_eq!(unclaimed_tap(), None);
        hold_frame(at, true, false, 3.0, 1.0);
        assert_eq!(unclaimed_tap(), Some(at));
    }
}
