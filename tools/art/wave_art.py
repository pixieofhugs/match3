"""Bumbleina's wave drawings (#25), dress first: `arm-up` (upper arm out, forearm up, open hand, palm out) and
`hand-open-tilt` (that hand tilted ~15 deg outward). Each is painted in place over a flat drawn guide, crop-and-stitch
style: a 256 px box around the guide is cut out, scaled 4x for SDXL, inpainted, scaled back and pasted, so pixels
outside the mask never change.
  local:   uv run --no-project --with pillow --with numpy --with scipy python tools/art/wave_art.py guide app/art/bumbleina dress work/
  desktop: python wave_art.py paint up|tilt <first seed> <n>      (next to comfy_gen.py; work files in ComfyUI/input)
  local:   ... wave_art.py sheet work/ up|tilt                   numbered contact sheet of the seeds
  local:   ... wave_art.py cut app/art/bumbleina dress work/ <up pick.png>   armup-, hand-<outfit>.png + tilt inputs
  desktop: python wave_art.py paint tilt <first seed> <n>
  local:   ... wave_art.py finish app/art/bumbleina dress <tilt pick.png>     handtilt-<outfit>.png
Parts are keyed off the flat background colour, inside the guide shape only.
See design/bumbleina-rig.md."""
import sys
from pathlib import Path

# Body-pixel geometry of the raised pose; mirrored in app/src/bumbleina.rs.
SHOULDER = (314, 396)
ELBOW_UP = (218, 410)
WRIST_UP = (212, 330)
UP_BOX = (112, 200, 368, 456)    # crop the model repaints for arm-up, 256 px square
WRIST = (212, 338)              # the hand turns here
HAND_BOX = (156, 236, 268, 352)  # the hand slot; the hand fades out over its last 6 px below the wrist
TILT_BOX = (148, 232, 276, 360)  # crop the model repaints for hand-open-tilt, 128 px square
TILT_DEG = 15
SCALE = 4
ARM_AT = (80, 370)  # where split_arm.py's arm and cap layers sit
CURL_AT = ((262, 180), (452, 180))  # split_hair.py's curl layers
BG = (213, 222, 238)  # the art's plain pale blue background
SKIN, LINE = (254, 244, 241), (112, 72, 80)

UP_TAGS = ("bumbleina, 1girl, close-up, arm up, waving, raised arm, bent elbow, open hand, palm, five fingers, "
           "spread fingers, bare arm, pink puffy short sleeve, plain pale blue background, anime coloring, "
           "masterpiece, high score, great score, absurdres")
TILT_TAGS = ("bumbleina, close-up, waving, open hand, palm, five fingers, bare hand, plain pale blue background, "
             "anime coloring, masterpiece, high score, great score, absurdres")
NEG = ("lowres, bad anatomy, bad hands, extra fingers, fewer fingers, fused fingers, missing fingers, fist, clenched hand, "
       "glove, long sleeves, bracelet, text, error, worst quality, low quality, low score, bad score, average score, "
       "signature, watermark, blurry, sexy")


def draw_arm(scale=SCALE):
    """The raised arm as a flat guide (skin, brown outline, five spread fingers), RGBA at `scale` x body size of UP_BOX."""
    from PIL import Image, ImageDraw
    x0, y0, x1, y1 = UP_BOX
    img = Image.new("RGBA", ((x1 - x0) * scale, (y1 - y0) * scale))
    d = ImageDraw.Draw(img)
    p = lambda x, y: ((x - x0) * scale, (y - y0) * scale)

    def limb(a, b, w, passes=((LINE, 3), (SKIN, 0))):
        for col, extra in passes:
            ww = w + extra
            d.line([p(*a), p(*b)], fill=col, width=ww * scale)
            for c in (a, b):
                r = ww * scale / 2
                q = p(*c)
                d.ellipse([q[0] - r, q[1] - r, q[0] + r, q[1] + r], fill=col)

    arm = (((296, 403), ELBOW_UP, 30), (ELBOW_UP, WRIST_UP, 25))
    palm = ((210, 324), (210, 309), 30)
    for seg in arm:  # one outline round the whole arm, so the guide has no line at the elbow
        limb(*seg, passes=((LINE, 3),))
    for seg in arm:
        limb(*seg, passes=((SKIN, 0),))
    # thumb toward her body (screen right, palm out), then four fingers fanned, pinky outermost
    limb((223, 320), (236, 303), 9)
    for (bx, tx, ty) in ((218, 224, 276), (211, 213, 271), (204, 202, 274), (198, 191, 283)):
        limb((bx, 304), (tx, ty), 8)
    limb(*palm, passes=((LINE, 3),))
    limb(*palm, passes=((SKIN, 0),))
    limb((210, 330), (210, 312), 22, passes=((SKIN, 0),))  # no line where palm meets wrist
    return img


def guide(folder, outfit, work):
    import numpy as np
    from PIL import Image
    from scipy import ndimage as ndi
    work = Path(work)
    work.mkdir(parents=True, exist_ok=True)
    body = Image.open(Path(folder) / f"body-{outfit}.png").convert("RGBA")
    flat = Image.new("RGBA", body.size, (*BG, 255))
    flat.alpha_composite(body)
    x0, y0, x1, y1 = UP_BOX
    for side, at in enumerate(CURL_AT):  # her curls are cut out of the body; put them back for context
        flat.alpha_composite(Image.open(Path(folder) / f"curl-{outfit}-{'lr'[side]}.png").convert("RGBA"), at)
    crop = flat.crop(UP_BOX).resize(((x1 - x0) * SCALE, (y1 - y0) * SCALE), Image.LANCZOS)
    arm = draw_arm()
    crop.alpha_composite(arm)
    cuff_img = Image.new("RGBA", body.size)
    cuff_img.alpha_composite(Image.open(Path(folder) / f"cap-{outfit}.png").convert("RGBA"), ARM_AT)
    crop.alpha_composite(cuff_img.crop(UP_BOX).resize(crop.size, Image.LANCZOS))
    crop.convert("RGB").save(work / "up-in.png")
    a = np.asarray(arm)[..., 3] > 0
    cuff = np.asarray(Image.open(Path(folder) / f"cap-{outfit}.png").convert("RGBA"))[..., 3] > 0
    # the cuff stays original and is drawn over the arm anyway
    big = np.zeros((body.height, body.width), bool)
    big[ARM_AT[1]:ARM_AT[1] + cuff.shape[0], ARM_AT[0]:ARM_AT[0] + cuff.shape[1]] = cuff
    cap = np.asarray(Image.fromarray(big[y0:y1, x0:x1]).resize(a.shape[::-1], Image.NEAREST))
    mask = ndi.binary_dilation(a, iterations=10 * SCALE // 2) & ~cap
    Image.fromarray(mask.astype(np.uint8) * 255).save(work / "up-mask.png")
    # line art control: the guide's outline as white on black
    rgb = np.asarray(arm)[..., :3].astype(int)
    line = a & (np.abs(rgb - LINE).sum(-1) < 60)
    Image.fromarray(line.astype(np.uint8) * 255).save(work / "up-line.png")


def key(rgb):
    """Alpha for a part painted on the flat background: 0 on the background, 1 a little way off it."""
    import numpy as np
    dist = np.abs(rgb.astype(int) - BG).max(-1)
    return np.clip((dist - 12) / 16, 0, 1)  # past the pale halo the model leaves round a part


def cut(folder, outfit, work, pick):
    """Split the picked arm-up crop into armup-<outfit>.png (at UP_BOX, hand gone above the wrist) and
    hand-<outfit>.png (at HAND_BOX), and write the hand-open-tilt inputs (the hand turned TILT_DEG outward) to `work`."""
    import numpy as np
    from PIL import Image
    from scipy import ndimage as ndi
    folder, work = Path(folder), Path(work)
    x0, y0, x1, y1 = UP_BOX
    big = np.asarray(Image.open(pick).convert("RGB"))
    guide_a = ndi.binary_dilation(np.asarray(draw_arm())[..., 3] > 0, iterations=4 * SCALE)
    cap = np.zeros((1216, 832), bool)
    cuff = np.asarray(Image.open(folder / f"cap-{outfit}.png").convert("RGBA"))[..., 3] > 0
    cap[ARM_AT[1]:ARM_AT[1] + cuff.shape[0], ARM_AT[0]:ARM_AT[0] + cuff.shape[1]] = cuff
    cap = np.asarray(Image.fromarray(cap[y0:y1, x0:x1]).resize(big.shape[1::-1], Image.NEAREST))
    a = key(big) * guide_a * ~cap  # the cuff stays in its own layer, drawn over the arm
    rgba = np.dstack([big, (a * 255).astype(np.uint8)])
    arm = np.asarray(Image.fromarray(rgba).resize((x1 - x0, y1 - y0), Image.LANCZOS)).copy()
    yy = np.arange(y0, y1)[:, None]
    hand = arm.copy()
    hand[..., 3] = (hand[..., 3] * np.clip((WRIST[1] + 8 - yy) / 6, 0, 1)).astype(np.uint8)
    arm[..., 3] = (arm[..., 3] * np.clip((yy - WRIST[1] + 8) / 4, 0, 1)).astype(np.uint8)
    Image.fromarray(arm).save(folder / f"armup-{outfit}.png", optimize=True)
    hx0, hy0, hx1, hy1 = HAND_BOX
    full = Image.new("RGBA", (x1 + 64, y1 + 64))
    full.paste(Image.fromarray(hand), (x0, y0))
    full.crop(HAND_BOX).save(folder / f"hand-{outfit}.png", optimize=True)
    # tilt guide: the arm with the hand turned outward about the wrist, over the background, line art from its outline
    tx0, ty0, tx1, ty1 = TILT_BOX
    k = 1024 // (tx1 - tx0)
    turned = Image.new("RGBA", full.size)
    turned.paste(full.crop(HAND_BOX), HAND_BOX[:2])
    turned = turned.rotate(TILT_DEG, Image.BICUBIC, center=WRIST)
    scene = Image.new("RGBA", full.size, (*BG, 255))
    scene.paste(Image.fromarray(arm), (x0, y0), Image.fromarray(arm))
    scene.alpha_composite(turned)
    crop = scene.crop(TILT_BOX).resize((1024, 1024), Image.LANCZOS)
    crop.convert("RGB").save(work / "tilt-in.png")
    ta = np.asarray(turned.crop(TILT_BOX).resize((1024, 1024), Image.LANCZOS))
    m = ndi.binary_dilation(ta[..., 3] > 40, iterations=3 * k) & (np.arange(ty0, ty1, 1 / k)[:1024, None] < WRIST[1] + 4)
    Image.fromarray(m.astype(np.uint8) * 255).save(work / "tilt-mask.png")
    lum = np.asarray(crop.convert("L")).astype(int)
    inside = ta[..., 3] > 40
    line = (inside & ~ndi.binary_erosion(inside, iterations=k // 2)) | ((lum < 215) & inside)
    Image.fromarray(line.astype(np.uint8) * 255).save(work / "tilt-line.png")


def finish(folder, outfit, pick):
    """handtilt-<outfit>.png at HAND_BOX from the picked hand-open-tilt crop."""
    import numpy as np
    from PIL import Image
    tx0, ty0, tx1, ty1 = TILT_BOX
    big = np.asarray(Image.open(pick).convert("RGB"))
    a = key(big)
    a[int((WRIST[1] + 8 - ty0) * 1024 / (tx1 - tx0)):] = 0
    rgba = Image.fromarray(np.dstack([big, (a * 255).astype(np.uint8)])).resize((tx1 - tx0, ty1 - ty0), Image.LANCZOS)
    rgba = np.asarray(rgba).copy()
    yy = np.arange(ty0, ty1)[:, None]
    rgba[..., 3] = (rgba[..., 3] * np.clip((WRIST[1] + 8 - yy) / 6, 0, 1)).astype(np.uint8)
    full = Image.new("RGBA", (tx1 + 64, ty1 + 64))
    full.paste(Image.fromarray(rgba), (tx0, ty0))
    full.crop(HAND_BOX).save(Path(folder) / f"handtilt-{outfit}.png", optimize=True)


def paint(which, first, n):
    """Queue n seeds of one drawing on the desktop ComfyUI (the up-*/tilt-* inputs must be in ComfyUI/input)."""
    from comfy_gen import run
    tags, denoise = (UP_TAGS, 0.72) if which == "up" else (TILT_TAGS, 0.6)
    for s in range(int(first), int(first) + int(n)):
        wf = {
            "1": {"class_type": "CheckpointLoaderSimple", "inputs": {"ckpt_name": "animagine-xl-4.0-opt.safetensors"}},
            "10": {"class_type": "LoraLoader", "inputs": {"lora_name": "bumbleina-v2.safetensors", "strength_model": 0.8,
                   "strength_clip": 0.8, "model": ["1", 0], "clip": ["1", 1]}},
            "2": {"class_type": "LoadImage", "inputs": {"image": f"{which}-in.png"}},
            "3": {"class_type": "LoadImageMask", "inputs": {"image": f"{which}-mask.png", "channel": "red"}},
            "4": {"class_type": "LoadImage", "inputs": {"image": f"{which}-line.png"}},
            "5": {"class_type": "ControlNetLoader", "inputs": {"control_net_name": "xinsir-union/diffusion_pytorch_model_promax.safetensors"}},
            "15": {"class_type": "SetUnionControlNetType", "inputs": {"control_net": ["5", 0], "type": "canny/lineart/anime_lineart/mlsd"}},
            "6": {"class_type": "CLIPTextEncode", "inputs": {"text": tags, "clip": ["10", 1]}},
            "7": {"class_type": "CLIPTextEncode", "inputs": {"text": NEG, "clip": ["10", 1]}},
            "16": {"class_type": "ControlNetApplyAdvanced", "inputs": {"positive": ["6", 0], "negative": ["7", 0],
                   "control_net": ["15", 0], "image": ["4", 0], "strength": 0.7, "start_percent": 0.0, "end_percent": 0.65,
                   "vae": ["1", 2]}},
            "8": {"class_type": "InpaintModelConditioning", "inputs": {"positive": ["16", 0], "negative": ["16", 1],
                  "vae": ["1", 2], "pixels": ["2", 0], "mask": ["3", 0], "noise_mask": True}},
            "9": {"class_type": "KSampler", "inputs": {"seed": s, "steps": 28, "cfg": 5.0, "sampler_name": "euler_ancestral",
                  "scheduler": "normal", "denoise": denoise, "model": ["10", 0],
                  "positive": ["8", 0], "negative": ["8", 1], "latent_image": ["8", 2]}},
            "11": {"class_type": "VAEDecode", "inputs": {"samples": ["9", 0], "vae": ["1", 2]}},
            "12": {"class_type": "ImageCompositeMasked", "inputs": {"destination": ["2", 0], "source": ["11", 0],
                   "x": 0, "y": 0, "resize_source": False, "mask": ["3", 0]}},
            "13": {"class_type": "SaveImage", "inputs": {"filename_prefix": f"wave-{which}-{s}", "images": ["12", 0]}},
        }
        print(s, run(wf), flush=True)


def sheet(folder, which, out):
    """A numbered 4x4 contact sheet of every wave-<which>-<seed>*.png in `folder`, for Molly to pick from."""
    from PIL import Image, ImageDraw
    files = sorted(Path(folder).glob(f"wave-{which}-*.png"))
    t = 384
    img = Image.new("RGB", (t * 4, t * ((len(files) + 3) // 4)), (30, 20, 50))
    d = ImageDraw.Draw(img)
    for i, f in enumerate(files):
        x, y = i % 4 * t, i // 4 * t
        img.paste(Image.open(f).convert("RGB").resize((t, t), Image.LANCZOS), (x, y))
        d.rectangle([x, y, x + 64, y + 26], fill=(30, 20, 50))
        d.text((x + 6, y + 6), f"#{i + 1} {f.stem.split('-')[2].split('_')[0]}", fill="white")
    img.save(out)


if __name__ == "__main__":
    cmd, *a = sys.argv[1:]
    {"guide": guide, "cut": cut, "paint": paint, "sheet": sheet, "finish": finish}[cmd](*a)
