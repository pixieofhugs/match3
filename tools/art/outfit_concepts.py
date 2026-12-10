"""Outfit concepts for issue #240: inpaint each outfit below her chin on the dress rig base.
Run on the desktop next to rig.py:  python outfit_concepts.py [n=6] [first_seed=5400] [nn ...]
Seed for outfit nn, try s is first_seed + nn*100 + s, so any pick can be repainted exactly."""
import sys
from rig import paint

ADULT = "cleavage, large breasts, curvy, midriff, navel, bare shoulders, off-shoulder, miniskirt, thighhighs, zettai ryouiki, mature female, bare thighs, short dress, long hair, very long hair"
BOY = "dress, skirt, frills, lace, ribbon, bow, pink, heart, " + ADULT
FRILL = "pants, shorts, " + ADULT

# Hair stays its base length so split_hair.py can still cut the curls.
# (slug, tags, extra negative). Cute, petite proportions; boyish ones read tomboy, not girly.
OUTFITS = [
    ("star-hoodie", "tomboy, androgynous, oversized navy blue hoodie with yellow star patches, hood down, grey jogger pants, chunky sneakers, hands out of sleeves, cute, petite", BOY),
    ("explorer", "tomboy, androgynous, explorer outfit, khaki button shirt, rolled sleeves, brown suspenders, (khaki cargo pants rolled up to mid-calf:1.3), explorer satchel, hiking boots, arms at sides, cute, petite", BOY + ", shorts, bare thighs, own hands together, knees together"),
    ("star-pajamas", "androgynous, navy blue pajamas with star and moon print, button-up pajama shirt tucked in, (long pajama pants:1.4), matching pants, fluffy slippers, cozy, cute, petite", BOY + ", (bare legs:1.3), pants down, no pants, oversized shirt, hoodie"),
    ("moon-gown", "magical girl, (short hair:1.2), wavy hair, floor-length midnight blue gown, long skirt, moon phase embroidery along the hem, silver crescent moon brooch, sheer starry overskirt, long puffy sleeves, high collar, cute, petite", FRILL + ", (long hair:1.3)"),
    ("idol-dress", "idol, starlight idol costume, frilly white and lavender dress, knee-length layered skirt, white tights, sparkling stars, gold star trim, puffy short sleeves, white gloves, white boots, cute, petite", FRILL),
    ("teacup-dress", "tea party dress, (mint green:1.2) and cream frilly dress shaped like a teacup, saucer ruffle skirt, teacup print, lace collar, short puffy sleeves, white tights, mary janes, cute, petite", FRILL),
    ("garden-smock", "gardening smock, knee-length sage green smock with big pockets over long brown trousers, holding a small trowel, cream long-sleeve shirt, trousers tucked into rubber garden boots, seed packets in pocket, cute, petite", ADULT),
    ("raincoat", "yellow raincoat, buttoned, long sleeves, navy leggings, cute duck rain boots, holding a small clear umbrella, rainy day, cute, petite", ADULT),
    ("pumpkin-sweater", "autumn, chunky cream knit sweater, long sleeves, orange pumpkin pattern scarf, brown corduroy pants, ankle boots, cozy, cute, petite", ADULT),
    ("crystal-mage", "mage, ankle-length closed violet wizard robe, long skirt, wide sleeves, amethyst crystal clasp, gold trim, holding a crystal staff, glowing crystals, cute, petite", ADULT),
]

if __name__ == "__main__":
    a = [int(x) for x in sys.argv[1:]]
    n, first, pick = (a[0] if a else 6), (a[1] if a[1:] else 5400), a[2:]
    for nn, (slug, tags, neg) in enumerate(OUTFITS, 1):
        if pick and nn not in pick:
            continue
        for s in range(n):
            seed = first + nn * 100 + s
            print(nn, slug, seed, paint("rig-base.png", "rig-mask-outfit.png", f"outfit-c{nn:02d}-{slug}-{seed}", tags, seed, neg), flush=True)
