Part of #1265

DONE
- (#1274) bank_steps drops `_palette`; wave_gain/land_wave/Due drop the always-0 mana half. Tests: fired power over empty `cleared` banks nothing.
- (#1261/#1269/#1274) star_colour test: a fired Star on a 3-colour palette picks a palette colour.
- (#1273) mana_burst: praised-chain pouch motes push `Due { motes, shown: true }`.
- (#1286) SIGILS_END=win also clears `pl.deal`.

STALE (already on master)
- finale spark_mana `store.write` (frame.rs)
- `Phase::Pop` step index / land_wave
- reduced-motion `garden::most` + timed-finale and reduced-motion tests
- Finale::launch uses `self.rng`; fit test runs seeds 1..=20 at 12/30/60
- spare_sparks test steps the queue by `Phase::secs()`
- Play::resume `hint_after`
- SIGILS_SEEN wording (dev.rs; no copy left in main.rs)
- dust arrival test: `pouch_motes_show_their_wave_and_a_break_mote_shows_nothing` covers pouch, break and finale motes

SKIP
- hud.rs orb fill before dust lands: needs per-wave queue plumbing through step_play; not small.
- #1262, #1266: separate sim work.

The fit test passes on all 60 seed/spare combos (last_fire < FINALE_MOST - 0.5, queue empty before the cap). FINALE_MOST untouched.

What to eyeball
- Win shot at L13/L22 with SIGILS_END=win: HUD blocker counts gone.
- A praised chain: pouch orbs no longer fill early.
