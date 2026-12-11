# Bumbleina's mirror frame

Animagine XL 4.0 img2img on the desktop ComfyUI from `tools/art/mirror_guide.py` (a lancet arch band with pearls, side gems, a moon crest and a bow), the same style as the places and the isles. Round 1 (plain guide) came out bare; round 2 added pearls and gems to the guide and "very ornate … pearls … filigree" to the prompt.

Pick: `mf2-d76-s82_00003_.png` (stained-crystal band, heart under the moon crest, a bow at the foot). Runner-up: `mf2-d76-s82_00001_.png`.

Cut with a white flood fill from the corners and from the glass centre (fuzz 8%), cropped to the frame's bounds (537x1068+147+80), 400 px wide, into `app/art/sky/mirror-frame.png`. The glass hole is at (0.1136, 0.1648) of the frame, 0.7765 x 0.7697 of its size: `looking_glass()` fits the frame round the glass rect from those numbers.
