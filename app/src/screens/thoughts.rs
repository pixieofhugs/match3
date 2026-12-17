//! Bumbleina's thought bubble on Main (#661): one thought at a time. Trail puffs pop in, the cloud grows and its words
//! fade up; after a few seconds it bursts into drifting puffs, rests a moment, and the next thought comes. Only the bubble moves.
use coven_meta::research::Study;
use crate::ui::{light, motion};
use super::*;
use crate::ui::local::Local;

const PUFFS: [f32; 3] = [0.0, 0.08, 0.16];
const GROW: (f32, f32) = (0.24, 0.35);
const WORDS: f32 = 0.59;
/// Seconds from the first puff to the burst.
const HOLD: f32 = 6.0;
const POOF: f32 = 0.3;
/// Calm pages (`motion::reduced`): the whole cloud fades in over this, and out over `POOF`.
const CALM_IN: f32 = 0.3;
/// The most the cycle moves in one frame: a hitch pauses it, so no beat (the burst is only 0.3 s) is ever jumped over.
const STEP_MAX: f32 = 0.1;
/// The share of the cloud's width its words may use: the puffy body is narrower than its rect.
const INNER: f32 = 0.78;
/// Her thoughts' words, measured and drawn alike.
const WORDS_STYLE: Style = Style::Speech;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Beat {
    /// Seconds since the first puff.
    Up(f32),
    /// 0..1 through the burst.
    Poof(f32),
    Gap,
    Next,
}

/// Where a thought is `age` seconds after its first puff; `gap` is the rest between thoughts.
fn beat(age: f32, gap: f32) -> Beat {
    match age {
        a if a < HOLD => Beat::Up(a),
        a if a < HOLD + POOF => Beat::Poof((a - HOLD) / POOF),
        a if a < HOLD + POOF + gap => Beat::Gap,
        _ => Beat::Next,
    }
}

/// The calm cloud's opacity at `b`: no puffs, grow or burst, only a fade.
fn calm_alpha(b: Beat) -> f32 {
    match b {
        Beat::Up(t) => (t / CALM_IN).clamp(0.0, 1.0),
        Beat::Poof(u) => 1.0 - u,
        Beat::Gap | Beat::Next => 0.0,
    }
}

/// The thought after `cur` among `n`, wrapping; the wish is thought 0.
fn next_index(cur: usize, n: usize) -> usize {
    (cur + 1) % n.max(1)
}

/// What is true now, in her words: the wish first, then a plant close to blooming, today's question, and the next thing to
/// wake (`next_line`).
pub fn list(wish: &str, soon: bool, ask: bool, next: Option<String>) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.extend((!wish.is_empty()).then(|| wish.to_string()));
    v.extend(soon.then(|| "my plant is almost ready to bloom!".to_string()));
    v.extend(ask.then(|| "i have a question for you in the journal!".to_string()));
    v.extend(next);
    v
}

/// The places research wakes (#1545), in the order she meets them.
const PLACES: [Study; 4] = [Study::BarnPlans, Study::CavesMap, Study::PatternBook, Study::RecordRoom];

/// What wakes the place `w` draws: study its plan, then build it.
pub fn study_step(save: &coven_meta::Save, w: Study) -> String {
    let i = PLACES.iter().position(|&p| p == w).unwrap_or(0);
    if save.research.learned(w) {
        format!("build the {}", ["barn", "caves", "wardrobe", "record room"][i])
    } else {
        format!("study {}", ["the barn plans", "a map to the caves", "a pattern book", "the record room"][i])
    }
}

/// Her next-thing thought: the next place a level wakes, else, once the lab is awake, the first place still to study or build
/// ("we could study a map to the caves ✨").
pub fn next_line(save: &coven_meta::Save, level: u32, name: impl Fn(coven_meta::xp::Place) -> String) -> Option<String> {
    use coven_meta::wake::{woken, Wake};
    next_hint(save, level).map(|(at, p)| format!("at level {at}: {}!", name(p))).or_else(|| {
        // the Caves open before any board charm: every nook still sleeps (#1601)
        (save.caves_built() && !save.satchel.unlocked.contains(&true)).then(|| format!("the first charm wakes at Challenge {} \u{2728}", coven_meta::caves::charms_wake()))
    }).or_else(|| {
        let w = PLACES.into_iter().find(|&w| !save.research.built(w)).filter(|_| woken(save, Wake::Study))?;
        Some(format!("we could {} \u{2728}", study_step(save, w)))
    })
}

/// Whether a growing plant (a crystal doesn't bloom) is within half a growth of blooming.
pub fn plant_soon(g: &coven_meta::garden::Garden) -> bool {
    use coven_meta::garden::{Bud, BLOOM_MIN};
    (0..g.pots.len()).any(|i| matches!(g.pots[i], Some(Bud::Plant(_))) && g.minutes_left(i).is_some_and(|n| n <= BLOOM_MIN / 2))
}

/// The next place to wake above `level`: the level and its name.
pub fn next_place(level: u32) -> Option<(u32, coven_meta::xp::Place)> {
    coven_meta::xp::UNLOCKS.iter().find_map(|&(at, u)| match u {
        coven_meta::xp::Unlock::Place(name) if at > level => Some((at, name)),
        _ => None,
    })
}

/// `next_place` as a save may hear it (#1343): once "moon" means something (`Wake::Moon`) and the place's home is in sight,
/// the House for the kitchen, the Map (with the Garden) for the caves and the barn. Old saves hear it always.
pub fn next_hint(save: &coven_meta::Save, level: u32) -> Option<(u32, coven_meta::xp::Place)> {
    use coven_meta::{wake::{woken, Wake}, xp::Place};
    next_place(level).filter(|&(_, p)| woken(save, Wake::Moon) && woken(save, if p == Place::Kitchen { Wake::House } else { Wake::Garden }))
}

#[derive(Clone, Copy)]
struct Run {
    idx: usize,
    since: f32,
    seen: f32,
    frame: u64,
    tapped: bool,
}
static RUN: Local<Option<Run>> = Local::new(None);

/// 1.5 to 3 s of quiet before thought `idx` comes.
fn gap_for(idx: usize) -> f32 {
    1.5 + 1.5 * jewel::hash(661, idx as u32)
}

/// The run on frame `frame` at `now`. Only a skipped frame (Main was left) starts afresh; a long frame moves the cycle
/// `STEP_MAX` at most. A frame over 0.5 s used to restart the wish, so with hitches only the wish ever burst (#817).
/// A bubble up (`bubble`) holds the thought at its first puff.
fn advance(run: Option<Run>, now: f32, frame: u64, bubble: bool) -> Run {
    let mut run = run.filter(|u| frame <= u.frame + 1).unwrap_or(Run { idx: 0, since: now, seen: now, frame, tapped: false });
    run.since = if bubble { now } else { run.since + (now - run.seen - STEP_MAX).max(0.0) };
    (run.seen, run.frame) = (now, frame);
    run
}

/// A thought's words wrapped to the puffy body of the cloud in `r`.
pub(crate) fn wrap_in(r: Rect, thought: &str, m: f32) -> Vec<String> {
    wrap(WORDS_STYLE.px(14.0 * m), thought, INNER * r.w)
}

/// `say(answer)` with `answer` cut back a word at a time (ending "...") until it takes `max` lines or fewer by `lines`.
pub(crate) fn clip(answer: &str, max: usize, say: impl Fn(&str) -> String, lines: impl Fn(&str) -> usize) -> String {
    let words: Vec<&str> = answer.split_whitespace().collect();
    let cut = |n: usize| if n == words.len() { answer.to_string() } else { format!("{}...", words[..n].join(" ")) };
    (0..=words.len()).rev().map(|n| say(&cut(n))).find(|t| lines(t) <= max).unwrap_or_else(|| say("..."))
}

/// `r` grown about its middle to fit `lines` lines of words.
pub(crate) fn grow(r: Rect, lines: usize, m: f32) -> Rect {
    let h = r.h.max((19.0 * lines as f32 + 34.0) * m);
    Rect::new(r.x, r.center().y - h / 2.0, r.w, h)
}

/// The cloud as `draw` shows it now, in the note `r`: Main's taps and the wish card use this, not the bare note (#887).
pub fn rect(k: &Mock, r: Rect, thoughts: &[String]) -> Rect {
    let Some(t) = thoughts.get(RUN.get().map_or(0, |u| u.idx) % thoughts.len().max(1)) else { return r };
    grow(r, wrap_in(r, t, k.m).len(), k.m)
}

/// Draws the bubble in `r` (pointing at her face) and moves it on. Returns the thought's number if it was tapped (it bursts).
/// A hint or why-not bubble holds the cycle back: afterwards the thought pops in afresh.
pub fn draw(k: &Mock, r: Rect, toward: Vec2, thoughts: &[String], now: f32) -> Option<usize> {
    if thoughts.is_empty() {
        return None;
    }
    let mut run = advance(RUN.get(), now, crate::FRAMES.get(), screens::bubble_up());
    if screens::bubble_up() {
        RUN.set(Some(run));
        return None;
    }
    run.idx %= thoughts.len();
    let mut age = now - run.since;
    if run.tapped {
        run.tapped = false;
        age = age.max(HOLD);
        run.since = now - age;
    }
    let m = k.m;
    let mut hit = None;
    // wrap to the puff's inner body (the rim curls in), and grow the cloud to fit, about its middle
    let lines = wrap_in(r, &thoughts[run.idx], m);
    let r = grow(r, lines.len(), m);
    let words = |r: Rect, a: f32| {
        let top = r.center().y - 9.5 * m * lines.len() as f32 + 8.0 * m;
        for (i, l) in lines.iter().enumerate() {
            text(WORDS_STYLE.px(14.0 * m).tint(fade(PLUM, a)), l, vec2(r.center().x, top + (14.0 + 19.0 * i as f32) * m), 0.5);
        }
    };
    let b = beat(age, gap_for(run.idx));
    if motion::reduced() && matches!(b, Beat::Up(_) | Beat::Poof(_)) {
        stage::layer(calm_alpha(b));
        screens::cloud_shape(k, r, None);
        words(r, 1.0);
        stage::layer(1.0);
        if matches!(b, Beat::Up(t) if t >= CALM_IN) && tapped(r) {
            run.tapped = true;
            hit = Some(run.idx);
        }
        RUN.set(Some(run));
        return hit;
    }
    match b {
        Beat::Next => {
            run.idx = next_index(run.idx, thoughts.len());
            run.since = now;
        }
        Beat::Gap => {}
        Beat::Up(t) => {
            let pop = |t0: f32| place::pop(t, t0, 0.15).max(0.0);
            // trail puffs from her head toward the cloud, small to large
            let edge = vec2(toward.x.clamp(r.x, r.right()), toward.y.clamp(r.y, r.bottom()));
            for (i, &t0) in PUFFS.iter().enumerate() {
                let p = toward.lerp(edge, 0.3 + 0.2 * i as f32);
                let rad = (3.0 + 1.8 * i as f32) * m * pop(t0);
                light::dot(p, rad + 2.0 * m, GLOW_LAVENDER.with_alpha(0.3));
                light::dot(p, rad, PEARL);
            }
            // grows from the corner nearest her: 0 → 1.05 → 1
            let s = if t < GROW.0 { 0.0 } else { jewel::keys((t - GROW.0) / GROW.1, &[(0.0, 0.0), (0.7, 1.05), (1.0, 1.0)]) };
            if s > 0.0 {
                let grown = Rect::new(edge.x + (r.x - edge.x) * s, edge.y + (r.y - edge.y) * s, r.w * s, r.h * s);
                screens::cloud_shape(k, grown, None);
                words(r, ((t - WORDS) / 0.2).clamp(0.0, 1.0));
            }
            if t >= GROW.0 + GROW.1 && tapped(r) {
                run.tapped = true;
                hit = Some(run.idx);
            }
        }
        Beat::Poof(u) => {
            let c = r.center();
            // The words and core dissolve as the actual scallops of the cloud separate.
            let body = 1.0 - place::ease(u / 0.45);
            if body > 0.0 {
                stage::layer(body);
                screens::cloud_shape(k, r, None);
                words(r, 1.0);
                stage::layer(1.0);
            }
            let (_, rim) = screens::cloud_rim(r);
            for (i, (start, radius)) in rim.enumerate() {
                let variation = jewel::hash(7, i as u32);
                let delay = 0.15 * variation;
                let travel = place::ease((u - delay) / (1.0 - delay));
                let rad = radius * (1.0 - 0.88 * travel);
                let outward = (start - c).normalize_or_zero();
                let drift = outward * (8.0 + 15.0 * variation) - vec2(0.0, 7.0);
                let mut p = start + drift * (m * travel);
                p.x = p.x.clamp(rad + 2.0 * m, screen_width() - rad - 2.0 * m);
                let alpha = (1.0 - body) * (1.0 - u * u);
                light::dot(p, rad + m, GLOW_LAVENDER.with_alpha(0.3 * alpha));
                light::dot(p, rad, PEARL.with_alpha(alpha));
                light::dot(p - vec2(0.0, rad * 0.1), rad * 0.86, PEARL_HI.with_alpha(alpha));
            }
            let glint = (std::f32::consts::PI * u).sin() * (1.0 - u);
            jewel::sparkle(c, (10.0 + 14.0 * u) * m, 0.0, fade(WHITE, glint));
            jewel::sparkle(c, (7.0 + 10.0 * u) * m, 0.0, fade(PINK_HI, glint));
        }
    }
    RUN.set(Some(run));
    hit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_recall_under_a_dish_card_is_cut_to_four_lines_and_keeps_her_first_words() {
        let _serial = crate::ui::local::serial();
        let w = INNER * crate::screens::main_screen::MAIN_NOTE_DISH.2;
        let width = |t: &str| crate::ui::text::measure_offscreen(WORDS_STYLE, 14.0, t);
        let lines = |t: &str| crate::ui::text::no_widow(crate::ui::text::wrap_by(t, w, &width), w, &width).len();
        let say = |a: &str| format!("from the journal: \"{a}\"");
        // frame.rs caps an answer at 41 chars (38 + "...")
        for answer in ["my sister and i are finally talking again...", "yes", "supercalifragilisticexpialidocious!!!!..."] {
            let t = clip(answer, 4, say, lines);
            assert!(lines(&t) <= 4, "{t}");
            assert!(t.starts_with("from the journal: \""), "{t}");
        }
        assert_eq!(clip("yes", 4, say, lines), "from the journal: \"yes\"", "a short answer stays whole");
        let t = clip("my sister and i are finally talking again...", 4, say, lines);
        assert!(t.contains("\"my sister") && t.ends_with("...\""), "her first words stay, cut at a word: {t}");
    }

    #[test]
    fn the_wish_comes_first_then_what_is_true_now() {
        let _serial = crate::ui::local::serial();
        let v = list("i want a bok choy", true, true, Some("at level 2: the kitchen wakes!".into()));
        assert_eq!(v, ["i want a bok choy", "my plant is almost ready to bloom!", "i have a question for you in the journal!", "at level 2: the kitchen wakes!"]);
        assert_eq!(list("wish", false, false, None), ["wish"]);
    }

    #[test]
    fn only_a_growing_plant_is_almost_ready_and_the_hint_is_the_next_place() {
        let _serial = crate::ui::local::serial();
        use coven_meta::garden::{Bud, Crystal, Garden, Species};
        let g = |bud| Garden { pots: vec![Some(bud)], ..Default::default() };
        let mut crystal = g(Bud::Crystal(Crystal::Opal));
        crystal.grown = vec![coven_meta::garden::BLOOM_MIN - coven_meta::garden::BLOOM_MIN / 2]; // ripe, so only the Plant filter says no
        assert!(!plant_soon(&crystal) && !plant_soon(&g(Bud::Plant(Species::Kale))));
        let mut ripe = g(Bud::Plant(Species::Kale));
        ripe.grown = vec![coven_meta::garden::BLOOM_MIN - coven_meta::garden::BLOOM_MIN / 2];
        assert!(plant_soon(&ripe));
        assert_eq!([next_place(1), next_place(2)], [Some((2, coven_meta::xp::Place::Kitchen)), None], "the barn and the caves are studied");
    }

    #[test]
    fn a_fresh_save_hears_no_next_place_until_its_home_wakes() {
        let _serial = crate::ui::local::serial();
        use coven_meta::wake::Wake;
        let mut s = coven_meta::Save::fresh();
        assert_eq!(next_hint(&s, 1), None);
        s.woke.extend([Wake::Moon, Wake::Garden]);
        assert_eq!(next_hint(&s, 1), None, "the kitchen waits for the House");
        s.woke.push(Wake::House);
        assert_eq!(next_hint(&s, 1).map(|n| n.1), Some(coven_meta::xp::Place::Kitchen));
        assert!(next_hint(&coven_meta::Save::new(), 1).is_some());
    }

    #[test]
    fn past_the_kitchen_she_thinks_of_the_next_place_to_study_then_build() {
        let _serial = crate::ui::local::serial();
        use coven_meta::wake::Wake;
        let mut s = coven_meta::Save::fresh();
        s.woke.extend([Wake::Moon, Wake::Garden, Wake::House]);
        let line = |s: &coven_meta::Save| next_line(s, 2, |p| p.name().to_string());
        assert_eq!(line(&s), None, "the lab isn't awake yet");
        s.woke.push(Wake::Study);
        assert_eq!(line(&s).as_deref(), Some("we could study the barn plans \u{2728}"));
        s.research.grant(Study::BarnPlans);
        s.research.learned.push(Study::CavesMap);
        assert_eq!(line(&s).as_deref(), Some("we could build the caves \u{2728}"), "the map deals violet, the Caves wait to be built");
        s.research.built.push(Study::CavesMap);
        assert_eq!(line(&s).as_deref(), Some(format!("the first charm wakes at Challenge {} \u{2728}", coven_meta::caves::charms_wake()).as_str()), "built Caves, no charm yet");
        s.satchel.unlocked[0] = true;
        assert_eq!(line(&s).as_deref(), Some("we could study a pattern book \u{2728}"));
        assert_eq!(next_line(&s, 1, |p| p.name().to_string()).as_deref(), Some("at level 2: kitchen!"), "a level's place comes first");
    }

    #[test]
    fn thoughts_come_round_and_a_burst_follows_the_hold() {
        let _serial = crate::ui::local::serial();
        assert_eq!([next_index(0, 3), next_index(2, 3), next_index(0, 1)], [1, 0, 0]);
        assert!(matches!(beat(5.9, 2.0), Beat::Up(_)));
        assert!(matches!(beat(6.1, 2.0), Beat::Poof(_)));
        assert_eq!(beat(7.0, 2.0), Beat::Gap);
        assert_eq!(beat(8.4, 2.0), Beat::Next);
    }

    #[test]
    fn every_thought_bursts_through_hitches_and_only_leaving_starts_afresh() {
        let _serial = crate::ui::local::serial();
        // 60 fps with a 0.6 s hitch every 7 s (the old 0.5 s rule restarted the wish at each one), over three thoughts
        let (mut run, mut now, mut ended, mut burst, mut poofed) = (None, 0.0f32, [0; 3], [0; 3], false);
        for frame in 1..4000u64 {
            now += if frame % 420 == 0 { 0.6 } else { 1.0 / 60.0 };
            let mut r = advance(run, now, frame, false);
            match beat(now - r.since, gap_for(r.idx)) {
                Beat::Poof(_) => poofed = true,
                Beat::Next => {
                    (ended[r.idx], burst[r.idx], poofed) = (ended[r.idx] + 1, burst[r.idx] + poofed as u32, false);
                    (r.idx, r.since) = (next_index(r.idx, 3), now);
                }
                _ => {}
            }
            run = Some(r);
        }
        assert!(ended.iter().all(|&n| n >= 2) && ended == burst, "every pass burst: passes {ended:?}, with a Poof {burst:?}");
        let back = advance(run, now + 5.0, run.unwrap().frame + 30, false);
        assert_eq!((back.idx, back.since), (0, now + 5.0), "back on Main after frames away: the wish pops in afresh");
    }

    #[test]
    fn a_cloud_of_three_lines_is_91_tall_and_growing_it_again_changes_nothing() {
        let _serial = crate::ui::local::serial();
        // `rect` and `draw` both grow the note through `grow`; Main hands draw the grown rect, so it must be stable
        let note = Rect::new(252.0, 300.0, 126.0, 72.0);
        let g = grow(note, 3, 1.0);
        assert_eq!(g.h, 91.0);
        assert_eq!((g.center(), g.w), (note.center(), note.w));
        assert_eq!(grow(g, 3, 1.0), g);
    }

    #[test]
    fn a_hint_bubble_in_the_second_thought_still_lets_every_one_burst() {
        let _serial = crate::ui::local::serial();
        // two seconds in (mid Up), and just after the hold, when a Poof is about to begin (#894's suspect)
        for after in [2.0, HOLD + 0.1] {
            cycle_with_hint(after);
        }
    }

    /// Three thoughts at 60 fps; a hint opens `after` seconds into the second and stays up a second. Asserts all burst.
    fn cycle_with_hint(after: f32) {
        let (mut run, mut now, mut idx, mut poofs) = (None, 0.0f32, 0, [false; 3]);
        let (mut cycles, mut hint) = (0, None::<f32>);
        for frame in 1..6000u64 {
            now += 1.0 / 60.0;
            if cycles == 1 && hint.is_none() && run.is_some_and(|u: Run| now - u.since > after) {
                hint = Some(now);
            }
            let up = hint.is_some_and(|t| now < t + 1.0);
            let mut r = advance(run, now, frame, up);
            idx = r.idx;
            match beat(now - r.since, gap_for(idx)) {
                Beat::Poof(_) => poofs[cycles.min(2)] = true,
                Beat::Next => (r.idx, r.since, cycles) = (next_index(idx, 3), now, cycles + 1),
                _ => {}
            }
            run = Some(r);
            if cycles == 3 {
                break;
            }
        }
        assert_eq!((cycles, poofs), (3, [true; 3]), "hint after {after}s, last thought {idx}");
    }

    #[test]
    fn calm_pages_fade_the_cloud_in_and_out() {
        let _serial = crate::ui::local::serial();
        assert_eq!([calm_alpha(beat(0.0, 2.0)), calm_alpha(beat(0.15, 2.0)), calm_alpha(beat(3.0, 2.0))], [0.0, 0.5, 1.0]);
        assert_eq!([calm_alpha(Beat::Poof(0.25)), calm_alpha(beat(7.0, 2.0))], [0.75, 0.0]);
    }
}
