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

- `SIGILS_BEE=<outfit 0|1|2> cargo run` opens the rig preview. Hold T to talk, O changes outfit, W waves, B goes back. `SIGILS_WAVE=<secs>` starts a wave at that time, for shots. B also works in the normal game.
- `SIGILS_SHOT=file.png` saves a screenshot `SIGILS_SHOT_AT` seconds in (default 2.5), then quits. Combine it with `SIGILS_BEE` or `SIGILS_END=win`.

## Arm wave (issue #25, dress only so far)

Three layers, drawn in order: `body-dress.png` (the arm's shoulder end re-inpainted), `arm-dress.png` turned on the shoulder, then `cap-dress.png` (the sleeve cuff, cut straight from the uncut art) on top. At rest the arm and cap are the original pixels, so she looks exactly like `body-dress.noarm-orig.png`. Both layers sit at `80,370` (body px). The game waves on the win screen and on W in the rig preview.

- **Pivot (body px): `314,396`**, under the cuff. A wave turns the arm clockwise on screen up to about 54 deg, waggles it three times and lowers it over 1.9 s (`wave_angle` in `bumbleina.rs`).
- `tools/art/split_arm.py prep` writes the inpaint input and mask; `finish` writes arm, cap and body. The mask is the shoulder end of the arm (x >= 290) grown 4 px, minus the cuff. The rest of the arm sits on empty background, so it just goes transparent. The whole arm is blanked to the background colour before inpainting, otherwise the model paints the arm back in.
- Inpaint: `rig.paint`, seed **911**, tags `pink puff sleeve dress, pink dress bodice, side of torso, purple ribbon sash with a big bow, pink skirt, plain pale blue background`, extra negative `arm, hand, fingers, hands, skin, flesh, peach, bare arm, extra limbs, white frills, cuff`. Alpha by `rig.py alpha` (BiRefNet) on the pick. Seeds 913 to 915 painted skin back in; 910 and 912 painted more cuff.
- The arm is one rigid piece, so the wave bends only at the shoulder.
- Other outfits: not done. Run `split_arm.py prep`, paint, `finish` per outfit once the dress is approved, then fill in `arms` in `bumbleina.rs`.

## Next

- A faint 1px mark can show where a curl's pinned strip ends at her chin line (y 262), visible only zoomed in.
- Shrink the art: the embedded PNGs (bodies and curls) are listed by `du -ch app/art/bumbleina/[bcem]*.png | grep -v orig` (the `body-*.orig.png` originals are not embedded).
