#!/bin/sh
# Rebuild (fast when nothing changed) and launch the latest desktop build.
cd "$(dirname "$0")" || exit 1
if ! out=$(cargo build --release 2>&1); then
  notify-send "Starshine Sigils" "Build failed: $(printf '%s' "$out" | grep -m1 '^error')"
  exit 1
fi
exec ./target/release/starshinesigils
