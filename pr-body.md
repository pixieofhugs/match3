Part of #1265

DONE
- #1290 sweep DINNER carries the burner's mix (GOT holds it).
- #1290 dinner dish capped at w*1.1 so tall dishes stay under the cloud (by code, not shot).
- #1290 relit 10 dishes (the 4 named + #1215's six, all had ink lines), sizes kept; sheet at design/shots/1265/kitchen-relight.png.
- #1290 dish_tint doc.
- #1280 "to the garden" when pantry holds < 2 units (`pantry_bare`, tested); set_line hidden then.
- #1271 `refusal(save, c)` + test (no charm + full satchel = no_charm).
- design/ui: Garden row per picked plot, Kitchen short-of-amber row, Kitchen row reworded + "to the garden -> Garden".

STALE
- #1290 serving test already renamed `each_dish_has_its_own_serving`.
- #1244 `act` already checks charm_for first; caves_ready/todo already filter satchel_full.
- #1280 Barn row already in the audit.
- #1258 README BreakOver and StopNudge rows already reworded.

SKIP
- #1268 caves crop `pop`: `PickedCrop.pop` is private to garden.rs, which I don't own; needs a `record` param or setter there.

What to eyeball
- The relit dishes in the kitchen book and dinner moment (halo strength).
- Tall cauldron/punch in the "i made dinner!" moment.
- Pantry with one ingredient: plate says "to the garden", no "pick 2 or 3" line.
