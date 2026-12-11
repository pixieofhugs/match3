//! "Feed": a bottom sheet over Bumbleina with harvested food and her energy pearls. Tap a food, then Feed: each food
//! lights one pearl, and a full meter brings a surprise seed and starts again. The sheet stays open to feed more.
//! Her wish (#14) shows under her note; picking the food she wished for turns Feed into Give, which grants it.
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::energy::{Fed as Ate, FULL};
use coven_meta::garden::{Bud, Species};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::want::WANT_MOVES;
use coven_meta::Save;

/// The feeding moment in flight: when it started, where the bowl was, which pearl it lights, the food, and what came of it.
#[derive(Clone, Copy)]
struct Fed {
    at: f64,
    bowl: Vec2,
    pearl: usize,
    food: Species,
    gift: bool,
    wish: bool,
}
thread_local! {
    static FED: std::cell::Cell<Option<Fed>> = const { std::cell::Cell::new(None) };
}
// the moment's beats, in seconds: the spoonful flies to her, she savours it, its light flies to the pearl, the gift
const TO_HER: f32 = 0.7;
const SAVOUR: f32 = 1.2;
const TO_PEARL: f32 = 1.9;
const GIFT: f32 = 2.6;
const DONE: f32 = 4.5;

/// What the last tap on Feed got back.
#[derive(Clone, Copy)]
pub enum Said {
    Gift(Species),
    Wish(Species),
}

/// The energy explainer popover shared by Main and Feed; `button` adds the "Feed" action (Main only).
pub fn energy_popover(garden: &coven_meta::garden::Garden, at: Vec2, button: bool) {
    let full = FULL;
    let fed = if garden.food.is_empty() { "harvest a bloom first".to_string() } else { format!("{} food held", garden.food.len()) };
    let lines = ["her energy".to_string(), "feed her harvested food to fill a pearl; a full row brings a gift".to_string(), format!("{}/{full} pearls \u{b7} {fed}", garden.energy)];
    popover(at, &lines, (button && !garden.food.is_empty()).then_some(("Feed", Event::OpenFeed)));
}

/// `pick` is (the food card chosen, what the last give got back, tapped this visit), kept by the caller.
#[allow(clippy::too_many_arguments)]
pub fn draw(pick: &mut (usize, Option<Said>, bool), save: &mut Save, store: &Store, me: &Bumbleina, lines: &Lines, jw: &Jewels, bee: &bumbleina::Rig, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    // shortcut: only the first six kinds of food get a card; add paging when players hold more kinds than that.
    let pantry = shown(save.garden.pantry(), save.want);
    pick.0 = pick.0.min(pantry.len().saturating_sub(1));
    let chosen = pantry.get(pick.0).map(|p| p.0);

    // Bumbleina in her chapel mirror, saying one thing in her cloud; her wish hangs below it as a little tag
    jw.glow(k.p(195.0, 190.0), 150.0 * m, Color::new(0.79, 0.72, 1.0, 0.3));
    super::focus_run::mirror(jw, bee, &k, now, k.r(150.0, 60.0, 150.0, 262.0));
    let wished = chosen.is_some() && chosen == save.want;
    // desktop testing (with SIGILS_BANK): SIGILS_FED_T=s pins the feeding moment's clock, to shoot each beat
    let pin = std::env::var("SIGILS_FED_T").ok().filter(|_| crate::store::test_bank().is_some()).and_then(|v| v.parse::<f32>().ok());
    let fed = FED.get().map(|f| (f, pin.unwrap_or((get_time() - f.at) as f32))).filter(|f| f.1 < DONE + 0.5);
    let said = match (pick.1, chosen) {
        (Some(Said::Gift(_)), _) => vec!["I made you".to_string(), "something!".to_string()],
        (Some(Said::Wish(s)), _) => {
            let mut l = super::journal::wrap(SCRIPT, &me.fill(&lines.granted(s)), 14.0 * m, 112.0 * m);
            l.push(format!("+{WANT_MOVES} moves"));
            l
        }
        (None, Some(_)) if fed.is_some_and(|f| f.1 < DONE) => {
            // she's learning to look after herself: every meal she grew is a small win, so she says so
            let said = ["mm! I grew this|all by myself!", "I made dinner!|look at me!", "home never|tasted this good"];
            said[fed.map_or(0, |f| (f.0.at as usize) % 3)].split('|').map(str::to_string).collect()
        }
        (None, Some(s)) if wished => vec!["my wish! is that".to_string(), format!("{}?", s.name())],
        (None, Some(s)) => vec!["ooh, is that".to_string(), format!("{}?", s.name())],
        (None, None) => vec!["nothing to eat".to_string(), "yet. let's grow!".to_string()],
    };
    let words: Vec<&str> = said.iter().map(String::as_str).collect();
    let bubble = k.r(6.0, 96.0, 140.0, 46.0 + 19.0 * said.len() as f32);
    if !bubble_up() {
        cloud(&k, bubble, &words, bubble.y + 14.0 * m, her_face().unwrap_or(k.p(225.0, 130.0)), now);
    }
    if let Some(w) = save.want.filter(|_| pick.1.is_none()) {
        // the wish tag: a little heart-shaped card on a dotted string, under her cloud
        let top = vec2(x(76.0), bubble.bottom() + 2.0 * m);
        let tag = Rect::new(x(22.0), top.y + 18.0 * m, 108.0 * m, 42.0 * m);
        dotted(&[top, vec2(top.x, tag.y)], 4.0 * m, 0.8 * m, fade(SV, 0.6));
        rrect_fill(tag, 10.0 * m, |_| hex(0x2a1d5e));
        outline(&rrect_points(tag, 10.0 * m), 1.5 * m, fade(BLUSH, 0.9));
        text_in(BODY, "she's wishing for", tag.center().x, tag.y + 16.0 * m, 11.0 * m, LBL);
        text_in(SCRIPT, w.name(), tag.center().x, tag.y + 34.0 * m, 15.0 * m, BLUSH);
        jewel::sparkle(vec2(tag.right() - 4.0 * m, tag.y + 3.0 * m), 9.0 * m, 0.0, BLUSH);
    }
    twinkle(jw, k.p(334.0, 110.0), 24.0 * m, now, 0.0);

    sheet(&k, 324.0);
    twinkle(jw, k.p(354.0, 324.0), 24.0 * m, now, 0.7);
    heading("Feed", k.p(20.0, 378.0), 24.0 * m, 0.0);
    let close = k.p(346.0, 370.0);
    icon_btn(close, 24.0 * m, m);
    glyph(Glyph::Close, close, 20.0 * m, SV);

    // her energy: how full and bright she feels. Three looks to choose from (SIGILS_ENERGY=star|heart|stars)
    let energy = save.garden.energy;
    let kind = std::env::var("SIGILS_ENERGY").ok().filter(|_| crate::store::test_bank().is_some()).unwrap_or_default();
    let kind = match kind.as_str() { "star" => 0, "heart" => 1, _ => 2 }; // Molly picked the heart of stars (2026-12-10)
    let mc = k.p(78.0, 434.0);
    let lit = |i: usize| match fed {
        Some((f, t)) if f.gift => t < GIFT,
        Some((f, t)) if i == f.pearl => t >= TO_PEARL,
        _ => (i as u32) < energy,
    };
    let pop = |i: usize| fed.filter(|(f, t)| (i == f.pearl && !f.gift) || (f.gift && *t >= TO_PEARL)).map_or(0.0, |(f, t)| {
        let start = if f.gift { TO_PEARL + 0.05 * i as f32 } else { TO_PEARL };
        let u = ((t - start) / 0.45).clamp(0.0, 1.0);
        if u > 0.0 && u < 1.0 { (u * std::f32::consts::PI).sin() } else { 0.0 }
    });
    meter(jw, kind, mc, m, &lit, &pop, now);
    let pearl_at = |i: usize| meter_at(kind, mc, i, m, (0..FULL as usize).filter(|&j| lit(j)).count());
    let left = FULL - energy;
    let (l1, l2) = if fed.is_some_and(|(f, t)| f.gift && t < DONE) {
        ("a gift!".to_string(), "she made you something".to_string())
    } else {
        (format!("{left} more meal{}", if left == 1 { "" } else { "s" }), "until she makes you a gift".to_string())
    };
    text_a(SCRIPT, &l1, x(138.0), y(432.0), 18.0 * m, BLUSH, 0.0);
    text_a(BODY, &l2, x(138.0), y(452.0), 12.0 * m, LBL, 0.0);
    let gift = k.p(344.0, 434.0);
    jw.glow(gift, (30.0 + 4.0 * (now * 2.0).sin()) * m, fade(GEMS[0], 0.4));
    icons::sigil_icon(jw, Icon::Gift, gift, 34.0 * m);
    if tapped(k.r(14.0, 404.0, 370.0, 60.0)) {
        energy_popover(&save.garden, vec2(x(195.0), y(448.0)), false);
    }

    // the pantry: each food in a porcelain bowl on a lace runner; the chosen one lifts and shines
    let mut chosen_bowl = k.p(195.0, 600.0);
    let rows = pantry.len().div_ceil(3).max(1);
    let top = if rows == 1 { 626.0 } else { 552.0 }; // one row sits low, near the ribbon; two fill the sheet
    for row in 0..rows {
        let ry = top + row as f32 * 118.0;
        let (r0, r1) = (k.p(16.0, ry), k.p(374.0, ry));
        jewel::silver_line(r0, r1, 2.0 * m);
        for i in 0..30 {
            let lx = r0.x + (i as f32 + 0.5) * (r1.x - r0.x) / 30.0;
            draw_arc(lx, r0.y + 1.0 * m, 16, 6.0 * m, 0.0, 1.0 * m, 180.0, fade(SV, 0.35));
        }
    }
    for i in 0..rows * 3 {
        let c = k.p(73.0 + (i % 3) as f32 * 122.0, 0.0).x;
        let floor = y(top + (i / 3) as f32 * 118.0);
        let Some(&(s, n)) = pantry.get(i) else {
            if i == 1 && pantry.is_empty() {
                text_in(BODY, "no food yet", c, floor - 30.0 * m, 13.0 * m, fade(LBL, 0.7));
                blocked(Rect::new(c - 55.0 * m, floor - 90.0 * m, 110.0 * m, 100.0 * m), "food comes from harvesting a bloom ✨");
            }
            continue;
        };
        let on = i == pick.0;
        if on {
            chosen_bowl = vec2(c, floor - 30.0 * m);
        }
        let lift = if on { 6.0 * m + 2.0 * m * (now * 2.5).sin() } else { 0.0 };
        let bowl = vec2(c, floor - 30.0 * m - lift);
        if on {
            jw.glow(bowl, 90.0 * m, Color::new(1.0, 0.8, 0.92, 0.6));
        }
        draw_ellipse(c, floor - 4.0 * m, 34.0 * m, 5.0 * m, 0.0, fade(BLACK, 0.25)); // its shadow on the runner
        draw_ellipse(bowl.x, bowl.y, 46.0 * m, 10.0 * m, 0.0, hex(0xb9b0e0)); // the bowl's far rim
        super::pot_sheet::draw_stage(art, Bud::Plant(s), Stage::Bloom, vec2(bowl.x, bowl.y + 12.0 * m), 74.0 * m);
        // the bowl's front: a half-ellipse of porcelain with a gold band
        let front: Vec<Vec2> = (0..=24).map(|j| bowl + Vec2::from_angle(j as f32 / 24.0 * std::f32::consts::PI) * vec2(46.0, 28.0) * m).collect();
        for w in front.windows(2) {
            draw_triangle(bowl, w[0], w[1], hex(0xf4f1ff));
        }
        draw_line(bowl.x - 46.0 * m, bowl.y, bowl.x + 46.0 * m, bowl.y, 2.0 * m, WHITE);
        let band: Vec<Vec2> = (2..=22).map(|j| bowl + Vec2::from_angle(j as f32 / 24.0 * std::f32::consts::PI) * vec2(41.0, 15.0) * m).collect();
        for w in band.windows(2) {
            draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.6 * m, hex(0xf2c96b));
        }
        let badge = bowl + vec2(40.0, 16.0) * m; // how many, on the bowl's foot, clear of the food's face
        draw_circle(badge.x, badge.y, 10.0 * m, if on { BLUSH } else { hex(0x2a1d5e) });
        draw_circle_lines(badge.x, badge.y, 10.0 * m, 1.2 * m, SV);
        text_in(BODY, &format!("\u{d7}{n}"), badge.x, badge.y + 4.0 * m, 11.0 * m, if on { hex(0x2a1a5a) } else { SV });
        text_in(BODY, s.name(), c, floor + 22.0 * m, 14.0 * m, if on { WHITE } else { LBL });
        if on {
            jewel::sparkle(bowl + vec2(-30.0, -48.0) * m, 9.0 * m * (0.7 + 0.3 * (now * 3.0).sin()), 0.0, WHITE);
        }
        if tapped(Rect::new(c - 55.0 * m, floor - 100.0 * m, 110.0 * m, 130.0 * m)) {
            *pick = (i, None, true);
        }
    }
    let ly = top + (rows - 1) as f32 * 118.0 + 50.0;
    text_in(BODY, "every food lights one star", x(195.0), y(ly), 12.0 * m, fade(LBL, 0.75));

    let feed = k.r(30.0, 754.0, 330.0, 60.0);
    let label = match chosen {
        Some(s) if wished => format!("Give {}", s.name()),
        Some(s) => format!("Feed {}", s.name()),
        None => "Feed".to_string(),
    };
    jw.glow(feed.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, if chosen.is_some() { 0.25 } else { 0.0 }));
    ribbon(feed, &label, 22.0 * m, m);
    if wished {
        let tag = vec2(feed.right() - 34.0 * m, feed.y - 4.0 * m);
        draw_circle(tag.x, tag.y, 17.0 * m, hex(0xf2c96b));
        draw_circle_lines(tag.x, tag.y, 17.0 * m, 1.5 * m, WHITE);
        text_in(BODY, &format!("+{WANT_MOVES}"), tag.x, tag.y + 4.0 * m, 12.0 * m, hex(0x2a1a5a)); // the wish pays moves
    }
    match chosen {
        Some(s) if tapped(feed) => {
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
            }
            let gift = matches!(pick.1, Some(Said::Gift(_)));
            FED.set(Some(Fed { at: get_time(), bowl: chosen_bowl, pearl: if gift { FULL as usize - 1 } else { before }, food: s, gift, wish: wished }));
            store.write(save);
        }
        Some(_) => {}
        None => {
            dim(feed, m);
            blocked(feed, "harvest a bloom first ✨");
        }
    }
    if let Some((f, t)) = fed {
        moment(jw, art, &k, f, t, pearl_at(f.pearl), gift, pick.1, now);
    }
    let her = k.r(135.0, 146.0, 120.0, 178.0); // above the sheet
    poke::at(me, her); // tap Bumbleina (#278)
    // a food tapped this visit and not yet fed is mid-edit
    (tapped(round_hit(close, 24.0 * m)) || outside_tap(&k, 324.0, pick.2 && pick.1.is_none(), her)).then(|| {
        pick.1 = None;
        Event::Back
    })
}

/// The feeding moment, drawn over everything. Her body stays still (the animator agent owns her motion); the magic moves.
#[allow(clippy::too_many_arguments)]
fn moment(jw: &Jewels, art: [&Plants; 3], k: &Mock, f: Fed, t: f32, pearl: Vec2, clasp: Vec2, said: Option<Said>, now: f32) {
    let m = k.m;
    let mouth = her_face().map_or(k.p(225.0, 150.0), |p| p + vec2(0.0, 14.0 * m));
    let ease = |u: f32| u * u * (3.0 - 2.0 * u);
    // 1. a spoonful of the food floats up from its bowl to her, on an arc, trailing sparkles
    if t < TO_HER {
        let u = ease(t / TO_HER);
        let p = f.bowl.lerp(mouth, u) - vec2(0.0, 90.0 * m * (u * (1.0 - u)) * 4.0);
        for j in 1..6 {
            let q = f.bowl.lerp(mouth, (u - j as f32 * 0.04).max(0.0)) - vec2(0.0, 90.0 * m * 4.0 * (u - j as f32 * 0.04).max(0.0) * (1.0 - (u - j as f32 * 0.04).max(0.0)));
            jewel::sparkle(q, (7.0 - j as f32) * m, 0.0, fade(WHITE, 0.8 - 0.13 * j as f32));
        }
        jw.glow(p, 50.0 * m, Color::new(1.0, 0.85, 0.92, 0.7));
        super::pot_sheet::draw_stage(art, Bud::Plant(f.food), Stage::Bloom, p + vec2(0.0, 20.0 * m), (60.0 - 26.0 * u) * m);
    }
    // 2. she savours it: a soft warm bloom at her mouth and little hearts drifting up
    if (TO_HER..SAVOUR + 0.6).contains(&t) {
        let u = (t - TO_HER) / (SAVOUR + 0.6 - TO_HER);
        jw.glow(mouth, (30.0 + 30.0 * u) * m, Color::new(1.0, 0.75, 0.85, 0.7 * (1.0 - u)));
        for j in 0..5 {
            let a = -TAU / 4.0 + (j as f32 - 2.0) * 0.45;
            let p = mouth + Vec2::from_angle(a) * (16.0 + 46.0 * u) * m;
            heart(p, (5.0 + 2.0 * (j % 2) as f32) * m, fade(if j % 2 == 0 { ROSE } else { BLUSH }, 1.0 - u));
        }
        text_in(SCRIPT, "mm!", mouth.x + 40.0 * m, mouth.y - 20.0 * m - 16.0 * u * m, 18.0 * m, fade(BLUSH, 1.0 - u * u));
    }
    // 3. the meal's light leaves her heart and flies down to its pearl on the necklace
    if (SAVOUR..TO_PEARL).contains(&t) {
        let u = ease((t - SAVOUR) / (TO_PEARL - SAVOUR));
        let from = mouth + vec2(0.0, 40.0 * m);
        let p = from.lerp(pearl, u) + vec2(60.0 * m * (u * (1.0 - u)) * 4.0, 0.0);
        jw.glow(p, 44.0 * m, fade(ROSE, 0.9));
        draw_circle(p.x, p.y, 5.0 * m, WHITE);
        jewel::sparkle(p, 17.0 * m, now * 90.0, WHITE);
        for j in 1..8 {
            let v = (u - j as f32 * 0.035).max(0.0);
            let q = from.lerp(pearl, v) + vec2(60.0 * m * v * (1.0 - v) * 4.0, 0.0);
            draw_circle(q.x, q.y, (5.0 - 0.5 * j as f32) * m, fade(BLUSH, 0.85 - 0.09 * j as f32));
        }
    }
    // 4. a full necklace: a parcel she made rises from the clasp and opens on the seed
    if let (true, Some(Said::Gift(seed))) = (f.gift, said) {
        if t >= GIFT {
            let u = ease(((t - GIFT) / 0.6).min(1.0));
            let c = clasp.lerp(k.p(195.0, 520.0), u);
            jw.glow(c, (60.0 + 30.0 * u) * m, Color::new(1.0, 0.85, 0.6, 0.5));
            for j in 0..8 {
                let a = j as f32 * TAU / 8.0 + now * 0.6;
                jewel::sparkle(c + Vec2::from_angle(a) * 62.0 * m * u, 6.0 * m, 0.0, fade(hex(0xffe39a), u));
            }
            let name = format!("a {} {} seed", seed.rarity().name(), seed.name());
            let w = (text_w(BODY, &name, 13.0 * m) + 40.0 * m).max(220.0 * m); // long names widen the card
            let card = Rect::new(c.x - w / 2.0, c.y - 52.0 * m, w, 104.0 * m);
            if u >= 1.0 {
                rrect_fill(card, 18.0 * m, |_| hex(0xfff6dc));
                outline(&rrect_points(card, 18.0 * m), 2.0 * m, hex(0xf2c96b));
                super::pot_sheet::draw_stage(art, Bud::Plant(seed), Stage::Bloom, vec2(c.x, c.y + 28.0 * m), 50.0 * m); // what the seed will grow into
                text_in(BODY, &name, c.x, card.bottom() - 14.0 * m, 13.0 * m, hex(0x2a1a5a));
                text_in(SCRIPT, "made with love", c.x, card.y + 17.0 * m, 13.0 * m, ROSE);
            } else {
                // the wrapped parcel: cream box, rose ribbon, a bow
                let b = Rect::new(c.x - 26.0 * m, c.y - 22.0 * m, 52.0 * m, 44.0 * m);
                rrect_fill(b, 6.0 * m, |_| hex(0xfff6dc));
                draw_rectangle(c.x - 5.0 * m, b.y, 10.0 * m, b.h, ROSE);
                draw_rectangle(b.x, c.y - 5.0 * m, b.w, 10.0 * m, ROSE);
                draw_circle(c.x - 9.0 * m, b.y - 5.0 * m, 8.0 * m, ROSE);
                draw_circle(c.x + 9.0 * m, b.y - 5.0 * m, 8.0 * m, ROSE);
            }
        }
    }
    // a granted wish: a gold coin of moves rises from her and fades
    if f.wish && (SAVOUR..DONE).contains(&t) {
        let u = (t - SAVOUR) / (DONE - SAVOUR);
        let p = mouth + vec2(-60.0 * m, -40.0 * m - 70.0 * m * u);
        draw_circle(p.x, p.y, 18.0 * m, fade(hex(0xf2c96b), 1.0 - u));
        draw_circle_lines(p.x, p.y, 18.0 * m, 1.5 * m, fade(WHITE, 1.0 - u));
        text_in(BODY, &format!("+{WANT_MOVES}"), p.x, p.y + 4.0 * m, 13.0 * m, fade(hex(0x2a1a5a), 1.0 - u));
    }
}

/// Point `i` of a heart `w` wide centred on `c`, going round from the dip at the top (0..1 of the way).
fn heart_pt(c: Vec2, w: f32, u: f32) -> Vec2 {
    let t = u * TAU;
    let (x, y) = (16.0 * t.sin().powi(3), 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
    c + vec2(x, -y - 2.0) * (w / 34.0)
}

/// Star `i` of the heart constellation, placed by hand: from the dip, round the right lobe, the tip, the left lobe.
pub(crate) fn star_heart(c: Vec2, i: usize, m: f32) -> Vec2 {
    const AT: [(f32, f32); 10] = [(0.0, -14.0), (14.0, -29.0), (31.0, -25.0), (37.0, -7.0), (22.0, 13.0), (0.0, 32.0), (-22.0, 13.0), (-37.0, -7.0), (-31.0, -25.0), (-14.0, -29.0)];
    let (x, y) = AT[i % 10];
    c + vec2(x, y) * m
}

/// Her energy meter, in one of three looks: 0 her star (ten facets light), 1 a heart locket that fills with rosy
/// starlight, 2 a heart of ten stars, a little constellation. `lit` and `pop` are per tenth.
pub(crate) fn meter(jw: &Jewels, kind: u8, c: Vec2, m: f32, lit: &dyn Fn(usize) -> bool, pop: &dyn Fn(usize) -> f32, now: f32) {
    let n = FULL as usize;
    let count = (0..n).filter(|&i| lit(i)).count();
    match kind {
        0 => {
            // her star: five points, each split in two facets, lit one by one round from the top
            let (ro, ri) = (32.0 * m, 14.0 * m);
            let v: Vec<Vec2> = (0..10).map(|j| c + Vec2::from_angle(-TAU / 4.0 + j as f32 * TAU / 10.0) * if j % 2 == 0 { ro } else { ri }).collect();
            jw.glow(c, (40.0 + 30.0 * count as f32 / n as f32) * m, Color::new(1.0, 0.75, 0.85, 0.15 + 0.5 * count as f32 / n as f32));
            for i in 0..n {
                let (a, b) = (v[i], v[(i + 1) % 10]);
                let p = pop(i);
                let col = if lit(i) { if i % 2 == 0 { hex(0xffd6e6) } else { hex(0xf59ac0) } } else if i % 2 == 0 { hex(0x2e2366) } else { hex(0x241b52) };
                draw_triangle(c, a, b, mix(col, WHITE, p * 0.7));
            }
            super::outline(&v, 1.6 * m, fade(SV, 0.95));
            if (0..n).any(|i| pop(i) > 0.0) {
                let p = (0..n).map(pop).fold(0.0f32, f32::max);
                draw_circle_lines(c.x, c.y, (ro + 14.0 * p) * m / m, 1.5 * m, fade(WHITE, 0.7 * (1.0 - p * 0.5)));
            }
            jewel::sparkle(c + vec2(18.0, -22.0) * m, 7.0 * m * (0.7 + 0.3 * (now * 2.5).sin()), 0.0, fade(WHITE, 0.4 + 0.6 * count as f32 / n as f32));
        }
        1 => {
            // a heart locket: rosy starlight fills it from the bottom, a tenth a meal, with a wave and motes
            let w = 64.0 * m;
            let pts: Vec<Vec2> = (0..64).map(|j| heart_pt(c, w, j as f32 / 64.0)).collect();
            let (top, bot) = pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
            let f = count as f32 / n as f32;
            let p = (0..n).map(pop).fold(0.0f32, f32::max);
            jw.glow(c, (44.0 + 20.0 * f + 16.0 * p) * m, Color::new(1.0, 0.6, 0.78, 0.15 + 0.4 * f));
            let span = |y: f32| {
                let mut xs: Vec<f32> = Vec::new();
                for j in 0..pts.len() {
                    let (a, b) = (pts[j], pts[(j + 1) % pts.len()]);
                    if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                        xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
                    }
                }
                xs.sort_by(|a, b| a.total_cmp(b));
                xs
            };
            let level = bot - (bot - top) * f;
            let mut y = top;
            while y < bot {
                let xs = span(y);
                let wave = 1.5 * m * (now * 3.0 + y * 0.0).sin();
                for pair in xs.chunks(2) {
                    if let [x0, x1] = pair {
                        let col = if y > level + wave { mix(hex(0xf07fae), hex(0xffd0e3), ((bot - y) / (bot - top)).clamp(0.0, 1.0) * 0.6) } else { hex(0x241a55) };
                        draw_line(*x0, y, *x1, y, 1.2 * m, mix(col, WHITE, if y > level { p * 0.3 } else { 0.0 }));
                    }
                }
                y += 1.0 * m;
            }
            if f > 0.0 && f < 1.0 {
                if let [x0, x1, ..] = span(level)[..] {
                    draw_line(x0 + 2.0 * m, level, x1 - 2.0 * m, level, 1.5 * m, fade(WHITE, 0.8)); // the shimmering surface
                }
            }
            for j in 0..5 {
                let u = ((now * 0.3 + j as f32 * 0.2) % 1.0) * f;
                let q = vec2(c.x + (j as f32 - 2.0) * 7.0 * m, bot - (bot - top) * u - 4.0 * m);
                draw_circle(q.x, q.y, 1.4 * m, fade(WHITE, 0.6 * (1.0 - u))); // rising motes
            }
            super::outline(&pts, 2.4 * m, SV);
            draw_circle(c.x - 12.0 * m, top + 10.0 * m, 3.0 * m, fade(WHITE, 0.6)); // the glass's shine
        }
        _ => {
            // a heart of ten stars: a little constellation of her, lit one by one
            let at = |i: usize| star_heart(c, i, m);
            for i in 0..n {
                let (a, b) = (at(i), at((i + 1) % n));
                if lit(i) && lit((i + 1) % n) {
                    draw_line(a.x, a.y, b.x, b.y, 1.4 * m, fade(hex(0xffd6e6), 0.85));
                } else {
                    dotted(&[a, b], 4.0 * m, 0.7 * m, fade(SV, 0.35));
                }
            }
            for i in 0..n {
                let (p, on, pp) = (at(i), lit(i), pop(i));
                if on {
                    jw.glow(p, (16.0 + 14.0 * pp) * m, fade(ROSE, 0.7));
                    jewel::sparkle(p, (9.0 + 5.0 * pp) * m * (0.85 + 0.15 * (now * 2.0 + i as f32).sin()), 0.0, mix(hex(0xffd6e6), WHITE, pp));
                } else {
                    draw_circle(p.x, p.y, 2.6 * m, hex(0x3a2f78));
                    draw_circle_lines(p.x, p.y, 2.6 * m, 0.8 * m, fade(SV, 0.5));
                }
            }
        }
    }
}

/// Where the meal's light lands for tenth `i`: a facet's middle, the locket's surface, or that star.
fn meter_at(kind: u8, c: Vec2, i: usize, m: f32, count: usize) -> Vec2 {
    match kind {
        0 => {
            let a = -TAU / 4.0 + (i as f32 + 0.5) * TAU / 10.0;
            c + Vec2::from_angle(a) * 16.0 * m
        }
        1 => c + vec2(0.0, 20.0 * m - 40.0 * m * (count as f32 / FULL as f32)),
        _ => star_heart(c, i, m),
    }
}

/// A little heart: two circles and a point.
fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.5, c.y, r * 0.6, col);
    draw_circle(c.x + r * 0.5, c.y, r * 0.6, col);
    draw_triangle(vec2(c.x - r * 1.05, c.y + r * 0.2), vec2(c.x + r * 1.05, c.y + r * 0.2), vec2(c.x, c.y + r * 1.25), col);
}

/// The pantry cards to show: the wished-for food first, then the rest in order, at most six.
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

    #[test]
    fn the_wished_food_is_shown_even_as_the_eighth_kind() {
        let p: Vec<_> = Species::ALL.into_iter().take(8).map(|s| (s, 1)).collect();
        let want = p[7].0;
        let out = shown(p, Some(want));
        assert_eq!(out.len(), 6);
        assert_eq!(out[0].0, want);
    }
}
