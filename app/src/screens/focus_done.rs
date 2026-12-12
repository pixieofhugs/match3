//! "FocusDone": the spell she finished with its wax seal, one total, the break's moons, and Bumbleina's news of the buds.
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
    text(Style::PopupTitle, "all done!", vec2(cx, y(56.0)), 0.5);

    // the break, as a row of moons that wane one a minute
    if let Some(s) = session.filter(|s| s.phase(at) == Phase::OnBreak) {
        let left = (s.focus_secs + s.break_secs).saturating_sub(s.active_secs(at));
        waning_moons(jw, k.p(195.0, 82.0), (s.break_secs / 60).clamp(1, 10) as usize, left, 22.0 * m, m);
        text(Style::Label.px(13.0 * m).tint(LABEL), &format!("break · {}:{:02}", left / 60, left % 60), vec2(cx, y(108.0)), 0.5);
    }

    // the hero: the spell she just cast, with the sealed bonus pressed into its foot (none after an early finish)
    let n = session.map_or(25, |s| (s.focus_secs / 60).max(1)) as usize;
    let mins = session.map_or(0, |s| s.paid_min);
    spell(jw, k.p(195.0, 232.0), 92.0 * m, n, (mins as usize).min(n), now, m);
    let mut land = 1.0;
    if b.roll_due || b.roll.is_some() || std::env::var("SIGILS_SEALT").is_ok() {
        let tap = super::seal_takes::hero(jw, k.p(195.0, 232.0), 92.0 * m, k.p(195.0, 400.0), b.roll, now, m);
        if tap && b.roll.is_none() {
            if let Some(s) = focus.as_mut() {
                rewards.reveal(s, bank); // rolls once, credits, and the amount shows in its place
            }
        }
        land = super::seal_takes::landed(now);
    }

    // one number, then one quiet line that says where it came from
    let roll = if std::env::var("SIGILS_SEALT").is_ok() { b.roll.unwrap_or(12) } else { b.roll.unwrap_or(0) };
    let total = mins + b.first_ever + b.first_day + b.comeback + if land > 0.0 { roll } else { 0 };
    let bump = 1.0 + 0.12 * (land * std::f32::consts::PI).sin();
    if land > 0.0 && land < 1.0 {
        jw.glow(vec2(cx, y(400.0)), 90.0 * m, fade(GLOW_SUN, 0.4 * (land * std::f32::consts::PI).sin()));
    }
    text(Style::BigNumber.px(30.0 * m * bump).tint(CREAM), &format!("+{total} moves"), vec2(cx, y(410.0)), 0.5);
    let mut parts = vec![format!("{mins} focused")];
    if let Some(w) = focus.as_ref().map(|s| s.wandered_min).filter(|&w| w > 0) {
        parts.push(format!("{w} wandered"));
    }
    for (label, n) in [("first ever", b.first_ever), ("first today", b.first_day), ("welcome back", b.comeback), ("seal", if land > 0.0 { roll } else { 0 })] {
        if n > 0 {
            parts.push(format!("+{n} {label}"));
        }
    }
    let say = parts.join(" · ");
    let line = 13.0 * m * 1.2;
    text_box(Style::Label, &say, Rect::new(cx - 179.0 * m, y(421.0), 358.0 * m, line), 0.5); // one line; shrinks, then wraps, rather than overflow
    text(Style::Body.px(15.0 * m).tint(SILVER), &format!("bank {}", bank.moves), vec2(cx, y(454.0)), 0.5);

    // Bumbleina in her mirror; her cloud carries the buds' news, and opens Bloom when there is some
    mirror(jw, bee, k.r(16.0, 476.0, 116.0, 190.0), m, now);
    super::poke::at(me, k.r(40.0, 490.0, 70.0, 160.0));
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
    let gp = garland(k.p(156.0, 600.0), k.p(374.0, 600.0), 12.0 * m, 10, 5, m);
    if tapped(charm(jw, gp(0.3), 26.0 * m, "garden", Charm::Leaf, m, now, 0.0)) {
        ev = Some(Event::Garden);
    }
    if tapped(charm(jw, gp(0.72), 26.0 * m, "focus again", Charm::Wand, m, now, 1.7)) {
        ev = Some(Event::OpenFocus);
    }
    let play = k.r(36.0, 708.0, 318.0, 62.0);
    jw.glow(play.center(), 150.0 * m, GLOW_PINK.with_alpha(0.25));
    ribbon(play, "Play", Style::Ribbon);
    jewel::sparkle(vec2(play.right() - 30.0 * m, play.y + 8.0 * m), 11.0 * m * (0.6 + 0.4 * (now * 2.4).sin()), 0.0, WHITE);
    if tapped(play) {
        ev = Some(Event::OpenLevel);
    }
    text(Style::Small.px(11.0 * m).tint(fade(LABEL, 0.8)), &super::stop_nudge::figures(&save.today), vec2(cx, y(800.0)), 0.5);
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
