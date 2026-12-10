# Research Brief: Generating cute anime game assets locally (plants now, food later)

**Date:** 2026-12-09
**Type:** Analysis
**Downstream use:** the art pipeline for the garden (8 species × growth stages × mana colours + shimmer) and later food items, on the desktop (RTX 4070 Ti SUPER 16 GB, ComfyUI, Animagine XL 4.0). Bumbleina already has her own LoRA path; this brief covers *objects*.
**Time-sensitivity:** high. Model licences and "best model" picks change every few months, so re-check before shipping (phase 3).
**Tags:** `[unverified]` = not confirmed from a primary source. `[inference]` = my reasoning.

---

## TL;DR

Keep **Animagine XL 4.0** as the one base model. Its licence (CreativeML Open RAIL++-M, unmodified) is the cleanest of the anime models for a game you might sell. Most Illustrious-based and FLUX.1-dev models are murkier or non-commercial. Get the plant look from a **small item-style LoRA**, trained on ~20–30 curated references built from the ElevenLabs Moonbell. Try **IP-Adapter style transfer** first, since it needs no training. Cut sprites out with **BiRefNet (MIT)**, not RMBG-2.0, which is non-commercial.

The surprise: **don't bake glow and sparkles into the images.** Background removal mangles soft glows, and the game already draws glows and sparkles in code (`app/src/jewel.rs`). Generate clean objects on flat backgrounds and add the magic at runtime.

---

## Key Findings

### Base models and licences
1. **Animagine XL 4.0** is fine-tuned from SDXL 1.0 and adopts the CreativeML Open RAIL++-M licence "without any modifications or additional restrictions". Third-party summaries say it allows commercial use with use-based restrictions (no harmful uses; pass the restrictions on to derivatives). No source states the ownership of outputs outright. Sources: [HF model card](https://huggingface.co/cagliostrolab/animagine-xl-4.0), [Replicate readme](https://replicate.com/rocketdigitalai/animagine-xl-4.0/readme) [secondary].
2. **The Illustrious XL licence is contested.** The v0 card says Fair AI Public License 1.0-SD. The paper describes a research or non-commercial licence. A v1.0 repost was flagged as really being AGPL-3.0. Some derivatives (NoobAI) add commercial bans. The v2.0 HF card lists creativeml-openrail-m, which needs checking per version. Sources: [paper](https://ar5iv.labs.arxiv.org/html/2409.19946), [HF v0](https://huggingface.co/OnomaAIResearch/Illustrious-xl-early-release-v0), [legal-issue thread](https://huggingface.co/Liberata/illustrious-xl-v1.0/discussions/5), [Civitai article](https://civitai.com/articles/18619). This matters because most cute LoRAs on Civitai today are built for Illustrious.
3. **FLUX.1 [dev] and Kontext [dev] are non-commercial weights**, and whether their *outputs* can be used commercially is disputed (licence v1.1 may have narrowed it). **FLUX.1 [schnell] is Apache 2.0.** Sources: [HF dev discussion](https://huggingface.co/black-forest-labs/FLUX.1-dev/discussions/7), [Kontext discussion](https://huggingface.co/black-forest-labs/FLUX.1-Kontext-dev/discussions/6), [Modal](https://modal.com/blog/flux-dev) [secondary].
4. **Apache-2.0 alternatives for object consistency:** Qwen-Image-Edit-2511 and FLUX.2 [klein] 4B. Klein advertises "character, object, and style reference with no fine-tuning". FLUX.2 [dev] and klein 9B are non-commercial. Newer Qwen 2.x releases are API-only or non-commercial. Sources: [invideo licence matrix](https://invideo.io/blog/open-source-image-models-licenses/), [effoma](https://effoma.com/blog/open-weights-image-generation-licenses-2026/) [secondary, unverified against the model cards]. Whether either fits on 16 GB alongside our workflow is `[unverified]`.

### Getting the look
5. **IP-Adapter Plus (ComfyUI)** has a "style transfer precise" weight type for SDXL that reduces composition bleed. The repo suggests strength ~0.8 and boost ~0.3, and calls it a "1-image LoRA". It is the zero-training way to push Animagine toward the Moonbell look. Sources: [cubiq/ComfyUI_IPAdapter_plus](https://github.com/cubiq/ComfyUI_IPAdapter_plus), [RunComfy guide](https://www.runcomfy.com/id/comfyui-workflows/comfyui-ipadapter-plus-for-style-and-composition-transfer) [practitioner].
6. **Style LoRA dataset size is contested.** Estimates run 15–30 images for a narrow style, or 50–200+ for a broad one. Everyone agrees quality beats quantity and the subjects should vary, so the LoRA learns the style rather than one plant. Sources: [stable-diffusion-art](https://stable-diffusion-art.com/train-lora-sdxl/), [alvdansen on HF](https://huggingface.co/blog/alvdansen/thoughts-on-lora-training-1), [Bieler guide](https://medium.com/@guillaume.bieler/a-comprehensive-guide-to-training-a-stable-diffusion-xl-lora-optimal-settings-dataset-building-844113a6d5b3) [practitioner]. Our style is narrow (one pot, one palette, one lighting), so ~20–30 should do `[inference]`.
7. **No dedicated "kawaii item" SDXL LoRA turned up.** The game-icon LoRAs that exist (SXZ D.U.C.K. with trigger "icon of", Zavy's Fantasy Icons, game-icons.net style) are not cute. Kawaii food LoRAs are pixel-art (Illustrious) or built for Z-Image, not SDXL. Sources: [Civitai SXZ](https://civitai.com/models/44726), [Zavy](https://comfy.icu/models/423581/Zavy-s-Fantasy-Icons-SDXL), [PixelArt Food Icons IL](https://comfy.icu/models/2435943/PixelArt-Food-Icons-IL) [weak]. So we train our own, which also sidesteps third-party LoRA licences.
8. **ControlNet Union SDXL (xinsir) is Apache 2.0.** It covers lineart, anime lineart, scribble, canny, depth and more in one ~2.5 GB file. xinsir's anime-painter (scribble → anime) is also Apache 2.0. Whether *tile* is included is unclear. Use it to lock silhouettes: sketch a bud shape and the model paints it in-style. Sources: [HF controlnet-union-sdxl-1.0](https://huggingface.co/xinsir/controlnet-union-sdxl-1.0), [anime-painter](https://huggingface.co/xinsir/anime-painter), [tile question](https://huggingface.co/xinsir/controlnet-tile-sdxl-1.0/discussions/7).

### Transparent sprites
9. **BiRefNet weights are MIT, and ComfyUI supports BiRefNet natively, outputting RGBA.** BiRefNet-HR handles fine edges best. **RMBG-2.0 is CC BY-NC 4.0** (commercial needs a BRIA agreement) and is built on BiRefNet anyway. Sources: [ComfyUI docs: BiRefNet](https://docs.comfy.org/tutorials/utility/remove-background-birefnet), [RMBG-2.0 repo](https://github.com/Bria-AI/RMBG-2.0), [Medium comparison](https://medium.com/code-canvas/background-removal-in-comfyui-just-got-really-really-good-2a12717ff0db) [practitioner].
10. **LayerDiffuse** generates with real alpha on SDXL (a rank-256 LoRA plus a decode node, sizes must be multiples of 64). It reportedly doesn't work with Illustrious/NoobAI and doesn't work with img2img. Whether it works with Animagine 4.0 is `[unverified]`; it's worth one test because it keeps soft edges. Sources: [huchenlei/ComfyUI-layerdiffuse](https://github.com/huchenlei/ComfyUI-layerdiffuse), [paper](https://arxiv.org/abs/2402.17113), [stable-diffusion-art](https://stable-diffusion-art.com/transparent-background).

### Colour variants
11. Runtime recolour options:
    - **Multiply tint** is cheapest but coarse.
    - **Hue shift (HSV)** is easy but moves all hues together.
    - **Greyscale + palette/gradient lookup** gives full control but needs a special sprite workflow (a mask for which pixels are petals).

    Sources: [pvigier](https://pvigier.github.io/2019/10/06/palette-swapping-with-shaders.html), [Tuts+](https://code.tutsplus.com/how-to-use-a-shader-to-dynamically-swap-a-sprites-colors--cms-25129t), [MonoGame](https://docs.monogame.net/articles/tutorials/advanced/2d_shaders/06_color_swap_effect/index.html) [practitioner].

---

## Monetization-safe stack (Molly's rule, 2026-12-09: only tools that allow selling the game later)

| Use | Pick | Licence | Avoid |
|---|---|---|---|
| Base model | Animagine XL 4.0 | CreativeML Open RAIL++-M | Illustrious derivatives (contested), FLUX.1-dev / Kontext-dev (non-commercial) |
| LoRA training | kohya sd-scripts | Apache-2.0 | third-party Civitai LoRAs, unless each licence is checked |
| Shape control | xinsir ControlNet Union SDXL | Apache-2.0 | |
| Cut-outs | BiRefNet | MIT | RMBG-2.0 (CC BY-NC) |
| Object edits (optional) | Qwen-Image-Edit-2511, FLUX.2 klein 4B | Apache-2.0 (per secondary sources) | FLUX.2 dev / klein 9B |
| Training data | our own Animagine outputs and our own drawings | — | ElevenLabs/gpt-image outputs until their commercial terms are confirmed for Molly's plan |

ComfyUI is GPL-3.0, but it's a tool, and its licence doesn't attach to the images it produces `[inference]`. Store policy and copyright (AI-disclosure rules on Google Play, weak copyright protection for purely AI-generated images) are a separate check before phase 3 `[unverified, not researched here]`.

---

## Context & Background

- `PRODUCT.md` and `research/garden-meta.md` already plan **one 2-layer drawing per species, petals tinted in code** and **shared seed/sprout/bud sprites**, so only the *bloom* is per-species. That cuts generation to ~8 hero images plus 3 stage sprites, not 8 × 4 × 6 × 2.
- A test prompt for the Moonbell on Animagine came out generic (starflowers, terracotta pot, no face). Animagine is character-trained, and object prompts need a style anchor.
- The approved style references are the ElevenLabs/gpt-image Moonbell and Bumbleina sheet.

---

## Recommended pipeline `[inference, built from the findings]`

1. **Style anchor first (no training).** Run Animagine + IP-Adapter (style transfer precise) with the Moonbell as the reference. Use fixed prompt scaffolding: `no humans, still life, potted plant, lavender pot, gold star emblem, simple background, flat background, centered, cute`. If 3 or more of 8 species land in style, skip straight to step 3.
2. **Item-style LoRA** (`starshine-item`) if step 1 is inconsistent:
   - Curate 20–30 images of *varied* subjects in the target style: a few gpt-image generations per species, plus pots, seeds and food.
   - Caption the subject, not the style.
   - Train on Animagine the same way as the Bumbleina LoRA, about 15 minutes on the desktop.
   - This one LoRA then covers plants **and food**.
3. **Generate with no glow, on a flat mid-tone background** (not black, which hurts cut-outs). Leave out sparkles, stardust and halo. The engine already has `glow()`, `sparkle()` and stardust in `jewel.rs`, so glows stay crisp at any size, animate, and never fight the cut-out.
4. **Cut out with BiRefNet** (native ComfyUI node, MIT). Test LayerDiffuse once as an alternative.
5. **Growth stages:**
   - **Seed, sprout and the pot:** one shared sprite each, drawn once and reused for every species.
   - **Bud:** generate one bud per species with ControlNet scribble or lineart from a quick bud silhouette, so it reads as "this species, closed".
   - **Bloom:** the per-species hero image.
   - The pot is **its own sprite** and the plant sits on top, so every stage lines up on the same rim.
6. **Colour variants: generate one colour per species, recolour at runtime.**
   - Make a petal mask per bloom. A segmentation node or a quick manual mask is fine; 8 masks is little work.
   - In the shader, recolour masked pixels with a **gradient map** (petal brightness → that mana colour's 3-stop ramp: shadow, base, highlight). Multiplying flattens anime cel highlights; a gradient map keeps the light/shadow bands `[inference]`.
   - Shimmer = an iridescent ramp plus the sparkle overlay in code.
   - Result: ~8 generated blooms instead of 96 images, with colours that are always consistent.
   - Fallback: if a species looks wrong recoloured, generate that colour directly with img2img at low denoise.
7. **Food (later):**
   - Same item LoRA, `no humans, food focus, <dish>, simple background`.
   - Optional kawaii faces only on garden produce (it's a cute touch, but a face on every dish gets noisy).
   - Same BiRefNet cut-out. Food needs no colour variants.

---

## Tensions & Unknowns

- **Licences:** I read no licence text first-hand; findings 1–4 rest on model cards and secondary summaries. Before phase 3, read the RAIL++-M text and the Animagine card directly. I found nothing on the copyright status of the training data, and RAIL++-M doesn't cover it.
- **Mixing ElevenLabs/gpt-image references into a LoRA's training data:** the ElevenLabs output terms weren't checked here (the free tier may restrict commercial use). If the item LoRA trains on gpt-image Moonbells, that question carries over.
- **IP-Adapter on Animagine 4.0:** the IP-Adapter SDXL weights were trained on base SDXL. Behaviour on anime fine-tunes varies `[unverified]`.
- **LayerDiffuse + Animagine:** untested; the reports say no for Illustrious, and Animagine 4.0 isn't Illustrious-based.
- **Gradient-map recolour vs generated colours:** unproven on our art. Pink → mint on a cel-shaded petal might look off. Prototype with the existing Moonbell before committing.
- **FLUX.2 klein 4B / Qwen-Image-Edit** might beat SDXL at "same object, new stage" edits, but VRAM fit and quality are untested.

---

## If This Becomes a decision (which pipeline to build)

The trade-off is **training a LoRA (one-off ~1 hour of curation + 15 min of training)** against **IP-Adapter (zero setup, less consistent)**. Lean: try IP-Adapter on 3 species in an afternoon. If more than one is off-model, train the item LoRA, because food will need it too. Either way, settle **runtime glow** and **runtime recolour** now: they shrink the asset count by ~10× and follow the plan already in PRODUCT.md.

---

## Sources

| Source | URL | Type | Notes |
|---|---|---|---|
| Animagine XL 4.0 card | https://huggingface.co/cagliostrolab/animagine-xl-4.0 | primary | RAIL++-M, unmodified |
| Replicate Animagine readme | https://replicate.com/rocketdigitalai/animagine-xl-4.0/readme | secondary | commercial-use summary |
| Illustrious paper | https://ar5iv.labs.arxiv.org/html/2409.19946 | primary | research licence wording |
| Illustrious v0 card | https://huggingface.co/OnomaAIResearch/Illustrious-xl-early-release-v0 | primary | FAIPL-1.0-SD |
| Illustrious v1.0 legal thread | https://huggingface.co/Liberata/illustrious-xl-v1.0/discussions/5 | practitioner | AGPL claim |
| Civitai Illustrious/Noob article | https://civitai.com/articles/18619 | weak | derivative restrictions |
| FLUX.1-dev licence discussion | https://huggingface.co/black-forest-labs/FLUX.1-dev/discussions/7 | practitioner | outputs clause |
| Kontext-dev licence discussion | https://huggingface.co/black-forest-labs/FLUX.1-Kontext-dev/discussions/6 | practitioner | v1.1 narrowing |
| Modal on FLUX dev | https://modal.com/blog/flux-dev | secondary | |
| invideo licence matrix | https://invideo.io/blog/open-source-image-models-licenses/ | secondary | Qwen/FLUX.2 licences |
| effoma licences 2026 | https://effoma.com/blog/open-weights-image-generation-licenses-2026/ | secondary | |
| ComfyUI IPAdapter plus | https://github.com/cubiq/ComfyUI_IPAdapter_plus | primary | style transfer precise |
| RunComfy IPAdapter guide | https://www.runcomfy.com/id/comfyui-workflows/comfyui-ipadapter-plus-for-style-and-composition-transfer | practitioner | |
| stable-diffusion-art LoRA SDXL | https://stable-diffusion-art.com/train-lora-sdxl/ | practitioner | dataset size |
| alvdansen LoRA thoughts | https://huggingface.co/blog/alvdansen/thoughts-on-lora-training-1 | practitioner | style LoRA sizes |
| Bieler SDXL LoRA guide | https://medium.com/@guillaume.bieler/a-comprehensive-guide-to-training-a-stable-diffusion-xl-lora-optimal-settings-dataset-building-844113a6d5b3 | practitioner | |
| SXZ D.U.C.K. game assets | https://civitai.com/models/44726 | weak | icon LoRA |
| Zavy's Fantasy Icons | https://comfy.icu/models/423581/Zavy-s-Fantasy-Icons-SDXL | weak | |
| PixelArt Food Icons IL | https://comfy.icu/models/2435943/PixelArt-Food-Icons-IL | weak | Illustrious, pixel |
| xinsir ControlNet Union SDXL | https://huggingface.co/xinsir/controlnet-union-sdxl-1.0 | primary | Apache 2.0 |
| xinsir anime-painter | https://huggingface.co/xinsir/anime-painter | primary | Apache 2.0 |
| ComfyUI BiRefNet tutorial | https://docs.comfy.org/tutorials/utility/remove-background-birefnet | primary | native, RGBA |
| RMBG-2.0 | https://github.com/Bria-AI/RMBG-2.0 | primary | CC BY-NC 4.0 |
| BiRefNet vs RMBG write-up | https://medium.com/code-canvas/background-removal-in-comfyui-just-got-really-really-good-2a12717ff0db | practitioner | edges |
| ComfyUI-layerdiffuse | https://github.com/huchenlei/ComfyUI-layerdiffuse | primary | SDXL/SD1.5 only |
| LayerDiffuse paper | https://arxiv.org/abs/2402.17113 | primary | |
| stable-diffusion-art transparent | https://stable-diffusion-art.com/transparent-background | practitioner | img2img limit |
| pvigier palette swapping | https://pvigier.github.io/2019/10/06/palette-swapping-with-shaders.html | practitioner | |
| Tuts+ colour-swap shader | https://code.tutsplus.com/how-to-use-a-shader-to-dynamically-swap-a-sprites-colors--cms-25129t | practitioner | |
| MonoGame colour swap | https://docs.monogame.net/articles/tutorials/advanced/2d_shaders/06_color_swap_effect/index.html | primary | |
