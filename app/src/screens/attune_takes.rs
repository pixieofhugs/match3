//! Design prototype for #449 (branch design-par): attuned focus. On FocusSetup you tap one of the dial's six runes to
//! pour 3 of that mana into the session: a thread of its light runs to the centre, the glass takes its colour, and
//! Begin carries its cost. FocusRun's mana fills in that colour. A lucky find lands on FocusDone's garland.
//! SIGILS_ATTUNE=rose|amber|sun|mint|sky|violet (+ SIGILS_SCREEN=focussetup|focusrun|focusdone),
//! SIGILS_ATTUNE_FOUND=1 for FocusDone's find.
use super::*;
use crate::ui::light::light;

const NAMES: [&str; 6] = ["rose", "amber", "sun", "mint", "sky", "violet"];
/// What each colour leans a session toward (#440), in her words for the cloud.
const FOR: [&str; 6] = ["for a special gift", "for a perfect dish", "for golden eggs", "for a shimmer bloom", "for a dazzling outfit", "for a shimmer crystal"];

pub(crate) fn gem() -> Option<usize> {
    let v = std::env::var("SIGILS_ATTUNE").ok()?;
    NAMES.iter().position(|n| *n == v)
}
fn found() -> bool {
    std::env::var("SIGILS_ATTUNE_FOUND").is_ok_and(|v| v == "1")
}

/// Her cloud on FocusSetup while attuned.
pub(crate) fn said() -> Option<String> {
    gem().map(|g| format!("let's focus {}!", FOR[g]))
}
/// Begin's gem and label while attuned: the colour poured, and its cost.
pub(crate) fn begin() -> Option<(usize, String)> {
    gem().map(|g| (g, "begin \u{b7} 3".to_string()))
}

/// The poured colour over the spell at `c` (radius `rad`): the chosen rune ringed and bright, a thread of its light
/// running into the centre with motes travelling in, and (on the dial, `wash`) the empty glass tinted with it.
pub(crate) fn pour(jw: &Jewels, c: Vec2, rad: f32, wash: bool, m: f32, now: f32) {
    let Some(g) = gem() else { return };
    let col = GEMS[g];
    let p = parts::spell_rune_at(c, rad, g);
    let inner = rad * 0.42;
    let end = c + (p - c).normalize_or_zero() * inner;
    if wash {
        jw.glow(c, inner * 1.3, fade(col, 0.35 + 0.06 * (now * 2.0).sin()));
        draw_circle(c.x, c.y, inner * 0.92, fade(col, 0.16));
    }
    light(&[p + (c - p).normalize_or_zero() * 22.0 * m, end], 1.0, col, 0.9, m);
    for i in 0..4 {
        let u = (now * 0.6 + i as f32 * 0.25).fract();
        let q = p.lerp(end, u);
        draw_circle(q.x, q.y, 2.6 * m * (1.0 - u * 0.5), fade(mix(col, WHITE, 0.5), 1.0 - u * 0.6));
    }
    jw.glow(p, 46.0 * m, fade(col, 0.6 + 0.1 * (now * 2.4).sin()));
    draw_circle_lines(p.x, p.y, 25.0 * m, 2.0 * m, mix(col, WHITE, 0.4));
    jewel::sparkle(p + vec2(17.0, -17.0) * m, 6.0 * m, now * 60.0, WHITE);
}

/// The other runes on the dial, waiting to be picked: a faint breathing ring, so they read as tappable without words.
pub(crate) fn invite(jw: &Jewels, c: Vec2, rad: f32, m: f32, now: f32) {
    if gem().is_some() || std::env::var("SIGILS_ATTUNE").ok().as_deref() != Some("none") {
        return;
    }
    for i in 0..6 {
        let p = parts::spell_rune_at(c, rad, i);
        let b = 0.5 + 0.5 * (now * 1.6 + i as f32 * 0.9).sin();
        draw_circle_lines(p.x, p.y, (23.0 + 3.0 * b) * m, 1.2 * m, fade(GEMS[i], 0.35 + 0.3 * b));
    }
    let _ = jw;
}

thread_local! {
    static DISH: std::cell::OnceCell<Texture2D> = const { std::cell::OnceCell::new() };
}

/// FocusDone's garland gets a third charm when the session's attuned roll landed: what it found, ringed in its colour.
/// True when it drew one (the other two charms shift left to make room).
pub(crate) fn find(jw: &Jewels, hook: Vec2, m: f32, now: f32) -> bool {
    let Some(g) = gem().filter(|_| found()) else { return false };
    let r = 26.0 * m;
    let c = hook + vec2(0.0, 40.0 * m);
    draw_line(hook.x, hook.y, c.x, c.y - r, 1.2 * m, fade(SILVER, 0.8));
    jw.glow(c, 46.0 * m, fade(GEMS[g], 0.5 + 0.1 * (now * 2.2).sin()));
    let t = DISH.with(|d| d.get_or_init(|| Texture2D::from_file_with_format(include_bytes!("../../art/kitchen/pancakes.png"), Some(ImageFormat::Png))).clone());
    Locket::new(c, r, g).ring(true).lit(true).draw(jw, &|c| {
        let w = r * 1.5;
        let h = w * t.height() / t.width();
        draw_texture_ex(&t, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    });
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + now * 0.7;
        jewel::sparkle(c + Vec2::from_angle(a) * 36.0 * m, 4.0 * m, 0.0, if i % 2 == 0 { GEMS[g] } else { WHITE });
    }
    text(Style::Caption.px(12.0 * m).tint(mix(GEMS[g], WHITE, 0.5)), "perfect dish!", c + vec2(0.0, r + 22.0 * m), 0.5);
    true
}
