#!/usr/bin/env bash
# PreToolUse(Bash): the repo is public. Refuse gh issue/PR text that carries memory links ([[name]]) or memory paths.
cmd=$(jq -r '.tool_input.command // empty')
grep -qE '\bgh +(issue|pr) +(create|edit|comment|review)\b|\bgh +api\b.*(issues|pulls|comments)' <<<"$cmd" || exit 0
text=$cmd
for f in $(grep -oE -- '--body-file[= ]+[^ ;&|]+' <<<"$cmd" | sed -E 's/^--body-file[= ]+//'); do
  [ -f "$f" ] && text+=$'\n'$(cat "$f")
done
if grep -qE '\[\[[^]]+\]\]|\.claude/projects/|/memory/[a-z0-9-]+\.md|MEMORY\.md' <<<"$text"; then
  echo "public-text: this repo is public. Take memory links ([[name]]) and memory paths out of the issue/PR text and say the fact in plain words." >&2
  exit 2
fi
exit 0
