# Bumbleina rig

Bumbleina is a cut-out rig, stacked as a bald body per outfit, then face overlays, then one hair piece. Any hair goes with any outfit. Code: `app/src/bumbleina.rs`. Art: `app/art/bumbleina/`.

## Rules

- **Everything is pixel-aligned to one base image** (832×1216, front rest pose, arms slightly away from the body). Layers and outfits are made by *inpainting* parts of that image. Pixels outside the mask stay identical, so nothing drifts.
- **Layers, bottom to top:** `body-<outfit>.png` (bald, with the head zone left empty), the face frames, then `hair-<style>.png` (bob, short, long, wavy). The bob also draws its swaying curls.
- **The head zone belongs to the hair piece.** Everything above her chin outside her face (skull, forehead, ears, hair) comes from the hair piece (mask: `tools/art/masks/head-zone.png`). Each piece brings its own head top, so a smaller hairstyle never shows a bald scalp around it. Bodies stay solid under the zone's soft edge, otherwise the backdrop shows through as a grey band at her brows.
- **Outfits** repaint only the area below her chin (`y >= 268`). The face is shared, so every face layer fits every outfit.
- **Face frames** repaint only a small eye box (`358,170–492,222`) or mouth box (`402,224–458,254`). The cut-out layer is stored with its top-left offset (eyes `346,158`, mouth `393,215`).
- **The bob's side curls sway.** `tools/art/split_hair.py` cut each outfit's two side curls out (`curl-<outfit>-l/r.png`, boxes in the script, mirrored in `bumbleina.rs`). It fills the hole in the body from nearby colours, so a swinging curl never shows a ghost of itself. The game draws each curl as an 8×8 mesh. The top edge and the strip next to her face stay pinned, because those edges meet hair that doesn't move; only the outer tips swing, up to 6 body px. The uncut bob-era bodies are kept as `body-<outfit>.orig.png`. `hair-bob.png` is cut from them, without the curls.
- **No whole-body motion.** A breathing/sway bounce was tried and looked wrong (Molly, 2026-12-09). Animate parts, not the whole figure.
- **Licence-clean stack only:** Animagine XL 4.0 + `bumbleina-v2` LoRA (trained on base-Animagine images only) and BiRefNet (MIT) for cut-outs.

## Making art

Run on the desktop (ComfyUI at 127.0.0.1:8188), with `tools/art/comfy_gen.py` and `tools/art/rig.py` side by side:

```
python rig.py paint rig-base.png rig-mask-outfit.png outfit-overalls "mint green overalls, ..." 4
python rig.py alpha rig-overalls.png alpha-overalls     # BiRefNet mask, white = her
```

Then apply the mask as the alpha channel: `magick img.png \( mask.png -colorspace gray -alpha off \) -compose CopyOpacity -composite out.png`.

### Hair and the bald base (`tools/art/head_layers.py`)

Painting new hair over old hair, or a hair asset made on its own, never cut cleanly (Molly, 2026-12-10). What works:

1. **Bald base** (`bald-base.png` in ComfyUI/input): `rig-base.png` with the whole head redrawn (`masks/bald-head.png`), `(bald:1.5)`, LoRA strength 0.5, seed 500. Erasing the bob instead left strands.
2. **Under-chin strip per outfit:** paste the bald head into `body-<outfit>.orig.png` above the chin, repaint `masks/under-chin.png` with the outfit's tags (where the bob hung beside her neck), then BiRefNet it. `head_layers.py body` builds the bald body from that.
3. **A hair style:** composite the bald base on green, then inpaint hair with `masks/head-zone.png` (short) or `masks/hair-long.png` (long, two strips beside her body so the outfit isn't redrawn), LoRA 0.2. `head_layers.py hair` keeps everything in the head zone plus lavender strands below the chin that grow from the head. It drops the green, sparkles and any redrawn clothes.
4. **Face frames** (`head_layers.py face`) are blink/talk inpaints on the bald base, cut with the eye and mouth masks.

Prompts and seeds for the current pieces: short = spiky, seed 601; long = straight with blunt bangs, seed 610; wavy = seed 611. Hair always gets `light purple hair`; drop `chibi`/`cute`, which bring extra faces.

## Testing on desktop

- `SIGILS_BEE=<outfit 0|1|2> SIGILS_HAIR=<0 bob|1 short|2 long|3 wavy> cargo run` opens the rig preview. Hold T to talk, O changes outfit, H changes hair, B goes back. B also works in the normal game.
- `SIGILS_SHOT=file.png` saves a screenshot `SIGILS_SHOT_AT` seconds in (default 2.5), then quits. Combine it with `SIGILS_BEE` or `SIGILS_END=win`.

## Next

- Arms as their own layers (a wave). Behind an arm is dress and body, which needs real inpainting, not a colour fill.
- A faint 1px mark can show where a curl's pinned strip ends at her chin line (y 262), visible only zoomed in.
- Hair edges carry a thin light fringe from the green key, visible on the dark backdrop.
- Hair choice isn't saved or offered to players yet; only the preview's H key switches it.
- Shrink the art: the embedded PNGs (bodies and curls) are listed by `du -ch app/art/bumbleina/[bcehm]*.png`.
