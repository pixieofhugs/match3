//! "PotSheet": plant a seed in an empty pot, then pick its mana colour. Seeds and mana are #9, so the
//! seed slots are empty, the mana has no counts and Plant & Pour is inert; close goes back to the garden.
use super::*;

pub fn draw(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let x = |v: f32| k.p(v, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;

    // the garden behind, faded: an arch outline
    let arc: Vec<Vec2> = (0..=24).map(|i| k.p(195.0, 155.0) + Vec2::from_angle(TAU / 2.0 + i as f32 / 24.0 * TAU / 2.0) * 115.0 * m).collect();
    let mut gate = vec![k.p(80.0, 280.0)];
    gate.extend(arc);
    gate.push(k.p(310.0, 280.0));
    for s in gate.windows(2) {
        draw_line(s[0].x, s[0].y, s[1].x, s[1].y, 2.0 * m, fade(SV, 0.45));
    }
    text_in(BODY, "the garden", x(195.0), y(162.0), 13.0 * m, fade(LBL, 0.45));

    sheet(&k, 244.0);
    twinkle(jw, k.p(34.0, 244.0), 24.0 * m, now, 0.0);
    twinkle(jw, k.p(311.0, 244.0), 18.0 * m, now, 1.1);
    heading("Plant a seed", k.p(20.0, 298.0), 23.0 * m, 0.0);
    let close = k.p(346.0, 290.0);
    icon_btn(close, 24.0 * m, m);
    glyph(Glyph::Close, close, 20.0 * m, SV);

    text_a(BODY, "i · the seed chooses the plant", x(20.0), y(341.0), 13.0 * m, LBL, 0.0);
    for i in 0..4 {
        slot(k.r(18.0 + i as f32 * 90.5, 358.0, 82.5, 92.0), 14.0 * m, m, if i == 0 { "no seeds" } else { "" });
    }
    text_a(BODY, "ii · the mana chooses the colour", x(20.0), y(477.0), 13.0 * m, LBL, 0.0);
    for (i, name) in GEM_NAMES.iter().enumerate() {
        let cx = x(47.5 + i as f32 * 59.0);
        jw.draw(i as u8, vec2(cx, y(513.0)), 12.0 * m, now, 4900 + i as u32, Pose { alpha: 0.45, ..Default::default() });
        text_in(BODY, name, cx, y(545.0), 12.0 * m, fade(LBL, 0.6));
    }

    let preview = k.r(18.0, 563.0, 354.0, 92.0);
    sv(preview, 16.0 * m, m);
    teacup(jw, k.p(68.0, 636.0), m, None);
    text_a(DECO, "an empty pot", x(116.0), y(594.0), 17.0 * m, TITLE, 0.0);
    text_a(SCRIPT, "seeds come from winning levels", x(116.0), y(617.0), 14.0 * m, BLUSH, 0.0);
    text_a(BODY, "seeds and mana: soon", x(116.0), y(638.0), 12.0 * m, LBL, 0.0);

    let plant = k.r(18.0, 766.0, 354.0, 56.0);
    pill_button(plant, "Plant & Pour", true, m, now);
    dim(plant, m);
    tapped(round_hit(close, 24.0 * m)).then_some(Event::Back)
}
