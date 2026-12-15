#!/usr/bin/env bash
# Shoots the House rooms (#851 wardrobe, #852 record player) and the House with both awake, at 405x720 on the hidden
# special:shots workspace, silent. SIGILS_SWISH="i@t" uses tray item i t seconds in; each run takes its beats as
# SIGILS_SHOT="a.png@t,b.png@t"; SIGILS_STEP fixes the clock so the beats land on their frames.
# Usage: tools/shotrun/house_rooms.sh [wardrobe|records|house]...   (default: all three)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
run() { # out_dir, env, shots ("name@t,name@t")
  local out=$root/design/shots/$1 env=$2 shots="" last=""
  mkdir -p "$out"
  for s in ${3//,/ }; do rm -f "$out/${s%@*}.png"; shots="$shots${shots:+,}$out/${s%@*}.png@${s#*@}"; last=$out/${s%@*}.png; done
  # SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound
  hyprctl dispatch "hl.dsp.exec_cmd(\"env HOME=$(mktemp -d) SIGILS_BANK=50 $env SIGILS_SHOT=$shots $bin\", {workspace=\"special:shots silent\", float=true, size=\"405 720\"})" >/dev/null
  for _ in $(seq 60); do [ -s "$last" ] && break; sleep 1; done
  [ -s "$last" ] || echo "house_rooms: $1 timed out" >&2
}
for what in "${@:-wardrobe records house}"; do
  for w in $what; do
    case $w in
      # settled, the doors swinging shut (outside face), shut with the seam's light, opening on the new outfit, after
      wardrobe) run 851 "SIGILS_STEP=0.05 SIGILS_SCREEN=wardrobe SIGILS_SWISH=1@10" "settled@9,closing@10.2,shut@10.6,opening@11.15,after@13" ;;
      # settled on levels, a record dropping onto the platter (the arm lifted), the gold ring, after
      records) run 852 "SIGILS_STEP=0.05 SIGILS_SCREEN=records SIGILS_ROLE=1 SIGILS_SWISH=3@10" "settled@9,dropping@10.15,ring@10.45,after@13" ;;
      house) run 852 "SIGILS_SCREEN=house" "house@9" ;;
    esac
  done
done
