"""Split Bumbleina's right arm (screen-left) out of a body image so it can wave. Dress first.
  uv run --no-project --with pillow --with numpy --with scipy python tools/art/split_arm.py prep  app/art/bumbleina dress work/
  ...run rig.py paint on work/arm-in.png with work/arm-mask.png, then rig.py alpha on the pick (desktop)...
  uv run --no-project --with pillow --with numpy --with scipy python tools/art/split_arm.py finish app/art/bumbleina dress work/ inpainted.png alpha.png
prep writes arm-in.png (RGB of the uncut body) and arm-mask.png (white = the shoulder end of the arm, grown a few px) for the inpaint.
finish writes arm-<outfit>.png and cap-<outfit>.png (both cropped to ARM_BOX). The game draws body, then the turned arm,
then the cap (the sleeve cuff, cut from the uncut art) on top, so at rest she is the original picture. It also rewrites body-<outfit>.png as the inpainted body. The uncut body is kept as body-<outfit>.noarm-orig.png.
See design/bumbleina-rig.md."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage as ndi

ARM_BOX = (80, 370, 345, 560)  # x0, y0, x1, y1 in body pixels
PIVOT = (314, 396)             # shoulder, in body pixels; hidden under the puffed sleeve
SHOULDER_X = 290               # only the arm right of this has dress behind it; left of it is empty background
GROW = 4                       # px the inpaint mask reaches past the arm, to swallow its outline

def arm_mask(rgba):
    r, g, b, al = (rgba[..., i].astype(int) for i in range(4))
    x0, y0, x1, y1 = ARM_BOX
    box = np.zeros(al.shape, bool)
    box[y0:y1, x0:x1] = True
    opaque = (al > 128) & box
    skin = opaque & (g - b >= 0) & (r >= 225) & (r - g <= 50)
    skin[:, :165] = opaque[:, :165] & (np.arange(al.shape[0]) < 550)[:, None]  # the hand is pinker
    skin = ndi.binary_opening(ndi.binary_closing(skin, np.ones((5, 5))), np.ones((3, 3)))
    lab, n = ndi.label(skin)
    skin = lab == 1 + np.argmax(ndi.sum(skin, lab, range(1, n + 1)))
    # the shaded underside next to the cuff and bow is arm too; blue cuff and navy bow never are
    shade = opaque & (r > g + 10) & (g >= b - 5) & (r > 170) & ~(b - r > 25)
    shade[:, :285] = False
    skin |= ndi.binary_closing(shade, np.ones((3, 3))) & ndi.binary_dilation(skin, iterations=30)
    m = ndi.binary_dilation(skin, iterations=2) & opaque & ~(b - r > 25)  # +2 takes the brown outline
    return ndi.binary_fill_holes(m)

def cap_mask(rgba, m):
    """The sleeve cuff: the big light-lavender blob next to the arm's top end, closed, filled and grown over its outline."""
    r, g, b, al = (rgba[..., i].astype(int) for i in range(4))
    x0, y0, x1, y1 = ARM_BOX
    light = (al > 128) & (r > 170) & (g > 170) & (b > 200) & (b >= r - 5) & ~m
    light[:y0] = light[y1:] = False
    light[:, :x0] = light[:, x1:] = False
    lab, n = ndi.label(light)
    cuff = lab == 1 + np.argmax(ndi.sum(light, lab, range(1, n + 1)))
    cuff = ndi.binary_fill_holes(ndi.binary_closing(cuff, np.ones((5, 5))))
    return ndi.binary_dilation(cuff, iterations=3) & (al > 0) & ~m

def prep(folder, outfit, work):
    body = Path(folder) / f"body-{outfit}.png"
    keep = body.with_suffix(".noarm-orig.png")
    if not keep.exists():
        keep.write_bytes(body.read_bytes())
    rgba = np.asarray(Image.open(keep).convert("RGBA"))
    m = arm_mask(rgba)
    work = Path(work); work.mkdir(parents=True, exist_ok=True)
    grown = ndi.binary_dilation(m, iterations=GROW)
    # blank the whole arm to the background colour first, or the model just paints the arm back in
    blank = rgba[..., :3].copy()
    blank[grown] = np.median(rgba[100:140, 20:60, :3].reshape(-1, 3), axis=0).astype(np.uint8)
    Image.fromarray(blank).save(work / "arm-in.png")
    grown[:, :SHOULDER_X] = False
    grown &= ~cap_mask(rgba, m)  # the cuff stays the original pixels and is drawn over the arm anyway
    Image.fromarray(grown.astype(np.uint8) * 255).save(work / "arm-mask.png")
    np.save(work / "arm-m.npy", m)

def finish(folder, outfit, work, painted, alpha):
    folder, work = Path(folder), Path(work)
    keep = folder / f"body-{outfit}.noarm-orig.png"
    rgba = np.asarray(Image.open(keep).convert("RGBA")).copy()
    m = np.load(work / "arm-m.npy")
    grown = ndi.binary_dilation(m, iterations=GROW)
    cap = cap_mask(rgba, m)
    x0, y0, x1, y1 = ARM_BOX
    # body: inpainted pixels inside the mask, the old pixels everywhere else; alpha from BiRefNet inside it
    new = np.asarray(Image.open(painted).convert("RGB"))
    a_new = np.asarray(Image.open(alpha).convert("L"))
    out = rgba.copy()
    grown[:, :SHOULDER_X] = False
    grown &= ~cap
    out[grown, :3] = new[grown]
    out[grown, 3] = a_new[grown]
    r, b = rgba[..., 0].astype(int), rgba[..., 2].astype(int)
    out[grown & (b - r > 25) & ~m] = rgba[grown & (b - r > 25) & ~m]  # bow and dress round the arm stay put, or they'd ride on the arm
    out[ndi.binary_dilation(m, iterations=GROW) & ~grown, 3] = 0  # the rest of the arm: background behind it
    # fingertip specks the arm mask missed: small loose blobs left of the shoulder
    lab, n = ndi.label(out[..., 3] > 0)
    for i, (sl, size) in enumerate(zip(ndi.find_objects(lab), ndi.sum(out[..., 3] > 0, lab, range(1, n + 1))), 1):
        if size < 400 and sl[1].start < SHOULDER_X and ARM_BOX[1] <= sl[0].start < ARM_BOX[3]:
            out[lab == i, 3] = 0
    # arm layer: the cut-out pixels, plus a skin disc round the pivot so the turned arm's top end shows no gap.
    # The disc only fills under the cuff, which hides it at rest.
    arm = rgba[y0:y1, x0:x1].copy()
    soft = ndi.gaussian_filter(m.astype(np.float32), 0.7)[y0:y1, x0:x1]
    arm[..., 3] = (arm[..., 3] * np.clip(soft * 1.4, 0, 1)).astype(np.uint8)
    # wherever the body no longer holds the original pixel (the arm's outline, the repainted band), the arm keeps
    # the original at full alpha, so body + arm + cap at rest is exactly the uncut picture
    a0, box, capb = rgba[y0:y1, x0:x1, 3], out[y0:y1, x0:x1], cap[y0:y1, x0:x1]
    changed = np.abs(box.astype(int) - rgba[y0:y1, x0:x1]).max(-1) > 0
    # a see-through edge pixel drawn by two layers doubles its alpha, so each has one owner: the cap, else the arm
    thin = a0 < 253  # the art is alpha 254 almost everywhere; two layers of 253+ land within 2 of it
    arm_own = (changed | (arm[..., 3] > 0)) & ~(capb & thin)
    arm[arm_own, 3] = np.where(thin | changed, a0, arm[..., 3])[arm_own]
    arm[capb & thin, 3] = 0
    box[(arm_own | capb) & thin, 3] = 0
    skin = np.median(rgba[400:420, 285:300, :3].reshape(-1, 3), axis=0).astype(np.uint8)
    yy, xx = np.mgrid[y0:y1, x0:x1]
    disc = (xx - PIVOT[0]) ** 2 + (yy - PIVOT[1]) ** 2 < 17 ** 2
    arm[disc & (arm[..., 3] < 255) & capb & ~thin] = [*skin, 255]
    Image.fromarray(arm).save(folder / f"arm-{outfit}.png", optimize=True)
    c = rgba[y0:y1, x0:x1].copy()
    c[~cap[y0:y1, x0:x1], 3] = 0
    Image.fromarray(c).save(folder / f"cap-{outfit}.png", optimize=True)
    Image.fromarray(out).save(folder / f"body-{outfit}.png", optimize=True)
    rest = Image.fromarray(out)
    for layer in (arm, c):
        rest.alpha_composite(Image.fromarray(layer), (x0, y0))
    def premul(px):  # colour under alpha 0 doesn't show, so compare premultiplied
        px = np.asarray(px).astype(int)
        return np.dstack([px[..., :3] * px[..., 3:] // 255, px[..., 3]])
    err = np.abs(premul(rest) - premul(rgba)).max()
    assert err <= 2, f"rest composite is off the uncut body by {err}"

if __name__ == "__main__":
    cmd, *a = sys.argv[1:]
    {"prep": prep, "finish": finish}[cmd](*a)
