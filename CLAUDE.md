# Starshine Sigils (match3)

## Agent skills

### Issue tracker

Issues live in GitHub Issues for pixieofhugs/match3, via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Bot Bros

Rules and gates come from the Bot Bros plugins; project values live in `.bros.toml`.
Hand back with the last line of `bros check` when you changed files (it returns at once, so give it no long timeout).

| Notes | Where |
|---|---|
| UI spec: read before building or changing any screen, HUD or popup | `design/ui/README.md` |
| Module rules: read before adding code to `core`, `meta` or `app` | `docs/adr/0003-game-modules.md` |
| Planning notes (`/foreman:planner-bot`) | `PRODUCT.md`, `ARCHITECTURE.md`, `GLOSSARY.md`, `docs/adr/`, `design/` |
