"""#672: cut the 7 chibi Bumbleina activities #599 left out, same cut + rose relight as chibi_599.py.
Usage: uv run --with pillow --with numpy --with scipy python tools/art/chibi_672.py [CONCEPT_DIR]
Writes app/art/bumbleina/chibi/<screen>-<outfit>.png and design/shots/672/contact-sheet*.png.
To swap a take, change its number in PICKS and rerun."""
import os
import sys
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(__file__))
from chibi_599 import SRC, OUT, ROOT, OUTFITS, cutout, relight, sheet

SHOTS = os.path.join(ROOT, 'design/shots/672')
BUST = 0.75  # settings: top 75% of the figure (head and shoulders), hard cut like Kitchen's waist crop
# screen: (concept, {outfit: take})
PICKS = {
    'bloom':        ('bloom_proud',   {'girl': 1, 'neutral': 1, 'boy': 1}),
    'focus-setup':  ('focus_setup',   {'girl': 4, 'neutral': 4, 'boy': 4}),
    'out-of-moves': ('out_of_moves',  {'girl': 4, 'neutral': 1, 'boy': 1}),
    'win':          ('win_wave',      {'girl': 1, 'neutral': 1, 'boy': 1}),
    'settings':     ('settings_bust', {'girl': 4, 'neutral': 4, 'boy': 4}),
    'create':       ('create_pose',   {'girl': 1, 'neutral': 1, 'boy': 1}),
    'starter-gift': ('starter_gift',  {'girl': 2, 'neutral': 4, 'boy': 1}),
}
# (screen, outfit): polygon in cutout() pixels to clear after the cut
ERASE = {
    ('bloom', 'girl'): [(550, 563), (562, 556), (575, 552), (590, 543), (700, 540), (700, 660), (578, 660),
                        (579, 630), (577, 610), (570, 597), (562, 588), (552, 581)],  # loose star + grey smear fused to the cup
}

def main():
    os.makedirs(SHOTS, exist_ok=True)
    made = []
    for screen, (concept, takes) in PICKS.items():
        for o in OUTFITS:
            p = f'{OUT}/{screen}-{o}.png'
            im = cutout(f'{SRC}/cv_{concept}_{o}_{takes[o]:05d}_.png')
            if (screen, o) in ERASE:
                a = im.getchannel('A'); ImageDraw.Draw(a).polygon(ERASE[screen, o], fill=0); im.putalpha(a)
            relight(im, p)
            made.append(p)
            if screen == 'settings':
                im = Image.open(p)
                im.crop((0, 0, im.width, 24 + round((im.height - 48) * BUST))).save(p)
    blank = f'{SHOTS}/.blank.png'  # sheet() wraps at 9 columns: pad each outfit's 7 to a row of 9
    Image.new('RGBA', (1, 1)).save(blank)
    order = [p for o in OUTFITS for p in [f'{OUT}/{s}-{o}.png' for s in PICKS] + [blank] * 2]
    sheet(order, '#1e1448', f'{SHOTS}/contact-sheet.png')
    sheet(order, '#f4eefc', f'{SHOTS}/contact-sheet-light.png')
    os.remove(blank)
    assert len(made) == 21 and all(Image.open(p).mode == 'RGBA' for p in made)

if __name__ == '__main__':
    main()
