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

    // the circle: rings, one star node per minute in {n/7} order, woven as they light; the six gems; the focus-mana orb
    let c = k.p(195.0, 300.0);
    let age = minute_age(lit, get_time()); // seconds since the newest star lit: each minute is a little moment
    let pop = (age / 0.5).min(1.0);
    let surge = (1.0 - age / 1.4).max(0.0);
    jw.glow(c, (180.0 + 110.0 * f) * m, Color::new(0.55, 0.78, 1.0, 0.06 + 0.22 * f + 0.1 * surge));
    draw_circle_lines(c.x, c.y, 162.0 * m, 1.5 * m, fade(SV, 0.55));
    let turn = t * TAU / 240.0; // the dotted ring turns once every four minutes
    dotted(&(0..160).map(|i| c + Vec2::from_angle(i as f32 * TAU / 160.0 + turn) * 157.0 * m).collect::<Vec<_>>(), 7.0 * m, 1.0 * m, fade(SV, 0.5));
    draw_circle_lines(c.x, c.y, 150.0 * m, 10.0 * m, fade(SV, 0.12));
    let star = |i: usize| c + Vec2::from_angle((i * 7 % n) as f32 / n as f32 * TAU - TAU / 4.0) * 150.0 * m;
    for i in 1..lit {
        // the newest threads glow, older ones settle back so the weave stays a constellation, not a tangle
        let a = 0.3 + 0.55 * ((i + 8) as f32 - lit as f32).clamp(0.0, 8.0) / 8.0;
        let (p0, p1) = (star(i - 1), star(i));
        let p1 = if i + 1 == lit { p0.lerp(p1, (age / 0.6).min(1.0)) } else { p1 }; // the new thread draws itself
        draw_line(p0.x, p0.y, p1.x, p1.y, 1.3 * m, fade(SV, a));
    }
    if lit >= 2 {
        // a comet of light runs the woven path, start to newest star, every 12s
        let s = (t / 12.0).fract() * (lit - 1) as f32;
        let p = star(s as usize).lerp(star(s as usize + 1), s.fract());
        jw.glow(p, 14.0 * m, Color::new(0.75, 0.88, 1.0, 0.8));
        jewel::sparkle(p, 5.0 * m, 45.0, WHITE);
    }
    for i in 0..n {
        let p = star(i);
        if i < lit {
            let newest = i + 1 == lit;
            let r = if newest { 13.0 * back_out(pop) * (1.0 + 0.06 * (t * 2.4).sin()) } else { 8.0 } * m;
            jw.glow(p, r * 2.2, Color::new(0.72, 0.82, 1.0, 0.7));
            jewel::sparkle(p, r, 0.0, WHITE);
            if newest && age < 0.9 {
                draw_circle_lines(p.x, p.y, (6.0 + 44.0 * age) * m, 2.0 * m, fade(LIGHT_OF[4], 1.0 - age / 0.9));
            }
        } else {
            draw_circle(p.x, p.y, 2.5 * m, hex(0x6b5fa8));
        }
    }
    for (i, &gem) in GEMS.iter().enumerate() {
        // the six runes sit in sockets inside the circle of stars, and light at every 4 minutes (all six by minute 24 of 25)
        let a = -TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0;
        let on = f * 25.0 >= (i + 1) as f32 * 4.0;
        let p = c + Vec2::from_angle(a) * 116.0 * m;
        draw_circle(p.x, p.y, 21.0 * m, fade(FRAME, 0.92));
        draw_circle_lines(p.x, p.y, 21.0 * m, 1.5 * m, fade(SV, if on { 0.9 } else { 0.45 }));
        if on {
            jw.glow(p, 36.0 * m, fade(gem, 0.85));
        }
        jw.draw(i as u8, p, 15.0 * m, t, 4700 + i as u32, Pose { alpha: if on { 1.0 } else { 0.35 }, ..Default::default() });
    }
    jw.glow(c, (90.0 + 70.0 * f + 30.0 * surge) * m, Color::new(0.8, 0.92, 1.0, 0.3));
    mana_orb(c, 74.0 * m, f, t, surge, m);
    let left = s.focus_secs.saturating_sub(s.active_secs(now));
    text_in(DECO, &clock_text(left), c.x, c.y + 8.0 * m, 38.0 * m, hex(0x0f1a3d)); // a soft drop so it reads on light mana
    text_in(DECO, &clock_text(left), c.x, c.y + 6.0 * m, 38.0 * m, WHITE);
    text_in(BODY, &format!("+{} moves", s.paid_min), c.x, c.y + 35.5 * m, 17.0 * m, hex(0x0f1a3d));
    text_in(BODY, &format!("+{} moves", s.paid_min), c.x, c.y + 34.0 * m, 17.0 * m, WHITE);

    // Bumbleina channelling in a magic mirror, and what she says in her cloud
    let style = MIRROR.with(|v| *v.get_or_init(|| std::env::var("SIGILS_MIRROR").ok().and_then(|v| v.parse().ok()).unwrap_or(0)));
    mirror(jw, bee, style, &k, t);
    let says = ["ready when you are!", "ooh, a spark! keep going", "the circle is humming!", "I can feel the mana rising!", "so close, nearly a spell!"];
    let say = if s.is_paused() { "resting a moment~" } else { says[((f * 5.0) as usize).min(4)] };
    let w = (text_w(SCRIPT, say, 14.0 * m) / m + 44.0).clamp(110.0, 220.0);
    let r = k.r(158.0 + (216.0 - w) / 2.0, 500.0, w, 64.0);
    cloud(&k, r, &[say], r.y + 19.0 * m, her_face().unwrap_or(k.p(80.0, 520.0)), t);

    // Pause and End early hang as charms from a beaded silver garland
    let (g0, g1, sag) = (k.p(28.0, 652.0), k.p(362.0, 652.0), 18.0 * m);
    let gp = |u: f32| g0.lerp(g1, u) + vec2(0.0, sag * 4.0 * u * (1.0 - u));
    for j in 0..40 {
        let (a, b) = (gp(j as f32 / 40.0), gp((j + 1) as f32 / 40.0));
        draw_line(a.x, a.y, b.x, b.y, 1.5 * m, fade(SV, 0.7));
    }
    for j in 0..=16 {
        let q = gp(j as f32 / 16.0);
        draw_circle(q.x, q.y, if j % 4 == 0 { 3.2 } else { 2.0 } * m, if j % 4 == 0 { LIGHT_OF[4] } else { SV });
    }
    for q in [g0, g1] {
        jewel::sparkle(q, 9.0 * m, 0.0, WHITE);
    }
    let paused = s.is_paused();
    let pause = charm(jw, gp(0.33), 30.0 * m, if paused { "resume" } else { "pause" }, Charm::Pause(paused), m, t, 0.0);
    if tapped(pause) {
        if paused {
            s.resume(now);
        } else {
            s.pause(now);
        }
    }
    let end = charm(jw, gp(0.67), 30.0 * m, "end early", Charm::End, m, t, 1.7);
    if tapped(end) {
        s.stop(now);
        ev = Some(Event::EndEarly);
    }
    let (head, tail) = ("every star you've lit is yours to keep · ", "peek at the garden");
    let (hw, tw) = (text_w(BODY, head, 13.0 * m), text_w(BODY, tail, 13.0 * m));
    let x0 = k.p(195.0, 0.0).x - (hw + tw) / 2.0;
    let y = k.p(0.0, 806.0).y;
    text_a(BODY, head, x0, y, 13.0 * m, LBL, 0.0);
    if tapped(link(tail, x0 + hw, y, 13.0 * m, m, 0.0)) && ev.is_none() { // its 44px rect sits near the End early charm
        ev = Some(Event::Back);
    }
    if s.wandered_min > 0 {
        text_in(BODY, &wandered(s.wandered_min), k.p(195.0, 0.0).x, k.p(0.0, 826.0).y, 13.0 * m, LBL);
    }
    if !bell_on && tapped(link("bell is off · turn on", k.p(195.0, 0.0).x, k.p(0.0, 842.0).y, 13.0 * m, m, 0.5)) {
        crate::platform::open_notification_settings();
    }
    ev
}

thread_local!(static MIRROR: std::cell::OnceCell<usize> = const { std::cell::OnceCell::new() });
thread_local!(static LIT: std::cell::Cell<(usize, f64)> = const { std::cell::Cell::new((usize::MAX, 0.0)) });

/// Seconds since `lit` last went up. Opening the screen doesn't count as a new star, so it doesn't replay the moment.
fn minute_age(lit: usize, now: f64) -> f32 {
    let (was, _) = LIT.get();
    if lit != was {
        LIT.set((lit, if was == usize::MAX || lit < was { now - 10.0 } else { now }));
    }
    (now - LIT.get().1) as f32
}

/// 0→1 with a small overshoot, for the new star's pop.
fn back_out(x: f32) -> f32 {
    let x = x - 1.0;
    1.0 + 2.7 * x * x * x + 1.7 * x * x
}

/// Focus mana (sky, the focus gem's colour): liquid starlight rising in a glass orb as the circle lights, with a
/// moving surface, motes drifting up through it and a gold crest near the end. `surge` lifts the wave as a star lands.
fn mana_orb(c: Vec2, r: f32, f: f32, t: f32, surge: f32, m: f32) {
    draw_circle(c.x, c.y, r + 10.5 * m, hex(0xa99fd6)); // the silver rim, light from the top
    draw_circle_lines(c.x, c.y, r + 8.0 * m, 3.0 * m, hex(0xf4f1ff));
    draw_circle_lines(c.x, c.y, r + 1.5 * m, 1.5 * m, hex(0x6f64a8));
    draw_circle(c.x, c.y, r, hex(0x10163a));
    let level = c.y + r - 2.0 * r * f;
    let amp = (2.0 + 4.0 * surge) * m;
    let wave = |x: f32, ph: f32| level + amp * ((x - c.x) / (11.0 * m) + t * 1.7 + ph).sin() + amp * 0.5 * ((x - c.x) / (19.0 * m) - t * 1.1 + ph).sin();
    let crest = mix(LIGHT_OF[4], CREAM, ((f - 0.8) / 0.2).clamp(0.0, 1.0));
    let col = |y: f32| {
        let u = ((c.y + r - y) / (2.0 * r)).clamp(0.0, 1.0); // 0 at the bottom of the orb
        let top = ((c.y + r - level) / (2.0 * r)).max(0.01);
        let v = (u / top).min(1.0); // 0 at the bottom of the mana, 1 at its surface
        if v < 0.8 { mix(hex(0x1d3f8f), hex(0x4f9be8), v / 0.8) } else { mix(hex(0x4f9be8), crest, (v - 0.8) / 0.2) }
    };
    if f > 0.0 {
        let cols = 72;
        for (ph, a) in [(2.1, 0.45), (0.0, 0.95)] {
            // the back wave, then the front one: two layers give the surface depth
            for i in 0..cols {
                let (x0, x1) = (c.x - r + 2.0 * r * i as f32 / cols as f32, c.x - r + 2.0 * r * (i + 1) as f32 / cols as f32);
                let span = |x: f32| {
                    let h = (r * r - (x - c.x).powi(2)).max(0.0).sqrt();
                    (wave(x, ph).clamp(c.y - h, c.y + h), c.y + h)
                };
                let ((ta, ba), (tb, bb)) = (span(x0), span(x1));
                let v = |x: f32, y: f32| Vertex::new(x, y, 0.0, 0.0, 0.0, fade(col(y), a));
                draw_mesh(&Mesh { vertices: vec![v(x0, ta), v(x1, tb), v(x1, bb), v(x0, ba)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
            }
        }
        for i in 0..cols {
            let (x0, x1) = (c.x - r + 2.0 * r * i as f32 / cols as f32, c.x - r + 2.0 * r * (i + 1) as f32 / cols as f32);
            let (y0, y1) = (wave(x0, 0.0), wave(x1, 0.0));
            if (vec2(x0, y0) - c).length() < r - 1.0 && (vec2(x1, y1) - c).length() < r - 1.0 {
                draw_line(x0, y0, x1, y1, 1.6 * m, fade(WHITE, 0.75)); // the bright meniscus
            }
        }
        // motes of starlight drift up through the mana and wink out at the surface
        for i in 0..12 {
            let h = crate::jewel::hash(9100, i);
            let x = c.x + (h - 0.5) * 1.5 * r;
            let y = c.y + r - ((t * (0.05 + 0.05 * crate::jewel::hash(9200, i)) + h).fract()) * (c.y + r - level);
            let below = y > wave(x, 0.0) + 3.0 * m && (vec2(x, y) - c).length() < r - 3.0 * m;
            if below {
                let a = ((y - level) / (14.0 * m)).clamp(0.0, 1.0);
                jewel::sparkle(vec2(x, y), (2.0 + 2.0 * crate::jewel::hash(9300, i)) * m, 0.0, fade(WHITE, 0.85 * a));
            }
        }
    }
    dotted(&circle_pts(c, r - 4.0 * m, 64), 5.0 * m, 0.6 * m, fade(SV, 0.35));
    // the glass: a curved shine top-left, tapering at both ends, a small glint and a sky bounce at the bottom
    for (w, a) in [(4.0, 0.12), (2.5, 0.25), (1.5, 0.5)] {
        draw_arc(c.x, c.y, 48, r - 10.0 * m, 200.0 + (4.0 - w) * 6.0, w * m, 60.0 - (4.0 - w) * 12.0, fade(WHITE, a));
    }
    draw_circle(c.x - 0.28 * r, c.y - 0.62 * r, 3.0 * m, fade(WHITE, 0.8));
    draw_arc(c.x, c.y, 48, r - 6.0 * m, 40.0, 2.5 * m, 100.0, fade(LIGHT_OF[4], 0.35));
}

/// Closed outline of an arch: a round top on straight sides, small rounded feet.
fn arch_pts(r: Rect) -> Vec<Vec2> {
    let (rad, foot) = (r.w / 2.0, 12.0f32.min(r.w / 4.0));
    let top = vec2(r.center().x, r.y + rad);
    let mut v: Vec<Vec2> = (0..=32).map(|i| top + Vec2::from_angle(TAU / 2.0 + i as f32 * TAU / 64.0) * rad).collect();
    for (cx, a0) in [(r.right() - foot, 0.0), (r.x + foot, TAU / 4.0)] {
        v.extend((0..=8).map(|i| vec2(cx, r.bottom() - foot) + Vec2::from_angle(a0 + i as f32 * TAU / 32.0) * foot));
    }
    v
}

/// A pointed (lancet) arch: two curves meeting at a tip, like a little chapel window.
fn lancet_pts(r: Rect) -> Vec<Vec2> {
    let (x0, x1, tip, sh) = (r.x, r.right(), vec2(r.center().x, r.y), r.y + r.w * 0.62);
    let bez = |a: Vec2, b: Vec2, c: Vec2, d: Vec2, u: f32| a * (1.0 - u).powi(3) + b * 3.0 * u * (1.0 - u).powi(2) + c * 3.0 * u * u * (1.0 - u) + d * u.powi(3);
    let mut v: Vec<Vec2> = (0..=16).map(|i| bez(vec2(x0, sh), vec2(x0, r.y + r.w * 0.2), vec2(tip.x - r.w * 0.18, r.y + 8.0), tip, i as f32 / 16.0)).collect();
    v.extend((1..=16).map(|i| bez(tip, vec2(tip.x + r.w * 0.18, r.y + 8.0), vec2(x1, r.y + r.w * 0.2), vec2(x1, sh), i as f32 / 16.0)));
    v.extend([vec2(x1, r.bottom()), vec2(x0, r.bottom())]);
    v
}

/// An ellipse, `n` points; with `scallop` > 0 its edge bulges into `bumps` round puffs, like a cloud.
fn oval_pts(c: Vec2, a: f32, b: f32, scallop: f32, bumps: f32) -> Vec<Vec2> {
    (0..120)
        .map(|i| {
            let th = i as f32 * TAU / 120.0;
            let k = 1.0 + scallop * ((bumps * th / 2.0).cos().abs() - 0.6);
            c + vec2(th.cos() * a, th.sin() * b) * k
        })
        .collect()
}

/// Bumbleina's magic mirror, five looks to pick from (SIGILS_MIRROR=0..4): moon arch, chapel window, hand mirror,
/// cloud mirror, gem tiara. Glass with a soft inner light and two reflection streaks, her, then the silver rim
/// wearing the board's star line, then the look's own ornament.
/// shortcut: the four looks Molly doesn't pick get deleted once she picks one.
fn mirror(jw: &Jewels, bee: &bumbleina::Rig, style: usize, k: &Mock, t: f32) {
    let m = k.m;
    let (pts, feet, tall) = match style {
        1 => (lancet_pts(k.r(16.0, 452.0, 116.0, 190.0)), k.p(74.0, 630.0), 140.0),
        2 => (oval_pts(k.p(74.0, 532.0), 58.0 * m, 74.0 * m, 0.0, 0.0), k.p(74.0, 598.0), 124.0),
        3 => (oval_pts(k.p(74.0, 552.0), 60.0 * m, 84.0 * m, 0.09, 14.0), k.p(74.0, 626.0), 136.0),
        _ => (arch_pts(k.r(16.0, 470.0, 116.0, 172.0)), k.p(74.0, 630.0), 140.0),
    };
    let n = pts.len() as f32;
    let c = pts.iter().fold(Vec2::ZERO, |a, &p| a + p) / n;
    // the glass: lit from the middle, deep at the rim
    let v = |p: Vec2, col: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col);
    let mut vertices = vec![v(c, hex(0x463494))];
    vertices.extend(pts.iter().map(|&p| v(p, hex(0x150d38))));
    let indices = (0..pts.len() as u16).flat_map(|i| [0, i + 1, (i + 1) % pts.len() as u16 + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let (w, h) = (hi - lo).into();
    for (off, wd, a) in [(0.0, 9.0, 0.07), (0.16, 4.0, 0.1)] {
        let (p0, p1) = (lo + vec2(w * (0.2 + off), h * 0.62), lo + vec2(w * (0.62 + off), h * 0.22));
        draw_line(p0.x, p0.y, p1.x, p1.y, wd * m, fade(WHITE, a));
    }
    bee.draw(feet, tall * m, t, false);
    if style == 2 {
        // the hand mirror's handle and a rose bow at its neck
        let (top, bot) = (k.p(74.0, 604.0), k.p(74.0, 650.0));
        draw_line(top.x, top.y, bot.x, bot.y, 13.0 * m, FRAME);
        draw_line(top.x, top.y, bot.x, bot.y, 9.0 * m, hex(0xb9b0e0));
        draw_line(top.x - 1.5 * m, top.y, bot.x - 1.5 * m, bot.y, 2.5 * m, hex(0xf4f1ff));
        draw_circle(bot.x, bot.y + 4.0 * m, 8.0 * m, FRAME);
        draw_circle(bot.x, bot.y + 4.0 * m, 6.0 * m, LIGHT_OF[4]);
        let b = k.p(74.0, 610.0);
        for sx in [-1.0, 1.0] {
            draw_triangle(b, b + vec2(sx * 18.0, -9.0) * m, b + vec2(sx * 18.0, 9.0) * m, ROSE);
            draw_line(b.x, b.y, b.x + sx * 9.0 * m, b.y + 16.0 * m, 4.0 * m, ROSE);
        }
        draw_circle(b.x, b.y, 5.0 * m, hex(0xf7a0c6));
    }
    // the silver rim, then the star line on it
    super::outline(&pts, 8.0 * m, FRAME);
    super::outline(&pts, 5.0 * m, hex(0xb9b0e0));
    super::outline(&pts, 2.0 * m, hex(0xf4f1ff));
    star_path(&pts, m, 0.9, 7300 + style as u32, t, 0.0);
    let tw = |s: f32| 0.6 + 0.4 * (t * 2.4 + s).sin();
    match style {
        1 => {
            // a big star on the tip and a sky gem where the window's sill would be
            let tip = k.p(74.0, 452.0);
            jw.glow(tip, 26.0 * m, Color::new(0.75, 0.85, 1.0, 0.8));
            jewel::sparkle(tip, 19.0 * m * tw(0.0), 0.0, WHITE);
            jw.draw(4, k.p(74.0, 642.0), 10.0 * m, t, 7401, Pose::default());
        }
        2 => {
            for (i, a) in [200.0f32, 270.0, 340.0].into_iter().enumerate() {
                let p = k.p(74.0, 532.0) + Vec2::from_angle(a.to_radians()) * vec2(58.0, 74.0) * m;
                jw.draw([0usize, 4, 5][i] as u8, p, 7.0 * m, t, 7500 + i as u32, Pose::default());
            }
        }
        3 => {
            for (dx, s) in [(-46.0, 0.0), (52.0, 1.7)] {
                jewel::sparkle(k.p(74.0 + dx, 478.0), 10.0 * m * tw(s), 0.0, WHITE);
            }
        }
        4 => {
            // a tiara of the six runes round the arch, a tall star at its crown
            let top = k.p(74.0, 528.0);
            for i in 0..6 {
                let a = TAU / 2.0 + (i as f32 + 0.5) * TAU / 12.0;
                let p = top + Vec2::from_angle(a) * 58.0 * m;
                jw.draw(i as u8, p, 7.0 * m, t, 7600 + i as u32, Pose::default());
            }
            let crown = k.p(74.0, 458.0);
            jw.glow(crown, 24.0 * m, Color::new(0.75, 0.85, 1.0, 0.8));
            jewel::sparkle(crown, 17.0 * m * tw(0.4), 0.0, WHITE);
        }
        _ => {
            // a crescent moon crest and a plinth with three beads
            let crest = k.p(74.0, 462.0);
            jw.glow(crest, 22.0 * m, Color::new(1.0, 0.95, 0.75, 0.7));
            moon(crest, 11.0 * m);
            for (dx, s) in [(-22.0, 0.0), (22.0, 1.3)] {
                jewel::sparkle(k.p(74.0 + dx, 466.0), 7.0 * m * tw(s), 0.0, WHITE);
            }
            let plinth = k.r(30.0, 640.0, 88.0, 10.0);
            rrect_fill(plinth, 5.0 * m, |u| mix(hex(0xf4f1ff), hex(0xa99fd6), u));
            for dx in [-20.0, 0.0, 20.0] {
                draw_circle(plinth.center().x + dx * m, plinth.center().y, 2.5 * m, LIGHT_OF[4]);
            }
        }
    }
}

enum Charm {
    Pause(bool),
    End,
}

/// A round silver charm hanging from the garland at `hook` on a short thread, swaying a little, with a caption under
/// it. Returns its tap rect (charm plus caption).
#[allow(clippy::too_many_arguments)]
fn charm(jw: &Jewels, hook: Vec2, r: f32, label: &str, kind: Charm, m: f32, t: f32, phase: f32) -> Rect {
    let c = hook + vec2((t * 1.3 + phase).sin() * 2.0 * m, 14.0 * m + r);
    draw_line(hook.x, hook.y, c.x, c.y - r - 6.0 * m, 1.5 * m, fade(SV, 0.8));
    draw_circle_lines(c.x, c.y - r - 3.5 * m, 3.5 * m, 1.5 * m, SV); // the jump ring
    let face = match kind {
        Charm::Pause(_) => GEMS[4],
        Charm::End => GEMS[5],
    };
    jw.glow(c, r * 1.6, fade(face, 0.35));
    draw_circle(c.x, c.y, r + 4.5 * m, FRAME);
    draw_circle(c.x, c.y, r + 2.5 * m, hex(0xd9d2f5));
    draw_circle(c.x, c.y, r, hex(0x1a1040));
    draw_circle(c.x - 0.18 * r, c.y - 0.22 * r, r * 0.7, fade(mix(hex(0x1a1040), face, 0.35), 0.9));
    draw_circle_lines(c.x, c.y, r - 3.0 * m, 1.0 * m, fade(face, 0.6));
    match kind {
        Charm::Pause(false) => {
            for dx in [-6.0, 6.0] {
                let x = c.x + dx * m;
                draw_line(x, c.y - 9.0 * m, x, c.y + 9.0 * m, 5.0 * m, WHITE);
                draw_circle(x, c.y - 9.0 * m, 2.5 * m, WHITE);
                draw_circle(x, c.y + 9.0 * m, 2.5 * m, WHITE);
            }
        }
        Charm::Pause(true) => draw_triangle(c + vec2(-6.0, -10.0) * m, c + vec2(-6.0, 10.0) * m, c + vec2(11.0, 0.0) * m, WHITE),
        Charm::End => {
            jewel::sparkle(c, 13.0 * m, 0.0, WHITE);
            draw_circle(c.x, c.y, 2.5 * m, face);
        }
    }
    draw_arc(c.x, c.y, 32, r - 5.0 * m, 205.0, 2.5 * m, 50.0, fade(WHITE, 0.6)); // its shine
    jewel::sparkle(c + vec2(0.72, -0.72) * r, 6.0 * m, 0.0, fade(WHITE, 0.6 + 0.4 * (t * 2.4 + phase).sin()));
    text_in(BODY, label, c.x, c.y + r + 22.0 * m, 14.0 * m, SV);
    Rect::new(c.x - r - 12.0 * m, c.y - r - 10.0 * m, 2.0 * r + 24.0 * m, 2.0 * r + 40.0 * m)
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
