"""cut.py in.png out.png [tol]: flood-fill the background from the border (colour within tol of the corner colour),
keep the largest solid piece, crop to it."""
import sys, numpy as np
from PIL import Image
from scipy import ndimage as nd
im = np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(float)
tol = float(sys.argv[3]) if len(sys.argv) > 3 else 40
bg = np.median(np.concatenate([im[0], im[-1], im[:, 0], im[:, -1]]), axis=0)
near = np.linalg.norm(im - bg, axis=2) < tol
lab, _ = nd.label(near)
edge = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]])); edge = edge[edge > 0]
back = np.isin(lab, edge)
solid = ~back
lab2, n = nd.label(solid)
if n > 1:
    sizes = nd.sum(solid, lab2, range(1, n + 1)); solid = lab2 == (1 + int(np.argmax(sizes)))
solid = nd.binary_fill_holes(solid)
a = nd.gaussian_filter(solid.astype(float), 0.7)
ys, xs = np.where(solid); y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
out = np.dstack([im, a * 255]).astype(np.uint8)[y0:y1, x0:x1]
Image.fromarray(out, 'RGBA').save(sys.argv[2])
