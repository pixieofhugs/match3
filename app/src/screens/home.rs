//! "Home" (#1039): she won the last level, so the climb is done. A card once (`screen::card`, like Reunion): "home!",
//! Bumbleina at the lit castle, the walk in numbers, and one plate to keep playing (the levels then replay).
use crate::frame::Kit;
use super::*;
use coven_meta::Save;

/// The card is due the first time every level has been won.
pub fn due(save: &Save, levels: usize) -> Option<Screen> {
    save.progress.home_due(levels).then_some(Screen::Home)
}

/// The walk: levels won, focus minutes and the days since the save began (none for a save too old to know).
fn walk(save: &Save, now_ms: u64) -> Vec<(String, &'static str)> {
    let mut cells = vec![(save.progress.wins.to_string(), "challenges won"), ((save.progress.xp.saturating_sub(save.journal.len() as u32 * coven_meta::journal::DAILY_XP) / coven_meta::xp::XP_PER_MINUTE).to_string(), "focus minutes")];
    if save.created_ms > 0 {
        cells.push((((now_ms.saturating_sub(save.created_ms)) / 86_400_000 + 1).to_string(), "days"));
    }
    cells
}

pub fn draw(kit: &Kit, save: &mut Save) -> Option<Event> {
    let Kit { store, jw, bee, .. } = *kit;
    if !save.progress.home_seen {
        save.progress.home_seen = true;
        store.write(save);
    }
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    // the castle, lit, with light drifting round its towers; she stands before it, her cloud above
    let castle = k.p(290.0, 215.0);
    jw.glow(castle, (110.0 + 6.0 * (now * 1.5).sin()) * m, fade(STAR_GOLD, 0.55));
    road::castle_icon(castle, 150.0 * m);
    chibi::draw(bee, chibi::Act::Win, k.r(20.0, 130.0, 200.0, 193.0));
    let say = k.r(70.0, 13.0, 130.0, 62.0);
    cloud(&k, say, &["home!"], say.y + 18.0 * m, her_face().unwrap_or(k.p(120.0, 170.0)));

    // the walk, in a star-border panel
    let panel = k.r(30.0, 380.0, 330.0, 150.0);
    sv(panel, 18.0 * m, m);
    let cells = walk(save, crate::log::now_ms());
    for (i, (n, label)) in cells.iter().enumerate() {
        let cx = panel.x + panel.w * (i as f32 * 2.0 + 1.0) / (2.0 * cells.len() as f32);
        text(Style::BigNumber.px(30.0 * m), n, vec2(cx, panel.y + 74.0 * m), 0.5);
        text(Style::Small.px(12.0 * m).tint(LABEL), label, vec2(cx, panel.y + 104.0 * m), 0.5);
    }
    Plate::new(k.r(36.0, 600.0, 318.0, 62.0), "keep playing", Gem::VIOLET).draw(jw).tapped.then_some(Event::OpenLevel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_is_due_once_after_the_last_level() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.progress.won(98);
        assert_eq!(due(&save, 100), None);
        save.progress.won(99);
        assert_eq!(due(&save, 100), Some(Screen::Home));
        save.progress.home_seen = true;
        assert_eq!(due(&save, 100), None, "shown once");
    }

    #[test]
    fn the_walk_counts_what_the_save_has() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        (save.progress.wins, save.progress.xp, save.created_ms) = (104, 900, 1_000);
        save.journal = (0..10).map(|day| coven_meta::journal::Page { day, question: String::new(), answer: String::new() }).collect(); // journal XP isn't focus
        let cells = walk(&save, 1_000 + 3 * 86_400_000);
        assert_eq!(cells, vec![("104".to_string(), "challenges won"), ("800".to_string(), "focus minutes"), ("4".to_string(), "days")]);
        save.created_ms = 0;
        assert_eq!(walk(&save, 5).len(), 2);
    }
}
