//! "OutOfMoves" (#363, #406, from main.rs).
use crate::frame::Kit;
use super::*;
use super::hud::goal_items;

/// "OutOfMoves" (#363): the spell as far as it got under three sleepy gloom clouds, and Bumbleina saying it's okay.
/// No "+5 moves" offer: there is no continue in the personal mode.
pub(crate) fn draw(kit: &Kit, pl: &Play, paid: [u32; 6], garden_visited: bool) -> Option<Event> {
    let Kit { jw, bee, .. } = *kit;
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    scrim(jw, &k);
    backdrop(SCRIM.with_alpha(0.55)); // no card, so the board sits further back
    let (done, total) = screen::lose_progress(&pl.game.goals, &pl.totals, pl.blockers, pl.game.blockers_left());
    popup_frame(k.r(14.0, 104.0, 362.0, 682.0), m);
    let c = k.p(195.0, 214.0);
    stage::part(1, Rect::new(c.x - 120.0 * m, c.y - 100.0 * m, 240.0 * m, 200.0 * m));
    let lit = (done as f32 / total.max(1) as f32 * 10.0).round() as usize;
    screens::spell(jw, c, 88.0 * m, 10, lit.min(10), screens::Spell::Lit, now, m);
    // the board's own gloom clouds, parked on the spell's rim and swaying a little
    for (i, (dx, dy, hh, layers)) in [(-60.0, -50.0, 58.0, 2u8), (86.0, 4.0, 50.0, 1), (-34.0, 70.0, 44.0, 1)].into_iter().enumerate() {
        let sway = (now * 0.4 + i as f32 * 2.1).sin() * 10.0;
        jw.cloud(c + vec2(dx + sway, dy) * m, hh * m, layers, now, 900 + i as u32);
    }
    stage::part(2, k.r(95.0, 320.0, 200.0, 40.0));
    text(Style::PopupTitle, &screen::lose_heading(done, total).to_lowercase(), k.p(195.0, 346.0), 0.5);
    stage::goal(3, k.r(45.0, 365.0, 300.0, 36.0));
    gem_run(jw, k.p(195.0, 384.0), "", &goal_items(pl, false), Style::Number.px(17.0 * m), 300.0 * m);
    stage::part(4, k.r(45.0, 398.0, 300.0, 46.0));
    let kept = kept_items(paid);
    if !kept.is_empty() {
        gem_run(jw, k.p(195.0, 417.0), "", &kept, Style::Label.px(13.0 * m).tint(LABEL), 300.0 * m);
    }
    if pl.returned {
        text(Style::Label.px(13.0 * m).tint(LABEL), "your charms are back in the satchel ✨", vec2(k.p(195.0, 0.0).x, k.p(0.0, 436.0).y), 0.5);
    }
    stage::part(5, k.r(24.0, 452.0, 128.0, 176.0));
    chibi::reaction::draw(bee, chibi::reaction::Reaction::LookUp, k.r(24.0, 452.0, 128.0, 176.0));
    let say = k.r(150.0, 458.0, 210.0, 80.0);
    stage::part(6, say);
    screens::cloud(&k, say, &["that's okay!", "so cloudy today"], say.y + 22.0 * m, screens::her_face().unwrap_or(k.p(74.0, 500.0)));
    let gp = screens::garland(k.p(156.0, 574.0), k.p(374.0, 574.0), 12.0 * m, 10, 5, m);
    stage::part(7, Rect::new(gp(0.5).x - 40.0 * m, gp(0.5).y - 10.0 * m, 80.0 * m, 80.0 * m));
    // taps sleep for a moment so the last swipe can't skip past the popup
    let quiet = pl.end_t < 0.7;
    let (primary, primary_label, gem, secondary, secondary_label, kind) = loss_layout(garden_visited);
    let charm = control::asleep(quiet, || Charm::new(kind, gp(0.5), 26.0 * m, secondary_label).draw(jw));
    let plate = k.r(36.0, 700.0, 318.0, 62.0);
    stage::part(8, plate);
    let plate = control::asleep(quiet, || Plate::new(plate, primary_label, gem).draw(jw));
    let home = control::asleep(quiet, || RoundButton::back(k.p(56.0, 136.0)).draw(jw));
    [(plate, primary), (charm, secondary), (home, Event::Back)].into_iter().find(|(r, _)| r.tapped).map(|(_, e)| e)
}

/// Every colour the loss kept as a gem and "×n", biggest first; empty when nothing was kept.
fn kept_items(paid: [u32; 6]) -> Vec<(GoalIcon, String)> {
    win::mana_stamps(paid).into_iter().map(|(g, n)| (GoalIcon::Gem(g), format!("×{n}"))).collect()
}

/// The plate and charm a loss offers: try again leads once the Garden has been visited, the Garden leads before that.
fn loss_layout(garden_visited: bool) -> (Event, &'static str, usize, Event, &'static str, CharmKind) {
    if garden_visited {
        (Event::TryAgain, "try again", Gem::VIOLET, Event::Garden, "garden", CharmKind::Leaf)
    } else {
        (Event::Garden, "garden", Gem::MINT, Event::TryAgain, "try again", CharmKind::Wand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_row_lists_each_colour_and_vanishes_when_empty() {
        let _serial = crate::ui::local::serial();
        let row = kept_items([2, 0, 3, 0, 0, 0]);
        assert_eq!(row, [(GoalIcon::Gem(2), "×3".to_string()), (GoalIcon::Gem(0), "×2".to_string())]);
        assert!(kept_items([0; 6]).is_empty());
    }

    #[test]
    fn the_leading_plate_follows_the_first_garden_visit() {
        let _serial = crate::ui::local::serial();
        let (e, label, _, e2, label2, _) = loss_layout(false);
        assert_eq!((e, label, e2, label2), (Event::Garden, "garden", Event::TryAgain, "try again"));
        let (e, label, _, e2, label2, _) = loss_layout(true);
        assert_eq!((e, label, e2, label2), (Event::TryAgain, "try again", Event::Garden, "garden"));
    }
}
