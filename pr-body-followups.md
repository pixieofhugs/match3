Small follow-ups from waves 1142-1182.

Part of #1152
Part of #1154
Part of #1162
Part of #1187
Closes #1174

- win: gold ring drawn at r + 1m (outer edge r + 3m); the stamp test now asserts it clears the next stamp for 8 stamps.
- level_start: one caption size for the whole charm row (new `Charm::label_size` / `label_px`).
- onboard: guide hand tip moved to c+(48,52)m so it leaves "moves".
- hud: a done goal stays arrived during the finale (`pl.fin.is_some()`).
- finale_1138.sh: usage and timeout message name `finale_1138`.
- state.rs: `SOON_WHY` doc line back in place.
- env_only_in_dev: bans any `env::var(` / `var_os(` / `vars(` outside dev.rs, allowing platform.rs `HOME`. No other non-dev reads found.
- docs: SIGILS_BTNOFF / GALLERY / FX_T say "with SIGILS_BANK=50".
- 1137/shot.sh: real usage lines.

Not done: the fresh-save shot (dev knobs need a bank, which gifts), so the hand move is checked only on the "waiting" variant.

What to eyeball:
- Cast orb: finger off the text, on the rim.
- Level start with 3 charms: captions equal size.
- Win with 7-8 stamps and a bonus: gold ring clear of neighbours.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
