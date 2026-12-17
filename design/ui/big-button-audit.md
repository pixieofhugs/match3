# Big button audit (#1276)

The biggest button goes where you need to go next. Focus is the target only when focus is really next.

| Screen | State | Big button → target | Changed? |
|---|---|---|---|
| Kitchen (burners) | empty burner, pantry bare | "to the garden" → Garden | yes (was "set a pot") |
| Kitchen (set a pot) | pantry bare | "to the garden" → Garden; the "pantry's empty" text is gone | yes (no plate; text only) |
| Kitchen | cook plate, the fire short of amber mana | the plate reads "the fire needs 1 amber! play" → LevelStart (Normal cook plate once the amber is enough; #1345) | yes |
| Kitchen | pantry stocked | set a pot / collect dinner / cook again / cook | no |
| Feed | pantry bare | "grow some" → Garden | no (already right, #969) |
| Garden | an empty plot or a keep tray | seed tray (the garden is the place) | no |
| Garden | the picked plot is growing (even with another plot empty or ripe) | "grow it with a focus" → FocusSetup | no (focus is next for that plot; the picker reaches the others) |
| BankEmpty / Win bank 0 | bank empty | "focus together" → FocusSetup | no (focus is next) |
| Win / FocusDone / BreakOver | step known | `next_step(None)`, held while the screen shows (#1633): come see, collect, restart (cook, plant, light, sow, study), else play ("play for mint" when a restart is short of it). Win's MEET skips the 3-win wait. | yes (named plates, tiers) |
| Kitchen | its own job done (no pot being mixed, nothing cooking on screen) | the plate becomes `next_step(Some(Isle))`: a step in the Isle (barn, caves, study, feed, come see), else "play". The Kitchen's own steps never show here. | yes (#1633) |
| Barn, Caves, Study, Feed, Wardrobe, Records | own job done | not wired yet: still no plate. They should take `house_map::place_plate` too (follow-up; each needs routes to its Isle neighbours in `screen.rs`). | no |
| FocusDone | the first break (`focus:break` unseen) | no journey offer, so #902's teaching is the only new thing | yes (#1633) |
| Caves | less than one pour of violet and no spores | play → LevelStart (#1360, #1386) | yes |
| Caves | flask or packets on the tray, ripe nooks | the flask or packet starts a nook. Lift a crystal to choose forge or bench. Tap or sweep mushrooms into the pantry. | no |
| Moth cart | short of starshine | disabled with why | no |
| Barn | two or more dark lanterns, she can pay for all | "light them all" (sun) → lights every lantern in place; the barn is where the next step is | no |
| Barn | one dark lantern, or sun short | no plate: tap the lantern (its cost is said) | no (no wrong target) |
| Barn | a basket full | no plate: the sweep or a tap collects | no |
