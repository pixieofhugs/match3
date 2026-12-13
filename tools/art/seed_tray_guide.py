"""Guide for #656's seed tray art: a shallow open seed box (top, 3:1) and a blank seed packet (bottom left, portrait).
Usage: seed_tray_guide.py out.png (1024x1024)"""
import sys
from PIL import Image, ImageDraw
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im); O = (40, 30, 60)
# the box: a front board, the back rim above it, rounded corners, a little heart plate in the middle
d.rounded_rectangle((70, 150, 954, 230), 30, fill=(90, 150, 120), outline=O, width=10)   # back rim, inside dark
d.rounded_rectangle((60, 220, 964, 430), 40, fill=(170, 225, 195), outline=O, width=12)  # front board, pastel mint
d.line((90, 290, 934, 290), fill=(250, 240, 220), width=6)
d.line((90, 360, 934, 360), fill=(250, 240, 220), width=6)
d.rounded_rectangle((430, 270, 594, 380), 24, fill=(250, 235, 210), outline=O, width=8)  # label plate
d.polygon([(512, 350), (480, 315), (495, 295), (512, 308), (529, 295), (544, 315)], fill=(235, 120, 150), outline=O)
# the packet: cream paper, a scalloped top, a blank window, a string tie
px, py = 240, 560
d.rectangle((px - 130, py + 40, px + 130, py + 420), fill=(250, 238, 212), outline=O, width=10)
for i in range(6):
    x = px - 130 + i * 52
    d.pieslice((x, py + 14, x + 52, py + 66), 180, 360, fill=(250, 238, 212), outline=O, width=8)
d.rounded_rectangle((px - 95, py + 110, px + 95, py + 300), 26, fill=(255, 255, 255), outline=(200, 170, 150), width=6)
d.line((px - 130, py + 340, px + 130, py + 340), fill=(235, 150, 170), width=10)
d.ellipse((px - 16, py + 326, px + 16, py + 356), fill=(235, 120, 150), outline=O, width=5)
im.save(sys.argv[1])
