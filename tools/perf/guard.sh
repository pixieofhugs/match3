#!/usr/bin/env bash
# Frame-time guard: tours every screen and transition off-screen and fails if any frame runs over budget.
# Usage: tools/perf/guard.sh [OUT_DIR]   (env: RUNS=3, BUDGET_MS=8)
# Each run walks app/src/tour.rs's TOUR with vsync off and logs every frame; summary.py keeps, per screen and
# phase, the worst frame each run saw, and reports the smallest of those: a hitch that repeats every run is real,
# a spike from some other program on the machine isn't.
# Needs Hyprland: windows open muted on the hidden special:shots workspace, one at a time so runs don't share the CPU.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out=$(realpath -m "${1:-$root/target/perf}")
runs=${RUNS:-3}
mkdir -p "$out"
cargo build -q --release --manifest-path "$root/Cargo.toml" -p starshinesigils
bin=$root/target/release/starshinesigils
for ((i = 1; i <= runs; i++)); do
  home=$out/home-$i; log=$out/run-$i.tsv
  rm -rf "$home" "$log"; mkdir -p "$home"
  # SIGILS_BANK must be a number: a path falls back to the real save
  hyprctl -q eval "hl.exec_cmd('env HOME=$home SIGILS_BANK=50 SIGILS_SCREEN=main SIGILS_FRAMES=$log $bin', { workspace = 'special:shots silent', float = true, size = '432 960' })"
  deadline=$((SECONDS + 300)) # a crash or a tour that stalls would wait forever
  until [ -s "$log" ] || [ $SECONDS -ge $deadline ]; do sleep 2; done
  if grep -q "$(printf '\tstall\t')" "$log" 2>/dev/null; then
    echo "guard: run $i stalled: $(grep "$(printf '\tstall\t')" "$log")" >&2; exit 1
  fi
  [ -s "$log" ] || { echo "guard: run $i wrote nothing in 5 min (crashed or hung; a stalled leg exits itself after 30 s)" >&2; pkill -xf "$bin" || true; exit 2; }
done
python3 "$here/summary.py" "${BUDGET_MS:-8}" "$out"/run-*.tsv
