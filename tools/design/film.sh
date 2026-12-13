#!/bin/bash
# film.sh <out.mp4> <start> <secs> <env...> : run the game hidden, dump raw frames, encode an mp4 (gl frames are bottom-up)
out=$1; start=$2; secs=$3; shift 3
D=$(mktemp -d /tmp/claude-1000/-home-pixieofhugs-Projects-match3/3ca6cede-54e0-4796-9964-ced0a54dc100/scratchpad/film.XXXX)
BIN=/home/pixieofhugs/Projects/match3/.claude/worktrees/design-cast/target/release/starshinesigils
hyprctl dispatch "hl.dsp.exec_cmd(\"env SIGILS_BANK=50 SIGILS_STEP=0.0333333 SIGILS_FILM=$D,$start,$secs $* $BIN\", {workspace=\"special:shots silent\", float=true, size=\"390 844\"})" >/dev/null
for i in $(seq 1200); do [ -s $D/fps ] && break; sleep 0.5; done
read w h < $D/size; fps=$(cat $D/fps)
sz=$((w*h*4)); cat $(for f in $(command ls $D/f*.rgba | sort); do [ $(stat -c%s $f) -eq $sz ] && echo $f; done) | ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s ${w}x${h} -r $fps -i - -vf "vflip,scale=390:-2,fps=30" -c:v libx264 -pix_fmt yuv420p -crf 20 "$out"
echo "$out ${w}x${h} fps=$fps frames=$(command ls $D/f*.rgba | wc -l)"; rm -rf $D
