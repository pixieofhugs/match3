//! "Feed": a bottom sheet over Bumbleina with harvested food and her energy pearls. Tap a food, then Feed: each food
//! lights one pearl, and a full meter brings a surprise seed and starts again. The sheet stays open to feed more.
//! Her wish (#14) shows under her note; picking the food she wished for turns Feed into Give, which grants it.
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::energy::{Fed, FULL};
use coven_meta::garden::{Bud, Species};
use coven_meta::copy::Bumbleina;
use coven_meta::journal::Lines;
use coven_meta::want::WANT_MOVES;
use coven_meta::Save;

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
    let said = match (pick.1, chosen) {
        (Some(Said::Gift(s)), _) => vec!["a gift for you!".to_string(), format!("a {} {} seed", s.rarity().name(), s.name())],
        (Some(Said::Wish(s)), _) => {
            let mut l = super::journal::wrap(SCRIPT, &me.fill(&lines.granted(s)), 14.0 * m, 112.0 * m);
            l.push(format!("+{WANT_MOVES} moves"));
            l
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

    // her energy as the pearl necklace from Main, with the surprise gift tied at the clasp
    let energy = save.garden.energy;
    let (n0, n1) = (k.p(46.0, 426.0), k.p(312.0, 426.0));
    icons::sigil_icon(jw, Icon::Energy, k.p(28.0, 426.0), 26.0 * m);
    let np = |u: f32| n0.lerp(n1, u) + vec2(0.0, 12.0 * m * 4.0 * u * (1.0 - u));
    for j in 0..30 {
        let (a, b) = (np(j as f32 / 30.0), np((j + 1) as f32 / 30.0));
        draw_line(a.x, a.y, b.x, b.y, 1.2 * m, fade(SV, 0.6));
    }
    for i in 0..FULL {
        let p = np((i as f32 + 0.5) / FULL as f32);
        let on = i < energy;
        if on {
            jw.glow(p, 15.0 * m, fade(ROSE, 0.5));
        }
        draw_circle(p.x, p.y, 8.5 * m, if on { ROSE } else { hex(0x2c2160) });
        draw_circle(p.x - 2.8 * m, p.y - 2.8 * m, 2.5 * m, fade(WHITE, if on { 0.8 } else { 0.25 }));
        draw_circle_lines(p.x, p.y, 8.5 * m, 1.0 * m, fade(WHITE, 0.6));
    }
    let gift = k.p(344.0, 426.0);
    jw.glow(gift, (30.0 + 4.0 * (now * 2.0).sin()) * m, fade(GEMS[0], 0.4));
    icons::sigil_icon(jw, Icon::Gift, gift, 34.0 * m);
    text_a(BODY, &format!("{} more for a gift", FULL - energy), x(366.0), y(462.0), 11.0 * m, LBL, 1.0);
    if tapped(k.r(14.0, 404.0, 370.0, 60.0)) {
        energy_popover(&save.garden, vec2(x(195.0), y(448.0)), false);
    }

    // the pantry: each food in a porcelain bowl on a lace runner; the chosen one lifts and shines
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
    text_in(BODY, "every food fills one pearl", x(195.0), y(ly), 12.0 * m, fade(LBL, 0.75));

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
            pick.1 = if wished {
                save.grant(s).map(|_| Said::Wish(s))
            } else if let Fed::Gift(seed) = save.feed(s) {
                Some(Said::Gift(seed))
            } else {
                None
            };
            if pick.1.is_some() {
                sfx::play("starter-gift");
            }
            store.write(save);
        }
        Some(_) => {}
        None => {
            dim(feed, m);
            blocked(feed, "harvest a bloom first ✨");
        }
    }
    let her = k.r(135.0, 146.0, 120.0, 178.0); // above the sheet
    poke::at(me, her); // tap Bumbleina (#278)
    // a food tapped this visit and not yet fed is mid-edit
    (tapped(round_hit(close, 24.0 * m)) || outside_tap(&k, 324.0, pick.2 && pick.1.is_none(), her)).then(|| {
        pick.1 = None;
        Event::Back
    })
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
