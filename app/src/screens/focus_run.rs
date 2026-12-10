//! "FocusRun": the spell circle, one star lit per focused minute. Also the session's clock, which runs on every
//! screen (peeking at the garden keeps the session going, though only the circle pays) and Main's way back.
use super::*;
use coven_meta::focus::{self, Phase, Session};
use coven_meta::{wander, Save};

/// Said plainly, never as a failure (PRODUCT §6).
pub fn wandered(n: u32) -> String {
    format!("{n} minute{} wandered", if n == 1 { "" } else { "s" })
}

thread_local!(static SEAL: std::cell::Cell<Option<(u32, f64)>> = const { std::cell::Cell::new(None) });
const SEAL_SECS: f64 = 5.0;

/// What Begin just paid from the old session's seal; FocusRun's top pill shows it for a few seconds.
pub fn note_seal(paid: Option<u32>) {
    SEAL.set(paid.map(|n| (n, get_time())));
}

/// The top pill's text: the seal's payout for `SEAL_SECS` after it was noted, then the break's hint.
fn seal_line(seal: Option<(u32, f64)>, now: f64) -> String {
    match seal.filter(|&(_, at)| now - at < SEAL_SECS) {
        Some((n, _)) => format!("+{n} from your seal"),
        None => "Play opens on the break".to_string(),
    }
}

/// The session clock and pay loop. `now` is whole real seconds, and is all that's stored. Desktop's F key runs the
/// session's active time 60× faster from the moment it's pressed (press again for 1×), by moving its start back (#70).
pub struct Clock {
    pub now: u64,
    real0: f64,
    scale: f64,
    /// Fast-forwarded seconds not yet moved into the session's start.
    skip: f64,
    /// `now` at the previous tick, to spot a long background gap.
    last: u64,
    saved: Option<Session>,
    bells: (Option<u64>, Option<u64>),
    phase: Option<Phase>,
    /// Set when the focus runs out by itself, wherever the player is; main.rs routes it to FocusDone (or BreakOver) and clears it there (#70).
    pub ran_out: bool,
    /// Whether the app is in front, from macroquad's minimize and restore events (Android's pause and resume).
    front: Front,
    sub: usize,
}

struct Front(bool);

impl miniquad::EventHandler for Front {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.0 = false;
    }
    fn window_restored_event(&mut self) {
        self.0 = true;
    }
}

impl Clock {
    pub fn new() -> Clock {
        let r = miniquad::date::now();
        let sub = utils::register_input_subscriber();
        Clock { now: r as u64, real0: r, scale: 1.0, skip: 0.0, last: r as u64, saved: None, bells: (None, None), phase: None, ran_out: false, front: Front(true), sub }
    }

    /// Once a frame, and once at launch: reads the dev key and pays what the clock says. `circle` is FocusRun on
    /// screen: while the game is in front only it pays (#105). True when the session changed, so the save needs writing.
    pub fn tick(&mut self, save: &mut Save, desktop: bool, circle: bool) -> bool {
        let real = miniquad::date::now();
        if desktop && is_key_pressed(KeyCode::F) {
            self.scale = if self.scale == 1.0 { 60.0 } else { 1.0 };
        }
        let (dt, last) = (real - self.real0, self.last);
        (self.real0, self.now, self.last) = (real, real as u64, real as u64);
        utils::repeat_all_miniquad_input(&mut self.front, self.sub);
        if let Some(s) = save.focus.as_mut() {
            if s.start > real as u64 {
                // begun on an older dev clock's fast time: a 1× relaunch isn't stuck (#70)
                s.start = real as u64;
            }
            if self.scale > 1.0 && !s.is_paused() && s.ended.is_none() {
                self.skip += dt * (self.scale - 1.0);
                let whole = self.skip as u64;
                (s.start, self.skip) = (s.start.saturating_sub(whole), self.skip - whole as f64);
            }
            if focus::backgrounded(last, self.now) {
                s.close_away(last); // no frame ran while backgrounded, so close the span where the last one did (#105)
            }
            s.look(self.now, self.front.0 && !circle);
            // the usage log only when a finished minute needs judging: once a minute, and on coming back
            let (from, to) = (s.start * 1000, self.now * 1000);
            let blocked = match s.unjudged(self.now) {
                0 => vec![],
                _ => wander::blocked(&crate::platform::foreground_log(from, to), &save.apps, from, to),
            };
            let due = s.recalc(self.now, &mut save.bank, &blocked);
            save.today.focused(self.now, super::focus_done::local_offset(self.now), due);
            let phase = s.phase(self.now);
            self.ran_out |= focus::ran_out(self.phase, phase, s.ended.is_some());
            self.phase = Some(phase);
        }
        // the phone's bells at the focus's end and the break's end (#106)
        let bells = save.focus.as_ref().map_or((None, None), |s| s.bells(self.now));
        for (brk, was, is) in [(false, self.bells.0, bells.0), (true, self.bells.1, bells.1)] {
            if was != is {
                is.map_or_else(|| crate::platform::cancel_bell(brk), |at| crate::platform::schedule_bell(at, brk));
            }
        }
        self.bells = bells;
        let dirty = save.focus != self.saved;
        if dirty {
            self.saved = save.focus.clone();
        }
        dirty
    }

    pub fn play_locked(&self, save: &Save) -> bool {
        save.focus.as_ref().is_some_and(|s| s.play_locked(self.now))
    }
}

fn clock_text(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// Main while focusing: the Play compact rests, and a pill under it shows the timer and leads back to the circle.
pub fn on_main(save: &Save, now: u64) -> Option<Event> {
    let s = save.focus.as_ref().filter(|s| s.play_locked(now))?;
    let k = Mock::new();
    let m = k.m;
    let c = k.p(206.0, 656.0);
    draw_circle(c.x, c.y, 84.0 * m, Color::new(0.07, 0.04, 0.17, 0.55));
    let pill = k.r(106.0, 718.0, 200.0, 30.0);
    sv(pill, 15.0 * m, m);
    moon(vec2(pill.x + 18.0 * m, pill.center().y), 6.0 * m);
    let left = s.focus_secs.saturating_sub(s.active_secs(now));
    let say = if s.is_paused() { "focus paused · back ›".to_string() } else { format!("focusing · {} ›", clock_text(left)) };
    text_a(BODY, &say, pill.x + 30.0 * m, pill.center().y + 4.5 * m, 13.0 * m, SV, 0.0);
    tapped(grow(pill, 8.0 * m)).then_some(Event::OpenFocus)
}

pub fn draw(save: &mut Save, now: u64, bell_on: bool, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let Some(s) = save.focus.as_mut() else { return Some(Event::Back) };
    if s.phase(now) != Phase::Focusing {
        return Some(Event::EndEarly); // the focus ran out: on to the totals and the break
    }
    let k = Mock::new();
    let (m, t) = (k.m, get_time() as f32);
    let mut ev = None;
    let n = (s.focus_secs / 60).max(1) as usize;
    let lit = (s.earned_min(now) as usize).min(n);
    let f = lit as f32 / n as f32;

    jw.glow(k.p(195.0, 300.0), 280.0 * m, Color::new(0.95, 0.7, 0.55, 0.05 + 0.3 * f));
    let spots = [[40., 150.], [330., 200.], [60., 440.], [320., 470.], [24., 300.], [350., 330.], [90., 96.], [290., 104.], [180., 560.], [30., 520.]];
    for (i, [x, y]) in spots.iter().take((f * spots.len() as f32).round() as usize).enumerate() {
        twinkle(jw, k.p(*x, *y), (12.0 + (i % 3) as f32 * 5.0) * m, t, i as f32 * 0.37);
    }
    text_a(BODY, &format!("focus · {n} min"), k.p(16.0, 0.0).x, k.p(0.0, 41.0).y, 13.0 * m, LBL, 0.0);
    let pill = k.r(196.0, 21.0, 176.0, 32.0);
    sv(pill, 16.0 * m, m);
    moon(vec2(pill.x + 18.0 * m, pill.center().y), 6.0 * m);
    let line = seal_line(SEAL.get(), get_time());
    text_a(BODY, &line, pill.x + 28.0 * m, pill.center().y + 4.5 * m, 13.0 * m, SV, 0.0);
    text_in(BODY, "T H E   M A G I C   I S", k.p(195.0, 0.0).x, k.p(0.0, 77.0).y, 11.0 * m, LBL);
    let stage = ["a tiny spark", "glimmering", "glowing", "shining bright", "radiant!"][((f * 5.0) as usize).min(4)];
    jw.glow(k.p(195.0, 96.0), 70.0 * m, Color::new(0.95, 0.83, 0.42, 0.25 + 0.4 * f));
    text_in(DECO, stage, k.p(195.0, 0.0).x, k.p(0.0, 105.0).y, 24.0 * m, CREAM);

    // the circle: rings, one star node per minute in {n/7} order, woven as they light; the six gems; the mana orb
    let c = k.p(195.0, 296.0);
    jw.glow(c, (180.0 + 110.0 * f) * m, Color::new(1.0, 0.85, 0.8, 0.06 + 0.25 * f));
    draw_circle_lines(c.x, c.y, 162.0 * m, 1.5 * m, fade(SV, 0.55));
    dotted(&circle_pts(c, 157.0 * m, 160), 7.0 * m, 1.0 * m, fade(SV, 0.5));
    draw_circle_lines(c.x, c.y, 150.0 * m, 10.0 * m, fade(SV, 0.12));
    let star = |i: usize| c + Vec2::from_angle((i * 7 % n) as f32 / n as f32 * TAU - TAU / 4.0) * 150.0 * m;
    for i in 1..lit {
        draw_line(star(i - 1).x, star(i - 1).y, star(i).x, star(i).y, 1.3 * m, fade(SV, 0.8));
    }
    for i in 0..n {
        let p = star(i);
        if i < lit {
            let r = if i + 1 == lit { 13.0 } else { 8.0 } * m;
            jw.glow(p, r * 2.2, Color::new(0.79, 0.72, 1.0, 0.7));
            jewel::sparkle(p, r, 0.0, WHITE);
        } else {
            draw_circle(p.x, p.y, 2.5 * m, hex(0x6b5fa8));
        }
    }
    for (i, &gem) in GEMS.iter().enumerate() {
        let a = -TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0;
        let on = f * 25.0 >= (i + 1) as f32 * 4.0; // all six by minute 24 of 25
        let p = c + Vec2::from_angle(a) * 166.0 * m;
        if on {
            jw.glow(p, 22.0 * m, fade(gem, 0.8));
        }
        jw.draw(i as u8, p, 9.0 * m, t, 4700 + i as u32, Pose { alpha: if on { 1.0 } else { 0.3 }, ..Default::default() });
    }
    jw.glow(c, (90.0 + 70.0 * f) * m, Color::new(1.0, 0.96, 0.78, 0.35));
    draw_circle(c.x, c.y, 84.5 * m, hex(0xa99fd6));
    draw_circle_lines(c.x, c.y, 82.0 * m, 3.0 * m, hex(0xf4f1ff));
    draw_circle(c.x, c.y, 75.5 * m, hex(0x1a1040));
    // mana rising in the orb: rose at the bottom to gold at the top, as full as the circle is lit
    let r = 74.0 * m;
    let mut y = r - 2.0 * r * f;
    while y < r {
        let w = (r * r - y * y).max(0.0).sqrt();
        let up = (r - y) / (2.0 * r);
        let col = if up < 0.5 { mix(hex(0xc94b85), ROSE, up * 2.0) } else { mix(ROSE, hex(0xf2d36b), up * 2.0 - 1.0) };
        draw_line(c.x - w, c.y + y, c.x + w, c.y + y, 1.6 * m, fade(col, 0.92));
        y += 1.2 * m;
    }
    dotted(&circle_pts(c, 74.0 * m, 64), 5.0 * m, 0.6 * m, fade(SV, 0.6));
    draw_arc(c.x - 2.0 * m, c.y + 4.0 * m, 24, 52.0 * m, 215.0, 4.0 * m, 60.0, fade(WHITE, 0.55));
    let left = s.focus_secs.saturating_sub(s.active_secs(now));
    text_in(DECO, &clock_text(left), c.x, c.y + 6.0 * m, 38.0 * m, WHITE);
    text_in(BODY, &format!("+{} moves", s.paid_min), c.x, c.y + 34.0 * m, 17.0 * m, CREAM);

    // Bumbleina channelling, and what she says
    let frame = k.r(16.0, 476.0, 96.0, 132.0);
    arch(jw, frame, m);
    bee.draw(k.p(64.0, 604.0), 120.0 * m, t, false);
    let says = ["ready when you are!", "ooh, a spark! keep going", "the circle is humming!", "I can feel the mana rising!", "so close, nearly a spell!"];
    let say = if s.is_paused() { "resting a moment~" } else { says[((f * 5.0) as usize).min(4)] };
    let bubble = k.r(124.0, 522.0, 250.0, 46.0);
    sv(bubble, 16.0 * m, m);
    let size = (15.0 * m).min(222.0 * m * 15.0 / text_w(SCRIPT, say, 15.0).max(1.0));
    text_a(SCRIPT, say, bubble.x + 14.0 * m, bubble.y + 30.0 * m, size, BLUSH, 0.0);

    let (pause, end) = (k.r(16.0, 618.0, 172.0, 48.0), k.r(202.0, 618.0, 172.0, 48.0));
    pill_button(pause, if s.is_paused() { "Resume" } else { "Pause" }, false, m, t);
    if tapped(pause) {
        if s.is_paused() {
            s.resume(now);
        } else {
            s.pause(now);
        }
    }
    pill_button(end, "End early", false, m, t);
    if tapped(end) {
        s.stop(now);
        ev = Some(Event::EndEarly);
    }
    let (head, tail) = ("every star you've lit is yours to keep · ", "peek at the garden");
    let (hw, tw) = (text_w(BODY, head, 13.0 * m), text_w(BODY, tail, 13.0 * m));
    let x0 = k.p(195.0, 0.0).x - (hw + tw) / 2.0;
    let y = k.p(0.0, 690.0).y;
    text_a(BODY, head, x0, y, 13.0 * m, LBL, 0.0);
    if tapped(link(tail, x0 + hw, y, 13.0 * m, m, 0.0)) && ev.is_none() { // its 44px rect overlaps End early
        ev = Some(Event::Back);
    }
    if s.wandered_min > 0 {
        text_in(BODY, &wandered(s.wandered_min), k.p(195.0, 0.0).x, k.p(0.0, 716.0).y, 13.0 * m, LBL);
    }
    if !bell_on && tapped(link("bell is off · turn on", k.p(195.0, 0.0).x, k.p(0.0, 744.0).y, 13.0 * m, m, 0.5)) {
        crate::platform::open_notification_settings();
    }
    ev
}

#[cfg(test)]
mod seal_line_tests {
    use super::seal_line;

    #[test]
    fn seal_shows_for_five_seconds() {
        assert_eq!(seal_line(Some((40, 10.0)), 14.9), "+40 from your seal");
        assert_eq!(seal_line(Some((40, 10.0)), 15.0), "Play opens on the break");
        assert_eq!(seal_line(None, 0.0), "Play opens on the break");
    }
}
