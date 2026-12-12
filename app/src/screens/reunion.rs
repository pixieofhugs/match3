//! "Reunion" (#15): shown once after 3+ days away, as a card over Main (`screen::card`). The words live in
//! `coven_meta::reunion`; this paints them, the return gift and the trinket, plus the cloud-bunny's nap, drawn nothing until the Garden screen has pots (#408).
use super::*;
use coven_meta::copy::{Bumbleina, REUNION_POKES};
use coven_meta::reunion::{self as r, reunion_gift_line, GIFT};
use coven_meta::Save;

// her diary's paper and ink, shared with the Journal (#395)
pub const PAPER_TOP: Color = hex(0xfffaf0);
pub const PAPER_FOOT: Color = hex(0xf6e8f4);
pub const DIARY_LABEL: Color = hex(0x9a6fb0);
pub const DIARY_INK: Color = hex(0x7a2e62);
pub const DIARY_RULE: Color = Color::new(0.75, 0.6, 0.85, 0.35);

thread_local! {
    /// Which gift locket was last tapped and when (#470).
    static TAPPED: std::cell::Cell<(usize, f32)> = const { std::cell::Cell::new((0, -9.0)) };
}

pub fn draw(me: &Bumbleina, save: &mut Save, store: &crate::store::Store, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    if save.reunion.seen() {
        store.write(save);
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // her mirror in the middle, her cloud above it saying hello, her diary below
    let her = k.r(125.0, 112.0, 140.0, 232.0);
    mirror(jw, bee, her, m, now);
    poke::at_with(me, her, &REUNION_POKES);
    let say = k.r(105.0, 13.0, 180.0, 72.0); // 7 px up so the tail's pearl clears the mirror's heart gem
    cloud(&k, say, &[&r::HEADING.to_lowercase()], say.y + 22.0 * m, her_face().unwrap_or(k.p(195.0, 170.0)), now);
    twinkle(jw, k.p(300.0, 300.0), 18.0 * m, now, 1.0);

    // her diary page: cream paper, ink in her hand on faint ruled lines, a gold star sticker at its corner
    let (line, trinket) = save.reunion.entry();
    let lines = journal::wrap(SCRIPT, &me.fill(line), 15.0 * m, 280.0 * m);
    let page = k.r(40.0, 364.0, 310.0, 52.0 + 22.0 * lines.len() as f32);
    rrect_fill(Rect::new(page.x + 3.0 * m, page.y + 5.0 * m, page.w, page.h), 10.0 * m, |_| Color::new(0.05, 0.02, 0.12, 0.5));
    rrect_fill(page, 10.0 * m, |t| mix(PAPER_TOP, PAPER_FOOT, t));
    text_a(BODY, &me.fill(r::FROM), page.x + 16.0 * m, page.y + 24.0 * m, 12.0 * m, DIARY_LABEL, 0.0);
    for (i, l) in lines.iter().enumerate() {
        let ly = page.y + (52.0 + 22.0 * i as f32) * m;
        draw_line(page.x + 14.0 * m, ly + 5.0 * m, page.right() - 14.0 * m, ly + 5.0 * m, 0.8 * m, DIARY_RULE);
        text_a(SCRIPT, l, page.x + 16.0 * m, ly, 15.0 * m, DIARY_INK, 0.0);
    }
    let st = vec2(page.right() - 8.0 * m, page.y + 6.0 * m);
    jw.glow(st, 22.0 * m, fade(GOLD, 0.5));
    jewel::sparkle(st, 13.0 * m, 0.3, hex(0xffe39a));

    // what she kept for you hangs from a garland 30 px under the page
    let gy = (page.bottom() - k.p(0.0, 0.0).y) / m + 30.0;
    let gp = garland(k.p(60.0, gy), k.p(330.0, gy), 12.0 * m, 10, 5, m);
    let paid = if save.rewards.return_due { r::GIFT_WAITS } else { r::GIFT_PAID };
    for (i, (u, big, small)) in [(0.22, format!("+{GIFT} moves"), paid), (0.78, trinket.to_string(), "a trinket")].into_iter().enumerate() {
        let hook = gp(u);
        let mut cc = hook + vec2((now * 1.3 + i as f32).sin() * 2.0 * m, 50.0 * m);
        let hit = Rect::new(cc.x - 30.0 * m, cc.y - 30.0 * m, 60.0 * m, 60.0 * m);
        if pressed() && hit.contains(pointer()) {
            TAPPED.set((i, now));
            let line = if i == 0 { reunion_gift_line(save.rewards.return_due) } else { r::TRINKET_LINE };
            speak(line, vec2(cc.x, cc.y - 40.0 * m)); // above the locket, so its hop and sparkle show
            sfx::play("tap-reaction");
        }
        let (ti, t0) = TAPPED.get();
        let u = (now - t0) / 0.8;
        if ti == i && (0.0..1.0).contains(&u) {
            cc.y -= (u * std::f32::consts::PI).sin() * 10.0 * m; // a hop
            jewel::sparkle(cc + vec2(0.0, -26.0 * m), 14.0 * m * (u * std::f32::consts::PI).sin(), 90.0 * u, WHITE);
        }
        draw_line(hook.x, hook.y, cc.x, cc.y - 26.0 * m, 1.5 * m, fade(SV, 0.8));
        locket(jw, cc, 25.0 * m, m, 1.0, Some(if i == 0 { GOLD } else { ROSE }), false);
        if i == 0 {
            icons::sigil_icon(jw, Icon::Gift, cc, 34.0 * m);
        } else {
            jw.draw(0, cc, 12.0 * m, now, 5411, Pose::default());
        }
        text_in(DECO, &big, cc.x, cc.y + 46.0 * m, 13.0 * m, CREAM);
        text_in(BODY, small, cc.x, cc.y + 64.0 * m, 11.0 * m, fade(LBL, 0.75));
    }

    let go = k.r(36.0, gy + 156.0, 318.0, 62.0);
    crate::ribbon_btn(jw, go, r::GO, 20.0, m, now, true);
    tapped(go).then_some(Event::Garden)
}

/// The comic mess: a cloud-bunny napping on pot `mess`'s rim. Main has no pots until the Garden screen (#408), so this
/// draws nothing yet; the centres below are the old cups' and need moving onto the Garden's pots. Drawn, not art.
pub fn bunny(mess: Option<usize>) {
    const POTS_ON_MAIN: bool = false;
    let Some(i) = mess.filter(|&i| POTS_ON_MAIN && i < 4) else { return };
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let c = k.p(50.0 + i as f32 * 96.67, 450.0 + (t * 1.6).sin() * 0.8); // slow sleepy breathing
    let p = |dx: f32, dy: f32| vec2(c.x + dx * m, c.y + dy * m);
    let (fluff, pink, ink) = (hex(0xfbf8ff), hex(0xf6b8d2), hex(0x3b2a5c));
    for (dx, dy, w, h) in [(-5.0, -24.0, 4.5, 11.0), (5.0, -24.0, 4.5, 11.0)] {
        draw_ellipse(p(dx, dy).x, p(dx, dy).y, w * m, h * m, dx * 2.0, fluff);
        draw_ellipse(p(dx, dy + 1.0).x, p(dx, dy + 1.0).y, w * 0.45 * m, h * 0.65 * m, dx * 2.0, pink);
    }
    for (dx, dy, r) in [(-12.0, 2.0, 9.0), (12.0, 2.0, 9.0), (-6.0, -6.0, 10.0), (6.0, -6.0, 10.0), (0.0, 0.0, 12.0)] {
        draw_circle(p(dx, dy).x, p(dx, dy).y, r * m, fluff);
    }
    for dx in [-5.0, 5.0] {
        draw_line(p(dx - 2.5, -4.0).x, p(0.0, -4.0).y, p(dx + 2.5, -4.0).x, p(0.0, -4.0).y, 1.4 * m, ink); // shut eyes
        draw_circle(p(dx * 1.6, 0.0).x, p(0.0, 0.0).y, 2.2 * m, fade(pink, 0.8));
    }
    text_a(BODY, "z", p(16.0, -18.0).x, p(0.0, -18.0 - (t * 0.8).fract() * 6.0).y, 11.0 * m, fade(LBL, jewel::loop_env((t * 0.8).fract())), 0.0);
}
