//! "Pause" (#363, #406, from main.rs).
use super::*;

/// "Pause" (#363): the board asleep under the moon, the Settings sound charms, Resume, and a garland of the rest.
pub(crate) fn draw(sounds: &mut [bool; 3], restart_costs: bool, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    popup_frame(k.r(24.0, 104.0, 342.0, 520.0), m);
    let c = k.p(195.0, 196.0);
    stage::part(1, Rect::new(c.x - 100.0 * m, c.y - 80.0 * m, 200.0 * m, 160.0 * m));
    jw.glow(c, 130.0 * m, GLOW_WIN.with_alpha(0.3));
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), c, 108.0 * m, MOON_GLOW);
    // three sparkles drift off up and to the right, like z's
    for i in 0..3 {
        let u = (now * 0.35 + i as f32 / 3.0).fract();
        let p = c + vec2(46.0 + 34.0 * u, -34.0 - 56.0 * u) * m;
        jewel::sparkle(p, (5.0 + 2.0 * i as f32) * m * (1.0 - u), 0.0, WHITE.with_alpha(1.0 - u));
    }
    stage::part(2, k.r(95.0, 270.0, 200.0, 50.0));
    text(Style::PopupTitle, "paused", k.p(195.0, 296.0), 0.5);
    for (i, (g, gem, label)) in [(Icon::Music, 0, "music"), (Icon::Sound, 4, "sounds"), (Icon::Buzz, 5, "buzz")].into_iter().enumerate() {
        stage::part(3 + i, Rect::new(k.p(80.0 + i as f32 * 115.0, 0.0).x - 40.0 * m, k.p(0.0, 330.0).y, 80.0 * m, 70.0 * m));
        if Toggle::new(k.p(80.0 + i as f32 * 115.0, 360.0), g, gem, label, sounds[i]).phase(i as f32).draw(jw).tapped {
            sounds[i] = !sounds[i];
        }
    }
    let gp = screens::garland(k.p(60.0, 470.0), k.p(330.0, 470.0), 12.0 * m, 10, 5, m);
    // Resume is the biggest charm, in the middle (part 6, so it lands first); the others hang either side
    let part = |i: usize, at: f32| stage::part(i, Rect::new(gp(at).x - 44.0 * m, gp(at).y - 10.0 * m, 88.0 * m, 100.0 * m));
    part(6, 0.5);
    let resume = Charm::new(CharmKind::Pause(true), gp(0.5), 36.0 * m, "resume").draw(jw);
    part(7, 0.17);
    let restart = Charm::new(CharmKind::Wand, gp(0.17), 26.0 * m, if restart_costs { "start over (uses your bank)" } else { "start over" }).draw(jw);
    part(8, 0.83);
    let garden = Charm::new(CharmKind::Leaf, gp(0.83), 26.0 * m, "garden").phase(1.7).draw(jw);
    let home = RoundButton::back(k.p(56.0, 136.0)).draw(jw);
    [(resume, Event::Resume), (restart, Event::Restart), (garden, Event::Garden), (home, Event::Back)].into_iter().find(|(r, _)| r.tapped).map(|(_, e)| e)
}
