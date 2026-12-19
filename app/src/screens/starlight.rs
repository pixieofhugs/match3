//! The cart's starlight room (#1380, part of #1256): the season's constellation path. Paid focus minutes fill a cream line
//! up seven stars with a rose sparkle at its tip; each star has a silver locket (free, tap to take) and a gold one (the
//! gold thread, bought at the pretend checkout). No countdown anywhere. Rules and rewards: `coven_meta::starlight`.
use super::jars::{self, Item, Slip};
use super::*;
use crate::frame::Kit;
use crate::ui::frame::{dotted, Mock};
use crate::ui::icon::CartRoom;
use crate::ui::light::{dot, light, line, ring};
use coven_meta::starlight::{self as sl, Reward, STARS};
use coven_meta::Save;

const THREAD: Item = Item { id: "starlight_gold", name: "the gold thread", starshine: 0, cents: 99 };
/// The stars, bottom to top (mock px).
const NODES: [(f32, f32); STARS] = [(195.0, 700.0), (120.0, 630.0), (210.0, 560.0), (285.0, 485.0), (190.0, 410.0), (110.0, 335.0), (200.0, 261.0)];
const SIDE: f32 = 46.0;

/// The room's own state, owned by main and handed in each frame (#1722).
pub struct StarlightUi {
    /// The pretend checkout slip is open.
    paying: bool,
    /// What she just took (when, what), told for a few seconds as a toast under the title.
    got: Option<(f64, Reward)>,
    /// The last frame drawn, so a room left for a while opens fresh.
    seen: f64,
}

impl Default for StarlightUi {
    fn default() -> Self {
        Self { paying: false, got: None, seen: f64::NEG_INFINITY }
    }
}

impl StarlightUi {
    /// A forced screen change leaves no stale slip behind.
    pub fn arrive(&mut self, from: Screen, to: Screen) {
        if from != to && to == Screen::MothCart {
            self.paying = false;
        }
    }

    pub fn paying(&self) -> bool {
        self.paying
    }
}

/// Android back closes the checkout slip. False when it was not open.
pub fn back(ui: &mut StarlightUi, jars: &mut jars::JarsUi) -> bool {
    let was = std::mem::take(&mut ui.paying);
    if was {
        jars.unhold();
    }
    was
}

fn node(k: &Mock, i: usize) -> Vec2 {
    k.p(NODES[i].0, NODES[i].1)
}

/// What a reward looks like inside its locket.
fn glyph(r: Reward, c: Vec2, m: f32, tint: Color) {
    let p = |x: f32, y: f32| c + vec2(x, y) * m;
    match r {
        Reward::Charm(_) => CartRoom::Charms.draw(c, m, tint),
        Reward::Outfit(_) => CartRoom::DressUp.draw(c, m, tint),
        Reward::Record(_) => {
            ring(c, 8.0 * m, 1.4 * m, tint);
            dot(c, 2.2 * m, tint);
        }
        Reward::Decor(_) => {
            for (a, b) in [((-7.0, -5.0), (7.0, -5.0)), ((7.0, -5.0), (0.0, 7.0)), ((0.0, 7.0), (-7.0, -5.0))] {
                line(p(a.0, a.1), p(b.0, b.1), 1.5 * m, tint);
            }
        }
        Reward::Mana(_) => {
            dot(c, 6.0 * m, crate::jewel::GEMS[coven_meta::garden::GREEN as usize]);
            ring(c, 9.0 * m, 1.4 * m, tint);
        }
        Reward::Parcel => {
            for (a, b) in [((-8.0, -5.0), (8.0, -5.0)), ((8.0, -5.0), (8.0, 8.0)), ((8.0, 8.0), (-8.0, 8.0)), ((-8.0, 8.0), (-8.0, -5.0)), ((0.0, -5.0), (0.0, 8.0))] {
                line(p(a.0, a.1), p(b.0, b.1), 1.5 * m, tint);
            }
            ring(p(0.0, -8.0), 3.0 * m, 1.3 * m, tint);
        }
    }
}

/// A few night stars that twinkle behind the path.
fn twinkles(k: &Mock, t: f32) {
    for i in 0..16 {
        let f = |s: f32| (i as f32 * s).fract();
        let a = 0.25 + 0.35 * (t * (0.8 + f(0.37)) + i as f32 * 2.1).sin().abs();
        dot(k.p(12.0 + f(0.618) * 366.0, 200.0 + f(0.755) * 500.0), (0.7 + f(0.43)) * k.m, fade(CREAM, a));
    }
}

/// The room, drawn inside the cart under its header; its taps are the page's. Returns nothing yet (the cart's back is the page's).
pub fn draw(kit: &Kit, ui: &mut StarlightUi, k: &Mock, save: &mut Save, day: u64) -> Option<Event> {
    let (jw, m, now) = (kit.jw, k.m, get_time());
    if now - std::mem::replace(&mut ui.seen, now) > 2.0 {
        ui.paying = false;
        ui.got = None;
    }
    save.starlight_roll(day);
    let t = if ui::motion::reduced() { 0.0 } else { now as f32 };
    twinkles(k, t);
    let s = save.starlight.clone();
    text(Style::Heading.px(30.0 * m).tint(CREAM), sl::figure(s.season), k.p(195.0, 192.0), 0.5);

    // the line: faint to the last star, cream up to the tip
    let pts: Vec<Vec2> = (0..STARS).map(|i| node(k, i)).collect();
    light(&pts, 1.0, SILVER_PALE, 0.22, m);
    let tip = (s.tip() - 1.0).max(0.0); // the path starts at the first star
    let whole = tip.floor() as usize;
    let end = if whole + 1 < STARS { pts[whole].lerp(pts[whole + 1], tip.fract()) } else { pts[STARS - 1] };
    if s.lit() > 0 {
        let mut lit: Vec<Vec2> = pts[..=whole.min(STARS - 1)].to_vec();
        lit.push(end);
        light(&lit, 1.0, CREAM, 1.0, m);
    }
    let tw = 0.75 + 0.25 * (t * 4.0).sin();
    if s.minutes > 0 && s.to_next().is_some() {
        jw.glow(end, 22.0 * m, fade(PINK, 0.45 * tw));
        crate::jewel::sparkle(end, 11.0 * m * tw, t * 20.0, PINK_HI);
    }

    for i in 0..STARS {
        let c = node(k, i);
        let on = i < s.lit();
        if on {
            jw.glow(c, 20.0 * m, fade(LAMP, 0.4));
        }
        dot(c, 7.0 * m, if on { CREAM } else { DIM_VIOLET });
        for gold in [false, true] {
            let at = c + vec2(if gold { SIDE } else { -SIDE }, 0.0) * m;
            let got = s.got(gold, i);
            let reward = if got && s.paid_mana(gold, i) { Reward::Mana(coven_meta::starlight::MANA) } else { save.star_reward(gold, i) }; // a taken locket shows what was paid
            let open = !gold && on && !got;
            let linked = !gold || s.thread;
            let (from, to) = if gold { (c + vec2(7.0 * m, 0.0), at - vec2(17.0 * m, 0.0)) } else { (at + vec2(17.0 * m, 0.0), c - vec2(7.0 * m, 0.0)) };
            if linked {
                light(&[from, to], 1.0, if gold { BRASS } else { SILVER }, 0.55, m);
                if gold && !ui::motion::reduced() {
                    let u = (t * 0.7 + i as f32 * 0.3).fract();
                    crate::jewel::sparkle(from.lerp(to, u), 4.0 * m, 0.0, fade(STAR_GOLD, (u * std::f32::consts::PI).sin()));
                }
            } else {
                dotted(&[from, to], 5.0 * m, 1.0 * m, fade(BRASS, 0.55 + 0.25 * (t * 2.0 - i as f32).sin()));
            }
            let gem = if gold { Gem::SUN } else { Gem::VIOLET };
            let tint = if gold { STAR_GOLD } else { SILVER_PALE };
            let reached_gold = gold && s.thread && on;
            let r = Locket::new(at, 17.0 * m, gem).dim(gold && !s.thread).lit(open || (reached_gold && !got)).draw(jw, &|c| glyph(reward, c, m, tint));
            if got {
                dot(at + vec2(12.0, -12.0) * m, 4.0 * m, OK_GREEN);
            }
            if open && r.tapped {
                if let Some(taken) = save.claim_silver(i) {
                    ui.got = Some((now, taken));
                    kit.store.write(save);
                }
            }
        }
    }

    let line_at = k.p(195.0, 731.0);
    let told = ui.got.filter(|&(at, _)| now - at < 3.0);
    let hand = Style::Handwriting.px(15.0 * m).tint(fade(SILVER, 0.85));
    if let Some((_, r)) = told {
        text(Style::Handwriting.px(18.0 * m).tint(STAR_GOLD), &format!("you took {}", r.name()), k.p(195.0, 222.0), 0.5);
    }
    if let Some(n) = s.to_next() {
        text(hand, &format!("{n} more focus minute{}", if n == 1 { "" } else { "s" }), line_at, 0.5);
    } else {
        text(hand, "every star is lit", line_at, 0.5);
    }

    let plate = k.r(20.0, 742.0, 350.0, 52.0);
    if s.thread {
        text(Style::Handwriting.px(20.0 * m).tint(STAR_GOLD), "the gold thread is lit", plate.center(), 0.5);
    } else {
        if Plate::new(plate, "light the gold \u{b7} $0.99", Gem::SUN).draw(jw).tapped {
            ui.paying = true;
        }
        let tag = k.r(296.0, 728.0, 66.0, 22.0);
        rrect_tag(tag, m, "pretend");
    }
    None
}

/// A cream paper tag ("pretend" hanging off a plate, "just once" on a set).
pub(super) fn rrect_tag(r: Rect, m: f32, word: &str) {
    crate::ui::frame::rrect_fill(r, 4.0 * m, |_| CREAM_PALE);
    text_mid(Style::Handwriting.px(14.0 * m).tint(PLUM), word, r.center(), 0.5);
}

/// The pretend checkout over the room (`draw` after the page): hold the plate, the gold thread is lit.
pub fn checkout(ui: &mut StarlightUi, jars: &mut jars::JarsUi, kit: &Kit, save: &mut Save) {
    let k = Mock::new();
    backdrop(SCRIM.with_alpha(0.97));
    let art = |base: Vec2, h: f32| {
        let t = get_time() as f32;
        for i in 0..STARS {
            let c = base + vec2((i as f32 - 3.0) * h * 0.16, -h * 0.35 - (i as f32 * 0.9).sin() * h * 0.2);
            icon::shard(c, h * 0.06 * (0.8 + 0.2 * (t * 3.0 + i as f32).sin()), true, 1.0);
        }
        light(&(0..STARS).map(|i| base + vec2((i as f32 - 3.0) * h * 0.16, -h * 0.35 - (i as f32 * 0.9).sin() * h * 0.2)).collect::<Vec<_>>(), 1.0, BRASS, 0.8, k.m);
    };
    match jars::slip(jars, kit, &k, &THREAD, "the gold thread", &art) {
        Slip::Open => {}
        Slip::Closed => back_out(ui, jars),
        Slip::Bought => {
            jars::grant(save, &THREAD);
            save.light_gold();
            kit.store.write(save);
            back_out(ui, jars);
        }
    }
}

fn back_out(ui: &mut StarlightUi, jars: &mut jars::JarsUi) {
    ui.paying = false;
    jars.unhold();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_closes_only_an_open_checkout() {
        let mut ui = StarlightUi { paying: true, ..Default::default() };
        let mut jars = jars::JarsUi::default();
        assert!(back(&mut ui, &mut jars) && !ui.paying());
        assert!(!back(&mut ui, &mut jars), "nothing open: the page's own back");
    }
}
