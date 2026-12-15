# Should big match chains earn the player anything? (#662)

Research for Molly's call. Sourcing note: the big games' official help centres say almost nothing about *why* they reward chains, and I found no GDC talk or postmortem on it for the five games asked about. Claims are marked **[sourced]** (page fetched), **[snippet]** (seen only in a search-result excerpt) or **[inference]/[unsourced]** (mine).

## 1. What polished match-3s do

| Game | What a big chain/combo earns | Source |
|---|---|---|
| Candy Crush | Score (each cascade adds to it). Leftover moves and special candies convert to bonus score at level end (Sugar Crush). Rules changed across versions. | [snippet, fan wiki](https://candycrush.fandom.com/wiki/Sugar_Crush); no official King page found |
| Royal Match | Combining power-ups gives a bigger clear. In-game boosters are earned from events; using one costs no move. No chain-specific reward found. | [sourced, official FAQ](https://dreamgames.helpshift.com/hc/az/3-royal-match/faq/8-using-boosters); combos [snippet, fan wiki](https://royalmatch.fandom.com/wiki/Rocket_Combinations) |
| Homescapes / Playrix | Boosters come from events, daily bonus or purchase. "Cascade Events" are event goals (collect pieces, use power-ups), not a reward for a board cascade. | [sourced, Fishdom page, same publisher](https://playrix.helpshift.com/hc/en/4-fishdom/faq/16325-boosters); [snippet](https://playrix.helpshift.com/hc/en/14-homescapes/faq/7763-cascade-events/) |
| Two Dots | Daily random power-up, usable at once. Rewards efficiency (fewest moves); no timer, "zen". No chain reward described. | [sourced](https://gamedeveloper.com/business/two-dots-too-charming) |
| Township match-3 | Not found. **Unsourced.** | none |

**[inference]** The pattern: the chain's reward is the board effect (bigger clear, bonus score), not a separate currency. Currency and boosters come from events, dailies and purchase, the monetisation layer this game rejects (PRODUCT.md pillars 3 and 6). I found no source giving the designers' stated reasons.

## 2. Feel vs skill

- A cascade is mostly refill luck. Planned chains differ: PopCap's producer says players plan moves so matches form below ([Complex interview, snippet](https://www.complex.com/pop-culture/a/larry-hester/inside-bejeweled-interview-with-heather-hazen)). Kapalka reportedly shrugged off the "more luck than skill" critique of Bejeweled (search excerpt only, weak).
- Game Developer's combos/chains essay: chain-progress feedback is "crucial", and combos give a "spotlight moment" ([sourced](https://gamedeveloper.com/design/the-design-of-combos-and-chains)). It does not discuss luck.
- **[inference]** Rewarding luck with a *feel* moment (sound, glow, a cheer) is harmless. Rewarding it with *resources* teaches nothing and makes outcomes feel arbitrary. Only deliberate play (making and firing a power piece, combining two) is skill. `praise` already scores those into the 5-line ladder.

## 3. Fit for this game

The game exists to force breaks (#662). Rules from PRODUCT.md: moves come only from focus (pillar 2); never guilt, no fragile streaks (pillar 4); lean, and moves are never sold (pillars 3 and 6).
- **Rule out:** chain bonus moves, chain-earned lives or refills, combo streaks across levels, "chain of the day" goals, anything that makes another level more attractive. All reward playing more.
- A chain already pays indirectly through `levelpay` (more gems cleared, more mana). The gap is *visibility*, not value.

## 4. Options

**A. Show the pay.** Chain gems fly to their mana gauges as a "+N" burst; the level-end total matches. No new reward. Cost: a small VFX path and per-colour counts. Knobs: burst threshold (praise tier), fly time (keep under about 0.6 s, pillar 1).

**B. Feel moment only.** Praise tiers 4-5 add a light-line flash or sparkle (the `star_path` recipe, not a lantern glow: lantern means ready, `design/bible.md`, #592) and a Bumbleina cheer. Cost: art, animation (waits on the animator agent), a sound issue for the sound specialist: pitched cheer in E F# A B, last note E, A or B (design/audio-keys.md). Knobs: tier thresholds, flash strength, a cooldown so it never nags.

**C. Charm meter.** A chain fills a satchel charm meter, spent on a later board. Cost: new state, save data, balance against the focus-to-move loop. Knobs: fill per tier, cap, reset per level. **Risk:** if it carries over it rewards playing more; only safe if it resets every level.

Not recommended: a rare star-seed drop on a big chain. It is a random roll on a luck event and adds a second seed source. **[inference]**

## 5. Recommendation (Molly's call)

**A plus B, no new currency.** Make the existing chain pay visible and give the top praise tiers a small light-line flash and cheer. It rewards luck with feeling, not resources, gives no reason to play longer, and keeps pillar 4. Skip C unless it resets each level. Open taste question: should a deliberate power-piece combo get a bigger, distinct moment than a lucky cascade? I lean yes.
