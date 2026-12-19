//! "Feed": a tea table with Bumbleina snacking over it. Her harvested food sits in porcelain bowls on lace runners; tap one,
//! then the plate: each crop lights one star of her heart (a cooked dish two or three, #872), and a full heart brings a seed she made and starts again.
//! The sheet stays open to feed more. Her wish (#14) hangs under her cloud as a tag; picking that food turns Feed
//! into Give, which grants it.
pub(crate) mod parcel;

use crate::frame::Kit;
use crate::dev::dev;
use crate::ui::motion;
use super::*;
use crate::ui::local::Local;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use crate::ui::state::{Shape, State};
use coven_meta::energy::{dish_stars, Fed as Ate, Pack, FULL};
use coven_meta::kitchen::Dish;
use coven_meta::garden::{Bud, Species};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::want::{Want, WANT_MOVES, WANT_MOVES_DISH};
use coven_meta::Save;


/// What a bowl holds: a harvested crop (one star) or a cooked dish (two or three, #872).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Food {
    Crop(Species),
    Dish(Dish),
}
impl Food {
    fn name(self) -> &'static str {
        match self {
            Food::Crop(s) => s.name(),
            Food::Dish(d) => d.name(),
        }
    }
    fn stars(self) -> u32 {
        match self {
            Food::Crop(_) => 1,
            Food::Dish(d) => dish_stars(d),
        }
    }
    /// Whether this is what she wishes for (#866: a crop or a dish).
    fn wished(self, want: Option<Want>) -> bool {
        match (self, want) {
            (Food::Crop(s), Some(Want::Crop(w))) => s == w,
            (Food::Dish(d), Some(Want::Dish(w))) => d == w,
            _ => false,
        }
    }
    /// The moves granting her wish with this pays.
    fn pays(self) -> u32 {
        if matches!(self, Food::Dish(_)) { WANT_MOVES_DISH } else { WANT_MOVES }
    }
}

/// The food, bottom-centred at `c`. A loose crop has left the soil in its bowl.
fn draw_food(art: [&Plants; 3], f: Food, c: Vec2, w: f32, loose: bool) {
    match f {
        Food::Crop(s) if loose => super::garden::grown(art, Bud::Plant(s), Stage::Bloom, c, w),
        Food::Crop(s) => super::cup::draw_stage(art, Bud::Plant(s), Stage::Bloom, c, w),
        Food::Dish(d) => super::kitchen::dish_fit(d, c, w, w * 0.8, 1.0),
    }
}

/// The feeding moment (#354): when Feed or Give was tapped, the chosen bowl's centre, the star its light lands on
/// (on a gift, the first it fills), how many stars it lights, the food, and whether it brought a gift or granted her wish.
#[derive(Clone, Copy)]
struct Fed {
    at: f64,
    bowl: Vec2,
    star: usize,
    n: u32,
    food: Food,
    gift: bool,
    wish: bool,
}
/// A bowl held down (#617): its index, where the press began, where the finger is, and whether the food is lifted out.
#[derive(Clone, Copy)]
struct Hold {
    i: usize,
    from: Vec2,
    at: Vec2,
    lifted: bool,
}
/// The screen's own state, owned by main and handed in each frame (#1722). Kept apart from `FeedPick`, which is Copy,
/// rides into the tour's `Picks` and says what she chose; none of this should ride along.
#[derive(Default)]
pub struct FeedUi {
    /// The feeding in flight.
    fed: Option<Fed>,
    /// The seconds into it last frame, so the star's light fires on one frame.
    prev_t: f32,
    /// The bowl held down.
    hold: Option<Hold>,
    /// A food let go off her, floating home: its bowl, where it was let go, and when.
    home: Option<(usize, Vec2, f64)>,
    /// The pantry's swipe row.
    row: ShelfState,
}
/// Whether the finger was down last frame. Kept a `Local`: Feed, Kitchen and Swish all read it through `hand`, so no one screen owns it.
static WAS_DOWN: Local<bool> = Local::new(false);
/// How far the finger must move to carry a food instead of tapping it: about 0.3 of a board cell, in mockup px.
const CARRY_PX: f32 = 14.0;
/// The seconds a let-go food takes to float back to its bowl.
pub(super) const FLOAT_HOME: f64 = 0.35;

/// "x,y@t0,t1" as (mockup point, press second, let-go second); None when it is not that shape.
fn parse_carry(v: &str) -> Option<(Vec2, f64, f64)> {
    let (xy, ts) = v.split_once('@')?;
    let (x, y) = xy.split_once(',')?;
    let (a, b) = ts.split_once(',')?;
    Some((vec2(x.parse().ok()?, y.parse().ok()?), a.parse().ok()?, b.parse().ok()?))
}

/// A press that moved `d` (mockup px) with CARRY_PX scaled by `m`: None undecided, Some(true) lift, Some(false) swipe.
pub(super) fn carry_step(d: Vec2, m: f32) -> Option<bool> {
    carry_cone(d, m, 1.0)
}

/// `carry_step` lifting when the rise is more than `ratio` of the run (1.0: within 45 deg of straight up).
pub(super) fn carry_cone(d: Vec2, m: f32, ratio: f32) -> Option<bool> {
    (d.length() > CARRY_PX * m).then(|| d.y < 0.0 && d.y.abs() > ratio * d.x.abs())
}

/// The finger this frame: (just pressed, held, where, made up). Desktop testing (numeric SIGILS_BANK only):
/// SIGILS_CARRY="x,y@t0,t1" presses the picked bowl (on Kitchen, shelf item 0) t0 seconds in, drags to mockup point (x, y) and lets go at t1.
pub(super) fn hand(k: &Mock) -> (bool, bool, Vec2, bool) {
    static SIM: std::sync::OnceLock<Option<(Vec2, f64, f64)>> = std::sync::OnceLock::new();
    let sim = SIM.get_or_init(|| {
        let v = dev().carry.clone().filter(|_| crate::store::test_bank().is_some())?;
        parse_carry(&v)
    });
    let was = WAS_DOWN.get();
    let (down, pos, made_up) = match sim {
        Some((to, t0, t1)) => ((*t0..*t1).contains(&get_time()), k.p(to.x, to.y), true),
        None => (super::sweep::finger_down(), pointer(), false), // SIGILS_DRAG holds it down too
    };
    WAS_DOWN.set(down);
    (if made_up { down && !was } else { crate::pressed() }, down, pos, made_up)
}

// its beats, in seconds since the tap: the spoonful reaches her, she savours it, its light lands, the gift rises, done
const TO_HER: f32 = 0.7;
const SAVOUR: f32 = 1.2;
const TO_STAR: f32 = 1.9;
const GIFT: f32 = 2.6;
const DONE: f32 = 4.5;

/// Soften the eyes as the food approaches, close on contact, savour twice and release.
fn bite(t: f32, calm: bool) -> (f32, f32) {
    let u = (t - TO_HER + 0.18) / 0.94;
    let lids = keys(u, &[(0.0, 0.0), (0.15, 0.18), (0.26, 1.0), (0.62, 1.0), (0.82, 0.57), (1.0, 0.0)]);
    let cheek = if calm { 0.0 } else { keys(u, &[(0.0, 0.0), (0.19, 0.0), (0.36, 1.0), (0.54, 0.20), (0.69, 0.72), (1.0, 0.0)]) };
    (lids, cheek)
}

/// Lit stars and each star's pop (0..1) while the moment `fed` (with its clock) plays over `energy` stars.
fn stars(fed: Option<(Fed, f32)>, energy: u32) -> (u32, impl Fn(usize) -> f32) {
    let lit = match fed {
        Some((f, t)) if f.gift => if t < TO_STAR { f.star as u32 } else if t < GIFT { FULL } else { energy },
        Some((f, t)) if !f.wish && t < TO_STAR => energy.saturating_sub(f.n), // its stars wait for the light
        _ => energy,
    };
    let pop = move |i: usize| {
        let Some((f, t)) = fed.filter(|(f, _)| !f.wish) else { return 0.0 };
        // a meal pops its star over 0.45s; a gift rings every star in turn, 50ms apart, before the heart empties
        let (start, len) = if f.gift { (TO_STAR + 0.05 * i as f32, 0.2) } else if (f.star..f.star + f.n as usize).contains(&i) { (TO_STAR, 0.45) } else { return 0.0 };
        let u = (t - start) / len;
        if (0.0..1.0).contains(&u) { (u * std::f32::consts::PI).sin() } else { 0.0 }
    };
    (lit, pop)
}

/// The Feed screen's pick, kept by the caller.
#[derive(Clone, Copy, Default)]
pub struct FeedPick {
    /// The food card chosen.
    pub food: usize,
    /// What the last give got back.
    pub said: Option<Said>,
    /// Tapped this visit.
    pub tapped: bool,
}

/// What the last tap on Feed got back.
#[derive(Clone, Copy)]
pub enum Said {
    Gift(Pack),
    Wish(Species),
    /// A wished dish was fed.
    WishDish(Dish),
}

/// The energy explainer popover shared by Main and Feed; `button` adds the "feed" action (Main only).
pub fn energy_popover(save: &Save, me: &Bumbleina, at: Vec2, button: bool) {
    let full = FULL;
    let held = food_held(save);
    let fed = if held == 0 { "harvest a bloom first".to_string() } else { format!("{held} food held") };
    let lines = [me.fill("{their} energy"), me.fill("feed {them} food or dishes to light stars; a full heart brings a gift"), format!("{}/{full} stars \u{b7} {fed}", save.garden.energy)];
    popover(at, &lines, (button && held > 0).then_some(("feed", Event::OpenFeed)));
}

/// `pick` is kept by the caller.
#[allow(clippy::too_many_arguments)]
pub fn draw(kit: &Kit, ui: &mut FeedUi, pokes: &mut poke::PokeUi, pick: &mut FeedPick, save: &mut Save, me: &Bumbleina, lines: &Lines, gift: Option<parcel::Frame>) -> Option<Event> {
    let Kit { store, jw, bee, art } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    // crops first (her wish leading), then the cooked dishes
    let dishes = Dish::ALL.into_iter().map(|d| (Food::Dish(d), save.kitchen.dishes[d as usize] as usize)).filter(|d| d.1 > 0);
    let mut pantry: Vec<(Food, usize)> = shown(save.garden.pantry(), save.want.filter(|_| save.dish_want.is_none())).into_iter().map(|(s, n)| (Food::Crop(s), n)).chain(dishes).collect();
    if let Some(at) = pantry.iter().position(|p| p.0.wished(save.wish())).filter(|_| save.dish_want.is_some()) {
        let w = pantry.remove(at);
        pantry.insert(0, w); // a wished dish leads, as a wished crop does
    }
    pick.food = pick.food.min(pantry.len().saturating_sub(1));
    let chosen = pantry.get(pick.food).map(|p| p.0);
    let (press, down, pos, made_up) = hand(&k);
    let (mut hold, home) = (ui.hold, ui.home);

    let back = header(jw, &k, "feed", true, None);
    // Bumbleina snacking over the tea table, saying one thing in her cloud; her wish hangs under it as a tag. It starts
    // under the header's title. A food let go anywhere on her feeds her.
    jw.glow(k.p(200.0, 157.0), 130.0 * m, GLOW_LAVENDER.with_alpha(0.3));
    let her = k.r(125.0, 76.0, 150.0, 170.0);
    let wished = chosen.is_some_and(|f| f.wished(save.wish()));
    let fed = ui.fed.map(|f| (f, (get_time() - f.at) as f32)).filter(|f| f.1 < DONE);
    let (lids, cheek) = fed.map_or((0.0, 0.0), |(_, t)| bite(t, motion::reduced()));
    let mouth = chibi::feed::draw(bee, k.r(125.0, 83.5, 150.0, 147.0), gift.map_or(lids, |g| g.blink()), cheek);
    // the frame its light lands on the star (a wish lights nothing)
    let prev = std::mem::replace(&mut ui.prev_t, fed.map_or(0.0, |f| f.1)); // the same clock as `t`, so one frame fires it
    if fed.is_some_and(|(f, t)| !f.wish && prev < TO_STAR && t >= TO_STAR) {
        crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Star);
    }
    let said = if let Some(frame) = gift {
        frame.thought().split('|').map(str::to_owned).collect()
    } else {
        match (pick.said, chosen) {
            (Some(Said::Gift(_)), _) => vec!["i made you".to_string(), "something!".to_string()],
            (Some(w @ (Said::Wish(_) | Said::WishDish(_))), _) => {
                let (words, moves) = match w {
                    Said::Wish(s) => (lines.granted(s), WANT_MOVES),
                    Said::WishDish(d) => (lines.dish_granted(d), WANT_MOVES_DISH),
                    Said::Gift(_) => unreachable!(),
                };
                let mut l = wrap(Style::Speech.px(14.0 * m), &me.fill(&words), 112.0 * m);
                l.push(format!("+{moves} moves"));
                l
            }
            (None, _) if fed.is_some() => {
                // on Earth she's learning to feed herself, so every meal she grew is a small win
                let said = ["mm! i grew this|all by myself!", "i made dinner!|look at me!", "home never|tasted this good"];
                said[fed.map_or(0, |f| f.0.at as usize % 3)].split('|').map(str::to_string).collect()
            }
            (None, Some(s)) if wished => vec!["my wish! is that".to_string(), format!("{}?", s.name())],
            (None, Some(s)) => vec!["ooh, is that".to_string(), format!("{}?", s.name())],
            (None, None) => vec!["nothing to eat".to_string(), "yet. let's grow!".to_string()],
        }
    };
    let words: Vec<&str> = said.iter().map(String::as_str).collect();
    let bubble = k.r(6.0, 96.0, 140.0, 46.0 + 19.0 * said.len() as f32);
    if !bubble_up() {
        cloud(&k, bubble, &words, bubble.y + 14.0 * m, her_face().unwrap_or(k.p(225.0, 130.0)));
    }
    if let Some(w) = save.wish().filter(|_| pick.said.is_none()) {
        let top = vec2(x(76.0), bubble.bottom() + 2.0 * m);
        let (pen, wish) = (Style::Small.px(13.0 * m).tint(LABEL), me.fill("{they} {is|are} wishing for"));
        let tag = Rect::new(x(22.0), top.y + 18.0 * m, (measure(pen, &wish) + 16.0 * m).max(108.0 * m), 42.0 * m); // grows to fit its line
        dotted(&[top, vec2(top.x, tag.y)], 4.0 * m, 0.8 * m, fade(SILVER, 0.6));
        rrect_fill(tag, 10.0 * m, |_| TAG_INK);
        outline(&rrect_points(tag, 10.0 * m), 1.5 * m, BLUSH);
        text(pen, &wish, vec2(tag.center().x, tag.y + 16.0 * m), 0.5);
        text(Style::Body.px(17.0 * m).tint(CREAM), match w { Want::Crop(s) => s.name(), Want::Dish(d) => d.name() }, vec2(tag.center().x, tag.y + 34.0 * m), 0.5);
        if let Want::Dish(d) = w {
            super::kitchen::dish_fit(d, vec2(tag.right() + 26.0 * m, tag.bottom() - 2.0 * m), 48.0 * m, 34.0 * m, 1.0); // its picture beside the tag
        }
    }

    sheet(&k, 324.0);

    // her energy: a heart of four stars, lit by what she eats
    let energy = save.garden.energy;
    let heart = k.p(78.0, 434.0);
    let (lit, pop) = stars(fed, energy);
    star_heart(jw, heart, m, lit, &pop, now);
    let left = FULL - lit; // counts down as the light lands
    let (l1, l2) = if fed.is_some_and(|(f, t)| f.gift && t >= TO_STAR) {
        ("a gift!".to_string(), "{they} made you something")
    } else {
        (format!("{left} more star{}", if left == 1 { "" } else { "s" }), "till {they} make{s|} a gift")
    };
    text(Style::Body.px(17.0 * m).tint(CREAM), &l1, vec2(x(138.0), y(432.0)), 0.0);
    text(Style::Caption.px(12.0 * m).tint(LABEL), &me.fill(l2), vec2(x(138.0), y(452.0)), 0.0);
    let gift = k.p(344.0, 434.0);
    jw.glow(gift, (30.0 + 4.0 * (now * 2.0).sin()) * m, fade(PINK, 0.4));
    icon::draw(Icon::Gift, gift, 34.0 * m, WHITE);
    // a small "?" beside the gift opens the odds sheet (#447), a rose locket for her heart
    let q = Locket::new(k.p(298.0, 434.0), 13.0 * m, Gem::ROSE).ring(false).draw(jw, &|c| text(Style::Body.px(15.0 * m).tint(WHITE), "?", c + vec2(0.0, 5.0 * m), 0.5));
    if q.tapped {
        popover(vec2(x(195.0), y(448.0)), &coven_meta::luck::odds_lines(save.luck.attuned).iter().map(|l| me.fill(l)).collect::<Vec<_>>(), None);
    } else if tapped(k.r(14.0, 404.0, 370.0, 60.0)) {
        energy_popover(save, me, vec2(x(195.0), y(448.0)), false);
    }

    // Crops have porcelain bowls. Cooked dishes bring their own serving ware to the runner.
    let mut chosen_bowl = k.p(195.0, 600.0);
    let rows = if pantry.len() > 3 { 2 } else { 1 };
    let top = if rows == 1 { 626.0 } else { 552.0 }; // one row sits low, near the plate; two fill the sheet
    for row in 0..rows {
        let (r0, r1) = (k.p(16.0, top + row as f32 * 118.0), k.p(374.0, top + row as f32 * 118.0));
        jewel::silver_line(r0, r1, 2.0 * m);
        for i in 0..30 {
            let lx = r0.x + (i as f32 + 0.5) * (r1.x - r0.x) / 30.0;
            draw_arc(lx, r0.y + 1.0 * m, 16, 6.0 * m, 0.0, 1.0 * m, 180.0, fade(SILVER, 0.35));
        }
    }
    // the table turns by columns of two bowls (one when three or fewer), 3.4 in view, the next column peeking in
    let per_col = if rows == 1 { 1 } else { 2 };
    let shelf = parts::shelf(&mut ui.row, 2, k.r(16.0, top - 70.0, 358.0, 70.0 + 118.0 * rows as f32), pantry.len().div_ceil(per_col), 104.0 * m, pick.food / per_col);
    let shelf_area = k.r(16.0, top - 70.0, 358.0, 70.0 + 118.0 * rows as f32);
    shelf.clip();
    for i in 0..pantry.len().max(if pantry.is_empty() { 3 } else { 0 }) {
        let c = if pantry.is_empty() { x(73.0 + i as f32 * 122.0) } else { shelf.x(i / per_col) };
        let floor = y(top + (i % per_col) as f32 * 118.0);
        if i == pick.food && i < pantry.len() {
            chosen_bowl = vec2(c, floor - 36.0 * m); // where the spoonful starts even when the pick is swiped out of view
        }
        if !pantry.is_empty() && !shelf.shown(i / per_col) {
            continue;
        }
        let Some(&(s, n)) = pantry.get(i) else {
            if pantry.is_empty() {
                table_shadow(c, floor, m);
                bowl_rim(vec2(c, floor - 30.0 * m), m);
                bowl_front(vec2(c, floor - 30.0 * m), m);
            }
            if i == 1 && pantry.is_empty() {
                blocked(Rect::new(c - 55.0 * m, floor - 100.0 * m, 110.0 * m, 130.0 * m), "this bowl fills when we harvest a bloom ✨");
            }
            continue;
        };
        let on = i == pick.food;
        let b = vec2(c, floor - 30.0 * m - if on { 6.0 * m + 2.0 * m * (now * 2.5).sin() } else { 0.0 });
        if on {
            chosen_bowl = b;
            State::Selected.paint(Some(jw), Shape::Round(b, 46.0 * m), m); // the bowl's rim, 46 each way
        }
        let crop = matches!(s, Food::Crop(_));
        table_shadow(c, floor, m);
        if crop {
            bowl_rim(b, m);
        }
        let away = hold.is_some_and(|h| h.i == i && h.lifted) || home.is_some_and(|h| h.0 == i);
        let rest = b + vec2(0.0, if crop { 12.0 } else { 26.0 } * m);
        if !away {
            draw_food(art, s, rest, 74.0 * m, false);
        }
        if let Some((_, from, t0)) = home.filter(|h| h.0 == i) {
            let u = ((get_time() - t0) / FLOAT_HOME).min(1.0) as f32;
            let p = from.lerp(rest, u * u * (3.0 - 2.0 * u)) - vec2(0.0, 30.0 * m * (u * std::f32::consts::PI).sin());
            draw_food(art, s, p, (80.0 - 6.0 * u) * m, true);
            if u >= 1.0 {
                ui.home = None;
            }
        }
        if crop {
            bowl_front(b, m);
        }
        let hit = Rect::new(c - 50.0 * m, floor - 100.0 * m, 100.0 * m, 130.0 * m);
        if press && hold.is_none() && if made_up { on } else { hit.contains(pos) && shelf_area.contains(pos) } {
            hold = Some(Hold { i, from: if made_up { b } else { pos }, at: pos, lifted: false });
        }
        let badge = b + vec2(40.0, 16.0) * m; // how many, on the bowl's foot, clear of the food's face
        draw_circle(badge.x, badge.y, 10.0 * m, if on { BLUSH } else { TAG_INK });
        draw_circle_lines(badge.x, badge.y, 10.0 * m, 1.2 * m, SILVER);
        text(Style::Small.px(11.0 * m).tint(if on { TAG_INK } else { SILVER }), &format!("\u{d7}{n}"), vec2(badge.x, badge.y + 4.0 * m), 0.5);
        text(Style::Body.px(14.0 * m).tint(if on { WHITE } else { LABEL }), s.name(), vec2(c, floor + 22.0 * m), 0.5);
        if on {
            jewel::sparkle(b + vec2(-30.0, -48.0) * m, 9.0 * m * (0.7 + 0.3 * (now * 3.0).sin()), 0.0, WHITE);
        }
        if control::press_origin().is_some_and(|p| shelf_area.contains(p)) {
            // a hold on a bowl says what the food is (#619); the shelf's own tap lands on the lift, and a hold's lift is no tap
            let wish = if s.wished(save.wish()) { me.fill(", {their} wish!") } else { String::new() };
            let k = s.stars();
            control::tap_or_hold(hit, None, Some(&format!("{}: {n} here, lights {} star{}{wish} \u{2728}", s.name(), if k == 1 { "one".to_string() } else { k.to_string() }, if k == 1 { "" } else { "s" })));
        }
        if shelf.tapped(hit) && !hold.is_some_and(|h| h.lifted) && !control::hold_ended() {
            on_card(pick, i);
        }
    }
    shelf.unclip();
    let ly = top + (rows - 1) as f32 * 118.0 + 50.0;
    shelf.dots(jw, x(195.0), y(ly - 16.0), m, now);

    let feed = k.r(30.0, 754.0, 330.0, 60.0);
    let (mut feed_tap, mut grow_tap) = (false, false);

    match chosen {
        Some(s) => feed_tap = Plate::new(feed, &format!("{} {}", if wished { "give" } else { "feed" }, s.name()), Gem::ENERGY).draw(jw).tapped,
        None if grows_plate(pantry.len(), chosen.is_some()) => grow_tap = Plate::new(feed, EMPTY_PLATE, Gem::MINT).draw(jw).tapped,
        None => _ = Plate::new(feed, "feed", Gem::ENERGY).state(State::Disabled { why: "pick a food first \u{2728}" }).draw(jw),
    }
    if wished {
        let coin = vec2(feed.right() - 34.0 * m, feed.y - 4.0 * m); // the wish pays moves
        draw_circle(coin.x, coin.y, 17.0 * m, COIN_GOLD);
        draw_circle_lines(coin.x, coin.y, 17.0 * m, 1.5 * m, WHITE);
        text(Style::Caption.px(12.0 * m).tint(TAG_INK), &format!("+{}", chosen.map_or(WANT_MOVES, Food::pays)), vec2(coin.x, coin.y + 4.0 * m), 0.5);
    }
    match chosen {
        Some(s) if feed_tap => feed_on(ui, pick, save, store, s, wished, chosen_bowl),
        _ => {}
    }
    // carrying (#617): a press on a bowl that goes up past CARRY_PX lifts the food and it follows the finger
    if let Some(mut h) = hold {
        h.at = pos;
        let d = pos - h.from;
        match carry_step(d, m).filter(|_| !h.lifted && down) {
            Some(true) => {
                h.lifted = true;
                parts::shelf_cancel(&mut ui.row); // the finger carries the food; it is not swiping the table
                on_card(pick, h.i);
            }
            Some(false) => hold = None, // sideways is the table's swipe
            None => {}
        }
        if hold.is_some() && !down {
            hold = None;
            if let (true, Some(&(s, _))) = (h.lifted, pantry.get(h.i)) {
                if her.contains(h.at) {
                    // shortcut: no landing buzz yet; #618 adds the shared buzz table and wires Feed's
                    feed_on(ui, pick, save, store, s, s.wished(save.wish()), h.at);
                } else {
                    ui.home = Some((h.i, h.at - vec2(0.0, 26.0 * m), get_time()));
                }
            }
        } else if hold.is_some() {
            hold = Some(h);
        }
    }
    ui.hold = hold;
    if let Some((h, &(s, _))) = hold.filter(|h| h.lifted).and_then(|h| Some((h, pantry.get(h.i)?))) {
        let near = her.contains(h.at);
        jw.glow(her.center(), (200.0 + 12.0 * (now * 4.0).sin() + if near { 24.0 } else { 0.0 }) * m, GLOW_FEED.with_alpha(if near { 1.0 } else { 0.8 }));
        let p = h.at - vec2(0.0, 26.0 * m);
        jw.glow(p, 60.0 * m, GLOW_FEED.with_alpha(0.6));
        jewel::sparkle(p + vec2(-26.0, -34.0) * m, 9.0 * m * (0.7 + 0.3 * (now * 5.0).sin()), 0.0, WHITE);
        draw_food(art, s, p, 80.0 * m, true);
    }
    if let Some((f, t)) = fed {
        moment(jw, art, &k, f, t, mouth, heart, gift, pick.said, now);
    }
    poke::at(pokes, me, her); // tap Bumbleina (#278)
    // a food tapped this visit and not yet fed is mid-edit
    (back || outside_tap(&k, 324.0, mid_edit(pick, true), her)).then(|| {
        pick.said = None;
        Event::Back
    }).or(grow_tap.then_some(Event::OpenGarden))
}

/// The plate under an empty pantry: the way to the Garden, where food grows (#969).
const EMPTY_PLATE: &str = "grow some";

/// The grow plate (to the Garden) shows when the pantry is empty and no food is picked.
fn grows_plate(pantry_len: usize, picked: bool) -> bool {
    pantry_len == 0 && !picked
}

/// Feeds `s` (Give when it is her wish) from `bowl`: the plate's press and a bowl dropped on her both come here.
#[allow(clippy::too_many_arguments)] // plus the screen's state (#1722)
fn feed_on(ui: &mut FeedUi, pick: &mut FeedPick, save: &mut Save, store: &Store, s: Food, wished: bool, bowl: Vec2) {
    on_fed(pick);
    let before = save.garden.energy as usize;
    let fed = match s {
        Food::Crop(c) if wished => save.grant(c).map(|_| Said::Wish(c)),
        Food::Dish(d) if wished => save.grant_dish(d).map(|_| Said::WishDish(d)),
        Food::Crop(c) => if let Ate::Gift(pack) = save.feed(c) { Some(Said::Gift(pack)) } else { None },
        Food::Dish(d) => if let Ate::Gift(pack) = save.feed_dish(d) { Some(Said::Gift(pack)) } else { None },
    };
    pick.said = fed;
    crate::log::log("feed", &feed_line(s, wished, save.garden.energy, matches!(fed, Some(Said::Gift(_)))));
    if pick.said.is_some() {
        sfx::play("starter-gift");
        TICK.set(false); // in place of the button tick
    }
    let gift = matches!(pick.said, Some(Said::Gift(_)));
    ui.prev_t = 0.0;
    ui.fed = Some(Fed { at: get_time(), bowl, star: before, n: if gift { FULL - before as u32 } else if wished { s.stars() } else { save.garden.energy.saturating_sub(before as u32) }, food: s, gift, wish: wished });
    store.write(save);
}

fn feed_line(s: Food, wished: bool, stars: impl std::fmt::Display, gift: bool) -> String {
    format!("food={} kind={} wished={} stars={stars} gift={}", s.name().replace(' ', "_"), if matches!(s, Food::Dish(_)) { "dish" } else { "crop" }, wished as u8, gift as u8)
}

/// How many foods she holds: each crop and each cooked dish, as the "N food held" popover counts them.
pub fn food_held(save: &Save) -> usize {
    save.garden.food.len() + save.kitchen.dishes.iter().sum::<u32>() as usize
}

/// The feeding moment `t` seconds in, over everything. Her figure stays still (her motion is the animator's); the
/// magic moves: the spoonful, "mm!", its light to each star it lights, and on a full heart the parcel from `clasp` with `said`'s seed.
#[allow(clippy::too_many_arguments)]
fn moment(jw: &Jewels, art: [&Plants; 3], k: &Mock, f: Fed, t: f32, mouth: Vec2, hearts: Vec2, clasp: Vec2, said: Option<Said>, now: f32) {
    let m = k.m;
    let ease = |u: f32| u * u * (3.0 - 2.0 * u);
    let arc = |a: Vec2, b: Vec2, u: f32, bulge: Vec2| a.lerp(b, u) + bulge * 4.0 * u * (1.0 - u);
    let up = vec2(0.0, -90.0 * m);
    if t < TO_HER {
        let u = ease(t / TO_HER);
        for j in 1..6 {
            let v = (u - j as f32 * 0.04).max(0.0);
            jewel::sparkle(arc(f.bowl, mouth, v, up), (7.0 - j as f32) * m, 0.0, fade(WHITE, 0.8 - 0.13 * j as f32));
        }
        let p = arc(f.bowl, mouth, u, up);
        let nibble = ease(((t / TO_HER - 0.68) / 0.32).clamp(0.0, 1.0));
        let h = (60.0 - 26.0 * u) * (1.0 - nibble) * m;
        jw.glow(p, (50.0 - 35.0 * nibble) * m, mix(GLOW_HEART, GLOW_MOUTH, nibble).with_alpha(0.7 - 0.5 * nibble));
        match f.food {
            Food::Crop(s) => super::garden::grown(art, Bud::Plant(s), Stage::Bloom, p + vec2(0.0, h * 0.5), h),
            Food::Dish(d) => super::kitchen::bite(d, p, h * 0.55),
        }
    }
    // Give the bite a beat to read. Two hearts rise beside her cheek; her answer follows.
    for (delay, offset, size) in [(0.10, 0.0, 6.0), (0.30, 9.0, 4.0)] {
        let u = (t - TO_HER - delay) / 0.72;
        if (0.0..1.0).contains(&u) {
            let p = mouth + vec2(25.0 + offset + 15.0 * u, 4.0 - 30.0 * u) * m;
            heart(p, size * ease((u * 5.0).min(1.0)) * m, fade(PINK, 1.0 - u * u));
        }
    }
    if (SAVOUR..1.95).contains(&t) {
        let u = (t - SAVOUR) / (1.95 - SAVOUR);
        let at = mouth + vec2(85.0, -32.0 - 9.0 * u) * m;
        stage::layer(ease((u * 6.0).min(1.0)) * (1.0 - u * u));
        cloud(k, Rect::new(at.x - 28.0 * m, at.y - 18.0 * m, 56.0 * m, 36.0 * m), &["mm!"], at.y - 23.0 * m, mouth);
        stage::layer(1.0);
    }
    // a wish pays moves, not energy, so its light stays with her
    if !f.wish && (SAVOUR..TO_STAR).contains(&t) {
        let u = ease((t - SAVOUR) / (TO_STAR - SAVOUR));
        let (from, side) = (mouth + vec2(0.0, 40.0 * m), vec2(60.0 * m, 0.0));
        for i in f.star..f.star + f.n as usize {
            let star = star_heart_at(hearts, i, m); // one light per star
            for j in 1..8 {
                let q = arc(from, star, (u - j as f32 * 0.035).max(0.0), side);
                draw_circle(q.x, q.y, (5.0 - 0.5 * j as f32) * m, fade(BLUSH, 0.85 - 0.09 * j as f32));
            }
            let p = arc(from, star, u, side);
            jw.glow(p, 44.0 * m, fade(PINK, 0.9));
            draw_circle(p.x, p.y, 5.0 * m, WHITE);
            jewel::sparkle(p, 17.0 * m, now * 90.0, WHITE);
        }
    }
    if let (true, Some(Said::Gift(pack)), true) = (f.gift, said, t >= GIFT) {
        let u = ease(((t - GIFT) / 0.6).min(1.0));
        let c = clasp.lerp(k.p(195.0, 520.0), u);
        jw.glow(c, (60.0 + 30.0 * u) * m, GLOW_TREAT.with_alpha(0.5));
        for j in 0..8 {
            jewel::sparkle(c + Vec2::from_angle(j as f32 * TAU / 8.0 + now * 0.6) * 62.0 * m * u, 6.0 * m, 0.0, fade(STAR_GOLD, u));
        }
        if u < 1.0 {
            let b = Rect::new(c.x - 26.0 * m, c.y - 22.0 * m, 52.0 * m, 44.0 * m); // the parcel she wrapped
            rrect_fill(b, 6.0 * m, |_| CREAM_PALE);
            draw_rectangle(c.x - 5.0 * m, b.y, 10.0 * m, b.h, PINK);
            draw_rectangle(b.x, c.y - 5.0 * m, b.w, 10.0 * m, PINK);
            draw_circle(c.x - 9.0 * m, b.y - 5.0 * m, 8.0 * m, PINK);
            draw_circle(c.x + 9.0 * m, b.y - 5.0 * m, 8.0 * m, PINK);
        } else {
            let name = match pack {
                Pack::Seed(seed) => format!("a {} {} seed", seed.rarity().name(), seed.name()),
                Pack::Charms(_, a, Some(b)) => format!("{} + {}", NAMES[a], NAMES[b]),
                Pack::Charms(_, a, None) => format!("a {}", NAMES[a]),
                Pack::Crystal(g) => format!("{g:?} crystal").to_lowercase(),
            };
            let w = (measure(Style::Label.px(13.0 * m), &name) + 40.0 * m).max(220.0 * m); // a long name widens the card
            let card = Rect::new(c.x - w / 2.0, c.y - 52.0 * m, w, 104.0 * m);
            rrect_fill(card, 18.0 * m, |_| CREAM_PALE);
            outline(&rrect_points(card, 18.0 * m), 2.0 * m, COIN_GOLD);
            text(Style::Speech.px(13.0 * m).tint(PINK), "made with love", vec2(c.x, card.y + 17.0 * m), 0.5);
            match pack {
                Pack::Seed(seed) => super::cup::draw_stage(art, Bud::Plant(seed), Stage::Bloom, vec2(c.x, c.y + 28.0 * m), 50.0 * m),
                Pack::Crystal(g) => super::cup::draw_stage(art, Bud::Crystal(g), Stage::Bloom, vec2(c.x, c.y + 28.0 * m), 50.0 * m),
                Pack::Charms(_, a, b) => {
                    let ks: Vec<usize> = std::iter::once(a).chain(b).collect();
                    for (i, k) in ks.iter().enumerate() {
                        jw.item(*k, vec2(c.x + (i as f32 - (ks.len() - 1) as f32 / 2.0) * 56.0 * m, c.y + 4.0 * m), 22.0 * m, now);
                    }
                }
            }
            text(Style::Label.px(13.0 * m).tint(TAG_INK), &name, vec2(c.x, card.bottom() - 14.0 * m), 0.5);
        }
    }
    if f.wish && (SAVOUR..DONE).contains(&t) {
        let u = (t - SAVOUR) / (DONE - SAVOUR);
        let p = mouth + vec2(-60.0, -40.0 - 70.0 * u) * m;
        draw_circle(p.x, p.y, 18.0 * m, fade(COIN_GOLD, 1.0 - u));
        draw_circle_lines(p.x, p.y, 18.0 * m, 1.5 * m, fade(WHITE, 1.0 - u));
        text(Style::Label.px(13.0 * m).tint(fade(TAG_INK, 1.0 - u)), &format!("+{}", f.food.pays()), vec2(p.x, p.y + 4.0 * m), 0.5);
    }
}

/// A little heart: two circles and a point.
pub(super) fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.5, c.y, r * 0.6, col);
    draw_circle(c.x + r * 0.5, c.y, r * 0.6, col);
    draw_triangle(vec2(c.x - r * 1.05, c.y + r * 0.2), vec2(c.x + r * 1.05, c.y + r * 0.2), vec2(c.x, c.y + r * 1.25), col);
}

/// Every serving casts a shadow on the runner. Cooked dishes supply their own crockery.
fn table_shadow(x: f32, floor: f32, m: f32) {
    draw_ellipse(x, floor - 4.0 * m, 34.0 * m, 5.0 * m, 0.0, fade(BLACK, 0.25));
}

fn bowl_rim(b: Vec2, m: f32) {
    draw_ellipse(b.x, b.y, 46.0 * m, 10.0 * m, 0.0, SILVER_MID);
}

/// A bowl's porcelain front over its food: a half-ellipse with a white rim, a gold band and the royal star crest,
/// the one fancy thing she brought from the castle.
fn bowl_front(b: Vec2, m: f32) {
    let half = |w: f32, h: f32, from: usize, to: usize| -> Vec<Vec2> { (from..=to).map(|j| b + Vec2::from_angle(j as f32 / 24.0 * std::f32::consts::PI) * vec2(w, h) * m).collect() };
    for w in half(46.0, 28.0, 0, 24).windows(2) {
        draw_triangle(b, w[0], w[1], TITLE);
    }
    draw_line(b.x - 46.0 * m, b.y, b.x + 46.0 * m, b.y, 2.0 * m, WHITE);
    for w in half(41.0, 15.0, 2, 22).windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, COIN_GOLD);
    }
    let crest = b + vec2(0.0, 15.0 * m);
    draw_circle(crest.x, crest.y, 4.0 * m, CREAM_PALE);
    jewel::sparkle(crest, 6.0 * m, 0.0, COIN_GOLD);
}

/// A card tap: pick it, drop the last answer, and mark the visit mid-edit.
pub fn on_card(pick: &mut FeedPick, i: usize) {
    *pick = FeedPick { food: i, said: None, tapped: true };
}

/// The Feed press used the pick, so nothing is mid-edit.
pub fn on_fed(pick: &mut FeedPick) {
    pick.tapped = false;
}

/// A food tapped this visit and not yet fed is mid-edit; `here` is whether the sheet is the screen now.
pub fn mid_edit(pick: &FeedPick, here: bool) -> bool {
    pick.tapped && here
}

/// The pantry bowls to show: the wished-for food first, then the rest in order.
fn shown(mut pantry: Vec<(Species, usize)>, want: Option<Species>) -> Vec<(Species, usize)> {
    if let Some(at) = pantry.iter().position(|p| Some(p.0) == want) {
        let w = pantry.remove(at);
        pantry.insert(0, w);
    }
    pantry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::{next, Event, Screen};

    #[test]
    fn a_feeding_line_names_the_food() {
        let _serial = crate::ui::local::serial();
        assert_eq!(feed_line(Food::Crop(Species::Kale), false, 3, false), "food=kale kind=crop wished=0 stars=3 gift=0");
    }

    #[test]
    fn an_empty_pantry_plate_points_at_the_garden() {
        let _serial = crate::ui::local::serial();
        assert!(grows_plate(0, false));
        assert!(!grows_plate(2, false) && !grows_plate(2, true));
        assert_eq!(crate::screen::next(Screen::Feed, Event::OpenGarden, false).0, Screen::GardenPlace);
    }

    #[test]
    fn the_bite_meets_the_food_then_settles_before_the_star_lands() {
        let _serial = crate::ui::local::serial();
        for calm in [false, true] {
            assert_eq!(bite(0.0, calm), (0.0, 0.0));
            assert!(bite(TO_HER - 0.06, calm).0 < bite(TO_HER, calm).0);
            assert_eq!(bite(TO_HER + 0.10, calm).0, 1.0);
            assert_eq!(bite(TO_STAR, calm), (0.0, 0.0));
        }
        assert!(bite(TO_HER + 0.18, false).1 > 0.85);
        assert_eq!(bite(TO_HER + 0.18, true).1, 0.0);
    }

    #[test]
    fn a_press_lifts_when_it_goes_up_and_swipes_otherwise() {
        let _serial = crate::ui::local::serial();
        assert_eq!(carry_step(vec2(0.0, -13.0), 1.0), None);
        assert_eq!(carry_step(vec2(0.0, -15.0), 1.0), Some(true));
        assert_eq!(carry_step(vec2(10.0, -11.0), 1.0), Some(true));
        assert_eq!(carry_step(vec2(15.0, -5.0), 1.0), Some(false));
        assert_eq!(carry_step(vec2(0.0, 15.0), 1.0), Some(false));
        // the seed tray's wide cone (#953): 48,752 -> 194,648 lifts, 126,752 -> 30,758 still swipes
        assert_eq!(carry_cone(vec2(146.0, -104.0), 1.0, 0.5), Some(true));
        assert_eq!(carry_cone(vec2(-96.0, 6.0), 1.0, 0.5), Some(false));
        assert_eq!(carry_step(vec2(146.0, -104.0), 1.0), Some(false));
    }

    #[test]
    fn the_carry_script_parses_or_is_none() {
        let _serial = crate::ui::local::serial();
        assert_eq!(parse_carry("225,200@3,30"), Some((vec2(225.0, 200.0), 3.0, 30.0)));
        assert_eq!(parse_carry("225@3"), None);
        assert_eq!(parse_carry("a,b@1,2"), None);
    }

    #[test]
    fn a_food_is_mid_edit_only_on_the_visit_it_was_tapped() {
        let _serial = crate::ui::local::serial();
        let mut pick = FeedPick::default();
        assert!(!mid_edit(&pick, true)); // just opened
        on_card(&mut pick, 2);
        assert!(mid_edit(&pick, true));
        on_fed(&mut pick); // the Feed press
        assert!(!mid_edit(&pick, true));
        on_card(&mut pick, 2);
        let left = next(Screen::Feed, Event::Back, false).0; // x or outside tap
        assert!(!mid_edit(&pick, left == Screen::Feed));
    }

    #[test]
    fn a_meals_star_lights_when_its_light_lands_and_a_gift_empties_the_heart() {
        let _serial = crate::ui::local::serial();
        let f = Fed { at: 0.0, bowl: Vec2::ZERO, star: 2, n: 1, food: Food::Crop(Species::ALL[0]), gift: false, wish: false };
        assert_eq!(stars(Some((f, 1.0)), 3).0, 2);
        assert_eq!(stars(Some((f, 2.0)), 3).0, 3);
        assert!(stars(Some((f, 2.0)), 3).1(2) > 0.0 && stars(Some((f, 2.0)), 3).1(1) == 0.0);
        let g = Fed { gift: true, star: 3, ..f };
        let d = Fed { star: 0, n: 3, food: Food::Dish(Dish::Shortcake), ..f }; // a 3-ingredient dish lights stars 0, 1 and 2
        assert_eq!((stars(Some((d, 1.0)), 3).0, stars(Some((d, 2.0)), 3).0), (0, 3));
        assert!((0..3).all(|i| stars(Some((d, 2.0)), 3).1(i) > 0.0) && stars(Some((d, 2.0)), 3).1(3) == 0.0);
        assert_eq!([1.0, 2.2, 3.0].map(|t| stars(Some((g, t)), 0).0), [3, FULL, 0]);
        let w = Fed { wish: true, ..f };
        assert_eq!(stars(Some((w, 1.0)), 3).0, 3); // a wish lights nothing
    }

    #[test]
    fn the_wished_food_is_shown_even_as_the_eighth_kind() {
        let _serial = crate::ui::local::serial();
        let p: Vec<_> = Species::ALL.into_iter().take(8).map(|s| (s, 1)).collect();
        let want = p[7].0;
        let out = shown(p, Some(want));
        assert_eq!(out.len(), 8);
        assert_eq!(out[0].0, want);
    }
}
