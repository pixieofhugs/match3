"""Preview the arm wave without the game: body + curls + the arm layer turned about the shoulder.
  uv run --no-project --with pillow --with numpy --with scipy python tools/art/arm_preview.py app/art/bumbleina dress out_dir
Writes wave<angle>.png (turned by the negative angle = clockwise on screen = hand up), noarm.png (the body alone, on magenta),
orig.png (the uncut body) and sheet.png. The arm is drawn BEHIND the body, so the sleeve covers the shoulder."""
import sys
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw
from split_arm import ARM_BOX, PIVOT
from split_hair import BOXES

ANGLES = (0, -25, -50, -70)
CROP = (40, 220, 400, 600)  # the arm and shoulder, in body pixels
BG = (44, 28, 78, 255)

def scene(folder, outfit, body, angle):
    img = Image.new("RGBA", body.size, BG)
    if angle is not None:
        arm = Image.new("RGBA", body.size)
        arm.alpha_composite(Image.open(folder / f"arm-{outfit}.png").convert("RGBA"), ARM_BOX[:2])
        img.alpha_composite(arm.rotate(angle, Image.BICUBIC, center=PIVOT))
    img.alpha_composite(body)
    for side, (x, y, *_) in BOXES.items():
        img.alpha_composite(Image.open(folder / f"curl-{outfit}-{side}.png").convert("RGBA"), (x, y))
    return img

def main(folder, outfit, out):
    folder, out = Path(folder), Path(out)
    out.mkdir(parents=True, exist_ok=True)
    body = Image.open(folder / f"body-{outfit}.png").convert("RGBA")
    tiles = []
    for a in ANGLES:
        t = scene(folder, outfit, body, a).crop(CROP)
        t.save(out / f"wave{a}.png")
        tiles.append((f"{a} deg", t))
    # the body alone shows the inpainted area; the uncut body shows what it replaced
    tiles.append(("body only (inpainted)", scene(folder, outfit, body, None).crop(CROP)))
    tiles[-1][1].save(out / "noarm.png")
    orig = scene(folder, outfit, Image.open(folder / f"body-{outfit}.noarm-orig.png").convert("RGBA"), None).crop(CROP)
    orig.save(out / "orig.png")
    tiles.append(("original", orig))
    # how far the rest pose drifted from the original
    diff = ImageChops.difference(scene(folder, outfit, body, 0).convert("RGB"), scene(folder, outfit, Image.open(folder / f"body-{outfit}.noarm-orig.png").convert("RGBA"), None).convert("RGB"))
    print("rest pose vs original, max channel diff", max(e[1] for e in diff.getextrema()), "bbox", diff.point(lambda v: 255 if v > 40 else 0).getbbox())
    w, h = tiles[0][1].size
    sheet = Image.new("RGBA", (w * 3, (h + 18) * 2), (20, 14, 36, 255))
    d = ImageDraw.Draw(sheet)
    for i, (name, t) in enumerate(tiles):
        x, y = (i % 3) * w, (i // 3) * (h + 18)
        sheet.alpha_composite(t, (x, y + 18))
        d.text((x + 4, y + 3), name, fill=(255, 255, 255, 255))
    sheet.save(out / "sheet.png")

if __name__ == "__main__":
    main(*sys.argv[1:])
