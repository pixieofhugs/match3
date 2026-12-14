//! The House and the Map (#578): the places live here now that Main has no lane. Each is the header over one generated
//! scene (`SCENE_TEX`), its spots laid on it as night pills. A spot opens its place, sleeps until its level, or breathes
//! a lantern glow when something there is ready.
use super::*;
use coven_meta::xp::{level_of, Unlock};

/// A spot: the place's name, and where its pill sits as fractions of the scene picture (kept by the picture, so a
/// redrawn scene moves only these).
pub type Spot = (&'static str, f32, f32);
/// The Map's spots: the places outside, and the mist of places to come.
pub const MAP: [Spot; 4] = [("garden", 0.28, 0.79), ("barn", 0.75, 0.62), ("caves", 0.28, 0.43), ("? ? ?", 0.50, 0.25)];
/// The House's spots. Research isn't built yet (#577), so it sleeps.
pub const HOUSE: [Spot; 2] = [("research", 0.51, 0.46), ("kitchen", 0.51, 0.80)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Which {
    Map,
    House,
}

/// The screen a spot opens; none for one not built yet (research, the mist).
pub fn opens(name: &str) -> Option<Event> {
    match name {
        "garden" => Some(Event::OpenGarden),
        "barn" => Some(Event::OpenBarn),
        "caves" => Some(Event::OpenCaves),
        "kitchen" => Some(Event::OpenKitchen),
        _ => None,
    }
}

/// Something waits to collect at the place `name`.
pub fn ready(name: &str, s: &coven_meta::Save) -> bool {
    use focus_done::Place;
    let g = &s.garden;
    match name {
        "garden" => (0..g.pots.len()).any(|i| g.pots[i].is_some() && g.bloom_in(i).is_some()),
        "kitchen" => Place::Kitchen.ready(s),
        "caves" => Place::Caves.ready(s),
        "barn" => Place::Barn.ready(s),
        _ => false,
    }
}

/// Main's Map dot (#592): something is ready at an awake place outside.
pub fn outside_ready(s: &coven_meta::Save) -> bool {
    let level = s.progress.level();
    MAP.iter().any(|&(name, ..)| awake(name, level) && ready(name, s))
}

fn awake(name: &'static str, level: u32) -> bool {
    level_of(Unlock::Place(name)).is_none_or(|lv| level >= lv)
}

/// Draws the House or the Map; returns the tap.
pub fn draw(which: Which, s: &coven_meta::Save, jw: &Jewels) -> Option<Event> {
    if std::env::var("SIGILS_HM").is_ok() {
        return super::house_map_takes::draw(which, s, jw); // design prototype
    }
    let k = Mock::new();
    let (m, now, level) = (k.m, get_time() as f32, s.progress.level());
    let (title, spots, pic) = match which {
        Which::Map => ("the map", &MAP[..], 0),
        Which::House => ("the house", &HOUSE[..], 1),
    };
    let mut ev = None;
    SCENE_TEX.with(|tex| {
        let Some(tex) = tex.get() else { return };
        let t = &tex[pic];
        let w = 370.0 * m;
        let h = w * t.height() / t.width();
        let o = vec2(k.p(195.0, 0.0).x - w / 2.0, k.p(0.0, 104.0).y);
        draw_texture_ex(t, o.x, o.y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        for &(name, fx, fy) in spots {
            let at = o + vec2(fx * w, fy * h);
            let (pen, go) = (Style::SectionLabel.px(13.0 * m), opens(name));
            let pad = if go.is_some() { 14.0 } else { 62.0 } * m; // room for Soon's moon and word at the right end
            let r = Rect::new(at.x - measure(pen, name) / 2.0 - pad, at.y - 16.0 * m, measure(pen, name) + 2.0 * pad, 32.0 * m);
            let wakes = level_of(Unlock::Place(name)).filter(|_| !awake(name, level));
            let why = wakes.map(|lv| format!("it's empty for now! friends come at lv {lv} ✨"));
            let state = match (go, &why) {
                (None, _) => State::Soon,
                (_, Some(why)) => State::Disabled { why },
                _ => State::Normal,
            };
            // lantern = ready (#592): a lamp glow breathing over the place, a lamp sparkle on its pill
            let lit = state == State::Normal && ready(name, s);
            if lit {
                jw.glow(at - vec2(0.0, 26.0 * m), (72.0 + 8.0 * (now * 2.2).sin()) * m, fade(LAMP, 0.9));
            }
            let tap = Tile::new(r, false).state(state).draw(jw, &|r, _| {
                rrect_fill(r, r.h / 2.0, |_| fade(NIGHT_FACE, 0.85));
                text_mid(pen.tint(if wakes.is_some() { fade(SILVER, 0.6) } else { CREAM }), name, r.center(), 0.5);
            });
            if lit {
                jewel::sparkle(vec2(r.right() - 4.0 * m, r.y + 2.0 * m), 9.0 * m * (0.7 + 0.3 * (now * 2.6 + fx * 7.0).sin()), 0.0, LAMP);
            }
            if let Some(lv) = wakes {
                icon::draw(Icon::Moon(icon::Phase::CRESCENT), vec2(r.right(), r.y) + vec2(0.0, (now * 1.1 + fx * 9.0).sin() * 2.0 * m), 14.0 * m, MOON_GLOW);
                let (cap, line) = (Style::Caption.px(12.0 * m).tint(LABEL), format!("wakes at lv {lv}"));
                let w = measure(cap, &line) + 16.0 * m;
                rrect_fill(Rect::new(at.x - w / 2.0, r.bottom() + 2.0 * m, w, 18.0 * m), 9.0 * m, |_| fade(NIGHT_FACE, 0.8)); // on a night pill, as the picture is day-lit
                text(cap, &line, vec2(at.x, r.bottom() + 15.0 * m), 0.5);
            }
            if tap.tapped {
                ev = go;
            }
        }
    });
    if header(jw, &k, title, true, None) {
        ev = Some(Event::Back);
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;
    use coven_meta::xp::UNLOCKS;

    #[test]
    fn every_place_that_wakes_is_a_spot_on_one_screen() {
        for (_, u) in UNLOCKS {
            if let Unlock::Place(name) = u {
                let on = |spots: &[Spot]| spots.iter().filter(|s| s.0 == name).count();
                assert_eq!(on(&MAP) + on(&HOUSE), 1, "{name} must be a spot on exactly one of the Map and the House");
                assert!(opens(name).is_some(), "{name}'s spot opens nothing");
            }
        }
        assert_eq!(opens("garden"), Some(Event::OpenGarden), "the garden is on the Map");
    }
}
