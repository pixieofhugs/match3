//! "FocusSetup": pick a session from `focus::PRESETS`; Begin starts it at `now`.
use super::*;
use coven_meta::focus::PRESETS;
use coven_meta::Save;

/// `pick` is the chosen preset, kept by the caller between visits.
pub fn draw(pick: &mut usize, save: &mut Save, at: u64, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = header(&k, "Focus").then_some(Event::Back);

    let frame = k.r(96.0, 84.0, 170.0, 222.0);
    arch(jw, frame, m);
    bee.draw(k.p(181.0, 300.0), 200.0 * m, now, false, -1.0);
    twinkle(jw, k.p(93.0, 85.0), 22.0 * m, now, 0.0);
    twinkle(jw, k.p(34.0, 236.0), 16.0 * m, now, 1.1);
    note(&k, k.r(258.0, 108.0, 116.0, 62.0), 3.0, &[(SCRIPT, "let's focus", 15.0, BLUSH, 27.0), (SCRIPT, "together!", 15.0, BLUSH, 48.0)]);

    // the charms: the three presets, then "own" (custom lengths: not built)
    for i in 0..4 {
        let r = k.r(16.0 + i as f32 * 92.0, 322.0, 82.0, 96.0);
        let on = i == *pick;
        if on {
            jw.glow(r.center(), 70.0 * m, fade(ROSE, 0.45));
        }
        sv(r, 18.0 * m, m);
        if on {
            outline(&rrect_points(grow(r, 4.5 * m), 22.5 * m), 1.5 * m, ROSE);
        }
        let gem = [3u8, 0, 5, 4][i];
        let a = if i < 3 { 1.0 } else { 0.45 };
        jw.draw(gem, vec2(r.center().x, r.y + 27.0 * m), 9.0 * m, now, 4600 + i as u32, Pose { alpha: a, ..Default::default() });
        let (num, sub) = match PRESETS.get(i) {
            Some(p) => (p.focus_min.to_string(), format!("{} break", p.break_min)),
            None => ("own".to_string(), "soon".to_string()),
        };
        text_in(DECO, &num, r.center().x, r.y + 62.0 * m, if i < 3 { 20.0 } else { 14.0 } * m, fade(TITLE, a));
        text_in(BODY, &sub, r.center().x, r.y + 80.0 * m, 11.0 * m, fade(SV, a));
        if i < 3 && tapped(r) {
            *pick = i;
        }
    }

    // what focus pays (the rules from PRODUCT §6)
    let card = k.r(16.0, 432.0, 358.0, 110.0);
    sv(card, 18.0 * m, m);
    twinkle(jw, k.p(374.0, 432.0), 18.0 * m, now, 0.5);
    for (i, (l, r)) in [("1 focused minute", "= 1 move"), ("finish the session", "a sealed bonus"), ("first one today", "+10")].into_iter().enumerate() {
        let y = k.p(0.0, 465.0 + 29.0 * i as f32).y;
        text_a(BODY, l, k.p(34.0, 0.0).x, y, 16.0 * m, SV, 0.0);
        text_a(BODY, r, k.p(356.0, 0.0).x, y, 16.0 * m, CREAM, 1.0);
    }
    let apps = link("distraction apps · edit", k.p(16.0, 0.0).x, k.p(0.0, 570.0).y, 14.0 * m, m, 0.0);
    if tapped(apps) {
        ev = Some(Event::OpenSettings);
    }

    let begin = k.r(16.0, 760.0, 358.0, 60.0);
    pill_button(begin, &format!("Begin · {} min", PRESETS[*pick].focus_min), true, m, now);
    if tapped(begin) {
        save.begin(at, PRESETS[*pick]); // pays an unbroken seal from the last session first
        ev = Some(Event::Begin);
    }
    ev
}
