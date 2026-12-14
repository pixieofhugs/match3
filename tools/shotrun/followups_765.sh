#!/usr/bin/env bash
# Shoots #765's State swaps, before and after, at 405x720 on the hidden special:shots workspace, silent.
# Usage: tools/shotrun/followups_765.sh BIN SUFFIX [OUT_DIR]   (shots land as NAME-SUFFIX.png; SHOTS=file picks other lines)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
bin=$(realpath "$1"); suf=$2
out=$(realpath -m "${3:-$root/design/shots/765}"); mkdir -p "$out"
base="SIGILS_BANK=50"
while IFS='|' read -r n e; do
  [ -n "$n" ] || continue
  home=$(mktemp -d); f="$out/$n-$suf.png"; rm -f "$f"
  hyprctl -q eval "hl.exec_cmd('env HOME=$home $base $e SIGILS_SHOT=$f SIGILS_SHOT_AT=${SHOT_AT:-12} $bin', { workspace = 'special:shots silent', float = true, size = '405 720' })"
  for _ in $(seq 60); do [ -s "$f" ] && break; sleep 1; done
  [ -s "$f" ] || echo "followups_765: $n timed out" >&2
done < "${SHOTS:-$root/tools/shotrun/followups_765.list}"
