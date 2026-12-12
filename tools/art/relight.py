"""Style trial: re-light existing chibi art toward the board's glow language.
Usage: relight.py in.png GEMHEX out_prefix   -> out_prefix-{orig,line,glass,lantern}.png on the night plate.
The ink outline (dark pixels joined to the silhouette's edge) becomes a light line in the gem colour; eyes stay ink."""
import sys
import numpy as np
from PIL import Image
from scipy import ndimage as nd

def hexc(h): return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float) / 255
PLATE, VIOLET, MOON, WHITE = hexc('1e1448'), hexc('3a2878'), hexc('e8e3ff'), np.ones(3)
W, PAD = 300, 48

def blur(m, s): return nd.gaussian_filter(m, s)

def main(src, gemhex, out):
    gem = hexc(gemhex)
    im = Image.open(src).convert('RGBA')
    im = im.resize((W, round(im.height * W / im.width)), Image.LANCZOS)
    px = np.pad(np.asarray(im).astype(float) / 255, ((PAD, PAD), (PAD, PAD), (0, 0)))
    rgb, a = px[..., :3], px[..., 3]
    lum = rgb @ np.array([.299, .587, .114])
    solid = a > 0.5
    edge = solid & ~nd.binary_erosion(solid, iterations=4)
    dark = (lum < 0.3) & (a > 0.3)
    lab, _ = nd.label(dark)
    keep = np.unique(lab[edge & dark]); keep = keep[keep > 0]
    # thin strokes only: big dark fills (a black bow, shoes) keep their colour
    core = nd.distance_transform_edt(dark) > 6  # deeper than any outline at W=300
    thick = nd.binary_dilation(core, iterations=8) & dark
    ink = np.isin(lab, keep) & ~thick
    inkw = np.clip((0.4 - lum) / 0.4, 0, 1) * a * ink
    # top-left moon rim: inside pixels whose up-left neighbour 5px away is outside
    shifted = np.zeros_like(solid); shifted[5:, 5:] = solid[:-5, :-5]
    rim = blur((solid & ~shifted).astype(float), 1.5) * solid
    depth = nd.distance_transform_edt(solid); depth = np.clip(depth / max(depth.max(), 1), 0, 1)
    shade = np.clip((0.7 - lum) / 0.7, 0, 1)[..., None]

    def line_over(base, core_mix, glow_s, glow_k):
        c = base.copy()
        line = gem * (1 - core_mix) + WHITE * core_mix
        c = c * (1 - inkw[..., None]) + line * inkw[..., None]
        g = blur(inkw, glow_s)[..., None] * glow_k
        return np.clip(c + gem * g, 0, 1)

    def halo(k, s): return blur(solid.astype(float), s)[..., None] * gem * k

    bg = np.broadcast_to(PLATE, rgb.shape).copy()
    def comp(fill, alpha, glow):
        return np.clip(bg * (1 - alpha[..., None]) + fill * alpha[..., None] + glow * (1 - alpha[..., None]), 0, 1)

    res = {'orig': comp(rgb, a, 0)}
    # A: light line, moonlit sticker. Fill keeps its colours; shadows go night-violet; ink becomes light.
    f = rgb * (1 - 0.45 * shade) + VIOLET * 0.45 * shade
    f = f + MOON * rim[..., None] * 0.55
    res['line'] = comp(line_over(f, 0.45, 1.6, 0.6), a, halo(0.55, 9))
    # B: night glass, closest to the runes. Fill sinks toward the plate like coloured glass; the line carries the light.
    f = rgb * 0.5 + PLATE * 0.5
    f = f + gem * blur(inkw, 7)[..., None] * 0.55
    res['glass'] = comp(line_over(f, 0.65, 2.2, 1.0), a, halo(0.75, 11))
    # C: lantern, lit from inside. Centre warm and bright, edges violet, line glows.
    f = rgb * (0.55 + 0.6 * depth[..., None]) + gem * 0.18 * depth[..., None]
    f = f * (1 - 0.35 * (1 - depth[..., None])) + VIOLET * 0.35 * (1 - depth[..., None])
    res['lantern'] = comp(line_over(np.clip(f, 0, 1), 0.5, 1.8, 0.7), a, halo(0.85, 14))
    for k, v in res.items():
        Image.fromarray((v * 255).astype(np.uint8)).save(f'{out}-{k}.png')

if __name__ == '__main__':
    main(*sys.argv[1:4])
