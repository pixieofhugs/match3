//! Every `SIGILS_*` desktop-testing knob, in one place (#1105). Nothing else reads the environment for them (`tests/env_only_in_dev.rs`).
//! They are parsed once, and only on a test run (a numeric `SIGILS_BANK`, whose save is memory-only); otherwise `Dev::default()`
//! has every knob unset, so a stray variable can never change what a real save shows. Each value is the raw string; the code
//! that uses a knob parses it. A screen's own doc comment says more about the knobs it uses; this is the list.

use std::sync::OnceLock;

macro_rules! knobs {
    ($($(#[$doc:meta])* $f:ident = $env:literal,)*) => {
        #[derive(Default)]
        pub struct Dev {
            /// `SIGILS_BANK=n`: a memory-only save with exactly n moves, which turns the rest of these on. A path or any
            /// other non-number is not a test run (it falls back to the real save), and a test run is silent (#273).
            pub bank: Option<u32>,
            $($(#[$doc])* pub $f: Option<String>,)*
        }

        impl Dev {
            fn load() -> Dev {
                let bank = std::env::var("SIGILS_BANK").ok().and_then(|v| parse_bank(&v));
                if bank.is_none() {
                    return Dev::default();
                }
                Dev { bank, $($f: std::env::var($env).ok(),)* }
            }
        }
    };
}

knobs! {
    /// `SIGILS_ANSWERED=text` writes that answer on today's journal page.
    answered = "SIGILS_ANSWERED",
    /// `SIGILS_ATTUNE=amber` attunes the focus session in play to that gem colour.
    attune = "SIGILS_ATTUNE",
    /// `SIGILS_AWAY=1` makes this launch a return after 4 days; `seen` skips its reunion.
    away = "SIGILS_AWAY",
    /// `SIGILS_BARN=n` lights every awake animal's lantern and credits n focus minutes; `build|fill|built|arrive|shimmer|shimmer-home` sets the cow stall to that step and opens it; `golden|egg|hatch|shimmer-chick` sets the hen to that golden-egg step; `decor|decor-all` shows the hen's starshine decor tray (60 starshine) or the stall with all four placed.
    barn = "SIGILS_BARN",
    /// `SIGILS_ANIMALS=hen:full,cow:lit,bees:dark` homes those animals (hen, cow, bees, cloud-sheep) in the Barn, each `dark` (the default), `lit` or `full` (lit with a full basket), to shoot its stalls.
    animals = "SIGILS_ANIMALS",
    /// `SIGILS_HERB=n` opens the herbarium on tab n (4 is the barn's page).
    herb = "SIGILS_HERB",
    /// `SIGILS_BLOOM=r` fills the free pots and blooms them all with roll r (0 shimmers).
    bloom = "SIGILS_BLOOM",
    /// `SIGILS_BODY_SWAP=1` loads the Body face from the first handwriting.
    body_swap = "SIGILS_BODY_SWAP",
    /// `SIGILS_BREAK=cue|rest|back` starts a 15+3 session at the break, cast, or run out.
    r#break = "SIGILS_BREAK",
    /// `SIGILS_BTNOFF=1` draws every button plate unavailable.
    btnoff = "SIGILS_BTNOFF",
    /// `SIGILS_CARRY="x,y@t0,t1"` presses the picked bowl at t0 s, drags to mockup point (x, y) and lets go at t1.
    carry = "SIGILS_CARRY",
    /// `SIGILS_CAVES=n` fills every cave nook, wakes the satchel and credits n focus minutes.
    caves = "SIGILS_CAVES",
    /// `SIGILS_CLEARED=a,b,c,..` the gems cleared per colour, with `SIGILS_END`.
    cleared = "SIGILS_CLEARED",
    /// `SIGILS_COLLECT=ms` holds the Barn's collect moment that many ms in.
    collect = "SIGILS_COLLECT",
    /// `SIGILS_NOSPARK=1` (design prototype) hides loose sparkles; stars that mean something stay lit.
    nospark = "SIGILS_NOSPARK",
    /// `SIGILS_DAY=n` moves today n days on, to reach a recall day.
    day = "SIGILS_DAY",
    /// `SIGILS_DEAL=n` is the board seed of a `SIGILS_STEP` run (default 1).
    deal = "SIGILS_DEAL",
    /// `SIGILS_DISHES=1` puts a shortcake x2, a dragonfruit bowl and a punch in the dish store.
    dishes = "SIGILS_DISHES",
    /// `SIGILS_DISH_WISH=kale_salad` wishes for that dish, with 10 minutes grown in each pot.
    dish_wish = "SIGILS_DISH_WISH",
    /// `SIGILS_DRAFT=text` leaves that text as today's unsent journal draft.
    draft = "SIGILS_DRAFT",
    /// `SIGILS_DRAG="x0,y0>x1,y1@t0,t1"` drags a made-up finger; `/` joins several.
    drag = "SIGILS_DRAG",
    /// `SIGILS_EDIT=n` opens the editor on level n.
    edit = "SIGILS_EDIT",
    /// `SIGILS_END=win|lose` opens on the board as the level ends.
    end = "SIGILS_END",
    /// `SIGILS_EXIT_T=s` stops any exit at s seconds in, to shoot a popup mid-fade.
    exit_t = "SIGILS_EXIT_T",
    /// `SIGILS_FEED=n` harvests every bloom and sets the energy to n.
    feed = "SIGILS_FEED",
    /// `SIGILS_FOCUS_MIN=14` starts the default session that many minutes ago.
    focus_min = "SIGILS_FOCUS_MIN",
    /// `SIGILS_FOUND=1` gives the attuned session its find.
    found = "SIGILS_FOUND",
    /// `SIGILS_FRAMES=out.tsv` walks every screen through its real transitions, logs each frame to out, then quits (`tools/perf/guard.sh`).
    frames = "SIGILS_FRAMES",
    /// `SIGILS_FX_T=s` pins the gallery's effects clock at s seconds.
    fx_t = "SIGILS_FX_T",
    /// `SIGILS_GALLERY=1|fx|controls|controls2|icons|spell|runes` opens a preview gallery.
    gallery = "SIGILS_GALLERY",
    /// `SIGILS_GARDEN=n` pays n made-up wins, then pours a plant and a crystal.
    garden = "SIGILS_GARDEN",
    /// `SIGILS_GEMS=n` adds n mana of every colour.
    gems = "SIGILS_GEMS",
    /// `SIGILS_GHOST=out.tsv` taps a grid over the opening screen, resetting after each tap (`tools/ghost`).
    ghost = "SIGILS_GHOST",
    /// `SIGILS_HAND=n` writes her lines in handwriting n.
    hand = "SIGILS_HAND",
    /// `SIGILS_HARVEST=ms` holds the Garden's harvest moment that many ms in.
    harvest = "SIGILS_HARVEST",
    /// `SIGILS_HE=1` makes Bumbleina he/him.
    he = "SIGILS_HE",
    /// `SIGILS_JOURNAL=n` writes n made-up earlier journal pages.
    journal = "SIGILS_JOURNAL",
    /// `SIGILS_KBOOK=1` opens the Kitchen's recipe book.
    kbook = "SIGILS_KBOOK",
    /// `SIGILS_KINDS=n` holds the first n species as seeds and as food.
    kinds = "SIGILS_KINDS",
    /// `SIGILS_KITCHEN=n` stocks the pantry, sets two burners and credits n focus minutes.
    kitchen = "SIGILS_KITCHEN",
    /// `SIGILS_KMIX=milk,pumpkin,corn` (with `SIGILS_KITCHEN`) makes burner 1 the fallback dish of those (a confounding concoction unless most are fruit, veggies or mushrooms).
    kmix = "SIGILS_KMIX",
    /// `SIGILS_KMOMENT=ms` holds the Kitchen's dinner (or cooking) moment that many ms in.
    kmoment = "SIGILS_KMOMENT",
    /// `SIGILS_KSEL=corn,milk` opens setting a pot on the third burner with those picks.
    ksel = "SIGILS_KSEL",
    /// `SIGILS_LADDER=1` starts from `Save::fresh()` so the wake ladder shows from the bottom.
    ladder = "SIGILS_LADDER",
    /// `SIGILS_LEVEL=n` plays level n (with `SIGILS_SCREEN=play`).
    level = "SIGILS_LEVEL",
    /// `SIGILS_LUCK=parcel|one|two|rare|jackpot` previews Feed's parcel gift.
    luck = "SIGILS_LUCK",
    /// `SIGILS_MAGIC=ms` holds the Caves' crystal magic moment that many ms in.
    magic = "SIGILS_MAGIC",
    /// `SIGILS_MELT=ms` holds the Caves' melt into starshine that many ms in (with `SIGILS_CAVES`), over a balance of 340.
    melt = "SIGILS_MELT",
    /// `SIGILS_MINT=n` adds n mint mana.
    mint = "SIGILS_MINT",
    /// `SIGILS_MOTH=n` gives n starshine, for the moth tailor's cart (`SIGILS_SCREEN=moth`; `SIGILS_DAY=3` finds him away).
    moth = "SIGILS_MOTH",
    /// `SIGILS_MOVES=n` leaves n moves on the board.
    moves = "SIGILS_MOVES",
    /// `SIGILS_NO_ACCESS=1` shows the permission cards, which desktop otherwise counts as granted.
    no_access = "SIGILS_NO_ACCESS",
    /// `SIGILS_PAGE_T=s` holds a screen's arrival at s seconds in.
    page_t = "SIGILS_PAGE_T",
    /// `SIGILS_PAUSED=1` marks saving paused, to shoot Main's notice.
    paused = "SIGILS_PAUSED",
    /// `SIGILS_PET=n` pets the Barn's stall or the Garden's plot n (one that exists) 11.8 s in, and freezes its hearts and squash 0.45 s in, for a shot at 12 s (#1250).
    pet = "SIGILS_PET",
    /// `SIGILS_PLANTS=1|2|3|4` previews every plant, crystal, mushroom, or the garden teacups.
    plants = "SIGILS_PLANTS",
    /// `SIGILS_PLANT_T=ms` holds every planting that many ms in.
    plant_t = "SIGILS_PLANT_T",
    /// `SIGILS_POTS=pumpkin,bok_choy` plants those species in the open pots, in order (more names than pots add pots).
    pots = "SIGILS_POTS",
    /// `SIGILS_POUR=n` adds n sky mana.
    pour = "SIGILS_POUR",
    /// `SIGILS_REVEAL=ms` holds the first-harvest recipe reveal that many ms in.
    reveal = "SIGILS_REVEAL",
    /// `SIGILS_ROLE=0|1|2` picks Records' home, levels or focus place.
    role = "SIGILS_ROLE",
    /// `SIGILS_SCREEN=name` opens on that screen (or a first-launch beat by name).
    screen = "SIGILS_SCREEN",
    /// `SIGILS_SEAL=1` starts a full session an hour ago, so its seal waits unbroken.
    seal = "SIGILS_SEAL",
    /// `SIGILS_SEALT=s` pins the last cast s seconds in.
    sealt = "SIGILS_SEALT",
    /// `SIGILS_SEED=bok_choy` is the seed a won level shows.
    seed = "SIGILS_SEED",
    /// `SIGILS_SEEN=1` marks every bloom seen: no unseen-bloom sticker and no "come and see" offer (a species' first bloom keeps its sticker).
    seen = "SIGILS_SEEN",
    /// `SIGILS_SHOT=file.png` (or `a.png@4,b.png@9`) saves a screenshot, then quits.
    shot = "SIGILS_SHOT",
    /// `SIGILS_SHOT_AT=s` is when a lone `SIGILS_SHOT` is taken (default 2.5).
    shot_at = "SIGILS_SHOT_AT",
    /// `SIGILS_STATS=dev` opens on the play stats, as the old text dump.
    stats = "SIGILS_STATS",
    /// `SIGILS_STUDY=n` runs the coop study with n focus minutes done (50 learns it).
    study = "SIGILS_STUDY",
    /// `SIGILS_STUDY_OF=stall|hive|cloudpen` studies another plan than the coop.
    study_of = "SIGILS_STUDY_OF",
    /// `SIGILS_SWISH="i@t"` uses tray item i t seconds in.
    swish = "SIGILS_SWISH",
    /// `SIGILS_TAPS="x,y@t;..."` taps mockup point (x, y) once, t seconds in, in order.
    taps = "SIGILS_TAPS",
    /// `SIGILS_THEY=1` makes Bumbleina they/them.
    they = "SIGILS_THEY",
    /// `SIGILS_TOLD=1` marks the level-ups so far as told.
    told = "SIGILS_TOLD",
    /// `SIGILS_TUTORIAL=off` switches the tutorial off.
    tutorial = "SIGILS_TUTORIAL",
    /// `SIGILS_WANT=bok_choy` makes that her wish.
    want = "SIGILS_WANT",
    /// `SIGILS_WARD=1` has the Ward wake come out.
    ward = "SIGILS_WARD",
    /// `SIGILS_WATER=1` makes the garland water-only, like a new save.
    water = "SIGILS_WATER",
    /// `SIGILS_WINS=n` sets the furthest level won (and opens the satchel items it unlocks).
    wins = "SIGILS_WINS",
    /// `SIGILS_WIN_T=s` pins Win's moment at s seconds.
    win_t = "SIGILS_WIN_T",
    /// `SIGILS_WOKE=moon,garden` sets the wakes that have come out (with `SIGILS_LADDER`).
    woke = "SIGILS_WOKE",
    /// `SIGILS_XP=n` grants n XP.
    xp = "SIGILS_XP",
}

fn parse_bank(v: &str) -> Option<u32> {
    v.parse().ok()
}

/// The knobs, read once. Unset everywhere but a test run.
pub fn dev() -> &'static Dev {
    static DEV: OnceLock<Dev> = OnceLock::new();
    DEV.get_or_init(Dev::load)
}

/// `SIGILS_STEP=secs` runs the clock a fixed step per frame, so two shot runs draw the same frames (#329). Read apart from
/// `dev()` because the unit tests set it with no bank; outside them it still needs a test run.
pub fn step() -> Option<f64> {
    static STEP: OnceLock<Option<f64>> = OnceLock::new();
    *STEP.get_or_init(|| std::env::var("SIGILS_STEP").ok().filter(|_| cfg!(test) || dev().bank.is_some()).and_then(|s| s.parse().ok()))
}

/// Level `n` from the shipped `levels/` folder, for tests.
#[cfg(test)]
pub fn level(n: usize) -> coven_core::Level {
    let path = format!("{}/../levels/{n:04}.txt", env!("CARGO_MANIFEST_DIR"));
    coven_core::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_numeric_sigils_bank_is_a_test_run() {
        let _serial = crate::ui::local::serial();
        assert_eq!(parse_bank("50"), Some(50));
        assert_eq!(parse_bank("/tmp/save"), None);
        assert_eq!(parse_bank(""), None);
    }
}
