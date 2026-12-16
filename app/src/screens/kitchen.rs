//! "Kitchen" (#434): the burners on the shape the places share (`place`). The picked burner's pot sits on the stove of
//! a night kitchen in the arch; she stirs the pot from the waist up, and the oven
//! window's ring of 24 dots fills with focus minutes. "Set a pot" turns the row into the pantry's ingredients; "collect
//! dinner" plays "I made dinner!" into the pantry. The recipe book opens from the row: found recipes set in one tap.
use super::garden::grown;
use crate::ui::local::Local;
use crate::ui::state::NEVER;
use super::place::{self, ease, pop, PlaceClock};
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::garden::{Bud, GREEN};
use coven_meta::kitchen::{self, Dish, Ingredient, Lack, AMBER, FIRE_COST, MAX_BURNERS};
use coven_meta::xp::{level_of, Unlock};
use coven_meta::Save;
use super::sweep::{self, over_locket, Sweep};
use std::f32::consts::{FRAC_PI_2, PI};

const AMBER_GEM: usize = AMBER as usize;
const SUN_GEM: usize = coven_meta::barn::SUN as usize;
/// The dinner moment's length, and when its dish lands in the pantry.
const DINNER_LEN: f32 = 3.6;
const DINNER_LAND: f32 = 2.25;
/// The cooking moment's length, when the amber lands and the fire catches, and when a new recipe's page reaches the book.
const COOK_LEN: f32 = 4.6;
const FIRE_AT: f32 = 1.75;
const PAGE_IN: f32 = 3.9;
const RECIPES_PER_PAGE: usize = 6;

/// What fills the screen: the burners, setting a pot, or the recipe book.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Burners,
    Set,
    Book,
}

/// The three slots of a pot being set.
type Picks = [Option<Ingredient>; 3];

/// An ingredient held down on the shelf (#756): its index, where the press began, where the finger is, lifted or not.
#[derive(Clone, Copy)]
struct Drag {
    i: usize,
    from: Vec2,
    at: Vec2,
    lifted: bool,
}

static DRAG: Local<Option<Drag>> = Local::new(None);
/// An ingredient let go off the pot, floating back to the shelf: which one, where it was let go, and when.
static HOME: Local<Option<(Ingredient, Vec2, f64)>> = Local::new(None);
static PICK: Local<usize> = Local::new(0);
/// A drag along the burner lockets (#812), the dishes it has collected so far, and their pops: (when, locket).
static SWEEP: Local<Option<Sweep>> = Local::new(None);
static GOT: Local<Vec<(usize, Dish, Picks)>> = Local::new(Vec::new());
/// Pop sounds waiting for their ring: (when, sound).
static SOUNDS: Local<Vec<(f64, &'static str)>> = Local::new(Vec::new());
static POPS: Local<Vec<(f64, usize)>> = Local::new(Vec::new());
static MODE: Local<Mode> = Local::new(Mode::Burners);
/// Where the book returns to.
static BOOK_FROM: Local<Mode> = Local::new(Mode::Burners);
static SEL: Local<Picks> = Local::new([None; 3]);
/// The dish just collected on a burner, offered again on its plate while the burner stays empty.
static AGAIN: Local<Option<(usize, Dish)>> = Local::new(None);
/// Ingredient taps and mixes that matched no recipe since the last cook, for the `cook` log line.
static TRIES: Local<(u32, u32)> = Local::new((0, 0));
/// The last tap on the hero pot: when, and whether it had nothing to do (it wiggles).
static TAP: Local<(f64, bool)> = Local::new((NEVER, false));
/// The recipe tapped in the book.
static CHOSEN: Local<Option<Dish>> = Local::new(None);
static CLOCK: Local<PlaceClock> = Local::new(PlaceClock::new());
/// The cooking moment: (when, what went in, the dish, whether it was a new recipe).
static COOK: Local<Option<(f64, Picks, Dish, bool)>> = Local::new(None);
/// The dinner moment: (when, its burner, the dish, what went in a fallback).
static DINNER: Local<Option<(f64, usize, Dish, Picks)>> = Local::new(None);
/// The `seen` this visit to the book draws "new!" from; None until the book opens.
static SHOWN_FROM: Local<Option<usize>> = Local::new(None);
// A serving and the centre of an edible patch for the feeding animation.
macro_rules! serving {
    ($file:literal, $u:literal, $v:literal) => {
        (include_bytes!(concat!("../../art/kitchen/", $file, ".png")).as_slice(), vec2($u, $v))
    };
}
fn serving_for(d: Dish) -> Option<(&'static [u8], Vec2)> {
    Some(match d {
        Dish::PumpkinSoup => serving!("pumpkin-soup", 0.44, 0.24),
        Dish::CornChowder => serving!("corn-chowder", 0.48, 0.23),
        Dish::Omelette => serving!("omelette", 0.42, 0.50),
        Dish::Pancakes => serving!("pancakes", 0.52, 0.49),
        Dish::Shortcake => serving!("shortcake", 0.54, 0.68),
        Dish::PeachTart => serving!("peach-tart", 0.52, 0.50),
        Dish::KaleSalad => serving!("kale-salad", 0.42, 0.35),
        Dish::MushroomStew => serving!("mushroom-stew", 0.46, 0.24),
        Dish::NoodleBowl => serving!("noodle-bowl", 0.46, 0.38),
        Dish::GlowcapJelly => serving!("glowcap-jelly", 0.53, 0.48),
        Dish::DragonfruitBowl => serving!("dragonfruit-bowl", 0.50, 0.24),
        Dish::Punch => serving!("punch", 0.48, 0.57),
        Dish::KaleChips => serving!("kale-chips", 0.48, 0.45),
        Dish::SweetCorn => serving!("sweet-corn", 0.65, 0.50),
        Dish::BerryBowl => serving!("berry-bowl", 0.51, 0.33),
        Dish::CornMuffins => serving!("corn-muffins", 0.67, 0.40),
        Dish::StrawberryKaleSalad => serving!("strawberry-kale-salad", 0.51, 0.37),
        Dish::GardenFritters => serving!("garden-fritters", 0.60, 0.52),
        Dish::SaltedEdamame => serving!("salted-edamame", 0.66, 0.46),
        Dish::StirFry => serving!("stir-fry", 0.42, 0.56),
        Dish::Succotash => serving!("succotash", 0.50, 0.44),
        Dish::GreenSoup => serving!("bok-choy-soup", 0.58, 0.31),
        Dish::CornPudding => serving!("corn-pudding", 0.50, 0.29),
        Dish::RoastedPumpkin => serving!("roasted-pumpkin", 0.55, 0.45),
        Dish::PumpkinBread => serving!("pumpkin-bread", 0.59, 0.46),
        Dish::TomatoSalad => serving!("tomato-salad", 0.50, 0.58),
        Dish::EggFriedGreens => serving!("egg-fried-greens", 0.53, 0.42),
        Dish::BerryMilkshake => serving!("berry-milkshake", 0.52, 0.29),
        Dish::CherryCrumble => serving!("cherry-crumble", 0.48, 0.35),
        Dish::PeachYogurt => serving!("peach-yogurt", 0.54, 0.34),
        Dish::PeachCrumble => serving!("peach-crumble", 0.53, 0.37),
        Dish::HoneyCornbread => serving!("honey-cornbread", 0.55, 0.30),
        Dish::MelonBerryCup => serving!("melon-berry-cup", 0.56, 0.38),
        Dish::MushroomOmelette => serving!("mushroom-omelette", 0.49, 0.40),
        Dish::SpicyEnoki => serving!("spicy-enoki", 0.50, 0.44),
        Dish::CreamyMorels => serving!("creamy-morels", 0.53, 0.40),
        Dish::ChanterelleScramble => serving!("chanterelle-scramble", 0.46, 0.45),
        Dish::AutumnRoast => serving!("autumn-roast", 0.50, 0.43),
        Dish::DragonSmoothie => serving!("dragon-smoothie", 0.45, 0.30),
        Dish::CozyMess => serving!("confounding-concoction", 0.50, 0.50),
        Dish::FruitCup => serving!("fruit-cup", 0.48, 0.30),
        Dish::VeggieSoup => serving!("veggie-soup", 0.50, 0.54),
        Dish::MushroomSkewer => serving!("sauteed-mushrooms", 0.45, 0.60),
        Dish::ToadstoolCandy => serving!("toadstool-candy", 0.50, 0.53),
        Dish::ToadstoolTart => serving!("toadstool-tart", 0.49, 0.42),
        Dish::StarlightPie => serving!("starlight-pie", 0.50, 0.39),
    })
}

/// Decode a serving the first time a wish, the book or the table actually displays it.
fn illustration(d: Dish) -> Option<(Texture2D, Vec2)> {
    use std::cell::OnceCell;
    thread_local! {
        static TEXTURES: [OnceCell<Texture2D>; Dish::ALL.len()] = const { [const { OnceCell::new() }; Dish::ALL.len()] };
    }
    let i = d as usize;
    let (bytes, bite) = serving_for(d)?;
    let texture = TEXTURES.with(|textures| textures[i].get_or_init(|| Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))).clone());
    Some((texture, bite))
}

/// How far apart a sweep's collect beats start, in seconds.
const STAGGER: f64 = 0.12;

/// When the next sweep pop starts: now, but never within STAGGER of the one before it (`last`).
fn next_pop(now: f64, last: Option<f64>) -> f64 {
    last.map_or(now, |l| now.max(l + STAGGER))
}

/// The burner to open on (#690): the first with dinner ready among the `lit` ones, else the last pick `last`.
fn first_ready(k: &kitchen::Kitchen, lit: usize, last: usize) -> usize {
    (0..lit).find(|&i| k.ready(i)).unwrap_or(last)
}

/// The Kitchen is opening on its burners: lockets bloom in from now (or held `held` seconds in, for shots).
pub fn open(save: &Save, held: Option<f32>) {
    CLOCK.with_borrow_mut(|c| c.open(held));
    reset(save, held);
}

fn reset(save: &Save, held: Option<f32>) {
    TRIES.set((0, 0)); // taps from a visit that cooked nothing must not count toward the next dish (#1025)
    CLOCK.with_borrow_mut(|c| c.held = held);
    MODE.set(Mode::Burners);
    PICK.set(first_ready(&save.kitchen, kitchen::burners(save.progress.level().max(kitchen::wakes())), PICK.get()));
    TAP.set((NEVER, false));
    SHOWN_FROM.set(None);
    // a moment left over from leaving mid-way would eat the next tap
    COOK.set(None);
    DINNER.set(None);
    AGAIN.set(None);
    SOUNDS.with_borrow_mut(Vec::clear);
}

/// Desktop testing: holds the moment `t` seconds in, to shoot it.
pub fn pin_moment(t: f32) {
    CLOCK.with_borrow_mut(|c| c.pin(t));
}

/// Desktop testing: opens setting a pot on burner `i` with `picks` already in the slots.
pub fn pin_set(i: usize, picks: Picks) {
    PICK.set(i);
    SEL.set(picks);
    MODE.set(Mode::Set);
}

/// Desktop testing: opens on the recipe book.
pub fn pin_book() {
    MODE.set(Mode::Book);
}

fn mix_of(p: Picks) -> Vec<Ingredient> {
    p.iter().flatten().copied().collect()
}

/// The cooking moment, as (seconds in, what went in, the dish, new, whether it really cooked). It ends back on the burners.
fn cooking(save: &Save) -> Option<(f32, Picks, Dish, bool, bool)> {
    if let (Some(t), Mode::Set) = (CLOCK.with_borrow(|c| c.pinned), MODE.get()) {
        let d = Dish::of(&mix_of(SEL.get()))?;
        return Some((t, SEL.get(), d, !d.is_fallback() && !save.kitchen.book.contains(&d), false));
    }
    let (start, picks, d, new) = COOK.get()?;
    let t = (get_time() - start) as f32;
    if t >= COOK_LEN {
        COOK.set(None);
        MODE.set(Mode::Burners);
        return None;
    }
    Some((t, picks, d, new, true))
}

/// The dinner moment on the picked burner, as (seconds in, the dish, whether it was really collected).
fn dinner(save: &Save) -> Option<(f32, Dish, bool, Picks)> {
    if let (Some(t), Mode::Burners) = (CLOCK.with_borrow(|c| c.pinned), MODE.get()) {
        let b = save.kitchen.burners[PICK.get()];
        return b.dish.map(|d| (t, d, false, b.mix));
    }
    let (start, i, d, mix) = DINNER.get()?;
    let t = (get_time() - start) as f32;
    if t >= DINNER_LEN || i != PICK.get() {
        DINNER.set(None);
        return None;
    }
    Some((t, d, true, mix))
}

/// The plaque line for a burner with `n` focused minutes left.
fn to_cook(n: u32) -> String {
    if n == 0 { "dinner's ready!".into() } else { format!("{n} focused min to cook") }
}

/// The plaque's name and line for burner `i`.
fn plaque_text(k: &kitchen::Kitchen, i: usize) -> (String, String) {
    match (k.burners[i].dish, k.left(i)) {
        (Some(d), Some(0)) => (d.name().into(), "dinner's ready!".into()),
        (Some(d), Some(n)) => (d.name().into(), to_cook(n)),
        _ => (format!("burner {}", i + 1), if AGAIN.get().is_some_and(|a| a.0 == i) { "tap the pot to set another" } else { "empty \u{b7} nothing cooking" }.into()),
    }
}

/// What a tap on a burner does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Collect,
    Again(Dish),
    Set,
    Nothing,
}

/// The dish offered again on burner `pick`: the one just collected (`again`) while the burner stays empty. Returns
/// (offered, affordable): the pantry may not be able to pay for it.
fn offer(again: Option<(usize, Dish)>, pick: usize, empty: bool, can_pay: impl Fn(Dish) -> bool) -> (Option<Dish>, Option<Dish>) {
    let offered = again.filter(|&(i, _)| i == pick && empty).map(|a| a.1);
    (offered, offered.filter(|&d| can_pay(d)))
}

/// What the plate does on a burner (`dish` set, `ready`, and the affordable `again`), and what the pot in the hero does
/// (`hero`): the same, except that an empty burner's pot always opens "set a pot", since the plate may say "cook again".
fn act(dish: bool, ready: bool, again: Option<Dish>, hero: bool) -> Act {
    match (dish, ready, again) {
        (false, _, Some(d)) if !hero => Act::Again(d),
        (false, _, _) => Act::Set,
        (true, true, _) => Act::Collect,
        _ => Act::Nothing,
    }
}

/// The plate's label for `act` (None: no plate).
fn plate_label(a: Act) -> Option<String> {
    match a {
        Act::Collect => Some("collect dinner".into()),
        Act::Again(d) => Some(format!("cook {} again", d.name())),
        Act::Set => Some("set a pot".into()),
        Act::Nothing => None,
    }
}

/// "to the garden" takes the plate from setting a pot when the pantry has nothing to put in one (#1276).
fn garden_plate(a: Act, pantry_bare: bool) -> bool {
    a == Act::Set && pantry_bare
}

/// Where the cook plate goes for `d`: a level when a burner is free and only the amber is short (#1345), else None
/// (cook, or say why: a busy stove is a dinner to collect or a focus, not a level).
fn amber_plate(save: &Save, d: Dish, level: u32) -> Option<(String, Event)> {
    (save.kitchen.free(level).is_some() && matches!(kitchen::Kitchen::lacking(d, &save.garden, &save.barn), Some(Lack::Amber)))
        .then(|| (format!("the fire needs {FIRE_COST} {}! play", colour_name(AMBER)), Event::OpenLevel))
}

/// Whether nothing in the larder can cook: under two units, and no held ingredient is a named one-ingredient recipe (#1330).
fn pantry_bare(save: &Save) -> bool {
    let held = |i: &Ingredient| i.held(&save.garden, &save.barn);
    larder(save, [None; 3]).iter().map(held).sum::<u32>() < 2 && !Dish::NAMED.iter().any(|d| matches!(d.ingredients(), [i] if held(i) >= 1))
}

/// The plate's mana for `act`: collecting is sun, cooking amber, and setting a pot spends nothing, so violet.
fn plate_gem(a: Act) -> usize {
    match a {
        Act::Collect => Gem::SUN,
        Act::Again(_) => Gem::AMBER,
        _ => Gem::VIOLET,
    }
}

/// Whether an ingredient let go at `at` lands on the pot or one of the three slots.
fn drop_on(at: Vec2, pot: Vec2, slots: [Vec2; 3], m: f32) -> bool {
    at.distance(pot) < 70.0 * m || slots.iter().any(|s| at.distance(*s) < 32.0 * m)
}

const NONE_LEFT: &str = "none left: the garden and the barn grow more \u{2728}";

/// Puts `ing` (`left` of it in the pantry) in the first empty slot: a shelf tap and a drop on the pot both come here.
fn put(sel: &mut Picks, ing: Ingredient, left: u32) {
    match (left, sel.iter().position(|s| s.is_none())) {
        (0, _) => why_not(NONE_LEFT),
        (_, Some(j)) => {
            sel[j] = Some(ing);
            SEL.set(*sel);
            TRIES.set(tried(TRIES.get(), &mix_of(*sel)));
        }
        _ => why_not("the pot's full! tap one in the pot to take it out \u{2728}"),
    }
}

/// The `cook` log counters after an ingredient tap left `mix` in the pot: one more tap, and one more wrong mix when 2+
/// went in and no dish can still grow from them (a 3-dish passes through a 2-mix that is no dish, which is not a guess).
fn tried((taps, wrong): (u32, u32), mix: &[Ingredient]) -> (u32, u32) {
    let count = |s: &[Ingredient], x| s.iter().filter(|&&y| y == x).count();
    let grows = Dish::ALL.iter().any(|d| mix.iter().all(|&x| count(mix, x) <= count(d.ingredients(), x)));
    (taps + 1, wrong + (mix.len() > 1 && !grows) as u32)
}

/// The line under the slots while a pot is being set.
fn set_line(picks: Picks, book: &[Dish], ready: &[Dish]) -> String {
    let mix = mix_of(picks);
    match (mix.len(), Dish::of(&mix)) {
        (_, Some(d)) if book.contains(&d) || d.is_fallback() => format!("{} \u{b7} {}", d.name(), when(d)),
        (_, Some(d)) => format!("a new recipe? \u{b7} {}", when(d)),
        (0 | 1, None) if !ready.is_empty() => format!("can cook now: {}{}", ready[0].name(), if ready.len() > 1 { format!(" +{}", ready.len() - 1) } else { String::new() }),
        (_, None) => "pick 2 or 3 to cook".into(),
    }
}

fn when(d: Dish) -> String {
    if d.minutes() == 0 { "ready now".into() } else { format!("{} focused min", d.minutes()) }
}

/// What a recipe still needs, as the book says it.
fn needs(l: Lack) -> String {
    match l {
        Lack::Ingredient(i) => format!("needs 1 {}", i.name()),
        Lack::Amber => format!("needs 1 {}", colour_name(AMBER)),
    }
}

/// Why `d` can't be set at `level`, in her words.
fn why_not_cook(save: &Save, d: Dish, level: u32) -> String {
    if save.kitchen.free(level).is_none() {
        if (0..kitchen::burners(level)).any(|i| save.kitchen.ready(i)) {
            return "collect a dinner to free a burner \u{2728}".into();
        }
        return "every burner's cooking! a focus will finish one \u{2728}".into();
    }
    if let Some(i) = d.ingredients().iter().find(|i| i.held(&save.garden, &save.barn) == 0) {
        return format!("we need {} for {}! the garden and the barn grow more \u{2728}", i.name(), d.name());
    }
    format!("the fire needs {FIRE_COST} {} {MANA}! a level makes more \u{2728}", colour_name(AMBER))
}

/// The ingredients the pantry holds that some recipe uses, and any in the slots: plants first, then the Barn's goods.
fn larder(save: &Save, sel: Picks) -> Vec<Ingredient> {
    let mut v: Vec<Ingredient> = vec![];
    for &i in Dish::ALL.iter().flat_map(|d| d.ingredients()) {
        if !v.contains(&i) && (i.held(&save.garden, &save.barn) > 0 || sel.contains(&Some(i))) {
            v.push(i);
        }
    }
    v.sort_by_key(|i| matches!(i, Ingredient::Barn(_)));
    v
}

/// A dish's soup colour: the twelve with art have their own, the rest take their flavour's gem.
fn soup(d: Dish) -> Color {
    SOUP.get(d as usize).copied().unwrap_or_else(|| GEMS[flavour_gem(d)])
}

/// The gem a flavour rings in.
fn flavour_gem(d: Dish) -> usize {
    use coven_meta::kitchen::Flavour::*;
    match d.flavour() {
        Sweet => 0,
        Spicy => 1,
        Hearty => 2,
        Bright => 3,
        Cozy => 4,
        Sparkly => 5,
    }
}

/// Sets `d` on burner `i` and starts the cooking moment, or says why it can't.
fn cook(save: &mut Save, store: &Store, i: usize, d: Dish, level: u32, via: &str) {
    // a fallback is whatever is in the pot; a named dish is its recipe (also for "again" and the book)
    let mix: Vec<Ingredient> = if d.is_fallback() { mix_of(SEL.get()) } else { d.ingredients().to_vec() };
    match save.kitchen.set_mix(i, d, &mix, &mut save.garden, &mut save.barn, level) {
        Some(new) => {
            store.write(save);
            let (taps, wrong) = TRIES.take();
            crate::log::log("cook", &format!("taps={taps} wrong_mixes={wrong} via={via}"));
            AGAIN.set(None);
            let picks = std::array::from_fn(|j| mix.get(j).copied());
            PICK.set(i);
            SEL.set(picks);
            MODE.set(Mode::Set);
            COOK.set(Some((get_time(), picks, d, new)));
        }
        None => why_not(&why_not_cook(save, d, level)),
    }
}

pub fn draw(save: &mut Save, store: &Store, jw: &Jewels, bee: crate::chibi::Art, art: [&Plants; 3]) -> Option<Event> {
    let k = Mock::new();
    let e = CLOCK.with_borrow(PlaceClock::elapsed);
    // a desktop launch straight in below the Kitchen's level still shows its burners
    let level = save.progress.level().max(kitchen::wakes());
    PICK.set(PICK.get().min(kitchen::burners(level) - 1));
    match MODE.get() {
        Mode::Burners => burners(save, store, jw, bee, &k, level, e),
        Mode::Set => set_pot(save, store, jw, bee, art, &k, level, e),
        Mode::Book => book(save, store, jw, &k, level, e),
    }
}

/// Her line when an amber-attuned focus's perfect dish lands (#449).
fn reveal_perfect(save: &Save, perfect: bool) {
    if let Some(line) = save.luck.reveal(coven_meta::garden::AMBER, perfect, "a perfect dish") {
        speak(&line, pointer());
    }
}

/// Does `a` on burner `pick`: collect its dinner, cook it again, or open "set a pot".
fn do_act(save: &mut Save, store: &Store, pick: usize, a: Act, level: u32) {
    match a {
        Act::Again(d) => cook(save, store, pick, d, level, "again"),
        Act::Collect => {
            let mix = save.kitchen.burners[pick].mix;
            if let Some((d, perfect)) = save.collect_dish(pick) {
                reveal_perfect(save, perfect);
                store.write(save);
                AGAIN.set((!d.is_fallback()).then_some((pick, d)));
                DINNER.set(Some((get_time(), pick, d, mix)));
            }
        }
        Act::Set => {
            TRIES.set((0, 0));
            SEL.set([None; 3]);
            MODE.set(Mode::Set);
        }
        Act::Nothing => {}
    }
}

/// The burners: the picked one's pot in the hero, one locket per burner, a sleeping one, then the recipe book.
#[allow(clippy::too_many_arguments)]
fn burners(save: &mut Save, store: &Store, jw: &Jewels, bee: crate::chibi::Art, k: &Mock, level: u32, e: f32) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    let moving = dinner(save);
    let pick = PICK.get();
    let mut ev = None;

    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    if header(jw, k, "the kitchen", true, Some((AMBER, save.garden.mana[AMBER_GEM]))) {
        ev = Some(Event::Back);
    }

    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stage::part(1, k.r(8.0, 84.0, 374.0, 528.0));
    let b = save.kitchen.burners[pick];
    // through a real dinner moment the burner is already empty: it shows the lidded pot until the lid flies
    let shown = b.dish.map(|d| (d, b.done_min)).or(moving.map(|(_, d, _, _)| (d, d.minutes())));
    let pot = shown.map(|(d, done)| Pot { soup: soup(d), fill: if d.minutes() == 0 { 1.0 } else { done as f32 / d.minutes() as f32 }, ready: done >= d.minutes() });
    let (since, nothing) = TAP.get();
    hearth(jw, k, place::pressed_hero(big, since, nothing), bee, pot, if pot.is_some() { 1.0 } else { 0.25 }, moving.map(|m| m.0), now);
    if moving.is_none() {
        let (name, line) = plaque_text(&save.kitchen, pick);
        place::plaque(big, &name, &line, m);
    }

    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let lit = kitchen::burners(level);
    let sleeping = (lit < MAX_BURNERS).then(|| level_of(Unlock::Burner)).flatten();
    // a drag along the lockets collects every ready dinner it crosses, each with its pop 120 ms after the last, then one moment
    let ready_all: Vec<bool> = (0..lit).map(|i| save.kitchen.ready(i)).collect();
    let mut sweep = SWEEP.take();
    let f = sweep::drive(&mut sweep, moving.is_none() && crate::pressed(), pointer(), sweep::finger_down(), 74.0 * m, |p| over_locket(&ready_all, p, |i| lockets(k, i), 32.0 * m), |i| {
        let mix = save.kitchen.burners[i].mix; // collect_dish clears the burner
        if let Some((d, perfect)) = save.collect_dish(i) {
            reveal_perfect(save, perfect);
            crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
            let n = GOT.with_borrow(Vec::len);
            let at = next_pop(get_time(), POPS.with_borrow(|p| p.last().map(|q| q.0)));
            SOUNDS.with_borrow_mut(|s| s.push((at, ["pop-1", "pop-2"][n.min(1)])));
            POPS.with_borrow_mut(|p| p.push((at, i)));
            GOT.with_borrow_mut(|g| g.push((i, d, mix)));
            store.write(save);
        }
        true
    });
    if f.began {
        GOT.with_borrow_mut(Vec::clear);
        POPS.with_borrow_mut(Vec::clear);
        SOUNDS.with_borrow_mut(Vec::clear);
    }
    SOUNDS.with_borrow_mut(|s| s.retain(|&(at, name)| {
        let due = at <= get_time();
        if due {
            sfx::play(name);
        }
        !due
    }));
    let swept = f.lifted == Some(true) || sweep.as_ref().is_some_and(Sweep::sweeping);
    if f.lifted == Some(true) && !save.swiped {
        save.swiped = true;
        store.write(save);
    }
    SWEEP.set(sweep);
    if let (Some(true), Some((first, d, mix))) = (f.lifted, GOT.with_borrow(|g| g.first().copied())) {
        PICK.set(first);
        AGAIN.set((!d.is_fallback()).then_some((first, d)));
        DINNER.set(Some((get_time(), first, d, mix)));
    }
    let pick = PICK.get();
    place::first_tap(CLOCK.with_borrow(|c| c.open), (0..lit + sleeping.is_some() as usize + 1).map(|i| (lockets(k, i), if i == pick { 29.0 } else { 25.0 } * m)), m);
    for i in 0..lit + sleeping.is_some() as usize + 1 {
        let grow = pop(e, 0.55 + 0.08 * i as f32, 0.35);
        if grow <= 0.0 {
            continue;
        }
        let c = lockets(k, i);
        let chosen = i == pick;
        let r = if chosen { 29.0 } else { 25.0 } * m * grow;
        if i < lit {
            let bi = save.kitchen.burners[i];
            let ready = save.kitchen.ready(i);
            let tap = Locket::new(c, r, AMBER_GEM).ring(chosen).lit(ready).draw(jw, &|c| match bi.dish {
                Some(d) if ready => dish_mix(d, c + vec2(0.0, r * 0.5), r * 1.55, r * 1.5, 1.0, bi.mix),
                d => mini_pot(c, r, d.map(soup), m, now),
            }).tapped;
            let f = bi.dish.map_or(0.0, |d| if d.minutes() == 0 { 1.0 } else { bi.done_min as f32 / d.minutes() as f32 });
            place::progress_ring(c, r, AMBER_GEM, f, m);
            place::caption(c, r, &format!("burner {}", i + 1), chosen, 1.0, m);
            if let Some(u) = POPS.with_borrow(|p| p.iter().find(|q| q.1 == i).map(|q| (get_time() - q.0) as f32 / 0.45)) {
                sparkle_ring(c, 24.0, 46.0, u, 8, m);
            }
            if tap && !swept && moving.is_none() && i != pick {
                PICK.set(i);
            }
        } else if let (Some(lv), true) = (sleeping, i == lit) {
            place::sleeping(jw, c, r, &format!("moon {lv}"), true, &format!("another burner lights at moon {lv}! \u{2728}"), m);
        } else {
            recipe_book(jw, c, r, m);
            place::caption(c, r, &format!("recipes \u{b7} {}", save.kitchen.book.len()), false, 1.0, m);
            if tapped(round_hit(c, r + 10.0 * m)) && moving.is_none() {
                BOOK_FROM.set(Mode::Burners);
                MODE.set(Mode::Book);
                CHOSEN.set(None);
                SHOWN_FROM.set(None);
            }
        }
    }

    if !save.swiped && moving.is_none() && !swept {
        let spots: Vec<Vec2> = (0..lit).filter(|&i| ready_all[i]).map(|i| lockets(k, i)).collect();
        if spots.len() >= 2 {
            place::ghost(jw, &spots, e, m, now); // teaches the sweep, the way to collect by finger (#812)
        }
    }
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    // after a collect the empty burner offers the same dish again when the pantry can pay
    let (offered, again) = offer(AGAIN.get(), pick, b.dish.is_none(), |d| kitchen::Kitchen::can_pay(d, &save.garden, &save.barn));
    let ready = save.kitchen.ready(pick);
    let on_plate = act(b.dish.is_some(), ready, again, false);
    if let (None, Some(label)) = (moving, plate_label(on_plate)) {
        if garden_plate(on_plate, pantry_bare(save)) {
            if place::plate(jw, k, "to the garden", Gem::MINT, e, State::Normal) {
                ev = Some(Event::OpenGarden);
            }
        } else if place::plate(jw, k, &label, plate_gem(on_plate), e, State::Normal) {
            do_act(save, store, pick, on_plate, level);
        }
    }
    // the pot in the hero does its main action too (#701); with "cook again" on the plate, it opens "set a pot"
    if offered.is_some() && moving.is_none() {
        // a glowing pot and a small "set a pot" tag, so a different mix is findable beside the plate
        let pc = pot_at(big, m);
        jw.glow(pc, 70.0 * m, fade(GEMS[AMBER_GEM], 0.3 + 0.12 * (now * 2.4).sin()));
        let tag = vec2(pc.x, pc.y - 34.0 * m);
        let tw = measure(Style::Caption.px(12.0 * m), "set a pot") + 18.0 * m;
        rrect_fill(Rect::new(tag.x - tw / 2.0 - 1.5 * m, tag.y - 11.5 * m, tw + 3.0 * m, 23.0 * m), 10.0 * m, |_| OUTLINE);
        rrect_fill(Rect::new(tag.x - tw / 2.0, tag.y - 10.0 * m, tw, 20.0 * m), 9.0 * m, |u| mix(GEMS[AMBER_GEM], BUTTER, u));
        text(Style::Caption.px(12.0 * m).tint(INK), "set a pot", vec2(tag.x, tag.y + 4.5 * m), 0.5);
    }
    if moving.is_none() && tapped(big) {
        let a = act(b.dish.is_some(), ready, again, true);
        TAP.set((get_time(), a == Act::Nothing));
        match a {
            Act::Nothing => why_not(&match save.kitchen.left(pick) {
                Some(n) => format!("{} needs {n} more focused min \u{2728}", b.dish.map_or("dinner", |d| d.name())),
                None => "nothing to do here yet \u{2728}".into(),
            }),
            a => do_act(save, store, pick, a, level),
        }
    }
    let pantry = k.p(330.0, 762.0);
    if e > 0.6 {
        let t = moving.map(|m| m.0);
        let landings: Vec<(f32, bool)> = t.map(|t| (t - DINNER_LAND, true)).filter(|&(a, _)| a > -0.18).into_iter().collect();
        // a real moment's dish is already in the store and counts once it lands; a pinned shot's counts as it lands
        let real = moving.is_some_and(|m| m.2);
        let landed = t.is_some_and(|t| t >= DINNER_LAND);
        let n = (save.kitchen.dishes.iter().sum::<u32>() + (moving.is_some() && !real && landed) as u32).saturating_sub((real && !landed) as u32);
        let face = moving.map(|m| m.1).or(b.dish).or(save.kitchen.book.last().copied()).unwrap_or(Dish::PumpkinSoup);
        if place::pantry_locket(jw, pantry, n, &landings, m, now, &|c, w| dish_fit(face, c + vec2(0.0, w * 0.6), w * 1.9, w * 1.5, 1.0)) {
            ev = Some(Event::OpenFeed); // the dishes feed her on the Feed screen (#872)
        }
    }
    if let Some((t, d, _, mix)) = moving {
        dinner_moment(jw, k, big, pantry, d, mix, t, now);
    }
    ev
}

/// Setting a pot on the picked burner: the row is the pantry's ingredients, the slots under the arch fill as you pick,
/// and what they'd make floats in the steam: the dish's ghost if you know it, a "?" if it's new. Cooking drops them
/// in, an amber rune flies into the oven and lights it, her thread takes up the ladle, and a new recipe's page flies
/// into the book.
#[allow(clippy::too_many_arguments)]
fn set_pot(save: &mut Save, store: &Store, jw: &Jewels, bee: crate::chibi::Art, art: [&Plants; 3], k: &Mock, level: u32, e: f32) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    let moving = cooking(save);
    let mut sel = moving.map_or(SEL.get(), |mv| mv.1);
    let real = moving.is_some_and(|mv| mv.4);
    let tin = moving.map_or(-1.0, |mv| mv.0);
    let mix = mix_of(sel);
    let found = moving.map(|mv| mv.2).or_else(|| Dish::of(&mix));
    let new = moving.map_or(found.is_some_and(|d| !d.is_fallback() && !save.kitchen.book.contains(&d)), |mv| mv.3);
    let drop = |j: usize| 0.15 + 0.32 * j as f32;
    let splash = |j: usize| drop(j) + 0.55;

    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    let mana = save.garden.mana[AMBER_GEM];
    let shown_mana = if real { mana + (tin < FIRE_AT) as u32 } else { mana.saturating_sub((moving.is_some() && tin >= FIRE_AT) as u32) };
    if header(jw, k, "the kitchen", true, Some((AMBER, shown_mana))) && moving.is_none() {
        MODE.set(Mode::Burners);
    }

    let big = k.r(52.0, 100.0, 286.0, 430.0);
    stage::part(1, k.r(8.0, 84.0, 374.0, 528.0));
    let soup = soup(found.unwrap_or(Dish::PumpkinSoup));
    let pot = (tin >= splash(0)).then_some(Pot { soup, fill: 0.0, ready: false });
    let heat = 0.25 + 0.75 * ease((tin - FIRE_AT) / 0.25);
    hearth(jw, k, big, bee, pot, heat, None, now);
    let pc = pot_at(big, m);
    let gc = pc - vec2(0.0, 80.0 * m);

    // what the slots would make, floating in the steam over the pot
    if let Some(d) = found {
        let fade_out = if new { 1.0 } else { 1.0 - ease(tin.max(0.0) / 0.4) };
        let bob = (now * 1.6).sin() * 3.0 * m;
        if fade_out > 0.0 && tin < 2.45 {
            jw.glow(gc, 46.0 * m, fade(if new { THREAD_PINK } else { WHITE }, 0.35 * fade_out));
            if new {
                let s = 1.0 + 0.4 * ease((tin - 2.2) / 0.25);
                text(Style::Body.px(34.0 * m * s).tint(fade(BUTTER, 1.0 - ease((tin - 2.3) / 0.15))), "?", vec2(gc.x, gc.y + 11.0 * m + bob), 0.5);
                for i in 0..3 {
                    let q = gc + Vec2::from_angle(now * 1.3 + i as f32 * TAU / 3.0) * 24.0 * m;
                    jewel::sparkle(q, 6.0 * m, 0.0, fade(WHITE, 0.5 + 0.5 * (now * 3.0 + i as f32).sin()));
                }
            } else {
                dish(d, gc + vec2(0.0, 22.0 * m + bob), 60.0 * m, 0.5 * fade_out);
            }
        }
        let born = if new { pop(tin, 2.4, 0.35) } else { 0.0 };
        let gone = 1.0 - ease((tin - 3.1) / 0.2);
        if born > 0.0 && gone > 0.0 {
            jw.glow(gc, 60.0 * m * born, fade(BUTTER, 0.6 * gone));
            dish(d, gc + vec2(0.0, 24.0 * m), 66.0 * m * born, gone);
            sparkle_ring(gc, 20.0, 46.0, (tin - 2.4) / 0.6, 10, m);
        }
    }

    // the three slots under the arch, or the burner's plaque once it's cooking
    if moving.is_some() && tin > 3.0 {
        if let Some(d) = found {
            place::plaque(big, d.name(), &to_cook(d.minutes()), m);
        }
    } else if e > 0.9 {
        for j in 0..3 {
            let c = k.p(131.0 + 64.0 * j as f32, 562.0);
            let r = 21.0 * m;
            if j > 0 {
                text(Style::Body.px(18.0 * m).tint(LABEL), "+", vec2(c.x - 32.0 * m, c.y + 6.0 * m), 0.5);
            }
            match sel[j].filter(|_| tin < drop(j)) {
                Some(ing) => {
                    jw.glow(c, r * 1.8, fade(GEMS[AMBER_GEM], 0.25));
                    draw_circle(c.x, c.y, r + 2.0 * m, OUTLINE);
                    draw_circle(c.x, c.y, r, NIGHT_FACE);
                    draw_circle_lines(c.x, c.y, r, 1.6 * m, GEMS[AMBER_GEM]);
                    ingredient(art, ing, c, r * 1.35);
                    if moving.is_none() && tapped(round_hit(c, r + 4.0 * m)) {
                        sel[j] = None;
                        SEL.set(sel);
                    }
                }
                None => (0..12).for_each(|d| draw_arc(c.x, c.y, 6, r, d as f32 * 30.0, 1.3 * m, 16.0, fade(LABEL, 0.55))),
            }
        }
        if moving.is_none() && !pantry_bare(save) {
            text(Style::Label.px(13.0 * m).tint(LABEL), &set_line(sel, &save.kitchen.book, &save.kitchen.cookable(&save.garden, &save.barn)), vec2(k.p(195.0, 0.0).x, k.p(0.0, 604.0).y), 0.5);
        }
    }

    // the row: the pantry's ingredients, plants on green lockets and the Barn's goods on gold, each with how many are left
    stage::part(2, k.r(8.0, 606.0, 374.0, 96.0));
    let held = larder(save, sel);
    let shelf = parts::shelf(5, k.r(9.0, 604.0, 370.0, 100.0), held.len(), 74.0 * m, 0);
    shelf.clip();
    let (press, down, pos, made_up) = super::feed::hand(k);
    let mut drag = DRAG.get();
    let home = HOME.get();
    let lit = drag.filter(|d| d.lifted).and_then(|d| held.get(d.i).copied()).or(home.map(|h| h.0));
    for (n, &ing) in held.iter().enumerate() {
        let g = pop(e, 0.55 + 0.08 * n.min(4) as f32, 0.35);
        if g <= 0.0 || !shelf.shown(n) {
            continue;
        }
        let c = vec2(shelf.x(n), k.p(0.0, 648.0).y);
        let in_pot = sel.iter().filter(|&&s| s == Some(ing)).count() as u32;
        let picked = in_pot > 0 && moving.is_none();
        // a real cook already spent them
        let left = (ing.held(&save.garden, &save.barn) + if real { in_pot } else { 0 }).saturating_sub(in_pot);
        let r = if picked { 29.0 } else { 25.0 } * m * g;
        let gem = if matches!(ing, Ingredient::Plant(_)) { GREEN as usize } else { SUN_GEM };
        Locket::new(c, r, gem).ring(picked).draw(jw, &|c| ingredient(art, ing, c, r * 1.05));
        // used up: only State::Disabled's veil; the tap stays Normal so `put` says why once, on release
        if left == 0 {
            State::Disabled { why: NONE_LEFT }.paint(None, Shape::Round(c, r), m);
        }
        if left > 0 && lit == Some(ing) {
            draw_circle(c.x, c.y, r - 3.0 * m, fade(NIGHT_FACE, 0.55));
        }
        let hit = round_hit(c, r + 10.0 * m);
        if press && drag.is_none() && moving.is_none() && left > 0 && if made_up { n == 0 } else { hit.contains(pos) && k.r(9.0, 604.0, 370.0, 100.0).contains(pos) } {
            drag = Some(Drag { i: n, from: if made_up { c } else { pos }, at: pos, lifted: false });
        }
        let bc = c + vec2(r * 0.74, r * 0.66);
        draw_circle(bc.x, bc.y, 9.0 * m, OUTLINE);
        draw_circle(bc.x, bc.y, 8.0 * m, SILVER);
        text(Style::Small.px(11.0 * m).tint(INK), &left.to_string(), vec2(bc.x, bc.y + 4.0 * m), 0.5);
        place::caption(c, r, ing.name(), picked, 1.0, m);
        if shelf.tapped(hit) && moving.is_none() {
            put(&mut sel, ing, left);
        }
    }
    shelf.unclip();
    if let Some((ing, from, t0)) = home {
        let u = ((get_time() - t0) / super::feed::FLOAT_HOME).min(1.0) as f32;
        // looked up each frame: the shelf may have shrunk or reordered since the let-go
        match held.iter().position(|&h| h == ing).filter(|_| u < 1.0) {
            None => HOME.set(None),
            Some(i) => {
                let p = from.lerp(vec2(shelf.x(i), k.p(0.0, 648.0).y), u * u * (3.0 - 2.0 * u)) - vec2(0.0, 30.0 * m * (u * std::f32::consts::PI).sin());
                Locket::new(p, 25.0 * m, if matches!(ing, Ingredient::Plant(_)) { GREEN as usize } else { SUN_GEM }).draw(jw, &|c| ingredient(art, ing, c, 26.0 * m));
            }
        }
    }
    // carrying (#756): a press on an ingredient that goes up past the tap distance lifts it; sideways is the shelf's swipe
    if let Some(mut d) = drag {
        if down {
            d.at = pos; // the release frame keeps the last held point, so a drop lands where the finger was
        }
        match super::feed::carry_step(pos - d.from, m).filter(|_| !d.lifted && down) {
            Some(true) => {
                d.lifted = true;
                parts::shelf_cancel();
            }
            Some(false) => drag = None,
            None => {}
        }
        let slots = [0, 1, 2].map(|j| k.p(131.0 + 64.0 * j as f32, 562.0));
        let over = d.lifted && drop_on(d.at, pot_at(big, m), slots, m);
        if drag.is_some() && d.lifted {
            if over {
                jw.glow(pot_at(big, m), 70.0 * m, fade(BUTTER, 0.45));
                slots.iter().zip(sel).filter(|(_, s)| s.is_none()).for_each(|(c, _)| jw.glow(*c, 34.0 * m, fade(BUTTER, 0.5)));
            }
            let ing = held[d.i];
            Locket::new(d.at - vec2(0.0, 24.0 * m), 25.0 * m, if matches!(ing, Ingredient::Plant(_)) { GREEN as usize } else { SUN_GEM }).draw(jw, &|c| ingredient(art, ing, c, 26.0 * m));
        }
        drag = drag.map(|_| d);
        if drag.is_some() && !down {
            drag = None;
            if over {
                let ing = held[d.i];
                let left = ing.held(&save.garden, &save.barn).saturating_sub(sel.iter().filter(|&&s| s == Some(ing)).count() as u32);
                put(&mut sel, ing, left);
                crate::ui::control::landed(Rect::new(pot_at(big, m).x - 70.0 * m, pot_at(big, m).y - 70.0 * m, 140.0 * m, 140.0 * m));
            } else if d.lifted {
                HOME.set(Some((held[d.i], d.at - vec2(0.0, 24.0 * m), get_time())));
            }
        }
    }
    DRAG.set(drag);
    shelf.dots(jw, k.p(195.0, 0.0).x, k.p(0.0, 714.0).y, m, now);

    // cook; the recipe book sits where the pantry was, so a known recipe is one tap away
    stage::part(3, k.r(8.0, 716.0, 374.0, 110.0));
    let mut ev = None;
    if let (None, Some(d)) = (moving, found) {
        if let Some((label, go)) = amber_plate(save, d, level) {
            if place::plate(jw, k, &label, Gem::AMBER, e, State::Normal) {
                ev = Some(go);
            }
        } else if place::plate(jw, k, &format!("cook \u{b7} {}", if d.minutes() == 0 { "now".into() } else { format!("{} focused min", d.minutes()) }), Gem::AMBER, e, State::Normal) {
            cook(save, store, PICK.get(), d, level, "set");
        }
    }
    if pantry_bare(save) && moving.is_none() && found.is_none() && place::plate(jw, k, "to the garden", Gem::MINT, e, State::Normal) {
        ev = Some(Event::OpenGarden); // the garden and the barn fill the pantry (#1276)
    }
    let bk = k.p(330.0, 762.0);
    if e > 0.6 {
        let gulp = (1.0 - ((tin - PAGE_IN) / 0.18).abs()).max(0.0) * new as u32 as f32;
        let br = (26.0 + 5.0 * gulp) * m;
        recipe_book(jw, bk, br, m);
        let shown = save.kitchen.book.len() as i32 + if !new || moving.is_none() { 0 } else if real { -((tin < PAGE_IN) as i32) } else { (tin >= PAGE_IN) as i32 };
        text(Style::Label.px(13.0 * m).tint(LABEL), &format!("recipes \u{b7} {shown}"), vec2(bk.x, bk.y + br + 22.0 * m), 0.5);
        if tapped(round_hit(bk, br + 10.0 * m)) && moving.is_none() {
            BOOK_FROM.set(Mode::Set);
            MODE.set(Mode::Book);
            CHOSEN.set(None);
            SHOWN_FROM.set(None);
        }
    }
    if let Some((t, picks, d, new, _)) = moving {
        cook_moment(jw, k, big, art, picks, d, new, t, bk, now);
    }
    ev
}

/// The recipe book: an open plum book with a cream page of six recipes, swiped a page at a time. Found ones show their
/// dish on a doily, what goes in, the flavour and the minutes; tapping one rings it and "cook <dish>" sets it in the
/// next free burner. Unfound ones are a shadow; once their ingredients can be had (#855) they show their name and
/// what goes in, so she knows what to grow, and only recipes not open yet are "? ? ?" with their first ingredient as a hint.
fn book(save: &mut Save, store: &Store, jw: &Jewels, k: &Mock, level: u32, e: f32) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    // saved on opening, as the back gesture leaves without passing the corner button
    let first = SHOWN_FROM.get().is_none();
    let seen = save.kitchen.visit_book(SHOWN_FROM.get());
    if first {
        store.write(save);
        SHOWN_FROM.set(Some(seen));
    }
    if header(jw, k, "recipes", true, None) {
        SHOWN_FROM.set(None);
        MODE.set(BOOK_FROM.get());
    }
    text(Style::Body.px(15.0 * m).tint(LABEL), &format!("{} of {}", save.kitchen.book.len(), Dish::NAMED.len()), vec2(k.p(352.0, 0.0).x, k.p(0.0, 52.0).y), 0.5);

    stage::part(1, k.r(8.0, 84.0, 374.0, 660.0));
    let lift = (1.0 - ease(e / 0.5)) * 30.0 * m;
    let cover = k.r(20.0, 92.0, 350.0, 640.0);
    let cover = Rect::new(cover.x, cover.y + lift, cover.w, cover.h);
    rrect_fill(Rect::new(cover.x - 2.0 * m, cover.y - 2.0 * m, cover.w + 4.0 * m, cover.h + 4.0 * m), 18.0 * m, |_| OUTLINE);
    rrect_fill(cover, 16.0 * m, |u| mix(BOOK_BOARD, BOOK_BOARD_DEEP, u));
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let c = vec2(cover.x + 14.0 * m + x * (cover.w - 28.0 * m), cover.y + 14.0 * m + y * (cover.h - 28.0 * m));
        draw_poly(c.x, c.y, 5, 6.0 * m, -90.0, GLOW_GOLD);
    }
    let page = Rect::new(cover.x + 14.0 * m, cover.y + 12.0 * m, cover.w - 28.0 * m, cover.h - 24.0 * m);
    for d in [3.0, 1.5] {
        rrect_fill(Rect::new(page.x + d * m, page.y + d * m, page.w, page.h), 10.0 * m, |_| PAGE_EDGE);
    }
    rrect_fill(page, 10.0 * m, |u| mix(PAGE_TOP, PAGE_FOOT, u));
    // the rose bookmark hangs from the top edge and stops above the first row
    let bx = page.center().x;
    let tail = page.y + 30.0 * m;
    draw_rectangle(bx - 7.0 * m, cover.y - 8.0 * m, 14.0 * m, tail - cover.y + 8.0 * m, GEMS[0]);
    draw_triangle(vec2(bx - 7.0 * m, tail), vec2(bx + 7.0 * m, tail), vec2(bx, tail - 8.0 * m), PAGE_TOP);
    let pc = vec2(page.right(), page.bottom());
    draw_triangle(pc - vec2(30.0 * m, 0.0), pc - vec2(0.0, 30.0 * m), pc - vec2(30.0 * m, 30.0 * m), SIGN_FOOT);
    draw_triangle(pc - vec2(30.0 * m, 0.0), pc - vec2(0.0, 30.0 * m), pc, BOOK_BOARD_DEEP);

    let pages = Dish::NAMED.len().div_ceil(RECIPES_PER_PAGE);
    let chosen = CHOSEN.get();
    // recipes she can cook now come first, the rest keep the book's order
    let ready = save.kitchen.cookable(&save.garden, &save.barn);
    let mut order = Dish::NAMED;
    order.sort_by_key(|d| !ready.contains(d));
    let shelf = parts::shelf(6, page, pages, page.w, chosen.and_then(|c| order.iter().position(|&d| d == c)).map_or(0, |n| n / RECIPES_PER_PAGE));
    shelf.clip();
    for (i, d) in order.into_iter().enumerate() {
        let (p, j) = (i / RECIPES_PER_PAGE, i % RECIPES_PER_PAGE);
        let g = pop(e, 0.3 + 0.08 * j as f32, 0.35);
        if g <= 0.0 || !shelf.shown(p) {
            continue;
        }
        let c = vec2(shelf.x(p) - page.w / 2.0 + page.w * (0.27 + 0.46 * (j % 2) as f32), page.y + (96.0 + 184.0 * (j / 2) as f32) * m);
        let known = save.kitchen.book.contains(&d);
        let open = book_open(&save.kitchen, d);
        let gem = flavour_gem(d);
        if chosen == Some(d) {
            jw.glow(c + vec2(0.0, 20.0 * m), 100.0 * m, fade(GEMS[gem], 0.3));
        }
        let dr = 44.0 * m * g;
        for n in 0..18 {
            let q = c + Vec2::from_angle(n as f32 * TAU / 18.0) * dr;
            draw_circle(q.x, q.y, 7.5 * m * g, fade(WHITE, 0.95));
        }
        draw_circle(c.x, c.y, dr, WHITE);
        for n in 0..18 {
            let q = c + Vec2::from_angle((n as f32 + 0.5) * TAU / 18.0) * dr * 0.82;
            draw_circle(q.x, q.y, 1.6 * m, fade(SIGN_FOOT, 0.9));
        }
        draw_circle_lines(c.x, c.y, dr * 0.68, 1.0 * m, fade(SIGN_FOOT, 0.9));
        if chosen == Some(d) {
            draw_circle_lines(c.x, c.y, dr + 10.0 * m, 2.0 * m, GEMS[gem]);
        }
        dish_tint(d, c + vec2(0.0, 26.0 * m), 86.0 * m * g, if known { WHITE } else { fade(RECIPE_SHADOW, 0.45) });
        let title = if open { d.name() } else { "? ? ?" };
        let column = page.w * 0.46 - 10.0 * m;
        text(Style::Speech.px(16.0 * m).fit(title, column).tint(PLUM), title, vec2(c.x, c.y + 67.0 * m), 0.5);
        let ins = d.ingredients();
        for (n, &x) in ins.iter().enumerate() {
            let q = vec2(c.x + (n as f32 - (ins.len() as f32 - 1.0) / 2.0) * 28.0 * m, c.y + 86.0 * m);
            if open || n == 0 {
                ingredient_icon(x, q, 22.0 * m);
            } else {
                draw_circle(q.x, q.y, 10.0 * m, fade(PLUM, 0.15));
                text(Style::Body.px(14.0 * m).tint(fade(PLUM, 0.6)), "?", vec2(q.x, q.y + 5.0 * m), 0.5);
            }
        }
        if known {
            let note = Style::Caption.px(12.0 * m).tint(fade(RECIPE_NOTE, 0.9));
            if let Some(lack) = kitchen::Kitchen::lacking(d, &save.garden, &save.barn) {
                let line = needs(lack);
                text(note.fit(&line, column), &line, c + vec2(0.0, 116.0 * m), 0.5);
            } else {
                text(note, d.flavour().name(), c + vec2(0.0, 113.0 * m), 0.5);
                text(note, &when(d), c + vec2(0.0, 128.0 * m), 0.5);
            }
        }
        if ready.contains(&d) {
            // the amber "ready" corner on the doily carries the mark (a lit pot here read as a block on the dish, #711)
            let tag = c + vec2(-dr * 0.7, -dr * 0.95);
            let tw = measure(Style::Caption.px(12.0 * m), "ready") + 14.0 * m;
            rrect_fill(Rect::new(tag.x - tw / 2.0 - 1.5 * m, tag.y - 10.5 * m, tw + 3.0 * m, 21.0 * m), 9.0 * m, |_| OUTLINE);
            rrect_fill(Rect::new(tag.x - tw / 2.0, tag.y - 9.0 * m, tw, 18.0 * m), 8.0 * m, |u| mix(GEMS[AMBER_GEM], BUTTER, u));
            text(Style::Caption.px(12.0 * m).tint(INK), "ready", vec2(tag.x, tag.y + 4.5 * m), 0.5);
        }
        if save.kitchen.is_new(d, seen) {
            let tag = c + vec2(dr * 0.7, -dr * 0.95);
            let tw = measure(Style::Caption.px(12.0 * m), "new!") + 14.0 * m;
            rrect_fill(Rect::new(tag.x - tw / 2.0 - 1.5 * m, tag.y - 10.5 * m, tw + 3.0 * m, 21.0 * m), 9.0 * m, |_| OUTLINE);
            rrect_fill(Rect::new(tag.x - tw / 2.0, tag.y - 9.0 * m, tw, 18.0 * m), 8.0 * m, |u| mix(HEART_PINK, GEMS[0], u));
            text(Style::Caption.px(12.0 * m).tint(WHITE), "new!", vec2(tag.x, tag.y + 4.5 * m), 0.5);
            for s in 0..2 {
                jewel::sparkle(tag + vec2((s as f32 - 0.5) * 50.0 * m, -12.0 * m), 7.0 * m * (0.5 + 0.5 * (now * 3.0 + s as f32 * 2.0).sin()), 0.0, BUTTER);
            }
        }
        if shelf.tapped(round_hit(c, dr)) {
            if known {
                CHOSEN.set(Some(d));
            } else {
                why_not("cook it once to find it \u{2728}");
            }
        }
    }
    shelf.unclip();
    if save.kitchen.book.is_empty() {
        text(Style::Caption.px(12.0 * m).tint(fade(RECIPE_NOTE, 0.9)), "new mixes fill the book", vec2(page.center().x, page.bottom() - 28.0 * m), 0.5);
    }
    shelf.dots(jw, page.center().x, page.bottom() - 16.0 * m, m, now);

    stage::part(2, k.r(8.0, 744.0, 374.0, 80.0));
    if let Some(d) = chosen.filter(|_| e > 0.9) {
        let play = amber_plate(save, d, level);
        let label = play.as_ref().map_or_else(|| format!("cook {}", d.name()), |p| p.0.clone());
        let rib = k.r(67.0, 760.0, 256.0, 52.0);
        let rise = (1.0 - ease((e - 0.9) / 0.35)) * 40.0 * m;
        if Plate::new(Rect::new(rib.x, rib.y + rise, rib.w, rib.h), &label, Gem::AMBER).draw(jw).tapped {
            match save.kitchen.free(level) {
                _ if play.is_some() => return play.map(|p| p.1),
                Some(i) if kitchen::Kitchen::can_pay(d, &save.garden, &save.barn) => cook(save, store, i, d, level, "book"),
                _ => why_not(&why_not_cook(save, d, level)),
            }
        }
    }
    None
}

/// A ring of sparkles from radius `r0` to `r1` (mock px) round `c` as `u` runs 0..1, fading.
fn sparkle_ring(c: Vec2, r0: f32, r1: f32, u: f32, n: usize, m: f32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    for i in 0..n {
        let q = c + Vec2::from_angle(i as f32 * TAU / n as f32) * (r0 + (r1 - r0) * ease(u)) * m;
        jewel::sparkle(q, 8.0 * m * (1.0 - u), 0.0, fade(WHITE, 1.0 - u));
    }
}

/// A dish's art, bottom centre at `c`, `w` wide.
pub(super) fn dish(d: Dish, c: Vec2, w: f32, a: f32) {
    dish_tint(d, c, w, fade(WHITE, a));
}

/// `dish` with what really went in a fallback dish (#1285, #1292) set small at its rim; a named recipe ignores `mix`.
pub(super) fn dish_mix(d: Dish, c: Vec2, w: f32, maxh: f32, a: f32, mix: Picks) {
    let Some((t, _)) = illustration(d) else { return dish(d, c, w, a) };
    let w = w.min(maxh * t.width() / t.height());
    dish(d, c, w, a);
    let ins: Vec<Ingredient> = mix_of(mix);
    // the mushrooms' pan and the soup's thin broth are full to the rim: icons there would hide the food (#1292)
    if !d.is_fallback() || matches!(d, Dish::MushroomSkewer | Dish::VeggieSoup) {
        return;
    }
    // the fruit cup keeps its icons small so the fruit shows (#1292); the concoction keeps its size
    let (iw, gap) = if d == Dish::CozyMess { (0.2, 0.26) } else { (0.13, 0.17) };
    let y = c.y - w * t.height() / t.width() * 0.47;
    for (n, &x) in ins.iter().enumerate() {
        ingredient_icon(x, vec2(c.x + (n as f32 - (ins.len() as f32 - 1.0) / 2.0) * w * gap, y), w * iw);
    }
}

/// A plate's height over its width.
const PLATE_H: f32 = 0.6;

/// `dish` in `tint`. A dish with no art yet (#442) is its ingredients on a plate; a dark `tint` (a recipe not found) leaves
/// them off, and a fallback without art is a heap of its soup colour (the concoction and the other fallbacks have art now).
fn dish_tint(d: Dish, c: Vec2, w: f32, tint: Color) {
    if let Some((t, _)) = illustration(d) {
        let h = w * t.height() / t.width();
        draw_texture_ex(&t, c.x - w / 2.0, c.y - h, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        return;
    }
    let tn = |k: Color| Color::from((Vec4::from(<[f32; 4]>::from(k)) * Vec4::from(<[f32; 4]>::from(tint))).to_array());
    let mid = c - vec2(0.0, w * 0.18);
    draw_ellipse(mid.x, mid.y + w * 0.03, w * 0.5, w * 0.18, 0.0, tn(OUTLINE));
    draw_ellipse(mid.x, mid.y, w * 0.5, w * 0.17, 0.0, tn(WHITE));
    draw_ellipse(mid.x, mid.y, w * 0.38, w * 0.11, 0.0, tn(fade(SIGN_FOOT, 0.5)));
    let ins = d.ingredients();
    if ins.is_empty() {
        draw_ellipse(mid.x, mid.y - w * 0.04, w * 0.3, w * 0.09, 0.0, tn(soup(d)));
    } else if tint.r > 0.9 {
        for (n, &x) in ins.iter().enumerate() {
            let q = vec2(mid.x + (n as f32 - (ins.len() as f32 - 1.0) / 2.0) * w * 0.3, mid.y - w * 0.1);
            ingredient_icon(x, q, w * 0.36);
        }
    }
}

/// `dish`, shrunk to be no taller than `maxh` (tall art such as the punch glass).
pub(super) fn dish_fit(d: Dish, c: Vec2, w: f32, maxh: f32, a: f32) {
    let ratio = illustration(d).map_or(PLATE_H, |(t, _)| t.height() / t.width());
    dish(d, c, w.min(maxh / ratio), a);
}

/// A bite from the food itself. Each UV patch lies inside the edible part of its
/// illustration, clear of the plate, glass and pan. Recipes without a sprite use their soup colour.
pub(super) fn bite(d: Dish, c: Vec2, w: f32) {
    let radii = vec2(w * 0.5, w * 0.31);
    draw_ellipse(c.x, c.y, radii.x, radii.y, 0.0, OUTLINE);
    let Some((texture, centre)) = illustration(d) else {
        draw_ellipse(c.x, c.y, radii.x * 0.9, radii.y * 0.86, 0.0, soup(d));
        return;
    };
    let vertex = |dir: Vec2| {
        let p = c + dir * radii * vec2(0.90, 0.86);
        Vertex::new(p.x, p.y, 0.0, centre.x + dir.x * 0.14, centre.y + dir.y * 0.095, WHITE)
    };
    const N: u16 = 24;
    let vertices = std::iter::once(vertex(Vec2::ZERO))
        .chain((0..N).map(|i| vertex(Vec2::from_angle(i as f32 * 2.0 * PI / N as f32)))).collect();
    let indices = (0..N).flat_map(|i| [0, i + 1, (i + 1) % N + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: Some(texture) });
}

/// An ingredient centred on `c`, about `w` wide: the plant's grown art (until the harvest icons, batch 8, land) or the
/// Barn's good.
pub(super) fn ingredient(art: [&Plants; 3], i: Ingredient, c: Vec2, w: f32) {
    match i {
        Ingredient::Plant(s) => grown(art, Bud::Plant(s), Stage::Bloom, c + vec2(0.0, w * 0.42), w * 0.9),
        Ingredient::Barn(a) => super::barn::good(a, c, w * 0.8, 1.0, 0.0),
    }
}

/// A small ingredient for the book's page, which has no plant art handle: the Barn's good, or the plant's harvest.
fn ingredient_icon(i: Ingredient, c: Vec2, w: f32) {
    match i {
        Ingredient::Plant(s) => super::garden::produce(c, w * 0.8, 1.0, 0.0, crop_colour(s)),
        Ingredient::Barn(a) => super::barn::good_icon(a, c, w),
    }
}

/// Whether the book shows a recipe's name and ingredients: found or revealed, never just because her level reaches it (#866, #1173).
fn book_open(k: &kitchen::Kitchen, d: Dish) -> bool {
    k.book.contains(&d) || k.revealed.contains(&d)
}

/// A crop's own colour on a plate or book row, so corn and kale (and berries) don't draw as one ball (#1130).
fn crop_colour(s: coven_meta::garden::Species) -> Color {
    use coven_meta::garden::Species::*;
    match s {
        Corn => BUTTER,
        Kale => LEAF,
        Edamame => LEAF_PALER,
        BokChoy => OK_GREEN,
        Tomato => CROP_TOMATO,
        Blueberry => TAG_CRYSTAL,
        Cherry => HEART_PINK,
        Peach => COPPER_RIM,
        Strawberry => CROP_STRAWBERRY,
        Button => TAG_MUSHROOM,
        Chanterelle => CROP_CHANTERELLE,
        Morel => CROP_MOREL,
        Enoki => CROP_ENOKI,
        Toadstool => CROP_TOADSTOOL,
        Glowcap => CROP_GLOWCAP,
        _ => super::garden::harvest_colour(Bud::Plant(s)),
    }
}

/// What sits on the stove: the soup's colour, how far the oven ring has filled, and whether dinner's ready (lid on).
#[derive(Clone, Copy)]
struct Pot {
    soup: Color,
    fill: f32,
    ready: bool,
}

/// Where the pot sits on the stove, and the oven window's fire, in hero `r`.
fn pot_at(r: Rect, m: f32) -> Vec2 {
    vec2(r.center().x, r.bottom() - 176.0 * m)
}
fn oven_at(r: Rect, m: f32) -> Vec2 {
    vec2(r.center().x, r.bottom() - 50.0 * m)
}
/// Where her face is over the pot of hero `r`, for her cloud's dots.
fn face_at(r: Rect, m: f32) -> Vec2 {
    super::her_face().unwrap_or(pot_at(r, m) - vec2(0.0, 100.0 * m))
}

/// The copper pot, its rim at `pc`, `pw` wide and `ph` tall: the Kitchen's and Main's (under her waist-cut pose).
pub(super) fn pot_body(pc: Vec2, pw: f32, ph: f32, m: f32) {
    draw_ellipse(pc.x, pc.y + ph * 0.95, pw * 0.5, 6.0 * m, 0.0, fade(BLACK, 0.3));
    for s in [-1.0f32, 1.0] {
        draw_circle_lines(pc.x + s * pw * 0.55, pc.y + 10.0 * m, 8.0 * m, 3.6 * m, OUTLINE);
        draw_circle_lines(pc.x + s * pw * 0.55, pc.y + 10.0 * m, 8.0 * m, 2.0 * m, COPPER_HANDLE);
    }
    let body = [vec2(pc.x - pw / 2.0, pc.y), vec2(pc.x + pw / 2.0, pc.y), vec2(pc.x + pw * 0.42, pc.y + ph), vec2(pc.x - pw * 0.42, pc.y + ph)];
    let grow = |p: Vec2| p + (p - (pc + vec2(0.0, ph * 0.5))).normalize_or_zero() * 2.0 * m;
    draw_triangle(grow(body[0]), grow(body[1]), grow(body[2]), OUTLINE);
    draw_triangle(grow(body[0]), grow(body[2]), grow(body[3]), OUTLINE);
    let v = |p: Vec2, c: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c);
    draw_mesh(&Mesh { vertices: vec![v(body[0], COPPER), v(body[1], COPPER), v(body[2], COPPER_DARK), v(body[3], COPPER_DARK)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    draw_ellipse(pc.x, pc.y + ph, pw * 0.42 + 2.0 * m, 7.0 * m, 0.0, OUTLINE);
    draw_ellipse(pc.x, pc.y + ph, pw * 0.42, 5.5 * m, 0.0, COPPER_DARK);
    draw_line(pc.x - pw * 0.3, pc.y + 10.0 * m, pc.x - pw * 0.26, pc.y + ph - 10.0 * m, 3.0 * m, fade(WHITE, 0.35));
    draw_ellipse(pc.x, pc.y, pw / 2.0 + 2.0 * m, 11.0 * m, 0.0, OUTLINE);
    draw_ellipse(pc.x, pc.y, pw / 2.0, 9.5 * m, 0.0, COPPER_RIM);
}

/// The hero: the night kitchen inside the arch `r`. The cook works behind the counter, with the pot and steam in front. `heat`
/// is the fire (a low ember at 0.25); `t` is the dinner moment.
#[allow(clippy::too_many_arguments)]
fn hearth(jw: &Jewels, k: &Mock, r: Rect, bee: crate::chibi::Art, pot: Option<Pot>, heat: f32, t: Option<f32>, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    let flare = t.map_or(0.0, |t| (1.0 - ((t - 0.9) / 0.5).abs()).max(0.0));
    let flick = 0.85 + 0.1 * (now * 9.0).sin() * (now * 5.3).cos() + 0.05 * (now * 13.0).sin();
    jw.glow(r.center(), r.w * 0.95, fade(FIRE, 0.16));
    // the wall: plum tiles, warmer toward the stove's fire
    let fire_at = vec2(r.center().x, r.bottom() - 60.0 * m);
    place::hero_fill(r, &pts, |p| {
        let warm = (1.0 - p.distance(fire_at) / (r.h * 0.75)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        mix(mix(KITCHEN_TILE_TOP, KITCHEN_TILE_LOW, y), KITCHEN_TILE_WARM, 0.5 * warm * flick * heat.max(0.5))
    });
    // grout, all inside the arch
    let tile = 22.0 * m;
    let inside = |p: Vec2| super::caves::inside(&pts, p, 3.0 * m);
    for j in 0..18 {
        let y = r.y + 60.0 * m + j as f32 * tile;
        for i in 0..14 {
            let p = vec2(r.x + 6.0 * m + i as f32 * tile, y);
            if y > r.bottom() - 4.0 * m || !inside(p) || !inside(p + vec2(tile, 0.0)) {
                continue;
            }
            draw_line(p.x, y, p.x + tile, y, 0.8 * m, fade(GROUT, 0.7));
            if inside(p + vec2(0.0, tile)) && y + tile < r.bottom() {
                draw_line(p.x, y, p.x, y + tile, 0.8 * m, fade(GROUT, 0.7));
            }
        }
    }
    // the window, top left: a night sky and moon behind gold mullions, three herb bundles swaying on a rail
    let shoulder = r.y + r.w * 0.62;
    let w = Rect::new(r.x + 28.0 * m, shoulder - 70.0 * m, 92.0 * m, 86.0 * m);
    let wp = lancet_pts(w);
    place::hero_fill(w, &wp, |_| WINDOW_NIGHT);
    let moon = vec2(w.x + w.w * 0.68, w.y + w.h * 0.42);
    draw_circle(moon.x, moon.y, 9.0 * m, MOON_FACE);
    draw_circle(moon.x + 5.0 * m, moon.y - 3.0 * m, 8.0 * m, WINDOW_NIGHT);
    for i in 0..5 {
        let q = w.point() + vec2(w.w * (0.15 + 0.17 * i as f32), w.h * (0.35 + 0.4 * jewel::hash(410, i)));
        draw_circle(q.x, q.y, 1.0 * m, fade(WHITE, 0.6 + 0.4 * (now * 2.0 + i as f32).sin()));
    }
    outline(&wp, 5.0 * m, WINDOW_RIM);
    for p in wp.windows(2) {
        draw_line(p[0].x, p[0].y, p[1].x, p[1].y, 2.0 * m, BRASS);
    }
    draw_line(w.center().x, w.y + 12.0 * m, w.center().x, w.bottom(), 2.0 * m, BRASS);
    draw_line(w.x, w.center().y + 6.0 * m, w.right(), w.center().y + 6.0 * m, 2.0 * m, BRASS);
    let bar = w.y + 22.0 * m;
    draw_line(w.x - 4.0 * m, bar, w.right() + 4.0 * m, bar, 2.4 * m, SHELF_WOOD);
    for (i, col) in [HERB_SAGE, HERB_LAVENDER, TUFT].into_iter().enumerate() {
        let x = w.x + w.w * (0.2 + 0.3 * i as f32);
        let sway = (now * 0.8 + i as f32).sin() * 1.5 * m;
        draw_line(x, bar, x + sway, bar + 10.0 * m, 1.2 * m, JAR_LID);
        for j in 0..5 {
            let q = vec2(x + sway + (j as f32 - 2.0) * 3.0 * m, bar + 12.0 * m + (j % 2) as f32 * 5.0 * m + j as f32 * 2.0 * m);
            draw_ellipse(q.x, q.y + 6.0 * m, 3.0 * m, 7.0 * m, (j as f32 - 2.0) * 12.0, col);
        }
        draw_line(x + sway - 4.0 * m, bar + 11.0 * m, x + sway + 4.0 * m, bar + 11.0 * m, 1.6 * m, HERB_TIE);
    }
    // a shelf of four jars under the window
    let sy = w.bottom() + 30.0 * m;
    draw_rectangle(r.x + 18.0 * m, sy, 112.0 * m, 6.0 * m, SHELF_WOOD);
    draw_rectangle(r.x + 18.0 * m, sy + 6.0 * m, 112.0 * m, 2.0 * m, WINDOW_RIM);
    for (i, (h, col)) in [(26.0, GLOW_GOLD), (20.0, HEART_PINK), (30.0, PLANT_GLOW), (18.0, FIRE)].into_iter().enumerate() {
        let x = r.x + 30.0 * m + i as f32 * 26.0 * m;
        let jar = Rect::new(x - 9.0 * m, sy - h * m, 18.0 * m, h * m);
        rrect_fill(Rect::new(jar.x - 1.4 * m, jar.y - 1.4 * m, jar.w + 2.8 * m, jar.h + 1.4 * m), 4.0 * m, |_| OUTLINE);
        rrect_fill(jar, 3.5 * m, |u| mix(fade(col, 0.95), fade(col, 0.6), u));
        draw_rectangle(jar.x + 2.0 * m, jar.y - 4.0 * m, jar.w - 4.0 * m, 4.0 * m, JAR_LID);
        draw_line(jar.x + 4.0 * m, jar.y + 4.0 * m, jar.x + 4.0 * m, jar.bottom() - 4.0 * m, 1.6 * m, fade(WHITE, 0.6));
    }
    // the stove: dark iron with a brass rail, two knobs, and the oven window's fire ringed with focus minutes
    let st = Rect::new(r.x + 22.0 * m, r.bottom() - 112.0 * m, r.w - 44.0 * m, 112.0 * m);
    // All three kitchen portraits end at the waist and already carry a utensil.
    // Hide the cut behind the counter, then draw the vessel in front of the cook.
    let pc = pot_at(r, m);
    let rear = pc.y - 7.0 * m;
    let working = pot.is_some_and(|p| !p.ready) && !motion::reduced();
    let cook = Rect::new(pc.x - 20.0 * m, rear - 163.0 * m, 165.0 * m, 170.0 * m);
    chibi::stir(bee, cook, working.then_some(now * 1.6));
    let (a, b) = (vec2(st.x + 8.0 * m, rear), vec2(st.right() - 8.0 * m, rear));
    let (c, d) = (vec2(st.right(), st.y), vec2(st.x, st.y));
    draw_triangle(a, b, c, STOVE_TOP);
    draw_triangle(a, c, d, STOVE_TOP);
    draw_line(a.x, a.y, b.x, b.y, 2.0 * m, BRASS_LO);
    rrect_fill(Rect::new(st.x - 2.0 * m, st.y - 2.0 * m, st.w + 4.0 * m, st.h + 2.0 * m), 10.0 * m, |_| OUTLINE);
    rrect_fill(st, 9.0 * m, |u| mix(STOVE_TOP, STOVE_LOW, u));
    rrect_fill(Rect::new(st.x - 6.0 * m, st.y - 4.0 * m, st.w + 12.0 * m, 12.0 * m), 4.0 * m, |u| mix(BRASS_HI, BRASS_LO, u));
    let oc = vec2(st.center().x, st.y + 62.0 * m);
    let or = 22.0 * m;
    draw_circle(oc.x, oc.y, or + 4.0 * m, BRASS_LO);
    draw_circle(oc.x, oc.y, or, OVEN_DARK);
    jw.glow(oc, (40.0 + 30.0 * flare) * m * flick * heat.max(0.3), fade(FIRE, 0.5 * heat.max(0.2)));
    for (dx, h, col) in [(-8.0, 14.0, FIRE), (6.0, 18.0, FIRE), (0.0, 11.0, BUTTER)] {
        let f = h * m * (flick + 0.3 * flare) * heat;
        draw_triangle(oc + vec2((dx - 6.0) * m, 12.0 * m), oc + vec2((dx + 6.0) * m, 12.0 * m), oc + vec2(dx * m + (now * 7.0 + dx).sin() * 2.0 * m, 12.0 * m - f), col);
    }
    draw_circle_lines(oc.x, oc.y, or, 2.0 * m, BRASS);
    let ring_r = or + 12.0 * m;
    let fill = match (pot, t) {
        (_, Some(t)) if t > 2.9 => 0.0,
        (Some(p), _) => p.fill,
        _ => 0.0,
    };
    for i in 0..24 {
        let p = oc + Vec2::from_angle(-FRAC_PI_2 + i as f32 * TAU / 24.0) * ring_r;
        let on = (i as f32 + 0.5) / 24.0 <= fill;
        if on {
            draw_circle(p.x, p.y, 4.0 * m, fade(GEMS[AMBER_GEM], 0.25));
        }
        draw_circle(p.x, p.y, if on { 2.2 } else { 1.3 } * m, if on { GEMS[AMBER_GEM] } else { DIM_VIOLET });
    }
    if let Some(t) = t.filter(|t| (2.9..3.6).contains(t)) {
        let u = (t - 2.9) / 0.7;
        jewel::sparkle(oc + Vec2::from_angle(-FRAC_PI_2 + u * TAU) * ring_r, 8.0 * m * (1.0 - u * 0.5), 0.0, WHITE);
    }
    for x in [st.x + 30.0 * m, st.right() - 30.0 * m] {
        draw_circle(x, oc.y, 8.0 * m, BRASS);
        draw_circle(x, oc.y, 5.0 * m, SHELF_WOOD);
        draw_line(x, oc.y, x + 4.0 * m, oc.y - 4.0 * m, 1.6 * m, BUTTER);
    }
    // the pot: copper, its soup bubbling; when dinner's ready the lid is on and a heart-shaped puff rises now and then
    let wob = t.map_or(0.0, |t| (1.0 - ((t - 1.1) / 0.5).abs()).max(0.0) * (t * 40.0).sin() * 2.0 * m);
    let pc = pc + vec2(wob, 0.0);
    let (pw, ph) = (108.0 * m, 56.0 * m);
    pot_body(pc, pw, ph, m);
    let lid_on = pot.is_some_and(|p| p.ready);
    let lid_off = t.map_or(0.0, |t| ease((t - 0.4) / 0.35));
    if let Some(p) = pot {
        draw_ellipse(pc.x, pc.y + 1.0 * m, pw / 2.0 - 5.0 * m, 7.0 * m, 0.0, p.soup);
        for i in 0..6 {
            let u = (now * 0.9 + jewel::hash(420, i)) % 1.0;
            let q = pc + vec2((jewel::hash(421, i) - 0.5) * pw * 0.7, 1.0 * m);
            draw_circle_lines(q.x, q.y - u * 3.0 * m, (1.5 + 3.0 * u) * m, 1.0 * m, fade(WHITE, 0.6 * (1.0 - u)));
        }
    }
    for i in 0..5 {
        let u = (now * 0.35 + i as f32 / 5.0).fract();
        let q = pc + vec2((i as f32 - 2.0) * 14.0 * m + (u * 6.0 + i as f32).sin() * 8.0 * m, -10.0 * m - u * 90.0 * m);
        let a = (u * PI).sin() * if pot.is_some() { 0.22 } else { 0.0 };
        if lid_on && i == 2 && t.is_none() {
            super::feed::heart(q, (5.0 + 6.0 * u) * m, fade(WHITE, a * 1.4));
        } else {
            draw_circle(q.x, q.y, (6.0 + 8.0 * u) * m, fade(WHITE, a));
        }
    }
    if lid_on && lid_off < 1.0 {
        // the lid, a copper dome with a star knob; it flips up and away in the dinner moment, inside the arch
        let lc = pc + vec2(lid_off * 70.0 * m, -2.0 * m - lid_off * 60.0 * m);
        let (lw, a, turn) = (pw / 2.0 - 2.0 * m, 1.0 - lid_off, lid_off * 60.0);
        draw_ellipse(lc.x, lc.y, lw + 2.0 * m, 9.0 * m, turn, fade(OUTLINE, a));
        draw_ellipse(lc.x, lc.y, lw, 7.5 * m, turn, fade(LID, a));
        draw_ellipse(lc.x, lc.y - 5.0 * m, lw * 0.8, 10.0 * m, turn, fade(LID_TOP, a));
        draw_poly(lc.x, lc.y - 16.0 * m, 5, 6.0 * m, -90.0 + lid_off * 300.0, fade(GLOW_GOLD, a));
    }
    place::hero_frame(jw, &pts, AMBER_GEM, m, now);
}

/// A burner's pot, small, for its locket: copper, with its soup if something's cooking.
fn mini_pot(c: Vec2, r: f32, soup: Option<Color>, m: f32, now: f32) {
    let b = c + vec2(0.0, r * 0.12);
    let (w, h) = (r, r * 0.5);
    draw_rectangle(b.x - w / 2.0 - 1.5 * m, b.y - 1.5 * m, w + 3.0 * m, h + 3.0 * m, OUTLINE);
    draw_rectangle(b.x - w / 2.0, b.y, w, h, COPPER_SMALL);
    draw_ellipse(b.x, b.y, w / 2.0 + 1.5 * m, r * 0.14, 0.0, OUTLINE);
    draw_ellipse(b.x, b.y, w / 2.0, r * 0.11, 0.0, soup.unwrap_or(POT_EMPTY));
    if soup.is_some() {
        for i in 0..2 {
            let u = (now * 0.5 + i as f32 * 0.5).fract();
            let p = b + vec2((i as f32 - 0.5) * r * 0.4, -r * 0.15 - u * r * 0.5);
            draw_circle(p.x, p.y, (1.5 + 2.0 * u) * m, fade(WHITE, 0.4 * (1.0 - u)));
        }
    }
}

/// The recipe book locket: a plum book with a gold star and a rose bookmark, in an amber gem locket.
pub(super) fn recipe_book(jw: &Jewels, c: Vec2, r: f32, m: f32) {
    Locket::new(c, r, AMBER_GEM).ring(false).draw(jw, &|_| {});
    let r = r * 0.8;
    let b = Rect::new(c.x - r * 0.62, c.y - r * 0.78, r * 1.24, r * 1.5);
    rrect_fill(Rect::new(b.x - 2.0 * m, b.y - 2.0 * m, b.w + 4.0 * m, b.h + 4.0 * m), 6.0 * m, |_| OUTLINE);
    draw_rectangle(b.x + 4.0 * m, b.y + 3.0 * m, b.w - 4.0 * m, b.h - 3.0 * m, PARCHMENT);
    rrect_fill(Rect::new(b.x, b.y, b.w - 5.0 * m, b.h - 3.0 * m), 5.0 * m, |u| mix(BOOK_COVER, BOOK_COVER_DEEP, u));
    draw_line(b.x + 5.0 * m, b.y + 2.0 * m, b.x + 5.0 * m, b.bottom() - 5.0 * m, 1.6 * m, BOOK_SPINE);
    let sc = vec2(b.center().x, b.y + b.h * 0.42);
    draw_poly(sc.x, sc.y, 5, r * 0.26, -90.0, GLOW_GOLD);
    draw_poly(sc.x - r * 0.04, sc.y - r * 0.04, 5, r * 0.1, -90.0, fade(WHITE, 0.6));
    let rb = vec2(b.right() - 14.0 * m, b.bottom() - 3.0 * m);
    draw_triangle(rb, rb + vec2(6.0 * m, 0.0), rb + vec2(3.0 * m, 12.0 * m), GEMS[0]);
}

/// "I made dinner!": the lid flips off, her cloud says it toward her, the dish rises out of the pot in a swirl of
/// steam and sparkles while the pot rattles and the fire flares, then it sails into the pantry leaving curls of steam.
/// The oven ring then empties with a spark running round it (in `hearth`).
#[allow(clippy::too_many_arguments)]
fn dinner_moment(jw: &Jewels, k: &Mock, r: Rect, pantry: Vec2, d: Dish, mix: Picks, t: f32, now: f32) {
    let m = k.m;
    let pc = pot_at(r, m);
    if (0.3..2.6).contains(&t) && ease((t - 0.3) / 0.25) * (1.0 - ease((t - 2.3) / 0.3)) > 0.5 {
        let say = k.r(104.0, 158.0, 124.0, 42.0);
        super::cloud(k, say, &["i made dinner!"], say.y + 18.0 * m, face_at(r, m));
    }
    let rest = pc - vec2(0.0, 70.0 * m);
    let s = pop(t, 0.7, 0.4);
    let su = (t - 0.7) / 0.9;
    if (0.0..1.0).contains(&su) {
        for i in 0..10 {
            let ang = -PI * (0.05 + 0.9 * i as f32 / 9.0);
            let q = pc + Vec2::from_angle(ang) * (30.0 + 60.0 * ease(su)) * m;
            draw_circle(q.x, q.y, (7.0 + 6.0 * su) * m, fade(WHITE, 0.25 * (1.0 - su)));
            if i % 2 == 0 {
                jewel::sparkle(q, 8.0 * m * (1.0 - su), 0.0, fade(BUTTER, 1.0 - su));
            }
        }
    }
    if s <= 0.0 {
        return;
    }
    let f0 = 1.5;
    let fu = ((t - f0) / (DINNER_LAND - f0)).clamp(0.0, 1.0);
    let path = |u: f32| {
        let e = ease(u);
        let ctrl = k.p(330.0, 330.0);
        pc.lerp(rest, ease((t - 0.7) / 0.4)) * (1.0 - e) * (1.0 - e) + ctrl * 2.0 * e * (1.0 - e) + pantry * e * e
    };
    for i in 0..30 {
        let u = i as f32 / 30.0;
        let age = t - (f0 + u * (DINNER_LAND - f0));
        if !(0.0..1.6).contains(&age) {
            continue;
        }
        let a = 1.0 - age / 1.6;
        let q = path(u) + vec2((age * 3.0 + i as f32).sin() * 6.0 * m, -20.0 * m * age);
        draw_circle(q.x, q.y, (4.0 + 6.0 * age) * m, fade(WHITE, 0.2 * a));
        if i % 4 == 0 {
            jewel::sparkle(q, 7.0 * m * a, 0.0, fade(BUTTER, a));
        }
    }
    if t >= DINNER_LAND {
        return;
    }
    let bob = if fu <= 0.0 { (t * 5.0).sin() * 3.0 * m } else { 0.0 };
    let p = path(fu) + vec2(0.0, bob);
    let w = 96.0 * m * s * (1.0 - 0.75 * ease(fu));
    jw.glow(p - vec2(0.0, w * 0.3), w * 1.2, fade(BUTTER, 0.5));
    dish_mix(d, p + vec2(0.0, w * 0.3), w, w * 1.1, 1.0, mix); // a tall dish must not rise into the cloud
    if fu <= 0.0 && s > 0.9 {
        jewel::sparkle(p + vec2(w * 0.5, -w * 0.4), 8.0 * m * (0.6 + 0.4 * (now * 4.0).sin()), 0.0, WHITE);
    }
}

/// Cooking (about 4.6 s): each ingredient arcs from its slot and splashes into the pot, one amber rune flies from the
/// header into the oven and the fire catches, and a new recipe pops out of the "?" (her cloud: "ooh! a new recipe!")
/// and its page flies into the book at `bk`.
#[allow(clippy::too_many_arguments)]
fn cook_moment(jw: &Jewels, k: &Mock, big: Rect, art: [&Plants; 3], picks: Picks, d: Dish, new: bool, t: f32, bk: Vec2, now: f32) {
    let m = k.m;
    let pc = pot_at(big, m);
    let gc = pc - vec2(0.0, 80.0 * m);
    let oven = oven_at(big, m);
    let soup = soup(d);
    for (j, ing) in picks.iter().enumerate() {
        let Some(ing) = *ing else { continue };
        let from = k.p(131.0 + 64.0 * j as f32, 562.0);
        let to = pc - vec2(0.0, 2.0 * m);
        let u = (t - (0.15 + 0.32 * j as f32)) / 0.55;
        if (0.0..1.0).contains(&u) {
            let ctrl = from.lerp(to, 0.5) - vec2(0.0, 150.0 * m);
            let p = from.lerp(ctrl, u).lerp(ctrl.lerp(to, u), u);
            ingredient(art, ing, p, 28.0 * m * (1.0 - 0.35 * u));
            jewel::sparkle(p + vec2(12.0 * m, -10.0 * m), 6.0 * m, now * 90.0, WHITE);
        }
        let s = (t - (0.7 + 0.32 * j as f32)) / 0.45;
        if (0.0..1.0).contains(&s) {
            draw_ellipse_lines(to.x, to.y, (14.0 + 30.0 * s) * m, (4.0 + 6.0 * s) * m, 0.0, 1.6 * m, fade(WHITE, 1.0 - s));
            for n in 0..6 {
                let ang = -PI * (0.15 + 0.7 * n as f32 / 5.0);
                let q = to + Vec2::from_angle(ang) * 26.0 * m * s + vec2(0.0, 30.0 * m * s * s);
                draw_circle(q.x, q.y, 3.0 * m * (1.0 - s), fade(soup, 1.0 - s));
            }
        }
    }
    // one amber rune flies from the header into the oven, trailing sparkles, and the fire catches
    let u = (t - 1.2) / 0.55;
    if (0.0..1.0).contains(&u) {
        let (from, ctrl) = (k.p(326.0, 45.0), k.p(372.0, 260.0));
        let at = |v: f32| from.lerp(ctrl, v).lerp(ctrl.lerp(oven, v), v);
        jw.glow(at(ease(u)), 22.0 * m, fade(LIGHT[AMBER_GEM], 0.5));
        jw.draw(AMBER, at(ease(u)), 11.0 * m, now, 0, Pose::default());
        for i in 1..6 {
            let a = 1.0 - i as f32 / 6.0;
            jewel::sparkle(at((ease(u) - i as f32 * 0.04).max(0.0)), 6.0 * m * a, 0.0, fade(GEMS[AMBER_GEM], a));
        }
    }
    let f = (t - FIRE_AT) / 0.6;
    if (0.0..1.0).contains(&f) {
        jw.glow(oven, (40.0 + 80.0 * f) * m, fade(FIRE, 0.7 * (1.0 - f)));
        sparkle_ring(oven, 30.0, 70.0, f, 12, m);
    }
    if !new {
        return;
    }
    if (2.35..3.7).contains(&t) {
        let say = k.r(96.0, 146.0, 140.0, 56.0);
        super::cloud(k, say, &["ooh! a new", "recipe!"], say.y + 14.0 * m, face_at(big, m));
    }
    // its page, a little cream card, flies into the book
    let u = (t - 3.1) / 0.8;
    if (0.0..1.0).contains(&u) {
        let ctrl = vec2(k.p(372.0, 0.0).x, gc.y + 120.0 * m);
        let p = gc.lerp(ctrl, ease(u)).lerp(ctrl.lerp(bk, ease(u)), ease(u));
        let s = 1.0 - 0.55 * ease(u);
        let pg = Rect::new(p.x - 22.0 * s * m, p.y - 28.0 * s * m, 44.0 * s * m, 56.0 * s * m);
        rrect_fill(Rect::new(pg.x - 1.5 * m, pg.y - 1.5 * m, pg.w + 3.0 * m, pg.h + 3.0 * m), 4.0 * m, |_| OUTLINE);
        rrect_fill(pg, 3.5 * m, |v| mix(PAGE_TOP, PAGE_FOOT, v));
        dish(d, p + vec2(0.0, 14.0 * s * m), 38.0 * s * m, 1.0);
        jewel::sparkle(vec2(pg.right(), pg.y), 8.0 * m, now * 120.0, WHITE);
    }
    let v = (t - PAGE_IN) / 0.7;
    if (0.0..1.0).contains(&v) {
        text(Style::Body.px(16.0 * m).tint(fade(BUTTER, 1.0 - v)), "+1", vec2(bk.x + 34.0 * m, bk.y - (10.0 + 30.0 * v) * m), 0.5);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_dish_draws_two_ingredients_in_one_colour() {
        let _serial = crate::ui::local::serial();
        for d in Dish::NAMED {
            let cs: Vec<[f32; 4]> = d.ingredients().iter().filter_map(|i| match i { Ingredient::Plant(s) => Some(super::crop_colour(*s).into()), _ => None }).collect();
            for (a, x) in cs.iter().enumerate() {
                assert!(!cs[a + 1..].contains(x), "{d:?} draws two plants in one colour");
            }
        }
    }

    use super::*;
    use coven_meta::garden::Species::*;

    #[test]
    fn each_dish_has_its_own_serving() {
        let _serial = crate::ui::local::serial();
        for dish in Dish::ALL {
            assert!(serving_for(dish).is_some(), "{}", dish.name());
        }
    }

    #[test]
    fn the_plaque_and_the_line_under_the_slots_say_what_a_pot_will_do() {
        let _serial = crate::ui::local::serial();
        let mut k = kitchen::Kitchen::default();
        assert_eq!(plaque_text(&k, 1), ("burner 2".into(), "empty \u{b7} nothing cooking".into()));
        k.burners[0] = kitchen::Burner { dish: Some(Dish::PumpkinSoup), done_min: 4, ..Default::default() };
        assert_eq!(plaque_text(&k, 0).1, "6 focused min to cook");
        k.burners[0].done_min = 10;
        assert_eq!(plaque_text(&k, 0), ("pumpkin soup".into(), "dinner's ready!".into()));
        AGAIN.set(Some((1, Dish::PumpkinSoup)));
        assert_eq!(plaque_text(&k, 1).1, "tap the pot to set another");
        AGAIN.set(None);
        let (pumpkin, milk) = (Some(Ingredient::Plant(Pumpkin)), Some(Ingredient::Barn(coven_meta::barn::Animal::Cow)));
        assert_eq!(set_line([None; 3], &[], &[]), "pick 2 or 3 to cook");
        assert_eq!(set_line([milk, None, None], &[], &[]), "pick 2 or 3 to cook");
        assert_eq!(set_line([milk, pumpkin, None], &[], &[]), "a new recipe? \u{b7} 10 focused min");
        assert_eq!(set_line([pumpkin, milk, None], &[Dish::PumpkinSoup], &[]), "pumpkin soup \u{b7} 10 focused min");
        assert_eq!(set_line([pumpkin, milk, milk], &[], &[]), "a confounding concoction \u{b7} 10 focused min", "no mix is a dead end (#866)");
        assert_eq!(set_line([None; 3], &[], &[Dish::PumpkinSoup, Dish::Punch]), "can cook now: pumpkin soup +1");
    }

    #[test]
    fn the_book_hides_recipes_she_has_not_found_or_had_revealed() {
        let _serial = crate::ui::local::serial();
        let mut k = kitchen::Kitchen::default();
        assert!(!book_open(&k, Dish::PumpkinSoup));
        k.revealed.push(Dish::PumpkinSoup);
        k.book.push(Dish::Punch); // an old save's found dish stays open
        assert!(book_open(&k, Dish::PumpkinSoup) && book_open(&k, Dish::Punch));
        assert!(!book_open(&k, Dish::CornChowder));
    }

    #[test]
    fn a_lifted_ingredient_lands_on_the_pot_or_a_slot_and_nowhere_else() {
        let _serial = crate::ui::local::serial();
        let (pot, slots) = (vec2(195.0, 300.0), [vec2(131.0, 562.0), vec2(195.0, 562.0), vec2(259.0, 562.0)]);
        assert!(drop_on(vec2(200.0, 330.0), pot, slots, 1.0));
        assert!(drop_on(vec2(190.0, 570.0), pot, slots, 1.0));
        assert!(!drop_on(vec2(60.0, 650.0), pot, slots, 1.0)); // back on the shelf
        assert!(!drop_on(vec2(195.0, 440.0), pot, slots, 1.0));
        // up lifts, sideways scrolls the shelf, a small move is still a tap
        assert_eq!(super::super::feed::carry_step(vec2(2.0, -30.0), 1.0), Some(true));
        assert_eq!(super::super::feed::carry_step(vec2(30.0, -4.0), 1.0), Some(false));
        assert_eq!(super::super::feed::carry_step(vec2(2.0, -5.0), 1.0), None);
    }

    #[test]
    fn a_drop_fills_the_first_empty_slot() {
        let _serial = crate::ui::local::serial();
        let (corn, milk) = (Ingredient::Plant(Corn), Ingredient::Barn(coven_meta::barn::Animal::Cow));
        let mut sel = [Some(corn), None, None];
        put(&mut sel, milk, 2);
        assert_eq!(sel, [Some(corn), Some(milk), None]);
        SEL.set([None; 3]);
        TRIES.set((0, 0));
    }

    #[test]
    fn the_cook_log_counts_taps_and_wrong_mixes() {
        let _serial = crate::ui::local::serial();
        use coven_meta::barn::Animal::Cow;
        let (pumpkin, milk) = (Ingredient::Plant(Pumpkin), Ingredient::Barn(Cow));
        let t = tried((0, 0), &[pumpkin]); // one ingredient is never wrong
        assert_eq!(t, (1, 0));
        let t = tried(t, &[pumpkin, milk]); // a real recipe
        assert_eq!(t, (2, 0));
        let t = tried(t, &[milk, milk, milk]); // matches nothing
        assert_eq!(t, (3, 1));
        let (egg, cherry) = (Ingredient::Barn(coven_meta::barn::Animal::Hen), Ingredient::Plant(Cherry));
        let p = tried((0, 0), &[egg]);
        let p = tried(p, &[egg, milk]); // no dish, but pancakes can still grow from it
        let p = tried(p, &[egg, milk, cherry]);
        assert_eq!(p, (3, 0));
        assert_eq!(tried((0, 0), &[pumpkin, cherry]), (1, 1)); // no recipe shares them
        TRIES.set(t);
        assert_eq!(TRIES.take(), (3, 1)); // `cook` reads and clears it
        TRIES.set((4, 2));
        reset(&Save::new(), None);
        assert_eq!(TRIES.get(), (0, 0));
        assert_eq!(TRIES.get(), (0, 0));
    }

    #[test]
    fn sweep_pops_trail_the_last_pop_not_the_crossing() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next_pop(5.0, None), 5.0);
        assert!((next_pop(5.0, Some(5.0)) - 5.12).abs() < 1e-9, "a flick spaces out");
        assert_eq!(next_pop(6.0, Some(5.0)), 6.0, "a slow drag pops as it crosses");
    }

    #[test]
    fn a_sweep_only_crosses_ready_lockets_and_collects_each_dinner_once() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let centre = |i: usize| lockets(&k, i);
        let ready = [true, false, true];
        assert_eq!(over_locket(&ready, centre(0), centre, 32.0), Some(0));
        assert_eq!(over_locket(&ready, centre(1), centre, 32.0), None, "a cooking burner isn't crossed");
        assert_eq!(over_locket(&ready, centre(2) + vec2(40.0, 0.0), centre, 32.0), None, "out of reach");
        let mut kit = kitchen::Kitchen::default();
        kit.burners[0] = kitchen::Burner { dish: Some(Dish::PumpkinSoup), done_min: 99, ..Default::default() };
        kit.burners[2] = kitchen::Burner { dish: Some(Dish::Omelette), done_min: 99, ..Default::default() };
        let mut slot = sweep::Sweep::start(centre(0), 74.0, |p| over_locket(&ready, p, centre, 32.0));
        let mut got = vec![];
        let f = sweep::drive(&mut slot, false, centre(2), true, 74.0, |p| over_locket(&ready, p, centre, 32.0), |i| {
            got.push((i, kit.collect(i)));
            true
        });
        assert_eq!(got, [(0, Some(Dish::PumpkinSoup)), (2, Some(Dish::Omelette))]);
        assert_eq!(kit.collect(0), None, "once");
        assert_eq!(f.lifted, None);
    }

    #[test]
    fn it_opens_on_the_first_burner_with_dinner_ready_else_the_last_pick() {
        let _serial = crate::ui::local::serial();
        let mut k = kitchen::Kitchen::default();
        assert_eq!(first_ready(&k, 3, 1), 1);
        k.burners[1] = kitchen::Burner { dish: Some(Dish::PumpkinSoup), done_min: 4, ..Default::default() };
        assert_eq!(first_ready(&k, 3, 2), 2); // cooking, not ready
        k.burners[2] = kitchen::Burner { dish: Some(Dish::PumpkinSoup), done_min: 10, ..Default::default() };
        assert_eq!(first_ready(&k, 3, 0), 2);
        k.burners[1].done_min = 10;
        assert_eq!(first_ready(&k, 3, 0), 1);
        assert_eq!(first_ready(&k, 1, 0), 0); // a ready burner that is not lit does not count
    }

    #[test]
    fn the_pot_does_what_the_plate_does_and_cook_again_is_the_plates_alone() {
        let _serial = crate::ui::local::serial();
        let soup = Dish::PumpkinSoup;
        // ready: both collect
        assert_eq!(act(true, true, None, true), act(true, true, None, false));
        assert_eq!(act(true, true, None, true), Act::Collect);
        // empty: both set a pot
        assert_eq!(act(false, false, None, true), Act::Set);
        assert_eq!(act(false, false, None, false), Act::Set);
        // empty with cook again on offer: the plate cooks it, the pot sets another mix
        assert_eq!(act(false, false, Some(soup), false), Act::Again(soup));
        assert_eq!(act(false, false, Some(soup), true), Act::Set);
        // cooking: nothing, and no plate
        assert_eq!(act(true, false, None, true), Act::Nothing);
        assert_eq!(plate_label(Act::Nothing), None);
        // the plate lights in the mana it spends (#595)
        // a bare pantry sends the set-a-pot plate to the garden (#1276); nothing else changes
        assert!(garden_plate(Act::Set, true) && !garden_plate(Act::Set, false) && !garden_plate(Act::Collect, true));
        assert_eq!([Act::Collect, Act::Again(soup), Act::Set].map(plate_gem), [Gem::SUN, Gem::AMBER, Gem::VIOLET]);
    }

    #[test]
    fn the_garden_plate_shows_until_something_can_cook() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::default();
        assert!(pantry_bare(&save));
        save.barn.pantry[coven_meta::barn::Animal::Hen as usize] = 1;
        assert!(pantry_bare(&save), "one egg is no dish (#1330)");
        save.barn.pantry[coven_meta::barn::Animal::Hen as usize] = 0;
        save.garden.food.push(Pumpkin);
        assert!(!pantry_bare(&save), "one pumpkin roasts (#1330)");
        save.garden.food.push(Pumpkin);
        assert!(!pantry_bare(&save));
    }

    #[test]
    fn the_plate_label_follows_what_was_collected_and_whether_the_pantry_can_pay() {
        let _serial = crate::ui::local::serial();
        let soup = Dish::PumpkinSoup;
        let label = |again: Option<(usize, Dish)>, pick, can: bool| {
            let (_, a) = offer(again, pick, true, |_| can);
            plate_label(act(false, false, a, false)).unwrap()
        };
        assert_eq!(label(None, 0, true), "set a pot");
        assert_eq!(label(Some((0, soup)), 0, true), "cook pumpkin soup again");
        assert_eq!(label(Some((1, soup)), 0, true), "set a pot"); // another burner's
        // can't pay: offered (the plaque still says "tap the pot"), but the plate says "set a pot"
        assert_eq!(offer(Some((0, soup)), 0, true, |_| false), (Some(soup), None));
        assert_eq!(label(Some((0, soup)), 0, false), "set a pot");
        assert_eq!(offer(Some((0, soup)), 0, false, |_| true), (None, None)); // the burner is cooking again
    }

    #[test]
    fn the_cook_plate_is_a_play_plate_only_while_the_amber_is_short() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::default();
        let soup = Dish::PumpkinSoup;
        save.garden.food.push(Pumpkin);
        save.barn.pantry[coven_meta::barn::Animal::Cow as usize] = 1; // MILK
        save.garden.mana[AMBER_GEM] = 0;
        let (label, go) = amber_plate(&save, soup, 1).expect("no amber: the plate points at a level");
        assert_eq!(go, Event::OpenLevel);
        assert!(label.starts_with("the fire needs"), "{label}");
        save.garden.mana[AMBER_GEM] = FIRE_COST;
        assert_eq!(amber_plate(&save, soup, 1), None, "amber enough: the plate cooks");
        save.garden.mana[AMBER_GEM] = 0;
        save.garden.food.clear();
        assert_eq!(amber_plate(&save, soup, 1), None, "an ingredient short is the Garden's job, not a level's");
        save.garden.food.push(Pumpkin);
        for b in save.kitchen.burners.iter_mut() {
            b.dish = Some(soup);
        }
        assert_eq!(amber_plate(&save, soup, 1), None, "every burner busy: why_not_cook's burner line, not a level");
    }
}
