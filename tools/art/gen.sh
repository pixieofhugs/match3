#!/bin/bash
# Run a batch of ComfyUI jobs on the desktop GPU and pull the results back.
# Usage: gen.sh jobs.json outdir [input.png ...]
#   jobs.json: list of {name, prompt, neg, init?, mask?, denoise?, seed, n, w?, h?} (see comfy_gen.py)
#   input.png: guides/masks the jobs name in "init"/"mask"; uploaded to the desktop's ComfyUI/input first.
# Outputs land in outdir as <name>_0000N_.png. Job names must be unique across the session: the pull matches
# by name prefix, so "pr1ba" would also pull an older "pr1ba..." run.
set -euo pipefail
jobs=$1; out=$2; shift 2
here=$(dirname "$0")
[ $# -gt 0 ] && scp -q "$@" desktop:Projects/ComfyUI/input/
scp -q "$here/comfy_gen.py" "$jobs" desktop:/tmp/
ssh desktop "cd /tmp && python3 comfy_gen.py $(basename "$jobs")" >/dev/null
mkdir -p "$out"
for n in $(python3 -c "import json,sys; print(' '.join(j['name'] for j in json.load(open(sys.argv[1]))))" "$jobs"); do
  scp -q "desktop:Projects/ComfyUI/output/${n}_*" "$out/"
done
\ls "$out" | wc -l
