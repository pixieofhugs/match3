"""#599: cut the chibi Bumbleina concepts into game sprites, relit with the rose line (bible §2).
Usage: uv run --with pillow --with numpy --with scipy python tools/art/chibi_599.py [CONCEPT_DIR]
Writes app/art/bumbleina/chibi/<screen>-<outfit>.png (+ kitchen-<outfit>-waist.png) and the contact sheets.
To swap a take, change its number in PICKS and rerun."""
import os
import subprocess
import sys
import tempfile
import numpy as np
from PIL import Image
from scipy import ndimage as nd

SRC = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser('~/Projects/art/bumbleina-chibi-concepts/outfits')
ROOT = os.path.join(os.path.dirname(__file__), '..', '..')
OUT = os.path.join(ROOT, 'app/art/bumbleina/chibi')
SHOTS = os.path.join(ROOT, 'design/shots/599')
ROSE = 'ff6f91'  # GEMS[ROSE] in app/src/jewel.rs
WAIST = 0.64  # Kitchen: top 64% of the figure, sunk into the pot
# screen: (concept, {outfit: take})
PICKS = {
    'main':       ('main_hello',   {'girl': 4, 'neutral': 4, 'boy': 1}),
    'focus-run':  ('focus_run',    {'girl': 2, 'neutral': 2, 'boy': 2}),
    'focus-done': ('focus_done',   {'girl': 2, 'neutral': 2, 'boy': 1}),
    'reunion':    ('reunion_hug',  {'girl': 3, 'neutral': 3, 'boy': 3}),
    'feed':       ('feed_eat',     {'girl': 3, 'neutral': 3, 'boy': 3}),
    'garden':     ('garden_water', {'girl': 3, 'neutral': 3, 'boy': 4}),
    'kitchen':    ('kitchen_stir', {'girl': 2, 'neutral': 2, 'boy': 2}),
    'bank-empty': ('bank_empty',   {'girl': 2, 'neutral': 1, 'boy': 2}),
    'break-over': ('break_over',   {'girl': 4, 'neutral': 4, 'boy': 4}),
}
OUTFITS = ('girl', 'neutral', 'boy')
SHADOWS = {'cv_bank_empty_neutral_00001_'}  # floor shadow touching a shoe: dropped by its colour

def cutout(path):
    """Flood the background from the edges, keep the largest piece, fill its holes."""
    rgb = np.asarray(Image.open(path).convert('RGB')).astype(float)
    border = np.concatenate([rgb[0], rgb[-1], rgb[:, 0], rgb[:, -1]])
    bg = np.median(border, axis=0)
    dist = np.linalg.norm(rgb - bg, axis=2)
    lab, _ = nd.label(dist < 28)
    edge_labels = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))
    outside = np.isin(lab, edge_labels[edge_labels > 0])
    lab, n = nd.label(~outside)
    sizes = nd.sum(np.ones_like(lab), lab, range(1, n + 1))
    fig = nd.binary_fill_holes(lab == 1 + int(np.argmax(sizes)))
    if os.path.basename(path)[:-4] in SHADOWS:  # the bottom rows are shadow: drop its colour from the lowest 15%
        ys = np.nonzero(fig.any(1))[0]
        low = np.zeros_like(fig); low[ys[-1] - int(0.03 * (ys[-1] - ys[0])):] = True
        shade = np.median(rgb[low & fig], axis=0)
        low[ys[-1] - int(0.15 * (ys[-1] - ys[0])):] = True
        fig &= ~(low & (np.linalg.norm(rgb - shade, axis=2) < 60))
        lab, n = nd.label(fig)
        fig = lab == 1 + int(np.argmax(nd.sum(fig, lab, range(1, n + 1))))
    # Opaque inside: paper-white wing panes can't be told from white coats by colour (tried: coats went pink-glassy).
    # shortcut: wings keep their painted pale tint, not alpha; a hand wing mask per pose would make them see-through.
    a = nd.gaussian_filter(fig.astype(float), 0.6) * fig  # soften the flood's stair-step edge
    ys, xs = np.nonzero(fig)
    box = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1)
    im = Image.fromarray(np.dstack([rgb, a * 255]).astype(np.uint8), 'RGBA')
    return im.crop(box)

def relight(im, out):
    with tempfile.NamedTemporaryFile(suffix='.png') as t:
        im.save(t.name)
        subprocess.run([sys.executable, os.path.join(ROOT, 'tools/art/relight.py'), '--png', t.name, ROSE, out, 'line'], check=True)

def sheet(paths, bg, out, cell=220):
    ims = [Image.open(p) for p in paths]
    rows = (len(ims) + 8) // 9
    s = Image.new('RGBA', (cell * 9, cell * rows), bg)
    for i, im in enumerate(ims):
        im = im.copy(); im.thumbnail((cell - 8, cell - 8))
        x, y = (i % 9) * cell + (cell - im.width) // 2, (i // 9) * cell + cell - 4 - im.height  # feet on one baseline
        s.alpha_composite(im, (x, y))
    s.convert('RGB').save(out)

def main():
    os.makedirs(OUT, exist_ok=True); os.makedirs(SHOTS, exist_ok=True)
    made = []
    for screen, (concept, takes) in PICKS.items():
        for o in OUTFITS:
            fig = cutout(f'{SRC}/cv_{concept}_{o}_{takes[o]:05d}_.png')
            p = f'{OUT}/{screen}-{o}.png'
            relight(fig, p)
            made.append(p)
            if screen == 'kitchen':
                full = Image.open(p)  # hard cut of the relit figure, so the crop line has no glow (it sits on the rim)
                full.crop((0, 0, full.width, 24 + round((full.height - 48) * WAIST))).save(f'{OUT}/kitchen-{o}-waist.png')
    order = [f'{OUT}/{s}-{o}.png' for o in OUTFITS for s in PICKS]  # one row per outfit
    sheet(order, '#1e1448', f'{SHOTS}/contact-sheet.png')
    sheet(order, '#f4eefc', f'{SHOTS}/contact-sheet-light.png')
    assert len(made) == 27 and all(Image.open(p).mode == 'RGBA' for p in made)

if __name__ == '__main__':
    main()
