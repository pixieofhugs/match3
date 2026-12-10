"""Cut a growth-stage sheet (one plant per row, stages left to right) into one square image per stage.
Usage: python split_stages.py OUT_DIR sheet.png [...]   (needs numpy + Pillow; ComfyUI's .venv has both)
       python split_stages.py --selftest
Writes OUT_DIR/<sheet>-r1-s1.png ... per row (top down) and figure (left to right)."""
import sys, pathlib
import numpy as np
from PIL import Image

def spans(img, gap=12, min_w=40, axis=0):
    """Ranges holding figures along x (axis=0) or y (axis=1): lines that differ from the corner background, split on gaps >= `gap`."""
    a = np.asarray(img.convert("RGB")).astype(int)
    bg = np.median(np.stack([a[0, 0], a[0, -1], a[-1, 0], a[-1, -1]]), axis=0)
    fg = (np.abs(a - bg).sum(axis=2) > 60).sum(axis=axis) > 3
    out, start, empty = [], None, 0
    for x, on in enumerate(list(fg) + [False] * gap):
        if on:
            start, empty = (x if start is None else start), 0
        elif start is not None:
            empty += 1
            if empty == gap:
                if x - gap - start + 1 >= min_w:
                    out.append((start, x - gap + 1))
                start = None
    return out, fg

def cut(img, pad=24):
    """One square crop per figure, on the sheet's own background colour."""
    a = np.asarray(img.convert("RGB")).astype(int)
    bg = tuple(int(v) for v in np.median(np.stack([a[0, 0], a[0, -1], a[-1, 0], a[-1, -1]]), axis=0))
    crops = []
    for x0, x1 in spans(img)[0]:
        rows = np.where((np.abs(a[:, x0:x1] - bg).sum(axis=2) > 60).sum(axis=1) > 2)[0]
        y0, y1 = rows[0], rows[-1] + 1
        side = max(x1 - x0, y1 - y0) + 2 * pad
        sq = Image.new("RGB", (side, side), bg)
        sq.paste(img.crop((x0, y0, x1, y1)), ((side - (x1 - x0)) // 2, side - pad - (y1 - y0)))  # feet on a shared baseline
        crops.append(sq)
    return crops

def rows(img):
    """Split the sheet into horizontal bands, one per plant."""
    return [img.crop((0, y0, img.width, y1)) for y0, y1 in spans(img, gap=20, axis=1)[0]]

def selftest():
    im = Image.new("RGB", (600, 400), (240, 235, 225))
    for top in (0, 200):
        for x0, w, h in ((40, 50, 60), (220, 90, 110), (400, 150, 170)):
            im.paste((40, 120, 40), (x0, top + 190 - h, x0 + w, top + 190))
    assert spans(im, axis=1)[0] == [(20, 190), (220, 390)], spans(im, axis=1)[0]
    band = rows(im)[1]
    assert spans(band)[0] == [(40, 90), (220, 310), (400, 550)], spans(band)[0]
    assert [len(cut(b)) for b in rows(im)] == [3, 3]
    print("ok")

if __name__ == "__main__":
    if sys.argv[1] == "--selftest":
        selftest(); sys.exit()
    out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    for f in map(pathlib.Path, sys.argv[2:]):
        counts = []
        for r, band in enumerate(rows(Image.open(f)), 1):
            crops = cut(band)
            for i, c in enumerate(crops, 1):
                c.save(out / f"{f.stem}-r{r}-s{i}.png")
            counts.append(len(crops))
        print(f"{f.name}: figures per row {counts}")
