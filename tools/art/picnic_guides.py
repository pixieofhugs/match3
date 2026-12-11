"""Guides for the picnic tea: one tableau (blanket, basket, tea stand, teapot, two cups) and a 3x3 food sheet. 1024x1024."""
import sys
from PIL import Image, ImageDraw
O = (60, 40, 90); out = sys.argv[1]
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
# the blanket in perspective
d.polygon([(200, 430), (824, 430), (1000, 960), (24, 960)], fill=(250, 215, 230), outline=O, width=8)
for i in range(1, 8):
    u = i / 8
    d.line((200 + 624 * u, 430, 24 + 976 * u, 960), fill=(240, 170, 200), width=14)
for j in range(1, 6):
    v = j / 6; y = 430 + 530 * v
    d.line((200 - 176 * v, y, 824 + 176 * v, y), fill=(240, 170, 200), width=14)
# the basket, back left
d.rounded_rectangle((90, 360, 300, 520), 30, fill=(225, 190, 140), outline=O, width=8)
d.arc((120, 260, 270, 440), 180, 360, fill=O, width=12)
# the tea stand, centre: three empty plates on a gold pole
d.line((512, 110, 512, 820), fill=(230, 200, 120), width=14)
d.ellipse((487, 75, 537, 125), outline=(230, 200, 120), width=10)
for y, w in [(300, 250), (520, 350), (760, 460)]:
    d.ellipse((512 - w // 2, y - 26, 512 + w // 2, y + 26), fill=(252, 248, 255), outline=O, width=8)
d.ellipse((462, 800, 562, 840), fill=(230, 200, 120), outline=O, width=6)
# teapot and two cups, front right
d.ellipse((790, 470, 960, 620), fill=(235, 225, 250), outline=O, width=8)
d.polygon([(790, 530), (730, 490), (745, 560)], fill=(235, 225, 250), outline=O)
for x, y in [(800, 820), (920, 860)]:
    d.ellipse((x - 55, y - 20, x + 55, y + 60), fill=(240, 240, 250), outline=O, width=6)
    d.ellipse((x - 50, y - 25, x + 50, y + 5), fill=(200, 170, 230), outline=O, width=5)
im.save(f"{out}/guide-picnic.png")
# the foods: 3x3, distinct silhouettes and colours, each ~170px in its cell
im = Image.new("RGB", (1024, 1024), "white"); d = ImageDraw.Draw(im)
def at(i): return 171 + 341 * (i % 3), 171 + 341 * (i // 3)
x, y = at(0)  # cherries
for dx in (-40, 40):
    d.ellipse((x + dx - 50, y, x + dx + 50, y + 100), fill=(220, 40, 70), outline=O, width=7)
    d.line((x + dx, y, x, y - 90), fill=(90, 140, 60), width=8)
x, y = at(1)  # pumpkin
d.ellipse((x - 90, y - 55, x + 90, y + 75), fill=(250, 140, 50), outline=O, width=7); d.rectangle((x - 8, y - 90, x + 8, y - 50), fill=(90, 140, 60))
x, y = at(2)  # strawberry
d.polygon([(x - 75, y - 40), (x + 75, y - 40), (x, y + 95)], fill=(230, 50, 70), outline=O); d.ellipse((x - 60, y - 75, x + 60, y - 25), fill=(90, 170, 70), outline=O, width=6)
x, y = at(3)  # blueberries
for dx, dy in [(-40, 10), (40, 10), (0, -45), (0, 55)]:
    d.ellipse((x + dx - 42, y + dy - 42, x + dx + 42, y + dy + 42), fill=(80, 90, 190), outline=O, width=6)
x, y = at(4)  # peach
d.ellipse((x - 80, y - 70, x + 80, y + 85), fill=(255, 180, 160), outline=O, width=7); d.ellipse((x + 10, y - 110, x + 80, y - 65), fill=(110, 180, 90), outline=O, width=6)
x, y = at(5)  # tomato
d.ellipse((x - 85, y - 65, x + 85, y + 80), fill=(235, 60, 50), outline=O, width=7); d.regular_polygon((x, y - 62, 40), 5, fill=(90, 160, 70), outline=O)
x, y = at(6)  # corn
d.ellipse((x - 45, y - 100, x + 45, y + 100), fill=(250, 215, 80), outline=O, width=7); d.polygon([(x - 60, y + 100), (x - 10, y - 40), (x, y + 110)], fill=(120, 190, 90), outline=O)
x, y = at(7)  # watermelon slice
d.pieslice((x - 110, y - 110, x + 110, y + 110), 0, 180, fill=(240, 90, 110), outline=O, width=7); d.arc((x - 110, y - 110, x + 110, y + 110), 0, 180, fill=(90, 170, 80), width=20)
x, y = at(8)  # lavender: a sprig
for k in range(5):
    d.ellipse((x - 20, y - 100 + k * 30, x + 20, y - 70 + k * 30), fill=(180, 140, 230), outline=O, width=5)
d.line((x, y + 40, x, y + 110), fill=(90, 150, 80), width=8)
im.save(f"{out}/guide-foods.png")
