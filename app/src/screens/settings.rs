//! "Settings" (#335, #406, from main.rs).
use crate::frame::Kit;
use super::*;

/// What a Settings row shows on its right.
#[derive(Clone, Copy)]
pub(crate) enum Setting {
    /// Opens Stats.
    Stats,
    /// Opens the block-list.
    Apps,
    /// Opens "your charms", the body charm garland (#301).
    Charms,
    /// Opens Android's usage access page.
    Usage,
    /// The tutorial switch (#297).
    Tutorial,
    /// The reduced-motion page change switch (`Save::calm`).
    Calm,
    /// The face-down focus switch (`Save::facedown`).
    FaceDown,
    /// The weather nudge switch (`Save::weather`, #1473).
    Sky,
    /// The mood check-in switch (#1472).
    Mood,
}
/// The credits panel is open (#1580): local to Settings, not a `Screen`.
static CREDITS_OPEN: Local<bool> = Local::new(false);
/// What is credited, and under which licence: weather data, fonts (app/fonts) and audio (app/audio/LICENCES.md).
const CREDITS: &[(&str, &str)] = &[
    ("weather by Open-Meteo.com", "CC BY 4.0"),
    ("fonts: Gochi Hand, Grandstander", "SIL Open Font License 1.1"),
    ("fonts: Hi Melody, Mystery Quest", "SIL Open Font License 1.1"),
    ("font: Schoolbell", "Apache License 2.0"),
    ("music: ACE-Step 1.5 XL", "MIT"),
    ("sounds: Stable Audio Open 1.0, Stable Audio 3", "Stability AI Community License"),
    ("chimes: MuseScore General soundfont", "MIT"),
];

/// Android back with the credits panel open closes the panel. True when it was open.
pub fn back() -> bool {
    CREDITS_OPEN.replace(false)
}

/// "Settings" as Bumbleina's drawer (#335): sound charms, gem-socket rows and her own card with her bust.
/// `deep`: the last focus mode (#899); `apps_on`: apps switched on in its list (the block-list, or deep's allow-list).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(kit: &Kit, sounds: &mut [bool; 3], tutorial: &mut bool, calm: &mut bool, facedown: &mut bool, mood: &mut bool, sky: &mut bool, deep: bool, name: &str, apps_on: usize, charms: usize, access: bool) -> Option<Event> {
    let Kit { jw, bee, .. } = *kit;
    use Setting::*;
    let k = Mock::new();
    if CREDITS_OPEN.get() {
        if header(jw, &k, "credits", true, None) {
            CREDITS_OPEN.set(false);
        }
        sv(k.r(16.0, 90.0, 358.0, CREDITS.len() as f32 * 56.0 + 12.0), 18.0 * k.m, k.m);
        for (i, (what, who)) in CREDITS.iter().enumerate() {
            let y = 118.0 + i as f32 * 56.0;
            text(Style::Body.px(15.0 * k.m).fit(what, 326.0 * k.m).tint(CREAM), what, vec2(k.p(32.0, 0.0).x, k.p(0.0, y).y), 0.0);
            text(Style::Caption.px(13.0 * k.m).tint(SILVER), who, vec2(k.p(32.0, 0.0).x, k.p(0.0, y + 22.0).y), 0.0);
        }
        return None;
    }
    let (m, now) = (k.m, get_time() as f32);
    let mut ev = header(jw, &k, "settings", true, None).then_some(Event::Back);

    screens::section_head(jw, &k, 78.0, 0, "Sound", now);
    sv(k.r(16.0, 103.0, 358.0, 98.0), 18.0 * m, m); // 98, not 112: the Focus card grew a row for "your charms" (#301)
    for (i, (g, gem, label)) in [(Icon::Music, 0, "music"), (Icon::Sound, 4, "sounds"), (Icon::Buzz, 5, "buzz")].into_iter().enumerate() {
        if Toggle::new(k.p(80.0 + i as f32 * 115.0, 146.0), g, gem, label, sounds[i]).phase(i as f32).draw(jw).tapped {
            sounds[i] = !sounds[i];
        }
    }

    let rows = |top: f32, gem: usize, items: &[(&str, Setting)], ev: &mut Option<Event>, tutorial: &mut bool, calm: &mut bool, facedown: &mut bool, mood: &mut bool, sky: &mut bool| {
        sv_calm(k.r(16.0, top, 358.0, items.len() as f32 * 46.0), 18.0 * m, m);
        for (i, &(label, kind)) in items.iter().enumerate() {
            let ry = top + i as f32 * 46.0;
            if i > 0 {
                dotted(&[k.p(54.0, ry), k.p(360.0, ry)], 4.0 * m, 0.6 * m, fade(SILVER, 0.25));
            }
            let on_off = |on: bool| Tail::Value(if on { "on" } else { "off" }, LABEL, false);
            let apps = format!("{apps_on} apps");
            let worn = format!("{charms} on");
            let tail = match kind {
                Stats => Tail::Value("", LABEL, true),
                Apps => Tail::Value(&apps, LABEL, true),
                Charms => Tail::Value(&worn, LABEL, true),
                Usage if access => Tail::Value("allowed", OK_GREEN, false),
                Usage => Tail::Value("open", LABEL, true),
                Tutorial => on_off(*tutorial),
                Calm => on_off(*calm),
                FaceDown => on_off(*facedown),
                Sky => on_off(*sky),
                Mood => on_off(*mood),
            };
            if control::Row::new(ry, gem, label, tail).draw(jw, &k).tapped {

                match kind {
                    Stats => *ev = Some(Event::OpenStats),
                    Apps => *ev = Some(Event::OpenApps),
                    Charms => {
                        screens::charms::show_charms_tab(); // one editor: the journey screen's charms tab
                        *ev = Some(Event::OpenCharms);
                    }
                    Usage => platform::open_usage_settings(),
                    Tutorial => *tutorial = !*tutorial,
                    Calm => *calm = !*calm,
                    FaceDown => *facedown = !*facedown,
                    Sky => *sky = !*sky,
                    Mood => *mood = !*mood,
                }
            }
        }
    };
    screens::section_head(jw, &k, 215.0, 4, "Focus", now);
    rows(240.0, 4, &[("face-down focus", FaceDown), ("mood check-in", Mood), ("your charms", Charms), (if deep { "allowed apps" } else { "distraction apps" }, Apps), ("usage access", Usage)], &mut ev, tutorial, calm, facedown, mood, sky);

    screens::section_head(jw, &k, 484.0, 5, name, now);
    sv_calm(k.r(16.0, 509.0, 358.0, 84.0), 18.0 * m, m);
    chibi::draw(bee, chibi::Act::Settings, k.r(24.0, 515.0, 60.0, 72.0));
    text(Style::Body.px(17.0 * m).tint(CREAM), name, vec2(k.p(104.0, 0.0).x, k.p(0.0, 534.0).y), 0.0);
    for (i, label) in ["name and title", "outfit and handwriting"].into_iter().enumerate() {
        let ry = 538.0 + i as f32 * 24.0;
        text(Style::Body.px(14.0 * m).tint(SILVER), label, vec2(k.p(104.0, 0.0).x, k.p(0.0, ry + 20.0).y), 0.0);
        icon::draw(Icon::Chevron, k.p(356.0, ry + 15.0), 18.0 * m, SILVER);
    }
    if tapped(k.r(96.0, 515.0, 278.0, 72.0)) {
        ev = Some(Event::OpenCreate); // both lines open Create, so one 72-px hit rect, over the 48 minimum
    }

    screens::section_head(jw, &k, 607.0, 2, "About", now);
    rows(632.0, 2, &[("play stats", Stats), ("weather peek", Sky), ("tutorial", Tutorial), ("calm pages", Calm)], &mut ev, tutorial, calm, facedown, mood, sky);
    let pill = k.r(298.0, 818.0, 76.0, 24.0);
    Pill::secondary(pill, "credits").scale(0.5).paint();
    // the grown 44-px hit would reach into the "calm pages" row above (770-816), so presses there stay the row's
    if pointer().y >= k.p(0.0, 816.0).y && control::tap(pill, None).tapped {
        CREDITS_OPEN.set(true);
    }
    let fy = k.p(0.0, 834.0).y; // the credits pill sits at the footer's right (#1580)
    icon::draw(Icon::Moon(icon::Phase::CRESCENT), vec2(k.p(195.0, 0.0).x - 92.0 * m, fy - 5.0 * m), 14.0 * m, MOON_GLOW);
    text(Style::Caption.px(13.0 * m).tint(LABEL), &format!("starshine sigils · v{}", env!("CARGO_PKG_VERSION")), vec2(k.p(195.0, 0.0).x, fy), 0.5);
    ev
}

#[cfg(test)]
mod tests {
    #[test]
    fn credits_name_open_meteo_under_cc_by() {
        let _serial = crate::ui::local::serial();
        assert!(super::CREDITS.iter().any(|(what, who)| what.contains("Open-Meteo.com") && who.contains("CC BY 4.0")));
    }

    #[test]
    fn back_closes_the_credits_panel() {
        let _serial = crate::ui::local::serial();
        super::CREDITS_OPEN.set(true);
        assert!(super::back());
        assert!(!super::CREDITS_OPEN.get());
        assert!(!super::back());
    }
}
