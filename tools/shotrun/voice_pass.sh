#!/usr/bin/env bash
# Shoots the voice pass's new lines for fit (#338): Main's longest wants and a hint, a FocusSetup poke, Create's
# heading, the Journal's longest asks, and the Barn's first hellos, on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/voice_pass.sh [OUT_DIR]   (default design/shots/voice-pass)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "${1:-$root/design/shots/voice-pass}"); mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
# SIGILS_BANK must be a number (a path falls back to the real save); bank runs make no sound. XP 30450 is level 29.
base="SIGILS_BANK=50"
# SIGILS_DAY moves today onto an ask (asks cycle in file order: the ask's row mod the count); the game's day rolls at 6am.
asks=$(grep -c '^ask:' "$root/assets/bumbleina.txt"); day=$(( $(date -u -d "$(date -d '6 hours ago' +%F)" +%s) / 86400 ))
ask_on() { row=$(grep '^ask:' "$root/assets/bumbleina.txt" | grep -n -F "$1" | cut -d: -f1); echo $(( ((row - 1 - day) % asks + asks) % asks )); }
for s in "main-want-flytrap:SIGILS_SCREEN=main SIGILS_WANT=venus_flytrap" "main-want-pitcher:SIGILS_SCREEN=main SIGILS_WANT=pitcher_plant" \
         "main-want-dragonfruit:SIGILS_SCREEN=main SIGILS_WANT=dragonfruit" "main-hint:SIGILS_SCREEN=main SIGILS_WANT=kale SIGILS_TAPS=149,520@8" \
         "focussetup-poke:SIGILS_SCREEN=focussetup SIGILS_TAPS=181,200@8" "create:SIGILS_SCREEN=create" \
         "journal-longest-ask:SIGILS_SCREEN=journal SIGILS_JOURNAL=4 SIGILS_DAY=$(ask_on "plant or flower outside")" \
         "journal-longest-ask-learn:SIGILS_SCREEN=journal SIGILS_JOURNAL=4 SIGILS_DAY=$(ask_on "learn lately")" \
         "barn-hen:SIGILS_XP=30450 SIGILS_BARN=50 SIGILS_SCREEN=barn SIGILS_SHOT_AT=6" \
         "barn-cow:SIGILS_XP=30450 SIGILS_BARN=50 SIGILS_SCREEN=barn SIGILS_TAPS=120,648@8 SIGILS_SHOT_AT=11"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=${SHOT_AT:-10} $e $bin', { workspace = 'special:shots silent', float = true, size = '390 844' })"
  for _ in $(seq 60); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "voice_pass: $n timed out" >&2
done
