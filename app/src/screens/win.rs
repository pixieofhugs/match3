//! "Win" (#363, #406, from main.rs): the spell cast, its stamps, the road home and Next level.
use super::*;

/// The spare sparks (one bonus mana per leftover move, #853) counting up from 0 as the last stamp lands.
pub(crate) fn win_reward(moves_left: u32, t: f32) -> f32 {
    (moves_left as f32 * screen::win(t, 1.2, 0.22)).round()
}

#[cfg(test)]
mod win_reward_tests {
    use super::win_reward;

    #[test]
    fn counts_up_only_after_the_last_stamp() {
        assert_eq!(win_reward(7, 1.2), 0.0);
        assert_eq!(win_reward(7, 1.42), 7.0);
        assert_eq!(win_reward(7, 3.0), 7.0);
    }
}

#[cfg(test)]
mod stamp_sound_tests {
    use super::stamps_crossed;

    #[test]
    fn each_stamp_rings_once_as_the_clock_passes_it() {
        let mut rang = Vec::new();
        let mut prev = 0.0;
        for f in 1..=120 {
            let t = f as f32 / 60.0;
            rang.extend(stamps_crossed(prev, t, 4));
            prev = t;
        }
        assert_eq!(rang, [0, 1, 2, 3]);
        assert!(stamps_crossed(0.5, 2.0, 4).len() == 4 && stamps_crossed(2.0, 2.1, 4).is_empty());
    }
}

/// "Win" (#363): the spell draws itself and goes off at `t` 0.45, what it made stamps into its socket, then the road
/// home, Next level, the plant and garden lockets and Bumbleina's wave. `kingdom` is levels won and levels there are.
pub(crate) fn draw(pl: &Play, b: &Board, kingdom: (u32, usize), paid: (Option<coven_meta::garden::Species>, [u32; 6]), art: [&plants::Plants; 3], jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // the won seed as its sprout, for the "plant <crop>" locket
    let sprout = |s: coven_meta::garden::Species, at: Vec2, h: f32| screens::pot_sheet::draw_stage(art, coven_meta::garden::Bud::Plant(s), plants::Stage::Sprout, at + vec2(0.0, h * 0.12), h);
    let t = win_pin().unwrap_or(pl.end_t);
    let (w, h) = (screen_width(), screen_height());
    let fade_in = (t / 0.35).min(1.0);
    backdrop(SCRIM_DEEP.with_alpha(0.88 * screen::out(screen::win(t, 0.0, 0.3))));
    let frame = k.r(14.0, 92.0, 362.0, 664.0);
    if !screen::reduced() {
        win_lights(jw, b, pl.game.h, frame, t, now, m);
    }
    popup_frame(frame, m);
    stage::part(8, Rect::new(0.0, 0.0, w, h));
    let (c, rad, b) = (k.p(195.0, 226.0), 96.0 * m, t - 0.45); // b: time since the spell went off
    let flare = if b > 0.0 { 1.0 + 0.6 * (1.0 - b / 0.6).max(0.0) } else { 0.6 }; // short until it goes, then back to full length
    for i in 0..15 {
        let a0 = (i as f32 * 24.0).to_radians() + now * TAU / 60.0;
        let (a, a1) = (Vec2::from_angle(a0), Vec2::from_angle(a0 + 8f32.to_radians()));
        draw_triangle(c, c + a * 260.0 * m * flare, c + a1 * 260.0 * m * flare, fade(SILVER, 0.14 * fade_in));
    }
    screens::spell(jw, c, rad, 10, ((t / 0.045) as usize).min(10), screens::Spell::Lit, now, m);
    if b > 0.0 {
        let cream = |a: f32| CREAM_GLOW.with_alpha(a);
        jw.glow(c, rad * 2.4, cream(0.75 * (1.0 - b / 0.5).max(0.0)));
        for ring in 0..3 {
            let u = ((b - ring as f32 * 0.14) / 0.9).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                draw_circle_lines(c.x, c.y, rad * (1.0 + 1.5 * u), 4.0 * m * (1.0 - u), cream(1.0 - u));
            }
        }
        let u = (b / 1.3).min(1.0);
        for i in 0..12 {
            let p = c + Vec2::from_angle(i as f32 * TAU / 12.0 + b * 0.5) * rad * (0.9 + 1.2 * u);
            jw.glow(p, 14.0 * m, fade(GEMS[i % 6], 0.8 * (1.0 - u)));
            jewel::sparkle(p, 7.0 * m * (1.0 - u), 0.0, WHITE);
        }
        let pop = keys((b / 0.5).min(1.0), &[(0.0, 0.0), (0.55, 1.25), (0.8, 0.95), (1.0, 1.0)]);
        jewel::sparkle(c, 46.0 * m * pop * (0.92 + 0.08 * (now * 3.0).sin()), 0.0, CREAM);
    }
    stage::part(1, k.r(60.0, 340.0, 270.0, 44.0));
    text(Style::PopupTitle, "spell cast!", k.p(195.0, 372.0), 0.5);
    // what it made: the seed as a seed packet in its rarity ring, the top two mana colours, and the spare sparks its leftover moves paid as bonus mana (#853)
    let mut loot: Vec<(Option<u8>, String)> = Vec::new();
    if let Some(s) = paid.0 {
        loot.push((Some(screens::pot_sheet::RARITY_GEM[s.rarity() as usize]), format!("{} seed", s.name())));
    }
    let mut top: Vec<usize> = (0..6).filter(|&g| paid.1[g] > 0).collect();
    top.sort_by_key(|&g| std::cmp::Reverse(paid.1[g]));
    loot.extend(top.iter().take(2).map(|&g| (Some(g as u8), format!("×{}", paid.1[g]))));
    if pl.game.moves_left > 0 {
        loot.push((None, String::new())); // its label counts up below
    }
    let n = loot.len() as f32;
    // a species without art keeps its rarity gem and the Seeds icon
    let seeded = paid.0.filter(|&s| screens::pot_sheet::has_art(coven_meta::garden::Bud::Plant(s)));
    let rang = stamps_crossed(STAMPED.replace(t), t, loot.len());
    for (j, (gem, label)) in loot.iter().enumerate() {
        let slot = k.p(195.0 + (j as f32 - (n - 1.0) / 2.0) * 78.0, 428.0);
        let p = slot;
        stage::plain();
        if t >= 0.36 {
            draw_circle(p.x, p.y, 23.0 * m, fade(OUTLINE, 0.35));
            draw_circle_lines(p.x, p.y, 23.0 * m, 1.8 * m, fade(SILVER, 0.35));
        }
        // each stamps in (part 2 + j), then a gold ring and sparks mark its landing
        stage::part(2 + j, Rect::new(p.x - 40.0 * m, p.y - 30.0 * m, 80.0 * m, 80.0 * m));
        draw_circle(p.x, p.y, 23.0 * m, OUTLINE);
        match (j, seeded, gem) {
            (0, Some(s), Some(g)) => {
                draw_circle_lines(p.x, p.y, 23.0 * m, 2.6 * m, GEMS[*g as usize]);
                // a seed packet with the plant printed on its front, not the grown plant (#659)
                // drawn 4k up so its rounded corners stay inside the 23 px ring
                let k = 0.36 * m;
                let q = p - vec2(0.0, 4.0 * k);
                screens::bloom::packet(jw, q, k, *g, now);
                screens::pot_sheet::draw_stage(art, coven_meta::garden::Bud::Plant(s), plants::Stage::Bloom, q + vec2(0.0, 46.0 * k), 45.0 * k);
            }
            _ => draw_circle_lines(p.x, p.y, 23.0 * m, 1.8 * m, SILVER),
        }
        match gem {
            Some(_) if j == 0 && seeded.is_some() => {}
            Some(g) => jw.draw(*g, p, 12.0 * m, now, 4320 + j as u32, Pose::default()),
            None => icon::draw(Icon::Sparkle, p, 34.0 * m, WHITE),
        }
        // the reward counts up from 0 as the last stamp lands
        let shown = if gem.is_none() { format!("+{} spare sparks", win_reward(pl.game.moves_left, t)) } else { label.clone() };
        text(Style::Label.px(13.0 * m).fit(&shown, 74.0 * m).tint(if gem.is_none() { CREAM } else { LABEL }), &shown, vec2(slot.x, slot.y + 40.0 * m), 0.5);
        stage::plain();
        let st = 0.72 + 0.16 * j as f32;
        let land = screen::win(t, st + 0.2, 0.3);
        if !screen::reduced() && land > 0.0 && land < 1.0 {
            let k = 1.8 * m; // the mock's canvas px
            draw_circle_lines(p.x, p.y, (10.0 + 30.0 * land) * k, 2.0 * m, fade(GLOW_GOLD, 1.0 - land));
            for i in 0..6 {
                let q = p + Vec2::from_angle(i as f32 * TAU / 6.0) * (8.0 + 26.0 * screen::out(land)) * k;
                jewel::sparkle(q, 3.2 * (1.0 - land) * k, 0.0, fade(GLOW_GOLD, 1.0 - land));
            }
        }
        // the star sound as each stamp lands
        if !screen::reduced() && rang.contains(&j) {
            sfx::play("power-made-star");
        }
    }
    stage::part(6, k.r(56.0, 490.0, 278.0, 50.0));
    screens::cloud_road(jw, k.p(56.0, 0.0).x, k.p(286.0, 0.0).x, k.p(0.0, 512.0).y, m, kingdom, now);
    stage::part(7, k.r(14.0, 560.0, 362.0, 200.0));
    // 14 px below the spec's 560, so the road's count (baseline 543) isn't crowded by the plate (#366)
    let next = k.r(36.0, 574.0, 318.0, 62.0);
    let next = Plate::new(next, "next level", Gem::VIOLET).draw(jw);

    // plant: the won seed's sprout, mint; garden: the castle the way home leads to, rose
    let plant = paid.0.map_or("plant".to_string(), |s| format!("plant {}", s.name()));
    let sow = if paid.0.is_some_and(|s| s.grows_in_caves()) { Event::OpenCaves } else { Event::OpenPot };
    let lockets = [(56.0, plant, sow), (140.0, "garden".to_string(), Event::Garden)].map(|(x, label, ev)| {
        let c = k.p(x, 690.0);
        screens::locket(jw, c, 27.0 * m, m, 1.0, Some(if x < 100.0 { LIGHT[3] } else { PINK }), true);
        match (x < 100.0, seeded) {
            (true, Some(s)) => sprout(s, c, 95.0 * m),
            (true, None) => icon::draw(Icon::Seeds, c, 46.0 * m, WHITE),
            _ => screens::road::castle_icon(c, 42.0 * m),
        }
        // a long name shrinks to fit about 100 mock px
        text(Style::CharmLabel.px(13.0 * m).fit(&label, 100.0 * m), &label, vec2(c.x, c.y + 46.0 * m), 0.5);
        (Rect::new(c.x - 34.0 * m, c.y - 30.0 * m, 68.0 * m, 78.0 * m), ev)
    });

    stage::part(8, Rect::new(0.0, 0.0, w, h));
    // Bumbleina fades in where she rests, at the bottom right (inside the card, never crossing its border), waves, and says so in her cloud
    let appear = ((t - 0.25) / 0.4).clamp(0.0, 1.0);
    chibi::draw_tinted(bee.art, chibi::Act::Win, k.r(268.0, 640.0, 96.0, 108.0), fade(WHITE, appear));
    if t > 1.2 {
        let say = k.r(172.0, 650.0, 100.0, 50.0);
        screens::cloud(&k, say, &["we did it!"], say.y + 22.0 * m, screens::her_face().unwrap_or(k.p(318.0, 712.0)));
    }
    // stardust falling, each mote on its own speed and sway
    for i in 0..48u32 {
        let speed = 50.0 + jewel::hash(i, 1) * 90.0;
        let y = ((jewel::hash(i, 2) * h + (t * speed * m)) % (h + 40.0)) - 20.0;
        let x = jewel::hash(i, 3) * w + (now * (0.6 + jewel::hash(i, 4)) + i as f32).sin() * 13.0 * m;
        jw.glow(vec2(x, y), 6.5 * m, fade(GEMS[i as usize % 6], 0.6 * fade_in));
        jewel::sparkle(vec2(x, y), (2.0 + 3.0 * jewel::hash(i, 5)) * m, now * 90.0 + i as f32 * 20.0, WHITE.with_alpha(0.9 * fade_in));
    }
    stage::part(7, k.r(14.0, 560.0, 362.0, 200.0)); // taps wait for the button to land
    if next.tapped {
        return Some(Event::NextLevel);
    }
    lockets.into_iter().find(|(r, _)| tapped(*r)).map(|(_, e)| e)
}

thread_local! {
    /// Win's clock the frame before, for the stamp sounds.
    static STAMPED: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}
/// The results whose stamp lands (0.92 + 0.16 s × j) between last frame's clock and this one's.
pub(crate) fn stamps_crossed(prev: f32, t: f32, n: usize) -> Vec<usize> {
    (0..n).filter(|&j| (prev < 0.72 + 0.16 * j as f32 + 0.2) && t >= 0.72 + 0.16 * j as f32 + 0.2).collect()
}
/// SIGILS_WIN_T pins Win's moment on a test bank, for shots.
pub(crate) fn win_pin() -> Option<f32> {
    static PIN: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *PIN.get_or_init(|| std::env::var("SIGILS_WIN_T").ok().and_then(|v| v.parse().ok()).filter(|_| store::test_bank().is_some()))
}
/// Win's lights (#359): 14 seeded board cells flash in turn, and each light rises on a curve to one of 14 evenly spaced
/// points on the frame's outline, `t` seconds in. Glows are `Jewels::glow` meshes, which batch with the shapes around them (#313).
pub(crate) fn win_lights(jw: &Jewels, b: &Board, rows: usize, frame: Rect, t: f32, now: f32, m: f32) {
    let k = 1.8 * m; // the mock's canvas px
    let pts: Vec<Vec2> = std::iter::once(vec2(frame.center().x, frame.y)).chain(rrect_points(frame, 20.0 * m)).collect();
    let seg = |i: usize| pts[i].distance(pts[(i + 1) % pts.len()]);
    let len: f32 = (0..pts.len()).map(seg).sum();
    let on_outline = |d: f32| {
        let (mut i, mut acc) = (0, 0.0);
        while acc + seg(i) < d && i + 1 < pts.len() {
            acc += seg(i);
            i += 1;
        }
        pts[i].lerp(pts[(i + 1) % pts.len()], ((d - acc) / seg(i).max(0.001)).min(1.0))
    };
    let pale = MOON_PALE;
    let win = screen::win;
    for i in 0..14u32 {
        let st = 0.04 + i as f32 * 0.022;
        let from = b.center((jewel::hash(i, 40) * rows as f32) as usize * b.w + (jewel::hash(i, 60) * b.w as f32) as usize);
        jw.glow(from, 14.0 * k, fade(pale, 0.7 * win(t, st - 0.05, 0.05) * (1.0 - win(t, st + 0.05, 0.2))));
        let a = ((t - st) * 10.0).clamp(0.0, 1.0) * (1.0 - win(t, 0.62, 0.15));
        if a <= 0.0 {
            continue;
        }
        let (e, to) = (screen::in_out(win(t, st, 0.32)), on_outline(i as f32 * len / 14.0));
        let (ctrl, u) = (from - vec2(0.0, 70.0 * k), 1.0 - e);
        let p = from * (u * u) + ctrl * (2.0 * u * e) + to * (e * e);
        jw.glow(p, 10.0 * k, fade(pale, 0.5 * a));
        jewel::sparkle(p, 4.0 * k, now * 60.0 + i as f32 * 30.0, fade(WHITE, a));
    }
}
