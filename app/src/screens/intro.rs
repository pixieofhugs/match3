//! The tutorial's two teachings (#297, #192): "ElementIntro" over the board on an element's intro level (the board
//! dimmed round its pointed swap, the element's name tag, and Bumbleina's one line only where the rule can't be seen),
//! and "ItemUnlock", her gift, before LevelStart on an item's unlock level.
//! Whether they are due is `coven_meta::tutorial`'s call; these only draw and report the tap.
use super::*;
use crate::chibi::{self, Act};
use coven_meta::satchel::{DOES, NAMES};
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
    outline(&rrect_points(Rect::new(lo.x, lo.y, hi.x - lo.x, hi.y - lo.y), b.cs * 0.18), 2.0, fade(SELECTED, 0.8));
    let swipe = (b.center(c) - b.center(a)) * (0.5 + 0.5 * (get_time() as f32 * 3.0).sin()) * 0.6;
    control::hand(b.center(a) + swipe + vec2(0.15, 0.3) * b.cs, b.cs * 0.42);
}

/// The element id of the blocker on board cell `i` (its cell, else its frost), if there is one; the long-press cards use it too.
pub fn element_at(cells: &[Cell], frost: &[u8], i: usize) -> Option<&'static str> {
    Some(match cells.get(i)? {
        Cell::Cloud(1) => "element:cloud",
        Cell::Cloud(2) => "element:thick_cloud",
        Cell::Cloud(_) => "element:storm_cloud",
        Cell::Seed => "element:seeds",
        Cell::Ribbon(_) => "element:ribbon",
        Cell::Jar(..) => "element:jar",
        Cell::Stone => "element:stone",
        Cell::Bramble => "element:bramble",
        Cell::Tower(..) => "element:tower",
        _ => match frost.get(i) {
            Some(1) => "element:frost",
            Some(f) if *f > 1 => "element:deep_frost",
            _ => return None,
        },
    })
}

/// Whether board cell `i` holds intro `id`'s element (power pieces and matching hold none). A cloud or frost intro
/// covers every strength, and a tower, a 2x2 piece, counts at its top-left cell only.
pub fn holds(g: &Game, id: &str, i: usize) -> bool {
    let got = element_at(&g.cells, &g.frost, i);
    match id {
        "element:cloud" | "element:thick_cloud" | "element:storm_cloud" => got.is_some_and(|e| e.ends_with("cloud")),
        "element:frost" | "element:deep_frost" => got.is_some_and(|e| e.ends_with("frost")),
        "element:tower" => matches!(g.cells[i], Cell::Tower(_, 0)),
        _ => got == Some(id),
    }
}

/// ElementIntro (#192), drawn over `guide`: no card. The element's name tag over its cell (the guided pair's for a power
/// piece), a ring on it when it sits outside the spotlight, the star seed's way down, and her one line under the board.
/// The first legal swap dismisses it (#427).
pub fn element(it: &Intro, b: &Board, g: &Game, guide: Option<(usize, usize)>, jw: &Jewels, her: chibi::Art) {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let floor = b.o.y + g.h as f32 * b.cs;
    if let Some((a, c)) = guide.filter(|_| it.id != "basics:match") {
        // the element: in the pair if it is there, else its cell nearest the pair
        let d = |i: usize| b.center(i).distance(b.center(c)).min(b.center(i).distance(b.center(a)));
        let found = (0..g.cells.len()).filter(|&i| holds(g, it.id, i)).min_by(|&x, &y| d(x).total_cmp(&d(y)));
        // a tower's cell is its top-left, so its middle is half a cell down and right
        let tower = it.id == "element:tower";
        let mid = |i: usize| b.center(i) + if tower { vec2(b.cs, b.cs) / 2.0 } else { Vec2::ZERO };
        let top = match found {
            Some(i) => mid(i) - vec2(0.0, b.cs / 2.0),
            None => vec2((b.center(a).x + b.center(c).x) / 2.0, b.center(a).y.min(b.center(c).y) - b.cs / 2.0),
        };
        if let Some(p) = found.filter(|&i| i != a && i != c).map(mid) {
            jw.glow(p, b.cs * 0.9, fade(GLOW_SELECTED, 0.35));
            draw_circle_lines(p.x, p.y, b.cs * if tower { 1.1 } else { 0.56 }, 2.0 * m, fade(PINK, 0.85));
        }
        control::name_tag(top, &it.title().to_lowercase());
        if let Some(s) = found.filter(|_| it.id == "element:seeds").map(|i| b.center(i)) {
            control::way_down(s + vec2(0.0, b.cs * 0.6), floor);
        }
    }
    if let Some(l) = it.line {
        // she peeks in under the board, her line in a cloud over the dimmed satchel
        let me = chibi::draw(her, Act::Main, Rect::new(k.p(8.0, 0.0).x, floor + 10.0 * m, 96.0 * m, 120.0 * m));
        let say = Rect::new(me.right() + 4.0 * m, floor + 26.0 * m, 236.0 * m, 64.0 * m);
        cloud(&k, say, &[l], say.y + 18.0 * m, vec2(me.center().x + 10.0 * m, me.y + 30.0 * m), t);
    }
}

/// The gift's coin radius in mock px; the coins start their flight at this size.
pub const COIN_R: f32 = 18.0;
/// Where the gift draws coin `i`, so the flight starts from the same spot.
pub fn coin(mk: &Mock, i: usize) -> Vec2 {
    mk.p(143.0 + 52.0 * i as f32, 612.0)
}

/// ItemUnlock (#192): item `k` as her gift, with its name, what it does and its three coins. True when tapped anywhere;
/// then the coins fly to its slot.
pub fn item(k: usize, jw: &Jewels, her: chibi::Art) -> bool {
    let mk = Mock::new();
    let (m, t) = (mk.m, get_time() as f32);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(SCRIM, 0.82));
    let me = chibi::draw(her, Act::StarterGift, mk.r(14.0, 96.0, 150.0, 200.0));
    let say = mk.r(170.0, 120.0, 196.0, 66.0);
    cloud(&mk, say, &["i made you something!"], say.y + 18.0 * m, vec2(me.center().x + 20.0 * m, me.y + 50.0 * m), t);
    let c = mk.p(195.0, 390.0);
    cream_rays(c, 150.0 * m, 12, 0.55, t);
    jw.glow(c, 120.0 * m, fade(GLOW_LAVENDER, 0.4));
    jw.item(k, c, 66.0 * m, t);
    text(Style::Heading.px(26.0 * m).tint(TITLE), NAMES[k], mk.p(195.0, 520.0), 0.5);
    text(Style::Body.px(15.0 * m).tint(SILVER), DOES[k], mk.p(195.0, 550.0), 0.5);
    for i in 0..coven_meta::satchel::FREE_USES {
        let p = coin(&mk, i as usize);
        jw.glow(p, 26.0 * m, fade(GLOW_GOLD, 0.35));
        draw_circle(p.x, p.y, COIN_R * m, TOKEN_GOLD);
        draw_circle_lines(p.x, p.y, COIN_R * m, 1.8 * m, WHITE);
        jewel::sparkle(p, 13.0 * m, 0.0, WHITE);
    }
    control::anywhere()
}
