# Mock: the first harvest of a crop reveals one recipe that uses it. Dimmed garden; her cloud holds the harvested
# crop and its partner as bubbles, a thread of light joining them into the dish; "new recipe" and the dish name.
import sys
sys.path.insert(0, "/home/pixieofhugs/.claude/jobs/7f32cb77/tmp/mock")
from wishlib import *
from PIL import ImageFont
A = sys.argv[1]
shot = Image.open(f"{A}/design/shots/866-recipes/clean-garden.png").convert("RGBA")
shot = Image.alpha_composite(shot, Image.new("RGBA", shot.size, (12, 8, 30, 150)))
cx, cy = 292, 520
shot = cloud(shot, cx, cy, 470, 250)
d = ImageDraw.Draw(shot)
mq = ImageFont.truetype(f"{A}/app/fonts/MysteryQuest-Regular.ttf", 28)
sb = ImageFont.truetype(f"{A}/app/fonts/Schoolbell-Regular.ttf", 22)
d.text((cx, cy - 92), "new recipe!", font=sb, fill=(196, 90, 140), anchor="mm")
# corn (just harvested, bright) + milk (the barn's, bright) -> the dish
shot = bubble(shot, cx - 135, cy - 22, 34, "have", f"{A}/app/art/plants/corn-bloom.png")
milk = f"{A}/app/art/barn/milk.png"
shot = bubble(shot, cx - 135, cy + 58, 34, "have", milk)
d = ImageDraw.Draw(shot)
# threads of light from both into the dish
for (y0) in (cy - 22, cy + 58):
    for t in range(1, 11):
        u = t / 11
        x = (cx - 95) + u * 110; y = y0 + (cy + 10 - y0) * u - 14 * math.sin(math.pi * u)
        d.ellipse([x - 2, y - 2, x + 2, y + 2], fill=(255, 205, 120, 230))
shot = glow(shot, cx + 70, cy + 10, 70, (255, 210, 140), 120)
dish = art(f"{A}/app/art/kitchen/corn-chowder.png", 92)
shot.alpha_composite(dish, (cx + 70 - dish.width // 2, cy + 6 - dish.height // 2))
d = ImageDraw.Draw(shot)
d.text((cx + 70, cy + 72), "corn chowder", font=mq, fill=(80, 55, 140), anchor="mm")
shot.convert("RGB").save(f"{A}/design/shots/866-recipes/reveal.png")
