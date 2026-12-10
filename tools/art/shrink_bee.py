"""Palette-quantise Bumbleina's embedded rig PNGs in place, alpha kept (#23).

Run after split_hair.py, which rewrites the bodies and curls as full RGBA.
Each run is lossy, so run it once on fresh art, not on its own output.
imagequant is libimagequant, pngquant's engine:
  uv run --no-project --with pillow --with imagequant python tools/art/shrink_bee.py
"""
import pathlib
from PIL import Image, ImageFilter
import imagequant

FOLDER = pathlib.Path(__file__).resolve().parents[2] / "app/art/bumbleina"
EDGE = 64  # palette slots for the colour under alpha 0 beside visible pixels

for path in sorted(FOLDER.glob("*.png")):
    if path.name.endswith(".orig.png"):
        continue
    im = Image.open(path).convert("RGBA")
    q = imagequant.quantize_pil_image(im, dithering_level=1.0, max_colors=256 - EDGE)
    rgba = q.getpalette("RGBA")[: 4 * (256 - EDGE)]
    pal = [c for i in range(len(rgba) // 4) for c in rgba[4 * i : 4 * i + 3]]
    trns = rgba[3::4]
    pal += [0] * (3 * (256 - EDGE) - len(pal))
    trns += [255] * (256 - EDGE - len(trns))
    q = Image.frombytes("P", q.size, q.tobytes())
    # the game's linear filtering blends in the colour under alpha 0 next to visible pixels,
    # so those keep their source colour, or cut edges (the curl holes) show a dark seam
    a = im.getchannel("A")
    near = a.point(lambda v: 255 if v else 0).filter(ImageFilter.MaxFilter(3))
    A, N, Q, P = a.load(), near.load(), q.load(), im.load()
    w, h = im.size
    edge = [(x, y) for y in range(h) for x in range(w) if A[x, y] == 0 and N[x, y]]
    if edge:
        strip = Image.new("RGB", (len(edge), 1))
        strip.putdata([P[x, y][:3] for x, y in edge])
        e = strip.quantize(EDGE, method=Image.Quantize.MEDIANCUT)
        pal += e.getpalette()[: 3 * EDGE]
        trns += [0] * EDGE
        E = e.load()
        for i, (x, y) in enumerate(edge):
            Q[x, y] = 256 - EDGE + E[i, 0]
    if 0 in trns:  # everything further out shares one clear slot, which compresses well
        zero = trns.index(0)
        for y in range(h):
            for x in range(w):
                if A[x, y] == 0 and not N[x, y]:
                    Q[x, y] = zero
    q.putpalette((pal + [0] * 768)[:768])
    before = path.stat().st_size
    q.save(path, optimize=True, transparency=bytes((trns + [255] * 256)[:256]))
    print(f"{path.name}: {before} -> {path.stat().st_size}")
