"""Guide for Main's journal prop (#599 comment: the Journal gets its own place once the mirror goes): a chubby
closed diary, pink cover, cream page edge, ribbon bookmark, heart clasp. Usage: diary_guide.py out.png (768x768)"""
import sys
from PIL import Image, ImageDraw
im = Image.new("RGB", (768, 768), "white"); d = ImageDraw.Draw(im); O = (40, 30, 60)
d.rounded_rectangle((210, 150, 590, 640), 50, fill=(250, 238, 215), outline=O, width=12)  # page block
d.rounded_rectangle((170, 120, 560, 610), 50, fill=(240, 140, 170), outline=O, width=12)  # cover
d.rounded_rectangle((200, 150, 530, 580), 36, outline=(255, 205, 220), width=8)  # stitched border
d.polygon([(470, 600), (510, 600), (510, 720), (490, 695), (470, 720)], fill=(220, 70, 110), outline=O)  # ribbon
d.rounded_rectangle((520, 320, 610, 410), 20, fill=(255, 210, 100), outline=O, width=9)  # clasp
d.polygon([(365, 300), (390, 350), (445, 355), (400, 390), (415, 445), (365, 415), (315, 445), (330, 390), (285, 355), (340, 350)], fill=(255, 225, 120), outline=O)
im.save(sys.argv[1])
