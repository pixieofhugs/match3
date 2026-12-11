//! "FocusDone": session totals, the bonuses and the sealed roll, and the buds that bloomed.
use super::*;
use coven_meta::focus::Phase;
use coven_meta::Save;

/// Local UTC offset in seconds, for the 6am day start.
pub fn local_offset(now: u64) -> i32 {
    #[cfg(unix)]
    {
        // SAFETY: localtime_r only writes into the zeroed tm we hand it.
        let (t, mut tm) = (now as libc::time_t, unsafe { std::mem::zeroed::<libc::tm>() });
        if !unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
            return tm.tm_gmtoff as i32;
        }
    }
    0
}

/// Pays the session's one-time bonuses, blooms the buds and grants its XP once it's past its focus; true when the save changed.
pub fn settle(save: &mut Save, now: u64) -> bool {
    save.settle(now, local_offset(now))
}

/// The buds card's button: See when something bloomed, else Garden, never a road to an empty Bloom (#257).
fn buds_button(new: usize) -> (&'static str, Event) {
    if new > 0 { ("See", Event::OpenBloom) } else { ("Garden", Event::Garden) }
}

pub fn draw(save: &mut Save, at: u64, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let Save { bank, focus, rewards, garden, .. } = save;
    let session = focus.as_ref();
    let b = session.and_then(|s| s.bonus.clone()).unwrap_or_default();
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    heading("all done!", vec2(cx, y(56.0)), 30.0 * m, 0.5);

    // the break, as a row of moons that wane one a minute
    if let Some(s) = session.filter(|s| s.phase(at) == Phase::OnBreak) {
        let left = (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at));
        let n = (s.break_secs / 60).clamp(1, 10) as usize;
        for i in 0..n {
            let p = k.p(195.0 + (i as f32 - (n - 1) as f32 / 2.0) * 22.0, 82.0);
            let full = (left as f32 / 60.0 - i as f32).clamp(0.0, 1.0);
            draw_circle(p.x, p.y, 7.0 * m, hex(0x241a55));
            draw_circle_lines(p.x, p.y, 7.0 * m, 1.2 * m, fade(SV, 0.8));
            if full >= 1.0 {
                jw.glow(p, 14.0 * m, Color::new(1.0, 0.95, 0.75, 0.6));
                draw_circle(p.x, p.y, 6.0 * m, CREAM);
            } else if full > 0.0 {
                moon(p, 6.0 * m);
            }
        }
        text_in(BODY, &format!("break · {}:{:02}", left / 60, left % 60), cx, y(108.0), 13.0 * m, LBL);
    }

    // the hero: the spell she just cast, small, with the sealed bonus pressed into its foot
    let n = session.map_or(25, |s| (s.focus_secs / 60).max(1)) as usize;
    let mins = session.map_or(0, |s| s.paid_min);
    let lit = (mins as usize).min(n);
    let c = k.p(195.0, 232.0);
    spell(jw, c, 92.0 * m, n, lit, now, m);
    let seal_at = k.p(195.0, 326.0);
    let total = mins + b.first_ever + b.first_day + b.comeback + b.roll.unwrap_or(0);
    if b.roll_due || b.roll.is_some() {
        if wax_seal(jw, seal_at, 24.0 * m, b.roll, now, m) && b.roll.is_none() {
            if let Some(s) = focus.as_mut() {
                rewards.reveal(s, bank); // rolls once, credits, and the amount shows in its place
            }
        }
    }

    // one number, then one quiet line that says where it came from
    text_in(DECO, &format!("+{total} moves"), cx, y(410.0), 30.0 * m, CREAM);
    let mut parts = vec![format!("{mins} focused")];
    for (label, n) in [("first ever", b.first_ever), ("first today", b.first_day), ("welcome back", b.comeback), ("seal", b.roll.unwrap_or(0))] {
        if n > 0 {
            parts.push(format!("+{n} {label}"));
        }
    }
    text_in(BODY, &parts.join(" · "), cx, y(434.0), 13.0 * m, LBL);
    text_in(BODY, &format!("bank {}", bank.moves), cx, y(454.0), 15.0 * m, SV);

    // Bumbleina in her mirror; her cloud carries the buds' news, and opens Bloom when there is some
    super::focus_run::mirror(jw, bee, &k, now, k.r(16.0, 476.0, 116.0, 190.0));
    let new = garden.blooms.iter().filter(|b| !b.seen).count();
    let say: [&str; 2] = match new {
        0 => ["break time!", "play with me?"],
        1 => ["a bud bloomed!", "come and see?"],
        _ => ["buds bloomed!", "come and see?"],
    };
    let cloud_r = k.r(166.0, 488.0, 190.0, 80.0);
    super::cloud(&k, cloud_r, &say, cloud_r.y + 22.0 * m, super::her_face().unwrap_or(k.p(74.0, 520.0)), now);
    if new > 0 && tapped(cloud_r) {
        ev = Some(buds_button(new).1);
    }

    // Garden and Focus again hang as charms; Play is a ribbon
    let (g0, g1, sag) = (k.p(156.0, 600.0), k.p(374.0, 600.0), 12.0 * m);
    let gp = |u: f32| g0.lerp(g1, u) + vec2(0.0, sag * 4.0 * u * (1.0 - u));
    for j in 0..30 {
        let (a, b) = (gp(j as f32 / 30.0), gp((j + 1) as f32 / 30.0));
        draw_line(a.x, a.y, b.x, b.y, 1.5 * m, fade(SV, 0.7));
    }
    for j in 0..=10 {
        let q = gp(j as f32 / 10.0);
        draw_circle(q.x, q.y, if j % 5 == 0 { 3.0 } else { 2.0 } * m, if j % 5 == 0 { LIGHT_OF[4] } else { SV });
    }
    use super::focus_run::{charm, Charm};
    if tapped(charm(jw, gp(0.3), 26.0 * m, "garden", Charm::Leaf, m, now, 0.0)) {
        ev = Some(Event::Garden);
    }
    if tapped(charm(jw, gp(0.72), 26.0 * m, "focus again", Charm::Wand, m, now, 1.7)) {
        ev = Some(Event::OpenFocus);
    }
    let play = k.r(36.0, 708.0, 318.0, 62.0);
    jw.glow(play.center(), 150.0 * m, Color::new(0.94, 0.5, 0.68, 0.25));
    ribbon(play, "Play", 26.0 * m, m);
    jewel::sparkle(vec2(play.right() - 30.0 * m, play.y + 8.0 * m), 11.0 * m * (0.6 + 0.4 * (now * 2.4).sin()), 0.0, WHITE);
    if tapped(play) {
        ev = Some(Event::OpenLevel);
    }
    text_in(BODY, &super::stop_nudge::figures(&save.today), cx, y(800.0), 11.0 * m, fade(LBL, 0.8));
    if let (Some(Event::OpenFocus), Some(s)) = (ev, focus.as_mut()) {
        s.stop(at); // ends the break, which cancels its bell (#106)
    }
    ev
}

/// The finished spell, small: its rings, the {n/7} weave of the stars she lit, the six runes in their sockets, and
/// the orb full of the focus mana she raised.
fn spell(jw: &Jewels, c: Vec2, rad: f32, n: usize, lit: usize, t: f32, m: f32) {
    let f = lit as f32 / n as f32;
    jw.glow(c, rad * 1.6, Color::new(0.55, 0.78, 1.0, 0.1 + 0.25 * f));
    draw_circle_lines(c.x, c.y, rad * 1.08, 1.2 * m, fade(SV, 0.55));
    let turn = t * TAU / 240.0;
    dotted(&(0..120).map(|i| c + Vec2::from_angle(i as f32 * TAU / 120.0 + turn) * rad * 1.04).collect::<Vec<_>>(), 6.0 * m, 0.9 * m, fade(SV, 0.5));
    let star = |i: usize| c + Vec2::from_angle((i * 7 % n) as f32 / n as f32 * TAU - TAU / 4.0) * rad;
    for i in 1..lit {
        draw_line(star(i - 1).x, star(i - 1).y, star(i).x, star(i).y, 1.0 * m, fade(SV, 0.55));
    }
    if lit == n && n > 2 {
        draw_line(star(n - 1).x, star(n - 1).y, star(0).x, star(0).y, 1.0 * m, fade(SV, 0.55)); // a whole spell closes its loop
    }
    for i in 0..n {
        let p = star(i);
        if i < lit {
            jw.glow(p, 12.0 * m, Color::new(0.72, 0.82, 1.0, 0.6));
            jewel::sparkle(p, 6.0 * m, 0.0, WHITE);
        } else {
            draw_circle(p.x, p.y, 2.0 * m, hex(0x6b5fa8));
        }
    }
    for (i, &gem) in GEMS.iter().enumerate() {
        let a = -TAU / 4.0 + TAU / 12.0 + i as f32 * TAU / 6.0;
        let on = f * 25.0 >= (i + 1) as f32 * 4.0;
        let p = c + Vec2::from_angle(a) * rad * 0.72;
        draw_circle(p.x, p.y, 14.0 * m, fade(FRAME, 0.92));
        draw_circle_lines(p.x, p.y, 14.0 * m, 1.2 * m, fade(SV, if on { 0.9 } else { 0.45 }));
        if on {
            jw.glow(p, 24.0 * m, fade(gem, 0.85));
        }
        jw.draw(i as u8, p, 10.0 * m, t, 4800 + i as u32, Pose { alpha: if on { 1.0 } else { 0.35 }, ..Default::default() });
    }
    super::focus_run::mana_orb(c, rad * 0.36, f, t, 0.0, m * 0.6);
}

/// The sealed bonus as a rose wax seal, its edge dripped, a star pressed in. Unbroken it breathes and asks to be
/// tapped; broken, its halves part and the roll shows between them. True when tapped.
fn wax_seal(jw: &Jewels, at: Vec2, r: f32, roll: Option<u32>, t: f32, m: f32) -> bool {
    let wax = hex(0xd9437f);
    match roll {
        None => {
            let breathe = 1.0 + 0.04 * (t * 2.2).sin();
            let r = r * breathe;
            jw.glow(at, r * 2.4, Color::new(0.95, 0.45, 0.65, 0.45 + 0.2 * (t * 2.2).sin()));
            for i in 0..9 {
                let p = at + Vec2::from_angle(i as f32 * TAU / 9.0 + 0.3) * r * 0.86;
                draw_circle(p.x, p.y, r * 0.3, hex(0xa8285e)); // the dripped edge
            }
            draw_circle(at.x, at.y, r, wax);
            draw_circle_lines(at.x, at.y, r * 0.72, 1.6 * m, fade(hex(0xa8285e), 0.9));
            jewel::sparkle(at, r * 0.55, 0.0, hex(0xffd0e3));
            draw_arc(at.x, at.y, 24, r * 0.82, 200.0, 2.0 * m, 60.0, fade(WHITE, 0.5));
            text_in(BODY, "tap to break the seal", at.x, at.y + r + 15.0 * m, 12.0 * m, BLUSH);
            tapped(Rect::new(at.x - r * 1.6, at.y - r * 1.6, r * 3.2, r * 3.2 + 20.0 * m))
        }
        Some(n) => {
            // two small cracked halves tipped apart, the roll glowing between them
            for sx in [-1.0f32, 1.0] {
                let p = at + vec2(sx * r * 1.5, 6.0 * m);
                draw_arc(p.x, p.y, 24, r * 0.22, if sx < 0.0 { 100.0 } else { 280.0 }, r * 0.44, 160.0, wax);
                jewel::sparkle(p + vec2(sx * r * 0.5, -r * 0.5), 5.0 * m, 0.0, fade(WHITE, 0.8));
            }
            jw.glow(at, r * 2.0, Color::new(1.0, 0.92, 0.6, 0.7));
            text_in(DECO, &format!("+{n}"), at.x, at.y + 8.0 * m, 24.0 * m, CREAM);
            text_in(BODY, "from your seal", at.x, at.y + r + 15.0 * m, 12.0 * m, BLUSH);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::{next, Screen};

    #[test]
    fn no_buds_means_no_road_to_an_empty_bloom() {
        assert_eq!(buds_button(0), ("Garden", Event::Garden));
        assert_eq!(next(Screen::FocusDone, Event::Garden, false).0, Screen::Main);
        assert_eq!(buds_button(2), ("See", Event::OpenBloom));
        assert_eq!(next(Screen::FocusDone, Event::OpenBloom, false).0, Screen::Bloom);
    }
}
