//! The meta layer: what persists between levels. Pure and deterministic like `core`: no I/O, no clock,
//! no global RNG (time and seeds, once something needs them, are passed in). `serde` lives here, never in `core`.
pub mod barn;
pub mod bloom;
pub mod body_charm;
pub mod bonus;
pub mod caves;
pub mod copy;
pub mod energy;

use serde::{Deserialize, Serialize};

/// Reads a saved array into `[T; N]`, padding a short one with `Default` so a table can grow without breaking old saves. A longer
/// one (from a newer build) is an error, so the file is left alone instead of loading cut short and being overwritten.
pub fn lenient<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de> + Default + Copy, const N: usize>(d: D) -> Result<[T; N], D::Error> {
    let v = Vec::<T>::deserialize(d)?;
    if v.len() > N {
        return Err(serde::de::Error::invalid_length(v.len(), &"at most the table's length"));
    }
    Ok(std::array::from_fn(|i| v.get(i).copied().unwrap_or_default()))
}

/// Like `lenient`, but pads a short array with `true`, for the on-by-default switches.
pub fn lenient_on<'de, D: serde::Deserializer<'de>, const N: usize>(d: D) -> Result<[bool; N], D::Error> {
    let v = Vec::<bool>::deserialize(d)?;
    if v.len() > N {
        return Err(serde::de::Error::invalid_length(v.len(), &"at most the table's length"));
    }
    Ok(std::array::from_fn(|i| v.get(i).copied().unwrap_or(true)))
}

pub mod focus;
pub mod garden;
pub mod journal;
pub mod kitchen;
pub mod level_pay;
pub mod luck;
pub mod mood;
pub mod next;
pub mod par;
pub mod presence;
pub mod readout;
pub mod records;
pub mod research;
pub mod reunion;
pub mod satchel;
pub mod shelf;
pub mod shop;
pub mod starlight;
pub mod task_lines;
pub mod sim;
pub mod today;
pub mod trial;
pub mod tutorial;
pub mod wander;
pub mod weather;
pub mod wake;
pub mod want;
pub mod xp;

/// Bump when the save layout changes in a way old files can't be read as.
pub const SAVE_VERSION: u32 = 1;
/// The player levels the Barn and the Caves woke at before they were studied (#1545): an old save past them keeps them.
pub const OLD_BARN_LEVEL: u32 = 3;
pub const OLD_CAVES_LEVEL: u32 = 4;
/// Paid once, when Bumbleina is first created (`Save::meet`). PRODUCT.md section 6.
pub const STARTER_GIFT: u32 = 60;

/// The saved-up moves: filled by focus, drawn down by every legal swap. No cap.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct MoveBank {
    pub moves: u32,
}

impl MoveBank {
    pub fn is_empty(&self) -> bool {
        self.moves == 0
    }
    /// Spends one move; false (and nothing spent) when the bank is empty.
    pub fn draw(&mut self) -> bool {
        if self.moves == 0 {
            return false;
        }
        self.moves -= 1;
        true
    }
    pub fn credit(&mut self, n: u32) {
        self.moves = self.moves.saturating_add(n);
    }
}

/// The level in progress (#633), kept as what core replays it from: the deal, the power pieces put on it
/// before the first move (cast charms, a combo lesson), and every move since.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Run {
    /// The level's index (0-based) and the deal: seed and palette, as `Game::with_palette` takes them.
    pub level: usize,
    pub seed: u64,
    pub palette: Vec<u8>,
    /// (cell, colour, power as core's `Power` order: Row, Col, Bomb, Star; 4 is a plain gem from a planted lesson shape).
    pub opening: Vec<(u32, u8, u8)>,
    /// The pre-level charms cast onto this board, which a loss or restart hands back.
    pub charms: [bool; 3],
    /// (0 for a swap, else the satchel item's number; its cell; the other cell for a swap or the fairy swap).
    pub moves: Vec<(u8, u32, u32)>,
    /// The break's welcome-back spell (#301): free, so a resume draws nothing from the bank.
    #[serde(default)]
    pub gift: bool,
}

/// The first bell permission offer may be repeated on a later bonus day; accepting either offer ends them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BellOffer {
    First(u64),
    /// The player tapped Allow. Keep her Begin intent if Android recreates the activity in Settings.
    /// `day` (bonus day) lets a launch long after a kill drop it instead of starting a spell with no tap.
    /// `spell`: the pill was lit at Begin, so a kill-rebuilt pick restores her choice (#1683).
    Waiting { minutes: u32, attune: Option<u8>, #[serde(default)] day: u64, #[serde(default)] spell: bool },
    Finished,
}

/// The one save file. `version` is first so it stays at the top of the JSON.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Save {
    pub version: u32,
    pub bank: MoveBank,
    /// The running focus session, if any. Added after v1 shipped: old files lack it and load as `None`, so no version bump.
    #[serde(default)]
    pub focus: Option<focus::Session>,
    /// Bonus state (#6). Defaults for old files, so no version bump.
    #[serde(default)]
    pub rewards: bonus::Rewards,
    /// None until Create has been confirmed; then the game skips Create on launch.
    #[serde(default)]
    pub bumbleina: Option<copy::Bumbleina>,
    /// The starter gift was paid. Files from before this field got it from the old `Save::new`, so a missing field reads as true.
    #[serde(default = "yes")]
    pub gifted: bool,
    /// Between the first Cast and its illustrated introduction to the play loop. Old saves have finished it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub loop_pending: bool,
    /// Pots, seeds and mana (#9). Old files load with three empty pots.
    #[serde(default)]
    pub garden: garden::Garden,
    /// Music, sound effects, vibration switches from Pause and Settings (#59). Old files get the defaults.
    #[serde(default = "switches", deserialize_with = "lenient_on")]
    pub sounds: [bool; 3],
    /// The block-list of distraction apps (#17). Files from before it start with the seed.
    #[serde(default = "wander::seed")]
    pub apps: Vec<wander::App>,
    /// The deep-focus allow-list (#899); empty until she first picks deep, when the phone's defaults fill it.
    #[serde(default)]
    pub allow: Vec<wander::App>,
    /// The last focus mode picked: deep (allow-list) or gentle (block-list). Old saves are gentle.
    #[serde(default)]
    pub deep: bool,
    /// XP and kingdom progress (#12). Old files start at level 1 with no wins.
    #[serde(default)]
    pub progress: xp::Progress,
    /// Played and focused today, and the stretch for the stop nudge (#107).
    #[serde(default)]
    pub today: today::Today,
    /// Answered daily questions, oldest first (#13). Old files start with none.
    #[serde(default)]
    pub journal: Vec<journal::Page>,
    /// The bonus day she said "not today" to the journal's question (#973): Main stops asking until tomorrow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_declined: Option<u64>,
    /// The journal answer being typed (#181), kept in the save so it outlives Android killing the app. Cleared when the page is answered.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub journal_draft: String,
    /// The plant Bumbleina wishes for (#14). Old files get one picked on load.
    #[serde(default)]
    pub want: Option<garden::Species>,
    /// A dish she wishes for instead, once the Kitchen wakes (#866); `want` then holds that dish's first plant. Old files have none.
    #[serde(default)]
    pub dish_want: Option<kitchen::Dish>,
    /// The bonus day the wish was first seen on open (#1488); one unmet past a bonus day rerolls. None counts as today, so old saves wait.
    #[serde(default)]
    pub wish_day: Option<u64>,
    /// The reunion waiting to show and the cloud-bunny's pot (#15). Old files have neither.
    #[serde(default)]
    pub reunion: reunion::Reunion,
    /// Satchel item uses (#68). Old files have none.
    #[serde(default)]
    pub satchel: satchel::Satchel,
    /// Tutorial steps already shown, by id (#230, #297; see `tutorial`). Old files have seen none.
    #[serde(default)]
    pub hints: Vec<String>,
    /// The tutorial switch (#297). On for new and old files alike.
    #[serde(default = "yes")]
    pub tutorial: bool,
    /// Levels whose practice nudge (#883) has shown its aimed move, once each, ever.
    #[serde(default)]
    pub practice_nudged: Vec<u32>,
    /// Reduced motion (#357): pages fade in instead of folding into stars. Off by default; old files load as off.
    #[serde(default)]
    pub calm: bool,
    /// Face-down focus (#620): FocusSetup starts the session when the phone lies face down. Off by default; old files load as off.
    #[serde(default)]
    pub facedown: bool,
    /// The player has swept a finger over ready items in a place (#768): the ghost-finger hint stops for good. Old files load as not yet.
    #[serde(default)]
    pub swiped: bool,
    /// The Barn's animals, their lanterns and baskets, and the goods they made (#438). Old files have an empty barn.
    #[serde(default)]
    pub barn: barn::Barn,
    /// The Caves' nooks of crystals and mushrooms (#439). Old files have empty ones; a mushroom already in a garden pot stays there.
    #[serde(default)]
    pub caves: caves::Caves,
    /// The Kitchen's burners, recipe book and finished dishes (#434). Old files have an empty kitchen.
    #[serde(default)]
    pub kitchen: kitchen::Kitchen,
    /// The attic test tubes and learned blueprints (#577). Old files have an empty study.
    #[serde(default)]
    pub research: research::Research,
    /// The level in progress (#633), so a killed app comes back to its board. Old files have none.
    #[serde(default)]
    pub run: Option<Run>,
    /// When this save was made, in unix ms (#650): the play stats count only events since. Old files have 0, so they keep their whole log.
    #[serde(default)]
    pub created_ms: u64,
    /// The player level the game has told her about (#856): the rows past it are `news`, kept so an app kill
    /// can't lose a level-up. Old files start at their level on #12's old curve, so #855's faster one is news.
    #[serde(default)]
    pub told: u32,
    /// Body charms on her garland and today's taps (#301). Old files start with the four defaults.
    #[serde(default)]
    pub body_charms: body_charm::BodyCharms,
    /// The weather nudge's ask and today's verdict (#1473). Old files start with it off, unasked.
    #[serde(default, skip_serializing_if = "weather::Weather::is_default")]
    pub weather: weather::Weather,
    /// The shared shelf of charms and tasks, the session task and the per-item history (#1302). Old files get the
    /// starters plus the charms they already had (`from_json`).
    #[serde(default)]
    pub shelf: shelf::Shelf,
    /// The record player's stacks (#852). Old files keep each place's rotation from before it.
    #[serde(default)]
    pub records: records::Records,
    /// Base moves per paid focus minute, x10 (#906). `set_day` sets it from the trial; old files pay one a minute.
    #[serde(default = "trial::default_rate")]
    pub pay_rate: u16,
    /// The hidden pay-rate trial (#906). Old files start it on their first launch (`set_day`).
    #[serde(default)]
    pub trial: Option<trial::Trial>,
    /// The bonus day her "how did play feel today?" check-in last showed (#906): once a day. Absent until the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feel_day: Option<u64>,
    /// Which bell prompt she has seen, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bell_offer: Option<BellOffer>,
    /// Wins since she last visited a place (#904): Win's big plate may lead to one after `next::WINS_BEFORE_PLACE`. Old files start at 0.
    #[serde(default)]
    pub wins_since_place: u32,
    /// The new-player ladder (#1131): true only for a real first launch (`Save::fresh`). Old files load false, so every wake counts as done.
    #[serde(default)]
    pub ladder: bool,
    /// Wakes already introduced (`wake::take`).
    #[serde(default)]
    pub woke: Vec<wake::Wake>,
    /// Wakes she has entered (#1615, #1633): a place by its Isle door, the journeys by the Charms page. `next::Step::See` waits
    /// for one that woke and isn't here. A save from before the field has met everything it woke (`from_json`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub met: Vec<wake::Wake>,
    /// Big-button chore steps taken in a row (#1633); a win or a focus spell resets it, and at `next::CHORE_LIMIT` the button plays.
    #[serde(default, skip_serializing_if = "u32_is_zero")]
    pub chores_in_row: u32,
    /// Focus spells and won levels at the last place wake (#1441); the next one waits for a spell or 3 wins past these.
    #[serde(default, skip_serializing_if = "wake::is_origin")]
    pub wake_at: (u32, u32),
    /// The bonus day the moon woke, so the journal wakes on a later day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moon_day: Option<u64>,
    /// Hidden pity for the lucky moments (#447). Old files start fresh.
    #[serde(default)]
    pub luck: luck::Luck,
    /// Starshine (#444), the purchase-only shop currency: never negative, never expires. Old files start at 0.
    #[serde(default)]
    pub starshine: u32,
    /// What she has bought from the moth tailor (#913). Old files start with nothing bought.
    #[serde(default, skip_serializing_if = "shop::Shop::is_empty")]
    pub shop: shop::Shop,
    /// The season's constellation path (#1380). Old files start with it dark.
    #[serde(default, skip_serializing_if = "starlight::Starlight::is_dark")]
    pub starlight: starlight::Starlight,
    /// The opt-in mood check-in (#1472), kept locally. Old files start unasked.
    #[serde(default, skip_serializing_if = "mood::Mood::is_default")]
    pub mood: mood::Mood,
}

/// The record drop's own roll: salted so it is not tied to the seed's (a shared roll reached only some seeds).
pub(crate) fn drop_roll(roll: u64) -> u64 {
    garden::mix(roll ^ 0x5245_434F_5244)
}

fn u32_is_zero(n: &u32) -> bool {
    *n == 0
}

fn yes() -> bool {
    true
}

fn switches() -> [bool; 3] {
    [true, true, true]
}

impl Save {
    /// A level won: the garden pays `purse` (the matched mana plus the finale's clears, #1513) and the kingdom steps on.
    /// Each swap drew its own move, so `moves_left` stays in the bank (#853). Returns the seed and the mana paid.
    pub fn level_won(&mut self, idx: usize, purse: &garden::Purse, roll: u64, moves_left: u32, hard: bool) -> (garden::Species, [u32; 6]) {
        self.level_won_par(idx, purse, roll, hard, par::beaten(idx + 1, moves_left))
    }

    /// `level_won` with par-beaten given: the sims pay the bot's mean left, which is par itself, so they pass false (humans beat it about half the time).
    pub fn level_won_par(&mut self, idx: usize, purse: &garden::Purse, roll: u64, hard: bool, bonus: bool) -> (garden::Species, [u32; 6]) {
        let wish = self.wish_seed();
        let paid = self.garden.win_purse_for(purse, roll, self.progress.level(), self.caves_built(), hard, bonus, wish);
        self.find_record(drop_roll(roll));
        self.progress.won(idx); // one step up the road home
        self.progress.par(bonus);
        self.wins_since_place += 1;
        self.chores_in_row = 0;
        paid
    }

    /// Moves `a`'s basket to the pantry, rolling for a golden egg among it (`Barn::find_golden`); the eggs that went to the pantry.
    pub fn collect_barn(&mut self, a: barn::Animal, today: u64) -> u32 {
        let n = self.barn.collect(a);
        self.barn.find_golden(a, n, today, &mut self.luck, || self.rewards.next())
    }

    /// Hatches the kept golden egg if its minutes are in; true when it did.
    pub fn hatch_egg(&mut self) -> bool {
        self.barn.hatching() && self.barn.hatch(self.rewards.next())
    }

    /// Credits a purchase of `n` starshine (saturating).
    pub fn credit_starshine(&mut self, n: u32) {
        self.starshine = self.starshine.saturating_add(n);
    }
    /// Spends `n` starshine; false (nothing spent) when short.
    pub fn spend_starshine(&mut self, n: u32) -> bool {
        self.starshine.checked_sub(n).map(|left| self.starshine = left).is_some()
    }

    pub fn new() -> Save {
        let mut s = Save { version: SAVE_VERSION, bank: MoveBank { moves: 0 }, focus: None, bumbleina: None, gifted: false, loop_pending: false, rewards: Default::default(), apps: wander::seed(), allow: vec![], deep: false, sounds: switches(), garden: Default::default(), progress: Default::default(), today: Default::default(), journal: vec![], journal_declined: None, journal_draft: String::new(), want: None, dish_want: None, wish_day: None, reunion: Default::default(), satchel: Default::default(), hints: vec![], tutorial: true, practice_nudged: vec![], calm: false, facedown: false, swiped: false, barn: Default::default(), caves: Default::default(), kitchen: Default::default(), research: Default::default(), run: None, body_charms: Default::default(), weather: Default::default(), shelf: Default::default(), told: 0, records: records::Records::start(), pay_rate: trial::DEFAULT_RATE, trial: None, feel_day: None, bell_offer: None, wins_since_place: 0, ladder: false, woke: vec![], met: vec![], chores_in_row: 0, wake_at: (0, 0), moon_day: None, luck: Default::default(), starshine: 0, starlight: Default::default(), mood: Default::default(), shop: shop::Shop { fresh: true, starter_library: true, ..Default::default() }, created_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) };
        s.want = Some(s.next_want(s.rewards.rng));
        s.sync_shelf();
        s
    }
    /// A real first launch (#1131): `new`, walking the wake ladder. `new` stays ladder-free so tests and shots see the whole game.
    pub fn fresh() -> Save {
        let mut s = Save::new();
        (s.ladder, s.body_charms.garland, s.shelf) = (true, body_charm::starter(), Default::default());
        s.met = vec![wake::Wake::Moon]; // the moon has no door; this makes a ladder save always write `met`, so a save without it is an old one (`from_json`)
        s.sync_shelf(); // a fresh shelf, so breathe and the rest of `new`'s garland come back hidden
        s
    }
    /// Saves who she is (first launch's Who, or Create from Settings). A new save's first meet keeps the outfit she
    /// starts in (#913) and wears it: hers from then on, whatever her title becomes.
    pub fn meet(&mut self, mut me: copy::Bumbleina) {
        if self.shop.fresh {
            // a new save wears what it owns, never what a new title would dress her in
            let worn = me.worn.or_else(|| self.bumbleina.as_ref().and_then(|b| b.worn)).unwrap_or_else(|| shop::title_outfit(&me.pronouns));
            (me.worn, me.outfit) = (Some(worn), worn);
            if self.bumbleina.is_none() && !self.shop.outfits.contains(&worn) {
                self.shop.outfits.push(worn);
            }
        }
        self.bumbleina = Some(me);
    }
    /// Pays the starter gift if it never has been (first launch's Cast, #603). True when it paid.
    pub fn starter_gift(&mut self) -> bool {
        let pay = !self.gifted;
        if pay {
            self.bank.credit(STARTER_GIFT);
            self.gifted = true;
        }
        pay
    }
    /// A finished session's seal, still unbroken.
    pub fn roll_due(&self) -> bool {
        self.focus.as_ref().and_then(|s| s.bonus.as_ref()).is_some_and(|b| b.roll_due)
    }
    /// The body charms this session's break list holds (#898): what FocusRun hangs, the break asks about and pays.
    /// A session saved before the list existed takes the last picks.
    /// Ranked at `begin` and hidden for the hour `now` (+ `off`) falls in (#1471).
    pub fn session_charms(&self, now: u64, off: i32) -> Vec<body_charm::BodyCharm> {
        let names = self.focus.as_ref().map_or(&[][..], |s| &s.charms[..]);
        let list = Some(self.body_charms.resolve(names)).filter(|v| !v.is_empty()).unwrap_or_else(|| self.body_charms.picked());
        // #1472: this session's mood lifts its charms to the front (fixed for the session, so taps don't move them)
        // `open` first: lifting truncates to 4, so closed charms must not use up slots (#1575)
        let list = body_charm::open(list, now, off);
        match self.focus.as_ref().and_then(|s| s.mood) {
            Some(face) => mood::lift(list, face),
            None => list,
        }
    }
    /// Puts every charm she has on the shelf (an old save's own, one just made).
    pub fn sync_shelf(&mut self) {
        let fresh = std::mem::take(&mut self.body_charms.fresh);
        self.shelf.absorb(&self.body_charms, &fresh);
        let b = &self.body_charms;
        // before Charms wakes, her items stay off the break list (#1131's one new thing); an old save counts as woken
        let on = wake::woken(self, wake::Wake::Charms);
        let owned = self.shelf.shown().map(|i| i.charm()).filter(|c| on && b.garland.iter().chain(&b.journeys.learned).all(|g| g.name != c.name)).collect();
        self.body_charms.owned = owned; // a learned habit stays off the break list
    }
    /// Renames shelf item `id`, and the charm it is on the garland, the break list and today's taps, so the next tap
    /// lands on it instead of absorbing a fresh item under the old name.
    pub fn rename_item(&mut self, id: u32, name: &str) -> bool {
        let old = self.shelf.item(id).map(|i| i.name.clone());
        let ok = self.shelf.rename(id, name);
        if let (true, Some(old)) = (ok, old) {
            self.body_charms.rename(&old, name.trim());
        }
        ok
    }
    /// Takes journey `j`'s next charm (`BodyCharms::take`) and shows it on the shelf now, since the unhide isn't saved.
    pub fn take_journey(&mut self, j: body_charm::Journey, day: u64, graduate: Option<&str>) -> Option<body_charm::BodyCharm> {
        let c = self.body_charms.take(j, day, graduate);
        self.sync_shelf();
        c
    }
    /// Brings a learned charm back (`BodyCharms::relearn`) and shows it on the shelf now.
    pub fn relearn(&mut self, name: &str) -> bool {
        let ok = self.body_charms.relearn(name);
        self.sync_shelf();
        ok
    }
    /// Deletes her own shelf item `id`, and its charm everywhere, so a reload doesn't bring it back.
    pub fn remove_item(&mut self, id: u32) -> bool {
        let old = self.shelf.item(id).map(|i| i.name.clone());
        let ok = self.shelf.remove(id);
        if let (true, Some(old)) = (ok, old) {
            self.body_charms.forget(&old);
        }
        ok
    }
    /// Logs a tap on charm `c` (#301) and puts one minute of it on its item's history. `paid` false is a tick outside a
    /// focus (the Charms page, #1300): it counts for the day and the journeys but pays no mana.
    /// A charm pays only its first paid tap each 6am-to-6am day (#1498). Returns whether this tap paid.
    pub fn log_charm(&mut self, c: &body_charm::BodyCharm, now: u64, off: i32, paid: bool) -> bool {
        let pays = self.body_charms.log(c, now, off, paid.then_some(&mut self.garden.mana));
        self.sync_shelf();
        self.shelf.record_tick(&c.name, bonus::day(now, off));
        pays
    }
    /// Starts a focus session. The old session's unbroken seal is broken first, so replacing it never loses the roll.
    /// Returns the seal's paid moves and sigil mana, if there was one to break.
    pub fn begin(&mut self, now: u64, p: focus::Preset) -> Option<(u32, [u32; 6])> {
        let paid = self.focus.as_mut().and_then(|s| Some((self.rewards.reveal(s, &mut self.bank, &mut self.garden.mana)?, s.bonus.as_ref()?.sigils)));
        self.today.new_stretch();
        self.body_charms.note_session();
        let mut s = focus::Session::start(now, p);
        s.rate = self.pay_rate;
        s.task = self.shelf.task;
        // the focus task is the session's own: it is hidden from its charm row (#1304)
        let task = self.shelf.task().map(|i| i.name.clone());
        s.charms = self.body_charms.rank(self.body_charms.picked(), now).into_iter().map(|c| c.name).filter(|n| task.as_ref() != Some(n)).collect();
        self.shelf.began(s.task, p.focus_min);
        s.deep = self.deep;
        s.mood = self.mood.take();
        self.focus = Some(s);
        paid
    }
    /// Whether FocusSetup offers the setting-up spell (#1468): a journey she began is active and its star 2 isn't lit. Never
    /// expires. Before Charms wakes only the very first focus has it (#1469: the Body vow's spell).
    pub fn spell_offered(&self) -> bool {
        (wake::woken(self, wake::Wake::Charms) || self.rewards.sessions == 0) && self.body_charms.journeys.active.is_some_and(|a| a.vowed && !a.spell_done)
    }
    /// The first focus of a new save asks for Body's vow (#1469): the journey every save starts with, not yet vowed.
    pub fn vow_asked(&self) -> bool {
        self.rewards.sessions == 0 && self.body_charms.journeys.active.is_some_and(|a| a.journey == body_charm::Journey::Body && !a.vowed)
    }
    /// She holds Body's vow (#1469).
    pub fn vow_body(&mut self, day: u64) {
        let asked = self.vow_asked();
        if let Some(a) = self.body_charms.journeys.active.as_mut().filter(|_| asked) {
            (a.vowed, a.last_step_day) = (true, day); // stamp the vow's day like take_journey, so earlier logged days don't count as steps
        }
    }
    /// Makes the session just begun the setting-up spell, when one is offered.
    pub fn begin_spell(&mut self) {
        let offered = self.spell_offered();
        if let Some(s) = self.focus.as_mut().filter(|_| offered) {
            s.spell = Some(0);
        }
    }
    /// She turned the phone over to begin the setting-up spell (#1469): its face-down job ticks and face-down focus stays on.
    pub fn flipped_to_begin(&mut self) {
        let job = body_charm::Journey::Body.setup().iter().position(|j| *j == "turn me face-down");
        if let (Some(i), Some(mask)) = (job, self.focus.as_mut().and_then(|s| s.spell.as_mut())) {
            *mask |= 1 << i;
            self.facedown = true;
        }
    }
    /// Pours `garden::POUR` of mana colour `g` into the session just begun (#449). False, nothing spent, when there is
    /// none or the mana is short.
    pub fn attune(&mut self, g: u8) -> bool {
        let (Some(s), Some(mana)) = (self.focus.as_mut(), self.garden.mana.get_mut(g as usize)) else { return false };
        let ok = *mana >= garden::POUR;
        if ok {
            *mana -= garden::POUR;
            s.attune = Some(g);
        }
        ok
    }
    /// Ends the session early. An attuned one stopped in its first minute gives its mana back and settles plain. Returns the colour refunded.
    pub fn end_early(&mut self, now: u64) -> Option<u8> {
        let s = self.focus.as_mut()?;
        let back = s.attune.filter(|_| s.ended.is_none() && s.active_secs(now) < 60);
        if let Some(g) = back {
            self.garden.mana[g as usize] += garden::POUR;
            s.attune = None;
        }
        s.stop(now);
        back
    }
    /// Call every frame: settles a finished session's one-time bonuses (`bonus::Rewards::settle`), and when it
    /// settles with a focused minute, every bud blooms (#10) and its paid minutes become XP (#12). True when the save changed.
    pub fn settle(&mut self, now: u64, local_offset: i32) -> bool {
        let wish = self.wish_seed(); // read before the fields below are borrowed apart
        let Save { bank, focus, rewards, garden, reunion, barn, caves, kitchen, research, progress, luck, shelf, chores_in_row, .. } = self;
        let Some(s) = focus.as_mut() else { return false };
        if !rewards.settle(s, now, local_offset, bank) {
            return false;
        }
        let at = bonus::finished(s, now);
        *chores_in_row = 0; // a focus spell is a break from chores (#1633)
        // paid minutes, so wandered and away minutes (#136) bloom nothing and earn no XP
        let (min, spell) = (s.paid_min, s.spell.is_some());
        shelf.record_session(s.task, min, bonus::day(at, local_offset));
        luck.attuned = s.attune;
        if min > 0 {
            let blooms = garden.bloom_with(min, luck.boost(garden::GREEN), bonus::day(now, local_offset), || rewards.next());
            if s.attune == Some(garden::GREEN) && blooms.iter().any(|b| b.shimmer) {
                s.found = Some(focus::Find::Bloom);
            }
            reunion.mess = None; // the cloud-bunny hops off
            let was = barn.stages;
            barn.idle_min = barn.credit(min, if research.built(crate::research::Study::BarnPlans) { progress.level() } else { 0 }); // no hen in an unbuilt Barn
            barn.roll_arrivals(was, || rewards.next());
            if research.built(crate::research::Study::CavesMap) {
                caves.credit(min); // an unbuilt Caves grows nothing (#1131)
            }
            kitchen.credit(min);
            if research.credit(min) > 0 && s.attune == Some(garden::SKY) && research.bonus() {
                s.found = Some(focus::Find::Study);
            }
            // a full session: 1 in 3 also rolls a seed, drawn as a hard win's is (#885)
            if min >= bonus::FULL_MIN && rewards.next() % 3 == 0 {
                let seed = garden.seed_for(rewards.next(), progress.level(), research.built(crate::research::Study::CavesMap), true, wish);
                garden.seeds.push(seed);
                s.bonus.iter_mut().for_each(|b| b.seed = Some(seed));
            }
        }
        xp::grant_xp(self, min * xp::XP_PER_MINUTE);
        if min > 0 {
            self.starlight_credit(min, bonus::day(at, local_offset)); // the day the session ended, like the shelf above
        }
        if spell && min > 0 {
            self.body_charms.spell_done(); // star 2 lights whatever the tick count (#1468)
        }
        true
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("plain data serialises")
    }
    /// Rejects bad JSON and any version this build doesn't know, rather than guessing at it.
    pub fn from_json(s: &str) -> Result<Save, String> {
        let v: serde_json::Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let mut save = Save::deserialize(&v).map_err(|e| e.to_string())?;
        if save.version != SAVE_VERSION {
            return Err(format!("save version {} (this build reads {SAVE_VERSION})", save.version));
        }
        // files from before XP, or before the #855 curve (no `told`), could already pour violet: keep that open
        let g = &save.garden;
        let crystal = g.pots.iter().any(|p| matches!(p, Some(garden::Bud::Crystal(_))));
        // with `progress` on disk, purple mana alone proves nothing (sigils pay violet at any level): it must have been open on the old curve
        let open = v.get("progress").is_none() || crystal || xp::old_level(save.progress.xp) >= 2;
        if (v.get("progress").is_none() || (v.get("told").is_none() && open)) && (g.mana[garden::PURPLE as usize] > 0 || crystal) {
            save.progress.xp = save.progress.xp.max(xp::xp_for(OLD_CAVES_LEVEL));
        }
        for (old, new) in save.shelf.migrate(&save.body_charms.garland) {
            if let Some(f) = save.focus.as_mut().filter(|f| f.task == Some(old)) {
                f.task = Some(new);
            }
        }
        save.sync_shelf();
        if let (None, Some((d, taps))) = (v.get("shelf"), save.body_charms.taps()) {
            let taps: Vec<_> = taps.iter().flat_map(|(n, k)| (0..*k).map(move |_| n.clone())).collect();
            taps.iter().for_each(|n| save.shelf.record_tick(n, d)); // an old save's taps from today
        }
        if v.get("met").is_none() {
            save.met = save.woke.clone(); // an old save has met what it woke (#1633), like `woken`
        }
        if v.get("told").is_none() {
            save.told = xp::old_level(save.progress.xp);
        }
        // the dragonfruit bowl grew from 10 to 25 min (#1129): in a save from before it (12 dishes then), a bowl that was ready stays ready.
        // Every save since holds all the dishes, so the gate fires once
        if v.pointer("/kitchen/dishes").and_then(|d| d.as_array()).is_some_and(|d| d.len() <= 12) {
            for b in save.kitchen.burners.iter_mut().filter(|b| b.dish == Some(kitchen::Dish::DragonfruitBowl) && b.done_min >= kitchen::DISH2_MIN) {
                b.done_min = kitchen::Dish::DragonfruitBowl.minutes();
            }
        }
        // a curve change can lift the level with no settle, so the pots it unlocks are still missing
        let pots = xp::pots(save.progress.level());
        if save.garden.pots.len() < pots {
            save.garden.pots.resize(pots, None);
        }
        // saves from #145 on hold `wins` but no `reached`: seed it once, so the kingdom keeps its beads
        if v.get("progress").is_some_and(|p| p.get("reached").is_none()) {
            save.progress.reached = save.progress.wins.min(xp::KINGDOM_LEVELS);
        }
        // the old count-down rule left a used stall at lit 0; any trace of use means it was lit
        for a in barn::Animal::ALL {
            let pantry = save.barn.pantry[a as usize];
            let s = &mut save.barn.stalls[a as usize];
            if s.lit == 0 && (s.basket > 0 || s.done_min > 0 || pantry > 0) {
                s.lit = a.basket();
            }
        }
        // before #448 an animal came with its level: the ones she had are built, arrived and named (by default)
        if v.pointer("/barn/stages").is_none() {
            let level = save.progress.level();
            for a in barn::Animal::ALL.into_iter().filter(|&a| a != barn::Animal::Hen && level >= a.arrives()) {
                save.barn.stages[a as usize] = barn::Stage::Home;
            }
        }
        // places became studies (#1545): a save from before keeps, learned and built, each place its level or wakes had opened
        if v.pointer("/research/built").is_none() {
            use research::Study::*;
            let level = save.progress.level();
            let had = [
                (BarnPlans, level >= OLD_BARN_LEVEL),
                (CavesMap, level >= OLD_CAVES_LEVEL || (save.ladder && save.woke.contains(&wake::Wake::Caves))),
                (PatternBook, wake::woken(&save, wake::Wake::Wardrobe)),
                (RecordRoom, wake::woken(&save, wake::Wake::Records)),
            ];
            had.into_iter().filter(|h| h.1).for_each(|(st, _)| save.research.grant(st));
        }
        // the meter shrank from 10 stars to 4 (#1231): an older save can hold 4..9, so it waits one star short and her next meal pays the gift
        save.garden.energy = save.garden.energy.min(energy::FULL - 1);
        if save.want.is_none() {
            save.want = Some(save.next_want(save.rewards.rng)); // peeks at the RNG without drawing, so rolls stay as they were
        }
        Ok(save)
    }
}

impl Default for Save {
    fn default() -> Save {
        Save::new()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn any_shelf_item_can_be_a_charm_and_the_task_leaves_its_own_charm_row() {
        let mut s = Save::new();
        assert!(!s.body_charms.add_pick("tidy"), "the break list is full at four");
        assert!(s.body_charms.drop_pick("water") && s.body_charms.add_pick("tidy"));
        let tidy = s.shelf.by_name("tidy").unwrap().id;
        assert!(s.shelf.set_task(Some(tidy)));
        s.begin(1_700_000_000, focus::Preset { focus_min: 25, break_min: 5 });
        assert_eq!(s.focus.as_ref().unwrap().charms, ["stretch", "breathe", "walk"]);
        assert!(s.shelf.set_hidden(tidy, true));
        s.sync_shelf();
        assert!(s.body_charms.pool().iter().all(|c| c.name != "tidy"), "a hidden item is no charm");
    }

    use super::*;
    use coven_core::{parse, Game};

    #[test]
    fn a_new_save_hangs_water_only_and_an_old_file_still_loads_four() {
        let names = |s: &Save| s.body_charms.garland.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&Save::fresh()), ["water"]);
        assert_eq!(body_charm::shelf(&Save::fresh().body_charms.garland).into_iter().map(|c| c.name).collect::<Vec<_>>(), ["stretch", "breathe", "walk", "say hi", "kitchen", "sunshine", "text a friend"]);
        let mut j: serde_json::Value = serde_json::from_str(&Save::new().to_json()).unwrap();
        j.as_object_mut().unwrap().remove("body_charms");
        assert_eq!(names(&Save::from_json(&j.to_string()).unwrap()), ["water", "stretch", "breathe", "walk"]);
    }

    #[test]
    fn a_break_list_of_laundry_and_stretch_pays_only_those() {
        let mut s = Save::new();
        s.body_charms.hang(body_charm::BodyCharm::new("laundry", body_charm::Glyph::Washer, 0));
        let b = &mut s.body_charms;
        assert!(b.drop_pick("water") && b.drop_pick("breathe") && b.drop_pick("walk") && b.add_pick("laundry"));
        s.begin(1_000_000, focus::DEFAULT_PRESET);
        assert_eq!(s.focus.as_ref().unwrap().charms, ["stretch", "laundry"]);
        // what the break asks about and pays is the session's list: tapping each one pays only those two colours
        for c in s.session_charms(1_000_100, 0) {
            s.body_charms.log(&c, 1_000_100, 0, Some(&mut s.garden.mana));
        }
        assert_eq!(s.garden.mana, [1, 0, 1, 0, 0, 0], "laundry rose, stretch sun; no water, breathe or walk");
    }

    #[test]
    fn the_setting_up_spells_end_lights_star_two_and_a_plain_focus_does_not() {
        let (start, end) = (1_000_000, 1_000_000 + 50 * 60);
        let mut s = Save::fresh();
        let run = |s: &mut Save, spell: bool| {
            s.begin(start, focus::PRESETS[2]);
            if spell {
                s.begin_spell();
            }
            s.focus.as_mut().unwrap().recalc(end, &mut s.bank, &[]);
            assert!(s.settle(end, 0));
        };
        assert!(!s.spell_offered(), "a new save's Body journey is no vow");
        s.rewards.sessions = 1;
        s.body_charms.journeys.active = None;
        s.take_journey(body_charm::Journey::People, 5, None).unwrap();
        assert!(!s.spell_offered(), "asleep until Charms wakes");
        s.woke.push(wake::Wake::Charms);
        assert!(s.spell_offered());
        run(&mut s, false);
        assert!(s.spell_offered(), "a plain focus leaves the spell offered");
        run(&mut s, true); // no job ticked: star 2 lights whatever the tick count
        assert!(!s.spell_offered() && s.body_charms.journeys.active.unwrap().spell_done);
        s.begin(end, focus::PRESETS[2]);
        s.begin_spell();
        assert_eq!(s.focus.as_ref().unwrap().spell, None, "done: never offered again");
    }

    #[test]
    fn a_new_saves_first_focus_asks_the_body_vow_and_flipping_the_phone_ticks_its_job() {
        let mut s = Save::fresh();
        assert!(s.vow_asked() && !s.spell_offered() && !s.facedown);
        s.vow_body(5);
        assert_eq!(s.body_charms.journeys.active.unwrap().last_step_day, 5);
        assert!(!s.vow_asked() && s.spell_offered(), "the vow arms the first focus as its spell, before Charms wakes");
        s.begin(1_000_000, focus::DEFAULT_PRESET);
        s.begin_spell();
        s.flipped_to_begin();
        assert_eq!(s.focus.as_ref().unwrap().spell, Some(0b100), "turn me face-down is Body's third job");
        assert!(s.facedown);
    }

    #[test]
    fn settling_a_long_session_credits_the_research_tube() {
        let mut s = Save::new();
        s.garden.mana[garden::SKY as usize] = research::COST;
        s.research.learned.push(research::Study::BarnPlans);
        s.research.start(0, research::Study::Coop, &mut s.garden, 1).unwrap();
        let (start, end) = (1_000_000, 1_000_000 + 50 * 60);
        s.begin(start, focus::PRESETS[2]);
        s.focus.as_mut().unwrap().recalc(end, &mut s.bank, &[]);
        assert!(s.settle(end, 0));
        assert!(s.research.learned(research::Study::Coop));
        assert_eq!(s.research.tubes[0], research::Tube::default());
    }

    #[test]
    fn a_session_saved_before_the_break_list_takes_the_last_picks() {
        let mut s = Save::new();
        s.focus = Some(focus::Session::start(1_000_000, focus::DEFAULT_PRESET));
        assert!(s.focus.as_ref().unwrap().charms.is_empty());
        assert_eq!(s.session_charms(1_000_000, 0).iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["water", "stretch", "breathe", "walk"]);
    }

    #[test]
    fn a_sad_pick_lifts_people_for_that_session_only_and_never_touches_the_garland() {
        let mut s = Save::new();
        s.mood.answer(true);
        s.mood.pick(3, mood::Feeling::Sad);
        let garland = s.body_charms.garland.clone();
        s.begin(1_000_000, focus::DEFAULT_PRESET);
        assert_eq!(s.session_charms(1_000_000, 0).iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["text a friend", "say hi", "water", "stretch"]);
        s.begin(2_000_000, focus::DEFAULT_PRESET); // the pick was taken by the first Begin
        assert_eq!(s.session_charms(1_000_000, 0)[0].name, "water");
        assert_eq!(s.body_charms.garland, garland);
    }

    #[test]
    fn a_closed_morning_charm_does_not_use_up_a_lifted_slot() {
        let mut s = Save::new();
        s.mood.answer(true);
        s.mood.pick(3, mood::Feeling::Sad);
        s.body_charms.garland = ["a", "b", "c", "d"].map(|n| body_charm::BodyCharm::new(n, body_charm::Glyph::Drop, 0)).to_vec();
        s.body_charms.garland.insert(0, body_charm::BodyCharm::new("morning water", body_charm::Glyph::Drop, 0).at(Some(body_charm::Part::Morning)));
        s.begin(1_000_000, focus::DEFAULT_PRESET); // 13:46 UTC: mornings are closed
        let names: Vec<_> = s.session_charms(1_000_000, 0).iter().map(|c| c.name.clone()).collect();
        assert_eq!(names, ["text a friend", "say hi", "a", "b"]);
    }

    #[test]
    fn short_tables_in_an_old_save_load_and_keep_their_entries() {
        let json = r#"{"version":1,"bank":{"moves":1},"kitchen":{"burners":[{"done_min":7}],"dishes":[3,4]},"barn":{"pantry":[5],"greeted":[true]},"garden":{"mana":[9,8]},"satchel":{"uses":[2]}}"#;
        let s = Save::from_json(json).unwrap();
        assert_eq!((s.kitchen.burners[0].done_min, s.kitchen.burners[1].done_min), (7, 0));
        assert_eq!(&s.kitchen.dishes[..3], &[3, 4, 0]);
        assert_eq!((s.barn.pantry, s.barn.greeted), ([5, 0, 0, 0], [true, false, false, false]));
        assert_eq!(s.garden.mana, [9, 8, 0, 0, 0, 0]);
        assert_eq!(s.satchel.uses[0], 2);
        // a longer table from a newer build fails to load, so its file is not overwritten
        assert!(Save::from_json(r#"{"version":1,"bank":{"moves":1},"barn":{"pantry":[1,2,3,4,5,6]}}"#).is_err());
    }

    #[test]
    fn an_old_dark_but_used_stall_loads_lit_and_a_never_lit_one_stays_dark() {
        let json = r#"{"version":1,"bank":{"moves":1},"barn":{"stalls":[{"lit":0,"basket":3},{"lit":0,"done_min":5},{"lit":0},{}],"pantry":[0,0,2,0]}}"#;
        let lit = Save::from_json(json).unwrap().barn.stalls.map(|s| s.lit);
        assert_eq!(lit[..3], [barn::Animal::Hen.basket(), barn::Animal::Cow.basket(), barn::Animal::Bees.basket()]);
        assert_eq!(lit[3], 0);
    }

    #[test]
    fn starshine_credits_spends_only_what_is_held_and_an_old_save_has_none() {
        let mut s = Save::from_json(r#"{"version":1,"bank":{"moves":1}}"#).unwrap();
        assert_eq!(s.starshine, 0);
        assert!(!s.spend_starshine(1), "short: refused");
        s.credit_starshine(30);
        assert!(!s.spend_starshine(31) && s.starshine == 30, "short spends nothing");
        assert!(s.spend_starshine(30) && s.starshine == 0);
        s.credit_starshine(u32::MAX);
        s.credit_starshine(1);
        assert_eq!(s.starshine, u32::MAX);
    }

    #[test]
    fn starter_gift_is_paid_once_after_meeting_her() {
        let mut s = Save::new();
        s.meet(copy::Bumbleina::default());
        assert_eq!(s.bank.moves, 0, "meeting her pays nothing: the gift waits for Cast");
        assert!(s.starter_gift());
        assert_eq!(s.bank.moves, STARTER_GIFT);
        assert!(!s.starter_gift(), "paid once");
        // editing her later from Settings pays nothing
        s.meet(copy::Bumbleina { name: "Mina".into(), ..Default::default() });
        assert_eq!(s.bank.moves, STARTER_GIFT);
        assert_eq!(s.bumbleina.as_ref().unwrap().name, "Mina");
    }

    #[test]
    fn a_save_from_before_creation_is_already_gifted() {
        let mut old = Save::from_json("{\"version\":1,\"bank\":{\"moves\":12}}").unwrap();
        assert_eq!(old.sounds, [true, true, true], "old saves keep music and sound on");
        let short = Save::from_json("{\"version\":1,\"bank\":{\"moves\":0},\"sounds\":[false]}").unwrap();
        assert_eq!(short.sounds, [false, true, true], "a shorter switch list pads with on");
        assert!(!old.facedown, "old saves load with face-down focus off");
        assert_eq!(old.bumbleina, None);
        assert!(old.gifted);
        assert!(!old.loop_pending, "a returning player skips the first-run loop");
        assert!(!old.starter_gift());
        assert_eq!(old.bank.moves, 12);
        assert_eq!(old.garden, garden::Garden::default());
    }

    #[test]
    fn draw_spends_one_and_stops_at_empty() {
        let mut b = MoveBank { moves: 1 };
        assert!(b.draw());
        assert!(b.is_empty());
        assert!(!b.draw());
        assert_eq!(b.moves, 0);
    }

    #[test]
    fn credit_refills_so_play_can_resume() {
        let mut b = MoveBank { moves: 0 };
        b.credit(10);
        assert!(!b.is_empty());
        assert_eq!(b.moves, 10);
    }

    /// The rule the app applies: legal swap draws one, illegal swap costs nothing, and the leftovers of a win were never drawn.
    #[test]
    fn real_swaps_cost_only_when_legal_and_leftovers_never_leave_the_bank() {
        let level = parse("moves 20\ncolors 4\ngoal red 3\ngrid\n......\n......\n......\n......\n......\n......\n").unwrap();
        let mut g = Game::new(&level, 7);
        let mut bank = MoveBank { moves: STARTER_GIFT };
        let (mut legal, mut illegal) = (0, 0);
        for (a, b) in (0..g.cells.len() - 1).map(|i| (i, i + 1)) {
            if g.over() {
                break;
            }
            let moves_before = g.moves_left;
            if g.swap(a, b).is_some() {
                assert!(bank.draw());
                legal += 1;
                assert_eq!(g.moves_left, moves_before - 1);
            } else {
                illegal += 1;
                assert_eq!(g.moves_left, moves_before);
            }
        }
        assert!(legal > 0 && illegal > 0, "seed 7 should give both kinds of swap");
        assert_eq!(bank.moves, STARTER_GIFT - legal);
        assert!(g.won() && g.moves_left > 0, "seed 7 should win with moves to spare");
    }

    #[test]
    fn save_round_trips_with_version_first() {
        let mut s = Save::new();
        s.bank.moves = 37;
        assert_eq!(Save::from_json(&s.to_json()), Ok(s.clone()));
        s.meet(copy::Bumbleina { pronouns: copy::Pronouns::custom("xe", "xem", "xyr", false), title: copy::Title::None, outfit: 2, ..Default::default() });
        let json = s.to_json();
        assert!(json.trim_start_matches("{\n").trim_start().starts_with("\"version\": 1"), "{json}");
        assert_eq!(Save::from_json(&json), Ok(s));
    }

    #[test]
    fn settle_credits_paid_minutes_not_wandered_ones_and_an_early_stop_counts() {
        const T0: u64 = 1_000_000;
        let mut s = Save::new();
        s.barn.stalls[0].lit = 1; // a lit hen
        s.caves.nooks[0].bud = Some(garden::Bud::Crystal(garden::Crystal::Ruby));
        s.research.grant(research::Study::CavesMap); // an unbuilt Caves grows nothing
        s.kitchen.burners[0].dish = Some(kitchen::Dish::Shortcake);
        s.focus = Some(focus::Session::start(T0, focus::DEFAULT_PRESET));
        // YouTube covers minutes 2 and 3 of the first five: those wander
        let log = format!("{} + com.google.android.youtube/.Home\n{} - com.google.android.youtube/.Home\n", (T0 + 120) * 1000, (T0 + 240) * 1000);
        let blocked = wander::blocked(&log, wander::Mode::Block(&wander::seed()), T0 * 1000, (T0 + 300) * 1000);
        let f = s.focus.as_mut().unwrap();
        f.recalc(T0 + 300, &mut s.bank, &blocked);
        f.stop(T0 + 300); // stopped early
        assert!(s.settle(T0 + 300, 0));
        assert_eq!(s.focus.as_ref().unwrap().paid_min, 3);
        assert_eq!(s.barn.stalls[0].done_min, 3, "the Barn runs on the same paid minutes");
        assert_eq!(s.caves.nooks[0].grown, 3, "and the Caves");
        assert_eq!(s.kitchen.burners[0].done_min, 3, "and the Kitchen's pots");
    }

    #[test]
    fn a_record_drop_roll_reaches_every_seed() {
        let g = garden::Garden::default();
        let open: std::collections::BTreeSet<_> = garden::Species::ALL.into_iter().filter(|&s| xp::seed_open(s, 1, true)).map(|s| s as u8).collect();
        let hit: std::collections::BTreeSet<_> = (0..20_000u64).filter(|&r| drop_roll(r).is_multiple_of(32)).map(|r| g.seed_for(r, 1, true, false, None) as u8).collect();
        assert_eq!(hit, open);
    }

    #[test]
    fn level_won_pays_the_garden_and_the_kingdom() {
        let mut s = Save::new();
        s.bank.credit(20);
        (0..12).for_each(|_| assert!(s.bank.draw())); // a 20-move level, won with 8 left
        let g = garden::GEMS_PER_MANA + 1; // one mana's worth and a few over
        let cleared = [g, g, g, g * 3, g, g];
        let (_, mana) = s.level_won(4, &garden::Purse::from_level(cleared, s.lowest_colour()), 7, 8, false);
        assert_eq!((s.bank.moves, s.progress.wins, s.progress.reached), (8, 1, 5), "the bank is down 12, no second credit (#853)");
        let total = cleared.iter().map(|n| n / garden::GEMS_PER_MANA).sum::<u32>();
        assert_eq!(mana.iter().sum::<u32>(), total, "the purse, no flat bonus for the 8 left (#1513)");
        assert_eq!(s.garden.mana.iter().sum::<u32>(), total);
    }

    #[test]
    fn unknown_version_and_junk_are_rejected() {
        assert!(Save::from_json("{\"version\":2,\"bank\":{\"moves\":5}}").unwrap_err().contains("version 2"));
        assert!(Save::from_json("not json").is_err());
    }

    #[test]
    fn an_old_save_past_the_four_star_meter_loads_one_star_short() {
        let s = Save::from_json(r#"{"version":1,"bank":{"moves":1},"garden":{"energy":9}}"#).unwrap();
        assert_eq!(s.garden.energy, energy::FULL - 1);
    }
}
