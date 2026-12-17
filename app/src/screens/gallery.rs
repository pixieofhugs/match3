//! Desktop previews of the board elements, items and effects (#406, from main.rs).
use crate::dev::dev;
use super::*;

/// Desktop preview of every break and use effect, each looping with a short rest; elements are
/// drawn whole during the rest so each effect reads as their break.
pub(crate) fn fx(jw: &Jewels, u: f32) {
    use effects::Fx;
    // SIGILS_FX_T=s pins the clock, for screenshots of a given moment
    let t = dev().fx_t.clone().and_then(|v| v.parse().ok()).unwrap_or(get_time() as f32);
    let (w, cs) = (screen_width(), 64.0 * u);
    let h = cs / 2.0;
    text(Style::Heading.px(30.0 * u).tint(GALLERY_INK), "Break & use effects", vec2(w / 2.0, 52.0 * u), 0.5);
    text(Style::Gallery.px(18.0 * u).tint(LABEL), "F: elements   A: back", vec2(w / 2.0, 80.0 * u), 0.5);
    let gap = cs + 40.0 * u;
    let at = |k: usize| vec2(w / 2.0 + (k % 4) as f32 * gap - 1.5 * gap, 140.0 * u + (k / 4) as f32 * (cs + 40.0 * u));
    let hud = vec2(w / 2.0, 100.0 * u);
    let mut fxs: Vec<(&str, Fx)> = vec![
        ("cloud hit", Fx::Cloud { left: 1 }), ("cloud break", Fx::Cloud { left: 0 }), ("frost crack", Fx::Frost { left: 1 }), ("frost break", Fx::Frost { left: 0 }),
        ("star seed", Fx::Seed { to: hud }), ("hex chain", Fx::Ribbon), ("jar glug", Fx::Glug { ci: 3 }), ("jar burst", Fx::Jar { ci: 3 }),
        ("hex stone", Fx::Stone), ("bramble snip", Fx::Bramble), ("bramble grows", Fx::Grow { to: Vec2::ZERO }), ("tower", Fx::Tower { dir: 1.0 }),
        ("comet charm", Fx::Charm { k: 0, from: hud }), ("bomb charm", Fx::Charm { k: 1, from: hud }), ("star charm", Fx::Charm { k: 2, from: hud }), ("moon pin", Fx::Pin),
        ("wild heart", Fx::Heart { at: Vec2::ZERO }),
    ];
    let n = fxs.len();
    fxs.push(("fairy swap", Fx::Fairy { other: Vec2::ZERO }));
    for (k, (name, fx)) in fxs.iter_mut().enumerate() {
        let c = at(k);
        let fx = match *fx {
            Fx::Grow { .. } => Fx::Grow { to: c + vec2(cs, 0.0) },
            Fx::Fairy { .. } => Fx::Fairy { other: c + vec2(cs, 0.0) },
            Fx::Heart { .. } => Fx::Heart { at: c },
            f => f,
        };
        let period = fx.secs() + 0.6;
        let p = ((t + k as f32 * 0.37) % period) / fx.secs();
        draw_rectangle(c.x - h * 0.96, c.y - h * 0.96, cs * 0.96, cs * 0.96, TILE);
        let before = p >= 1.0;
        let seed = k as u32;
        match fx {
            Fx::Cloud { left } if before => jw.cloud(c, h, left + 1, t, seed),
            Fx::Frost { left } if before => jw.frost(c, h, left + 1, t, seed),
            Fx::Seed { .. } if before => jw.star_seed(c, h * 0.9, 1.0, t, seed, 1.0),
            Fx::Ribbon if before => {
                jw.draw(1, c, h * 0.68, t, seed, Pose::default());
                jw.ribbon(c, h, t, seed);
            }
            Fx::Glug { ci } | Fx::Jar { ci } if before || matches!(fx, Fx::Glug { .. }) => jw.jar(c, h, ci, if matches!(fx, Fx::Jar { .. }) { 6 } else { 3 }, t, seed),
            Fx::Stone if before => jw.stone(c, h, t, seed),
            Fx::Bramble | Fx::Grow { .. } if before || matches!(fx, Fx::Grow { .. }) => jw.bramble(c, h, t, seed),
            Fx::Tower { .. } if before => jw.tower(c, h * 0.5, 1, t, seed),
            _ => {}
        }
        if !before {
            let hh = if matches!(fx, Fx::Tower { .. }) { h * 0.5 } else { h };
            jw.effect(fx, c, hh, p, seed);
        }
        text(Style::Gallery.px(14.0 * u).tint(LABEL), name, vec2(c.x + if k >= n { cs / 2.0 } else { 0.0 }, c.y + h + 20.0 * u), 0.5);
    }
    // the row and board-wide items get a strip of their own
    let y = at(n).y + cs + 30.0 * u;
    let (x0, x1) = (w / 2.0 - 2.0 * gap, w / 2.0 + 2.0 * gap);
    draw_rectangle(x0, y - h, x1 - x0, cs, TILE);
    let shoot = Fx::Shoot { x0, x1 };
    jw.effect(shoot, vec2(x0, y), h, (t % (shoot.secs() + 0.6)) / shoot.secs(), 1);
    text(Style::Gallery.px(14.0 * u).tint(LABEL), "shooting star", vec2(w / 2.0, y + h + 20.0 * u), 0.5);
    let board = Rect::new(x0 + 0.5 * cs, y + h + 36.0 * u, x1 - x0 - cs, 3.2 * cs);
    draw_rectangle(board.x, board.y, board.w, board.h, TILE);
    let tw = Fx::Twirl { board };
    jw.effect(tw, board.center(), h, (t % (tw.secs() + 0.6)) / tw.secs(), 2);
    text(Style::Gallery.px(14.0 * u).tint(LABEL), "teacup twirl", vec2(w / 2.0, board.bottom() + 20.0 * u), 0.5);
}

/// Desktop preview (SIGILS_GALLERY=runes, #922): the twenty record runes, each on its sleeve with its name, then on its record label.
pub(crate) fn runes(jw: &Jewels) {
    let k = Mock::new();
    let m = k.m;
    text(Style::Heading.px(26.0 * m).tint(GALLERY_INK), "twenty record runes", k.p(195.0, 44.0), 0.5);
    for (i, (name, place)) in super::runes::NAMES.into_iter().enumerate() {
        let c = k.p(52.0 + (i % 4) as f32 * 96.0, 112.0 + (i / 4) as f32 * 112.0);
        let gem = [Gem::AMBER, Gem::VIOLET, Gem::SKY][coven_meta::records::PLACES.iter().position(|&p| p == place).unwrap_or(0)];
        super::records::sleeve_of(jw, c, 1.3, 1.0, (super::records::RUNE0 + i, gem), false, m);
        text(Style::Gallery.px(11.0 * m).tint(LABEL), name, c + vec2(8.0 * m, 44.0 * m), 0.5);
        // and on the spinning label, at the record player's own disc size
        let l = k.p(39.0 + (i % 7) as f32 * 52.0, 670.0 + (i / 7) as f32 * 56.0);
        super::records::label_of(jw, l, 100.0 * m, (super::records::RUNE0 + i, gem), 0.0, m);
    }
}

/// Desktop preview (A key or SIGILS_GALLERY=1): every board element and satchel item, in its states.
pub(crate) fn draw(jw: &Jewels, u: f32) {
    let t = get_time() as f32;
    let (w, cs) = (screen_width(), 80.0 * u);
    let h = cs / 2.0;
    text(Style::Heading.px(34.0 * u).tint(GALLERY_INK), "Board magic", vec2(w / 2.0, 52.0 * u), 0.5);
    text(Style::Gallery.px(18.0 * u).tint(LABEL), "A: back", vec2(w / 2.0, 80.0 * u), 0.5);
    let col = |k: f32, n: f32, gap: f32| w / 2.0 + (k - (n - 1.0) / 2.0) * gap;
    let tile = |c: Vec2, cells: f32| {
        let s = cs * cells * 0.96;
        draw_rectangle(c.x - s / 2.0, c.y - s / 2.0, s, s, TILE);
    };
    let label = |c: Vec2, y: f32, s: &str| text(Style::Gallery.px(15.0 * u).tint(LABEL), s, vec2(c.x, y), 0.5);
    let gap = cs + 34.0 * u;
    let mut y = 150.0 * u;
    for (k, l) in [1u8, 2, 3].into_iter().enumerate() {
        let c = vec2(col(k as f32, 4.0, gap), y);
        tile(c, 1.0);
        jw.cloud(c, h, l, t, k as u32);
        label(c, y + h + 22.0 * u, ["gloom cloud", "thick cloud", "storm cloud"][k]);
    }
    let c = vec2(col(3.0, 4.0, gap), y);
    tile(c, 1.0);
    jw.star_seed(c, h * 0.9, blockers::SEED_SHOWN, t, 4, 1.0);
    label(c, y + h + 22.0 * u, "star seed");
    y += cs + 50.0 * u;
    for k in 0..4 {
        let c = vec2(col(k as f32, 4.0, gap), y);
        tile(c, 1.0);
        match k {
            3 => jw.bramble(c, h, t, 3),
            0 | 1 => {
                jw.frost(c, h, k as u8 + 1, t, k as u32);
                jw.draw(4, c, h * 0.68, t, k as u32, Pose::default());
            }
            2 => {
                jw.draw(1, c, h * 0.68, t, 9, Pose::default());
                jw.ribbon(c, h, t, 9);
            }
            _ => {}
        }
        label(c, y + h + 22.0 * u, ["frost", "deep frost", "hex chain", "hex bramble"][k]);
    }
    y += cs + 50.0 * u;
    for (k, (ci, fill)) in [(0usize, 0u8), (1, 2), (3, 4), (5, 6)].into_iter().enumerate() {
        let c = vec2(col(k as f32, 4.0, gap), y);
        tile(c, 1.0);
        jw.jar(c, h, ci, fill, t, k as u32);
        label(c, y + h + 22.0 * u, &format!("{} jar {fill}/6", screens::MANA));
    }
    y += cs + 50.0 * u;
    let c = vec2(col(0.0, 4.0, gap), y + h * 0.75);
    tile(c, 1.0);
    jw.stone(c, h, t, 5);
    label(c, c.y + h + 22.0 * u, "hex stone");
    // towers fill a 2x2 block; shown smaller so three fit beside the stone
    let th = h * 0.6;
    for (k, hits) in [8u8, 4, 1].into_iter().enumerate() {
        let c = vec2(col(k as f32 + 1.0, 4.0, gap), y + th);
        for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            tile(c + vec2(dx, dy) * th, 0.6);
        }
        jw.tower(c, th, hits, t, k as u32);
        label(c, c.y + th * 2.0 + 22.0 * u, &format!("tower {hits}/8"));
    }
    y += cs + 130.0 * u;
    let names = ["comet charm", "moon pin", "bomb charm", "fairy swap", "star charm", "shooting star", "teacup twirl"];
    for (k, name) in names.iter().enumerate() {
        let (row, k2, n) = if k < 4 { (0.0, k as f32, 4.0) } else { (1.0, k as f32 - 4.0, 3.0) };
        let c = vec2(col(k2, n, gap), y + row * 110.0 * u);
        jw.item(k, c, 33.0 * u, t);
        label(c, c.y + 52.0 * u, name);
    }
}
