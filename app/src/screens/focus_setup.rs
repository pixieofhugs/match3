//! "FocusSetup": pick a session from `focus::PRESETS`; Begin starts it at `now`.
use super::*;
use coven_meta::bonus::{self, Rewards};
use coven_meta::focus::PRESETS;
use coven_meta::Save;

/// Whether usage access (or, on FocusRun, the bell) is allowed, re-asked of the phone at most once a second
/// (each ask is a JNI call), so the card or link goes away soon after the player comes back from Settings.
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

/// The usage-access card shows until access is granted.
pub fn show_card(access: bool) -> bool {
    !access
}

/// The pays card's three rows (label, value, dimmed); rows swap rather than add so the card keeps its height.
/// A trailing ✨ or ✓ in the value is drawn, not typed: the fonts lack both.
pub fn pays(r: &Rewards, today: u64) -> [(&'static str, &'static str, bool); 3] {
    [
        if r.sessions == 0 { ("first session ever", "double pay ✨", false) } else { ("1 focused minute", "= 1 move", false) },
        ("finish the session", "a sealed bonus", false),
        // a full session claims the day and clears return_due together, so a due return means today is unclaimed
        if r.return_due {
            ("welcome back · first today", "+30", false)
        } else if r.last_day == Some(today) {
            ("first one today", "+10 ✓", true)
        } else {
            ("first one today", "+10", false)
        },
    ]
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
        if i == 3 {
            blocked(r, "your own length comes soon ✨");
        } else if tapped(r) {
            *pick = i;
        }
    }

    // what focus pays (the rules from PRODUCT §6)
    let card = k.r(16.0, 432.0, 358.0, 110.0);
    sv(card, 18.0 * m, m);
    twinkle(jw, k.p(374.0, 432.0), 18.0 * m, now, 0.5);
    let today = bonus::day(at, super::focus_done::local_offset(at));
    for (i, (l, r, dim)) in pays(&save.rewards, today).into_iter().enumerate() {
        let y = k.p(0.0, 465.0 + 29.0 * i as f32).y;
        let a = if dim { 0.45 } else { 1.0 };
        text_a(BODY, l, k.p(34.0, 0.0).x, y, 16.0 * m, fade(SV, a), 0.0);
        let (sparkle, check) = (r.strip_suffix(" ✨"), r.strip_suffix(" ✓"));
        let (r, x) = match sparkle.or(check) {
            Some(r) => (r, k.p(336.0, 0.0).x),
            None => (r, k.p(356.0, 0.0).x),
        };
        text_a(BODY, r, x, y, 16.0 * m, fade(CREAM, a), 1.0);
        let c = vec2(x + 11.0 * m, y - 6.0 * m);
        if sparkle.is_some() {
            jewel::sparkle(c, 8.0 * m, 0.0, CREAM);
        } else if check.is_some() {
            let (p, q, e) = (c + vec2(-5.0, 0.0) * m, c + vec2(-1.5, 4.0) * m, c + vec2(5.5, -5.0) * m);
            draw_line(p.x, p.y, q.x, q.y, 2.0 * m, fade(CREAM, a));
            draw_line(q.x, q.y, e.x, e.y, 2.0 * m, fade(CREAM, a));
        }
    }
    let on = save.apps.iter().filter(|a| a.on).count();
    let apps = link(&format!("distraction apps: {on} · edit"), k.p(16.0, 0.0).x, k.p(0.0, 570.0).y, 14.0 * m, m, 0.0);
    if tapped(apps) {
        ev = Some(Event::OpenApps);
    }
    if save.roll_due() {
        // the fonts have no sparkle glyph, so it's drawn after the words
        let (words, size, x) = ("your seal is waiting", 14.0 * m, k.p(344.0, 0.0).x);
        let seal = link(words, x, k.p(0.0, 570.0).y, size, m, 1.0);
        jewel::sparkle(vec2(x + 7.0 * m, seal.y + 4.0 * m), 10.0 * m, 0.0, CREAM);
        if tapped(seal) {
            ev = Some(Event::OpenSeal);
        }
    }

    // asked once, here, until it's granted; no popups and no reminders
    if show_card(access) {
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
        // pays an unbroken seal from the last session first; FocusRun shows the amount
        focus_run::note_seal(save.begin(at, PRESETS[*pick]));
        ev = Some(Event::Begin);
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_shows_until_access_is_granted() {
        assert!(show_card(false));
        assert!(!show_card(true));
    }

    #[test]
    fn pays_rows_follow_the_bonus_state() {
        let mut r = Rewards::default();
        assert_eq!(pays(&r, 5).map(|x| x.1), ["double pay ✨", "a sealed bonus", "+10"]);
        (r.sessions, r.last_day) = (1, Some(5));
        assert_eq!(pays(&r, 5)[0].1, "= 1 move");
        assert_eq!(pays(&r, 5)[2], ("first one today", "+10 ✓", true));
        assert_eq!(pays(&r, 6)[2], ("first one today", "+10", false)); // the next 6am day
        r.return_due = true;
        assert_eq!(pays(&r, 6)[2], ("welcome back · first today", "+30", false));
    }

    #[test]
    fn access_is_asked_at_most_once_a_second() {
        let mut a = super::Access::new();
        assert!(!a.check(0.0, || false));
        assert!(!a.check(0.5, || panic!("asked again within the second")));
        assert!(!a.check(1.0, || false)); // still shown, and still just this one card
        assert!(a.check(2.0, || true)); // granted: the card is gone
    }
}
