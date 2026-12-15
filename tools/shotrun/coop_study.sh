#!/usr/bin/env bash
# Open the interactive, memory-only coop study. The Focus preview advances 20, 12, then 18 minutes.
set -eu
cd "$(dirname "$0")/../.."
SIGILS_BANK=50 SIGILS_SCREEN=house SIGILS_RES=coop cargo run -q -p starshinesigils
