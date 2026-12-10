Begin now tells the player what an unbroken seal paid.

`Save::begin` returns `Option<u32>`, the amount `reveal` credited (None when no seal was due). FocusSetup passes it to `focus_run::note_seal`, and FocusRun's top-right pill reads "+N from your seal" for 5 seconds, then goes back to "Play opens on the break". No new element: same `sv` pill, same fonts and colours. FocusSetup still exits instantly. The three routes (FocusDone "Focus again", BankEmpty, a level end's "Focus together") all go through Begin, so all are covered.

The shown amount is the value `begin` returns, which is the value credited to the bank. Test: `bonus.rs` asserts `begin` returns `Some(40)` and the bank rose by 40, and returns `None` when nothing was due.

Screenshot: `.claude/reviews/shots/begin-seal/focusrun-seal.png` (a temporary seed of 25 was used for the shot, then removed).

Design choice is posted on #188 as a reversible assumption.

Closes #188

What to eyeball:
- The pill text "+N from your seal" fits inside the pill and reads as part of the header.
- It reverts to "Play opens on the break" after about 5 seconds.
- Begin with no seal due shows no "+N".
- Nothing shows on FocusSetup itself (it exits at once).
