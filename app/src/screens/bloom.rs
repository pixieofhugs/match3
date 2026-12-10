//! "Bloom": a bud's reveal. Blooms are #10, so this is the empty state: no plant, nothing to harvest.
//! Harvest and keep are inert; "leave it in the cup" goes back to the garden.
use super::*;

pub fn draw(jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    rays(k.p(195.0, 330.0), 40.0 * m, 320.0 * m, now);
    ribbon(k.r(60.0, 56.0, 270.0, 40.0), "Bloom", 15.0 * m, m);
    heading("nothing yet", vec2(cx, y(146.0)), 32.0 * m, 0.5);
    text_in(BODY, "buds bloom when a focus session ends", cx, y(185.0), 13.0 * m, LBL);

    let c = k.p(195.0, 330.0);
    sv(k.r(79.0, 214.0, 232.0, 232.0), 116.0 * m, m);
    jw.glow(c - vec2(0.0, 23.0 * m), 160.0 * m, Color::new(0.79, 0.72, 1.0, 0.3));
    text_in(BODY, "an empty cup", c.x, c.y + 5.0 * m, 13.0 * m, fade(LBL, 0.7));
    twinkle(jw, k.p(88.0, 250.0), 30.0 * m, now, 0.0);
    twinkle(jw, k.p(293.0, 409.0), 22.0 * m, now, 0.9);

    let line = "shimmer rolls come with blooms · 0 / 144 found";
    let lw = text_w(BODY, line, 13.0 * m);
    jw.draw(4, vec2(cx - lw / 2.0 - 4.0 * m, y(473.0)), 7.0 * m, now, 4800, Pose::default());
    text_in(BODY, line, cx + 9.0 * m, y(478.0), 13.0 * m, LBL);

    let (harvest, keep) = (k.r(24.0, 638.0, 342.0, 56.0), k.r(24.0, 708.0, 342.0, 48.0));
    pill_button(harvest, "Harvest · +1 Food", true, m, now);
    dim(harvest, m);
    pill_button(keep, "keep as decoration · shimmer only", false, m, now);
    dim(keep, m);
    let leave = "leave it in the cup";
    text_in(BODY, leave, cx, y(799.0), 16.0 * m, BLUSH);
    tapped(k.r(100.0, 770.0, 190.0, 44.0)).then_some(Event::Back)
}
