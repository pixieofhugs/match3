//! "Bloom": a bloomed bud's reveal. The pot asked for (the wish card's or a tapped one) shows first; otherwise the blooms still to
//! be revealed, in pot order. A rare seed (dewy and up) is revealed first as a glowing bud in its cup. Harvest goes on to Feed; keep is for shimmers.
use super::*;
use crate::plants::{Plants, Stage, CRYSTALS};
use crate::store::Store;
use coven_meta::garden::{Bud, Rarity};
use coven_meta::Save;

const KINDS: [&str; 5] = ["veggie", "fruit", "mushroom", "flower", "carnivorous plant"];
const LINES: [&str; 4] = ["\u{201c}it grew! can i taste it?\u{201d}", "\u{201c}look how pretty it is!\u{201d}", "\u{201c}you grew this with your focus!\u{201d}", "\u{201c}it smells like starlight\u{201d}"];

/// The shimmer: a soft glow and four sparkles circling `c`, `r` out. Drawn over a shimmer bloom anywhere it shows.
pub fn shimmer(jw: &Jewels, c: Vec2, r: f32, now: f32) {
    // at locket size the soft glow vanished into the locket's own glow, so it grows wider and brighter there (#711)
    let (gr, ga) = if r < screen_width() * 0.1 { (2.2, 0.7) } else { (1.6, 0.35) };
    jw.glow(c, r * gr, GLOW_WARM.with_alpha(ga + 0.1 * (now * 2.0).sin()));
    for i in 0..4 {
        let a = now * 0.7 + i as f32 * TAU / 4.0;
        twinkle(jw, c + vec2(a.cos(), a.sin() * 0.8) * r, r * (0.45 + 0.15 * (i % 2) as f32), now, i as f32 * 0.65);
    }
}

/// The bloom to show: the one in the pot asked for, else the first not yet revealed.
fn shown(blooms: &[coven_meta::bloom::Bloom], pot: usize) -> Option<usize> {
    blooms.iter().position(|b| b.pot == pot).or_else(|| blooms.iter().position(|b| !b.seen))
}

/// `pick` is (the pot asked for, or usize::MAX for none; the rare packet opened), kept by the caller.
pub fn draw(pick: &mut (usize, bool), save: &mut Save, store: &Store, jw: &Jewels, bee: &bumbleina::Rig, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let g = &save.garden;
    let Some((at, b, bud)) = shown(&g.blooms, pick.0).and_then(|i| Some((i, g.blooms[i], g.pots[g.blooms[i].pot]?))) else { return empty(&save.garden, jw) };
    let species = match bud {
        Bud::Plant(s) => Some(s),
        Bud::Crystal(_) => None,
    };
    let rarity = species.map_or(Rarity::Common, |s| s.rarity());
    rays(k.p(195.0, 330.0), 40.0 * m, 320.0 * m, now);

    // a rare seed's own reveal: the packet glows in its rarity's gem, then opens on the bloom
    if !b.seen && rarity != Rarity::Common && !pick.1 {
        let gem = super::cup::RARITY_GEM[rarity as usize];
        // a rare bud, about to open in its cup: it glows in its rarity, and you help it bloom
        if header(jw, &k, &format!("a {} bud!", rarity.name()), true, None) {
            return Some(Event::Back);
        }
        let c = k.p(195.0, 360.0);
        let pulse = 1.0 + 0.05 * (now * 3.0).sin();
        jw.glow(c, 200.0 * m * pulse, fade(jewel::GEMS[gem as usize], 0.5));
        for i in 0..6 {
            let a = now * 0.6 + i as f32 * TAU / 6.0;
            let p = c + vec2(a.cos() * 130.0, a.sin() * 70.0 - 20.0) * m;
            jw.glow(p, 14.0 * m, fade(jewel::GEMS[gem as usize], 0.8));
            jewel::sparkle(p, 6.0 * m, 0.0, WHITE);
        }
        super::cup::cup(jw, art, k.p(195.0, 470.0), 1.9 * m * pulse, jewel::GEMS[gem as usize], super::cup::Cup::Plant(bud, Stage::Bud));
        text(Style::Body.px(17.0 * m).tint(BLUSH), "tap to help it bloom", vec2(cx, y(540.0)), 0.5);
        if tapped(k.r(60.0, 200.0, 270.0, 360.0)) {
            pick.1 = true;
            sfx::play("bloom-reveal");
        }
        return None;
    }

    let title = match bud {
        Bud::Plant(s) => s.name().to_string(),
        Bud::Crystal(c) => CRYSTALS[c as usize].to_string(),
    };
    let back = header(jw, &k, &title, true, None);
    let kind = match species {
        Some(s) => format!("{} \u{b7} {}", rarity.name(), KINDS[s.info().1 as usize]),
        None => "magic crystal".to_string(),
    };
    text(Style::Label.px(13.0 * m).tint(LABEL), &kind, vec2(cx, y(84.0)), 0.5);

    // the hero: it bloomed in her teacup, a ring of light turning behind it
    let c = k.p(195.0, 290.0);
    jw.glow(c, 170.0 * m, GLOW_LAVENDER.with_alpha(0.35));
    let turn = now * TAU / 90.0;
    dotted(&(0..96).map(|i| c + Vec2::from_angle(i as f32 * TAU / 96.0 + turn) * 128.0 * m).collect::<Vec<_>>(), 6.0 * m, 0.9 * m, fade(SILVER, 0.5));
    let glow = super::cup::bud_glow(bud);
    super::cup::cup(jw, art, k.p(195.0, 420.0), 2.0 * m, glow, super::cup::Cup::Plant(bud, Stage::Bloom));
    if b.shimmer {
        shimmer(jw, k.p(195.0, 250.0), 80.0 * m, now);
    }
    if b.new {
        // a gold sticker: new for your herbarium
        let st = k.p(306.0, 176.0);
        jw.glow(st, 36.0 * m, fade(GLOW_GOLD, 0.6));
        jewel::sparkle(st, 22.0 * m * (0.92 + 0.08 * (now * 2.4).sin()), 0.2, STAR_GOLD);
        text(Style::Body.px(17.0 * m).tint(STAR_GOLD), "new!", vec2(st.x + 4.0 * m, st.y + 34.0 * m), 0.5);
    }

    // she's proud of it, with her cloud
    chibi::draw(bee.art, chibi::Act::Bloom, k.r(6.0, 468.0, 130.0, 180.0));
    let say = k.r(140.0, 500.0, 226.0, 76.0);
    let line = LINES[b.pot % LINES.len()].trim_matches(['\u{201c}', '\u{201d}']);
    cloud(&k, say, &[line], say.y + 22.0 * m, her_face().unwrap_or(k.p(72.0, 510.0)));

    // Harvest is the plate; under it, the quieter choices, said plainly: leave it growing, or (a shimmer) keep it on the shelf
    let can_keep = b.shimmer && species.is_some();
    let harvest = k.r(36.0, 676.0, 318.0, 62.0);
    let harvest = Plate::new(harvest, if species.is_some() { "harvest \u{b7} +1 food" } else { "harvest" }, Gem::MINT).draw(jw);
    let (lx, kx) = if can_keep { (k.p(110.0, 0.0).x, k.p(280.0, 0.0).x) } else { (cx, cx) };
    let ly = y(782.0);
    text(Style::Body.px(17.0 * m).tint(BLUSH), "leave it in the cup", vec2(lx, ly), 0.5);
    let leave = Rect::new(lx - 90.0 * m, ly - 26.0 * m, 180.0 * m, 40.0 * m);
    let keep = can_keep.then(|| {
        text(Style::Body.px(17.0 * m).tint(STAR_GOLD), "keep it on the shelf", vec2(kx, ly), 0.5);
        Rect::new(kx - 90.0 * m, ly - 26.0 * m, 180.0 * m, 40.0 * m)
    });
    let took = if harvest.tapped {
        save.garden.harvest(b.pot).map(|_| Event::OpenFeed)
    } else if keep.is_some_and(tapped) {
        save.garden.keep(b.pot).map(|_| Event::Back)
    } else {
        None
    };
    if let Some(ev) = took {
        crate::log::log("harvest", &format!("shimmer={} kept={} revealed={}", b.shimmer as u8, (ev == Event::Back) as u8, !b.seen as u8));
        store.write(save);
        pick.1 = false;
        // another bloom still waiting to be revealed shows next
        return save.garden.blooms.iter().all(|b| b.seen).then_some(ev);
    }
    if back {
        return Some(Event::Back);
    }
    if !tapped(leave) {
        return None;
    }
    // revealed: the next one still waiting shows in its place, else back to the garden
    save.garden.blooms[at].seen = true;
    store.write(save);
    *pick = (usize::MAX, false); // the left one no longer holds the screen
    save.garden.blooms.iter().all(|b| b.seen).then_some(Event::Back)
}

/// The crop portrait sits inside a silver oval on the folded paper. The clasp follows the flap as it opens.
pub(crate) fn packet(jw: &Jewels, art: [&Plants; 3], c: Vec2, s: f32, seed: coven_meta::garden::Species, open: f32) {
    use coven_meta::garden::Species::*;
    let dye = match seed {
        Corn | Sunflower | Chanterelle => SUN_GOLD,
        Pumpkin | Peach | Morel => GEMS[1],
        Tomato | Cherry | Strawberry | Rose | Dragonfruit => PINK,
        Blueberry | Lavender | Glowcap | Moonflower => HERB_LAVENDER,
        Edamame | Watermelon | BokChoy => LEAF_PALE,
        _ => TIN_MINT,
    };
    let gem = super::cup::RARITY_GEM[seed.rarity() as usize] as usize;
    let foil = if seed.rarity() == Rarity::Common { SILVER } else { LIGHT[gem] };
    crate::ui::plant_fx::packet_paper(c, s, dye, foil, open);
    let bud = Bud::Plant(seed);
    if let Some((set, i)) = super::cup::art_of(art, bud) {
        let h = set.bloom_h_fit(i, 50.0 * s, 51.0 * s);
        set.draw(i, Stage::Bloom, c + vec2(0.0, 9.0 * s + h * 0.5), h);
    } else {
        icon::draw(Icon::Seeds, c + vec2(0.0, 9.0 * s), 28.0 * s, SHEET_INK);
    }
    crate::ui::plant_fx::packet_flap(jw, c, s, dye, foil, open);
}

/// No bloom to show: an empty cup. Says why, and offers the way forward (#258).
fn empty(g: &coven_meta::garden::Garden, jw: &Jewels) -> Option<Event> {
    let k = Mock::new();
    let (m, now) = (k.m, get_time() as f32);
    let back = header(jw, &k, "bloom", true, None);
    let cx = k.p(195.0, 0.0).x;
    let y = |v: f32| k.p(0.0, v).y;
    let no_seeds = g.seeds.iter().all(|s| s.grows_in_caves());
    let (can_plant, why) = match (g.free_pot().is_some(), no_seeds) {
        (false, _) => (false, "buds bloom after 25 focused minutes"),
        (true, true) => (false, "your cups are empty \u{b7} win a level to find seeds"),
        (true, false) => (true, "your cups are empty: plant a seed to grow one"),
    };
    rays(k.p(195.0, 330.0), 40.0 * m, 320.0 * m, now);
    text(Style::PopupTitle, "nothing yet", vec2(cx, y(146.0)), 0.5);
    text_box(Style::Label.px(13.0 * m).tint(LABEL), why, k.r(40.0, 166.0, 310.0, 34.0), 0.0);
    let c = k.p(195.0, 330.0);
    sv(k.r(79.0, 214.0, 232.0, 232.0), 116.0 * m, m);
    jw.glow(c - vec2(0.0, 23.0 * m), 160.0 * m, GLOW_LAVENDER.with_alpha(0.3));
    text(Style::Label.px(13.0 * m).tint(fade(LABEL, 0.7)), "an empty cup", vec2(c.x, c.y + 5.0 * m), 0.5);
    let why = if no_seeds { "no seeds yet! win a level to find one \u{2728}" } else { "every cup is busy growing! a harvest frees one \u{2728}" };
    if Plate::new(k.r(24.0, 638.0, 342.0, 56.0), "plant a seed", Gem::MINT).state(if can_plant { State::Normal } else { State::Disabled { why } }).draw(jw).tapped {
        return Some(Event::OpenPot);
    }
    back.then_some(Event::Back)

}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::bloom::Bloom;

    fn bloom(pot: usize, seen: bool) -> Bloom {
        Bloom { pot, shimmer: false, new: false, seen }
    }

    #[test]
    fn the_asked_for_pot_beats_an_unseen_bloom_elsewhere() {
        let _serial = crate::ui::local::serial();
        assert_eq!(shown(&[bloom(0, false), bloom(1, true)], 1), Some(1));
    }

    #[test]
    fn no_pick_shows_the_first_unseen() {
        let _serial = crate::ui::local::serial();
        assert_eq!(shown(&[bloom(0, true), bloom(1, false), bloom(2, false)], usize::MAX), Some(1));
    }

    #[test]
    fn after_leaving_the_next_unseen_shows() {
        let _serial = crate::ui::local::serial();
        let mut b = [bloom(0, false), bloom(1, true)];
        assert_eq!(shown(&b, 1), Some(1));
        b[0].seen = true; // leave resets pick to MAX; every bloom seen now
        assert_eq!(shown(&b, usize::MAX), None);
        b[1].seen = false;
        assert_eq!(shown(&b, usize::MAX), Some(1));
    }
}
