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

pub fn draw(save: &mut Save, at: u64, me: &coven_meta::copy::Bumbleina, jw: &Jewels, bee: &bumbleina::Rig) -> Option<Event> {
    let Save { bank, focus, rewards, garden, .. } = save;
    let session = focus.as_ref();
    let b = session.and_then(|s| s.bonus.clone()).unwrap_or_default();
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = None;
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    heading("all done!", vec2(cx, y(62.0)), 32.0 * m, 0.5);
    let mins = session.map_or(0, |s| s.paid_min);
    let s_ = if mins == 1 { "" } else { "s" };
    // wandered minutes take the stars' place on the line, said plainly
    let lit = match session.map_or(0, |s| s.wandered_min) {
        0 => format!("{mins} star{s_} lit"),
        w => super::focus_run::wandered(w),
    };
    let sub = match session.filter(|s| s.phase(at) == Phase::OnBreak) {
        Some(s) => {
            let left = (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at));
            format!("break · {}:{:02} left · {lit}", left / 60, left % 60)
        }
        None => format!("{mins} minute{s_} of focus · {lit}"),
    };
    text_in(BODY, &sub, cx, y(92.0), 13.0 * m, LBL);

    // the real bonuses, one line each, then the sealed roll
    let mut lines = vec![(format!("{mins} focused minute{s_}"), mins)];
    for (label, n) in [("first session ever, doubled", b.first_ever), ("first session today", b.first_day), ("welcome back", b.comeback)] {
        if n > 0 {
            lines.push((label.to_string(), n));
        }
    }
    let rows = lines.len() as f32;
    let (pitch, ry) = (26.0, 146.0 + 26.0 * (rows.max(2.0) - 1.0) + 41.0);
    let cap = if b.roll.is_none() && !b.roll_due { 12.0 } else { 0.0 }; // the dimmed seal's caption pushes the bank line down
    let grow_by = (ry + cap + 58.0 + 19.0 - 294.0).max(0.0) + 14.0; // the card (and the buds under it) make room for extra lines, and for the played-today row above it
    let yc = |v: f32| y(v + 14.0);
    let card = k.r(16.0, 122.0, 358.0, 172.0 + grow_by);
    sv(card, 20.0 * m, m);
    twinkle(jw, k.p(17.0, 123.0), 22.0 * m, now, 0.0);
    let (left, right) = (k.p(34.0, 0.0).x, k.p(356.0, 0.0).x);
    for (i, (label, n)) in lines.iter().enumerate() {
        let ty = yc(146.0 + pitch * i as f32);
        text_a(BODY, label, left, ty, 16.0 * m, SV, 0.0);
        text_a(BODY, &format!("+{n}"), right, ty, 16.0 * m, CREAM, 1.0);
    }
    text_a(BODY, "bonus roll", left, yc(ry), 16.0 * m, SV, 0.0);
    let seal = k.r(186.0, ry - 11.0, 168.0, 42.0);
    if let Some(n) = b.roll {
        text_a(BODY, &format!("+{n}"), right, yc(ry), 16.0 * m, CREAM, 1.0);
    } else {
        pill_button(seal, "Break the seal", true, m * 0.8, now);
        if b.roll_due {
            if tapped(seal) {
                if let Some(s) = focus.as_mut() {
                    rewards.reveal(s, bank); // rolls once, credits, and the amount shows in its place
                }
            }
        } else {
            dim(seal, m); // an early finish pays no roll
            blocked(seal, "a seal comes with a full session ✨");
            // the fonts have no ✨, so it's drawn after the words
            let (words, size) = ("finish a full session to break the seal", 11.0 * m);
            text_a(BODY, words, right - 14.0 * m, yc(ry + 31.0), size, LBL, 1.0);
            jewel::sparkle(vec2(right - 6.0 * m, yc(ry + 31.0) - 4.0 * m), 9.0 * m, 0.0, CREAM);
        }
    }
    jewel::silver_line(k.p(34.0, ry + 42.0 + cap), k.p(356.0, ry + 42.0 + cap), 1.5 * m);
    text_a(BODY, "move bank", left, yc(ry + cap + 58.0), 16.0 * m, SV, 0.0);
    text_a(DECO, &bank.moves.to_string(), right, yc(ry + cap + 59.0), 20.0 * m, CREAM, 1.0);

    text_in(BODY, &super::stop_nudge::figures(&save.today), cx, y(111.0), 11.0 * m, LBL);

    // the buds this session bloomed: the ones the Bloom screen hasn't revealed yet
    let new = garden.blooms.iter().filter(|b| !b.seen).count();
    let buds = k.r(16.0, 310.0 + grow_by, 358.0, 80.0);
    sv(buds, 18.0 * m, m);
    outline(&rrect_points(buds, 18.0 * m), 2.0 * m, CREAM);
    let tea = jewel::GEMS[3];
    teacup(jw, k.p(60.0, 372.0 + grow_by), 0.75 * m, (new > 0).then_some(tea));
    teacup(jw, k.p(112.0, 372.0 + grow_by), 0.75 * m, (new > 1).then_some(tea));
    let (head, sub) = match new {
        0 => ("no buds this time".to_string(), "pour mana in a pot to grow one"),
        1 => ("1 bud bloomed!".to_string(), "come and see what grew"),
        n => (format!("{n} buds bloomed!"), "come and see what grew"),
    };
    text_fit(BODY, &head, k.r(148.0, 326.0 + grow_by, 134.0, 20.0), 16.0 * m, m, SV); // left of the button
    text_fit(BODY, sub, k.r(148.0, 349.0 + grow_by, 134.0, 32.0), 12.0 * m, m, LBL);
    let (word, go) = buds_button(new);
    let see = k.r(288.0, 328.0 + grow_by, 70.0, 44.0);
    pill_button(see, word, false, m * 0.8, now);
    if tapped(see) {
        ev = Some(go);
    }

    let low = (grow_by - 14.0).max(0.0); // three or four bonus lines push the buds down; the arch and note step down with them
    arch(jw, k.r(120.0, 408.0 + low, 150.0, 280.0 - low), m);
    bee.draw(k.p(195.0, 682.0), (260.0 - low) * m, now, true); // shrinks with the arch so her head stays under it
    let r = k.r(10.0, 404.0 + low, 128.0, 96.0);
    super::cloud(&k, r, &["break time!", "play with me?"], r.y + 30.0 * m, super::her_face().unwrap_or(k.p(195.0, 520.0)), now);
    super::poke::at(me, k.r(150.0, 420.0 + low, 90.0, 262.0 - low)); // her head sits under the arch; the buds panel ends at 404+low
    twinkle(jw, k.p(332.0, 444.0 + low), 24.0 * m, now, 0.4);
    twinkle(jw, k.p(307.0, 517.0 + low), 14.0 * m, now, 0.9);

    let (play, garden, again) = (k.r(16.0, 698.0, 358.0, 60.0), k.r(16.0, 772.0, 172.0, 48.0), k.r(202.0, 772.0, 172.0, 48.0));
    pill_button(play, "Play", true, m, now);
    pill_button(garden, "Garden", false, m, now);
    pill_button(again, "Focus again", false, m, now);
    for (r, e) in [(play, Event::OpenLevel), (garden, Event::Garden), (again, Event::OpenFocus)] {
        if tapped(r) {
            ev = Some(e);
        }
    }
    if let (Some(Event::OpenFocus), Some(s)) = (ev, focus.as_mut()) {
        s.stop(at); // ends the break, which cancels its bell (#106)
    }
    ev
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
