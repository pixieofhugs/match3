//! "FocusSetup": pick a session from `focus::PRESETS`; Begin starts it at `now`.
use super::*;
use coven_meta::bonus::Rewards;
use coven_meta::focus::{Preset, PRESETS};
use std::cell::Cell;

// DESIGN PROTOTYPE: the dial's minutes live here so main.rs's `focus_pick` needn't change; the build keeps them beside it
thread_local! { static MINS: Cell<u32> = const { Cell::new(0) }; static DRAG: Cell<bool> = const { Cell::new(false) }; }
const MIN_MINS: u32 = 5;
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

/// The ward row centred at mock y `cy`: one locket per app that's on (its initial in it), up to five and a "+n",
/// on a silver chain inside a breathing dotted ellipse, "warded" under it. Returns its tap rect.
fn ward(jw: &Jewels, k: &Mock, apps: &[coven_meta::wander::App], cy: f32, now: f32) -> Rect {
    let m = k.m;
    let on: Vec<_> = apps.iter().filter(|a| a.on).collect();
    let n = on.len().min(6);
    let (gap, r) = (38.0 * m, 13.0 * m);
    let cx = k.p(195.0, 0.0).x;
    let half = (n.max(1) as f32 - 1.0) * gap / 2.0;
    let wr = vec2(half + 36.0 * m, 26.0 * m);
    let breathe = 0.4 + 0.15 * (now * 1.4).sin();
    let ring: Vec<Vec2> = (0..72).map(|i| vec2(cx, cy) + Vec2::from_angle(i as f32 * TAU / 72.0 + now * 0.05) * wr).collect();
    dotted(&ring, 5.0 * m, 1.0 * m, fade(SV, breathe));
    jw.glow(vec2(cx, cy), wr.x, Color::new(0.6, 0.5, 1.0, 0.12));
    draw_line(cx - half - 22.0 * m, cy, cx + half + 22.0 * m, cy, 1.4 * m, fade(SV, 0.7)); // the chain
    for (i, x) in (0..n).map(|i| (i, cx - half + i as f32 * gap)) {
        let c = vec2(x, cy + (now * 1.2 + i as f32).sin() * 1.2 * m);
        locket(jw, c, r, m, 1.0, None, false);
        let s = if i == 5 && on.len() > 6 {
            format!("+{}", on.len() - 5)
        } else {
            on[i].pkg.rsplit('.').next().and_then(|w| w.chars().next()).map_or(String::new(), |ch| ch.to_uppercase().to_string())
        };
        text_in(DECO, &s, c.x, c.y + 5.0 * m, 13.0 * m, fade(SV, 0.85));
    }
    if n == 0 {
        jewel::sparkle(vec2(cx, cy), 9.0 * m, now * 20.0, fade(SV, 0.6)); // nothing warded yet: an empty ward
    }
    text_in(BODY, "warded", cx, cy + wr.y + 14.0 * m, 12.0 * m, LBL);
    Rect::new(cx - wr.x, cy - wr.y - 8.0 * m, 2.0 * wr.x, 2.0 * wr.y + 30.0 * m)
}

/// The minutes the dial is wound to when the finger sits `turn` of the way round (0 at the top, clockwise), one
/// minute a 6°. Past the top it stops at 60 or `MIN_MINS` instead of jumping round.
pub fn dial(old: u32, turn: f32) -> u32 {
    let new = (turn * 60.0).round() as u32;
    if old > 45 && new < 15 { 60 } else if old < 15 && new > 45 { MIN_MINS } else { new.clamp(MIN_MINS, 60) }
}

/// `pick` is the chosen preset, kept by the caller between visits. `access`: usage access is granted.
pub fn draw(pick: &mut usize, save: &mut Save, at: u64, access: bool, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    if MINS.get() == 0 { MINS.set(PRESETS[*pick].focus_min); }
    // DESIGN PROTOTYPE (focus setup): the spell is a dial; wind it round to set the minutes
    // back hangs as a charm from the top edge, like FocusRun's Pause and End early
    let back = charm(jw, k.p(40.0, -4.0), 20.0 * m, "", Charm::Back, m, now, 0.6);
    let mut ev = tapped(back).then_some(Event::Back);
    heading("Focus", k.p(80.0, 47.0), 24.0 * m, 0.0);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    if let Ok(v) = std::env::var("SIGILS_PICK") { *pick = v.parse().unwrap_or(1); MINS.set(PRESETS[*pick].focus_min); }
    if let Some(v) = std::env::var("SIGILS_MINS").ok().and_then(|v| v.parse().ok()) { MINS.set(v); }
    // Bumbleina in her mirror, her cloud beside her
    // Bumbleina centred in her mirror, her cloud under it
    mirror(jw, bee, k.r(141.0, 70.0, 108.0, 176.0), m, now);
    let cloud_r = k.r(105.0, 260.0, 180.0, 56.0);
    super::cloud(&k, cloud_r, &["let's focus together!"], cloud_r.y + 16.0 * m, super::her_face().unwrap_or(k.p(195.0, 130.0)), now);

    // the spell to come, unlit: a full turn is an hour, one waiting star a minute clockwise from the top
    let (sc, rad) = (k.p(195.0, 440.0), 104.0 * m);
    if is_mouse_button_down(MouseButton::Left) {
        let d = pointer() - sc;
        if (0.55..1.45).contains(&(d.length() / rad)) || DRAG.get() {
            DRAG.set(true);
            let turn = (d.x.atan2(-d.y) / TAU).rem_euclid(1.0); // 0 at the top, clockwise
            MINS.set(dial(MINS.get(), turn));
        }
    } else {
        DRAG.set(false);
    }
    let n = MINS.get();
    let p = Preset { focus_min: n, break_min: (n / 5).max(1) };
    if let Some(i) = PRESETS.iter().position(|q| q.focus_min == n) { *pick = i; }
    let at_turn = |f: f32| sc + Vec2::from_angle(f * TAU - TAU / 4.0) * rad;
    spell(jw, sc, rad, n as usize, 0, now, m);
    // the wound part of the dial: a soft rose track from the top round to the handle
    draw_arc(sc.x, sc.y, 96, rad - 3.0 * m, -90.0, 6.0 * m, n as f32 * 6.0, fade(ROSE, 0.28));
    draw_arc(sc.x, sc.y, 96, rad - 0.8 * m, -90.0, 1.6 * m, n as f32 * 6.0, fade(BLUSH, 0.7));
    for i in 0..n {
        let q = at_turn(i as f32 / 60.0);
        let tw = 0.7 + 0.3 * (now * 1.3 + i as f32 * 2.1).sin();
        jw.glow(q, 10.0 * m, Color::new(0.72, 0.82, 1.0, 0.35 * tw));
        jewel::sparkle(q, if i % 5 == 0 { 7.0 } else { 5.0 } * m, 0.0, fade(hex(0xf2eeff), tw));
    }
    // the wand-tip handle where the stars stop: the bit you turn
    let h = at_turn(n as f32 / 60.0);
    let pulse = 0.8 + 0.2 * (now * 2.4).sin();
    jw.glow(h, 26.0 * m, fade(ROSE, 0.45 * pulse));
    draw_circle(h.x, h.y, 11.0 * m, FRAME);
    draw_circle(h.x, h.y, 9.5 * m, hex(0xd9437f));
    jewel::sparkle(h, 15.0 * m * pulse, now * 30.0, WHITE);
    text_in(DECO, &n.to_string(), cx, sc.y + 8.0 * m, 34.0 * m, CREAM);
    text_in(BODY, "min", cx, sc.y + 26.0 * m, 12.0 * m, SV);
    // the seal she'll earn by finishing, pressed into the spell's foot, waiting
    let seal = k.p(195.0, 570.0);
    jw.glow(seal, 30.0 * m, Color::new(0.95, 0.45, 0.65, 0.3));
    for i in 0..9 {
        let q = seal + Vec2::from_angle(i as f32 * TAU / 9.0 + 0.3) * 15.0 * m;
        draw_circle(q.x, q.y, 5.0 * m, hex(0xa8285e));
    }
    draw_circle(seal.x, seal.y, 17.0 * m, hex(0xd9437f));
    draw_circle_lines(seal.x, seal.y, 12.0 * m, 1.3 * m, hex(0xa8285e));
    jewel::sparkle(seal, 9.0 * m, 0.0, BLUSH);

    // the break: one moon a minute, no words
    waning_moons(jw, k.p(195.0, 618.0), p.break_min as usize, p.break_min as u64 * 60, 20.0 * m, m);

    // the ward: the apps the spell keeps out, each sealed in a little silver locket on a chain, inside a dotted ward ring
    if tapped(ward(jw, &k, &save.apps, y(672.0), now)) {
        ev = Some(Event::OpenApps);
    }
    let _ = (access, pays, at);

    let begin = k.r(36.0, 740.0, 318.0, 62.0);
    jw.glow(begin.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, 0.25));
    ribbon(begin, "Begin", 26.0 * m, m);
    if tapped(begin) {
        focus_run::note_seal(save.begin(at, p));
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
    fn the_dial_winds_a_minute_a_6_degrees_and_stops_at_the_top() {
        assert_eq!(dial(25, 0.25), 15);
        assert_eq!(dial(25, 40.0 / 60.0), 40);
        assert_eq!(dial(10, 0.01), MIN_MINS);
        assert_eq!(dial(58, 0.02), 60); // over the top from 58: held at an hour
        assert_eq!(dial(6, 0.95), MIN_MINS); // back past the top from 6: held at the least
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
