"""summary.py BUDGET_MS RUN.tsv...: the frame-time guard's table, and exit 1 if any screen and phase is over budget.

Each RUN.tsv line is "screen<TAB>phase<TAB>ms[<TAB>work ms]" (phase: in, idle, out). For each screen and phase, a run's worst
frame counts; the reported worst is the smallest of those across runs, so a one-off spike doesn't fail the guard.
"""
import statistics, sys
from collections import defaultdict

# a 1.2 s dwell logs ~70 frames at 60 fps and far more with vsync off; a bounce logs one or two
MIN_IDLE = 20


def summarise(runs):
    """runs: one list of (screen, phase, ms) per run -> {(screen, phase): (worst, median, frames)}."""
    worsts, alls = defaultdict(list), defaultdict(list)
    for run in runs:
        per = defaultdict(list)
        for screen, phase, ms in run:
            per[(screen, phase)].append(ms)
        for key, v in per.items():
            worsts[key].append(max(v))
            alls[key] += v
    # a key a run never reached (a tour that changed mid-run) still reports what the others saw
    return {k: (min(w), statistics.median(alls[k]), len(alls[k])) for k, w in worsts.items()}


def read(path):
    rows = []
    for line in open(path):
        screen, phase, ms = line.rstrip("\n").split("\t")[:3]  # a 4th column is the frame's work ms
        rows.append((screen, phase, float(ms)))
    return rows


def thin_screens(table, runs):
    return sorted({s for s, _ in table} - {s for (s, ph), v in table.items() if ph == "idle" and v[2] >= MIN_IDLE * runs})


def self_test():
    rows = summarise([[("Win", "in", 4.0), ("Win", "in", 30.0)], [("Win", "in", 5.0), ("Win", "in", 6.0)]])
    assert rows[("Win", "in")] == (6.0, 5.5, 4), rows  # run 1's 30 ms spike didn't repeat
    settled = [("A", "idle", 1.0)] * MIN_IDLE + [("B", "in", 1.0), ("B", "out", 1.0)]
    assert thin_screens(summarise([settled]), 1) == ["B"]  # 45 idle frames pass; in/out rows alone are thin


if __name__ == "__main__":
    self_test()
    budget, paths = float(sys.argv[1]), sys.argv[2:]
    table = summarise([read(p) for p in paths])
    over = 0
    print(f"{'screen':14}{'phase':7}{'worst ms':>9}{'median':>8}{'frames':>8}   ({len(paths)} runs, budget {budget:g} ms)")
    for (screen, phase), (worst, med, n) in sorted(table.items(), key=lambda kv: -kv[1][0]):
        bad = worst > budget
        over += bad
        print(f"{screen:14}{phase:7}{worst:9.1f}{med:8.1f}{n:8}{'   OVER' if bad else ''}")
    print(f"frame guard: {'FAIL' if over else 'PASS'} -- {over} of {len(table)} over {budget:g} ms")
    # a leg that bounces (#397) logs a few idle frames or none: every toured screen must settle for a dwell
    thin = thin_screens(table, len(paths))
    for s in thin:
        print(f"{s}: fewer than {MIN_IDLE} idle frames a run (the leg bounced or never settled)")
    print(f"idle check: {'FAIL' if thin else 'PASS'}")
    sys.exit(1 if over or thin else 0)
