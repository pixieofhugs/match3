#!/usr/bin/env bash
# SessionStart: the main checkout once drifted 746 commits behind master, so sessions read a stale CLAUDE.md and stale code.
# Fast-forward master when it is clean; otherwise report how far behind it is. stdout lands in the session's context.
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
[ "$(git branch --show-current 2>/dev/null)" = master ] || exit 0
timeout 10 git fetch -q origin master 2>/dev/null || exit 0
behind=$(git rev-list --count HEAD..origin/master)
[ "$behind" -gt 0 ] || exit 0
if git diff --quiet HEAD 2>/dev/null && git merge -q --ff-only origin/master 2>/dev/null; then
  echo "fresh-master: fast-forwarded this checkout by $behind commits to $(git log -1 --format=%h origin/master)."
else
  echo "fresh-master: this checkout is $behind commits behind origin/master and could not fast-forward (local edits, local commits or untracked files in the way). Read code with \`git show origin/master:<path>\` or work in a worktree off origin/master, and tell Molly."
fi
