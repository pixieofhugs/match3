"""Round 2 outfit concepts for #240 (Molly's notes on #246): crop-and-stitch inpaints on the round-1 picks.
Runs on the laptop against the desktop ComfyUI through a tunnel:
  ssh -fNL 8188:127.0.0.1:8188 desktop
  uv run --no-project --with pillow --with numpy --with requests python tools/art/outfit_round2.py <src dir> <out dir> <job> [first seed] [n]
<src dir> holds the round-1 pngs and rig-base.png. Jobs are the keys of JOBS, or neck/<file> for the neck pass alone. Each seed lands in <out dir>/<job>/s<seed>-d<denoise>.png (neck/x.png -> neck-x). Pixels where the mask is 0 are copied
from the source byte for byte (after the job's guide fix), so only the masked part changes."""
import io
import sys
from pathlib import Path

import numpy as np
import requests
from PIL import Image, ImageDraw, ImageFilter

from comfy_gen import API, run
from rig import BASE, NEG
from outfit_concepts import ADULT, BOY, FRILL

CHIN = 256  # nothing above this row changes: the face layers (mouth box ends at 254) must fit every outfit


def rgb(path):
    return np.asarray(Image.open(path).convert("RGB"))


def soft(m, r):
    """Bool mask -> float 0..1 with a Gaussian edge of radius r, forced to 0 above CHIN."""
    out = np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.GaussianBlur(r))) / 255
    out[:CHIN] = 0
    return out


def ellipse(cx, cy, rx, ry, size=(832, 1216)):
    img = Image.new("L", size)
    ImageDraw.Draw(img).ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=255)
    return np.asarray(img) > 0


def grow(m, px):
    return np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(2 * px + 1))) > 0


def shrink(m, px):
    return np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.MinFilter(2 * px + 1))) > 0


def sneakers(src):
    """The two shoes of 1a: inside their boxes, not the grey jogger hems and not the pale floor."""
    f = src.astype(int)
    sat, lum = f.max(-1) - f.min(-1), f.mean(-1)
    box = np.zeros(src.shape[:2], bool)
    box[1062:1194, 298:428] = box[1062:1194, 431:553] = True
    pants = (sat < 30) & (lum > 70) & (lum < 222)
    pants[1140:] = False  # below the hems the greys are shoe shading
    floor = (lum > 236) & (sat < 22)
    shoe = box & ~pants & ~floor
    shoe = shrink(grow(shoe, 4), 4) & box & ~pants  # close the white panels and laces inside each shoe
    return soft(grow(shoe, 1), 1.5)


def neck(cx, cy, rx, ry):
    """Jaw, neck and collar: a wide soft blob under the chin, fading in over the first rows below it."""
    m = soft(ellipse(cx, cy, rx, ry), 10) * (1 - soft(chin(BASE_IMG[0]), 1))
    ramp = np.clip((np.arange(m.shape[0]) - CHIN) / 6, 0, 1)[:, None]
    return m * ramp


def lit_neck(src):
    """8b's neck is one flat shadow tone all the way down; keep the shadow under the chin and light the rest,
    to start the low-denoise pass from."""
    f = src.astype(float)
    shade = (np.abs(f - (209, 154, 140)).sum(-1) < 45) & ellipse(420, 284, 60, 30)
    t = np.clip((np.arange(f.shape[0]) - 274) / 12, 0, 1)[:, None, None]
    lit = f * (1 - t) + np.array((252, 234, 228)) * t
    return np.where(shade[..., None], lit, f).astype(np.uint8)


def chin(base):
    """Her face down to and including the chin outline, from the rig base. The round-1 outfit mask faded in over
    rows 254-270, so a full repaint half-erased the chin line: that is the pasted-on look."""
    lum = base.astype(int).mean(-1)
    end = np.zeros(832, int)
    for x in range(384, 469):
        y = 246
        while lum[y, x] >= 200:  # face skin
            y += 1
        end[x] = y + 2  # plus the outline, which is 2-3 px thick here
    end[384:469] = np.minimum([end[max(x - 3, 384):x + 4].min() for x in range(384, 469)], 272)  # no single-column spikes
    keep = np.arange(1216)[:, None] < end[None, :]
    keep[:246] = False
    return keep


BASE_IMG = []  # rig-base.png, loaded by paint() from the source dir


def restore_chin(src):
    """Put the base's chin back, and fill the pale smear the repaint left under it from the colours around it
    (normalised blur), so the neck pass starts from neck and hair rather than reading the smear as a collar."""
    k = chin(BASE_IMG[0])
    out = src.copy()
    out[k] = BASE_IMG[0][k]
    f = out.astype(float)
    smear = (f.mean(-1) > 225) & ellipse(420, 280, 80, 22) & ~grow(k, 1)
    smear[:CHIN] = False
    w = (~smear)[..., None]
    blur = lambda a: np.asarray(Image.fromarray(a.astype(np.uint8)).filter(ImageFilter.GaussianBlur(8))).astype(float)
    fill = blur(f * w) / np.maximum(blur(np.repeat(w * 255, 3, -1)) / 255, 1e-3)
    out[smear] = fill[smear].astype(np.uint8)
    return out


def outfit_but(keep):
    """The round-1 outfit mask (everything below her chin) minus `keep`, with soft edges."""
    m = np.zeros((1216, 832), bool)
    m[262:] = True
    return soft(m & ~keep, 6) * (1 - soft(chin(BASE_IMG[0]), 1))


def blank(src):
    """5b with everything but the boots wiped to the backdrop colour: at denoise 1 the old dress's long tails
    still leak through the latent, so the model gets nothing of it to copy."""
    m = outfit_but(idol_keep())[..., None]
    out = Image.fromarray((src * (1 - m) + src[8, 8] * m).astype(np.uint8))
    # a flat knee-length skirt shape: the prompt alone always gave mid-thigh hems, the latent shape wins
    ImageDraw.Draw(out).polygon([(350, 470), (490, 470), (600, 790), (250, 790)], fill=(44, 52, 112))
    return np.asarray(out)


def idol_keep():
    """5b's boots (and a little tights above them), so only the dress changes."""
    k = Image.new("L", (832, 1216))
    d = ImageDraw.Draw(k)
    d.polygon([(352, 1020), (448, 1020), (460, 1196), (350, 1196)], fill=255)  # left boot, front
    d.polygon([(506, 940), (590, 940), (606, 1192), (514, 1192)], fill=255)    # right boot, stepping back
    return np.asarray(k) > 0


SMOCK = "gardening smock, knee-length sage green smock with long sleeves over (long brown trousers:1.3), cream long-sleeve shirt, trousers tucked into green rubber garden boots, arms at sides, empty hands, cute, petite"
SMOCK_NEG = ADULT + ", (bare legs:1.3), t-shirt, holding, trowel, shovel, tool, overalls, suspenders, hands in pockets"
IDOL = ("idol, starlight idol costume, (white and navy blue dress:1.2), lavender ruffle petticoat, gold star accents, gold trim, "
        "high collar with navy ribbon, puffy short sleeves, midi skirt, (long skirt:0.9), knee-length skirt, tiered skirt, white tights, white gloves, white and navy boots, cute, petite")
IDOL_NEG = FRILL + ", pink, red, plaid, checkered, (multicolored:1.2), asymmetrical skirt, train, cape, long tail, detached sleeves, see-through, short skirt, trailing ribbons, extra legs, tan, dark skin"

# job: (source, mask(src), crop box or None for full frame, tags, negative, denoise, line-art control strength or 0)
JOBS = {
    "01-star-hoodie": ("01-star-hoodie-a.png", sneakers, (272, 1024, 576, 1216),
                       "close-up, feet, (navy blue and white sneakers with small yellow star prints:1.3), little stars on the sneakers, "
                       "star pattern, grey jogger pants, cute", BOY, 0.75, 0.75),
    "05-idol-dress": ("05-idol-dress-b.png", lambda s: outfit_but(idol_keep()), None, IDOL, IDOL_NEG, 1.0, 0, blank),
    "06-teacup-dress": ("06-teacup-dress-c.png", lambda s: neck(420, 286, 84, 40), (292, 192, 548, 448),
                        "upper body, neck, slender neck, pale skin, soft shadow under chin, white lace collar, navy ribbon bow, "
                        "white blouse, mint green dress, light purple hair behind neck", FRILL, 0.5, 0),
    "08-raincoat": ("08-raincoat-b.png", lambda s: neck(420, 284, 90, 42), (292, 192, 548, 448),
                    "upper body, neck, slender neck, pale skin, soft shadow under chin, yellow raincoat, open hood around neck, "
                    "light purple hair behind neck", ADULT, 0.55, 0, lit_neck),
}
JOBS["01-star-hoodie-tiny"] = (*JOBS["01-star-hoodie"][:3],
                               "close-up, feet, navy blue and white sneakers, (many tiny yellow stars printed on the sneakers:1.4), "
                               "small star pattern, grey jogger pants, cute", BOY + ", big star, star logo", 0.8, 0.6)
# 7 is a fresh paint on the rig base, one motif idea per job
for key, motif in {
    "a": "(carrot applique on the chest:1.3), embroidered carrot patch",
    "b": "(bib pocket with a seed packet sticking out:1.3), seed packet",
    "c": "(daisy flower embroidery along the hem:1.3), embroidered flowers",
    "d": "(contrasting rust orange trim:1.3), orange piping on the edges and pockets, small leaf embroidery",
}.items():
    JOBS[f"07-garden-smock-{key}"] = ("rig-base.png", lambda s: outfit_but(np.zeros((1216, 832), bool)), None,
                                      f"{SMOCK}, {motif}", SMOCK_NEG, 1.0, 0)


def neck_job(name):
    """`neck/<file>`: the jaw-neck-collar pass on any image in the source dir (for the full repaints, whose mask
    edge under the chin leaves the same seam as round 1)."""
    return (name.split("/", 1)[1], lambda s: neck(420, 284, 84, 40), (292, 192, 548, 448),
            "upper body, neck, slender neck, pale skin, soft shadow under chin, light purple hair behind neck", ADULT + ", choker, collar, necklace", 0.5, 0,
            restore_chin)


def upload(img, name):
    buf = io.BytesIO()
    img.save(buf, "PNG")
    requests.post(f"{API}/upload/image", files={"image": (name, buf.getvalue())}, data={"overwrite": "true"}).raise_for_status()


def lineart(crop):
    """White-on-black outlines of the source crop, for the union ControlNet: keeps a shape while the colours change."""
    g = crop.convert("L")
    edge = np.asarray(g.filter(ImageFilter.FIND_EDGES)).astype(int)
    return Image.fromarray(((edge > 28) * 255).astype(np.uint8)).convert("RGB")


def workflow(name, tags, neg, seed, denoise, ctrl):
    cond = (["6", 0], ["7", 0])
    wf = {
        "1": {"class_type": "CheckpointLoaderSimple", "inputs": {"ckpt_name": "animagine-xl-4.0-opt.safetensors"}},
        "10": {"class_type": "LoraLoader", "inputs": {"lora_name": "bumbleina-v2.safetensors", "strength_model": 0.8,
               "strength_clip": 0.8, "model": ["1", 0], "clip": ["1", 1]}},
        "2": {"class_type": "LoadImage", "inputs": {"image": f"{name}-in.png"}},
        "3": {"class_type": "LoadImageMask", "inputs": {"image": f"{name}-mask.png", "channel": "red"}},
        "6": {"class_type": "CLIPTextEncode", "inputs": {"text": f"{BASE}, {tags}", "clip": ["10", 1]}},
        "7": {"class_type": "CLIPTextEncode", "inputs": {"text": f"{NEG}, {neg}", "clip": ["10", 1]}},
    }
    if ctrl:
        wf |= {
            "4": {"class_type": "LoadImage", "inputs": {"image": f"{name}-line.png"}},
            "5": {"class_type": "ControlNetLoader", "inputs": {"control_net_name": "xinsir-union/diffusion_pytorch_model_promax.safetensors"}},
            "15": {"class_type": "SetUnionControlNetType", "inputs": {"control_net": ["5", 0], "type": "canny/lineart/anime_lineart/mlsd"}},
            "16": {"class_type": "ControlNetApplyAdvanced", "inputs": {"positive": cond[0], "negative": cond[1], "control_net": ["15", 0],
                   "image": ["4", 0], "strength": ctrl, "start_percent": 0.0, "end_percent": 0.6, "vae": ["1", 2]}},
        }
        cond = (["16", 0], ["16", 1])
    return wf | {
        "8": {"class_type": "InpaintModelConditioning", "inputs": {"positive": cond[0], "negative": cond[1],
              "vae": ["1", 2], "pixels": ["2", 0], "mask": ["3", 0], "noise_mask": True}},
        "9": {"class_type": "KSampler", "inputs": {"seed": seed, "steps": 28, "cfg": 5.0, "sampler_name": "euler_ancestral",
              "scheduler": "normal", "denoise": denoise, "model": ["10", 0],
              "positive": ["8", 0], "negative": ["8", 1], "latent_image": ["8", 2]}},
        "11": {"class_type": "VAEDecode", "inputs": {"samples": ["9", 0], "vae": ["1", 2]}},
        "13": {"class_type": "SaveImage", "inputs": {"filename_prefix": f"{name}-{seed}", "images": ["11", 0]}},
    }


def paint(src_dir, out_dir, job, first=7000, n=16, denoise=None):
    src_name, mask_fn, box, tags, neg, dn, ctrl, *guide = JOBS[job] if job in JOBS else neck_job(job)
    BASE_IMG[:] = [rgb(Path(src_dir) / "rig-base.png")]
    src = rgb(Path(src_dir) / src_name)
    if guide:  # fixes the model starts from; they stay in the result outside the mask too
        src = guide[0](src)
    m = mask_fn(src)
    x0, y0, x1, y1 = box or (0, 0, src.shape[1], src.shape[0])
    k = 1024 / max(x1 - x0, y1 - y0) if box else 1
    size = (round((x1 - x0) * k / 8) * 8, round((y1 - y0) * k / 8) * 8)
    crop = Image.fromarray(src[y0:y1, x0:x1])
    name = f"r2-{job}".replace("/", "-")
    upload(crop.resize(size, Image.LANCZOS), f"{name}-in.png")
    upload(Image.fromarray((m[y0:y1, x0:x1] * 255).astype(np.uint8)).resize(size, Image.BILINEAR), f"{name}-mask.png")
    if ctrl:
        upload(lineart(crop.resize(size, Image.LANCZOS)), f"{name}-line.png")
    out = Path(out_dir) / job.replace("/", "-").removesuffix(".png")
    out.mkdir(parents=True, exist_ok=True)
    dn = float(denoise) if denoise else dn
    for seed in range(int(first), int(first) + int(n)):
        f = run(workflow(name, tags, neg, seed, dn, ctrl))[0]
        gen = Image.open(io.BytesIO(requests.get(f"{API}/view", params={"filename": f, "type": "output"}).content)).convert("RGB")
        gen = np.asarray(gen.resize((x1 - x0, y1 - y0), Image.LANCZOS)).astype(float)
        mm = m[y0:y1, x0:x1, None]
        res = src.copy()
        res[y0:y1, x0:x1] = np.where(mm > 0, np.rint(src[y0:y1, x0:x1] * (1 - mm) + gen * mm), src[y0:y1, x0:x1]).astype(np.uint8)
        assert (res[m == 0] == src[m == 0]).all()
        Image.fromarray(res).save(out / f"s{seed}-d{dn}.png")
        print(job, seed, dn, flush=True)


if __name__ == "__main__":
    paint(*sys.argv[1:])
