# Bumbleina rig

Bumbleina is a cut-out rig: one full-body image per outfit, plus small face overlays drawn at fixed pixel offsets. Code: `app/src/bumbleina.rs`. Art: `app/art/bumbleina/`.

## Rules

- **Everything is pixel-aligned to one base image** (832×1216, front rest pose, arms slightly away from the body). Layers and outfits are made by *inpainting* parts of that image. Pixels outside the mask stay identical, so nothing drifts.
- **Outfits** repaint only the area below her chin (`y >= 262`). The head is untouched, so every face layer fits every outfit.
- **Face frames** repaint only a small eye box (`358,170–492,222`) or mouth box (`402,224–458,254`). The cut-out layer is stored with its top-left offset (eyes `346,158`, mouth `393,215`).
- **Side curls sway.** `tools/art/split_hair.py` cuts each outfit's two side curls out (`curl-<outfit>-l/r.png`, boxes in the script, mirrored in `bumbleina.rs`). It fills the hole in the body from nearby colours, so a swinging curl never shows a ghost of itself. The hole is only what the curl layer holds (hair that hangs from above her chin, and its see-through rim), never clothes the curl does not cover, so the still curls put back over the body match `body-<outfit>.orig.png`. The game draws each curl as an 8×8 mesh. The top edge and the strip next to her face stay pinned, because those edges meet hair that doesn't move; only the outer tips swing, up to 6 body px. The script keeps the uncut bodies as `body-<outfit>.orig.png`; rerun it after changing any body.
- **No whole-body motion.** A breathing/sway bounce was tried and looked wrong (Molly, 2026-12-09). Animate parts, not the whole figure.
- **Licence-clean stack only:** Animagine XL 4.0 + `bumbleina-v2` LoRA (trained on base-Animagine images only) and BiRefNet (MIT) for cut-outs.

## Making art

Run on the desktop (ComfyUI at 127.0.0.1:8188), with `tools/art/comfy_gen.py` and `tools/art/rig.py` side by side:

```
python rig.py paint rig-base.png rig-mask-outfit.png outfit-overalls "mint green overalls, ..." 4
python rig.py alpha rig-overalls.png alpha-overalls     # BiRefNet mask, white = her
```

Then apply the mask as the alpha channel: `magick img.png \( mask.png -colorspace gray -alpha off \) -compose CopyOpacity -composite out.png`.

## Testing on desktop

- `SIGILS_BEE=<outfit 0|1|2> cargo run` opens the rig preview. Hold T to talk, O changes outfit, B goes back. B also works in the normal game.
- `SIGILS_FACE=wink|sleepy|surprised` sets `Rig::expression` for the preview (the game doesn't set it yet). Talking cycles closed, half, open, half.
- `SIGILS_SHOT=file.png` saves a screenshot `SIGILS_SHOT_AT` seconds in (default 2.5), then quits. Combine it with `SIGILS_BEE`, `SIGILS_END=win|lose` (with `SIGILS_BANK=n`) or `SIGILS_SCREEN=levelstart|play|pause|settings` (the default opens on Main).

## Next

- Arms as their own layers (a wave). Behind an arm is dress and body, which needs real inpainting, not a colour fill.
- A faint 1px mark can show where a curl's pinned strip ends at her chin line (y 262), visible only zoomed in.
- Shrink the art: the embedded PNGs (bodies and curls) are listed by `du -ch app/art/bumbleina/[bcem]*.png | grep -v orig` (the `body-*.orig.png` originals are not embedded).
