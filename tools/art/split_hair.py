"""Split Bumbleina's two side curls out of each body image into their own layers.
  uv run --no-project --with pillow --with numpy python tools/art/split_hair.py app/art/bumbleina [debug.png]
For each body-<outfit>.png it writes curl-<outfit>-l.png / -r.png (cropped to BOXES) and rewrites the body
with the curls removed and the hole filled from the surrounding colours, so a swaying curl never reveals a
ghost of itself. Re-running is safe: originals are kept as body-<outfit>.orig.png. See design/bumbleina-rig.md."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageFilter

# (x0, y0, x1, y1) in body pixels; app/src/bumbleina.rs uses the same corners
BOXES = {"l": (262, 180, 392, 306), "r": (452, 180, 600, 306)}
CLOSE = 9  # widest highlight gap inside a curl below the chin
FACE = (350, 150, 498, 262)  # eyes, cheeks and mouth never count as hair
FEATHER = 10  # rows the curl fades in below FACE, so its chin-line edge is not a hard step

def hair_mask(rgba):
    rgb = rgba[..., :3].astype(np.float32) / 255
    mx, mn = rgb.max(-1), rgb.min(-1)
    sat = (mx - mn) / np.maximum(mx, 1e-6)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    purple = (b - g > 0.08) & (b > r * 0.9) & (sat > 0.18)  # lavender to navy; skin leans red, shirt shadows are grey
    dark_line = (mx < 0.35) & (b >= r * 0.8)  # line art inside the curls, not brown outlines
    # below the chin the clothes have purples and dark lines too: there hair is the bluer violet (the prince
    # collar is redder); dark lines there are dropped below
    purple[262:] &= ((g > r * 0.7) & (b - g > 0.16) & (mx > 0.45))[262:]  # navy collar is darker than any hair here
    dark_line[262:] = False  # dark lines down there are collar, strap and shoulder outlines; hair edges are purple
    # below the chin teal (overall straps) is never hair; grow it so its dark outline goes too
    teal = (g > b * 0.9) & (g > r + 0.06) & (mx > 0.1)
    teal = np.asarray(Image.fromarray(teal.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(5))) > 0
    purple[262:] &= ~teal[262:]
    m = (purple | dark_line) & (rgba[..., 3] > 8)
    # white highlights on the curls: above the chin, pale pixels next to hair; below it (white collar and
    # shirt) only pale pixels the hair closes around, so the collar edge stays in the body
    hair = Image.fromarray(m.astype(np.uint8) * 255)
    near = np.asarray(hair.filter(ImageFilter.MaxFilter(15))) > 0
    near[262:] = (np.asarray(hair.filter(ImageFilter.MaxFilter(CLOSE)).filter(ImageFilter.MinFilter(CLOSE))) > 0)[262:]
    pale = (mn > 0.72) & (rgba[..., 3] > 8)
    # below the chin a highlight has hair under it too; pale with none beneath is the collar or shirt
    under = np.zeros_like(purple)
    for k in range(1, 11):
        under[:-k] |= purple[k:]
    pale[262:] &= under[262:]
    m |= near & pale
    img = Image.fromarray(m.astype(np.uint8) * 255)
    # close small gaps (highlights inside curls), then soften the edge by a pixel
    img = img.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MinFilter(5)).filter(ImageFilter.GaussianBlur(0.8))
    soft = np.asarray(img).astype(np.float32) / 255 * in_boxes(m.shape)
    soft *= hanging(soft > 0.05)
    # an opening drops the thin clothing outlines and slivers that touch the hanging curl
    solid = Image.fromarray((soft > 0.05).astype(np.uint8) * 255).filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(5))
    soft[262:] *= (np.asarray(solid) > 0)[262:]
    return soft

def hanging(m):
    """Below the chin, only hair that hangs from the curls above it; purple bits of the outfit stay put."""
    seed = m & (np.arange(m.shape[0]) < 262)[:, None]
    while True:
        grown = np.asarray(Image.fromarray(seed.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(3))) > 0
        grown &= m
        if (grown == seed).all():
            return seed
        seed = grown

def in_boxes(shape):
    """1 inside the curl boxes and outside the face, fading in over FEATHER rows below it. Other hard edges here
    are invisible: the curl layer covers them with the exact original pixels, and the game pins those edges still."""
    keep = np.zeros(shape, np.float32)
    for bx0, by0, bx1, by1 in BOXES.values():
        keep[by0:by1, bx0:bx1] = 1
    x0, y0, x1, y1 = FACE
    keep[y0:y1, x0:x1] = 0
    for k in range(FEATHER):  # alpha ramp, not a step, along the bottom of the face notch
        keep[y1 + k, x0:x1] *= (k + 1) / (FEATHER + 1)
    return keep

def fill(rgba, hole, known):
    """Fill `hole` (0..1) from the `known` pixels nearby: the alpha-weighted average at the smallest blur radius
    that reaches any. Where none reach, the curl hangs over empty background, so the fill is transparent."""
    src = rgba.astype(np.float32) / 255
    w = src[..., 3] * known
    col, a = np.zeros_like(src[..., :3]), np.zeros_like(w)
    done = np.zeros(w.shape, bool)
    for radius in (2, 4):  # box radius; three passes reach ~3x it, so the fill stays near the figure
        den = blur(known, radius)
        new = (den > 0.05) & ~done
        wsum = np.maximum(blur(w, radius), 1e-4)
        for c in range(3):
            col[..., c][new] = (blur(src[..., c] * w, radius) / wsum)[new]
        a[new] = (blur(w, radius) / np.maximum(den, 1e-4))[new]
        done |= new
    a = np.clip((a - 0.6) / 0.3, 0, 1)  # clothes stay solid, and no faint smudge spreads into the background
    h = hole[..., None]
    out = src * (1 - h) + np.concatenate([col, a[..., None]], -1) * h
    return (out.clip(0, 1) * 255 + 0.5).astype(np.uint8)

def blur(a, radius):
    """Three box blurs ~ a gaussian (Pillow cannot blur float images)."""
    a = a.astype(np.float32)
    for _ in range(3):
        for axis in (0, 1):
            c = np.cumsum(np.pad(a, [(radius + 1, radius)] if axis == 0 and a.ndim == 1 else
                                 [((radius + 1, radius) if i == axis else (0, 0)) for i in range(a.ndim)], mode="edge"), axis=axis)
            hi = np.take(c, np.arange(2 * radius + 1, c.shape[axis]), axis=axis)
            lo = np.take(c, np.arange(0, c.shape[axis] - 2 * radius - 1), axis=axis)
            a = (hi - lo) / (2 * radius + 1)
    return a

def main(folder, debug=None):
    folder = Path(folder)
    sheets = []
    for body in sorted(folder.glob("body-*.png")):
        if body.name.endswith(".orig.png"):
            continue
        orig = body.with_suffix(".orig.png")
        if not orig.exists():
            orig.write_bytes(body.read_bytes())
        rgba = np.asarray(Image.open(orig).convert("RGBA"))
        m = hair_mask(rgba)
        alpha = rgba[..., 3]
        near = np.asarray(Image.fromarray((m > 0.05).astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(9))) > 0
        # the curl's see-through rim against empty background has nothing behind it: cut it whole into the curl
        m[near & (alpha < 250) & (in_boxes(m.shape) > 0)] = 1
        outfit = body.stem.removeprefix("body-")
        for side, (x0, y0, x1, y1) in BOXES.items():
            curl = rgba[y0:y1, x0:x1].copy()
            curl[..., 3] = (curl[..., 3] * m[y0:y1, x0:x1]).astype(np.uint8)
            Image.fromarray(curl).save(folder / f"curl-{outfit}-{side}.png", optimize=True)
        # pinned edges keep the original hair for a few pixels, so edge smoothing in the game shows no seam
        inset = np.asarray(Image.fromarray((in_boxes(m.shape) * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(9))) / 255
        # the hole is only what the curl layer holds; it never reaches into collar or shirt the curl doesn't cover
        hole = np.minimum((m > 0.05) * inset, m * m)  # error m²(1-m) stays under 15%
        hole[FACE[3]:FACE[3] + FEATHER, FACE[0]:FACE[2]] = 0  # the feathered rows keep the body's own hair beneath
        out = fill(rgba, hole, (m <= 0.05).astype(np.float32))
        out[..., 3] = (out[..., 3] * (1 - hole * (alpha < 250))).astype(np.uint8)  # empty behind the curl's edge
        Image.fromarray(out).save(body, optimize=True)
        if debug:
            d = rgba.copy()
            d[..., 0] = np.maximum(d[..., 0], (m * 255).astype(np.uint8))
            sheets.append(Image.fromarray(d).crop((230, 130, 630, 340)))
    if debug:
        sheet = Image.new("RGBA", (400, 210 * len(sheets)), (20, 10, 42, 255))
        for i, s in enumerate(sheets):
            sheet.alpha_composite(s, (0, 210 * i))
        sheet.resize((800, 420 * len(sheets))).save(debug)

if __name__ == "__main__":
    main(*sys.argv[1:])
