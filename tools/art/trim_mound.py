"""One-off (#560): cut the painted grass mound (and its black outline) out of the Barn animal PNGs, so the coded ground
stays put while the animal hops. Usage: python trim_mound.py app/art/barn/cow.png [...]   (needs numpy + Pillow)
Floods up from the lowest painted rows through everything except the animal's own colours and the outline hugging
them, so it stops at the legs; then drops the specks and green islands (flowers) the flood cannot reach.
Check each result by eye: a dark-legged animal (the hen) is eaten, keep it on a crop row."""
import sys
from collections import deque
import numpy as np
from PIL import Image

def grow(m, n):
    for _ in range(n):
        s = m.copy()
        s[1:] |= m[:-1]; s[:-1] |= m[1:]; s[:, 1:] |= m[:, :-1]; s[:, :-1] |= m[:, 1:]
        m = s
    return m

def flood(ok, seeds):
    """The 4-connected part of `ok` reached from `seeds`."""
    seen = np.zeros_like(ok)
    todo = deque(seeds)
    while todo:
        y, x = todo.pop()
        if 0 <= y < ok.shape[0] and 0 <= x < ok.shape[1] and ok[y, x] and not seen[y, x]:
            seen[y, x] = True
            todo.extend(((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)))
    return seen

def trim(path, keep=7, speck=700):
    a = np.array(Image.open(path).convert("RGBA"))
    r, g, b, op = (a[..., i].astype(int) for i in range(4))
    op = op > 128
    green = op & (g > r + 15) & (g > b + 15)
    dark = op & (r + g + b < 150)
    leg = op & ~green & ~dark & ~grow(~op, 2)  # not the 1px pale matte rim round the picture
    core = ~grow(~leg, 1)
    ok = op & ~grow(core, keep)  # keep: px of outline left around the animal
    rows = np.flatnonzero(op.any(axis=1))[-8:]  # seed from the last rows: the very last may be only matte
    cut = flood(ok, [(y, x) for y in rows for x in range(ok.shape[1]) if ok[y, x]])
    rest = op & ~cut
    for y, x in zip(*np.nonzero(rest)):  # specks: small islands left of the mound, e.g. flowers
        if rest[y, x]:
            island = flood(rest, [(y, x)])
            if island.sum() < speck or (island & green).sum() > island.sum() / 3:
                cut |= island
            rest &= ~island
    a[cut, 3] = 0
    Image.fromarray(a).save(path)
    print(path, int(cut.sum()), "px cut")

if __name__ == "__main__":
    for p in sys.argv[1:]:
        trim(p)
