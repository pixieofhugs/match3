#![allow(clippy::too_many_arguments)]
//! Design prototype for the wardrobe and the record player (never lands). Both are House rooms drawn in light, with
//! the #656 tray underneath: swish an outfit up onto her, or a record up onto the player. `SIGILS_WARDROBE=1` or
//! `SIGILS_RECORDS=1` on Stats.
use super::house_map_takes::{arc, ease, light};
use super::*;
use crate::chibi::{self, Act, Art};
use std::cell::{Cell, RefCell};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
struct Carry {
    i: usize,
    from: Vec2,
    at: Vec2,
    lifted: bool,
}

thread_local! {
    static CARRY: Cell<Option<Carry>> = const { Cell::new(None) };
    /// A lifted item let go off the target: (item, where, when), floating home.
    static HOME: Cell<Option<(usize, Vec2, f64)>> = const { Cell::new(None) };
    /// What she wears, and when she last changed (for the swirl).
    static WEAR: Cell<(usize, f64)> = const { Cell::new((9, -9.0)) };
    /// The record player: the picked place, its stacks, and when the last record landed.
    static ROLE: Cell<usize> = const { Cell::new(0) };
    static STACKS: RefCell<[Vec<usize>; 3]> = RefCell::new([vec![0, 3], vec![1, 5, 6], vec![2]]);
    static DROPPED: Cell<f64> = const { Cell::new(-9.0) };
}

/// The swish tray (#656's pattern): items on a shelf in `area`; press one and swish up to lift it; let go over
/// `target` to use it, anywhere else and it floats home. A tap uses it too. Returns the item used this frame.
fn tray(jw: &Jewels, k: &Mock, key: u8, n: usize, target: Rect, lift: &dyn Fn(usize) -> bool, item: &dyn Fn(usize, Vec2, f32, bool)) -> Option<usize> {
    let m = k.m;
    let area = k.r(9.0, 708.0, 372.0, 120.0);
    let y = k.p(0.0, 752.0).y;
    // the tray itself: a soft silver shelf line in light
    light(&[k.p(24.0, 800.0), k.p(366.0, 800.0)], 1.0, SILVER, 0.35, m);
    let shelf = super::parts::shelf(key, area, n, 78.0 * m, 0);
    shelf.clip();
    let (press, down, pos, _) = super::feed::hand(k);
    let mut carry = CARRY.get();
    let home = HOME.get();
    let away = carry.filter(|d| d.lifted).map(|d| d.i).or(home.map(|h| h.0));
    let mut used = None;
    for i in 0..n {
        if !shelf.shown(i) {
            continue;
        }
        let c = vec2(shelf.x(i), y);
        item(i, c, if away == Some(i) { 0.0 } else { 1.0 }, false);
        let hit = Rect::new(c.x - 34.0 * m, c.y - 36.0 * m, 68.0 * m, 76.0 * m);
        if press && carry.is_none() && hit.contains(pos) && area.contains(pos) {
            carry = Some(Carry { i, from: pos, at: pos, lifted: false });
        }
        if shelf.tapped(hit) {
            used = Some(i);
        }
    }
    shelf.unclip();
    shelf.dots(jw, k.p(195.0, 0.0).x, k.p(0.0, 830.0).y, m, get_time() as f32);
    if let Some((i, from, t0)) = home {
        let u = ((get_time() - t0) / super::feed::FLOAT_HOME).min(1.0) as f32;
        if u >= 1.0 {
            HOME.set(None);
        } else {
            item(i, from.lerp(vec2(shelf.x(i), y), ease(u)) - vec2(0.0, 30.0 * m * (u * PI).sin()), 1.0, true);
        }
    }
    if let Some(mut d) = carry {
        if down {
            d.at = pos;
        }
        match super::feed::carry_step(pos - d.from, m).filter(|_| !d.lifted && down) {
            Some(true) if lift(d.i) => {
                d.lifted = true;
                super::parts::shelf_cancel();
            }
            Some(_) => carry = None,
            None => {}
        }
        let held = d.at - vec2(0.0, 34.0 * m);
        let over = d.lifted && target.contains(held);
        if carry.is_some() && d.lifted {
            jw.glow(target.center(), target.w * 0.6, fade(BUTTER, if over { 0.4 } else { 0.14 }));
            item(d.i, held, 1.35, true);
        }
        carry = carry.map(|_| d);
        if carry.is_some() && !down {
            carry = None;
            if over {
                used = Some(d.i);
            } else if d.lifted {
                HOME.set(Some((d.i, held, get_time())));
            }
        }
    }
    CARRY.set(carry);
    used
}

// ---------------------------------------------------------------------------------------------------------- wardrobe

/// The outfits: name, art once hers (the three starters), and the shop's price for the rest.
const OUTFITS: [(&str, Option<Art>, u32); 6] = [
    ("star dress", Some(Art::Girl), 0),
    ("overalls", Some(Art::Neutral), 0),
    ("prince coat", Some(Art::Boy), 0),
    ("moon gown", None, 120),
    ("raincoat", None, 90),
    ("crystal robe", None, 240),
];

/// A hanger in light with the outfit hanging from it (a little her in it, or a dark constellation if not hers yet).
fn hanger(jw: &Jewels, c: Vec2, s: f32, a: f32, i: usize, m: f32, now: f32) {
    if a <= 0.0 {
        // a ghost hook where it hung
        dotted(&arc(c + vec2(0.0, -26.0) * s * m, 4.0 * s * m, 4.0 * s * m, PI, TAU, 6), 3.0 * m, 0.9 * m, fade(SILVER, 0.4));
        return;
    }
    let p = |x: f32, y: f32| c + vec2(x, y) * s * m;
    let mut hook = vec![p(0.0, -26.0), p(0.0, -30.0)];
    hook.extend(arc(p(3.5, -30.0), 3.5 * s * m, 3.5 * s * m, PI, TAU, 6));
    light(&hook, 1.0, SILVER, 0.9 * a, m);
    light(&[p(-22.0, -16.0), p(0.0, -26.0), p(22.0, -16.0)], 1.0, SILVER, 0.9 * a, m);
    let fig = Rect::new(c.x - 24.0 * s * m, c.y - 22.0 * s * m, 48.0 * s * m, 56.0 * s * m);
    match OUTFITS[i].1 {
        Some(art) => {
            chibi::draw_tinted(art, Act::Create, fig, fade(WHITE, a));
        }
        None => {
            super::shop_takes::constellation(jw, fig, 0.0, now, m * 0.6);
        }
    }
}

/// The wardrobe. Returns true on back.
pub fn wardrobe(jw: &Jewels, bee_art: Art) -> bool {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let (mut wear, mut changed) = WEAR.get();
    if wear == 9 {
        wear = OUTFITS.iter().position(|o| o.1 == Some(bee_art)).unwrap_or(0);
    }
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the wardrobe", true, None);

    // the wardrobe, drawn in light: a tall cabinet with an arched crown, its doors swung open, a rail across the top
    stage::part(1, k.r(20.0, 84.0, 350.0, 520.0));
    let col = GEMS[Gem::SKY];
    let (l, r, top, bot) = (96.0, 294.0, 150.0, 560.0);
    let px = |x: f32, y: f32| k.p(x, y);
    let mut body = vec![px(l, bot), px(l, top)];
    body.extend(arc(px(195.0, top), 99.0 * m, 44.0 * m, PI, TAU, 22));
    body.extend([px(r, bot), px(l, bot)]);
    jw.glow(px(195.0, 360.0), 200.0 * m, fade(col, 0.12));
    light(&body, 1.0, col, 0.9, m);
    // a star on the crown, a little moon cut into its arch
    jewel::sparkle(px(195.0, 92.0), 9.0 * m * (0.85 + 0.15 * (now * 2.0).sin()), 0.0, STAR_GOLD);
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), px(195.0, 128.0), 18.0 * m, fade(MOON_GLOW, 0.9));
    // the doors swung open, seen edge-on as leaning panels, each with a heart cut-out and a knob
    for (side, edge) in [(-1.0f32, l), (1.0, r)] {
        let out = edge + side * 50.0;
        light(&[px(edge, top + 6.0), px(out, top + 26.0), px(out, bot + 14.0), px(edge, bot)], 1.0, col, 0.55, m);
        let hc = px((edge + out) / 2.0, 260.0);
        let heart: Vec<Vec2> = (0..=24).map(|j| {
            let t = j as f32 / 24.0 * TAU;
            hc + vec2(16.0 * t.sin().powi(3) * 0.45, -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos()) * 0.45) * m
        }).collect();
        light(&heart, 1.0, PINK, 0.7, m);
        draw_circle(k.p(edge + side * 8.0, 0.0).x + 0.0, k.p(0.0, 360.0).y, 2.6 * m, fade(SILVER_PALE, 0.9));
    }
    // the rail, two spare hangers at its ends
    light(&[px(l + 10.0, 186.0), px(r - 10.0, 186.0)], 1.0, SILVER, 0.75, m);
    for x in [118.0, 272.0] {
        light(&[px(x - 12.0, 202.0), px(x, 194.0), px(x + 12.0, 202.0)], 1.0, SILVER, 0.4, m);
        light(&[px(x, 194.0), px(x, 186.0)], 1.0, SILVER, 0.4, m);
    }
    // a drawer under the doors
    light(&[px(l, 520.0), px(r, 520.0)], 1.0, col, 0.5, m);
    draw_circle(px(195.0, 540.0).x, px(195.0, 540.0).y, 2.6 * m, fade(SILVER_PALE, 0.9));
    // her, inside, on a dotted cloud
    let fig = k.r(104.0, 192.0, 182.0, 330.0);
    for (dx, rx) in [(-34.0, 26.0), (0.0, 34.0), (34.0, 26.0)] {
        dotted(&arc(px(195.0 + dx, 506.0), rx * m, 8.0 * m, 0.0, PI, 12), 4.5 * m, 1.1 * m, fade(SILVER_PALE, 0.5));
    }
    let since = (get_time() - changed) as f32;
    let art = OUTFITS[wear].1.unwrap_or(bee_art);
    chibi::draw(art, Act::Create, fig);
    if since < 1.1 {
        // the change: sparkles spiral in round her and a soft white flash covers the swap
        let flash = (1.0 - (since - 0.35).abs() / 0.35).max(0.0);
        chibi::draw_tinted(art, Act::Create, fig, fade(WHITE, flash * 0.8));
        jw.glow(fig.center(), 150.0 * m, fade(CREAM_GLOW, 0.6 * flash));
        for j in 0..12 {
            let u = (since / 0.9).min(1.0);
            let a = j as f32 / 12.0 * TAU + u * 5.0;
            let rad = (1.0 - ease(u)) * 120.0 + 30.0;
            let q = fig.center() + vec2(a.cos() * rad * 0.8, a.sin() * rad * 1.2) * m;
            jewel::sparkle(q, 6.0 * m * (1.0 - u * 0.6), 0.0, if j % 3 == 0 { STAR_GOLD } else { SILVER_PALE });
        }
    }
    let (name, ..) = OUTFITS[wear];
    text(Style::Heading.px(22.0 * m).tint(WHITE), name, px(195.0, 598.0), 0.5);
    text(Style::Label.px(13.0 * m).tint(OK_GREEN), "wearing \u{2728}", px(195.0, 620.0), 0.5);

    // the tray: every outfit on its hanger. Not hers yet: a constellation, and it stays put (it's lit in the shop)
    let target = k.r(96.0, 120.0, 198.0, 450.0);
    let used = tray(jw, &k, 21, OUTFITS.len(), target, &|i| OUTFITS[i].1.is_some(), &|i, c, a, held| {
        let s = if held { a } else { 1.0 };
        if wear == i && !held {
            jw.glow(c, 40.0 * m, fade(OK_GREEN, 0.25));
        }
        hanger(jw, c, s, if held { 1.0 } else { a }, i, m, now);
        if !held && a > 0.0 {
            let tint = if OUTFITS[i].1.is_some() { CREAM } else { LABEL };
            text(Style::Small.px(11.0 * m).fit(OUTFITS[i].0, 70.0 * m).tint(tint), OUTFITS[i].0, c + vec2(0.0, 50.0 * m), 0.5);
            if OUTFITS[i].1.is_none() {
                jewel::sparkle(c + vec2(18.0, -20.0) * m, 5.0 * m, 0.0, STAR_GOLD);
            }
        }
    });
    if let Some(i) = used {
        if OUTFITS[i].1.is_none() {
            why_not("light it in the shop first \u{2728}");
        } else if i != wear {
            (wear, changed) = (i, get_time());
        }
    }
    if let Ok(t) = std::env::var("SIGILS_WEAR_AT").map(|v| v.parse::<f64>().unwrap_or(2.0)) {
        if (t..t + 0.05).contains(&get_time()) && wear != 1 {
            (wear, changed) = (1, get_time());
        }
    }
    WEAR.set((wear, changed));
    back
}

// ----------------------------------------------------------------------------------------------------- record player

/// Records: name and sleeve colour (from the game's own tracks; names are placeholders).
const RECORDS: [(&str, usize); 7] = [
    ("lantern light", Gem::AMBER),
    ("sigil dance", Gem::ROSE),
    ("quiet stars", Gem::SKY),
    ("cloud kingdom", Gem::MINT),
    ("storm sigils", Gem::VIOLET),
    ("rain on glass", Gem::SKY),
    ("dreamy keys", Gem::SUN),
];
const ROLES: [&str; 3] = ["home", "levels", "focus"];

/// A record in its sleeve: a square sleeve in its colour with a star on it, the record peeking out of the top.
fn sleeve(jw: &Jewels, c: Vec2, s: f32, a: f32, i: usize, on: bool, m: f32) {
    if a <= 0.0 {
        dotted(&[c + vec2(-22.0, -22.0) * m, c + vec2(22.0, -22.0) * m, c + vec2(22.0, 22.0) * m, c + vec2(-22.0, 22.0) * m, c + vec2(-22.0, -22.0) * m], 4.0 * m, 0.9 * m, fade(SILVER, 0.4));
        return;
    }
    let col = GEMS[RECORDS[i].1];
    let h = 22.0 * s * m;
    let disc = c - vec2(0.0, 10.0 * s * m);
    draw_circle(disc.x, disc.y, h * 0.95, fade(Color::new(0.06, 0.05, 0.14, 1.0), a));
    draw_circle_lines(disc.x, disc.y, h * 0.95, 1.2 * m, fade(SILVER_PALE, 0.85 * a));
    draw_circle(disc.x, disc.y, h * 0.25, fade(col, a));
    draw_circle_lines(disc.x, disc.y, h * 0.65, 0.8 * m, fade(SILVER, 0.25 * a));
    let sq = Rect::new(c.x - h, c.y - h * 0.55, 2.0 * h, 1.55 * h);
    rrect_fill(sq, 5.0 * s * m, |_| fade(mix(col, NIGHT_FACE, 0.55), a));
    outline(&rrect_points(sq, 5.0 * s * m), 1.4 * m, fade(mix(col, WHITE, 0.4), a));
    jewel::sparkle(sq.center() + vec2(0.0, 2.0 * s * m), 7.0 * s * m, 0.0, fade(mix(col, WHITE, 0.6), a));
    jw.glow(c, 30.0 * s * m, fade(col, 0.18 * a));
    if on {
        // already in this place's stack: a little gold note on the sleeve's corner
        icon::draw(Icon::Music, vec2(sq.right() - 2.0 * m, sq.y + 2.0 * m), 14.0 * m, fade(STAR_GOLD, a));
    }
}

/// A record on the platter, turned by `spin`.
fn disc(jw: &Jewels, c: Vec2, r: f32, i: usize, spin: f32, a: f32, m: f32) {
    let col = GEMS[RECORDS[i].1];
    draw_circle(c.x, c.y, r, fade(Color::new(0.05, 0.04, 0.12, 1.0), a));
    for g in 0..6 {
        draw_circle_lines(c.x, c.y, r * (0.42 + g as f32 * 0.1), 0.7 * m, fade(SILVER, 0.16 * a));
    }
    draw_circle_lines(c.x, c.y, r, 1.4 * m, fade(SILVER_PALE, 0.7 * a));
    // the sheen turning with it
    for d in [0.0, PI] {
        let s0 = spin + d;
        let pts: Vec<Vec2> = (0..=8).map(|j| c + vec2((s0 + j as f32 * 0.06).cos(), (s0 + j as f32 * 0.06).sin()) * r * 0.78).collect();
        light(&pts, 1.0, WHITE, 0.25 * a, m);
    }
    draw_circle(c.x, c.y, r * 0.22, fade(mix(col, NIGHT_FACE, 0.25), a));
    draw_circle_lines(c.x, c.y, r * 0.22, 1.2 * m, fade(mix(col, WHITE, 0.5), a));
    draw_circle_lines(c.x, c.y, r * 0.15, 0.8 * m, fade(mix(col, WHITE, 0.5), 0.6 * a));
    jw.glow(c, r * 0.35, fade(col, 0.3 * a));
    let star = c + vec2(spin.cos(), spin.sin()) * r * 0.16;
    jewel::sparkle(star, r * 0.09, spin, fade(WHITE, 0.9 * a));
    draw_circle(c.x, c.y, 2.2 * m, fade(SILVER_PALE, a));
}

/// The record player. Returns true on back.
pub fn records(jw: &Jewels) -> bool {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let px = |x: f32, y: f32| k.p(x, y);
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let back = header(jw, &k, "the record player", true, None);

    // where it plays: three lockets
    stage::part(1, k.r(8.0, 84.0, 374.0, 70.0));
    let mut role = ROLE.get();
    if let Some(r) = std::env::var("SIGILS_ROLE").ok().and_then(|v| v.parse().ok()) {
        role = r;
    }
    for (i, label) in ROLES.into_iter().enumerate() {
        let c = px(115.0 + i as f32 * 80.0, 112.0);
        let on = i == role;
        let r = if on { 20.0 } else { 17.0 } * m;
        locket(jw, c, r, m, 1.0, on.then_some(GEMS[Gem::SKY]), false);
        let glyph = [Icon::Moon(icon::Phase::CRESCENT), Icon::Sparkle, Icon::Music][i];
        icon::draw(glyph, c, r * 1.2, if on { WHITE } else { fade(WHITE, 0.6) });
        place::caption(c, r, label, on, 1.0, m);
        if tapped(Rect::new(c.x - r, c.y - r, 2.0 * r, 2.0 * r)) {
            role = i;
        }
    }
    ROLE.set(role);

    // the player, drawn in light: a plinth on little feet, the platter, the spindle, the tonearm on its pivot
    stage::part(2, k.r(20.0, 170.0, 350.0, 420.0));
    let col = GEMS[Gem::SKY];
    let plinth = k.r(44.0, 208.0, 302.0, 300.0);
    jw.glow(plinth.center(), 220.0 * m, fade(col, 0.1));
    light(&rrect_points(plinth, 26.0 * m).into_iter().chain(std::iter::once(rrect_points(plinth, 26.0 * m)[0])).collect::<Vec<_>>(), 1.0, col, 0.85, m);
    for x in [70.0, 320.0] {
        light(&arc(px(x, 508.0), 10.0 * m, 7.0 * m, 0.0, PI, 8), 1.0, col, 0.6, m);
    }
    let pc = px(176.0, 358.0);
    let pr = 112.0 * m;
    light(&arc(pc, pr + 8.0 * m, pr + 8.0 * m, 0.0, TAU, 48), 1.0, SILVER, 0.5, m);
    // the stack on the spindle: earlier records peek out under the one playing
    let stack = STACKS.with_borrow(|s| s[role].clone());
    let landed = (get_time() - DROPPED.get()) as f32;
    let spin = now * 1.8;
    for (j, &rec) in stack.iter().enumerate().rev().skip(1) {
        let off = (stack.len() - 1 - j) as f32;
        disc(jw, pc + vec2(0.0, off * 5.0 * m), pr, rec, 0.0, 0.8, m);
    }
    if let Some(&top) = stack.last() {
        let fall = ease((landed / 0.35).min(1.0));
        let at = pc - vec2(0.0, (1.0 - fall) * 70.0 * m);
        disc(jw, at, pr * (1.08 - 0.08 * fall), top, spin, 1.0, m);
        if landed < 0.8 {
            let u = landed / 0.8;
            draw_circle_lines(pc.x, pc.y, pr * (1.0 + 0.3 * u), 2.2 * m * (1.0 - u), fade(STAR_GOLD, 1.0 - u));
        }
    }
    light(&[pc - vec2(0.0, 14.0 * m), pc - vec2(0.0, 26.0 * m)], 1.0, SILVER_PALE, 0.8, m);
    // the tonearm: pivot top right, resting on the record's edge (lifts while one is landing)
    let pivot = px(312.0, 236.0);
    draw_circle_lines(pivot.x, pivot.y, 12.0 * m, 1.6 * m, fade(SILVER_PALE, 0.9));
    draw_circle(pivot.x, pivot.y, 4.0 * m, fade(SILVER_PALE, 0.9));
    let lift = if landed < 0.6 { 1.0 - ease(landed / 0.6) } else { 0.0 };
    let head = px(260.0 + 30.0 * lift, 404.0 - 90.0 * lift);
    light(&[pivot, px(318.0, 330.0), head], 1.0, SILVER, 0.95, m);
    draw_rectangle(head.x - 8.0 * m, head.y - 3.0 * m, 16.0 * m, 10.0 * m, fade(SILVER_PALE, 0.85));
    // little notes float up while it plays
    for j in 0..4 {
        let u = ((now * 0.35 + j as f32 * 0.25) % 1.0) as f32;
        let q = pc + vec2(-118.0 + (u * 9.0 + j as f32).sin() * 12.0, -60.0 - 80.0 * u) * m;
        icon::draw(Icon::Music, q, 15.0 * m, fade(mix(col, WHITE, 0.5), (1.0 - u) * 0.8 * (u * 6.0).min(1.0)));
    }
    // a knob, the speed switch
    draw_circle_lines(px(84.0, 478.0).x, px(84.0, 478.0).y, 9.0 * m, 1.4 * m, fade(SILVER_PALE, 0.7));
    light(&[px(286.0, 478.0), px(316.0, 478.0)], 1.0, SILVER, 0.5, m);
    draw_circle(px(296.0, 478.0).x, px(296.0, 478.0).y, 3.5 * m, fade(SILVER_PALE, 0.9));

    // the name of what's playing, and the stack
    if let Some(&top) = stack.last() {
        text(Style::Heading.px(22.0 * m).tint(WHITE), RECORDS[top].0, px(195.0, 548.0), 0.5);
        let line = if stack.len() == 1 { format!("plays at {}", ROLES[role]) } else { format!("{} records take turns at {}", stack.len(), ROLES[role]) };
        text(Style::Label.px(13.0 * m).tint(LABEL), &line, px(195.0, 570.0), 0.5);
    }
    // the stack as small discs: tap one to take it off (one always stays)
    let n = stack.len();
    for (j, &rec) in stack.iter().enumerate() {
        let c = px(195.0 + (j as f32 - (n - 1) as f32 / 2.0) * 40.0, 616.0);
        draw_circle(c.x, c.y, 13.0 * m, Color::new(0.05, 0.04, 0.12, 1.0));
        draw_circle_lines(c.x, c.y, 13.0 * m, 1.0 * m, fade(SILVER_PALE, 0.7));
        draw_circle(c.x, c.y, 5.0 * m, GEMS[RECORDS[rec].1]);
        if j == n - 1 {
            jw.glow(c, 18.0 * m, fade(STAR_GOLD, 0.35 + 0.15 * (now * 2.0).sin()));
        }
        if n > 1 && tapped(Rect::new(c.x - 16.0 * m, c.y - 16.0 * m, 32.0 * m, 32.0 * m)) {
            STACKS.with_borrow_mut(|s| s[role].remove(j));
        }
    }

    // the tray: every record she has. Swish one up onto the platter and it joins this place's turns
    let target = Rect::new(pc.x - 150.0 * m, pc.y - 150.0 * m, 300.0 * m, 300.0 * m);
    let used = tray(jw, &k, 22, RECORDS.len(), target, &|_| true, &|i, c, a, held| {
        let on = STACKS.with_borrow(|s| s[role].contains(&i));
        sleeve(jw, c, if held { a } else { 1.0 }, if held { 1.0 } else { a }, i, on && !held, m);
        if !held && a > 0.0 {
            text(Style::Small.px(11.0 * m).fit(RECORDS[i].0, 72.0 * m).tint(CREAM), RECORDS[i].0, c + vec2(0.0, 40.0 * m), 0.5);
        }
    });
    if let Some(i) = used {
        STACKS.with_borrow_mut(|s| {
            s[role].retain(|&r| r != i);
            s[role].push(i);
        });
        DROPPED.set(get_time());
    }
    back
}
