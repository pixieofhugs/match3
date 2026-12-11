//! DESIGN PROTOTYPE (Main, round 4): three takes on the hub, picked with SIGILS_TAKE=a|b|c. Never lands.
//! Shared calls across the takes: the teacups and drawers go. Herbarium and seeds move into the Garden screen (#408),
//! the wardrobe opens from her mirror, and today's question is a cream page tucked into the mirror's frame.
//! The places are Garden (open), then Kitchen, Caves and Barn (asleep until a level).
use super::*;
use coven_meta::xp::Progress;

pub struct Main<'a> {
    pub level: usize,
    pub progress: Progress,
    pub kingdom: (u32, usize),
    pub bank: u32,
    pub energy: u32,
    pub ask: bool,
    pub seal: bool,
    pub wish: &'a str,
}

#[derive(Clone, Copy)]
enum Place {
    Garden,
    Kitchen,
    Caves,
    Barn,
}
use Place::*;
const PLACES: [(Place, &str, Option<u32>); 4] = [(Garden, "garden", None), (Kitchen, "kitchen", Some(8)), (Caves, "caves", Some(15)), (Barn, "barn", Some(25))];
const LEAF: Color = hex(0x7fe0a8);
const LAMP: Color = hex(0xffd98a);

pub fn draw(take: &str, s: &Main, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    match take {
        "b" => chart(&k, s, jw, bee),
        "c" => homestead(&k, s, jw, bee),
        "d" => remix(&k, s, jw, bee),
        _ => keys(&k, s, jw, bee),
    }
}

/// The level locket, the move bank and the gear: all a hub needs up top (seeds moved to the Garden).
fn top_bar(k: &Mock, s: &Main, jw: &Jewels) -> Option<Event> {
    let m = k.m;
    let lk = k.p(45.0, 45.0);
    draw_circle(lk.x, lk.y, 21.0 * m, hex(0xa99fd6));
    draw_circle(lk.x - 3.0 * m, lk.y - 3.0 * m, 17.0 * m, hex(0xe6e1f8));
    draw_circle_lines(lk.x, lk.y, 21.0 * m, 1.5 * m, WHITE);
    text_in(DECO, &s.progress.level().to_string(), lk.x, lk.y + 7.0 * m, 18.0 * m, hex(0x2a1a5a));
    let x = k.p(80.0, 0.0).x;
    icons::sigil_icon(jw, Icon::Moves, vec2(x + 11.0 * m, lk.y), 24.0 * m);
    text_a(BODY, &s.bank.to_string(), x + 28.0 * m, lk.y + 6.0 * m, 17.0 * m, SV, 0.0);
    let gear = k.p(344.0, 45.0);
    icons::sigil_icon(jw, Icon::Settings, gear, 40.0 * m);
    tapped(round_hit(gear, 26.0 * m)).then_some(Event::OpenSettings)
}

/// A place's little picture, `s` across, centred on `c`: a sprout, a teapot, a cave mouth, a barn.
fn picture(p: Place, c: Vec2, s: f32, col: Color) {
    let u = s / 24.0;
    let q = |x: f32, y: f32| c + vec2(x, y) * u;
    match p {
        Garden => {
            draw_line(q(0.0, 10.0).x, q(0.0, 10.0).y, q(0.0, -2.0).x, q(0.0, -2.0).y, 1.8 * u, col);
            draw_ellipse(q(-5.0, -4.0).x, q(-5.0, -4.0).y, 6.0 * u, 3.2 * u, -30.0, col);
            draw_ellipse(q(5.0, -6.0).x, q(5.0, -6.0).y, 6.0 * u, 3.2 * u, 30.0, col);
            draw_line(q(-8.0, 10.0).x, q(-8.0, 10.0).y, q(8.0, 10.0).x, q(8.0, 10.0).y, 1.6 * u, col);
        }
        Kitchen => {
            draw_ellipse(c.x, q(0.0, 3.0).y, 9.0 * u, 7.0 * u, 0.0, col);
            draw_line(q(8.0, 2.0).x, q(8.0, 2.0).y, q(14.0, -4.0).x, q(14.0, -4.0).y, 2.0 * u, col);
            draw_arc(q(-9.5, 3.0).x, q(-9.5, 3.0).y, 16, 4.0 * u, 90.0, 1.6 * u, 180.0, col);
            draw_circle(c.x, q(0.0, -5.5).y, 2.2 * u, col);
        }
        Caves => {
            draw_triangle(q(-12.0, 10.0), q(12.0, 10.0), q(0.0, -10.0), col);
            draw_circle(c.x, q(0.0, 6.0).y, 4.5 * u, hex(0x120b2c));
            draw_rectangle(q(-4.5, 6.0).x, q(0.0, 6.0).y, 9.0 * u, 4.0 * u, hex(0x120b2c));
        }
        Barn => {
            draw_rectangle(q(-10.0, -2.0).x, q(0.0, -2.0).y, 20.0 * u, 12.0 * u, col);
            draw_triangle(q(-12.0, -1.0), q(12.0, -1.0), q(0.0, -11.0), col);
            draw_line(q(-4.0, 10.0).x, q(-4.0, 10.0).y, q(4.0, 2.0).x, q(4.0, 2.0).y, 1.2 * u, hex(0x120b2c));
            draw_line(q(4.0, 10.0).x, q(4.0, 10.0).y, q(-4.0, 2.0).x, q(-4.0, 2.0).y, 1.2 * u, hex(0x120b2c));
        }
    }
}

/// Her focus wand at `pivot`, tilted `deg`, its star sigil at the top (from the vanity prototype).
fn wand(jw: &Jewels, pivot: Vec2, deg: f32, m: f32) {
    let tilt = Vec2::from_angle(deg.to_radians());
    let wp = |x: f32, y: f32| pivot + tilt.rotate(vec2(x - 48.0, y - 75.0) * m);
    let (top, foot) = (wp(48.0, 58.0), wp(48.0, 128.0));
    let side = tilt.rotate(vec2(1.0, 0.0)) * m;
    draw_triangle(top - side * 5.0, top + side * 5.0, foot + side * 3.2, hex(0xe6e1f8));
    draw_triangle(top - side * 5.0, foot - side * 3.2, foot + side * 3.2, hex(0xb9b0e0));
    draw_circle(foot.x, foot.y, 5.5 * m, hex(0xf4f1ff));
    jw.glow(wp(48.0, 42.0), 48.0 * m, Color::new(0.79, 0.72, 1.0, 0.5));
    jewel::sparkle(wp(48.0, 42.0), 40.0 * m, deg, hex(0xf4f1ff));
    icons::sigil_icon(jw, Icon::Focus, wp(48.0, 42.0), 28.0 * m);
}

/// Today's question: a cream page tucked behind the mirror's frame at `c`, a rose ? on its corner.
fn page_corner(jw: &Jewels, c: Vec2, m: f32, now: f32) -> Rect {
    let lift = (now * 1.6).sin() * 1.5 * m;
    let c = c + vec2(0.0, lift);
    let pts = [c + vec2(-16.0, 14.0) * m, c + vec2(14.0, 18.0) * m, c + vec2(18.0, -14.0) * m, c + vec2(-12.0, -18.0) * m];
    draw_triangle(pts[0], pts[1], pts[2], hex(0xfffaf0));
    draw_triangle(pts[0], pts[2], pts[3], hex(0xf6e8f4));
    for i in 0..3 {
        let y = -6.0 + i as f32 * 7.0;
        draw_line(c.x - 9.0 * m, c.y + y * m, c.x + 9.0 * m, c.y + (y + 1.5) * m, 0.8 * m, fade(hex(0xd8b4e2), 0.8));
    }
    let dot = c + vec2(16.0, -16.0) * m;
    jw.glow(dot, 18.0 * m, fade(ROSE, 0.6));
    draw_circle(dot.x, dot.y, 8.5 * m, ROSE);
    text_in(BODY, "?", dot.x, dot.y + 4.5 * m, 12.0 * m, WHITE);
    Rect::new(c.x - 26.0 * m, c.y - 28.0 * m, 52.0 * m, 52.0 * m)
}

/// The mirror, her wish cloud, the page and the wardrobe tap, shared by every take.
fn her(k: &Mock, s: &Main, jw: &Jewels, bee: &bumbleina::Rig, mir: Rect, say: Rect, ev: &mut Option<Event>) {
    let (m, now) = (k.m, get_time() as f32);
    jw.glow(mir.center(), mir.w * 0.9, Color::new(0.79, 0.72, 1.0, 0.3));
    mirror(jw, bee, mir, m, now);
    let lines = journal::wrap(SCRIPT, s.wish, 14.0 * m, say.w - 20.0 * m);
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    cloud(k, say, &words, say.y + (say.h - 19.0 * m * words.len() as f32) / 2.0 + 8.0 * m, her_face().unwrap_or(mir.center()), now);
    if s.ask && tapped(page_corner(jw, vec2(mir.right() - 4.0 * m, mir.bottom() - 30.0 * m), m, now)) {
        *ev = Some(Event::OpenJournal);
    }
    if ev.is_none() {
        blocked(mir, "my wardrobe is still being sewn ✨"); // tap her: the wardrobe, once it's sewn
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Take A: keys by the door. The vanity stays but sheds its drawers; each place is a key on a hook.

fn keys(k: &Mock, s: &Main, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = top_bar(k, s, jw);
    way_home(k, jw, now, s.kingdom);
    her(k, s, jw, bee, k.r(108.0, 128.0, 174.0, 292.0), k.r(258.0, 300.0, 124.0, 72.0), &mut ev);

    // the key rail: a silver bar with four hooks, a key on each
    let (r0, r1) = (k.p(40.0, 452.0), k.p(350.0, 452.0));
    jewel::silver_line(r0, r1, 3.0 * m);
    for x in [r0.x, r1.x] {
        draw_circle(x, r0.y, 4.0 * m, SILVER_PALE);
    }
    for (i, (p, name, lv)) in PLACES.into_iter().enumerate() {
        let x = 76.0 + i as f32 * 79.0;
        let hook = k.p(x, 452.0);
        let open = lv.is_none();
        let sway = if open { (now * 1.4 + i as f32).sin() * 3.0 } else { 0.0 };
        let dir = Vec2::from_angle((90.0 + sway).to_radians());
        let bow = hook + dir * 36.0 * m;
        draw_arc(hook.x, hook.y + 3.0 * m, 12, 4.0 * m, 0.0, 1.6 * m, 180.0, SV); // the hook
        draw_line(hook.x, hook.y + 7.0 * m, bow.x, bow.y - 20.0 * m, 1.4 * m, fade(SV, if open { 0.9 } else { 0.4 }));
        let a = if open { 1.0 } else { 0.35 };
        // the shaft and its teeth
        let tip = bow + dir * 62.0 * m;
        let side = vec2(-dir.y, dir.x);
        draw_line(bow.x, bow.y + 18.0 * m, tip.x, tip.y, 4.0 * m, fade(SILVER_PALE, a));
        for (t, w) in [(0.0, 9.0), (10.0, 6.0)] {
            let b = tip - dir * t * m;
            draw_line(b.x, b.y, b.x + side.x * w * m, b.y + side.y * w * m, 4.0 * m, fade(SILVER_PALE, a));
        }
        // the bow: a locket with the place's picture
        locket(jw, bow, 25.0 * m, m, a, open.then_some(LEAF), open);
        picture(p, bow, 30.0 * m, if open { LEAF } else { fade(SV, 0.45) });
        if open {
            jewel::sparkle(bow + vec2(16.0, -16.0) * m, 7.0 * m * (0.8 + 0.2 * (now * 2.0).sin()), 0.0, WHITE);
        }
        let ly = k.p(0.0, 604.0).y;
        text_in(BODY, name, hook.x, ly, 13.0 * m, if open { SV } else { fade(SV, 0.45) });
        if let Some(lv) = lv {
            text_in(BODY, &format!("lv {lv}"), hook.x, ly + 15.0 * m, 10.5 * m, fade(LBL, 0.55));
            blocked(k.r(x - 36.0, 452.0, 72.0, 166.0), &format!("this key wakes at lv {lv} ✨"));
        } else if tapped(k.r(x - 36.0, 452.0, 72.0, 166.0)) {
            ev = Some(Event::Garden);
        }
    }

    // the vanity top: her wand, the Play compact and her heart of stars side by side
    let ty = 806.0;
    let (t0, t1) = (k.p(8.0, ty), k.p(382.0, ty));
    draw_rectangle(t0.x, t0.y, t1.x - t0.x, 12.0 * m, hex(0x2a1d5e));
    draw_rectangle(t0.x, t0.y + 12.0 * m, t1.x - t0.x, k.p(0.0, 900.0).y - t0.y, hex(0x1a1040));
    jewel::silver_line(t0, t1, 3.0 * m);
    wand(jw, k.p(60.0, 728.0), -28.0, m);
    text_in(BODY, "focus", k.p(56.0, 0.0).x, k.p(0.0, 794.0).y, 13.0 * m, SV);
    if tapped(k.r(10.0, 650.0, 96.0, 150.0)) {
        ev = Some(Event::OpenFocus);
    }
    compact(k.p(195.0, 712.0), m * 0.86, jw, now);
    crate::moon(k.p(195.0, 698.0), 15.0 * m);
    ribbon(k.r(105.0, 734.0, 180.0, 38.0), &format!("Play · {}", s.level), 18.0 * m, m);
    if tapped(k.r(110.0, 636.0, 170.0, 150.0)) {
        ev = Some(Event::OpenLevel);
    }
    let hc = k.p(330.0, 726.0);
    star_heart(jw, hc, 1.0 * m, s.energy, &|_| 0.0, now);
    text_in(BODY, "feed", hc.x, k.p(0.0, 794.0).y, 13.0 * m, SV);
    if tapped(k.r(280.0, 680.0, 100.0, 120.0)) {
        ev = Some(Event::OpenFeed);
    }
    ev
}

// ---------------------------------------------------------------------------------------------------------------
// Take B: the star chart. The sky she fell from, drawn as a chart: the places are constellations you light,
// the way home is a road of stars to the castle, and Focus, Play and Feed are the three bright stars of one line.

fn shape(p: Place) -> &'static [(f32, f32)] {
    match p {
        Garden => &[(0.0, 30.0), (0.0, 8.0), (-20.0, -6.0), (-30.0, -22.0), (0.0, 8.0), (18.0, -12.0), (32.0, -24.0)],
        Kitchen => &[(-24.0, 18.0), (24.0, 18.0), (28.0, -4.0), (44.0, -18.0), (28.0, -4.0), (0.0, -16.0), (-28.0, -4.0), (-24.0, 18.0)],
        Caves => &[(-36.0, 24.0), (-22.0, -8.0), (0.0, -24.0), (22.0, -8.0), (36.0, 24.0)],
        Barn => &[(-26.0, 24.0), (-26.0, -6.0), (0.0, -26.0), (26.0, -6.0), (26.0, 24.0), (-26.0, 24.0)],
    }
}

fn chart(k: &Mock, s: &Main, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    // the chart's faint grid: a few rings and meridians round the pole star over her mirror
    let pole = k.p(195.0, 150.0);
    for r in [190.0, 330.0, 470.0] {
        dotted(&(0..120).map(|i| pole + Vec2::from_angle(i as f32 * TAU / 120.0 + now * 0.004) * r * m).collect::<Vec<_>>(), 7.0 * m, 0.7 * m, fade(SV, 0.12));
    }
    for i in 0..8 {
        let d = Vec2::from_angle(i as f32 * TAU / 8.0 + 0.2);
        dotted(&[pole + d * 120.0 * m, pole + d * 700.0 * m], 9.0 * m, 0.6 * m, fade(SV, 0.08));
    }
    let mut ev = top_bar(k, s, jw);
    // the road home: ten stars from her mirror over to the castle, gold once walked
    let lit = (s.kingdom.0 as usize * 10 / s.kingdom.1.max(1)).min(10);
    let castle = k.p(338.0, 132.0);
    let road: Vec<Vec2> = (0..10).map(|i| {
        let t = i as f32 / 9.0;
        let (a, c, b) = (k.p(204.0, 112.0), k.p(262.0, 62.0), k.p(316.0, 118.0));
        a * (1.0 - t) * (1.0 - t) + c * 2.0 * t * (1.0 - t) + b * t * t
    }).collect();
    for (i, w) in road.windows(2).enumerate() {
        if i + 1 < lit { draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.2 * m, fade(hex(0xffe39a), 0.8)) } else { dotted(w, 4.0 * m, 0.7 * m, fade(SV, 0.35)) }
    }
    for (i, &p) in road.iter().enumerate() {
        if i < lit {
            jw.glow(p, 12.0 * m, fade(hex(0xffe39a), 0.5));
            jewel::sparkle(p, 6.0 * m, 0.0, hex(0xfff1c4));
        } else {
            draw_circle(p.x, p.y, 1.8 * m, fade(SV, 0.6));
        }
    }
    jw.glow(castle, 46.0 * m, fade(hex(0xffe39a), 0.3));
    home(castle, 40.0 * m, 0.95, now);
    text_in(BODY, &format!("{}/{}", s.kingdom.0, s.kingdom.1), castle.x, castle.y + 26.0 * m, 10.0 * m, LBL);

    her(k, s, jw, bee, k.r(80.0, 96.0, 112.0, 184.0), k.r(196.0, 250.0, 170.0, 60.0), &mut ev);

    // the places: four constellations; the garden's is lit and linked, the rest are faint unlinked stars
    for (i, (p, name, lv)) in PLACES.into_iter().enumerate() {
        let c = k.p(if i % 2 == 0 { 104.0 } else { 286.0 }, if i < 2 { 382.0 } else { 548.0 });
        let open = lv.is_none();
        let pts: Vec<Vec2> = shape(p).iter().map(|&(x, y)| c + vec2(x, y) * m * 1.6).collect();
        if open {
            jw.glow(c, 80.0 * m, fade(LEAF, 0.18));
            for w in pts.windows(2) {
                draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.3 * m, fade(hex(0xc9f5dc), 0.8));
            }
        } else {
            for w in pts.windows(2) {
                dotted(w, 6.0 * m, 0.6 * m, fade(SV, 0.22));
            }
        }
        for (j, &q) in pts.iter().enumerate() {
            let tw = 0.75 + 0.25 * (now * 1.7 + j as f32 * 1.3 + i as f32).sin();
            if open {
                jw.glow(q, 12.0 * m, fade(LEAF, 0.5 * tw));
                jewel::sparkle(q, (if j == 0 { 9.0 } else { 6.0 }) * m * tw, 0.0, WHITE);
            } else {
                draw_circle(q.x, q.y, 1.8 * m, fade(SV, 0.45));
            }
        }
        let ly = c.y + 64.0 * m;
        text_in(DECO, name, c.x, ly, if open { 17.0 } else { 14.0 } * m, if open { CREAM } else { fade(SV, 0.4) });
        let hit = Rect::new(c.x - 70.0 * m, c.y - 50.0 * m, 140.0 * m, 110.0 * m);
        if let Some(lv) = lv {
            text_in(BODY, &format!("lights at lv {lv}"), c.x, ly + 15.0 * m, 10.5 * m, fade(LBL, 0.5));
            blocked(hit, &format!("these stars wake at lv {lv} ✨"));
        } else if tapped(hit) {
            ev = Some(Event::Garden);
        }
    }

    // the three bright stars of one line: focus, play, feed
    let (fc, pc, hc) = (k.p(70.0, 726.0), k.p(195.0, 712.0), k.p(320.0, 726.0));
    draw_line(fc.x, fc.y, pc.x, pc.y, 1.2 * m, fade(SV, 0.5));
    draw_line(pc.x, pc.y, hc.x, hc.y, 1.2 * m, fade(SV, 0.5));
    for (c, gem, icon, label, e) in [(fc, 4, Icon::Focus, "focus", Event::OpenFocus), (hc, 0, Icon::Feed, "feed", Event::OpenFeed)] {
        let pulse = 0.85 + 0.15 * (now * 2.0 + c.x).sin();
        jw.glow(c, 52.0 * m * pulse, fade(LIGHT_OF[gem], 0.55));
        jewel::sparkle(c, 64.0 * m * pulse, 0.0, fade(WHITE, 0.35));
        locket(jw, c, 28.0 * m, m, 1.0, None, true);
        icons::sigil_icon(jw, icon, c, 36.0 * m);
        text_in(BODY, label, c.x, c.y + 50.0 * m, 13.0 * m, SV);
        if tapped(round_hit(c, 40.0 * m)) {
            ev = Some(e);
        }
    }
    if s.energy > 0 {
        text_in(BODY, &format!("{}/10", s.energy), hc.x, hc.y + 65.0 * m, 10.5 * m, fade(LBL, 0.7));
    }
    let pulse = 0.85 + 0.15 * (now * 1.6).sin();
    jw.glow(pc, 120.0 * m * pulse, Color::new(0.94, 0.5, 0.68, 0.35));
    jewel::sparkle(pc, 120.0 * m * pulse, now * 6.0, fade(WHITE, 0.5));
    jewel::sparkle(pc, 90.0 * m, 45.0 + now * 6.0, fade(hex(0xffd0e3), 0.35));
    crate::moon(pc, 30.0 * m);
    ribbon(k.r(105.0, 766.0, 180.0, 42.0), &format!("Play · {}", s.level), 19.0 * m, m);
    if tapped(k.r(110.0, 640.0, 170.0, 170.0)) {
        ev = Some(Event::OpenLevel);
    }
    ev
}

// ---------------------------------------------------------------------------------------------------------------
// Take C: the homestead at night. A horizon with her little farm on it; the garden is lantern-lit, the cottage,
// cave and barn wait dark until their level. Her mirror stands in the grass in front, the road home in the sky.

fn hill(k: &Mock, base: f32, amp: f32, ph: f32, col: Color) {
    let m = k.m;
    let n = 48;
    let y = |i: usize| {
        let x = i as f32 / n as f32;
        base + amp * (x * 5.3 + ph).sin() + amp * 0.5 * (x * 11.0 + ph * 2.0).sin()
    };
    for i in 0..n {
        let (x0, x1) = (k.p(i as f32 * 400.0 / n as f32 - 5.0, 0.0).x, k.p((i + 1) as f32 * 400.0 / n as f32 - 5.0, 0.0).x);
        let (a, b) = (vec2(x0, k.p(0.0, y(i)).y), vec2(x1, k.p(0.0, y(i + 1)).y));
        let bottom = k.p(0.0, 900.0).y;
        draw_triangle(a, b, vec2(x1, bottom), col);
        draw_triangle(a, vec2(x1, bottom), vec2(x0, bottom), col);
    }
    let _ = m;
}

fn homestead(k: &Mock, s: &Main, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    // the moon over the farm
    let mc = k.p(300.0, 258.0);
    jw.glow(mc, 110.0 * m, Color::new(0.85, 0.82, 1.0, 0.22));
    draw_circle(mc.x, mc.y, 34.0 * m, hex(0xf4f1ff));
    draw_circle(mc.x + 8.0 * m, mc.y - 6.0 * m, 7.0 * m, hex(0xe0daf6));
    draw_circle(mc.x - 12.0 * m, mc.y + 10.0 * m, 4.5 * m, hex(0xe0daf6));
    let mut ev = top_bar(k, s, jw);
    way_home(k, jw, now, s.kingdom);

    // the far hill, then the near one the farm sits on
    hill(k, 452.0, 12.0, 0.4, hex(0x241a55));
    hill(k, 506.0, 6.0, 2.1, hex(0x1a1242));
    let ground = 506.0;
    for (i, (p, name, lv)) in PLACES.into_iter().enumerate() {
        let x = 56.0 + i as f32 * 93.0;
        let open = lv.is_none();
        let base = k.p(x, ground + [2.0, -3.0, 0.0, 4.0][i]);
        let ink = hex(0x0f0a26);
        let u = 1.5 * m;
        match p {
            Garden => {
                // a little fenced patch with sprouts, a lantern on a post glowing over it
                for j in 0..5 {
                    let fx = base.x + (j as f32 - 2.0) * 12.0 * u;
                    draw_line(fx, base.y, fx, base.y - 14.0 * u, 2.0 * u, ink);
                }
                draw_line(base.x - 26.0 * u, base.y - 9.0 * u, base.x + 26.0 * u, base.y - 9.0 * u, 1.6 * u, ink);
                for j in 0..4 {
                    let sx = base.x + (j as f32 - 1.5) * 12.0 * u;
                    let sw = (now * 1.2 + j as f32).sin() * 1.5 * u;
                    picture(Garden, vec2(sx + sw, base.y - 22.0 * u), 14.0 * u, LEAF);
                }
                let lamp = base + vec2(30.0, -40.0) * u;
                draw_line(lamp.x, lamp.y, lamp.x, base.y, 2.0 * u, ink);
                let fl = 0.85 + 0.15 * (now * 7.0).sin() * (now * 3.1).sin();
                jw.glow(lamp, 70.0 * u * fl, fade(LAMP, 0.55));
                draw_circle(lamp.x, lamp.y, 5.0 * u, LAMP);
            }
            Kitchen => {
                // a cottage with a chimney; its window dark until the kitchen wakes
                draw_rectangle(base.x - 24.0 * u, base.y - 30.0 * u, 48.0 * u, 30.0 * u, ink);
                draw_triangle(base + vec2(-30.0, -29.0) * u, base + vec2(30.0, -29.0) * u, base + vec2(0.0, -52.0) * u, ink);
                draw_rectangle(base.x + 12.0 * u, base.y - 52.0 * u, 7.0 * u, 16.0 * u, ink);
                draw_rectangle(base.x - 7.0 * u, base.y - 22.0 * u, 14.0 * u, 11.0 * u, fade(SV, 0.12));
            }
            Caves => {
                for j in 0..24 {
                    // a mound: the top half of a disc, sitting on the ground
                    let (a0, a1) = (std::f32::consts::PI * j as f32 / 24.0, std::f32::consts::PI * (j + 1) as f32 / 24.0);
                    let r = vec2(32.0, 30.0) * u;
                    draw_triangle(base, base + vec2(-a0.cos() * r.x, -a0.sin() * r.y), base + vec2(-a1.cos() * r.x, -a1.sin() * r.y), ink);
                }
                draw_circle(base.x, base.y - 9.0 * u, 10.0 * u, hex(0x06040f));
                draw_rectangle(base.x - 10.0 * u, base.y - 9.0 * u, 20.0 * u, 9.0 * u, hex(0x06040f));
            }
            Barn => {
                draw_rectangle(base.x - 22.0 * u, base.y - 30.0 * u, 44.0 * u, 30.0 * u, ink);
                draw_triangle(base + vec2(-26.0, -29.0) * u, base + vec2(26.0, -29.0) * u, base + vec2(0.0, -48.0) * u, ink);
                draw_line(base.x - 9.0 * u, base.y, base.x + 9.0 * u, base.y - 16.0 * u, 1.2 * u, fade(SV, 0.15));
                draw_line(base.x + 9.0 * u, base.y, base.x - 9.0 * u, base.y - 16.0 * u, 1.2 * u, fade(SV, 0.15));
            }
        }
        // a name sign at each place's foot; the garden's is lit
        let ly = k.p(0.0, ground + 24.0).y;
        text_in(BODY, name, base.x, ly, 13.0 * m, if open { CREAM } else { fade(SV, 0.4) });
        let hit = k.r(x - 44.0, ground - 60.0, 88.0, 100.0);
        if let Some(lv) = lv {
            text_in(BODY, &format!("lv {lv}"), base.x, ly + 14.0 * m, 10.0 * m, fade(LBL, 0.45));
            blocked(hit, &format!("no one's home there yet · lv {lv} ✨"));
        } else {
            jewel::sparkle(vec2(base.x - 30.0 * m, ly - 6.0 * m), 7.0 * m * (0.8 + 0.2 * (now * 2.0).sin()), 0.0, LAMP);
            if tapped(hit) {
                ev = Some(Event::Garden);
            }
        }
    }
    // fireflies drifting over the garden
    for j in 0..6 {
        let f = k.p(30.0 + 60.0 * jewel::hash(9100, j), 420.0 + 40.0 * jewel::hash(9101, j)) + vec2((now * 0.7 + j as f32).sin(), (now * 0.9 + j as f32 * 2.0).cos()) * 8.0 * m;
        let a = 0.5 + 0.5 * (now * 2.3 + j as f32 * 1.7).sin();
        jw.glow(f, 8.0 * m, fade(LAMP, 0.6 * a));
        draw_circle(f.x, f.y, 1.4 * m, fade(WHITE, a));
    }

    // her mirror in the grass, front left, her cloud beside it
    her(k, s, jw, bee, k.r(22.0, 562.0, 108.0, 176.0), k.r(146.0, 584.0, 216.0, 66.0), &mut ev);
    // three ways in, along the path at the bottom: focus, play, feed
    let fc = k.p(196.0, 704.0);
    let _ = fc;
    for (c, gem, icon, label, e) in [(k.p(178.0, 712.0), 4, Icon::Focus, "focus", Event::OpenFocus), (k.p(326.0, 712.0), 0, Icon::Feed, "feed", Event::OpenFeed)] {
        jw.glow(c, 40.0 * m, fade(LIGHT_OF[gem], 0.45));
        locket(jw, c, 24.0 * m, m, 1.0, None, true);
        icons::sigil_icon(jw, icon, c, 30.0 * m);
        text_in(BODY, label, c.x, c.y + 42.0 * m, 13.0 * m, SV);
        if tapped(round_hit(c, 36.0 * m)) {
            ev = Some(e);
        }
    }
    let play = k.r(36.0, 770.0, 318.0, 58.0);
    jw.glow(play.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, 0.25));
    ribbon(play, &format!("Play · {}", s.level), 24.0 * m, m);
    if tapped(play) {
        ev = Some(Event::OpenLevel);
    }
    ev
}

// ---------------------------------------------------------------------------------------------------------------
// The remix (round 5): A's layout; the places as generated chibi pictures (app/art/places, Animagine, from a
// layout guide) on a stepping-stone lane; the round rune compact for Play with Focus and Feed as round lockets;
// and the house notification dot.

thread_local! {
    static PLACE_TEX: [Texture2D; 4] = [
        include_bytes!("../../art/places/garden.png").as_slice(),
        include_bytes!("../../art/places/kitchen.png").as_slice(),
        include_bytes!("../../art/places/caves.png").as_slice(),
        include_bytes!("../../art/places/barn.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}

/// The house notification dot: a faceted rose gem bead with a lit facet and a glint, a ripple that rings out
/// from it every 2.4 s like a drop landing, and one tiny star orbiting it. `mark` is drawn on it ("?", "1"…).
pub fn notify_dot(jw: &Jewels, c: Vec2, r: f32, mark: &str, now: f32) {
    let bob = c + vec2(0.0, (now * 2.2).sin() * r * 0.08);
    let u = (now / 2.4).fract();
    draw_circle_lines(bob.x, bob.y, r * (1.0 + 1.3 * u), r * 0.12 * (1.0 - u), fade(hex(0xffb3cf), 0.8 * (1.0 - u)));
    jw.glow(bob, r * 2.6, fade(ROSE, 0.55));
    // a brilliant cut seen from above: an octagonal girdle in a dark bezel, its crown facets, a bright table
    let rot = 22.5 + (now * 0.5).sin() * 4.0; // it tilts a hair, so the light moves over the facets
    draw_poly(bob.x, bob.y, 8, r * 1.16, rot, hex(0x7a1d47));
    draw_poly(bob.x, bob.y, 8, r, rot, hex(0xc93a76));
    let v = |i: usize, rr: f32| bob + Vec2::from_angle((rot + 45.0 * i as f32).to_radians()) * rr;
    for i in 0..8 {
        // each crown facet: lit from the top left, darker round the bottom right
        let lit = (Vec2::from_angle((rot + 45.0 * i as f32 + 22.5).to_radians()).dot(vec2(-0.6, -0.8)) + 1.0) / 2.0;
        draw_triangle(v(i, r), v(i + 1, r), v(i, r * 0.56), mix(hex(0x9e2a5c), hex(0xff8fbb), lit));
        draw_triangle(v(i + 1, r), v(i + 1, r * 0.56), v(i, r * 0.56), mix(hex(0xb8316c), hex(0xffa9c9), lit));
    }
    draw_poly(bob.x, bob.y, 8, r * 0.56, rot, hex(0xf2669f)); // the table
    draw_poly_lines(bob.x, bob.y, 8, r * 0.56, rot, r * 0.06, fade(hex(0xffd0e3), 0.7));
    draw_poly_lines(bob.x, bob.y, 8, r, rot, r * 0.07, fade(hex(0xffd0e3), 0.55));
    draw_circle(bob.x - r * 0.42, bob.y - r * 0.46, r * 0.13, fade(WHITE, 0.95)); // the glint
    jewel::sparkle(bob + vec2(-r * 0.42, -r * 0.46), r * 0.7 * (0.6 + 0.4 * (now * 3.0).sin().max(0.0)), 0.0, fade(WHITE, 0.9));
    if !mark.is_empty() {
        text_in(BODY, mark, bob.x + r * 0.04, bob.y + r * 0.5, r * 1.35, Color::new(0.48, 0.07, 0.25, 0.6));
        text_in(BODY, mark, bob.x, bob.y + r * 0.45, r * 1.35, WHITE);
    }
    let orbit = bob + Vec2::from_angle(now * 2.0) * vec2(r * 1.7, r * 1.15);
    jewel::sparkle(orbit, r * 0.55 * (0.7 + 0.3 * (now * 5.0).sin()), now * 90.0, WHITE);
}

/// A round action locket: a gem-lit silver locket of radius `r` with its sigil and a ring of tiny stars turning
/// round it, `label` under. Returns whether it was tapped.
fn action(jw: &Jewels, c: Vec2, r: f32, gem: usize, label: &str, m: f32, now: f32, inside: &dyn Fn(Vec2)) -> bool {
    let breathe = 0.9 + 0.1 * (now * 1.8 + c.x * 0.01).sin();
    jw.glow(c, r * 2.2 * breathe, fade(LIGHT_OF[gem], 0.5));
    for i in 0..8 {
        let q = c + Vec2::from_angle(i as f32 * TAU / 8.0 + now * 0.35) * (r + 9.0 * m);
        draw_circle(q.x, q.y, if i % 2 == 0 { 1.6 } else { 1.0 } * m, fade(WHITE, 0.55 + 0.35 * (now * 2.0 + i as f32).sin()));
    }
    draw_circle(c.x, c.y, r + 3.0 * m, FRAME);
    draw_circle(c.x, c.y, r + 1.5 * m, SILVER_PALE);
    draw_circle(c.x, c.y, r - 1.0 * m, mix(NIGHT_FACE, GEMS[gem], 0.28));
    draw_circle(c.x - 0.2 * r, c.y - 0.25 * r, r * 0.66, fade(mix(NIGHT_FACE, GEMS[gem], 0.45), 0.9));
    draw_circle_lines(c.x, c.y, r - 5.0 * m, 0.9 * m, fade(LIGHT_OF[gem], 0.6));
    inside(c);
    draw_arc(c.x, c.y, 32, r - 4.0 * m, 200.0, 2.2 * m, 55.0, fade(WHITE, 0.55)); // its shine
    text_in(BODY, label, c.x, c.y + r + 24.0 * m, if r > 50.0 * m { 16.0 } else { 14.0 } * m, SV);
    tapped(round_hit(c, r + 10.0 * m))
}

fn remix(k: &Mock, s: &Main, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = top_bar(k, s, jw);
    let kingdom = std::env::var("SIGILS_HOME").ok().and_then(|v| v.parse().ok()).map_or(s.kingdom, |w| (w, s.kingdom.1)); // prototype hook
    road_home(k, jw, now, kingdom);
    let mir = k.r(118.0, 152.0, 154.0, 262.0);
    looking_glass(jw, bee, mir, m, now);
    let say = k.r(262.0, 300.0, 122.0, 72.0);
    let lines = journal::wrap(SCRIPT, s.wish, 14.0 * m, say.w - 20.0 * m);
    let words: Vec<&str> = lines.iter().map(String::as_str).collect();
    cloud(k, say, &words, say.y + (say.h - 19.0 * m * words.len() as f32) / 2.0 + 8.0 * m, her_face().unwrap_or(mir.center()), now);
    if s.ask {
        // today's question: her cream page tucked into the mirror frame, the gem dot on its corner
        let pc = vec2(mir.x - 2.0 * m, mir.bottom() - 26.0 * m) + vec2(0.0, (now * 1.6).sin() * 1.5 * m);
        let pts = [pc + vec2(-16.0, 14.0) * m, pc + vec2(14.0, 18.0) * m, pc + vec2(18.0, -14.0) * m, pc + vec2(-12.0, -18.0) * m];
        draw_triangle(pts[0], pts[1], pts[2], hex(0xfffaf0));
        draw_triangle(pts[0], pts[2], pts[3], hex(0xf6e8f4));
        for i in 0..3 {
            let y = -6.0 + i as f32 * 7.0;
            draw_line(pc.x - 9.0 * m, pc.y + y * m, pc.x + 9.0 * m, pc.y + (y + 1.5) * m, 0.8 * m, fade(hex(0xd8b4e2), 0.8));
        }
        notify_dot(jw, pc + vec2(17.0, -17.0) * m, 9.5 * m, "?", now);
        if tapped(Rect::new(pc.x - 28.0 * m, pc.y - 34.0 * m, 60.0 * m, 60.0 * m)) {
            ev = Some(Event::OpenJournal);
        }
    }
    if ev.is_none() {
        blocked(mir, "my wardrobe is still being sewn ✨");
    }

    // the lane: stepping stones winding past the four places, lit as far as the garden
    let ground = 548.0;
    let lane = |x: f32| k.p(x, ground + 6.0 + 4.0 * (x * 0.045).sin());
    for j in 0..23 {
        let x = 12.0 + j as f32 * 16.5;
        let p = lane(x);
        let lit = x < 100.0;
        draw_ellipse(p.x, p.y, 5.5 * m, 2.6 * m, 0.0, if lit { fade(hex(0xe9e2ff), 0.55) } else { fade(SV, 0.16) });
    }
    PLACE_TEX.with(|tex| {
        for (i, (p, name, lv)) in PLACES.into_iter().enumerate() {
            let x = 56.0 + i as f32 * 93.0;
            let open = lv.is_none();
            let t = &tex[i];
            let w = 84.0 * m;
            let h = w * t.height() / t.width();
            let base = k.p(x, ground);
            let bob = if open { (now * 1.5).sin() * 1.2 * m } else { 0.0 };
            if open {
                jw.glow(base - vec2(0.0, h * 0.45), 70.0 * m, fade(LEAF, 0.22));
            }
            // asleep: drawn in the night's colours, as the place looks before anyone lives there
            let tint = if open { WHITE } else { Color::new(0.36, 0.33, 0.62, 1.0) };
            draw_texture_ex(t, base.x - w / 2.0, base.y - h + bob, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
            if open {
                if let Garden = p {
                    // its lantern is lit and flickers, and fireflies drift over the bed
                    let lamp = base + vec2(26.0, -h * 0.74 + bob / m) * vec2(m, 1.0);
                    let fl = 0.85 + 0.15 * (now * 7.0).sin() * (now * 3.1).sin();
                    jw.glow(lamp, 36.0 * m * fl, fade(LAMP, 0.6));
                    for j in 0..5 {
                        let f = base + vec2(-30.0 + 50.0 * jewel::hash(9200, j), -h * (0.5 + 0.5 * jewel::hash(9201, j))) * vec2(m, 1.0)
                            + vec2((now * 0.7 + j as f32).sin(), (now * 0.9 + j as f32 * 2.0).cos()) * 6.0 * m;
                        let a = 0.5 + 0.5 * (now * 2.3 + j as f32 * 1.7).sin();
                        jw.glow(f, 7.0 * m, fade(LAMP, 0.7 * a));
                        draw_circle(f.x, f.y, 1.3 * m, fade(WHITE, a));
                    }
                }
            } else {
                // a sleeping crescent over its roof
                let mc = base + vec2(26.0 * m, -h - 4.0 * m) + vec2(0.0, (now * 1.1 + i as f32).sin() * 2.0 * m);
                crate::moon(mc, 7.0 * m);
            }
            let ly = k.p(0.0, ground + 30.0).y;
            text_in(DECO, name, base.x, ly, 13.0 * m, if open { CREAM } else { fade(SV, 0.45) });
            let hit = Rect::new(base.x - 44.0 * m, base.y - h - 10.0 * m, 88.0 * m, h + 50.0 * m);
            if let Some(lv) = lv {
                text_in(BODY, &format!("wakes at lv {lv}"), base.x, ly + 15.0 * m, 10.0 * m, fade(LBL, 0.5));
                blocked(hit, &format!("no one lives here yet · lv {lv} ✨"));
            } else {
                jewel::sparkle(vec2(base.x - text_w(DECO, name, 13.0 * m) / 2.0 - 9.0 * m, ly - 5.0 * m), 6.0 * m * (0.8 + 0.2 * (now * 2.0).sin()), 0.0, LAMP);
                if tapped(hit) {
                    ev = Some(Event::Garden);
                }
            }
        }
    });

    // the vanity top, and on it: focus, the Play compact with its runes, feed
    let ty = 812.0;
    let (t0, t1) = (k.p(8.0, ty), k.p(382.0, ty));
    jw.glow((t0 + t1) / 2.0, 200.0 * m, Color::new(0.79, 0.72, 1.0, 0.1));
    draw_rectangle(t0.x, t0.y, t1.x - t0.x, 10.0 * m, hex(0x2a1d5e));
    draw_rectangle(t0.x, t0.y + 10.0 * m, t1.x - t0.x, k.p(0.0, 900.0).y - t0.y, hex(0x1a1040));
    jewel::silver_line(t0, t1, 3.0 * m);
    jewel::silver_line(k.p(8.0, ty + 10.0), k.p(382.0, ty + 10.0), 1.0 * m);

    let fc = k.p(64.0, 728.0);
    if action(jw, fc, 34.0 * m, 4, "focus", m, now, &|c| icons::sigil_icon(jw, Icon::Focus, c, 40.0 * m)) {
        ev = Some(Event::OpenFocus);
    }
    if s.seal {
        notify_dot(jw, fc + vec2(26.0, -26.0) * m, 9.0 * m, "", now); // a finished session's seal waits
    }
    let hc = k.p(326.0, 728.0);
    let energy = s.energy;
    if action(jw, hc, 34.0 * m, 0, "feed", m, now, &|c| star_heart(jw, c + vec2(0.0, -1.0) * m, 0.62 * m, energy, &|_| 0.0, now)) {
        ev = Some(Event::OpenFeed);
    }
    // Play: the same locket, bigger, the six runes turning round the moon inside it; a pink halo marks it the main way in
    let pc = k.p(195.0, 702.0);
    let pr = 62.0 * m;
    jw.glow(pc, (150.0 + 12.0 * (now * 1.4).sin()) * m, Color::new(0.94, 0.5, 0.68, 0.22));
    let level = s.level;
    if action(jw, pc, pr, 5, &format!("play · {level}"), m, now, &|c| {
        dotted(&(0..72).map(|i| c + Vec2::from_angle(i as f32 * TAU / 72.0 - now * 0.08) * (pr - 13.0 * m)).collect::<Vec<_>>(), 4.0 * m, 0.7 * m, fade(SV, 0.55));
        for i in 0..6 {
            let q = c + Vec2::from_angle(i as f32 * TAU / 6.0 - TAU / 4.0 + now * 0.12) * (pr - 13.0 * m);
            jw.glow(q, 16.0 * m, fade(GEMS[i], 0.55));
            jw.draw(i as u8, q, 9.0 * m, now, 4200 + i as u32, Pose::default());
        }
        jw.glow(c, 34.0 * m, Color::new(0.85, 0.82, 1.0, 0.35));
        crate::moon(c, 19.0 * m);
    }) {
        ev = Some(Event::OpenLevel);
    }
    ev
}

// ---------------------------------------------------------------------------------------------------------------
// The way home, remade (round 6): generated chibi cloud isles and the castle (app/art/sky), a thread of gold stars
// along the walked road with a shimmer running up it, a rose wish-star where she is, and the next isle beckoning.

thread_local! {
    static SKY_TEX: [Texture2D; 5] = [
        include_bytes!("../../art/sky/isle-lantern.png").as_slice(),
        include_bytes!("../../art/sky/isle-flowers.png").as_slice(),
        include_bytes!("../../art/sky/isle-moon.png").as_slice(),
        include_bytes!("../../art/sky/isle-sign.png").as_slice(),
        include_bytes!("../../art/sky/castle.png").as_slice(),
    ]
    .map(|b| Texture2D::from_file_with_format(b, Some(ImageFormat::Png)));
}
const GOLD: Color = hex(0xffe39a);

/// The ten isles' places on the road (the same curve as `way_home`): up the left of the sky, over the mirror.
fn road_at(k: &Mock) -> [Vec2; 11] {
    let (p0, p1, p2, p3) = (k.p(34.0, 420.0), k.p(-8.0, 100.0), k.p(170.0, 44.0), k.p(300.0, 92.0));
    let bez = |t: f32| {
        let u = 1.0 - t;
        p0 * u * u * u + p1 * 3.0 * u * u * t + p2 * 3.0 * u * t * t + p3 * t * t * t
    };
    let curve: Vec<Vec2> = (0..=200).map(|j| bez(j as f32 / 200.0)).collect();
    let mut run = vec![0.0f32];
    for w in curve.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).length());
    }
    std::array::from_fn(|i| curve[run.iter().position(|&d| d >= run[200] * i as f32 / 10.0).unwrap_or(200)])
}

pub fn road_home(k: &Mock, jw: &Jewels, t: f32, (wins, total): (u32, usize)) {
    let m = k.m;
    let lit = (wins as usize * 10 / total.max(1)).min(10);
    let at = road_at(k);
    let drift = |i: usize| vec2((t * 0.5 + i as f32 * 1.9).sin() * 1.5, (t * 0.8 + i as f32 * 1.3).sin() * 2.5) * m;
    let isle = |i: usize| at[i] + drift(i);
    SKY_TEX.with(|tex| {
        // the road: walked, a thread of gold stars with a shimmer running up it; ahead, faint dots
        let shimmer = (t / 3.0).fract() * lit.max(1) as f32; // where the running light is, in isles
        for i in 0..10 {
            let (a, b) = (isle(i), if i == 9 { at[10] + vec2(30.0, 12.0) * m } else { isle(i + 1) });
            if i + 1 < lit {
                for j in 0..7 {
                    let u = (j as f32 + 0.5) / 7.0;
                    let q = a.lerp(b, u) + vec2(0.0, (u * std::f32::consts::PI).sin() * -4.0 * m); // a little arc
                    let near = (1.0 - ((i as f32 + u) - shimmer).abs() * 1.6).max(0.0);
                    let tw = 0.55 + 0.25 * (t * 3.0 + (i * 7 + j) as f32 * 1.7).sin() + 0.6 * near;
                    jw.glow(q, (5.0 + 8.0 * near) * m, fade(GOLD, 0.5 * tw));
                    jewel::sparkle(q, (2.6 + 3.5 * near) * m, 0.0, fade(hex(0xfff6d8), tw.min(1.0)));
                }
            } else {
                dotted(&[a, b], 5.0 * m, 0.8 * m, fade(SV, 0.28));
            }
        }
        // the isles, smaller as they climb into the distance; every other one mirrored
        for i in 0..10 {
            let tx = &tex[i % 4];
            let w = (44.0 - 1.4 * i as f32) * m;
            let h = w * tx.height() / tx.width();
            let c = isle(i);
            let on = i < lit;
            let next = i == lit;
            if on {
                jw.glow(c + vec2(0.0, h * 0.15), w * 0.9, fade(GOLD, 0.35));
            } else if next {
                jw.glow(c, w * (0.8 + 0.15 * (t * 2.2).sin()), Color::new(0.79, 0.72, 1.0, 0.35)); // the next one beckons
            }
            let tint = if on { WHITE } else if next { Color::new(0.62, 0.58, 0.88, 1.0) } else { Color::new(0.4, 0.37, 0.7, 0.85) };
            draw_texture_ex(tx, c.x - w / 2.0, c.y - h * 0.62, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: i % 2 == 1, ..Default::default() });
            if on {
                // its little thing on top (a lantern star, flowers, the moon, the sign) catches the light
                let top = c + vec2(0.0, -h * 0.55);
                jewel::sparkle(top + vec2(if i % 2 == 1 { -5.0 } else { 5.0 }, -3.0) * m, 4.5 * m * (0.5 + 0.5 * (t * 2.6 + i as f32).sin()).max(0.15), 0.0, WHITE);
            }
        }
        // where she is: a rose wish-star over the last isle walked (or waiting at the first)
        let here = isle(lit.saturating_sub(1)) + vec2(0.0, -30.0 * m + (t * 2.0).sin() * 2.5 * m);
        jw.glow(here, 22.0 * m, fade(ROSE, 0.7));
        jewel::sparkle(here, 12.0 * m, t * 20.0, hex(0xffd0e3));
        jewel::sparkle(here, 7.0 * m, 45.0 + t * 20.0, WHITE);

        // the castle: brighter the further she's come, a few sparkles drifting round its towers
        let castle = &tex[4];
        let cw = 70.0 * m;
        let ch = cw * castle.height() / castle.width();
        let cc = at[10] + vec2(30.0, 22.0) * m + vec2(0.0, (t * 0.6).sin() * 2.0 * m);
        let warm = 0.25 + 0.5 * lit as f32 / 10.0;
        jw.glow(cc, (60.0 + 40.0 * lit as f32 / 10.0) * m, fade(GOLD, warm));
        draw_texture_ex(castle, cc.x - cw / 2.0, cc.y - ch * 0.7, WHITE, DrawTextureParams { dest_size: Some(vec2(cw, ch)), ..Default::default() });
        for j in 0..4 {
            let a = t * 0.4 + j as f32 * TAU / 4.0;
            let q = cc + vec2(a.cos() * 34.0, -ch / m * 0.35 + a.sin() * 14.0) * m;
            jewel::sparkle(q, 4.0 * m * (0.5 + 0.5 * (t * 2.0 + j as f32 * 1.6).sin()).max(0.1), 0.0, fade(GOLD, 0.9));
        }
        text_in(DECO, &format!("{wins} / {total}"), cc.x, cc.y + ch * 0.38, 11.0 * m, fade(CREAM, 0.85));
    });
}

// ---------------------------------------------------------------------------------------------------------------
// The looking glass (round 7): her mirror as a generated stained-crystal frame (app/art/sky/mirror-frame.png) over
// night glass with drifting cloud wisps, twinkling stars and a glint that sweeps across now and then.

thread_local! {
    static FRAME_TEX: Texture2D = Texture2D::from_file_with_format(include_bytes!("../../art/sky/mirror-frame.png"), Some(ImageFormat::Png));
}
/// Where the glass sits inside the frame picture, as fractions of it (measured from the cut).
const HOLE: (f32, f32, f32, f32) = (0.1119, 0.0932, 0.7761, 0.8682);

/// Her mirror with `r` the glass: the frame is fitted round it, so `r` stays what her rig and her face hang off.
pub fn looking_glass(jw: &Jewels, bee: &bumbleina::Rig, r: Rect, m: f32, t: f32) {
    let fw = r.w / HOLE.2;
    let fh = r.h / HOLE.3;
    let f = Rect::new(r.x - HOLE.0 * fw, r.y - HOLE.1 * fh, fw, fh);
    jw.glow(r.center(), r.w * 1.0, Color::new(0.79, 0.72, 1.0, 0.28));
    // the glass: lit from the middle, a touch bigger than the hole so no edge shows
    let g = Rect::new(r.x - 4.0 * m, r.y - 6.0 * m, r.w + 8.0 * m, r.h + 8.0 * m);
    let pts = lancet_pts(g);
    let c = pts.iter().fold(Vec2::ZERO, |a, &p| a + p) / pts.len() as f32;
    let v = |p: Vec2, col: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col);
    let mut vertices = vec![v(c, MIRROR_LIT)];
    vertices.extend(pts.iter().map(|&p| v(p, MIRROR_DARK)));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    // cloud wisps drifting slowly across behind her, fading in and out so they never cross the frame
    for i in 0..3 {
        let u = (t * 0.012 * (1.0 + i as f32 * 0.4) + jewel::hash(7800, i)) % 1.0;
        let a = (u * std::f32::consts::PI).sin().powi(2) * 0.09;
        let p = r.point() + vec2(r.w * (0.25 + 0.5 * u), r.h * (0.3 + 0.22 * i as f32));
        for (dx, rr) in [(-0.1, 0.07), (0.0, 0.1), (0.1, 0.07)] {
            draw_circle(p.x + dx * r.w, p.y, rr * r.w, Color::new(0.86, 0.82, 1.0, a));
        }
    }
    for i in 0..12 {
        let p = r.point() + vec2(r.w * (0.1 + 0.8 * jewel::hash(7700, i)), r.h * (0.08 + 0.6 * jewel::hash(7701, i)));
        let tw = 0.5 + 0.5 * (t * 1.7 + i as f32 * 2.1).sin();
        draw_circle(p.x, p.y, (0.7 + 0.8 * tw) * m, fade(WHITE, 0.3 + 0.45 * tw));
        if i % 4 == 0 {
            jewel::sparkle(p, 4.0 * m * tw, 0.0, fade(WHITE, 0.6 * tw));
        }
    }
    bee.draw(vec2(r.center().x, r.bottom() - r.h * 10.0 / 190.0), r.h * 140.0 / 190.0, t, false);
    // the glint: a soft diagonal band sweeping across the glass every 7 s
    let u = (t / 7.0).fract() * 1.6 - 0.5;
    {
        let a = r.point() + vec2(r.w * u, 0.0);
        for (off, wd, al) in [(0.0, 16.0, 0.08), (0.12, 6.0, 0.1)] {
            let p0 = a + vec2(r.w * off, r.h * 0.05);
            let p1 = p0 + vec2(r.w * 0.5, r.h * 0.6);
            if p0.x > r.x + 8.0 * m && p1.x < r.right() - 8.0 * m {
                draw_line(p0.x, p0.y, p1.x, p1.y, wd * m, fade(WHITE, al)); // only while it's wholly on the glass
            }
        }
    }
    FRAME_TEX.with(|tx| draw_texture_ex(tx, f.x, f.y, WHITE, DrawTextureParams { dest_size: Some(vec2(f.w, f.h)), ..Default::default() }));
    // the heart at the tip glows, and light catches the crystals now and then
    let tip = vec2(f.center().x, f.y + f.h * 0.025);
    jw.glow(tip, 24.0 * m, Color::new(1.0, 0.55, 0.75, 0.3 + 0.12 * (t * 1.6).sin()));
    for (i, (fx, fy)) in [(0.16, 0.3), (0.84, 0.3), (0.06, 0.62), (0.94, 0.62), (0.5, 0.05)].into_iter().enumerate() {
        let a = (t * 0.9 + i as f32 * 1.37).sin().max(0.0).powi(6);
        if a > 0.05 {
            jewel::sparkle(vec2(f.x + f.w * fx, f.y + f.h * fy), 9.0 * m * a, 0.0, fade(WHITE, a));
        }
    }
}
