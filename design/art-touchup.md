# Art touch-up checklist

Epic #19. After See-through splits a picture into layers, check it against this list and fix what fails. A touch-up is often cheaper than regenerating. Every fix here runs headless through PhotoCraft (`photocraft-cli run`, or its MCP server), so it can be scripted.

Coordinates are in See-through's 1280×1280 space for the rig pose (`rig-base.png` padded to a square). Refer to layers by name: PhotoCraft renumbers layer ids when a file is reopened after a reorder.

## Checklist

| # | Look for | How to spot it | Fix |
|---|---|---|---|
| 1 | Grey/mauve patch on the forehead or between the eyes (the filled-in skin under the old bangs) | Hide front and back hair. Sample the forehead (`document.sampleColor` on the face layer): skin should match the chin, about `#fff3f0`. A blue-leaning sample (b > g) means a patch | `tools/art/pc_master_face.sh`: ellipse fill on the top of the head, then colour-range fills on the forehead band and between the eyes, all with `preserveTransparency` |
| 2 | No eyebrows when hair is hidden | `eyebrow` sits under `face` in the layer list | `layer.arrange.bringForward` on `eyebrow` until it is above `face` (in the script) |
| 3 | Accessories turned to junk (star clip as a wire crown, bow missing) | Look at the `headwear` layer on its own (`layer.showOnly`) | Hide `headwear`; make accessories as their own pieces, not from the split |
| 4 | Hair hides the eyes | Look at the stacked render | Regenerate: add `(hair over eyes:1.4)` to the negative prompt, `short bangs, forehead` to the prompt |
| 5 | Star eyes gone pale or brown | Look at the stacked render | Regenerate with `(purple eyes:1.2), star-shaped pupils`, negative `brown eyes` |
| 6 | Neck hidden behind the dress: See-through filled the collar opening with an "inside of the collar" shape, so the neck no longer comes up out of the dress (Molly: she is *in* the clothes, so the neck should show through the opening) | Hide `topwear`: the neck layer is there, but the dress covers it. Compare with the original (`src_img.png`): skin runs down into the collar's V | Place the original as a temporary layer, `select.colorRange` on the collar colours with `invert`, intersect with the neck's shape (`select.loadSelection` `transparency` of `neck`) and the opening box, `edit.clear` on `topwear`, delete the temporary layer. That leaves a speckle at the bottom of the V: clear a polygon of the V on `topwear` (`select.lasso`, `polygonal`, feather 1), then fill the same polygon on `neck` with a soft shadow (`#e6b2a8`, feather 4, `preserveTransparency`). Picking skin by colour instead (`skinTones`, or sampled points) also grabs the white collar and cuts holes in it |

## Mixing pieces

Hair from one split goes onto the touched-up master face: export it with `layer.showOnly` (front and back hair separately), hide the master's own hair and headwear, `file.placeEmbedded` both at `center [640,640]`, scale 100, then `layer.arrange.sendToBack` the back hair. Both pictures must share the rig pose.

## Gotchas

- PhotoCraft runs on the laptop (`~/.local/bin/photocraft-cli`, v0.24.6). Its MCP server can only read and write `~/Projects/art/touchup`.
- In zsh, pass layer names with spaces through an array (`"${H[@]}"`), or the shell splits `"front hair"`.
- See-through needs `--group_offload` on the desktop's 16 GB card, about 5 minutes per picture. Free ComfyUI first: `curl -X POST localhost:8188/free -d '{"unload_models":true,"free_memory":true}'`.
