#!/usr/bin/env bash
# Shoots the Close/Back lockets (#431) on the hidden special:shots workspace. Usage: locket_btn.sh BIN OUT_DIR
set -eu
bin=$1; out=$(realpath -m "$2"); mkdir -p "$out"
for s in "settings:SIGILS_SCREEN=settings" "levelstart:SIGILS_SCREEN=levelstart" "potsheet:SIGILS_SCREEN=potsheet SIGILS_MINT=3" "create:SIGILS_SCREEN=settings SIGILS_TAPS=200,490@3" "stats:SIGILS_STATS=1"; do
  n=${s%%:*}; e=${s#*:}; home=$(mktemp -d); rm -f "$out/$n.png"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 $e SIGILS_SHOT=$out/$n.png SIGILS_SHOT_AT=6 $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 40); do [ -s "$out/$n.png" ] && break; sleep 1; done
  [ -s "$out/$n.png" ] || echo "locket_btn: $n timed out" >&2
done
