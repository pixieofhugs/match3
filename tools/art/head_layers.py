"""Bumbleina's head as layers: bald bodies, hair pieces, face frames. See design/bumbleina-rig.md.
  uv run --no-project --with pillow --with numpy --with scipy python tools/art/head_layers.py <cmd> ...
  body   <art> <outfit> <band.png> <band-alpha.png> <zone.png>   bald body-<outfit>.png, head zone left empty
  bob    <art> <zone.png>                                 her original bob as hair-bob.png (curls stay separate)
  hair   <inpaint.png> <style-mask.png> <zone.png> <out>  cut a hair piece from hair painted onto the bald head
  face   <art> <blink.png> <talk.png> <eyes-mask.png> <mouth-mask.png>   eyes-closed.png and mouth-open.png
The head zone is everything above her chin line that a hair piece owns: skull, forehead, ears and hair. Bodies
leave it empty and each hair piece brings its own, so no bald scalp can show around a smaller hairstyle."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage

CHIN = 268  # rows below this belong to the outfit (design/bumbleina-rig.md)
BAND_END = 312  # bottom of the repainted strip under the chin (band mask rows 264-306, plus its blur)
EYES_AT, MOUTH_AT = (346, 158), (393, 215)  # app/src/bumbleina.rs uses the same corners
EYES_SIZE, MOUTH_SIZE = (158, 76), (74, 48)

def load(p, mode="RGBA"):
    return np.asarray(Image.open(p).convert(mode)).astype(np.float32) / 255

def save(a, p):
    if a.shape[-1] == 4:
        a = a.copy()
        a[a[..., 3] < 1 / 255, :3] = 0  # invisible pixels compress to nothing
    Image.fromarray((np.clip(a, 0, 1) * 255).round().astype(np.uint8)).save(p)

def zone(p):
    """Head zone weight: the hair-inpaint mask above the chin line, soft edges kept."""
    z = load(p, "L")
    z[CHIN:] = 0
    return z

def body(art, outfit, band_p, band_alpha_p, zone_p):
    """band_p: body-<outfit>.orig.png with the bald head pasted above the chin and the strip below it
    (where the old bob hung by her neck) repainted without hair; band_alpha_p: its BiRefNet mask."""
    out = load(band_p)
    orig_a = load(Path(art) / f"body-{outfit}.orig.png")[..., 3]
    band_a = load(band_alpha_p, "L")
    out[..., 3] = np.where(np.arange(len(orig_a))[:, None] < BAND_END, band_a, orig_a)
    out[..., 3] *= zone(zone_p) < 0.99  # stay solid under the hair piece's soft edge, or the backdrop shows through
    save(out, Path(art) / f"body-{outfit}.png")

def bob(art, zone_p):
    sys.path.insert(0, str(Path(__file__).parent))
    from split_hair import hair_mask  # the swaying curls, which stay their own layers
    orig = load(Path(art) / "body-dress.orig.png")
    a = orig[..., 3] * zone(zone_p) * (1 - hair_mask((orig * 255).astype(np.uint8)))
    save(np.dstack([orig[..., :3], a]), Path(art) / "hair-bob.png")

def hair(inpaint_p, style_p, zone_p, out):
    rgb = load(inpaint_p, "RGB")
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    mx, mn = rgb.max(-1), rgb.min(-1)
    green = (g > r + 0.12) & (g > b + 0.05)
    z = zone(zone_p) * ~green
    # below the chin only hair counts: the inpaint may have redrawn the outfit there
    sat = (mx - mn) / np.maximum(mx, 1e-6)
    purple = (b - g > 0.06) & (b > r * 0.9) & (sat > 0.12)
    line = (mx < 0.4) & (b >= r * 0.8) & ndimage.binary_dilation(purple, iterations=3)  # hair outlines, not dark cloth
    strands = (purple | line) & (load(style_p, "L") > 0.5) & ~green
    strands = ndimage.binary_closing(strands, iterations=2)
    strands[:CHIN] = False
    # keep the head and what grows from it; sparkles and stray specks are small islands
    lab, _ = ndimage.label(strands | (z > 0.02))
    sizes = np.bincount(lab.ravel())
    big = sizes > 4000
    big[0] = False
    keep = big[lab]
    z *= keep
    strands &= keep
    a = np.maximum(z, ndimage.gaussian_filter(strands.astype(np.float32), 0.8))
    rgb[..., 1] = np.minimum(g, np.maximum(r, b))  # no green fringe
    save(np.dstack([rgb, a]), out)
    print(out)

def face(art, blink_p, talk_p, eyes_p, mouth_p):
    for src, mask, at, size, name in [(blink_p, eyes_p, EYES_AT, EYES_SIZE, "eyes-closed.png"),
                                      (talk_p, mouth_p, MOUTH_AT, MOUTH_SIZE, "mouth-open.png")]:
        (x, y), (w, h) = at, size
        img = load(src, "RGB")[y:y + h, x:x + w]
        a = ndimage.gaussian_filter(load(mask, "L"), 2)[y:y + h, x:x + w]
        save(np.dstack([img, a]), Path(art) / name)

if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    {"body": body, "bob": bob, "hair": hair, "face": face}[cmd](*args)
