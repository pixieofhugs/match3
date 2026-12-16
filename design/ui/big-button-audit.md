# Big button audit (#1276)

The biggest button goes where you need to go next. Focus is the target only when focus is really next.

| Screen | State | Big button → target | Changed? |
|---|---|---|---|
| Kitchen (burners) | empty burner, pantry bare | "to the garden" → Garden | yes (was "set a pot") |
| Kitchen (set a pot) | pantry bare | "to the garden" → Garden; the "pantry's empty" text is gone | yes (no plate; text only) |
| Kitchen | cook plate, the fire short of amber mana | cook plate stays Normal and explains after a tap; target should be a level ("the fire needs N amber mana! a level makes more") | follow-up: the plate does not point at Play yet (#1345) |
| Kitchen | pantry stocked | set a pot / collect dinner / cook again / cook | no |
| Feed | pantry bare | "grow some" → Garden | no (already right, #969) |
| Garden | an empty plot or a keep tray | seed tray (the garden is the place) | no |
| Garden | the picked plot is growing (even with another plot empty or ripe) | "grow it with a focus" → FocusSetup | no (focus is next for that plot; the picker reaches the others) |
| BankEmpty / Win bank 0 | bank empty | "focus together" → FocusSetup | no (focus is next) |
| Win / FocusDone | step known | next step: play, harvest, plant, feed, collect | no (`step_plate`) |
| Caves | nook empty, short of purple | the plate reads "needs N purple! play" → LevelStart (#1360); enough purple grows it, no seed keeps its bubble | yes |
| Caves | nook grown | use its magic; growing has no plate | no (blocked cost says why) |
| Moth cart | short of starshine | disabled with why | no |
| Barn | two or more dark lanterns, she can pay for all | "light them all" (sun) → lights every lantern in place; the barn is where the next step is | no |
| Barn | one dark lantern, or sun short | no plate: tap the lantern (its cost is said) | no (no wrong target) |
| Barn | a basket full | no plate: the sweep or a tap collects | no |
