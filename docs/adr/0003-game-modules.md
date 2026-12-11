# Games are built from modules: earner, puzzle, meta, skin, on a shared kernel and shell

Starshine Sigils becomes the first of several games that share one core idea: real life earns time, and time is spent on an addictive puzzle that feeds a meta loop (Molly, 2026-12-11). Planned variants include a mech reskin for a boy fighting a war, an active-minutes game instead of focus, and a word puzzle instead of match-3, mixed freely (for example, a mech word game with active minutes). So the code is split into parts that a game picks, one of each and one or more earners:

| Part | Job | Starshine today | Next |
|---|---|---|---|
| **Earner** | turns real life into earned minutes | focus timer, wandered minutes, bells | active minutes (first proof) |
| **Puzzle** | spends moves and reports an outcome | `core`, board screens, editor, `levels/` | word puzzle |
| **Meta** | what minutes and outcomes build: places, items, the character's needs | the circle: grow, cook, feed, gifts (#433) | a mech meta |
| **Skin** | everything seen, heard or read: names, art, audio, fonts, copy, UI look, character | spread through `meta` and `app` | mech |
| **Kernel** (shared) | move bank, earned-minutes ledger, XP, bonuses, play stretch and stop nudge, journal, copy fill-in, tutorial hints, the save envelope | `meta` | — |
| **Shell** (shared) | the app frame, navigation, UI kit, save file I/O, platform (JNI), play log, sound playback | `app` | — |

A **game** is a small binary crate that picks one or more earners, one puzzle, one meta and one skin, plus its Android package name and icon. A game can ship several earners and sell the extra ones as an option. For example, $2 a month lets fitness earn alongside focus (Molly, 2026-12-11).

## Decisions
- **One repo**, a Cargo workspace, to be renamed from `match3`. A change often touches several parts at once while the seams settle, and mergebot and the builder bots work in one place. Split a skin into its own repo only if it must be private or licensed differently (this repo is public).
- **A skin can change the loop** by picking a different meta module, not by configuring a data-driven loop engine. Assumption, reversible: skins pair with a meta, and the meta's content (places, items, recipes, names) is data the skin supplies.
- **Rules now, the split as one wave** when the ready-for-agent queue is drained (#454). Until then, new code follows the rules below inside today's crates.
- **Earners stack.** The kernel takes earned minutes from every earner that is switched on. Assumption, reversible: earners report time spans, and a wall-clock minute pays at most once, so walking while a focus timer runs doesn't pay double. Which earners are switched on is an entitlement the shell checks (purchase or setting). An earner never knows it was paid for.
- **Active minutes is the first proof.** It makes the Earner seam a real trait (#455). The other seams stay module boundaries until a second implementation exists.

## Rules
1. **Dependencies point one way:** game → {earner, puzzle, meta, skin, shell} → kernel. The kernel depends on none of our crates. Earners, puzzles and metas never depend on each other. `Cargo.toml` enforces this: a crate can't import what it doesn't list.
2. **The game crate is the only wiring.** Parts talk across seams in plain data only: earned spans (`from`, `to`, earner id), a level outcome (won, moves used, payouts by resource id), charm ids. No part calls into another.
3. **Only skins name things.** Kernel, earners, puzzles and metas never contain skin words (Bumbleina, plant, sigil, mana, garden, colour names). They use ids, and the skin gives the names. The `no_hardcoded_*` scan tests grow to cover this.
4. **A seam becomes a trait only once it has two implementations.** Until then it is a crate boundary with plain functions. Guessed abstractions are the main risk of this refactor.
5. **Pure stays pure.** Kernel, metas, earners' rules and puzzles' rules take time and seeds as inputs and do no I/O, as `core` and `meta` do today. Clock, files, JNI and network live in the shell (and in an earner's platform glue).
6. **Each part owns its screens.** The shell owns navigation and the UI kit (#400). The skin owns the look (tokens, fonts, frames, art) and may replace a screen's drawing when its game needs a different feel, so "magical, not generic" never loses out to reuse.
7. **Puzzle-specific power-ups are ids.** The meta hands out charms by id, and the puzzle defines what each id does on its board.
8. **Saves never break.** The kernel owns the save envelope, and each part owns its own section. Every save written by a shipped build still loads, with a fixture test per format.

## Considered options
- **Engine repo plus a repo per game:** cross-repo PRs and version pins from day one, while the seams are still moving.
- **Same loop, new names only:** simpler, but Molly expects games with differently shaped metas.
- **A data-driven loop engine** (places and steps defined in data): the most flexible, and the most work. A second meta crate on the shared kernel gets the same freedom with ordinary code.
- **Freeze and refactor now, or migrate piecemeal:** a freeze stops feature work. Piecemeal leaves the code half-split for months.

## Consequences
- Most file paths change in the split wave, so open issues that name paths go stale. The wave updates `ARCHITECTURE.md`, `.bros.toml`, CI and the builder prompts.
- Purchases (the extra-earner subscription) live in the shell, as entitlements the game crate maps to earners. Where money can go is still #451.
- The Android host gets per-game values (package, app name, icon) and per-earner permissions. For example, active minutes needs health permissions that focus doesn't.
- Work before the split (the circle epic #433 especially) should already keep skin words in content tables, not in `match` arms, so the split is a move, not a rewrite.
