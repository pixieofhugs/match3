//! "Feed": a tea table under Bumbleina's mirror. Her harvested food sits in porcelain bowls on lace runners; tap one,
//! then the ribbon: each food lights one star of her heart, and a full heart brings a seed she made and starts again.
//! The sheet stays open to feed more. Her wish (#14) hangs under her cloud as a tag; picking that food turns Feed
//! into Give, which grants it.
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::energy::{Fed as Ate, FULL};
use coven_meta::garden::{Bud, Species};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::want::WANT_MOVES;
use coven_meta::Save;

const INK: Color = hex(0x2a1d5e);
const GOLD: Color = hex(0xf2c96b);

/// The feeding moment (#354): when Feed or Give was tapped, the chosen bowl's centre, the star its light lands on
/// (on a gift, the last), the food, and whether it brought a gift or granted her wish.
#[derive(Clone, Copy)]
struct Fed {
    at: f64,
    bowl: Vec2,
    star: usize,
    food: Species,
    gift: bool,
    wish: bool,
}
thread_local! {
    static FED: std::cell::Cell<Option<Fed>> = const { std::cell::Cell::new(None) };
}
// its beats, in seconds since the tap: the spoonful reaches her, she savours it, its light lands, the gift rises, done
const TO_HER: f32 = 0.7;
const SAVOUR: f32 = 1.2;
const TO_STAR: f32 = 1.9;
const GIFT: f32 = 2.6;
const DONE: f32 = 4.5;

/// Lit stars and each star's pop (0..1) while the moment `fed` (with its clock) plays over `energy` stars.
fn stars(fed: Option<(Fed, f32)>, energy: u32) -> (u32, impl Fn(usize) -> f32) {
    let lit = match fed {
        Some((f, t)) if f.gift => if t < TO_STAR { FULL - 1 } else if t < GIFT { FULL } else { energy },
        Some((f, t)) if !f.wish && t < TO_STAR => energy.saturating_sub(1), // its star waits for the light
        _ => energy,
    };
    let pop = move |i: usize| {
        let Some((f, t)) = fed.filter(|(f, _)| !f.wish) else { return 0.0 };
        // a meal pops its star over 0.45s; a gift rings every star in turn, 50ms apart, before the heart empties
        let (start, len) = if f.gift { (TO_STAR + 0.05 * i as f32, 0.2) } else if i == f.star { (TO_STAR, 0.45) } else { return 0.0 };
        let u = (t - start) / len;
        if (0.0..1.0).contains(&u) { (u * std::f32::consts::PI).sin() } else { 0.0 }
    };
    (lit, pop)
}

/// What the last tap on Feed got back.
#[derive(Clone, Copy)]
pub enum Said {
    Gift(Species),
    Wish(Species),
}

/// The energy explainer popover shared by Main and Feed; `button` adds the "Feed" action (Main only).
pub fn energy_popover(garden: &coven_meta::garden::Garden, me: &Bumbleina, at: Vec2, button: bool) {
    let full = FULL;
    let fed = if garden.food.is_empty() { "harvest a bloom first".to_string() } else { format!("{} food held", garden.food.len()) };
    let lines = [me.fill("{their} energy"), me.fill("feed {them} harvested food to light a star; a full heart brings a gift"), format!("{}/{full} stars \u{b7} {fed}", garden.energy)];
    popover(at, &lines, (button && !garden.food.is_empty()).then_some(("Feed", Event::OpenFeed)));
}

/// `pick` is (the food chosen, what the last give got back, tapped this visit), kept by the caller.
#[allow(clippy::too_many_arguments)]
pub fn draw(pick: &mut (usize, Option<Said>, bool), save: &mut Save, store: &Store, me: &Bumbleina, lines: &Lines, jw: &Jewels, bee: &bumbleina::Rig, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    // shortcut: only the first six kinds of food get a bowl; add paging when players hold more kinds than that.
    let pantry = shown(save.garden.pantry(), save.want);
    pick.0 = pick.0.min(pantry.len().saturating_sub(1));
    let chosen = pantry.get(pick.0).map(|p| p.0);

    // DESIGN PROTOTYPE (feed): her tea table. She sits at her mirror; the food she grew is set out in bowls before her
    let back = k.p(40.0, 45.0);
    icon_btn(back, 24.0 * m, m);
    glyph(Glyph::Close, back, 20.0 * m, SV);
    jw.glow(k.p(195.0, 200.0), 150.0 * m, Color::new(0.79, 0.72, 1.0, 0.3));
    let her = k.r(122.0, 62.0, 146.0, 252.0);
    mirror(jw, bee, her, m, now);
    let wished = chosen.is_some() && chosen == save.want;
    // desktop testing (with SIGILS_BANK): SIGILS_FED_T=s pins the feeding moment's clock, to shoot each beat
    let pin = std::env::var("SIGILS_FED_T").ok().filter(|_| crate::store::test_bank().is_some()).and_then(|v| v.parse::<f32>().ok());
    let fed = FED.get().map(|f| (f, pin.unwrap_or((get_time() - f.at) as f32))).filter(|f| f.1 < DONE);
    let said = match (pick.1, chosen) {
        (Some(Said::Gift(_)), _) => vec!["I made you".to_string(), "something!".to_string()],
        (Some(Said::Wish(s)), _) => {
            let mut l = super::journal::wrap(SCRIPT, &me.fill(&lines.granted(s)), 14.0 * m, 112.0 * m);
            l.push(format!("+{WANT_MOVES} moves"));
            l
        }
        (None, _) if fed.is_some() => {
            // on Earth she's learning to feed herself, so every meal she grew is a small win
            let said = ["mm! I grew this|all by myself!", "I made dinner!|look at me!", "home never|tasted this good"];
            said[fed.map_or(0, |f| f.0.at as usize % 3)].split('|').map(str::to_string).collect()
        }
        (None, Some(s)) if wished => vec!["my wish! is that".to_string(), format!("{}?", s.name())],
        (None, Some(_)) if save.want.is_some() => vec!["I'm wishing for".to_string(), format!("{}!", save.want.unwrap().name())],
        (None, Some(s)) => vec!["ooh, is that".to_string(), format!("{}?", s.name())],
        (None, None) => vec!["nothing to eat".to_string(), "yet. let's grow!".to_string()],
    };
    let words: Vec<&str> = said.iter().map(String::as_str).collect();
    let bubble = k.r(244.0, 92.0, 140.0, 46.0 + 19.0 * said.len() as f32);
    if !bubble_up() {
        cloud(&k, bubble, &words, bubble.y + 14.0 * m, her_face().unwrap_or(k.p(225.0, 130.0)), now);
    }
    twinkle(jw, k.p(70.0, 150.0), 22.0 * m, now, 0.0);

    // her energy: a heart of ten stars, one lit per meal
    let energy = save.garden.energy;
    let heart = k.p(195.0, 360.0);
    let (lit, pop) = stars(fed, energy);
    star_heart(jw, heart, m, lit, &pop, now);
    let left = FULL - lit; // counts down as the light lands
    let (l1, l2) = if fed.is_some_and(|(f, t)| f.gift && t >= TO_STAR) {
        ("a gift!".to_string(), "{they} made you something")
    } else {
        (format!("{left} more meal{}", if left == 1 { "" } else { "s" }), "until {they} make{s|} you a gift")
    };
    let l = if fed.is_some_and(|(f, t)| f.gift && t >= TO_STAR) { l1.clone() } else { format!("{l1}, then a gift") };
    let _ = l2;
    text_in(SCRIPT, &l, x(195.0), y(414.0), 15.0 * m, BLUSH);
    let gift = k.p(195.0, 414.0); // the parcel rises from her heart
    if tapped(k.r(110.0, 320.0, 170.0, 104.0)) {
        energy_popover(&save.garden, me, vec2(x(195.0), y(430.0)), false);
    }

    // the table: a round top with a lace-hemmed cloth, on a silver pedestal
    let tc = k.p(195.0, 560.0);
    let (rx, ry) = (182.0 * m, 44.0 * m);
    let ell = |a: f32, sx: f32, sy: f32| tc + vec2(a.cos() * rx * sx, a.sin() * ry * sy);
    jewel::silver_line(k.p(195.0, 600.0), k.p(195.0, 700.0), 7.0 * m); // the pedestal
    for i in 0..48 {
        let (a0, a1) = (i as f32 * TAU / 48.0, (i + 1) as f32 * TAU / 48.0);
        draw_triangle(vec2(tc.x, tc.y + 50.0 * m), ell(a0, 1.0, 1.0) + vec2(0.0, 50.0 * m), ell(a1, 1.0, 1.0) + vec2(0.0, 50.0 * m), Color::new(0.05, 0.02, 0.12, 0.5)); // its shadow
    }
    let fp = k.p(195.0, 706.0);
    for i in 0..24 {
        let (a0, a1) = (i as f32 * TAU / 24.0, (i + 1) as f32 * TAU / 24.0);
        draw_triangle(fp, fp + vec2(a0.cos() * 46.0, a0.sin() * 9.0) * m, fp + vec2(a1.cos() * 46.0, a1.sin() * 9.0) * m, hex(0xb9b0e0));
    }
    // the cloth hangs past the top's front edge
    for i in 0..48 {
        let (a0, a1) = (i as f32 * TAU / 48.0, (i + 1) as f32 * TAU / 48.0);
        if a0.sin() > -0.05 {
            let (p0, p1) = (ell(a0, 1.0, 1.0), ell(a1, 1.0, 1.0));
            draw_triangle(p0, p1, p1 + vec2(0.0, 22.0 * m), hex(0x3a2a7a));
            draw_triangle(p0, p1 + vec2(0.0, 22.0 * m), p0 + vec2(0.0, 22.0 * m), hex(0x3a2a7a));
        }
    }
    for i in 0..48 {
        let (a0, a1) = (i as f32 * TAU / 48.0, (i + 1) as f32 * TAU / 48.0);
        draw_triangle(tc, ell(a0, 1.0, 1.0), ell(a1, 1.0, 1.0), hex(0x4a3896));
        draw_triangle(tc, ell(a0, 0.92, 0.84), ell(a1, 0.92, 0.84), hex(0x52409f));
    }
    for i in 0..34 {
        let a = 0.05 + (i as f32 + 0.5) / 34.0 * (std::f32::consts::PI - 0.1);
        let p = ell(a, 1.0, 1.0) + vec2(0.0, 22.0 * m);
        draw_arc(p.x, p.y, 16, 5.0 * m, 0.0, 1.2 * m, 180.0, fade(SV, 0.6)); // the lace hem
    }
    let rim: Vec<Vec2> = (0..=64).map(|i| ell(i as f32 * TAU / 64.0, 1.0, 1.0)).collect();
    jewel::silver_path(&rim, 1.6 * m, true);

    // the pantry: each food in a porcelain bowl on a lace runner; the chosen one lifts and shines
    let mut chosen_bowl = k.p(195.0, 600.0);
    let rows = pantry.len().div_ceil(3).max(1);
    let top = 586.0; // the bowls stand on the table top
    let rows = rows.min(1);
    for i in 0..rows * 3 {
        let c = x(83.0 + (i % 3) as f32 * 112.0);
        let floor = y(top + (i / 3) as f32 * 118.0);
        let Some(&(s, n)) = pantry.get(i) else {
            if pantry.is_empty() {
                bowl_back(vec2(c, floor - 30.0 * m), floor, m);
                bowl_front(vec2(c, floor - 30.0 * m), m);
            }
            if i == 1 && pantry.is_empty() {
                text_in(BODY, "no food yet", c, floor + 22.0 * m, 14.0 * m, LBL);
                blocked(Rect::new(c - 55.0 * m, floor - 100.0 * m, 110.0 * m, 130.0 * m), "food comes from harvesting a bloom ✨");
            }
            continue;
        };
        let on = i == pick.0;
        let b = vec2(c, floor - 30.0 * m - if on { 6.0 * m + 2.0 * m * (now * 2.5).sin() } else { 0.0 });
        if on {
            chosen_bowl = b;
            jw.glow(b, 90.0 * m, Color::new(1.0, 0.8, 0.92, 0.6));
        }
        bowl_back(b, floor, m);
        super::pot_sheet::draw_stage(art, Bud::Plant(s), Stage::Bloom, b + vec2(0.0, 12.0 * m), 74.0 * m);
        bowl_front(b, m);
        let badge = b + vec2(40.0, 16.0) * m; // how many, on the bowl's foot, clear of the food's face
        draw_circle(badge.x, badge.y, 10.0 * m, if on { BLUSH } else { INK });
        draw_circle_lines(badge.x, badge.y, 10.0 * m, 1.2 * m, SV);
        text_in(BODY, &format!("\u{d7}{n}"), badge.x, badge.y + 4.0 * m, 11.0 * m, if on { INK } else { SV });
        if save.want == Some(s) {
            // her wish: a little heart on its bowl
            let hp = b + vec2(-38.0, 16.0) * m;
            jw.glow(hp, 16.0 * m, fade(ROSE, 0.6));
            self::heart(hp, 8.0 * m, ROSE);
        }
        // no name labels: the ribbon names the chosen food
        if on {
            jewel::sparkle(b + vec2(-30.0, -48.0) * m, 9.0 * m * (0.7 + 0.3 * (now * 3.0).sin()), 0.0, WHITE);
        }
        if tapped(Rect::new(c - 55.0 * m, floor - 100.0 * m, 110.0 * m, 130.0 * m)) {
            on_card(pick, i);
        }
    }

    let feed = k.r(30.0, 754.0, 330.0, 60.0);
    match chosen {
        Some(s) => ribbon_btn(jw, feed, &format!("{} {}", if wished { "Give" } else { "Feed" }, s.name()), m, now),
        None => {
            ribbon(feed, "Feed", 22.0 * m, m);
            veil(feed, 0.55); // the ribbon at about 45%: nothing to feed yet
        }
    }
    if wished {
        let coin = vec2(feed.right() - 34.0 * m, feed.y - 4.0 * m); // the wish pays moves
        draw_circle(coin.x, coin.y, 17.0 * m, GOLD);
        draw_circle_lines(coin.x, coin.y, 17.0 * m, 1.5 * m, WHITE);
        text_in(BODY, &format!("+{WANT_MOVES}"), coin.x, coin.y + 4.0 * m, 12.0 * m, INK);
    }
    match chosen {
        Some(s) if tapped(feed) => {
            on_fed(pick);
            let before = save.garden.energy as usize;
            pick.1 = if wished {
                save.grant(s).map(|_| Said::Wish(s))
            } else if let Ate::Gift(seed) = save.feed(s) {
                Some(Said::Gift(seed))
            } else {
                None
            };
            if pick.1.is_some() {
                sfx::play("starter-gift");
                TICK.set(false); // in place of the button tick
            }
            let gift = matches!(pick.1, Some(Said::Gift(_)));
            FED.set(Some(Fed { at: get_time(), bowl: chosen_bowl, star: if gift { FULL as usize - 1 } else { before }, food: s, gift, wish: wished }));
            store.write(save);
        }
        Some(_) => {}
        None => {
            blocked(feed, "harvest a bloom first ✨");
        }
    }
    if let Some((f, t)) = fed {
        moment(jw, art, &k, f, t, star_heart_at(heart, f.star, m), gift, pick.1, now);
    }
    poke::at(me, her); // tap Bumbleina (#278)
    // a food tapped this visit and not yet fed is mid-edit
    (tapped(round_hit(back, 24.0 * m))).then(|| {
        pick.1 = None;
        Event::Back
    })
}

/// The feeding moment `t` seconds in, over everything. Her figure stays still (her motion is the animator's); the
/// magic moves: the spoonful, "mm!", its light to `star`, and on a full heart the parcel from `clasp` with `said`'s seed.
#[allow(clippy::too_many_arguments)]
fn moment(jw: &Jewels, art: [&Plants; 3], k: &Mock, f: Fed, t: f32, star: Vec2, clasp: Vec2, said: Option<Said>, now: f32) {
    let m = k.m;
    let mouth = her_face().unwrap_or(k.p(225.0, 136.0)) + vec2(0.0, 14.0 * m);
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
        jw.glow(p, 50.0 * m, Color::new(1.0, 0.85, 0.92, 0.7));
        super::pot_sheet::draw_stage(art, Bud::Plant(f.food), Stage::Bloom, p + vec2(0.0, 20.0 * m), (60.0 - 26.0 * u) * m);
    }
    if (TO_HER..1.8).contains(&t) {
        let u = (t - TO_HER) / (1.8 - TO_HER);
        jw.glow(mouth, (30.0 + 30.0 * u) * m, Color::new(1.0, 0.75, 0.85, 0.7 * (1.0 - u)));
        for j in 0..5 {
            let p = mouth + Vec2::from_angle(-TAU / 4.0 + (j as f32 - 2.0) * 0.45) * (16.0 + 46.0 * u) * m;
            heart(p, (5.0 + 2.0 * (j % 2) as f32) * m, fade(if j % 2 == 0 { ROSE } else { BLUSH }, 1.0 - u));
        }
        text_in(SCRIPT, "mm!", mouth.x + 40.0 * m, mouth.y - (20.0 + 16.0 * u) * m, 18.0 * m, fade(BLUSH, 1.0 - u * u));
    }
    // a wish pays moves, not energy, so its light stays with her
    if !f.wish && (SAVOUR..TO_STAR).contains(&t) {
        let u = ease((t - SAVOUR) / (TO_STAR - SAVOUR));
        let (from, side) = (mouth + vec2(0.0, 40.0 * m), vec2(60.0 * m, 0.0));
        for j in 1..8 {
            let q = arc(from, star, (u - j as f32 * 0.035).max(0.0), side);
            draw_circle(q.x, q.y, (5.0 - 0.5 * j as f32) * m, fade(BLUSH, 0.85 - 0.09 * j as f32));
        }
        let p = arc(from, star, u, side);
        jw.glow(p, 44.0 * m, fade(ROSE, 0.9));
        draw_circle(p.x, p.y, 5.0 * m, WHITE);
        jewel::sparkle(p, 17.0 * m, now * 90.0, WHITE);
    }
    if let (true, Some(Said::Gift(seed)), true) = (f.gift, said, t >= GIFT) {
        let u = ease(((t - GIFT) / 0.6).min(1.0));
        let c = clasp.lerp(k.p(195.0, 520.0), u);
        jw.glow(c, (60.0 + 30.0 * u) * m, Color::new(1.0, 0.85, 0.6, 0.5));
        for j in 0..8 {
            jewel::sparkle(c + Vec2::from_angle(j as f32 * TAU / 8.0 + now * 0.6) * 62.0 * m * u, 6.0 * m, 0.0, fade(hex(0xffe39a), u));
        }
        if u < 1.0 {
            let b = Rect::new(c.x - 26.0 * m, c.y - 22.0 * m, 52.0 * m, 44.0 * m); // the parcel she wrapped
            rrect_fill(b, 6.0 * m, |_| hex(0xfff6dc));
            draw_rectangle(c.x - 5.0 * m, b.y, 10.0 * m, b.h, ROSE);
            draw_rectangle(b.x, c.y - 5.0 * m, b.w, 10.0 * m, ROSE);
            draw_circle(c.x - 9.0 * m, b.y - 5.0 * m, 8.0 * m, ROSE);
            draw_circle(c.x + 9.0 * m, b.y - 5.0 * m, 8.0 * m, ROSE);
        } else {
            let name = format!("a {} {} seed", seed.rarity().name(), seed.name());
            let w = (text_w(BODY, &name, 13.0 * m) + 40.0 * m).max(220.0 * m); // a long name widens the card
            let card = Rect::new(c.x - w / 2.0, c.y - 52.0 * m, w, 104.0 * m);
            rrect_fill(card, 18.0 * m, |_| hex(0xfff6dc));
            outline(&rrect_points(card, 18.0 * m), 2.0 * m, GOLD);
            text_in(SCRIPT, "made with love", c.x, card.y + 17.0 * m, 13.0 * m, ROSE);
            super::pot_sheet::draw_stage(art, Bud::Plant(seed), Stage::Bloom, vec2(c.x, c.y + 28.0 * m), 50.0 * m);
            text_in(BODY, &name, c.x, card.bottom() - 14.0 * m, 13.0 * m, INK);
        }
    }
    if f.wish && (SAVOUR..DONE).contains(&t) {
        let u = (t - SAVOUR) / (DONE - SAVOUR);
        let p = mouth + vec2(-60.0, -40.0 - 70.0 * u) * m;
        draw_circle(p.x, p.y, 18.0 * m, fade(GOLD, 1.0 - u));
        draw_circle_lines(p.x, p.y, 18.0 * m, 1.5 * m, fade(WHITE, 1.0 - u));
        text_in(BODY, &format!("+{WANT_MOVES}"), p.x, p.y + 4.0 * m, 13.0 * m, fade(INK, 1.0 - u));
    }
}

/// A little heart: two circles and a point.
fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.5, c.y, r * 0.6, col);
    draw_circle(c.x + r * 0.5, c.y, r * 0.6, col);
    draw_triangle(vec2(c.x - r * 1.05, c.y + r * 0.2), vec2(c.x + r * 1.05, c.y + r * 0.2), vec2(c.x, c.y + r * 1.25), col);
}

/// A bowl's shadow on the runner at `floor` and its far rim, centred on `b`: drawn before the food sitting in it.
fn bowl_back(b: Vec2, floor: f32, m: f32) {
    draw_ellipse(b.x, floor - 4.0 * m, 34.0 * m, 5.0 * m, 0.0, fade(BLACK, 0.25));
    draw_ellipse(b.x, b.y, 46.0 * m, 10.0 * m, 0.0, hex(0xb9b0e0));
}

/// A bowl's porcelain front over its food: a half-ellipse with a white rim, a gold band and the royal star crest,
/// the one fancy thing she brought from the castle.
fn bowl_front(b: Vec2, m: f32) {
    let half = |w: f32, h: f32, from: usize, to: usize| -> Vec<Vec2> { (from..=to).map(|j| b + Vec2::from_angle(j as f32 / 24.0 * std::f32::consts::PI) * vec2(w, h) * m).collect() };
    for w in half(46.0, 28.0, 0, 24).windows(2) {
        draw_triangle(b, w[0], w[1], hex(0xf4f1ff));
    }
    draw_line(b.x - 46.0 * m, b.y, b.x + 46.0 * m, b.y, 2.0 * m, WHITE);
    for w in half(41.0, 15.0, 2, 22).windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, GOLD);
    }
    let crest = b + vec2(0.0, 15.0 * m);
    draw_circle(crest.x, crest.y, 4.0 * m, hex(0xfff6dc));
    jewel::sparkle(crest, 6.0 * m, 0.0, GOLD);
}

/// `ribbon`'s notched banner over `r` in the sheet's own colour at `a`: the ribbon fades without a dark box.
fn veil(r: Rect, a: f32) {
    let (n, y, col) = (r.w * 0.07, r.center().y, Color::new(0.118, 0.078, 0.282, a));
    draw_triangle(vec2(r.x, r.y), vec2(r.right(), r.y), vec2(r.right() - n, y), col);
    draw_triangle(vec2(r.x, r.y), vec2(r.right() - n, y), vec2(r.x + n, y), col);
    draw_triangle(vec2(r.x + n, y), vec2(r.right() - n, y), vec2(r.right(), r.bottom()), col);
    draw_triangle(vec2(r.x + n, y), vec2(r.right(), r.bottom()), vec2(r.x, r.bottom()), col);
}

/// A card tap: pick it, drop the last answer, and mark the visit mid-edit.
pub fn on_card(pick: &mut (usize, Option<Said>, bool), i: usize) {
    *pick = (i, None, true);
}

/// The Feed press used the pick, so nothing is mid-edit.
pub fn on_fed(pick: &mut (usize, Option<Said>, bool)) {
    pick.2 = false;
}

/// A food tapped this visit and not yet fed is mid-edit; `here` is whether the sheet is the screen now.
pub fn mid_edit(pick: &(usize, Option<Said>, bool), here: bool) -> bool {
    pick.2 && here
}

/// The pantry bowls to show: the wished-for food first, then the rest in order, at most six.
fn shown(mut pantry: Vec<(Species, usize)>, want: Option<Species>) -> Vec<(Species, usize)> {
    if let Some(at) = pantry.iter().position(|p| Some(p.0) == want) {
        let w = pantry.remove(at);
        pantry.insert(0, w);
    }
    pantry.truncate(6);
    pantry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::{next, Event, Screen};

    #[test]
    fn a_food_is_mid_edit_only_on_the_visit_it_was_tapped() {
        let mut pick = (0, None, false);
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
        let f = Fed { at: 0.0, bowl: Vec2::ZERO, star: 3, food: Species::ALL[0], gift: false, wish: false };
        assert_eq!(stars(Some((f, 1.0)), 4).0, 3);
        assert_eq!(stars(Some((f, 2.0)), 4).0, 4);
        assert!(stars(Some((f, 2.0)), 4).1(3) > 0.0 && stars(Some((f, 2.0)), 4).1(2) == 0.0);
        let g = Fed { gift: true, star: 9, ..f };
        assert_eq!([1.0, 2.2, 3.0].map(|t| stars(Some((g, t)), 0).0), [9, 10, 0]);
        let w = Fed { wish: true, ..f };
        assert_eq!(stars(Some((w, 1.0)), 4).0, 4); // a wish lights nothing
    }

    #[test]
    fn the_wished_food_is_shown_even_as_the_eighth_kind() {
        let p: Vec<_> = Species::ALL.into_iter().take(8).map(|s| (s, 1)).collect();
        let want = p[7].0;
        let out = shown(p, Some(want));
        assert_eq!(out.len(), 6);
        assert_eq!(out[0].0, want);
    }
}
