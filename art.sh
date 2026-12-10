#!/usr/bin/env bash
# Opens ComfyUI (running on the desktop's GPU) in the laptop browser through an SSH tunnel.
# ComfyUI listens only on the desktop's localhost, so the tunnel is the only way in.
set -euo pipefail
if ! curl -s -o /dev/null --max-time 1 http://127.0.0.1:8188; then
  ssh -fNT -o ExitOnForwardFailure=yes -L 8188:127.0.0.1:8188 desktop
fi
xdg-open http://127.0.0.1:8188 >/dev/null 2>&1 &
echo "ComfyUI: http://127.0.0.1:8188  (stop the tunnel: pkill -f 'L 8188:127.0.0.1:8188')"
