#!/bin/zsh
# usage: shoot.sh tag  -- Main with the wish thought, in hands 0/1/2
D=$(cd $(dirname $0) && pwd); B=$D/../../../target/debug/starshinesigils
for h in 0 1 2; do
  rm -f $D/$1-hand$h.png
  hyprctl dispatch "hl.dsp.exec_cmd(\"SIGILS_BANK=50 SIGILS_HAND=$h SIGILS_WANT=bok_choy SIGILS_SHOT=$D/$1-hand$h.png SIGILS_SHOT_AT=${AT:-4} SIGILS_SCREEN=main $B\", {workspace=\"special:shots silent\", float=true, size=\"390 844\"})" >/dev/null
  for i in {1..60}; do [ -f $D/$1-hand$h.png ] && break; sleep 1; done
  sleep 1
done
