# Starshine Sigils

A cozy match-3 game where focusing in real life earns moves, and the challenges grow a garden that takes care of Princess Bumbleina.

## Modules
Code words for how games are built (`docs/adr/0003-game-modules.md`).

**Earner**:
A part that turns real life into earned minutes: focus, active minutes. A game can run several at once.

**Puzzle**:
The game that spends moves: match-3 today, word puzzles later.

**Meta**:
What earned minutes and won challenges build: Starshine's grow, cook, feed and gifts circle.

**Skin**:
Everything seen, heard or read in one game: names, art, audio, fonts, copy, the character.
_Avoid_: Theme (fine for the story's theme)

**Kernel**:
The shared core every game runs on: move bank, earned-minutes ledger, XP, bonuses, journal, save.

**Shell**:
The shared app around it all: navigation, UI kit, save file, phone calls, play log.

## Play

**Study**:
The research room, "the study" in sentences and "study" as the Isle label. Never "lab". One name, `coop_study::STUDY_NAME`.
_Avoid_: Lab, research room

**Move**:
One swap on the match-3 board. Earned through focus and spent from the move bank.
_Avoid_: Turn

**Move bank**:
The player's saved-up moves, filled by focus sessions and drawn down by every swap.

**Challenge**:
One match-3 board with its own move limit and goals, named “Challenge 1”, “Challenge 2” and so on. In the story it is one spell Bumbleina casts.

**Blocker**:
A board element that gets in the way and is usually a goal: gloom cloud, frost, hex ribbon (on screen: "Hex chain"), mana jar, hex stone, hex bramble, invader tower (part 2 only, from Challenge 101). In part 1 blockers are weather or stray wild magic, never a villain's work. Rules in `design/levels.md`.
_Avoid_: Obstacle

**Star seed**:
A colourless piece the player brings to the bottom of the board; not a garden **Seed**.

**Hard challenge**:
A challenge labelled hard on its start screen; it pays a better seed.

**Satchel**:
The bag of **magic items** the player can take into a challenge (3 slots before play) or use during one (4 slots). No challenge needs them.
_Avoid_: Booster (fine in research notes)

**Magic item**:
One satchel item, such as the moon pin or a comet charm.

**Robo-wizards**:
The comic villains who took the Cloud Kingdom and drove Bumbleina out. They appear only in part 2 (Challenge 101 on).
_Avoid_: Invaders, evil wizards

**Kingdom progress**:
How many challenges the player has won, each one a step up the sky road home to the Cloud Kingdom; shown as beads on Main and the Win card.

## Real life

**Focus session**:
A completed pomodoro on the built-in timer; each focused minute pays one move.
_Avoid_: Pomodoro (fine in UI copy), timer

**Distraction app**:
An app the player has marked as not focus; minutes with one in front don't pay moves.

**Body charm**:
A small real-life action the player taps when they've done it: drink water, stretch, breathe, walk (the defaults), or one they added or wrote in Settings. Each tap logs it for today and pays +1 of its mana colour. Body charms hang on a garland on the focus screen and the break screens (#301).
_Avoid_: Charm on its own, habit (fine in UI copy)

**Charm**:
Ambiguous on its own, so say which: a **body charm**, a **magic item** such as the comet charm, or the `Charm` UI control (a button that hangs from a garland).

**Wandered minutes**:
Minutes of a focus session spent in a distraction app, or in the game on any screen but the spell circle.

**Level** (player progress):
Focused minutes grow her level and unlock pots, seeds, mana colours and places. On Main a moon waxes from crescent to full, with the level number on its bead. On FocusDone the full moon bursts and the level label appears on its own, for example “level 5”.
_Avoid_: “moon 5” and “XP” on screen.

**XP**:
The code's count behind her moon: one per focused minute (later, daily questions too). Never shown to the player.

## Garden

**Garden**:
Bumbleina's garden; the home screen and the meta.

**Plant**:
Anything that grows in the garden. Every plant is one species in one category.
_Avoid_: Crop

**Category**:
A family of plants: fruits, veggies, flowers, mushrooms, or carnivorous plants.

**Pot**:
One growing spot in the garden; several grow at once.
_Avoid_: Plot, slot

**Seed**:
A challenge reward planted in a pot; it decides the plant's species.

**Rarity**:
A species' tier: common, dewy, starlit or moonkissed (placeholder names).
_Avoid_: Using the praise words (sweet, lovely…) for rarity

**Bud**:
A planted seed that has been given mana and is waiting to bloom.

**Bloom**:
The moment a bud becomes its plant, when the next focus session finishes; also the finished plant.

**Herbarium**:
The collection book that records the first bloom of every plant.
_Avoid_: Collection, codex

**Harvest**:
Turning a bloom into food for Bumbleina, which frees its pot.

**Shimmer**:
A rare variant of a plant that a bloom can turn out to be.
_Avoid_: Shiny, rare

**Mana**:
The magical resource that challenges pay out. It comes in the gem colours, and each colour has two jobs, **fuel** and **attunement** (below). A placeholder name until a fancier one is chosen.
_Avoid_: Star energy, star power

**Starshine**:
The purchase-only currency for the moth tailor’s stock and decor. The balance carries forward and a purchase requires sufficient funds. Drawn as the **star shard**, a solid gold faceted four-point star, never a sparkle. A placeholder name kept in one constant, like **Mana**.
_Avoid_: Coins, star energy, star power

**Fuel**:
The first job of a mana colour: what its place runs on. Mint grows plants, violet grows crystals, amber fires the stove, sun lights an animal's lantern, rose feeds the heart, sky pays for research.

**Attunement**:
The second job: pour one colour into a focus session before it starts, and that session's lucky rolls lean toward that colour's kind of item. It raises odds and speeds pity, never guarantees, and the odds sheet shows the attuned odds. One colour per session, optional.
_Avoid_: Buff, boost

## Bumbleina

**Star child**:
What Bumbleina is in the story: a magical royal of the Cloud Kingdom.

**Bumbleina**:
The starling the player takes care of. The player chooses their name, title (which sets her pronouns) and starter outfit at creation; "Princess Bumbleina" is only the name used in docs and code.

**Energy**:
Bumbleina's meter, filled by feeding her; when full it gives a gift and starts again. It never drains.
_Avoid_: Using it to mean mana

**Title**:
The royal form of address the player picks for Bumbleina: Princess, Prince, Royal, or none.

**Daily question**:
The one question about the real world Bumbleina asks the player each day.

**Want**:
Something Bumbleina asks for; it waits forever and pays a bonus when granted.
_Avoid_: Need (reserved for the later Sims-style needs), quest, request

**Reunion**:
The moment a player returns after a gap and Bumbleina shares what she saved for them.
