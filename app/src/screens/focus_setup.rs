//! "FocusSetup": pick a session from `focus::PRESETS`; Begin starts it at `now`.
use super::*;
use coven_meta::focus::PRESETS;
use coven_meta::Save;

/// Whether usage access is granted, re-asked of the phone at most once a second (each ask is a JNI call),
/// so the card goes away soon after the player comes back from Settings.
pub struct Access {
    pub granted: bool,
    at: f64,
}

impl Access {
    pub fn new() -> Access {
        Access { granted: false, at: f64::NEG_INFINITY }
    }
    pub fn check(&mut self, now: f64, ask: impl FnOnce() -> bool) -> bool {
        if now - self.at >= 1.0 {
            (self.granted, self.at) = (ask(), now);
        }
        self.granted
    }
}

/// `pick` is the chosen preset, kept by the caller between visits. `access`: usage access is granted.
pub fn draw(pick: &mut usize, save: &mut Save, at: u64, access: bool, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = header(&k, "Focus").then_some(Event::Back);

    let frame = k.r(96.0, 84.0, 170.0, 222.0);
    arch(jw, frame, m);
    bee.draw(k.p(181.0, 300.0), 200.0 * m, now, false);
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
    let on = save.apps.iter().filter(|a| a.on).count();
    let apps = link(&format!("distraction apps: {on} · edit"), k.p(16.0, 0.0).x, k.p(0.0, 570.0).y, 14.0 * m, m, 0.0);
    if tapped(apps) {
        ev = Some(Event::OpenApps);
    }

    // asked once, here, until it's granted; no popups and no reminders
    if !access {
        let card = k.r(16.0, 596.0, 358.0, 128.0);
        sv(card, 18.0 * m, m);
        for (i, l) in ["to notice minutes in distraction apps,", "Android needs to give me usage access.", "until then, every minute pays"].into_iter().enumerate() {
            text_a(BODY, l, k.p(34.0, 0.0).x, k.p(0.0, 624.0 + 19.0 * i as f32).y, 14.0 * m, if i < 2 { SV } else { LBL }, 0.0);
        }
        let open = k.r(34.0, 672.0, 322.0, 40.0);
        pill_button(open, "Open usage access", false, m * 0.9, now);
        if tapped(open) {
            crate::platform::open_usage_settings();
        }
    }

    let begin = k.r(16.0, 760.0, 358.0, 60.0);
    pill_button(begin, &format!("Begin · {} min", PRESETS[*pick].focus_min), true, m, now);
    if tapped(begin) {
        save.begin(at, PRESETS[*pick]); // pays an unbroken seal from the last session first
        ev = Some(Event::Begin);
    }
    ev
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_card_shows_until_access_is_granted() {
        let mut a = super::Access::new();
        assert!(!a.check(0.0, || false));
        assert!(!a.check(0.5, || panic!("asked again within the second")));
        assert!(!a.check(1.0, || false)); // still shown, and still just this one card
        assert!(a.check(2.0, || true)); // granted: the card is gone
    }
}
