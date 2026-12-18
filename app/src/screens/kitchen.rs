//! The Kitchen: swish ingredients from the shelf into a pot, close its lid to cook, and sweep ready dinners into the pantry.
use crate::frame::Kit;
use super::garden::grown;
use super::place::{self, ease, pop, PlaceClock};
use super::*;
use crate::plants::{Plants, Stage};
use crate::store::Store;
use coven_meta::garden::Bud;
use coven_meta::kitchen::{self, Dish, Ingredient, Lack, AMBER, MAX_BURNERS};
use coven_meta::xp::{level_of, Unlock};
use coven_meta::Save;
use super::sweep::{self, over_locket, Sweep};
use std::f32::consts::PI;

const AMBER_GEM: usize = AMBER as usize;
/// The dinner moment's length, and when its dish lands in the pantry.
const DINNER_LEN: f32 = 3.6;
const DINNER_LAND: f32 = 2.25;
/// The cooking moment's length, when the amber lands and the fire catches, and when a new recipe's page reaches the book.
const COOK_LEN: f32 = 4.6;
const FIRE_AT: f32 = 1.75;
const PAGE_IN: f32 = 3.9;
const RECIPES_PER_PAGE: usize = 6;

/// The stove stays on the page while pots are filled, lit or collected.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Burners,
    Book,
}

/// The three slots of a pot being set.
type Picks = [Option<Ingredient>; 3];

/// One shelf ingredient and the path of the finger carrying it.
#[derive(Clone, Copy)]
struct Drag {
    ing: Ingredient,
    from: Vec2,
    at: Vec2,
    lifted: bool,
}

type Serving = (usize, Dish, Picks, f64);
#[derive(Clone, Copy)]
struct Cooking {
    pot: usize,
    picks: Picks,
    dish: Dish,
    new: bool,
}

/// The Kitchen's screen state, owned by main and handed in each frame (#1107).
pub struct KitchenUi {
    drag: Option<Drag>,
    /// The ingredient in flight from its shelf or release point to the pot.
    flight: Option<(Ingredient, Vec2, usize, f64)>,
    lid_press: Option<(usize, Vec2, Vec2)>,
    drafts: [Picks; MAX_BURNERS],
    pick: usize,
    /// A horizontal sweep crosses the pots themselves.
    sweep: Option<Sweep>,
    servings: Vec<Serving>,
    sounds: Vec<(f64, &'static str)>,
    mode: Mode,
    /// Ingredient taps and mixes that matched no recipe since the last cook, for the `cook` log line.
    tries: (u32, u32),
    /// The recipe tapped in the book.
    chosen: Option<Dish>,
    clock: PlaceClock,
    cook: Option<(f64, Cooking)>,
    /// The `seen` this visit to the book draws "new!" from; None until the book opens.
    shown_from: Option<usize>,
}

impl Default for KitchenUi {
    fn default() -> Self {
        Self {
            drag: None,
            flight: None,
            lid_press: None,
            drafts: [[None; 3]; MAX_BURNERS],
            pick: 0,
            sweep: None,
            servings: Vec::new(),
            sounds: Vec::new(),
            mode: Mode::Burners,
            tries: (0, 0),
            chosen: None,
            clock: PlaceClock::new(),
            cook: None,
            shown_from: None,
        }
    }
}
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
const STAGGER: f64 = 0.08;

/// When the next sweep pop starts: now, but never within STAGGER of the one before it (`last`).
fn next_pop(now: f64, last: Option<f64>) -> f64 {
    last.map_or(now, |l| now.max(l + STAGGER))
}

/// The burner to open on (#690): the first with dinner ready among the `lit` ones, else the last pick `last`.
fn first_ready(k: &kitchen::Kitchen, lit: usize, last: usize) -> usize {
    (0..lit).find(|&i| k.ready(i)).unwrap_or(last)
}

impl KitchenUi {
    /// Open on the stove and clear any unfinished preparations from the previous visit.
    pub fn open(&mut self, save: &Save, held: Option<f32>) {
        self.clock.open(held);
        self.reset(save, held);
    }

    fn reset(&mut self, save: &Save, held: Option<f32>) {
        self.tries = (0, 0); // taps from a visit that cooked nothing must not count toward the next dish (#1025)
        self.clock.held = held;
        self.mode = Mode::Burners;
        self.pick = first_ready(&save.kitchen, kitchen::burners(save.progress.level().max(kitchen::wakes())), self.pick);
        self.drafts = [[None; 3]; MAX_BURNERS];
        self.lid_press = None;
        self.drag = None;
        self.sweep = None;
        self.flight = None;
        self.servings.clear();
        self.shown_from = None;
        // a moment left over from leaving mid-way would eat the next tap
        self.cook = None;
        self.sounds.clear();
    }

    /// Desktop testing: holds the moment `t` seconds in, to shoot it.
    pub fn pin_moment(&mut self, t: f32) {
        self.clock.pin(t);
    }

    /// Desktop testing: place draft ingredients in a pot.
    pub fn pin_set(&mut self, i: usize, picks: Picks) {
        self.pick = i;
        self.drafts[i] = picks;
    }

    /// Desktop testing: opens on the recipe book.
    pub fn pin_book(&mut self) {
        self.mode = Mode::Book;
    }
}

fn mix_of(p: Picks) -> Vec<Ingredient> {
    p.iter().flatten().copied().collect()
}

/// A real or pinned cooking moment and how long it has been on screen.
fn cooking(ui: &mut KitchenUi, save: &Save) -> Option<(f32, Cooking)> {
    if let Some(t) = ui.clock.pinned {
        let pot = ui.pick;
        let picks = ui.drafts[pot];
        let dish = Dish::of(&mix_of(picks))?;
        let new = !dish.is_fallback() && !save.kitchen.book.contains(&dish);
        return Some((t, Cooking { pot, picks, dish, new }));
    }
    let (start, cook) = ui.cook?;
    let t = (get_time() - start) as f32;
    if t >= COOK_LEN {
        ui.cook = None;
        return None;
    }
    Some((t, cook))
}

/// Where the cook plate goes for a pot of `mix`: a level when a burner is free and only the amber is short (#1345), else
/// None (cook, or say why: a busy stove is a dinner to collect or a focus, not a level).
fn amber_plate(save: &Save, mix: &[Ingredient], level: u32) -> Option<(String, Event)> {
    let Some(Lack::Amber(n)) = kitchen::Kitchen::lacking_mix(mix, &save.garden, &save.barn) else { return None };
    save.kitchen.free(level).map(|_| (format!("the fire needs {n} {}! play", colour_name(AMBER)), Event::OpenLevel))
}

/// Whether nothing in the larder can cook: under two units, and no held ingredient is a named one-ingredient recipe (#1330).
fn pantry_bare(save: &Save) -> bool {
    larder(save).iter().map(|i| i.held(&save.garden, &save.barn)).sum::<u32>() < 2
        && !Dish::NAMED.iter().any(|d| matches!(d.ingredients(), [i] if i.held(&save.garden, &save.barn) > 0))
}

/// The `cook` log counters after an ingredient tap left `mix` in the pot: one more tap, and one more wrong mix when 2+
/// went in and no dish can still grow from them (a 3-dish passes through a 2-mix that is no dish, which is not a guess).
fn tried((taps, wrong): (u32, u32), mix: &[Ingredient]) -> (u32, u32) {
    let count = |s: &[Ingredient], x| s.iter().filter(|&&y| y == x).count();
    let grows = Dish::ALL.iter().any(|d| mix.iter().all(|&x| count(mix, x) <= count(d.ingredients(), x)));
    (taps + 1, wrong + (mix.len() > 1 && !grows) as u32)
}

/// Cooking time for a matching recipe on the stove or in the book.
fn when(d: Dish) -> String {
    if d.minutes() == 0 { "ready now".into() } else { format!("{} focused min", d.minutes()) }
}

/// What a recipe still needs, as the book says it.
fn needs(l: Lack) -> String {
    match l {
        Lack::Ingredient(i) => format!("needs 1 {}", i.name()),
        Lack::Amber(n) => needs_mana(n, AMBER),
    }
}

/// Why `d`, from a pot of `mix`, can't be set at `level`, in her words.
fn why_not_cook(save: &Save, d: Dish, mix: &[Ingredient], level: u32) -> String {
    if save.kitchen.free(level).is_none() {
        if (0..kitchen::burners(level)).any(|i| save.kitchen.ready(i)) {
            return "collect a dinner to free a burner \u{2728}".into();
        }
        let soonest = (0..kitchen::burners(level)).filter_map(|i| save.kitchen.left(i)).min().unwrap_or(0);
        return if soonest <= super::focus_setup::last_length(save) { "every burner's cooking! one more focus frees one \u{2728}".into() } else { format!("every burner's cooking! {soonest} more focused minutes frees one \u{2728}") };
    }
    if let Some(i) = mix.iter().find(|i| i.held(&save.garden, &save.barn) == 0) {
        return format!("we need {} for {}! the garden and the barn grow more \u{2728}", i.name(), d.name());
    }
    format!("the fire {}", needs_mana(kitchen::fire_cost(mix.len()), AMBER))
}

/// The ingredients the pantry holds that some recipe uses, and any in the slots: plants first, then the Barn's goods.
fn larder(save: &Save) -> Vec<Ingredient> {
    let mut v: Vec<Ingredient> = vec![];
    for &i in Dish::ALL.iter().flat_map(|d| d.ingredients()) {
        if !v.contains(&i) && i.held(&save.garden, &save.barn) > 0 {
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
fn cook(ui: &mut KitchenUi, save: &mut Save, store: &Store, i: usize, d: Dish, level: u32, via: &str) {
    // a fallback is whatever is in the pot; a named dish is its recipe (also for "again" and the book)
    let mix: Vec<Ingredient> = if d.is_fallback() { mix_of(ui.drafts[i]) } else { d.ingredients().to_vec() };
    match save.kitchen.set_mix(i, d, &mix, &mut save.garden, &mut save.barn, level) {
        Some(new) => {
            store.write(save);
            let (taps, wrong) = std::mem::take(&mut ui.tries);
            crate::log::log("cook", &format!("taps={taps} wrong_mixes={wrong} via={via}"));
            ui.drafts[i] = [None; 3];
            ui.sounds.push((get_time() + f64::from(FIRE_AT), sfx::POUR_MANA));
            let picks = std::array::from_fn(|j| mix.get(j).copied());
            ui.pick = i;
            ui.mode = Mode::Burners;
            ui.cook = Some((get_time(), Cooking { pot: i, picks, dish: d, new }));
        }
        None => why_not(&why_not_cook(save, d, &mix, level)),
    }
}

pub fn draw(kit: &Kit, ui: &mut KitchenUi, save: &mut Save, now: u64) -> Option<Event> {
    let Kit { store, jw, .. } = *kit;
    let k = Mock::new();
    let e = ui.clock.elapsed();
    // a desktop launch straight in below the Kitchen's level still shows its burners
    let level = save.progress.level().max(kitchen::wakes());
    ui.pick = ui.pick.min(kitchen::burners(level) - 1);
    match ui.mode {
        Mode::Burners => stove(ui, kit, save, &k, level, e, now),
        Mode::Book => book(ui, save, store, jw, &k, level, e),
    }
}

/// Her line when an amber-attuned focus's perfect dish lands (#449).
fn reveal_perfect(save: &Save, perfect: bool) {
    if let Some(line) = save.luck.reveal(coven_meta::garden::AMBER, perfect, "a perfect dish") {
        speak(&line, pointer());
    }
}

const POT_PITCH: f32 = 93.0;

fn rim(k: &Mock, i: usize) -> Vec2 {
    k.p(102.0 + POT_PITCH * i as f32, 395.0)
}

/// Centre of the body below the pot rim, where a collecting finger lands.
fn pot_centre(k: &Mock, i: usize) -> Vec2 {
    rim(k, i) + vec2(0.0, 10.0 * k.m)
}

/// The ready pot under a collecting finger.
fn ready_pot(k: &Mock, ready: &[bool], pos: Vec2) -> Option<usize> {
    over_locket(ready, pos, |i| pot_centre(k, i), 40.0 * k.m)
}

fn open_pot(save: &Save, level: u32, pots: &[Picks; MAX_BURNERS]) -> Option<usize> {
    let free = (0..kitchen::burners(level)).filter(|&i| save.kitchen.burners[i].dish.is_none() && pots[i].contains(&None));
    free.clone().find(|&i| pots[i].iter().any(Option::is_some)).or_else(|| free.into_iter().next())
}

fn available(save: &Save, pots: &[Picks; MAX_BURNERS], ing: Ingredient, except: Option<usize>) -> u32 {
    let reserved =
        pots.iter().enumerate().filter(|(i, _)| Some(*i) != except).flat_map(|(_, pot)| pot).filter(|&&x| x == Some(ing)).count()
            as u32;
    ing.held(&save.garden, &save.barn).saturating_sub(reserved)
}

/// A recipe from the book may reuse this pot's ingredients, never another pot's.
fn has_ingredients(save: &Save, pots: &[Picks; MAX_BURNERS], pot: usize, dish: Dish) -> bool {
    dish.ingredients().iter().all(|&ing| {
        let need = dish.ingredients().iter().filter(|&&x| x == ing).count() as u32;
        available(save, pots, ing, Some(pot)) >= need
    })
}

fn flames(done: u32, needed: u32) -> usize {
    if needed == 0 {
        12
    } else {
        (12.0 * done.min(needed) as f32 / needed as f32).round() as usize
    }
}

fn add_ingredient(ui: &mut KitchenUi, save: &Save, level: u32, ing: Ingredient, from: Vec2, target: Option<usize>) {
    let mut pots = ui.drafts;
    if available(save, &pots, ing, None) == 0 {
        why_not("that one's already in a pot");
        return;
    }
    let Some(i) = target.or_else(|| open_pot(save, level, &pots)) else {
        why_not("every pot is full");
        return;
    };
    if i >= kitchen::burners(level) || save.kitchen.burners[i].dish.is_some() {
        why_not("this burner isn't free");
        return;
    }
    if let Some(slot) = pots[i].iter_mut().find(|x| x.is_none()) {
        *slot = Some(ing);
        ui.tries = tried(ui.tries, &mix_of(pots[i]));
        ui.drafts = pots;
        ui.pick = i;
        ui.flight = Some((ing, from, i, get_time()));
    } else {
        why_not("this pot is full");
    }
}

fn collect(ui: &mut KitchenUi, save: &mut Save, store: &Store, i: usize) {
    let mix = save.kitchen.burners[i].mix;
    if let Some((dish, perfect)) = save.collect_dish(i) {
        reveal_perfect(save, perfect);
        let last = ui.servings.last().map(|s| s.3);
        let at = next_pop(get_time(), last);
        ui.sounds.push((at, if last.is_none() { "pop-1" } else { "pop-2" }));
        ui.servings.push((i, dish, mix, at));
        crate::platform::buzz(save.sounds[2], crate::platform::Buzz::Pick);
        store.write(save);
    }
}

fn pantry_shelf(ui: &mut KitchenUi, jw: &Jewels, k: &Mock, art: [&Plants; 3], save: &Save, level: u32) {
    let (m, now) = (k.m, get_time() as f32);
    let held = larder(save);
    let area = k.r(9.0, 597.0, 240.0, 65.0);
    let shelf = parts::shelf(5, area, held.len(), 48.0 * m, 0);
    rrect_fill(k.r(9.0, 649.0, 240.0, 7.0), 3.0 * m, |u| mix(BRASS_HI, SHELF_WOOD, u));
    let (press, down, pos, synthetic) = super::feed::hand(k);
    let mut drag = ui.drag;
    let pots = ui.drafts;
    shelf.clip();
    for (n, &ing) in held.iter().enumerate().filter(|(n, _)| shelf.shown(*n)) {
        let c = vec2(shelf.x(n), k.p(0.0, 629.0).y);
        let count = available(save, &pots, ing, None);
        ingredient(art, ing, c, 44.0 * m);
        let badge = c + vec2(14.0, 13.0) * m;
        draw_circle(badge.x, badge.y, 8.0 * m, NIGHT_FACE);
        text(Style::Small.px(12.0 * m).tint(SILVER), &count.to_string(), badge + vec2(0.0, 4.0 * m), 0.5);
        if save.dish_want.is_some_and(|d| d.ingredients().contains(&ing))
            || matches!(ing, Ingredient::Plant(s) if Some(s) == save.want)
        {
            super::feed::heart(c - vec2(14.0, 18.0) * m, 8.0 * m, HEART_PINK);
        }
        if press && drag.is_none() && count > 0 && (shelf.index_at(pos) == Some(n) || synthetic && n == 0) {
            drag = Some(Drag { ing, from: if synthetic { c } else { pos }, at: pos, lifted: false });
        }
        if shelf.tapped(round_hit(c, 23.0 * m)) && !drag.is_some_and(|d| d.lifted) {
            add_ingredient(ui, save, level, ing, c, None);
        }
    }
    shelf.unclip();
    if held.is_empty() {
        control::asleep(true, || control::Tag::new(k.p(128.0, 588.0), "the pantry's bare", false).draw(jw));
    }
    shelf.dots(jw, area.center().x, k.p(0.0, 678.0).y, m, now);
    if let Some(mut d) = drag {
        if down {
            d.at = pos;
            // A sideways swipe pages the shelf. Keep its original ingredient until release so
            // a diagonal drag that leaves the shelf can still reach the pot at the far end.
            let delta = pos - d.from;
            if !d.lifted && (super::feed::carry_step(delta, m) == Some(true) || pos.y < area.y && delta.y < -24.0 * m) {
                d.lifted = true;
                parts::shelf_cancel();
            }
            if d.lifted {
                ingredient(art, d.ing, pos - vec2(0.0, 20.0 * m), 46.0 * m);
            }
            drag = Some(d);
        } else {
            if d.lifted && d.at.y < d.from.y - 14.0 * m {
                let target = (0..MAX_BURNERS).find(|&i| round_hit(rim(k, i), 42.0 * m).contains(d.at));
                add_ingredient(ui, save, level, d.ing, d.at, target);
            }
            drag = None;
        }
    }
    ui.drag = drag;
}

/// Circle prop `i` (`barn::prop`) `w` wide, centred on `x` with its bottom edge at `bottom`.
fn prop(i: usize, x: f32, bottom: f32, w: f32) {
    let t = super::barn::prop(i);
    let h = w * t.height() / t.width();
    draw_texture_ex(&t, x - w / 2.0, bottom - h, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
}

fn range(k: &Mock, lit: usize, working: bool) {
    let m = k.m;
    rrect_fill(k.r(60.0, 434.0, 270.0, 92.0), 7.0 * m, |u| mix(STOVE_TOP, STOVE_LOW, u));
    rrect_fill(k.r(57.0, 429.0, 276.0, 10.0), 4.0 * m, |u| mix(BRASS_HI, SHELF_WOOD, u));
    for i in 0..MAX_BURNERS {
        let c = vec2(rim(k, i).x, k.p(0.0, 457.0).y);
        draw_circle(c.x, c.y, 6.0 * m, if i < lit { BRASS } else { DIM_VIOLET });
        draw_line(c.x, c.y, c.x + 2.0 * m, c.y - 4.0 * m, 1.5 * m, OVEN_DARK);
    }
    prop(super::barn::prop::STOVE, k.p(195.0, 0.0).x, k.p(0.0, 517.0).y, 84.0 * m); // under the burners: the oven front
    let heat = if working { FIRE } else { DIM_VIOLET };
    for j in 0..14 {
        let arch = |n: usize| {
            let t = n as f32 / 14.0;
            k.p(137.0 + 116.0 * t, 506.0 - 12.0 * (t * PI).sin())
        };
        let (p, q) = (arch(j), arch(j + 1));
        draw_line(p.x, p.y, q.x, q.y, 2.0 * m, fade(heat, 0.8));
    }
}

fn burner(kit: &Kit, k: &Mock, i: usize, save: &Save, lit: usize, picks: Picks, lid_t: Option<f32>) {
    let Kit { jw, art, .. } = *kit;
    let (m, now) = (k.m, get_time() as f32);
    let pc = rim(k, i);
    let foot = pc + vec2(0.0, 36.0 * m);
    if i >= lit {
        for j in 0..12 {
            let a = j as f32 * TAU / 12.0;
            let at = |v: f32| foot + vec2(v.cos() * 34.0, v.sin() * 6.0) * m;
            let (p, q) = (at(a), at(a + TAU / 22.0));
            draw_line(p.x, p.y, q.x, q.y, 1.5 * m, LABEL);
        }
        icon::draw(Icon::Moon(icon::Phase::CRESCENT), pc, 24.0 * m, LABEL);
        if let Some(lv) = level_of(Unlock::Burner) {
            text(Style::Caption.px(13.0 * m).tint(LABEL), &format!("level {lv}"), pc - vec2(0.0, 22.0 * m), 0.5);
        }
        return;
    }
    let b = save.kitchen.burners[i];
    let ready = save.kitchen.ready(i);
    let count = b.dish.map_or(0, |d| flames(b.done_min, d.minutes()));
    if ready {
        jw.glow(pc, 57.0 * m, fade(BUTTER, 0.45 + 0.1 * (now * 2.0).cos()));
    }
    flame_ring(pc, m, |j| {
        let lit = j < count || j == 0 && lid_t.is_some_and(|t| (FIRE_AT..FIRE_AT + 0.6).contains(&t));
        (if !lit { DIM_VIOLET } else if ready { BUTTER } else { FIRE }, 1.0)
    });
    // bubbling while a dish cooks, else resting with the lid on; both share a width and a bottom, so nothing shifts
    let bubbling = b.dish.is_some() && !ready;
    prop(super::barn::prop::POT + bubbling as usize, pc.x, pc.y + 31.0 * m, 80.0 * m);
    for (j, ing) in picks.into_iter().flatten().enumerate() {
        ingredient(art, ing, pc + vec2(-18.0 + 18.0 * j as f32, -6.0 + (now * 1.7 + j as f32).sin() * 1.2) * m, 24.0 * m);
    }
    let mix = mix_of(picks);
    if let Some(d) = b.dish.filter(|_| ready).or_else(|| Dish::of(&mix)) {
        let at = pc - vec2(0.0, if ready { 16.0 } else { 63.0 }) * m;
        if !motion::reduced() {
            for j in 0..3 {
                let u = (now * 0.55 + j as f32 / 3.0).fract();
                let steam = pc + vec2((j as f32 - 1.0) * 10.0 + (u * TAU).sin() * 4.0, -12.0 - 48.0 * u) * m;
                jw.glow(steam, (4.0 + 8.0 * u) * m, fade(WHITE, 0.24 * (u * PI).sin()));
            }
        }
        if ready || save.kitchen.book.contains(&d) || d.is_fallback() {
            dish_mix(d, at, 49.0 * m, 51.0 * m, if ready { 1.0 } else { 0.55 }, if ready { b.mix } else { picks });
        } else {
            for j in 0..10 {
                draw_arc(at.x, at.y - 10.0 * m, 5, 14.0 * m, j as f32 * 36.0, 1.0 * m, 18.0, BUTTER);
            }
            text(Style::Body.px(20.0 * m).tint(BUTTER), "?", at - vec2(0.0, 3.0 * m), 0.5);
        }
    }
    if ready {
        jewel::sparkle(pc + vec2(24.0, -48.0) * m, 6.0 * m, 0.0, BUTTER);
    }
}

fn burner_gestures(
    ui: &mut KitchenUi,
    save: &mut Save,
    store: &Store,
    jw: &Jewels,
    k: &Mock,
    e: f32,
    level: u32,
) -> Option<Event> {
    let pots = ui.drafts;
    let m = k.m;
    let lit = kitchen::burners(level);
    let ready: Vec<bool> = (0..lit).map(|i| save.kitchen.ready(i)).collect();
    let over = |pos| ready_pot(k, &ready, pos);
    let pos = pointer();
    let down = sweep::finger_down();
    let press = crate::pressed() && ui.drag.is_none();
    if press && !down {
        if let Some(i) = over(pos) {
            control::claim_press();
            collect(ui, save, store, i);
            return None;
        }
    }
    let mut sweep = ui.sweep.take();
    let f = sweep::drive(&mut sweep, press, pos, down, POT_PITCH * m, over, |i| {
        collect(ui, save, store, i);
        true
    });
    if f.lifted == Some(false) {
        if let Some(i) = over(pos) {
            collect(ui, save, store, i);
        }
    } else if f.lifted == Some(true) && !save.swiped {
        save.swiped = true;
        store.write(save);
    }
    ui.sweep = sweep;
    if !save.swiped && !f.active && ready.iter().filter(|&&r| r).count() >= 2 {
        let spots: Vec<_> = (0..lit).filter(|&i| ready[i]).map(|i| pot_centre(k, i)).collect();
        place::ghost(jw, &spots, e, m, get_time() as f32);
    }
    if let Some(i) = (lit..MAX_BURNERS).find(|&i| press && round_hit(rim(k, i), 32.0 * m).contains(pos)) {
        if let Some(lv) = level_of(Unlock::Burner) {
            why_not(&format!("burner {} lights at level {lv}", i + 1));
        }
    }
    for (i, picks) in pots.iter().enumerate().take(lit) {
        if picks.iter().all(Option::is_none) {
            continue;
        }
        let pc = rim(k, i);
        if press && round_hit(pc - vec2(0.0, 46.0 * m), 26.0 * m).contains(pos) {
            control::claim_press();
            ui.lid_press = Some((i, pos, pos));
        } else if press && round_hit(pc, 27.0 * m).contains(pos) {
            control::claim_press();
            if let Some(last) = ui.drafts[i].iter_mut().rfind(|s| s.is_some()) {
                *last = None;
            }
            ui.pick = i;
        }
    }
    if down {
        if let Some((i, start, _)) = ui.lid_press {
            ui.lid_press = Some((i, start, pos));
        }
    } else if let Some((i, start, last)) = ui.lid_press.take() {
        let delta = last - start;
        if delta.length() < 16.0 * m || delta.y > 0.0 && delta.y > delta.x.abs() {
            let mix = mix_of(ui.drafts[i]);
            if let Some(d) = Dish::of(&mix) {
                if let Some((_, go)) = amber_plate(save, &mix, level) {
                    return Some(go);
                } else {
                    cook(ui, save, store, i, d, level, "lid");
                }
            } else {
                why_not("add another ingredient");
            }
        }
    }
    None
}

/// The kitchen's big plate. "cook" carries `Event::OpenKitchen`: it acts here, it never leaves (#1682).
fn plate(save: &Save, recipe: Option<Dish>, picked: &[Ingredient], level: u32, moving: bool, drafts: &[Picks], at: u64) -> Option<(String, usize, Event)> {
    if let Some(play) = recipe.and_then(|_| amber_plate(save, picked, level)) {
        Some((play.0, Gem::AMBER, play.1))
    } else if save.kitchen.free(level).is_none() && !(0..kitchen::burners(level)).any(|i| save.kitchen.ready(i)) {
        Some(("focus".into(), Gem::SKY, Event::OpenFocus))
    } else if save.kitchen.free(level).is_some() && pantry_bare(save) && recipe.is_none() {
        Some(("to the garden".into(), Gem::MINT, Event::OpenGarden))
    // only onto a clean stove: a stray draft would take the fill (open_pot prefers a part-filled pot); never on a break (#1687)
    } else if let (None, false, true, Some(d), Some(_)) =
        (recipe, moving, drafts.iter().flatten().all(Option::is_none) && !super::house_map::resting(save, at), save.cook_dish(), save.kitchen.free(level))
    {
        Some((format!("cook {}", d.name()), Gem::AMBER, Event::OpenKitchen))
    } else if recipe.is_none() && !moving {
        // the kitchen's own job is done: the next step in the Isle, else back to play (#1633)
        super::house_map::place_plate(save, Event::OpenKitchen, at).map(|(label, ev)| (label, if ev == Event::OpenLevel { Gem::ROSE } else { Gem::MINT }, ev))
    } else {
        None
    }
}

fn stove(ui: &mut KitchenUi, kit: &Kit, save: &mut Save, k: &Mock, level: u32, e: f32, at: u64) -> Option<Event> {
    let Kit { store, jw, bee, art } = *kit;
    let (m, now) = (k.m, get_time() as f32);
    let lit = kitchen::burners(level);
    let mut ev = None;
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    if header(jw, k, "the kitchen", true, Some((AMBER, save.garden.mana[AMBER_GEM]))) {
        ev = Some(Event::Back);
    }
    stage::part(1, k.r(8.0, 84.0, 374.0, 506.0));
    let big = k.r(52.0, 100.0, 286.0, 430.0);
    kitchen_wall(jw, k, big, now);
    let working = save.kitchen.burners.iter().any(|b| b.dish.is_some());
    chibi::stir(bee, k.r(158.0, 157.0, 151.0, 153.0), (working && !motion::reduced()).then_some(now * 1.6));
    rrect_fill(k.r(67.0, 304.0, 256.0, 9.0), 4.0 * m, |u| mix(SHELF_WOOD, WINDOW_RIM, u));
    range(k, lit, working);
    let pots = ui.drafts;
    let moving = cooking(ui, save);
    let selected = ui.pick;
    for (i, &picks) in pots.iter().enumerate() {
        burner(kit, k, i, save, lit, picks, moving.filter(|(_, cook)| cook.pot == i).map(|a| a.0));
    }
    ev = burner_gestures(ui, save, store, jw, k, e, level).or(ev);
    let drafts = ui.drafts;
    let picked = mix_of(drafts[ui.pick]);
    let recipe = Dish::of(&picked);
    if let Some(d) = recipe {
        let line = if !d.is_fallback() && !save.kitchen.book.contains(&d) {
            "? ? ? · something new".into()
        } else {
            format!("{} · {}", d.name(), when(d))
        };
        text(Style::Label.px(14.0 * m).tint(LABEL), &line, k.p(195.0, 558.0), 0.5);
    }
    stage::part(2, k.r(4.0, 588.0, 382.0, 113.0));
    pantry_shelf(ui, jw, k, art, save, level);
    let bk = k.p(281.0, 629.0);
    recipe_book(jw, bk, 22.0 * m, m);
    place::caption(bk, 22.0 * m, "recipes", false, 1.0, m);
    if tapped(round_hit(bk, 25.0 * m)) {
        ui.mode = Mode::Book;
        ui.chosen = None;
        ui.shown_from = None;
    }
    let pantry = k.p(351.0, 629.0);
    ui.servings.retain(|s| get_time() - s.3 < f64::from(DINNER_LEN));
    let mut servings = ui.servings.clone();
    if let Some(t) = ui.clock.pinned.filter(|_| moving.is_none()) {
        let b = save.kitchen.burners[selected];
        if let Some(d) = b.dish {
            servings.push((selected, d, b.mix, get_time() - t as f64));
        }
    }
    let lands: Vec<_> = servings.iter().map(|s| ((get_time() - s.3) as f32 - DINNER_LAND, true)).collect();
    let face = servings.last().map(|s| s.1).or(save.kitchen.book.last().copied()).unwrap_or(Dish::PumpkinSoup);
    let count = save.kitchen.dishes.iter().sum::<u32>().saturating_sub(lands.iter().filter(|(age, _)| *age < 0.0).count() as u32);
    if coven_meta::wake::woken(save, coven_meta::wake::Wake::Table) && place::pantry_locket(jw, pantry, count, &lands, m, now, &|c, w| {
        dish_fit(face, c + vec2(0.0, w * 0.6), w * 1.9, w * 1.5, 1.0)
    }) {
        ev = Some(Event::OpenFeed);
    }
    stage::part(3, k.r(4.0, 710.0, 382.0, 115.0));
    let plate = plate(save, recipe, &picked, level, moving.is_some(), &drafts, at);
    if let Some((label, gem, event)) = plate {
        if place::plate_w(jw, k, &label, gem, e, 350.0, State::Normal) {
            // the cook plate acts in place: swish the dish's ingredients into the free pot, the lid cooks (#1682)
            match save.cook_dish().filter(|_| event == Event::OpenKitchen) {
                Some(d) => d.ingredients().iter().for_each(|&ing| add_ingredient(ui, save, level, ing, k.p(195.0, 629.0), None)),
                None => ev = Some(event),
            }
        }
    }
    for (i, d, mix, at) in &servings {
        dinner_moment(jw, k, rim(k, *i), pantry, *d, *mix, (get_time() - at) as f32, now);
    }
    if servings.last().is_some_and(|s| get_time() - s.3 > DINNER_LAND as f64) {
        let say = k.r(98.0, 150.0, 125.0, 42.0);
        super::cloud(k, say, &["i made dinner!"], say.y + 18.0 * m, face_at(big, m));
    }
    ui.sounds.retain(|&(at, name)| {
        if at > get_time() {
            true
        } else {
            sfx::play(name);
            false
        }
    });
    if let Some((ing, from, i, start)) = ui.flight {
        let u = ((get_time() - start) / 0.24) as f32;
        if u >= 1.0 {
            ui.flight = None;
        } else {
            let p = from.lerp(rim(k, i), ease(u)) - vec2(0.0, (u * PI).sin() * 28.0 * m);
            ingredient(art, ing, p, 32.0 * m);
        }
    }
    if let Some((t, cook)) = moving {
        cook_moment(kit, k, big, cook, t, bk, now);
    }
    ev
}

/// Swipe the book six recipes at a time. A tap cooks a known dish in the open pot.
fn book(ui: &mut KitchenUi, save: &mut Save, store: &Store, jw: &Jewels, k: &Mock, level: u32, e: f32) -> Option<Event> {
    let (m, now) = (k.m, get_time() as f32);
    stage::part(0, k.r(0.0, 20.0, 390.0, 52.0));
    // saved on opening, as the back gesture leaves without passing the corner button
    let first = ui.shown_from.is_none();
    let seen = save.kitchen.visit_book(ui.shown_from);
    if first {
        store.write(save);
        ui.shown_from = Some(seen);
    }
    if header(jw, k, "recipes", true, None) {
        ui.shown_from = None;
        ui.mode = Mode::Burners;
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
    let chosen = ui.chosen;
    // recipes she can cook now come first, the rest keep the book's order
    let pots = ui.drafts;
    let target = open_pot(save, level, &pots);
    let ready: Vec<_> = save.kitchen.cookable(&save.garden, &save.barn).into_iter()
        .filter(|&dish| target.is_some_and(|i| has_ingredients(save, &pots, i, dish))).collect();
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
                ui.chosen = Some(d);
                if let Some(i) = target {
                    if !has_ingredients(save, &pots, i, d) {
                        if let Some(Lack::Ingredient(ing)) = kitchen::Kitchen::lacking(d, &save.garden, &save.barn) {
                            why_not(&needs(Lack::Ingredient(ing)));
                        } else {
                            why_not("check the ingredients in the other pots");
                        }
                    } else if let Some((_, go)) = amber_plate(save, d.ingredients(), level) {
                        shelf.unclip();
                        return Some(go);
                    } else {
                        cook(ui, save, store, i, d, level, "book");
                    }
                } else {
                    why_not("every pot is full");
                }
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
pub(crate) fn dish(d: Dish, c: Vec2, w: f32, a: f32) {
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

/// Centre of the pot rim in hero `r`, the fallback anchor for her face.
fn pot_at(r: Rect, m: f32) -> Vec2 {
    vec2(r.center().x, r.bottom() - 176.0 * m)
}
/// Where her face is over the pot of hero `r`, for her cloud's dots.
fn face_at(r: Rect, m: f32) -> Vec2 {
    super::her_face().unwrap_or(pot_at(r, m) - vec2(0.0, 100.0 * m))
}

/// The ring of 12 flames round the foot of a pot whose rim is at `pc`.
fn flame_ring(pc: Vec2, s: f32, flame: impl Fn(usize) -> (Color, f32)) {
    let foot = pc + vec2(0.0, 36.0 * s);
    for j in 0..12 {
        let a = j as f32 * TAU / 12.0;
        let p = foot + vec2(a.cos() * 31.0, a.sin() * 5.0) * s;
        let (col, h) = flame(j);
        draw_triangle(p + vec2(-2.0, 1.0) * s, p + vec2(2.0, 1.0) * s, p + vec2(0.7, -5.5 * h) * s, col);
    }
}

/// The Kitchen's bubbling pot on its ring of flames, `s` px per Kitchen mock px (Main's cooking pot, #1458).
pub(super) fn cooking_pot(jw: &Jewels, pc: Vec2, s: f32, now: f32) {
    let foot = pc + vec2(0.0, 36.0 * s);
    jw.glow(foot, 40.0 * s, fade(FIRE, 0.3));
    flame_ring(pc, s, |j| (FIRE, 1.0 + 0.25 * (now * 7.0 + j as f32 * 1.9).sin()));
    prop(super::barn::prop::POT + 1, pc.x, pc.y + 31.0 * s, 80.0 * s);
    if !motion::reduced() {
        for j in 0..3 {
            let u = (now * 0.3 + j as f32 / 3.0).fract();
            let at = pc + vec2((j as f32 - 1.0) * 9.0 + (u * TAU).sin() * 5.0, -14.0 - 34.0 * u) * s * 1.6;
            for (r, f) in [(1.0, 0.25), (0.7, 0.25), (0.4, 0.3)] {
                draw_ellipse(at.x, at.y, (6.0 + 9.0 * u) * s * 1.6 * r, (6.0 + 9.0 * u) * s * 1.6 * r, 0.0, fade(WHITE, f * (u * PI).sin()));
            }
        }
    }
}

fn kitchen_wall(jw: &Jewels, k: &Mock, r: Rect, now: f32) {
    let m = k.m;
    let pts = lancet_pts(r);
    jw.glow(r.center(), r.w * 0.95, fade(FIRE, 0.16));
    // the wall: plum tiles, warmer toward the stove's fire
    let fire_at = vec2(r.center().x, r.bottom() - 60.0 * m);
    place::hero_fill(r, &pts, |p| {
        let warm = (1.0 - p.distance(fire_at) / (r.h * 0.75)).clamp(0.0, 1.0);
        let y = ((p.y - r.y) / r.h).clamp(0.0, 1.0);
        mix(mix(KITCHEN_TILE_TOP, KITCHEN_TILE_LOW, y), KITCHEN_TILE_WARM, 0.5 * warm)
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
    let shoulder = r.y + r.w * 0.51;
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
    // the apron on a brass hook, right of the shelf
    let hook = k.p(309.0, 236.0);
    draw_ellipse(hook.x, hook.y, 3.0 * m, 3.0 * m, 0.0, BRASS);
    prop(super::barn::prop::APRON, hook.x, hook.y + 63.0 * m, 40.0 * m);
    place::hero_frame(jw, &pts, AMBER_GEM, m, now);
}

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

/// The collected dish rises from its pot in steam and sparkles, then arcs into the pantry trailing steam.
/// The emptied burner's flame ring goes dark as soon as the dinner is collected.
#[allow(clippy::too_many_arguments)]
fn dinner_moment(jw: &Jewels, k: &Mock, pc: Vec2, pantry: Vec2, d: Dish, mix: Picks, t: f32, now: f32) {
    let m = k.m;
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
fn cook_moment(kit: &Kit, k: &Mock, big: Rect, cook: Cooking, t: f32, bk: Vec2, now: f32) {
    let Kit { jw, art, .. } = *kit;
    let Cooking { pot, picks, dish: d, new } = cook;
    let m = k.m;
    let pc = rim(k, pot);
    let gc = pc - vec2(0.0, 80.0 * m);
    let oven = pc + vec2(0.0, 46.0 * m);
    let soup = soup(d);
    for (j, ing) in picks.iter().enumerate() {
        let Some(ing) = *ing else { continue };
        let from = pc + vec2((j as f32 - 1.0) * 18.0 * m, -12.0 * m);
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
        let mut ui = KitchenUi { tries: t, ..Default::default() };
        assert_eq!(std::mem::take(&mut ui.tries), (3, 1)); // `cook` reads and clears it
        ui.tries = (4, 2);
        ui.reset(&Save::new(), None);
        assert_eq!(ui.tries, (0, 0));
    }

    #[test]
    fn an_open_pot_is_filling_first_then_empty_left_to_right() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        let mut pots = [[None; 3]; MAX_BURNERS];
        let kale = Ingredient::Plant(Kale);
        save.garden.food.extend([Kale, Kale]);
        pots[1][0] = Some(kale);
        assert_eq!(open_pot(&save, 99, &pots), Some(1));
        pots[0][0] = Some(kale);
        assert_eq!(open_pot(&save, 99, &pots), Some(0));
        assert_eq!(available(&save, &pots, kale, None), 0);
        assert_eq!(available(&save, &pots, kale, Some(1)), 1);
        pots[0] = [Some(kale); 3];
        save.kitchen.burners[1].dish = Some(Dish::KaleChips);
        assert_eq!(open_pot(&save, 99, &pots), Some(2));
        assert_eq!(open_pot(&save, kitchen::wakes(), &pots), None);
        save.kitchen.burners[2].dish = Some(Dish::KaleChips);
        assert_eq!(open_pot(&save, 99, &pots), None);
    }

    #[test]
    fn the_book_only_reuses_the_target_pots_own_draft() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::new();
        save.garden.food = vec![Pumpkin];
        save.barn.pantry[coven_meta::barn::Animal::Cow as usize] = 1;
        let mut pots = [[None; 3]; MAX_BURNERS];
        pots[0][0] = Some(Ingredient::Plant(Pumpkin));
        assert!(!has_ingredients(&save, &pots, 1, Dish::PumpkinSoup));
        pots.swap(0, 1);
        assert!(has_ingredients(&save, &pots, 1, Dish::PumpkinSoup));
    }

    #[test]
    fn instant_recipes_show_ready_now_and_cooked_recipes_name_focused_minutes() {
        let _serial = crate::ui::local::serial();
        assert_eq!(when(Dish::KaleChips), "ready now");
        assert_eq!(when(Dish::PumpkinSoup), "10 focused min");
    }

    #[test]
    fn flames_round_paid_minutes_to_twelfths() {
        let _serial = crate::ui::local::serial();
        assert_eq!([0, 1, 2, 5, 10, 30].map(|done| flames(done, 10)), [0, 1, 2, 6, 12, 12]);
        assert_eq!(flames(1, 8), 2);
        assert_eq!(flames(0, 0), 12);
    }

    #[test]
    fn sweep_pops_trail_the_last_pop_not_the_crossing() {
        let _serial = crate::ui::local::serial();
        assert_eq!(next_pop(5.0, None), 5.0);
        assert!((next_pop(5.0, Some(5.0)) - 5.08).abs() < 1e-9, "a flick spaces out");
        assert_eq!(next_pop(6.0, Some(5.0)), 6.0, "a slow drag pops as it crosses");
    }

    #[test]
    fn a_sweep_only_crosses_ready_lockets_and_collects_each_dinner_once() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let centre = |i| rim(&k, i) + vec2(0.0, 10.0);
        let ready = [true, false, true];
        let over = |p| ready_pot(&k, &ready, p);
        assert_eq!(over(centre(0) + vec2(0.0, 39.0)), Some(0), "lower edge of the pot");
        assert_eq!(over(centre(1)), None, "a cooking burner isn't crossed");
        assert_eq!(over(centre(2) + vec2(41.0, 0.0)), None, "out of reach");
        let mut kit = kitchen::Kitchen::default();
        kit.burners[0] = kitchen::Burner { dish: Some(Dish::PumpkinSoup), done_min: 99, ..Default::default() };
        kit.burners[2] = kitchen::Burner { dish: Some(Dish::Omelette), done_min: 99, ..Default::default() };
        let mut slot = sweep::Sweep::start(centre(0), POT_PITCH, over);
        let mut got = vec![];
        let f = sweep::drive(&mut slot, false, centre(2), true, POT_PITCH, over, |i| {
            got.push((i, kit.collect(i)));
            true
        });
        assert_eq!(got, [(0, Some(Dish::PumpkinSoup)), (2, Some(Dish::Omelette))]);
        assert_eq!(kit.collect(0), None, "once");
        assert_eq!(f.lifted, None);
    }

    #[test]
    fn a_tap_that_collects_a_dinner_is_not_a_dead_tap() {
        let _serial = crate::ui::local::serial();
        let k = Mock { o: Vec2::ZERO, m: 1.0 };
        let centre = |i: usize| rim(&k, i);
        let ready = [true, false];
        let tap = |at: Vec2| {
            control::hold_frame(at, true, true, 0.0, 1.0);
            let mut slot = None;
            sweep::drive(&mut slot, true, at, true, 74.0, |p| over_locket(&ready, p, centre, 32.0), |_| true);
            control::hold_frame(at, false, false, 0.1, 1.0);
            control::unclaimed_tap()
        };
        assert_eq!(tap(centre(0)), None, "collecting a ready dinner claims the tap");
        assert_eq!(tap(centre(1)), Some(centre(1)), "a cooking burner's locket does nothing");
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
    fn a_free_pot_and_a_payable_dish_make_the_plate_say_cook_not_feed() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::default();
        save.woke.push(coven_meta::wake::Wake::Table);
        save.met.push(coven_meta::wake::Wake::Table);
        save.garden.food.push(Kale);
        save.garden.mana[AMBER_GEM] = kitchen::fire_cost(1);
        save.garden.energy = 0;
        let (label, _, ev) = plate(&save, None, &[], 1, false, &[], 0).expect("a plate");
        assert!(label.starts_with("cook"), "{label}");
        assert_ne!(ev, Event::OpenFeed);
        // a lone stray draft: the fill would land on top of it in that pot, so no cook plate
        save.garden.food.push(Pumpkin);
        let mut stray = [[None; 3]; MAX_BURNERS];
        stray[0][0] = Some(Ingredient::Plant(Pumpkin));
        assert!(plate(&save, None, &[], 1, false, &stray, 0).is_none_or(|p| !p.0.starts_with("cook")), "a stray draft takes the fill");
    }

    #[test]
    fn on_a_break_the_kitchen_plate_rests_instead_of_cooking() {
        let _serial = crate::ui::local::serial();
        use coven_meta::focus::{Preset, Session};
        let mut save = Save::default();
        save.woke.push(coven_meta::wake::Wake::Table);
        save.met.push(coven_meta::wake::Wake::Table);
        save.garden.food.push(Kale);
        save.garden.mana[AMBER_GEM] = kitchen::fire_cost(1);
        save.focus = Some(Session::start(0, Preset { focus_min: 1, break_min: 1 }));
        let (label, _, ev) = plate(&save, None, &[], 1, false, &[], 90).expect("the rest plate");
        assert!(!label.starts_with("cook"), "{label}");
        assert_eq!(ev, Event::OpenLevel, "a break holds Play (#1687)");
    }

    #[test]
    fn the_cook_plate_is_a_play_plate_only_while_the_amber_is_short() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::default();
        let soup = Dish::PumpkinSoup;
        save.garden.food.push(Pumpkin);
        save.barn.pantry[coven_meta::barn::Animal::Cow as usize] = 1; // MILK
        save.garden.mana[AMBER_GEM] = 0;
        let (label, go) = amber_plate(&save, soup.ingredients(), 1).expect("no amber: the plate points at a level");
        assert_eq!(go, Event::OpenLevel);
        assert!(label.starts_with("the fire needs"), "{label}");
        save.garden.mana[AMBER_GEM] = kitchen::fire_cost(soup.ingredients().len());
        assert_eq!(amber_plate(&save, soup.ingredients(), 1), None, "amber enough: the plate cooks");
        save.garden.mana[AMBER_GEM] = 0;
        save.garden.food.clear();
        assert_eq!(amber_plate(&save, soup.ingredients(), 1), None, "an ingredient short is the Garden's job, not a level's");
        save.garden.food.push(Pumpkin);
        for b in save.kitchen.burners.iter_mut() {
            b.dish = Some(soup);
        }
        assert_eq!(amber_plate(&save, soup.ingredients(), 1), None, "every burner busy: why_not_cook's burner line, not a level");
    }
    #[test]
    fn a_full_stove_names_the_nearest_burners_real_wait() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::fresh();
        let d = *Dish::ALL.iter().find(|d| d.minutes() == coven_meta::kitchen::DISH3_MIN).expect("a 3-ingredient dish");
        for (b, done) in save.kitchen.burners.iter_mut().zip([d.minutes() - 20, d.minutes() - 24]) {
            *b = coven_meta::kitchen::Burner { dish: Some(d), done_min: done, ..Default::default() };
        }
        let level = save.progress.level().max(kitchen::wakes());
        let cap = focus_setup::last_length(&save);
        assert!(cap < 20, "a fresh save's first dial is short");
        assert_eq!(why_not_cook(&save, d, d.ingredients(), level), "every burner's cooking! 20 more focused minutes frees one \u{2728}");
        save.kitchen.burners[0].done_min = d.minutes() - cap;
        assert_eq!(why_not_cook(&save, d, d.ingredients(), level), "every burner's cooking! one more focus frees one \u{2728}");
    }

    #[test]
    fn a_fallback_pot_is_priced_by_its_mix() {
        let _serial = crate::ui::local::serial();
        let mut save = Save::default();
        let mix = [Ingredient::Plant(Pumpkin); 3];
        let d = Dish::of(&mix).expect("three pumpkins cook");
        assert!(d.is_fallback(), "three pumpkins are no recipe");
        save.garden.food.extend([Pumpkin; 3]);
        save.garden.mana[AMBER_GEM] = 2;
        let (label, _) = amber_plate(&save, &mix, 1).expect("2 amber is short for a pot of 3");
        assert!(label.contains("needs 4"), "{label}");
        let why = why_not_cook(&save, d, &mix, 1);
        assert!(why.contains("needs 4"), "{why}");
    }
}
