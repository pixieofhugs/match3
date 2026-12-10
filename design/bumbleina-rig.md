# Bumbleina rig

Bumbleina is a cut-out rig: one full-body image per outfit, plus small face overlays drawn at fixed pixel offsets. Code: `app/src/bumbleina.rs`. Art: `app/art/bumbleina/`.

## Rules

- **Everything is pixel-aligned to one base image** (832×1216, front rest pose, arms slightly away from the body). Layers and outfits are made by *inpainting* parts of that image. Pixels outside the mask stay identical, so nothing drifts.
- **Outfits** repaint only the area below her chin (`y >= 262`). The head is untouched, so every face layer fits every outfit.
- **Face frames** repaint only a small eye box (`358,170–492,222`) or mouth box (`402,224–458,254`). The cut-out layer is stored with its top-left offset (eyes `346,158`, mouth `393,215`).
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
- `SIGILS_SHOT=file.png` saves a screenshot 2.5 s in, then quits. Combine it with `SIGILS_BEE` or `SIGILS_END=win`.

## Next

- Split out hair (back and bangs) and arms as their own layers. This needs the hidden pixels behind them inpainted.
- Shrink the art: the three bodies are 2.8 MB of PNG, all embedded in the app.
