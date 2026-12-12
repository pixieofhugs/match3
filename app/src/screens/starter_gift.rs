//! "StarterGift": the 60-move gift after Create. Create's Meet already paid it (`Save::meet`),
//! so this screen only shows it; Let's play opens the first level.
use super::*;
use coven_meta::copy::{Bumbleina, GIFT_POKES};
use coven_meta::STARTER_GIFT;

pub fn draw(me: &Bumbleina, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // she tells you herself: her mirror, her cloud
    mirror(jw, bee, k.r(16.0, 92.0, 130.0, 214.0), m, now);
    poke::at_with(me, k.r(16.0, 92.0, 130.0, 214.0), &GIFT_POKES);
    let say = k.r(156.0, 112.0, 220.0, 92.0);
    if !bubble_up() {
        // her poke bubble takes the cloud's place
        cloud(&k, say, &["I saved up some", "magic for you!"], say.y + 22.0 * m, her_face().unwrap_or(k.p(80.0, 150.0)), now);
    }

    // the gift is a whole spell, already lit, its orb full of moves
    let c = k.p(195.0, 440.0);
    rays(c, 30.0 * m, 300.0 * m, now);
    spell(jw, c, 100.0 * m, 10, 10, now, m);
    jw.glow(c, 60.0 * m, GLOW_WARM.with_alpha(0.35));
    text(Style::BigNumber.px(40.0 * m).tint(CREAM), &STARTER_GIFT.to_string(), vec2(c.x, c.y + 12.0 * m), 0.5);
    text(Style::Caption.px(12.0 * m).tint(SILVER), "moves", vec2(c.x, c.y + 30.0 * m), 0.5);
    twinkle(jw, k.p(60.0, 360.0), 24.0 * m, now, 0.0);
    twinkle(jw, k.p(336.0, 480.0), 18.0 * m, now, 0.8);
    text(Style::Body.px(14.0 * m).tint(LABEL), "1 minute of focus = 1 move", vec2(c.x, k.p(0.0, 584.0).y), 0.5);

    let go = k.r(36.0, 660.0, 318.0, 62.0);
    crate::ribbon_btn(jw, go, "Let's play!", Style::Ribbon, m, now, true);
    tapped(go).then_some(Event::OpenLevel)
}
