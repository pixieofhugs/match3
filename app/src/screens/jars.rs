//! The starshine jars and the pretend checkout (#1378, part of #1256). Starshine is only ever bought, so the count chip and
//! every "not enough starshine" answer open this panel over the moth cart or the barn tray (`draw`, after the page).
//! Every pretend price lives in `JARS`. The checkout (`slip`) takes any `Item`, so the sets (#1379) and the gold thread
//! (#1380) reuse it: hold the plate for a second, the item is granted and `pretend_spend` is logged (nothing real moves).
use super::*;
use crate::frame::Kit;
use crate::ui::frame::{dotted, rrect_fill, rrect_points, sv};
use crate::ui::light::{arc, ease, light};
use coven_meta::Save;
use std::f32::consts::{PI, TAU};

/// Something sold for (pretend) money: its log id, its name on the shelf, what it grants and its price in cents.
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub starshine: u32,
    pub cents: u32,
}

/// Every pretend price is $0.99 until Molly has researched real ones (#1256); amounts are placeholders for #453.
const PRETEND: u32 = 99;
pub const JARS: [Item; 4] = [
    Item { id: "jar_pinch", name: "a pinch", starshine: 80, cents: PRETEND },
    Item { id: "jar_vial", name: "a vial", starshine: 450, cents: PRETEND },
    Item { id: "jar_jar", name: "a jar", starshine: 950, cents: PRETEND },
    Item { id: "jar_lantern", name: "a lantern", starshine: 2000, cents: PRETEND },
];

/// The sets (#1379), in `coven_meta::shop::SETS` order: pretend money buys the three pieces together, never starshine.
pub const SET_ITEMS: [Item; 3] = [
    Item { id: "set_first_light", name: "first light", starshine: 0, cents: PRETEND },
    Item { id: "set_rainy_day", name: "rainy day", starshine: 0, cents: PRETEND },
    Item { id: "set_tea_party", name: "tea party", starshine: 0, cents: PRETEND },
];

/// Jar heights (mock px) and shard counts: bigger and fuller as they go.
const SIZE: [(f32, usize); 4] = [(85.0, 6), (102.0, 12), (119.0, 22), (135.0, 34)];
/// How long the plate must be held, and the thank-you's clock: the cork pops, the pour, the end (seconds).
const HOLD_S: f64 = 1.0;
const POP: f32 = 0.35;
const POUR: f32 = 0.45;
const MOTES: usize = 10;
const END: f32 = 3.2;

/// The jars' own state, owned by main and handed in each frame (#1722): the panel is shared by the moth cart and the barn.
#[derive(Default)]
pub struct JarsUi {
    open: bool,
    pick: Option<usize>,
    /// When the press on the plate began (while it rests there).
    hold: Option<f64>,
    /// The thank-you in progress: when it began and which jar.
    thanks: Option<(f64, usize)>,
}

impl JarsUi {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the jars panel, from `from` (a log word: what sent her).
    pub fn open(&mut self, from: &str) {
        *self = Self { open: true, ..Self::default() };
        crate::log::log("jars_open", &format!("from={from}"));
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// Android back over the cart or barn: the slip closes first, then the panel (or a thank-you). False when nothing was open.
    pub fn back(&mut self) -> bool {
        if !self.open {
            return false;
        }
        if self.pick.is_some() {
            (self.pick, self.hold) = (None, None);
        } else {
            self.close();
        }
        true
    }

    /// Lets go of the plate (a slip another page drew has closed or bought).
    pub(super) fn unhold(&mut self) {
        self.hold = None;
    }

    /// The jars never outlive a visit: arriving afresh at the cart or barn finds them shut.
    pub fn arrive(&mut self, from: Screen, to: Screen) {
        if from != to && matches!(to, Screen::MothCart | Screen::BarnPlace) {
            self.close();
        }
    }
}

/// One frame of a hold-to-buy: `start` is when the press began, `pressing` whether it still rests on the plate. Gives the
/// new start, how full the ring is (0 to 1) and whether it just completed. Letting go early empties it and buys nothing.
fn hold_step(start: Option<f64>, pressing: bool, now: f64) -> (Option<f64>, f32, bool) {
    if !pressing {
        return (None, 0.0, false);
    }
    let from = start.unwrap_or(now);
    let fill = ((now - from) / HOLD_S).clamp(0.0, 1.0) as f32;
    (Some(from), fill, fill >= 1.0)
}

/// Grants `item` and writes its `pretend_spend` line: the item, its price and (the log's own stamp) the time.
pub(super) fn grant(save: &mut Save, item: &Item) {
    save.credit_starshine(item.starshine);
    crate::log::log("pretend_spend", &format!("item={} price={}", item.id, price(item)));
}

fn price(item: &Item) -> String {
    format!("${}.{:02}", item.cents / 100, item.cents % 100)
}

/// A jar of `h` standing on `base`, its shards fading in by `fill` (0 to 1) and its cork lifted by `lift` (mock px up and right).
fn jar(jw: &Jewels, base: Vec2, h: f32, shards: usize, fill: f32, lift: Vec2, m: f32) {
    let now = get_time() as f32;
    let (w, top) = (0.63 * h, base.y - h);
    let (hw, nw, sh) = (w / 2.0, w * 0.21, base.y - 0.78 * h);
    let p = |x: f32, y: f32| vec2(base.x + x, y);
    let pts = [
        p(-nw, top + 0.07 * h), p(-nw, sh), p(-hw * 0.8, sh + 0.04 * h), p(-hw, sh + 0.14 * h), p(-hw, base.y - 0.12 * w), p(-hw + 0.12 * w, base.y),
        p(hw - 0.12 * w, base.y), p(hw, base.y - 0.12 * w), p(hw, sh + 0.14 * h), p(hw * 0.8, sh + 0.04 * h), p(nw, sh), p(nw, top + 0.07 * h),
    ];
    let mid = p(0.0, (sh + base.y) / 2.0);
    jw.glow(mid, h * 0.85, fade(LAMP, 0.18 * fill.max(0.3)));
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        draw_triangle(mid, a, b, fade(DIM_VIOLET, 0.5));
    }
    light(&pts.iter().copied().chain(pts.first().copied()).collect::<Vec<_>>(), 1.0, SILVER, 0.85, m);
    let cork = Rect::new(base.x - nw * 1.25 + lift.x, top + lift.y, nw * 2.5, 0.075 * h);
    rrect_fill(cork, 2.0 * m, |_| mix(BRASS, CREAM_PALE, 0.45));
    let shown = (shards as f32 * fill).ceil() as usize;
    let fract = |x: f32| x - x.floor();
    for i in 0..shown {
        let (x, y) = (fract(i as f32 * 0.618 + 0.1) - 0.5, fract(i as f32 * 0.755 + 0.3));
        let at = vec2(base.x + x * hw * 1.55, base.y - 0.09 * h - y * 0.5 * h);
        let tw = 0.75 + 0.25 * (now * 2.0 + i as f32).sin();
        icon::shard(at, h * 0.055 * (0.7 + 0.6 * fract(i as f32 * 0.7)), false, tw);
    }
}

/// The panel: title, four jars on two shelves, each with its cream price tag. Tapping one picks it for the slip.
fn shelves(ui: &mut JarsUi, kit: &Kit, k: &Mock) {
    let (jw, m) = (kit.jw, k.m);
    sv(k.r(18.0, 150.0, 354.0, 560.0), 22.0 * m, m);
    text(Style::PopupTitle.px(34.0 * m).tint(WHITE), STARSHINE_NAME, k.p(195.0, 196.0), 0.5);
    icon::shard(k.p(195.0, 244.0), 13.0 * m, true, 1.0);
    if RoundButton::close(k.p(350.0, 172.0)).draw(jw).tapped {
        return ui.close();
    }
    for (i, item) in JARS.iter().enumerate() {
        let (h, n) = SIZE[i];
        let (cx, base) = (if i % 2 == 0 { 100.0 } else { 268.0 }, if i < 2 { 394.0 } else { 602.0 });
        light(&[k.p(cx - 70.0, base + 3.0), k.p(cx + 70.0, base + 3.0)], 1.0, SILVER_PALE, 0.6, m);
        jar(jw, k.p(cx, base), h * m, n, 1.0, Vec2::ZERO, m);
        // the tag hangs on a thread off the neck
        let tag = Rect::new(k.p(cx + 0.315 * h + 4.0, 0.0).x, k.p(0.0, base - 0.62 * h).y, 52.0 * m, 24.0 * m);
        light(&[k.p(cx + 0.13 * h, base - 0.8 * h), vec2(tag.x + 6.0 * m, tag.y + 2.0 * m)], 1.0, SILVER_PALE, 0.4, m);
        rrect_fill(tag, 3.0 * m, |_| CREAM_PALE);
        text_mid(Style::Handwriting.px(15.0 * m).tint(PLUM), &price(item), tag.center(), 0.5);
        text(Style::Body.px(16.0 * m).tint(SILVER), item.name, k.p(cx, base + 19.0), 0.5);
        let (pen, num) = (Style::Body.px(15.0 * m).tint(STAR_GOLD), item.starshine.to_string());
        let x = k.p(cx, 0.0).x - (measure(pen, &num) + 18.0 * m) / 2.0;
        icon::shard(vec2(x + 6.0 * m, k.p(0.0, base + 42.0).y), 6.0 * m, false, 1.0);
        text_mid(pen, &num, vec2(x + 18.0 * m, k.p(0.0, base + 42.0).y), 0.0);
        if control::tap(k.r(cx - 72.0, base - h - 6.0, 144.0, h + 56.0), None).tapped {
            ui.pick = Some(i);
        }
    }
}

/// What the checkout slip did this frame.
#[derive(PartialEq, Debug)]
pub(super) enum Slip {
    Open,
    Closed,
    Bought,
}

/// The pretend checkout for any `item`: a cream paper slip with its name, `art` (drawn standing on a base point, given a
/// height), what she gets and the price, and a plate to hold for a second. Never a copy of a store's sheet.
pub(super) fn slip(ui: &mut JarsUi, kit: &Kit, k: &Mock, item: &Item, title: &str, art: &dyn Fn(Vec2, f32)) -> Slip {
    let (jw, m, now) = (kit.jw, k.m, get_time());
    // the paper sits tilted −1.5° (#1378); its writing stays straight
    let paper = k.r(40.0, 250.0, 310.0, 380.0);
    let (c, r, tilt) = (paper.center(), 8.0 * m, Vec2::from_angle(-1.5_f32.to_radians()));
    let turn = |p: Vec2| c + tilt.rotate(p - c);
    let outline: Vec<Vec2> = rrect_points(paper, r).into_iter().map(turn).collect();
    for i in 0..outline.len() {
        draw_triangle(c, outline[i], outline[(i + 1) % outline.len()], CREAM_PALE);
    }
    for y in [270.0, 607.0] {
        dotted(&[turn(k.p(48.0, y)), turn(k.p(342.0, y))], 6.0 * m, 1.1 * m, fade(BRASS, 0.7));
    }
    let ink = Style::Heading.px(23.0 * m).tint(PLUM);
    text(ink, title, k.p(195.0, 303.0), 0.5);
    art(k.p(195.0, 480.0), 130.0 * m);
    if item.starshine > 0 {
        let gold = Style::Body.px(20.0 * m).tint(BRASS_LO);
        let x = k.p(195.0, 0.0).x - (measure(gold, &item.starshine.to_string()) + 22.0 * m) / 2.0;
        icon::shard(vec2(x + 8.0 * m, k.p(0.0, 513.0).y), 8.0 * m, false, 1.0);
        text_mid(gold, &item.starshine.to_string(), vec2(x + 22.0 * m, k.p(0.0, 513.0).y), 0.0);
    }
    text(Style::Handwriting.px(34.0 * m).tint(PLUM), &price(item), k.p(195.0, 555.0), 0.5);
    text(Style::Small.px(12.0 * m).tint(fade(PLUM, 0.65)), "pretend \u{b7} no real money moves", k.p(195.0, 592.0), 0.5);
    if RoundButton::close(k.p(332.0, 246.0)).draw(jw).tapped {
        return Slip::Closed;
    }
    // a quick press only shows the plate empty: the ring is the way to buy
    let plate = k.r(20.0, 672.0, 350.0, 52.0);
    control::asleep(true, || Plate::new(plate, "hold to buy", Gem::SUN).draw(jw));
    let (start, fill, done) = hold_step(ui.hold, control::pressing(plate), now);
    ui.hold = start;
    if fill > 0.0 {
        let c = vec2(plate.x + plate.h / 2.0, plate.center().y);
        light(&arc(c, plate.h * 0.42, plate.h * 0.42, -PI / 2.0, -PI / 2.0 + TAU, 40), fill, PINK, 1.0, m);
    }
    if done { Slip::Bought } else { Slip::Open }
}

/// The thank-you: the cork pops and the shards pour in an arc into the purse (the moon forge's pour, #444), the count
/// goes up with "+N" and the moth says so. `chip` is where the purse sits on this page (screen px).
fn thanks(kit: &Kit, k: &Mock, save: &Save, i: usize, t: f32, chip: Vec2) {
    let (jw, m, calm) = (kit.jw, k.m, ui::motion::reduced());
    let (h, n) = SIZE[i];
    let (item, base) = (&JARS[i], k.p(160.0, 580.0));
    let (h, tip, mouth) = (h * 1.15 * m, chip, k.p(160.0, 580.0 - 1.15 * h));
    let landed = if calm { if t > 0.5 { MOTES } else { 0 } } else { (0..MOTES).filter(|&j| t >= POUR + 0.09 * j as f32 + 0.8).count() };
    let before = save.starshine.saturating_sub(item.starshine);
    let rise = ease((t - POP) / 0.4);
    let lift = if calm { Vec2::ZERO } else { vec2(48.0 * m * rise, -70.0 * m * (rise * PI).sin() * 0.5 - 10.0 * m * rise) };
    jar(jw, base, h, n, 1.0 - landed as f32 / MOTES as f32 * 0.85, lift, m);
    if !calm {
        for j in 0..MOTES {
            let u = (t - POUR - 0.09 * j as f32) / 0.8;
            if (0.0..1.0).contains(&u) {
                let at = |u: f32| super::caves::pour_arc(mouth, tip, u, m);
                for back in 1..=3 {
                    let tu = u - 0.06 * back as f32;
                    if tu > 0.0 {
                        jw.glow(at(tu), (5.0 - back as f32 * 0.9) * m, fade(LAMP, 0.5 / back as f32));
                    }
                }
                icon::shard(at(u), 8.0 * m, true, 1.0);
            }
        }
    }
    control::starshine_chip(jw, tip, m, before + item.starshine * landed as u32 / MOTES as u32, if landed > 0 { 1.0 } else { 0.0 }, 1.0);
    let bu = (t - POUR) / 1.6;
    if (0.0..1.0).contains(&bu) {
        text(Style::Number.px(20.0 * m).tint(fade(LAMP, (1.0 - bu) * ease(bu * 5.0))), &format!("+{}", item.starshine), vec2(tip.x, tip.y + (34.0 + 10.0 * bu) * m), 0.5);
    }
    // his cart may still sleep (a barn route opened the jars): then the thank-you is neutral
    if !coven_meta::shop::cart_open(save) {
        return;
    }
    super::barn::tailor(k.p(320.0, 613.0), 150.0 * m, 1.0);
    if t > 0.3 {
        cloud(k, k.r(214.0, 420.0, 160.0, 50.0), &["thank you kindly!"], k.p(0.0, 431.0).y, k.p(330.0, 490.0));
    }
}

/// The overlay, drawn after the page it opened over (`chip` is that page's starshine chip, screen px). Call only while `is_open`.
pub fn draw(ui: &mut JarsUi, kit: &Kit, save: &mut Save, chip: Vec2) {
    let (k, now) = (Mock::new(), get_time());
    if let Some((t0, i)) = ui.thanks {
        let t = (now - t0) as f32;
        backdrop(SCRIM.with_alpha(1.0));
        thanks(kit, &k, save, i, t, chip);
        if t >= END || (t > 1.0 && control::any_tap()) {
            ui.close();
        }
        return;
    }
    backdrop(SCRIM.with_alpha(if ui.pick.is_some() { 0.97 } else { 0.78 }));
    let Some(i) = ui.pick else { return shelves(ui, kit, &k) };
    let item = &JARS[i];
    let (h, n) = SIZE[i];
    let slip = slip(ui, kit, &k, item, &format!("{} of {STARSHINE_NAME}", item.name), &|base, hh| jar(kit.jw, base, hh * (0.8 + 0.2 * h / 135.0), n, 1.0, Vec2::ZERO, k.m));
    if settle(ui, save, slip, i, now) {
        kit.store.write(save);
    }
}

/// What a slip frame does to the jars: Closed shuts the slip; Bought grants once and starts the thank-you. True when the save changed.
fn settle(ui: &mut JarsUi, save: &mut Save, slip: Slip, i: usize, now: f64) -> bool {
    if slip == Slip::Open {
        return false;
    }
    (ui.pick, ui.hold) = (None, None);
    if slip == Slip::Bought {
        grant(save, &JARS[i]);
        ui.thanks = Some((now, i));
    }
    slip == Slip::Bought
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Presses the plate from `t = 0`, `frames` frames at 60 fps, buying (granting) if the ring completes.
    fn hold(save: &mut Save, frames: u32) -> bool {
        let (mut start, mut bought) = (None, false);
        for f in 0..frames {
            let (s, _, done) = hold_step(start, true, f as f64 / 60.0);
            start = s;
            if done {
                grant(save, &JARS[0]);
                bought = true;
                break;
            }
        }
        bought
    }

    #[test]
    fn one_bought_slip_grants_once_and_the_next_frame_grants_nothing() {
        let mut ui = JarsUi::default();
        let mut save = Save::new();
        ui.open("test");
        ui.pick = Some(0);
        assert!(settle(&mut ui, &mut save, Slip::Bought, 0, 1.0));
        assert_eq!((save.starshine, ui.pick, ui.thanks), (JARS[0].starshine, None, Some((1.0, 0))));
        assert!(!settle(&mut ui, &mut save, Slip::Open, 0, 1.1), "the thank-you frames draw no slip");
        assert_eq!(save.starshine, JARS[0].starshine);
        ui.close();
    }

    #[test]
    fn back_closes_the_slip_then_the_jars() {
        let mut ui = JarsUi::default();
        ui.open("test");
        ui.pick = Some(1);
        assert!(ui.back());
        assert!(ui.is_open() && ui.pick.is_none(), "the slip goes first");
        assert!(ui.back());
        assert!(!ui.is_open());
        assert!(!ui.back(), "nothing left: the page's own back");
    }

    #[test]
    fn arriving_afresh_at_the_cart_or_barn_finds_the_jars_shut() {
        let mut ui = JarsUi::default();
        for to in [Screen::MothCart, Screen::BarnPlace] {
            ui.open("test");
            ui.pick = Some(2);
            ui.arrive(to, to);
            assert!(ui.is_open(), "staying on the page keeps them");
            ui.arrive(Screen::Isle, to);
            assert!(!ui.is_open() && ui.pick.is_none() && ui.hold.is_none() && ui.thanks.is_none());
        }
    }

    #[test]
    fn holding_the_plate_for_a_second_grants_the_jar_and_letting_go_early_grants_nothing() {
        let mut save = Save::new();
        assert!(!hold(&mut save, 55), "0.9 s then lift");
        assert_eq!(hold_step(Some(0.0), false, 0.9), (None, 0.0, false), "the ring empties");
        assert_eq!(save.starshine, 0);
        assert!(hold(&mut save, 70));
        assert_eq!(save.starshine, JARS[0].starshine);
        assert_eq!(price(&JARS[0]), "$0.99");
    }
}
