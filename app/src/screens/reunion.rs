//! "Reunion": shown once after 3+ days away (#15). Nothing reaches it yet but SIGILS_SCREEN=reunion,
//! and the welcome-back gifts aren't paid, so the totals say "soon". Never mentions days missed.
use super::*;
use coven_meta::copy::Bumbleina;

pub fn draw(me: &Bumbleina, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    heading("You're back!", k.p(195.0, 74.0), 30.0 * m, 0.5);

    arch(jw, k.r(90.0, 98.0, 210.0, 260.0), m);
    bee.draw(k.p(195.0, 350.0), 236.0 * m, now, true, now % 6.0 - 1.0); // waves hello every 6 s
    twinkle(jw, k.p(90.0, 152.0), 28.0 * m, now, 0.0);
    twinkle(jw, k.p(300.0, 258.0), 20.0 * m, now, 1.0);

    sv(k.r(18.0, 372.0, 354.0, 102.0), 18.0 * m, m);
    jw.draw(5, k.p(42.0, 396.0), 5.5 * m, now, 5400, Pose::default());
    text_a(BODY, &me.fill("from {name}'s diary"), x(56.0), y(401.0), 13.0 * m, LBL, 0.0);
    text_a(SCRIPT, "the garden waited for you, just as", x(36.0), y(429.0), 16.0 * m, BLUSH, 0.0);
    text_a(SCRIPT, "you left it. welcome home!", x(36.0), y(453.0), 16.0 * m, BLUSH, 0.0);

    for (i, (gem, label)) in [(2u8, "welcome-back moves"), (0, "trinket")].into_iter().enumerate() {
        let r = k.r(18.0 + 183.0 * i as f32, 488.0, 171.0, 106.0);
        sv(r, 16.0 * m, m);
        jw.draw(gem, vec2(r.center().x, y(516.0)), 11.0 * m, now, 5410 + i as u32, Pose::default());
        text_in(DECO, "soon", r.center().x, y(553.0), 18.0 * m, fade(CREAM, 0.7));
        text_in(BODY, label, r.center().x, y(578.0), 13.0 * m, LBL);
    }

    let go = k.r(18.0, 730.0, 354.0, 58.0);
    pill_button(go, "To the Garden", true, m, now);
    text_in(BODY, "only totals that go up · never days missed", x(195.0), y(815.0), 13.0 * m, LBL);
    tapped(go).then_some(Event::Garden)
}
