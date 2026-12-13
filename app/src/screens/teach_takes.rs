//! Design prototype for #192 (never lands), `SIGILS_TEACH=1`: teaching with as few words as it can.
//! A new board element keeps the spotlight and the hand (`intro::guide`) and gets only a cream name tag over the
//! spotlight; a line from Bumbleina comes only where looking can't tell you the rule. A new item is her gift: her line,
//! the item, its name and what it does, three coins; no ribbon, caption, "free uses" text or button.
use super::*;
use crate::chibi::{self, Act, Art};
use coven_meta::satchel::NAMES;

/// The one line Bumbleina says, only for rules you can't see. Everything else teaches by the hand alone.
fn line(id: &str) -> Option<&'static str> {
    Some(match id {
        "element:seeds" => "bring it down to the ground!",
        "element:jar" => "6 of its colour and it pops",
        "element:stone" => "only a blast can crack it",
        "element:bramble" => "it spreads if we leave it!",
        "element:tower" => "8 hits and it flees!",
        _ => return None,
    })
}

/// What the item does, in her words, lowercase.
const DOES: [&str; 7] = [
    "starts a level with a row clearer",
    "tap a piece to clear it, or a layer",
    "starts a level with a bomb",
    "swap any two pieces, match or not",
    "starts a level with a star",
    "tap a row to clear it",
    "tap the board to shuffle it",
];

/// A cream paper name tag centred over `c` (screen px), its point touching `c`.
fn name_tag(c: Vec2, word: &str, m: f32, t: f32) {
    let pen = Style::Speech.px(15.0 * m);
    let w = measure(pen, word) + 26.0 * m;
    let r = Rect::new(c.x - w / 2.0, c.y - 40.0 * m - 2.0 * m * (t * 2.0).sin().abs(), w, 28.0 * m);
    draw_triangle(vec2(c.x - 6.0 * m, r.bottom() - 1.0), vec2(c.x + 6.0 * m, r.bottom() - 1.0), vec2(c.x, r.bottom() + 7.0 * m), CREAM_PALE);
    rrect_fill(r, 8.0 * m, |_| CREAM_PALE);
    outline(&rrect_points(r, 8.0 * m), 1.4 * m, PINK);
    text(pen.tint(PLUM), word, vec2(c.x, r.y + 20.0 * m), 0.5);
    jewel::sparkle(vec2(r.right() - 1.0 * m, r.y + 1.0 * m), 7.0 * m * (0.8 + 0.2 * (t * 3.0).sin()), 0.0, WHITE);
}

/// The new element: its name over the spotlight, and her line under the board only when the rule is invisible.
/// `o`/`cs`/`w` are the board's origin, cell size and width; `rows` its height; `guide` the spotlit pair.
pub fn element(it: &coven_meta::tutorial::Intro, o: Vec2, cs: f32, g: &Game, guide: Option<(usize, usize)>, jw: &Jewels, art: Art) {
    let (w, rows) = (g.w, g.h);
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let cell = |i: usize| o + vec2((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) * cs;
    let Some((a, b)) = guide else { return };
    // the element itself: the guide's neighbour holding it, else the first cell of it on the board (nearest the swap)
    let is = |i: usize| -> bool {
        match it.id {
            "element:cloud" | "element:thick_cloud" | "element:storm_cloud" => matches!(g.cells[i], Cell::Cloud(_)),
            "element:frost" | "element:deep_frost" => g.frost.get(i).is_some_and(|&f| f > 0),
            "element:seeds" => g.cells[i] == Cell::Seed,
            "element:ribbon" => matches!(g.cells[i], Cell::Ribbon(_)),
            "element:jar" => matches!(g.cells[i], Cell::Jar(..)),
            "element:stone" => g.cells[i] == Cell::Stone,
            "element:bramble" => g.cells[i] == Cell::Bramble,
            "element:tower" => matches!(g.cells[i], Cell::Tower(_, 0)),
            _ => false,
        }
    };
    let near = cell(b);
    let found = (0..g.cells.len()).filter(|&i| is(i)).min_by(|&x, &y| cell(x).distance(near).partial_cmp(&cell(y).distance(near)).unwrap());
    let (tag_at, focus) = match found {
        Some(i) => (cell(i) - vec2(0.0, cs * 0.5), i),
        None => (vec2((cell(a).x + cell(b).x) / 2.0, cell(a).y.min(cell(b).y) - cs / 2.0), b),
    };
    if found.is_some_and(|i| i != a && i != b) {
        // it sits outside the spotlight: a soft ring lights it too
        let p = cell(focus);
        draw_circle_lines(p.x, p.y, cs * 0.56, 2.0 * m, fade(PINK, 0.85));
        jw.glow(p, cs * 0.9, fade(GLOW_SELECTED, 0.35));
    }
    if it.id != "basics:match" {
        name_tag(tag_at - vec2(0.0, 2.0 * m), &it.title().to_lowercase(), m, t);
    }
    if it.id == "element:seeds" {
        // show the way down: a dotted path from the seed to the board's floor, a glint running it
        let s = cell(focus);
        let floor = o.y + rows as f32 * cs;
        let mut y = s.y + cs * 0.6;
        while y < floor {
            draw_circle(s.x, y, 1.6 * m, fade(STAR_GOLD, 0.8));
            y += 9.0 * m;
        }
        let u = (t / 1.6).fract();
        jewel::sparkle(vec2(s.x, s.y + (floor - s.y) * u), 8.0 * m, 0.0, STAR_GOLD);
        draw_line(s.x - 8.0 * m, floor - 8.0 * m, s.x, floor, 2.0 * m, STAR_GOLD);
        draw_line(s.x + 8.0 * m, floor - 8.0 * m, s.x, floor, 2.0 * m, STAR_GOLD);
    }
    if let Some(l) = line(it.id) {
        // she peeks in under the board, one line in her cloud
        let floor = o.y + rows as f32 * cs;
        let her = chibi::draw(art, Act::Main, Rect::new(k.p(8.0, 0.0).x, floor + 10.0 * m, 96.0 * m, 120.0 * m));
        let say = Rect::new(her.right() + 4.0 * m, floor + 26.0 * m, 236.0 * m, 64.0 * m);
        cloud(&k, say, &[l], say.y + 18.0 * m, vec2(her.center().x + 10.0 * m, her.y + 30.0 * m), t);
    }
}

/// The new item, as her gift. True when tapped anywhere (then the coins fly to its slot, as today).
pub fn item(it: usize, jw: &Jewels, art: Art) -> bool {
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(SCRIM, 0.82));
    let her = chibi::draw(art, Act::StarterGift, k.r(14.0, 96.0, 150.0, 200.0));
    let say = k.r(170.0, 120.0, 196.0, 66.0);
    cloud(&k, say, &["i made you something!"], say.y + 18.0 * m, vec2(her.center().x + 20.0 * m, her.y + 50.0 * m), t);
    let c = k.p(195.0, 390.0);
    for i in 0..12 {
        let ang = i as f32 * TAU / 12.0 + t * 0.15;
        let (d, side) = (Vec2::from_angle(ang), Vec2::from_angle(ang + TAU / 4.0));
        draw_triangle(c + side * 10.0 * m, c - side * 10.0 * m, c + d * 150.0 * m, fade(CREAM_GLOW, 0.12));
    }
    jw.glow(c, 120.0 * m, fade(GLOW_LAVENDER, 0.4));
    jw.item(it, c, 66.0 * m, t);
    text(Style::Heading.px(26.0 * m).tint(TITLE), NAMES[it], k.p(195.0, 520.0), 0.5);
    text(Style::Body.px(15.0 * m).tint(SILVER), DOES[it], k.p(195.0, 550.0), 0.5);
    for i in 0..3 {
        let p = k.p(143.0 + 52.0 * i as f32, 612.0);
        jw.glow(p, 26.0 * m, fade(GLOW_GOLD, 0.35));
        draw_circle(p.x, p.y, 18.0 * m, TOKEN_GOLD);
        draw_circle_lines(p.x, p.y, 18.0 * m, 1.8 * m, WHITE);
        jewel::sparkle(p, 13.0 * m, 0.0, WHITE);
    }
    tapped(Rect::new(0.0, 0.0, screen_width(), screen_height()))
}
