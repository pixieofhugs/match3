//! The tutorial's two cards (#297): "ElementIntro" over the board on an element's intro level, with the
//! board dimmed round its pointed swap, and "ItemUnlock" before LevelStart on an item's unlock level.
//! Whether they are due is `coven_meta::tutorial`'s call; these only draw and report the tap.
use super::*;
use coven_meta::satchel::{EFFECTS, FREE_USES, NAMES};
use coven_meta::tutorial::Intro;

/// The board dimmed except cells `a` and `b`, with a hand bobbing on `a` toward `b`.
pub fn guide(b: &Board, (a, c): (usize, usize)) {
    let half = Vec2::splat(b.cs / 2.0);
    let (lo, hi) = (b.center(a).min(b.center(c)) - half, b.center(a).max(b.center(c)) + half);
    let (w, h, dim) = (screen_width(), screen_height(), SCRIM_INTRO.with_alpha(0.6));
    draw_rectangle(0.0, 0.0, w, lo.y, dim);
    draw_rectangle(0.0, hi.y, w, h - hi.y, dim);
    draw_rectangle(0.0, lo.y, lo.x, hi.y - lo.y, dim);
    draw_rectangle(hi.x, lo.y, w - hi.x, hi.y - lo.y, dim);
    outline(&rrect_points(Rect::new(lo.x, lo.y, hi.x - lo.x, hi.y - lo.y), b.cs * 0.18), 2.0, fade(GLOW_GOLD, 0.8));
    let swipe = (b.center(c) - b.center(a)) * (0.5 + 0.5 * (get_time() as f32 * 3.0).sin()) * 0.6;
    hand(b.center(a) + swipe + vec2(0.15, 0.3) * b.cs, b.cs * 0.42);
}

/// A white pointing hand with its fingertip at `tip`, `s` px long.
fn hand(tip: Vec2, s: f32) {
    let ink = INK;
    let (fw, palm) = (s * 0.26, Rect::new(tip.x - s * 0.2, tip.y + s * 0.45, s * 0.62, s * 0.55));
    for (grow, col) in [(s * 0.06, ink), (0.0, WHITE)] {
        draw_circle(tip.x, tip.y + fw / 2.0, fw / 2.0 + grow, col);
        draw_rectangle(tip.x - fw / 2.0 - grow, tip.y + fw / 2.0, fw + 2.0 * grow, s * 0.6, col);
        rrect_fill(Rect::new(palm.x - grow, palm.y - grow, palm.w + 2.0 * grow, palm.h + 2.0 * grow), s * 0.18, |_| col);
    }
}

/// ElementIntro's card over the satchel. No button: the first legal swap dismisses it (#427).
pub fn element(it: &Intro, jw: &Jewels, board_bottom: f32) {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // the card's ribbon sits just under the board (the mockup's place), slid up only as far as it takes to stay on screen
    let room = |bottom: f32| screen_height() - 10.0 * m - k.p(0.0, bottom).y;
    let want = |gap: f32| board_bottom + gap * m - k.p(0.0, 546.0).y;
    // on a short window (9:16) the full card would ride up over the board's last row: use the compact card, with no goal line
    let tight = room(830.0) < want(26.0);
    // (card bottom, medallion y and scale) in mock px; no button, so the card ends under the rule and goal
    let (bottom, my, z) = if tight { (690.0, 628.0, 0.62) } else { (730.0, 650.0, 1.0) };
    let dy = want(if tight { 4.0 } else { 26.0 }).min(room(bottom)).max(-40.0 * m);
    let (r, p) = (|x, y, w, h| { let q = k.r(x, y, w, h); Rect::new(q.x, q.y + dy, q.w, q.h) }, |x, y| k.p(x, y) + vec2(0.0, dy));
    // opaque base: `sv` is 0.95 alpha and the satchel under it must not show through
    rrect_fill(r(14.0, 566.0, 362.0, bottom - 566.0), 22.0 * m, |_| PANEL);
    sv(r(14.0, 566.0, 362.0, bottom - 566.0), 22.0 * m, m);
    ribbon(r(125.0, 546.0, 140.0, 40.0), "New!", Style::Ribbon);
    twinkle(jw, p(14.0, 566.0), 22.0 * m, now, 0.0);
    twinkle(jw, p(376.0, bottom), 20.0 * m, now, 1.1);
    let c = p(82.0, my);
    medallion(c, 48.0 * m * z, m);
    art(jw, it.id, c, 30.0 * m * z, now);
    text(Style::Heading.px(21.0 * m).tint(TITLE), &it.title(), vec2(p(146.0, 0.0).x, p(0.0, 618.0).y), 0.0);
    text_box(Style::Body.px(15.0 * m).tint(SILVER), it.rule, r(146.0, 626.0, 214.0, 44.0), 0.0);
    if !tight {
        text_box(Style::Caption.px(12.0 * m).tint(LABEL), it.goal, r(146.0, 672.0, 214.0, 34.0), 0.0);
    }
}

/// ItemUnlock: item `k` on turning rays, its effect and its free uses. True when the card is tapped anywhere
/// (a coin, the button or the card itself): all count as the button: "Keep it for level starts" for a charm, "Into the satchel" for an in-level item (#458).
pub fn item(k: usize, jw: &Jewels) -> bool {
    let mk = Mock::new();
    let (m, now) = (mk.m, get_time() as f32);
    let cx = mk.p(195.0, 0.0).x;
    let y = |v: f32| mk.p(0.0, v).y;
    scrim(jw, &mk);
    let card = mk.r(20.0, 120.0, 350.0, 570.0);
    sv(card, 22.0 * m, m);
    ribbon(mk.r(65.0, 98.0, 260.0, 48.0), "A magic item!", Style::Ribbon);
    twinkle(jw, mk.p(20.0, 120.0), 24.0 * m, now, 0.0);
    twinkle(jw, mk.p(370.0, 690.0), 22.0 * m, now, 1.1);
    let c = mk.p(195.0, 262.0);
    rays(c, 26.0 * m, 140.0 * m, now);
    jw.item(k, c, 66.0 * m, now);
    let name: String = NAMES[k].split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>().join(" ");
    text(Style::Heading.px(26.0 * m).tint(TITLE), &name, vec2(cx, y(398.0)), 0.5);
    let effect = format!("{}{}.", EFFECTS[k][..1].to_uppercase(), &EFFECTS[k][1..]);
    text_box(Style::Body.px(15.0 * m), &effect, Rect::new(cx - 145.0 * m, y(421.0), 290.0 * m, 36.0 * m), 0.5); // two lines, then it shrinks
    let charm = CHARMS.contains(&k);
    let when = if charm { "pre-level · tap it on the level start screen" } else { "in-level" };
    text(Style::Caption.px(12.0 * m).tint(LABEL), &format!("{when} · never costs a move"), vec2(cx, y(492.0)), 0.5);
    for i in 0..FREE_USES {
        let t = mk.p(98.0 + i as f32 * 52.0, 529.0);
        jw.glow(t, 30.0 * m, fade(GLOW_GOLD, 0.35));
        draw_circle(t.x, t.y, 22.0 * m, TOKEN_GOLD);
        draw_circle_lines(t.x, t.y, 22.0 * m, 2.0 * m, WHITE);
        jewel::sparkle(t, 16.0 * m, 0.0, WHITE);
    }
    text(Style::Body.px(15.0 * m).tint(CREAM), &format!("{FREE_USES} free uses"), vec2(mk.p(232.0, 0.0).x, y(535.0)), 0.0);
    text(Style::Speech.px(16.0 * m).tint(BLUSH), "Here, this will help. It's yours!", vec2(cx, y(584.0)), 0.5);
    Pill::primary(mk.r(44.0, 610.0, 302.0, 58.0), if charm { "Keep it for level starts" } else { "Into the satchel" }).paint(); // the whole card is the tap
    tapped(card)
}

/// A dark disc in a silver ring, for a card's art.
fn medallion(c: Vec2, r: f32, m: f32) {
    draw_circle(c.x, c.y, r, HOLLOW);
    jewel::silver_ring(c, r, 3.0 * m);
}

/// The element's own board art, `h` px from centre to cell edge.
fn art(jw: &Jewels, id: &str, c: Vec2, h: f32, t: f32) {
    let gem = |g: u8| jw.draw(g, c, h * 0.68, t, 1, Pose::default());
    match id {
        "basics:match" => {
            for i in [-1.0, 0.0, 1.0] {
                jw.draw(2, c + vec2(i * h * 0.75, 0.0), h * 0.5, t, 1, Pose::default());
            }
        }
        "element:clearer" => draw_piece(jw, Cell::Special(4, Power::Row), c, h * 0.68, crate::blockers::SEED_SHOWN, t, 1, Pose::default()),
        "element:bomb" => draw_piece(jw, Cell::Special(0, Power::Bomb), c, h * 0.68, crate::blockers::SEED_SHOWN, t, 1, Pose::default()),
        "element:star" | "element:combos" => draw_piece(jw, Cell::Special(0, Power::Star), c, h * 0.68, crate::blockers::SEED_SHOWN, t, 1, Pose::default()),
        "element:cloud" => jw.cloud(c, h, 1, t, 1),
        "element:thick_cloud" => jw.cloud(c, h, 2, t, 1),
        "element:storm_cloud" => jw.cloud(c, h, 3, t, 1),
        "element:frost" | "element:deep_frost" => {
            jw.frost(c, h, 1 + (id == "element:deep_frost") as u8, t, 1);
            gem(4);
        }
        "element:seeds" => jw.star_seed(c, h * 0.9, crate::blockers::SEED_SHOWN, t, 1),
        "element:ribbon" => {
            gem(1);
            jw.ribbon(c, h, t, 1);
        }
        "element:jar" => jw.jar(c, h, 0, 2, t, 1),
        "element:stone" => jw.stone(c, h, t, 1),
        "element:bramble" => jw.bramble(c, h, t, 1),
        _ => jw.tower(c, h * 0.5, 8, t, 1),
    }
}
