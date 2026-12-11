# Bumbleina's mirror frame

Made with Animagine XL 4.0 img2img on the desktop ComfyUI, in the same style as the places and the isles.

- **Round 1:** guide `tools/art/mirror_guide.py`. Frames came out bare.
- **Round 2:** pearls and gems added to the guide. Molly liked it, but asked for the moon crest and bow to come off.
- **Round 3 (current):** guide `tools/art/mirror_guide_plain.py`, the round 2 guide with no crest or bow. "moon, crescent, ribbon, bow, crest, finial" in the negative prompt, denoise 0.76, seed 82. Sheets: `round3-sheets.jpg`, laid out top to bottom as d72-s82, d76-s111, d76-s82, d80-s112.

Pick: `mf5-d76-s82_00003_.png` (stained crystals, a pink heart gem at the tip, the band runs all the way round).

Cut with a white flood fill from the corners and the glass centre (fuzz 8%), trimmed, scaled to 400 px wide, into `app/art/mirror/frame.png` (400x696).

The glass hole sits at (0.1119, 0.0932) of the frame and is 0.7761 x 0.8682 of its size.

Licence: Animagine XL 4.0, CreativeML Open RAIL++-M.
