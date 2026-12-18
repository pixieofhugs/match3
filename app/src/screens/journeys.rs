//! The journey sky (#1466): every open journey drawn as the picture it is about (a drop, a heart, a crescent, a
//! sunrise, a sneaker, a teacup), done in gold, the active one bright with its next star breathing, the rest faint.
//! A tap opens that journey's card: its goal, its charms, and Begin (or what it is doing now).
use super::*;
use crate::chibi::Act;
use crate::frame::Kit;
use crate::ui::local::Local;
use coven_meta::Save;
use coven_meta::body_charm::{Active, BodyCharm, BodyCharms, Journey, JOURNEYS};
use std::f32::consts::{PI, TAU};
use ui::control::{self, BodyLocket, Link, Lit, Plate};

/// The journey whose card is open.
static CARD: Local<Option<Journey>> = Local::new(None);

/// The vow being made on `j`'s card (#1467): how full the held breath is, the charm to graduate when it fills, and,
/// once it has, when it did and the first charm that joined the garland.
#[derive(Clone)]
struct Vow {
    fill: f32,
    grad: Option<String>,
    joined: Option<(f64, BodyCharm)>,
}

static VOW: Local<Option<Vow>> = Local::new(None);

/// Opens `j`'s card the next time the page draws (FocusDone's "a new path!" offer, #1466).
pub fn open_card(j: Journey) {
    CARD.set(Some(j));
    super::charms::show_journeys_tab(); // the card is only drawn on the journeys tab
}

/// The open card, if any.
pub fn card() -> Option<Journey> {
    CARD.get()
}

/// Clears the open card on the way out.
pub fn leave() {
    CARD.set(None);
    VOW.set(None);
}

/// How a journey stands in the sky.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Done,
    Active,
    Paused,
    Open,
}

/// What `j`'s card offers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Card {
    Begin,
    WalkAgain,
    CarryOn,
    /// Paused, but the garland lacks room for the rest of its charms: no button, "free a hook first".
    FreeAHook,
    OnPath,
    /// Another journey is active: no button, "one path at a time".
    OneAtATime,
    /// The garland lacks room for its charms: ask which one is a habit now (graduation) before it begins.
    Graduate,
}

/// The card state for `j`: the button's meaning, or why there is none.
pub fn card_state(b: &BodyCharms, j: Journey) -> Card {
    let js = &b.journeys;
    match js.active.map(|a| a.journey) {
        Some(a) if a == j => Card::OnPath,
        Some(_) => Card::OneAtATime,
        None if js.paused.iter().any(|p| p.journey == j) => if b.fits(j) { Card::CarryOn } else { Card::FreeAHook },
        None if !b.fits(j) => Card::Graduate,
        None if js.done.iter().any(|d| d.0 == j) => Card::WalkAgain,
        None => Card::Begin,
    }
}

/// The five steps lit so far: the vow (lit once vowed; Body is vowed at the first focus (#1469), so an unvowed Body, a new save or one that skipped the vow, shows its vow star dark), the setting-up spell, then the charms joined.
fn lit_of(a: &Active) -> [bool; 5] {
    [a.vowed, a.spell_done, a.charms_joined >= 1, a.charms_joined >= 2, a.charms_joined >= 3]
}

/// How `j` stands, and which of its five steps are lit.
pub fn status(b: &BodyCharms, j: Journey) -> (Mode, [bool; 5]) {
    let js = &b.journeys;
    if let Some(a) = js.active.filter(|a| a.journey == j) {
        (Mode::Active, lit_of(&a))
    } else if let Some(a) = js.paused.iter().find(|a| a.journey == j) {
        (Mode::Paused, lit_of(a))
    } else if js.done.iter().any(|d| d.0 == j) {
        (Mode::Done, [true; 5])
    } else {
        (Mode::Open, [false; 5])
    }
}

/// Catmull-Rom through hand-placed points, so a figure stays soft and never a polygon.
fn spline(p: &[(f32, f32)], closed: bool, u: f32) -> Vec2 {
    let n = p.len();
    let m = if closed { n } else { n - 1 };
    let x = u * m as f32;
    let i = (x as usize).min(m - 1);
    let t = x - i as f32;
    let g = |k: isize| {
        let k = if closed { k.rem_euclid(n as isize) as usize } else { k.clamp(0, n as isize - 1) as usize };
        vec2(p[k].0, p[k].1)
    };
    let (p0, p1, p2, p3) = (g(i as isize - 1), g(i as isize), g(i as isize + 1), g(i as isize + 2));
    0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
}

/// A sneaker from the side: heel, sole, toe, laces, ankle.
const SHOE: [(f32, f32); 11] = [(0.1, 0.1), (0.3, 0.12), (0.4, 0.36), (0.6, 0.5), (0.86, 0.58), (0.99, 0.7), (0.96, 0.85), (0.55, 0.88), (0.12, 0.88), (0.04, 0.78), (0.05, 0.42)];
/// A teacup: rim, bowl, foot.
const CUP: [(f32, f32); 8] = [(0.02, 0.3), (0.06, 0.55), (0.18, 0.78), (0.38, 0.88), (0.58, 0.78), (0.7, 0.55), (0.74, 0.3), (0.38, 0.27)];

/// A point `u` (0..1) along `j`'s picture, in a 0..1 square.
fn shape(j: Journey, u: f32) -> Vec2 {
    let a = u * TAU;
    match j {
        Journey::Body => vec2(0.5 + 0.5 * a.sin() * (a / 2.0).sin().powf(1.4), (1.0 - a.cos()) / 2.0),
        Journey::People => {
            let (x, y) = (16.0 * a.sin().powi(3), 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos());
            vec2(0.5 + x / 34.0, 0.42 - y / 34.0)
        }
        Journey::Nights => {
            // the outer circle's left edge, then the bite (a second circle) back up, tipped like a resting moon
            let (d, r2) = (0.22f32, 0.42f32);
            let ix = (d * d + 0.25 - r2 * r2) / (2.0 * d);
            let h = (0.25 - ix * ix).sqrt();
            let (a1, a2) = (h.atan2(ix), h.atan2(ix - d));
            let (x, y) = if u < 0.6 {
                let a = a1 + u / 0.6 * (TAU - 2.0 * a1);
                (0.5 * a.cos(), 0.5 * a.sin())
            } else {
                let a = (TAU - a2) - (u - 0.6) / 0.4 * (TAU - 2.0 * a2);
                (d + r2 * a.cos(), r2 * a.sin())
            };
            let (c, s) = ((-0.35f32).cos(), (-0.35f32).sin());
            vec2(0.5 + x * c - y * s, 0.5 - (x * s + y * c))
        }
        Journey::Mornings if u < 0.7 => {
            let a = PI - u / 0.7 * PI;
            vec2(0.5 + 0.4 * a.cos(), 0.78 - 0.55 * a.sin())
        }
        Journey::Mornings => vec2(0.9 * (1.0 - (u - 0.7) / 0.3), 0.78),
        Journey::Move => spline(&SHOE, true, u),
        Journey::Rest => spline(&CUP, true, u),
    }
}

/// Where `j`'s five step stars sit along its picture (the vow, the spell, three charms), how many small stars fill
/// each gap (and the last, closing one), whether the picture closes on itself, and its box in mock px.
fn plan(j: Journey) -> ([f32; 5], usize, usize, bool, (f32, f32)) {
    match j {
        Journey::Body => ([0.0, 0.22, 0.5, 0.66, 0.84], 2, 2, true, (110.0, 120.0)),
        Journey::People => ([0.0, 0.2, 0.5, 0.7, 0.86], 2, 2, true, (130.0, 115.0)),
        Journey::Nights => ([0.02, 0.16, 0.3, 0.44, 0.58], 1, 5, true, (105.0, 140.0)),
        Journey::Mornings => ([0.0, 0.17, 0.35, 0.53, 0.7], 1, 1, false, (140.0, 100.0)),
        Journey::Move => ([0.0, 0.22, 0.42, 0.6, 0.8], 1, 1, true, (130.0, 100.0)),
        Journey::Rest => ([0.0, 0.2, 0.38, 0.56, 0.74], 1, 1, true, (120.0, 110.0)),
    }
}

/// Every star in walking order as (u along the picture, its step if it is one of the five).
fn stars(j: Journey) -> Vec<(f32, Option<usize>)> {
    let (steps, fill, close_fill, closed, _) = plan(j);
    let ends: Vec<f32> = steps.iter().copied().chain([if closed { 1.0 } else { steps[4] + (1.0 - steps[4]) * 0.999 }]).collect();
    let mut out = vec![];
    for k in 0..5 {
        out.push((ends[k], Some(k)));
        let nf = if k == 4 && closed { close_fill } else { fill };
        out.extend((0..nf).map(|i| (ends[k] + (ends[k + 1] - ends[k]) * (i + 1) as f32 / (nf + 1) as f32, None)));
    }
    if !closed {
        out.push((1.0, None));
    }
    out
}

/// One journey's figure, drawn into `b` (screen px): its faint picture, gold lines to the last star lit, and the stars.
/// `labels` names each step beside its star (the card), kept inside the given rect. `calm` rests every twinkle.
pub struct Figure {
    pub j: Journey,
    pub b: Rect,
    pub mode: Mode,
    pub lit: [bool; 5],
    pub r: f32,
    pub t: f32,
    pub calm: bool,
    /// 1.0 normally; lower for a background keepsake (Main's sky), whose stars still flare to full on a burst.
    pub dim: f32,
    pub labels: Option<([String; 5], Rect)>,
}

impl Figure {
    pub fn draw(&self, jw: &Jewels) {
        let (j, mode, m) = (self.j, self.mode, Mock::new().m);
        let fade = |c: Color, a: f32| crate::fade(c, a * self.dim);
        let (steps, _, _, closed, _) = plan(j);
        let at = |u: f32| vec2(self.b.x, self.b.y) + shape(j, u) * vec2(self.b.w, self.b.h);
        let ghost = match mode {
            Mode::Done => 0.32,
            Mode::Active | Mode::Paused => 0.2,
            Mode::Open => 0.14,
        };
        let curve: Vec<Vec2> = (0..=120).map(|i| at(i as f32 / 120.0)).collect();
        for w in curve.windows(2) {
            ui::light::line(w[0], w[1], 5.0 * m, fade(STAR_GOLD, ghost * 0.35));
            ui::light::line(w[0], w[1], 1.0 * m, fade(STAR_GOLD, ghost * 0.9));
        }
        let (bx, by, bw, bh) = (self.b.x, self.b.y, self.b.w, self.b.h);
        let faint = fade(STAR_GOLD, ghost * 1.4);
        match j {
            Journey::Mornings => {
                for k in 0..5 {
                    let a = PI * (0.15 + k as f32 * 0.175);
                    let ray = |s: f32, h: f32| vec2(bx + bw * (0.5 + s * a.cos()), by + bh * (0.78 - h * a.sin()));
                    ui::light::line(ray(0.48, 0.66), ray(0.6, 0.82), 1.2 * m, faint);
                }
            }
            Journey::Rest => draw_ellipse_lines(bx + bw * 0.83, by + bh * 0.5, bw * 0.11, bh * 0.15, 0.0, 2.2 * m, faint), // the handle
            Journey::Move => ui::light::line(vec2(bx + bw * 0.06, by + bh * 0.76), vec2(bx + bw * 0.97, by + bh * 0.76), 1.0 * m, faint), // the ground
            _ => {}
        }
        let col = if mode == Mode::Open { SILVER_PALE } else if mode == Mode::Paused { mix(STAR_GOLD, SILVER, 0.4) } else { STAR_GOLD };
        let reach = match mode {
            Mode::Done => 1.0,
            Mode::Active | Mode::Paused => (0..5).rev().find(|&k| self.lit[k]).map_or(-1.0, |k| steps[k]),
            Mode::Open => -1.0,
        };
        let seq = stars(j);
        let t = if self.calm { 0.0 } else { self.t };
        let ends = seq.iter().map(|s| s.0).skip(1).chain(closed.then_some(1.0));
        for (i, (&(u1, _), u2)) in seq.iter().zip(ends).enumerate() {
            let (a, b) = (at(u1), at(u2));
            if u2 <= reach + 1e-6 {
                ui::light::line(a, b, 1.2 * m, fade(col, 0.85));
                if !self.calm && mode != Mode::Paused {
                    // a shimmer runs along every gold line, each on its own clock
                    let s = (t * (0.3 + 0.12 * jewel::hash(j as u32 * 31 + i as u32, 4)) + jewel::hash(j as u32 * 31 + i as u32, 5)).fract();
                    let p = a.lerp(b, s);
                    jw.glow(p, 9.0 * m, fade(GLOW_GOLD, 0.45 * (s * PI).sin()));
                    ui::light::dot(p, 1.5 * m, fade(WHITE, 0.9 * (s * PI).sin()));
                }
            } else {
                dotted(&[a, b], 5.0 * m, 0.6 * m, fade(col, 0.3));
            }
        }
        let next = (mode == Mode::Active).then(|| self.lit.iter().position(|l| !l)).flatten();
        for (i, &(u, step)) in seq.iter().enumerate() {
            let p = at(u);
            let Some(k) = step else {
                let tw = 0.75 + 0.25 * (t * 1.7 + i as f32 * 2.1).sin();
                ui::light::dot(p, (1.1 + jewel::hash(j as u32, i as u32) * 1.0) * m, fade(WHITE, if mode == Mode::Open { 0.45 } else { 0.8 * tw }));
                continue;
            };
            let seed = j as u32 * 10 + k as u32;
            let r = self.r * if k == 0 || k == 4 { 1.15 } else { 0.9 };
            let lit = self.lit[k] && mode != Mode::Open;
            if lit {
                // uneven clocks: each star twinkles at its own pace and phase, and now and then throws a little burst
                let pulse = 1.0 + 0.18 * (t * (1.3 + 1.4 * jewel::hash(seed, 1)) + jewel::hash(seed, 2) * TAU).sin();
                let live = if mode == Mode::Paused { 0.6 } else { 1.0 };
                let ph = (t / (2.6 + 2.4 * jewel::hash(seed, 3)) + jewel::hash(seed, 6)).fract();
                let flare = if ph < 0.22 { 1.0 / self.dim } else { 1.0 }; // a soft star brightens as it bursts
                jw.glow(p, r * 3.0 * pulse, fade(GLOW_GOLD, 0.5 * live * flare));
                jewel::sparkle_keep(p, r * 1.3 * pulse, 0.0, fade(col, live * flare));
                jewel::sparkle_keep(p, r * 0.7, 0.0, fade(WHITE, live * flare));
                if !self.calm && mode != Mode::Paused && ph < 0.22 {
                    let q = ph / 0.22;
                    for d in 0..6 {
                        let a = d as f32 * TAU / 6.0 + jewel::hash(seed, 7);
                        ui::light::dot(p + Vec2::from_angle(a) * r * (1.2 + 2.2 * q), r * 0.16 * (1.0 - q), fade(STAR_GOLD, 0.9 * (1.0 - q)));
                    }
                }
            } else if next == Some(k) {
                // the next star breathes
                let br = 0.5 + 0.5 * (t * 2.2 + jewel::hash(seed, 2) * TAU).sin();
                jw.glow(p, r * (2.2 + 0.8 * br), fade(GLOW_GOLD, 0.25 + 0.2 * br));
                ui::light::ring(p, r * (1.25 + 0.25 * br), 1.0 * m, fade(STAR_GOLD, 0.6 + 0.3 * br));
                jewel::sparkle_keep(p, r * (0.8 + 0.2 * br), 0.0, fade(WHITE, 0.7 + 0.3 * br));
            } else {
                jewel::sparkle_keep(p, r * 0.75, 0.0, fade(col, 0.55));
            }
            if let Some((names, within)) = &self.labels {
                let left = shape(j, u).x < 0.45;
                let tint = if lit { STAR_GOLD } else if next == Some(k) { SILVER } else { LABEL };
                let x = p.x + if left { -(r * 2.0 + 6.0 * m) } else { r * 2.0 + 6.0 * m };
                let room = if left { x - within.x } else { within.right() - x };
                let line = format!("{} · {}", k + 1, names[k]);
                text(Style::Small.px(12.0 * m).fit(&line, room).tint(tint), &line, vec2(x, p.y + 4.0 * m), if left { 1.0 } else { 0.0 });
            }
        }
    }
}

/// Where step star `k` of `j`'s figure sits when drawn into `b`.
pub fn star_at(j: Journey, b: Rect, k: usize) -> Vec2 {
    vec2(b.x, b.y) + shape(j, plan(j).0[k]) * vec2(b.w, b.h)
}

/// `j`'s figure's own proportions.
pub fn plan_size(j: Journey) -> (f32, f32) {
    plan(j).4
}

/// Draws `j`'s figure small in a square around `c`, as Main's locket icon (the active journey's picture).
pub fn icon(jw: &Jewels, b: &BodyCharms, j: Journey, c: Vec2, size: f32, t: f32) {
    let (mode, lit) = status(b, j);
    let (w, h) = plan(j).4;
    let s = size / w.max(h);
    let calm = motion::reduced();
    Figure { j, b: Rect::new(c.x - w * s / 2.0, c.y - h * s / 2.0, w * s, h * s), mode, lit, r: 2.6 * Mock::new().m, t, calm, dim: 1.0, labels: None }.draw(jw);
}

/// Each journey's own spot in Main's sky (mock px x, y, side), in `Journey` order: clear of her thought cloud, the way
/// home, her, the journal and the lockets, so the sky fills like a sticker book (#1480).
pub const MAIN_SPOTS: [(f32, f32, f32); 6] = [(162.0, 117.0, 60.0), (228.0, 117.0, 60.0), (322.0, 162.0, 60.0), (322.0, 228.0, 60.0), (92.0, 466.0, 60.0), (20.0, 466.0, 60.0)];
/// A constellation settling into its spot: which journey, and when it began.
static SETTLE: Local<Option<(Journey, f32)>> = Local::new(None);
const SETTLE_SECS: f32 = 3.6;

/// Main is shown: a journey just finished for the first time starts settling into its spot, once.
pub fn begin_settle(js: &mut coven_meta::body_charm::Journeys, now: f32) {
    if let Some(j) = js.pending_settle.take() {
        SETTLE.set(Some((j, now)));
    }
}

/// `j`'s figure sized to fit `spot` (mock px), keeping its proportions.
fn spot_rect(k: &Mock, j: Journey) -> Rect {
    let (x, y, side) = MAIN_SPOTS[j as usize];
    let (w, h) = plan(j).4;
    let s = side / w.max(h);
    k.r(x + (side - w * s) / 2.0, y + (side - h * s) / 2.0, w * s, h * s)
}

/// Main's sky behind her: done journeys in soft gold, the active one faint with its lit stars gold. Decoration only.
pub fn main_sky(jw: &Jewels, k: &Mock, save: &Save, t: f32) {
    let m = k.m;
    let settling = SETTLE.get().filter(|s| !motion::reduced() && t - s.1 < SETTLE_SECS); // reduced motion: straight to the settled sky
    for j in JOURNEYS {
        let (mode, lit) = status(&save.body_charms, j);
        let b = spot_rect(k, j);
        if let Some((_, since)) = settling.filter(|s| s.0 == j) {
            let q = (t - since) / SETTLE_SECS;
            let land = 1.0 - 0.5 * ((t - since - (SETTLE_SECS - 0.3)) / 0.3).clamp(0.0, 1.0); // ends at the keepsake's dim, so the swap doesn't jump
            let (arrive, draw) = ((q / 0.5).min(1.0), ((q - 0.5) / 0.5).clamp(0.0, 1.0));
            let at = |u: f32| vec2(b.x, b.y) + shape(j, u) * vec2(b.w, b.h);
            let seq = stars(j);
            let n = seq.len() as f32;
            // lines draw along the picture once the stars are in
            let curve: Vec<Vec2> = (0..=(120.0 * draw) as usize).map(|i| at(i as f32 / 120.0)).collect();
            for w in curve.windows(2) {
                ui::light::line(w[0], w[1], 1.2 * m, fade(STAR_GOLD, 0.85 * land));
            }
            for (i, &(u, _)) in seq.iter().enumerate() {
                let a = ui::light::ease((arrive * 1.6 - 0.6 * i as f32 / n).clamp(0.0, 1.0)); // each star's own start
                let p = at(u) + vec2(18.0, -46.0) * m * (1.0 - a);
                jw.glow(p, 9.0 * m, fade(GLOW_GOLD, 0.5 * a * land));
                jewel::sparkle_keep(p, 2.4 * m * a, 0.0, fade(STAR_GOLD, a * land));
            }
        } else if matches!(mode, Mode::Done | Mode::Active) {
            Figure { j, b, mode, lit, r: 2.2 * m, t, calm: motion::reduced(), dim: 0.5, labels: None }.draw(jw);
        }
    }
}

/// The sky tab: every journey she can walk, two to a row. A tap opens its card. `live` is false under a card.
pub fn sky(jw: &Jewels, k: &Mock, save: &Save, t: f32, calm: bool, live: bool) {
    let m = k.m;
    let level = save.progress.level();
    let b = &save.body_charms;
    if JOURNEYS.into_iter().any(|j| status(b, j).0 == Mode::Active) {
        text(Style::Small.px(13.0 * m).tint(LABEL), "one path at a time", k.p(195.0, 148.0), 0.5);
    }
    let shown = JOURNEYS.into_iter().filter(|&j| j.moon() <= level || status(b, j).0 != Mode::Open);
    for (i, j) in shown.enumerate() {
        let (cx, top) = (100.0 + 190.0 * (i % 2) as f32, 170.0 + 205.0 * (i / 2) as f32);
        let (mode, lit) = status(b, j);
        let (w, h) = plan(j).4;
        let n = lit.iter().filter(|l| **l).count();
        Figure { j, b: k.r(cx - w / 2.0, top + 60.0 - h / 2.0, w, h), mode, lit, r: if mode == Mode::Open { 4.5 } else { 5.5 } * m, t, calm, dim: 1.0, labels: None }.draw(jw);
        let (sub, tint) = match mode {
            Mode::Done => ("learned by heart ✨".to_string(), BLUSH),
            Mode::Active => (format!("on your path · {n} of 5"), BLUSH),
            Mode::Paused => (format!("resting · {n} of 5"), LABEL),
            Mode::Open => ("tap to look closer".to_string(), LABEL),
        };
        text(Style::Handwriting.px(19.0 * m).tint(if mode == Mode::Open { SILVER_PALE } else { STAR_GOLD }), j.name(), k.p(cx, top + 142.0), 0.5);
        text(Style::Small.px(11.5 * m).tint(tint), &sub, k.p(cx, top + 160.0), 0.5);
        if live && control::tap(k.r(cx - 90.0, top, 180.0, 175.0), None).tapped {
            CARD.set(Some(j));
        }
    }
}

/// The step names a card shows beside each star.
fn step_names(j: Journey) -> [String; 5] {
    let c = j.charms();
    let short = |i: usize| c[i].label().to_string();
    ["vow".into(), "setting-up spell".into(), short(0), short(1), short(2)]
}

/// `j`'s card: its goal, its picture with each step named, the charms it brings, and Begin or what the journey is
/// doing. True to close it.
pub fn card_view(kit: &Kit, k: &Mock, save: &mut Save, j: Journey, now: u64, t: f32) -> bool {
    let Kit { store, jw, .. } = *kit;
    let m = k.m;
    let day = coven_meta::bonus::day(now, focus_done::local_offset(now));
    if let Some(v) = VOW.with_borrow(|v| v.clone()) {
        return vow_view(kit, k, save, j, day, v, t);
    }
    scrim(jw, k);
    let panel = k.r(18.0, 96.0, 354.0, 704.0);
    sv(panel, 26.0 * m, m);
    text(Style::Heading.px(34.0 * m).fit(j.name(), panel.w - 24.0 * m).tint(CREAM), j.name(), k.p(195.0, 150.0), 0.5);
    text(Style::Handwriting.px(16.0 * m).tint(BLUSH), j.goal(), k.p(195.0, 178.0), 0.5);
    if card_state(&save.body_charms, j) == Card::OnPath {
        text(Style::Handwriting.px(15.0 * m).tint(STAR_GOLD), &format!("“{}”", j.vow()), k.p(195.0, 204.0), 0.5); // the vow she made
    }
    let (mode, lit) = status(&save.body_charms, j);
    let mode = if mode == Mode::Open { Mode::Active } else { mode }; // not begun: its first star waits, breathing
    let (w, h) = plan(j).4;
    let s = (190.0 / w).min(270.0 / h); // its own proportions, as big as the labels leave room for
    let figure = k.r(195.0 - w * s / 2.0, 365.0 - h * s / 2.0, w * s, h * s);
    Figure { j, b: figure, mode, lit, r: 7.0 * m, t, calm: motion::reduced(), dim: 1.0, labels: Some((step_names(j), k.r(30.0, 0.0, 330.0, 0.0))) }.draw(jw);
    text(Style::Small.px(13.0 * m).tint(LABEL), "it brings three charms", k.p(195.0, 548.0), 0.5);
    for (i, c) in j.charms().iter().enumerate() {
        let at = k.p(85.0 + 110.0 * i as f32, 592.0);
        _ = BodyLocket::new(at, 22.0 * m, c).lit(Lit::Suggested).draw(jw);
        if let Some(n) = save.body_charms.stand_in(c) {
            text(Style::Small.px(11.0 * m).fit(n, 100.0 * m).tint(STAR_GOLD), n, vec2(at.x, at.y + 38.0 * m), 0.5); // her own charm holds this place
        }
    }
    text(Style::Small.px(12.5 * m).tint(LABEL), "about 2 weeks · missed days wait for you", k.p(195.0, 684.0), 0.5);
    let plate = k.r(40.0, 704.0, 310.0, 58.0);
    let say = |s: &str| text(Style::Heading.px(21.0 * m).tint(STAR_GOLD), s, plate.center(), 0.5);
    let mut changed = false;
    match card_state(&save.body_charms, j) {
        Card::Begin | Card::WalkAgain => {
            let label = if card_state(&save.body_charms, j) == Card::Begin { "begin this path" } else { "walk it again" };
            if Plate::new(plate, label, 2).draw(jw).tapped {
                VOW.set(Some(Vow { fill: 0.0, grad: None, joined: None }));
            }
        }
        Card::CarryOn => changed = Plate::new(plate, "carry on", 2).draw(jw).tapped && save.body_charms.resume(j),
        Card::FreeAHook => text(Style::Body.px(14.0 * m).tint(STAR_GOLD), "free a hook on your garland first", plate.center(), 0.5),
        Card::OnPath => {
            say("on your path ✨");
            if Link::new("pause this path", k.p(195.0, 782.0), 14.0 * m, 0.5).draw().tapped {
                save.body_charms.pause();
                changed = true;
            }
        }
        Card::OneAtATime => say("one path at a time ✨"),
        Card::Graduate => {
            // as FocusDone's old offer did: each tap graduates one charm, until the path's charms fit and it begins
            text(Style::Body.px(14.0 * m).tint(STAR_GOLD), "your garland's full: is one a habit now?", k.p(195.0, 716.0), 0.5);
            let garland = save.body_charms.garland.clone();
            let pitch = (330.0 / garland.len().max(1) as f32).min(56.0);
            for (i, c) in garland.iter().enumerate() {
                let at = k.p(195.0 + pitch * (i as f32 - (garland.len() as f32 - 1.0) / 2.0), 756.0);
                if BodyLocket::new(at, 17.0 * m, c).lit(Lit::Suggested).draw(jw).tapped {
                    if save.body_charms.clone().begin(j, day, Some(&c.name)).is_some() {
                        // this one makes room: the vow comes next, and it graduates only once the vow is made
                        VOW.set(Some(Vow { fill: 0.0, grad: Some(c.name.clone()), joined: None }));
                        continue;
                    }
                    let learned = save.body_charms.journeys.learned.len();
                    save.take_journey(j, day, Some(&c.name));
                    if save.body_charms.journeys.learned.len() > learned {
                        crate::log::log("charm_graduate", &format!("name={}", c.name.replace(' ', "_")));
                    }
                    changed = true;
                }
            }
        }
    }
    if changed {
        store.write(save);
    }
    let (w, h) = (screen_width(), screen_height());
    control::tap(Rect::new(0.0, 0.0, w, panel.y), None).tapped || control::tap(Rect::new(0.0, panel.bottom(), w, h - panel.bottom()), None).tapped
}

/// Makes the vow once the breath is full (#1467): the journey begins and its first charm joins the garland. None
/// while the breath isn't full, or when the journey can't begin.
fn make_vow(save: &mut Save, j: Journey, day: u64, fill: f32, grad: Option<&str>) -> Option<BodyCharm> {
    if fill < 1.0 {
        return None;
    }
    let learned = save.body_charms.journeys.learned.len();
    let c = save.take_journey(j, day, grad)?;
    if save.body_charms.journeys.learned.len() > learned {
        crate::log::log("charm_graduate", &format!("name={}", grad.unwrap_or_default().replace(' ', "_")));
    }
    crate::log::log("journey_begin", &format!("name={}", j.name().replace(' ', "_")));
    Some(c)
}

/// The vow: hold the star, her cloud says the promise; when the ring is full the journey begins, star 1 lights and the
/// first charm flies to the garland. Always false (it hands back to the card); "not yet" or the back arrow leave it unmade.
fn vow_view(kit: &Kit, k: &Mock, save: &mut Save, j: Journey, day: u64, mut v: Vow, t: f32) -> bool {
    let Kit { store, jw, bee, .. } = *kit;
    let m = k.m;
    let calm = motion::reduced();
    scrim(jw, k);
    let panel = k.r(18.0, 96.0, 354.0, 704.0);
    sv(panel, 26.0 * m, m);
    text(Style::Heading.px(32.0 * m).tint(CREAM), "a promise", k.p(195.0, 150.0), 0.5);
    text(Style::Handwriting.px(16.0 * m).tint(BLUSH), j.name(), k.p(195.0, 178.0), 0.5);

    // her picture, its first star waiting; once made, that star lights with a burst
    let (w, h) = plan(j).4;
    let s = (170.0 / w).min(150.0 / h);
    let figure = k.r(195.0 - w * s / 2.0, 270.0 - h * s / 2.0, w * s, h * s);
    let made = v.joined.is_some();
    Figure { j, b: figure, mode: Mode::Active, lit: [made, false, made, false, false], r: 6.0 * m, t, calm, dim: 1.0, labels: None }.draw(jw);
    let star = vec2(figure.x, figure.y) + shape(j, plan(j).0[0]) * vec2(figure.w, figure.h);

    // the hold star: a gold ring fills round it
    let c = k.p(195.0, 470.0);
    let r = 70.0 * m;
    let held = !made && sweep::held_on(c, 100.0 * m);
    v.fill = sweep::fill_step(v.fill, held, get_frame_time());
    jw.glow(c, r * (1.6 + 0.5 * v.fill + if held { 0.08 * (t * 9.0).sin() } else { 0.0 }), fade(GLOW_GOLD, 0.3 + 0.5 * v.fill));
    ui::light::dot(c, r, NIGHT_DISC);
    ui::light::ring(c, r, 6.0 * m, fade(SILVER, 0.3));
    draw_arc(c.x, c.y, 64, r, -90.0, 6.0 * m, 360.0 * v.fill, STAR_GOLD);
    if v.fill > 0.0 {
        let tip = c + Vec2::from_angle(-PI / 2.0 + TAU * v.fill) * r;
        jewel::sparkle_keep(tip, 9.0 * m * (1.0 + 0.3 * (t * 6.0).sin()), 0.0, WHITE);
    }
    if held && !calm {
        // motes drawn in from the dark toward the star while a finger holds it
        for i in 0..8 {
            let q = (t * 0.7 + i as f32 / 8.0).fract();
            let a = i as f32 * 2.4 + t * 0.5;
            ui::light::dot(c + Vec2::from_angle(a) * r * (2.2 - 1.8 * q), 2.0 * m * (1.0 - q * 0.5), fade(STAR_GOLD, 0.8 * q));
        }
    }
    let beat = 1.0 + 0.1 * (t * 2.0).sin() + 0.4 * v.fill;
    jewel::sparkle_keep(c, 34.0 * m * beat, 0.0, STAR_GOLD);
    jw.glow(c, 14.0 * m * beat, fade(WHITE, 0.9));
    if v.fill < 1.0 {
        let word = if v.fill > 0.0 { "keep holding..." } else { "hold the star" };
        text(Style::Handwriting.px(18.0 * m).tint(STAR_GOLD), word, k.p(195.0, 580.0), 0.5);
        if !held && v.fill == 0.0 {
            control::hand(c + vec2(40.0 * m, 44.0 * m), 34.0 * m);
        }
    }

    // the breath is full: begin the journey now, so a closed app keeps it
    if v.fill >= 1.0 && !made {
        let Some(ch) = make_vow(save, j, day, v.fill, v.grad.as_deref()) else {
            VOW.set(None);
            return false;
        };
        v.joined = Some((get_time(), ch));
        store.write(save);
    }

    // star 1 bursts, and the first charm flies from it down to the garland
    let mut line = j.vow();
    let mut done = false;
    if let Some((at, ch)) = &v.joined {
        let real = (get_time() - at) as f32;
        let age = if calm { 9.0 } else { real }; // reduced motion freezes the animation, not the clock
        line = "promise made ✨";
        let q = (age / 0.6).min(1.0);
        for d in 0..10 {
            let a = d as f32 * TAU / 10.0;
            ui::light::dot(star + Vec2::from_angle(a) * (4.0 + 34.0 * q) * m, 2.4 * m * (1.0 - q), fade(STAR_GOLD, 1.0 - q));
        }
        jw.glow(star, 40.0 * m * (1.0 - q * 0.4), fade(GLOW_GOLD, 0.7 * (1.0 - q)));
        let f = (age - 0.5) / 1.3;
        if f < 1.0 {
            let (to, f) = (k.p(195.0, 836.0), f.max(0.0));
            let e = f * f * (3.0 - 2.0 * f);
            let at = |e: f32| star.lerp(to, e) + vec2((e * PI).sin() * 60.0 * m, 0.0);
            for i in 1..6 {
                ui::light::dot(at((e - 0.04 * i as f32).max(0.0)), (5.0 - i as f32) * m, fade(STAR_GOLD, 0.5 - 0.08 * i as f32));
            }
            _ = BodyLocket::new(at(e), (22.0 - 8.0 * e) * m, ch).lit(Lit::Suggested).draw(jw);
        }
        done = real > 2.6;
    }

    // Bumbleina holds the other end: the vow in her cloud while you hold, one short line once it is made
    let her = chibi::draw(bee, Act::FocusRun, k.r(255.0, 612.0, 110.0, 150.0));
    let say = k.r(36.0, 650.0, 224.0, 70.0);
    cloud(k, say, &[line], say.y + 20.0 * m, her_face().unwrap_or(her.center()));
    let (sw, sh) = (screen_width(), screen_height());
    let outside = outside_rects(panel, sw, sh).into_iter().any(|r| control::tap(r, None).tapped);
    let not_yet = !made && Link::new("not yet", k.p(195.0, 782.0), 14.0 * m, 0.5).draw().tapped; // gone once the vow is made
    if leaves_vow(made, not_yet, outside) {
        return false;
    }
    VOW.set((!done).then_some(v));
    false
}

/// The screen above and below the panel: a tap there is "off the panel".
fn outside_rects(panel: Rect, sw: f32, sh: f32) -> [Rect; 2] {
    [Rect::new(0.0, 0.0, sw, panel.y), Rect::new(0.0, panel.bottom(), sw, sh - panel.bottom())]
}

/// "not yet" or a tap off the panel drops a vow that is not made; a made one stays to finish its flight.
fn leaves_vow(made: bool, not_yet: bool, outside: bool) -> bool {
    let left = !made && (not_yet || outside);
    if left {
        VOW.set(None);
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::main_screen::{MAIN_HER, MAIN_JOURNAL, MAIN_LOCKETS, MAIN_NOTE, MAIN_ORBIT, MAIN_PLAY};

    #[test]
    fn main_sky_spots_clear_everything_else_on_main() {
        let _serial = crate::ui::local::serial();
        let spots: Vec<Rect> = MAIN_SPOTS.iter().map(|&(x, y, s)| Rect::new(x, y, s, s)).collect();
        let tap = |c: Vec2, r: f32| Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r); // a circle's box
        let mut taken = vec![
            Rect::new(0.0, 0.0, 390.0, 84.0), // the top bar
            Rect::new(MAIN_HER.0, MAIN_HER.1, MAIN_HER.2, MAIN_HER.3),
            Rect::new(MAIN_NOTE.0, MAIN_NOTE.1, MAIN_NOTE.2, MAIN_NOTE.3 + 40.0), // her thought cloud, grown
            Rect::new(MAIN_JOURNAL.0 - 40.0, MAIN_JOURNAL.1 - 45.0, 80.0, 100.0),
            tap(MAIN_PLAY, 75.0), // Play and its halo
        ];
        taken.extend(MAIN_LOCKETS.iter().map(|a| tap(MAIN_PLAY + Vec2::from_angle(a.to_radians()) * MAIN_ORBIT, 40.0)));
        taken.push(tap(MAIN_PLAY - vec2(0.0, MAIN_ORBIT), 30.0)); // the shop cart
        let road = screens::road::road_at(vec2);
        // the cloud stepping-stones and the dotted trail between them, then the castle's tap circle
        taken.extend(road.windows(2).flat_map(|w| (0..4).map(move |i| tap(w[0].lerp(w[1], i as f32 / 4.0), 24.0))));
        taken.extend(main_screen::road_circles(&road, None, 1.0).into_iter().skip(10).map(|(c, r)| tap(c, r)));
        for (i, s) in spots.iter().enumerate() {
            assert!(s.x >= 0.0 && s.right() <= 390.0, "spot {i} is on screen");
            for t in &taken {
                assert!(!s.overlaps(t), "spot {i} {s:?} sits on {t:?}");
            }
            for o in &spots[i + 1..] {
                assert!(!s.overlaps(o), "spots overlap");
            }
        }
    }

    #[test]
    fn a_finished_journey_settles_once() {
        let _serial = crate::ui::local::serial();
        let mut js = BodyCharms::default().journeys;
        js.pending_settle = Some(Journey::Rest);
        begin_settle(&mut js, 5.0);
        begin_settle(&mut js, 9.0); // a repeat must not restart it
        assert_eq!((js.pending_settle, SETTLE.get()), (None, Some((Journey::Rest, 5.0))));
        SETTLE.set(None);
    }

    #[test]
    fn a_full_hold_makes_the_vow_and_a_partial_one_does_not() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::default();
        save.body_charms.pause(); // the default Body journey steps aside
        save.body_charms.garland.truncate(2); // room for a whole journey
        let mut fill = 0.0;
        for _ in 0..30 {
            fill = sweep::fill_step(fill, true, 0.1);
        }
        assert!((0.74..0.76).contains(&fill), "3 s of 4");
        assert_eq!(sweep::fill_step(fill, false, 5.0), fill, "letting go keeps the fill");
        assert!(make_vow(&mut save, Journey::Move, 5, fill, None).is_none());
        assert_eq!(status(&save.body_charms, Journey::Move).0, Mode::Open, "a partial hold begins nothing");
        for _ in 0..11 {
            fill = sweep::fill_step(fill, true, 0.1);
        }
        let first = make_vow(&mut save, Journey::Move, 5, fill, None).expect("a full hold");
        assert_eq!(status(&save.body_charms, Journey::Move).0, Mode::Active);
        assert!(save.body_charms.garland.iter().any(|g| g.name == first.name), "its first charm joined");
    }

    fn begun(j: Journey) -> BodyCharms {
        let mut b = BodyCharms::default();
        b.pause();
        b.journeys.paused.clear();
        assert!(b.begin(j, 5, None).is_some());
        b
    }

    #[test]
    fn a_card_offers_what_its_journey_can_do() {
        let _serial = crate::ui::local::serial();
        let mut b = BodyCharms::default(); // Body is active
        assert_eq!(card_state(&b, Journey::Body), Card::OnPath);
        assert_eq!(card_state(&b, Journey::People), Card::OneAtATime, "Begin is off while another path is active");
        b.pause();
        b.garland.truncate(2);
        assert_eq!(card_state(&b, Journey::Body), Card::CarryOn);
        assert_eq!(card_state(&b, Journey::People), Card::Begin);
        b.journeys.done.push((Journey::People, 1));
        assert_eq!(card_state(&b, Journey::People), Card::WalkAgain);
        assert!(b.resume(Journey::Body));
        b.pause();
        b.garland = coven_meta::body_charm::shelf(&[]).into_iter().take(coven_meta::body_charm::MAX).collect();
        assert_eq!(card_state(&b, Journey::Body), Card::FreeAHook, "paused with no room: no button");
        b.garland.truncate(2);
        assert!(b.resume(Journey::Body));
        assert_eq!(card_state(&b, Journey::People), Card::OneAtATime, "done ones wait too");
        assert_eq!(status(&b, Journey::People), (Mode::Done, [true; 5]));
        assert_eq!(status(&b, Journey::Body).0, Mode::Active);
        assert_eq!(status(&b, Journey::Nights), (Mode::Open, [false; 5]));
        b.pause();
        b.garland = coven_meta::body_charm::shelf(&[]).into_iter().take(coven_meta::body_charm::MAX).collect();
        assert_eq!(card_state(&b, Journey::Nights), Card::Graduate, "a full garland asks which is a habit first");
    }

    #[test]
    fn begun_steps_light_and_every_figure_has_its_five_stars() {
        let _serial = crate::ui::local::serial();
        let b = begun(Journey::Move);
        assert_eq!(status(&b, Journey::Move), (Mode::Active, [true, false, true, false, false]));
        // Body is vowed at the first focus (#1469); an unvowed Body (a new save) shows its vow star dark
        assert_eq!(status(&BodyCharms::default(), Journey::Body).1, [false, false, true, false, false]);
        for j in JOURNEYS {
            let s = stars(j);
            assert_eq!(s.iter().filter(|x| x.1.is_some()).count(), 5);
            assert!(s.windows(2).all(|w| w[0].0 < w[1].0), "{j:?} stars run in order");
            assert!(s.iter().all(|x| (-0.05..=1.05).contains(&shape(j, x.0).x) && (-0.05..=1.05).contains(&shape(j, x.0).y)), "{j:?} stays in its box");
        }
    }

    #[test]
    fn taps_above_and_below_the_panel_are_outside_and_inside_is_not() {
        let _serial = crate::ui::local::serial();
        let hits = |p: Vec2| outside_rects(Rect::new(20.0, 100.0, 350.0, 500.0), 390.0, 844.0).iter().any(|r| r.contains(p));
        assert!(hits(vec2(195.0, 50.0)) && hits(vec2(195.0, 700.0)));
        assert!(!hits(vec2(195.0, 300.0)));
    }

    #[test]
    fn an_outside_tap_drops_an_unmade_vow_and_keeps_a_made_one() {
        let _serial = crate::ui::local::serial();
        // the tap geometry needs a window (control::tap reads the screen size), so this is the decision after it
        let vow = |joined| Vow { fill: 0.0, grad: None, joined };
        CARD.set(Some(Journey::Move));
        VOW.set(Some(vow(None)));
        assert!(!leaves_vow(false, false, false), "no tap, no leave");
        assert!(VOW.with_borrow(|v| v.is_some()));
        assert!(leaves_vow(false, false, true));
        assert!(VOW.with_borrow(|v| v.is_none()), "the unmade vow is dropped");
        assert_eq!(CARD.get(), Some(Journey::Move), "the card stays");
        VOW.set(Some(vow(Some((0.0, BodyCharm::new("x", coven_meta::body_charm::Glyph::Star, 0))))));
        assert!(!leaves_vow(true, true, true));
        assert!(VOW.with_borrow(|v| v.is_some()), "a made vow is kept");
        CARD.set(None);
        VOW.set(None);
    }
}
