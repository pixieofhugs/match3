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

    // DESIGN PROTOTYPE (focus setup): choosing the size of the spell she'll cast
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    if let Ok(v) = std::env::var("SIGILS_PICK") { *pick = v.parse().unwrap_or(1); }
    let p = PRESETS[*pick];
    // Bumbleina in her mirror, her cloud beside her
    mirror(jw, bee, k.r(20.0, 78.0, 92.0, 150.0), m, now);
    let cloud_r = k.r(140.0, 98.0, 200.0, 78.0);
    super::cloud(&k, cloud_r, &["let's focus", "together!"], cloud_r.y + 21.0 * m, super::her_face().unwrap_or(k.p(66.0, 130.0)), now);

    // the spell to come: one star a minute, unlit, its orb empty; the orb says what it pays
    let sc = k.p(195.0, 372.0);
    spell(jw, sc, 104.0 * m, p.focus_min as usize, 0, now, m);
    // the stars waiting to be lit: one a minute, so the size of the choice shows
    let n = p.focus_min as usize;
    for i in 0..n {
        let q = sc + Vec2::from_angle(i as f32 / n as f32 * TAU - TAU / 4.0) * 104.0 * m;
        let tw = 0.55 + 0.3 * (now * 1.3 + i as f32 * 2.1).sin();
        jw.glow(q, 9.0 * m, Color::new(0.72, 0.82, 1.0, 0.25 * tw));
        jewel::sparkle(q, 4.2 * m, 0.0, fade(hex(0xe8e3ff), tw));
    }
    let first = save.rewards.sessions == 0;
    text_in(BODY, &p.focus_min.to_string(), cx, sc.y + 6.0 * m, 30.0 * m, CREAM);
    text_in(BODY, "moves", cx, sc.y + 21.0 * m, 11.0 * m, SV);
    // the seal she'll earn by finishing, pressed into the spell's foot, waiting
    let seal = k.p(195.0, 486.0);
    jw.glow(seal, 34.0 * m, Color::new(0.95, 0.45, 0.65, 0.3));
    for i in 0..9 {
        let q = seal + Vec2::from_angle(i as f32 * TAU / 9.0 + 0.3) * 17.0 * m;
        draw_circle(q.x, q.y, 6.0 * m, hex(0xa8285e));
    }
    draw_circle(seal.x, seal.y, 20.0 * m, hex(0xd9437f));
    draw_circle_lines(seal.x, seal.y, 14.0 * m, 1.4 * m, hex(0xa8285e));
    jewel::sparkle(seal, 11.0 * m, 0.0, BLUSH);
    text_in(BODY, "finish for a sealed bonus", cx, y(524.0), 12.0 * m, BLUSH);

    // the length: three numbers in star ink; the chosen one lit, its break as moons under it
    for i in 0..3 {
        let x = k.p(105.0 + i as f32 * 90.0, 0.0).x;
        let on = i == *pick;
        let at = vec2(x, y(574.0));
        if on {
            jw.glow(at - vec2(0.0, 8.0 * m), 46.0 * m, fade(ROSE, 0.35));
            jewel::sparkle(at + vec2(22.0 * m, -26.0 * m), 7.0 * m, now * 40.0, WHITE);
        }
        text_in(DECO, &PRESETS[i].focus_min.to_string(), x, at.y, if on { 30.0 } else { 22.0 } * m, if on { CREAM } else { fade(SV, 0.55) });
        text_in(BODY, "min", x, at.y + 16.0 * m, 11.0 * m, if on { SV } else { fade(SV, 0.45) });
        if tapped(Rect::new(x - 40.0 * m, at.y - 40.0 * m, 80.0 * m, 64.0 * m)) {
            *pick = i;
        }
    }
    waning_moons(jw, k.p(195.0, 624.0), p.break_min as usize, p.break_min as u64 * 60, 20.0 * m, m);
    text_in(BODY, &format!("then {} moons of rest", p.break_min), cx, y(648.0), 12.0 * m, LBL);
    // one quiet line for today's extra
    let today = bonus::day(at, super::focus_done::local_offset(at));
    let extra = if first { "first ever: double pay" } else if save.rewards.return_due { "welcome back: +30" } else if save.rewards.last_day == Some(today) { "" } else { "first one today: +10" };
    text_in(BODY, extra, cx, y(676.0), 13.0 * m, CREAM);

    let on = save.apps.iter().filter(|a| a.on).count();
    let apps = link(&format!("distraction apps: {on} · edit"), cx, y(708.0), 13.0 * m, m, 0.5);
    if tapped(apps) {
        ev = Some(Event::OpenApps);
    }
    let _ = (access, pays);

    let begin = k.r(36.0, 740.0, 318.0, 62.0);
    jw.glow(begin.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, 0.25));
    ribbon(begin, "Begin", 26.0 * m, m);
    if tapped(begin) {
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
