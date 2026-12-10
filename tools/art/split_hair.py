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
BOXES = {"l": (262, 180, 392, 296), "r": (452, 180, 600, 296)}
FACE = (350, 150, 498, 262)  # eyes, cheeks and mouth never count as hair

def hair_mask(rgba):
    rgb = rgba[..., :3].astype(np.float32) / 255
    mx, mn = rgb.max(-1), rgb.min(-1)
    sat = (mx - mn) / np.maximum(mx, 1e-6)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    purple = (b - g > 0.08) & (b > r * 0.9) & (sat > 0.18)  # lavender to navy; skin leans red, shirt shadows are grey
    dark_line = (mx < 0.35) & (b >= r * 0.8)  # line art inside the curls, not brown outlines
    m = (purple | dark_line) & (rgba[..., 3] > 8)
    # white highlights on the curls: pale pixels next to hair, above the collar line
    near = np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(15))) > 0
    pale = (mn > 0.72) & (rgba[..., 3] > 8)
    pale[262:] = False
    m |= near & pale
    img = Image.fromarray(m.astype(np.uint8) * 255)
    # close small gaps (highlights inside curls), then soften the edge by a pixel
    img = img.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MinFilter(5)).filter(ImageFilter.GaussianBlur(0.8))
    return np.asarray(img).astype(np.float32) / 255 * in_boxes(m.shape)

def in_boxes(shape):
    """1 inside the curl boxes and outside the face. Hard edges here are invisible: the curl layer covers
    them with the exact original pixels, and the game pins those edges still."""
    keep = np.zeros(shape, np.float32)
    for bx0, by0, bx1, by1 in BOXES.values():
        keep[by0:by1, bx0:bx1] = 1
    x0, y0, x1, y1 = FACE
    keep[y0:y1, x0:x1] = 0
    return keep

def fill(rgba, hole):
    """Fill `hole` (0..1) with the alpha-weighted average of nearby pixels, several blur radii coarse to fine."""
    src = rgba.astype(np.float32) / 255
    w = src[..., 3] * (1 - hole)
    out = src.copy()
    for radius in (8, 4, 2):  # box radius; three passes make each ~1.7x wider
        acc = np.zeros_like(src)
        for c in range(3):
            acc[..., c] = blur(src[..., c] * w, radius)
        den = blur(w, radius)
        col = acc[..., :3] / np.maximum(den, 1e-4)[..., None]
        a = blur(src[..., 3] * (1 - hole), radius) / np.maximum(blur(1 - hole, radius), 1e-4)
        h = hole[..., None]
        out[..., :3] = out[..., :3] * (1 - h) + col * h
        out[..., 3] = out[..., 3] * (1 - hole) + a * hole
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
        outfit = body.stem.removeprefix("body-")
        for side, (x0, y0, x1, y1) in BOXES.items():
            curl = rgba[y0:y1, x0:x1].copy()
            curl[..., 3] = (curl[..., 3] * m[y0:y1, x0:x1]).astype(np.uint8)
            Image.fromarray(curl).save(folder / f"curl-{outfit}-{side}.png", optimize=True)
        # pinned edges keep the original hair for a few pixels, so edge smoothing in the game shows no seam
        inset = np.asarray(Image.fromarray((in_boxes(m.shape) * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(9))) / 255
        # the hole reaches a few pixels past the curl so its outline leaves no ghost when it swings
        hole = Image.fromarray((m > 0.05).astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(9))
        hole = np.asarray(hole.filter(ImageFilter.GaussianBlur(1))).astype(np.float32) / 255 * inset
        Image.fromarray(fill(rgba, hole)).save(body, optimize=True)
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
