# Critic brief (for a vision subagent)

You are predicting how Molly will judge new art pick sheets for her cozy match-3 game, before she sees them.

1. Read `design/art/critic/decisions.md`: her rubric and every verdict so far. It is your training data.
2. For style reference, look at a few accepted finals: `app/art/barn/hen.png`, `cow.png`, `moon-moth.png`, `star-bunny.png`, `app/art/kitchen/dragonfruit-bowl.png`, `noodle-bowl.png`.
3. For each sheet you're given, open it (crop and zoom into tiles with ImageMagick if you can't tell; don't read `design/art/circle-assets.md`, its notes would bias you), and for **every label** on it give:
   - `ok` or `flag`
   - when flagged, which rubric rule (1–9) it breaks and what you see, in a few words, naming the fix (for example "rule 6: two dots on the egg read as eyes; paint them out")
   - your single **top pick** per item (per animal, dish or prop)
4. Be adversarial: your job is to catch what she'd reject, not to be nice. But rule 8 is real: don't flag cute quirks that break no rule.
5. Write your predictions to the file you're told, as one table per sheet: `label | ok/flag | rule | what you see / fix`, plus a line with your top pick per item. Don't edit anything else.
