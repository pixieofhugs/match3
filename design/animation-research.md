# Animation research: cut-out rig, gestures, tools

> The layered rig this was written for is retired (see `design/bumbleina-rig.md`); the craft findings still apply to the chibi art.

Research for #25 after the first wave (draft #100, `arm-wave-rig`) was turned down. That attempt cut the whole arm out as one rigid piece and turned it up to about 54° on a shoulder pivot (`wave_angle`). The hand stayed closed, and the arm only bent at the shoulder. This note covers how cut-out characters are animated in professional tools and what that means for Bumbleina.

Source tags: **[L2D]** docs.live2d.com, **[Spine]** esotericsoftware.com, **[Godot]** docs.godotengine.org, **[MQ]** the macroquad 0.4.16 source (the version in `Cargo.lock`), **[ToL]** Thomas & Johnston, *The Illusion of Life* (1981), ch. 3 "The Principles of Animation", **[ASK]** Williams, *The Animator's Survival Kit*. I give section names for the books but no page numbers. I read the books from memory and could not fetch them.

## Findings

### 1. From one illustration to a puppet

- **Split finely, by what moves.** "Material separation is the process of dividing an illustration into parts… the more detailed the division, the better the quality of the model" ([L2D: About Material Separation](https://docs.live2d.com/en/cubism-editor-manual/divide-the-material)). The tutorial's split: hair into bangs, sides and back; eyes into lashes, iris and whites; mouth into upper lip, lower lip and inside. The body goes into neck, torso, arms and legs, and **"the arms should be separated by the upper arm, forearm, and hand"** ([L2D: Illustration Processing](https://docs.live2d.com/en/cubism-editor-tutorials/psd/)).
- **Paint what the parts hide, and paint it bigger.** Draw the eye whites "because the part hidden by the eyeballs is visible when the eyeballs are moved". Paint the face outline under the hair in skin colour only. Draw the neck larger so it "is not visibly cut off when the face is moved". Draw the inside of the mouth one size larger (same page). Parts "that will be visible when other parts move" are drawn first ([L2D: Material Separation](https://docs.live2d.com/en/cubism-editor-manual/divide-the-material)). Our curl and arm inpainting already follows this.
- **Three kinds of motion.** (a) An **art mesh** is a textured polygon whose vertices move. (b) A **warp deformer** moves a lattice and "also deforms the mesh inside". (c) A **rotation deformer** turns its contents by an angle. Rotating a mesh or a warp deformer "can distort the shape", so "if you want to rotate an object without changing its shape, use a rotation deformer" ([L2D: Deformer](https://docs.live2d.com/en/cubism-editor-manual/deformer/)).
- **Bones with weighted meshes** are the Spine and Godot equivalent. "Meshes can be deformed automatically when bones are transformed by using weights… Most or all deformation should be done using weights", and the vertex count should stay low ([Spine: Meshes](http://esotericsoftware.com/spine-meshes)). In Godot each part is a `Polygon2D` traced from one texture and bound to `Bone2D`s with painted weights. Bends look wrong unless you "add internal vertices where joints bend" ([Godot: 2D skeletons](https://docs.godotengine.org/en/stable/tutorials/animation/2d_skeletons.html)).
- **A rigid part** is one rotation deformer, or a Spine region attachment with no mesh. It works for small turns of things that don't bend. The #100 arm was one rigid part for upper arm, forearm and hand together.

### 2. Gestures: hands and the wave

- **Big pose changes swap drawings. They don't deform the old one.** Live2D handles arm poses with **pose switching**: "Models with multiple arms should have separate parts for each arm to be switched", shown at 100 and hidden at 0 ([L2D: Create Motion with Pose Switching](https://docs.live2d.com/en/cubism-editor-manual/change-pose/)). A JSON pose group makes sure "only one of the parts will be displayed for the group" ([L2D: Pose Settings](https://docs.live2d.com/en/cubism-editor-manual/pose-setting/)). Crossfading overlapping parts can show, so keep the overlap small and blur the overlapping edges (change-pose page). Spine works the same way: a slot "is a container for attachments, where only one attachment (or none) can be visible at any given time… The visible attachment can be keyed in animations" ([Spine: Slots](http://esotericsoftware.com/spine-slots)).
- **Hands are separate parts with drawn variants.** Hand shape (closed, open, open palm facing out) is a swapped drawing in its own slot at the end of the forearm. A mesh only adds small bends; Live2D's `ParamHandL/R` "Deform … hand", range ±10 ([L2D: Standard Parameter List](https://docs.live2d.com/en/cubism-editor-manual/standard-parameter-list/)). No tool's docs suggest warping a closed fist into an open hand.
- **Timing principles.** *Anticipation* comes before the main action. *Follow-through and overlapping action* mean parts keep moving and settle at different times. *Slow in and slow out*, *arcs* and *secondary action* also apply ([ToL] ch. 3). Williams adds *breaking of joints*: a joint chain moves in succession, so the wrist and hand trail the forearm ([ASK] "Overlapping Action" / "Flexibility"). His timing advice is to work in frames at 24 fps, mostly on twos ([ASK] "Timing", "Spacing").
- **The wave is a forearm motion.** A friendly wave raises the upper arm once and then holds it. The waggle is the forearm swinging on the **elbow**, with the open hand lagging a few frames ([ASK] breaking of joints). The #100 version swung from the shoulder, which is why it read as a stiff semaphore. No primary source gives standard wave frame counts. The numbers in the recommendation below are **ours**, built from these principles; tune them by eye.

### 3. Idle motion without moving the figure

- **Breathing** is a parameter on the torso and shoulders, not a translation of the whole figure. `ParamBreath` runs 0 to 1 ("Breathe in when +") ([L2D: Standard Parameter List](https://docs.live2d.com/en/cubism-editor-manual/standard-parameter-list/)). The SDK drives it with a sine: offset 0.5, peak 0.5, period 3.2345. Head angles get periods of 3.5 to 6.5 and the body 15.5, all at weight 0.5 ([L2D SDK: Breath](https://docs.live2d.com/en/cubism-sdk-manual/breath/)). Using different periods that are not multiples of each other keeps the loop from looking mechanical. For us that means a 1 to 2 px warp of the chest, shoulders and sleeves, pinned at the waist and neck. Never a body bounce.
- **Hair and clothes** sway through physics: multi-stage pendulums whose input is head or body angle and whose output is the sway parameters. "Ease of swinging" ~0.7 to 0.99 is a common start ([L2D: Physics Settings](https://docs.live2d.com/en/cubism-editor-manual/physical-operation-setting/)). Our curls already sway on an 8×8 mesh with pinned edges. The missing piece is reacting to events: the curls should swing harder after the arm moves (follow-through, [ToL]).
- **Blinks** in the Cubism source: closing 0.10 s, closed 0.05 s, opening 0.15 s. The next blink comes after a random wait of 0 to 2×interval−1 s, with interval 4 s ([CubismEyeBlink.cpp](https://github.com/Live2D/CubismNativeFramework/blob/develop/src/Effect/CubismEyeBlink.cpp)). Our blink holds a closed frame for 0.13 s with no half-closed frame in between. Using the existing half-eye art for closing and opening would match that 0.3 s blink shape.

### 4. What macroquad 0.4.16 can do

- `Mesh { vertices: Vec<Vertex>, indices: Vec<u16>, texture: Option<Texture2D> }` and `draw_mesh(&Mesh)` draw textured triangles. `Vertex` has `position: Vec3`, `uv: Vec2`, `color: [u8;4]` and a spare `normal: Vec4` ([MQ] `src/models.rs` L10–53).
- Limits: indices are `u16`. The default batch is 10,000 vertices and 5,000 indices (`Conf::draw_call_vertex_capacity`/`index_capacity`, [MQ] `src/lib.rs` L913–914). `geometry()` warns "exceeded max drawcall size, clamping" and cuts off anything over the limit ([MQ] `src/quad_gl.rs` L878–884). An arm mesh of about 200 vertices is far below that.
- `draw_texture_ex` has `rotation` and `pivot` for rigid parts ([MQ] `src/texture.rs` L499–582). `load_material`/`gl_use_material` allow custom shaders if we ever need them ([MQ] `src/material.rs`).
- **We already ship mesh deformation.** `draw_curl` in `app/src/bumbleina.rs` builds an 8×8 `Mesh` and moves its vertices in code. A two-bone skinned arm is the same code with a different vertex function.

### 5. Making the extra art locally (ComfyUI, 16 GB, Animagine XL 4.0)

- **Hands are the model's known weak spot.** Animagine XL 4.0 "may struggle with complex anatomical details, particularly hand poses and finger counting". Recommended settings: Euler a, 28 steps, CFG 5, 832×1216, tag prompts ([HF: animagine-xl-4.0](https://huggingface.co/cagliostrolab/animagine-xl-4.0)). `rig.py` already uses these.
- **Inpaint in place**, the way `rig.py paint` does, to stay on-model. The surrounding pixels are the best style reference there is. A hand is only about 60 px in the 832×1216 base, too small for SDXL to draw fingers. **Inpaint Crop and Stitch** crops around the mask, resizes the crop to 1024 for SDXL, then "stitches the inpainted image back into the original image without altering unmasked areas" ([GitHub: lquesada/ComfyUI-Inpaint-CropAndStitch](https://github.com/lquesada/ComfyUI-Inpaint-CropAndStitch), GPL-3.0, so use it as a tool only and never ship it).
- **ControlNet for shape.** `xinsir/controlnet-union-sdxl-1.0` (Apache-2.0) takes openpose, depth, lineart and **AnimeLineart**. The ProMax version adds inpainting ([HF card](https://huggingface.co/xinsir/controlnet-union-sdxl-1.0)). The SDXL openpose card's example runs `hand_and_face=False` and makes no claim about hands ([HF: controlnet-openpose-sdxl-1.0](https://huggingface.co/xinsir/controlnet-openpose-sdxl-1.0)). Strength and `start_percent`/`end_percent` set how hard and how long the control applies, and several ControlNets can be chained ([ComfyUI docs](https://docs.comfy.org/tutorials/controlnet/controlnet)).
- **HandRefiner** is a depth-conditioned inpainting pass made for hands. A mesh-reconstruction model supplies "correct finger count, hand shape" ([arXiv 2311.17957](https://arxiv.org/abs/2311.17957)). Its ComfyUI preprocessor (`depth_hand_refiner`, MeshGraphormer) ships only an **SD1.5** ControlNet ([comfyui_controlnet_aux](https://github.com/Fannovel16/comfyui_controlnet_aux)). On SDXL you would feed its depth map to the union model's depth mode. That is untested, and a real-hand reconstructor may not find chibi mitten hands.
- **What works most reliably for a chibi hand:** a simple drawn **lineart guide**: an open-palm outline with five short fingers and the thumb out, scaled to the forearm. Use AnimeLineart control at strength ~0.6–0.8 that ends around 0.6–0.7 of the steps, with crop-and-stitch at 1024. Run 16+ seeds and let a person pick. I base this on the docs above rather than a test.
- **IP-Adapter** gives one-image conditioning (`ip-adapter-plus_sdxl_vit-h`). The ComfyUI node pack is now "maintenance only" ([cubiq/ComfyUI_IPAdapter_plus](https://github.com/cubiq/ComfyUI_IPAdapter_plus)). It only helps when generating off-canvas. In-place inpainting plus our `bumbleina-v2` LoRA already keeps her on-model.
- **LoRA:** keep `bumbleina-v2` for identity. Don't train a hand LoRA until in-place inpainting has failed.

### 6. Runtimes: off the shelf or in-house

| Option | Works with macroquad? | Cost |
|---|---|---|
| **Spine** via `rusty_spine` 0.8 (Spine 4.2, transpiled from spine-c, has a miniquad example) ([GitHub](https://github.com/jabuwu/rusty_spine), [Spine runtimes](http://esotericsoftware.com/spine-runtimes)) | Yes. macroquad runs on miniquad | A paid Spine Editor licence. The runtime licence needs "each user of the Products obtains their own Spine Editor license" ([licence](http://esotericsoftware.com/spine-runtimes-license)). The editor is a GUI app that agents can't drive. |
| **Rive** via `rive-rs` (MIT) | No. It renders through Vello, with known image-mesh "gaps between triangles" ([README](https://github.com/rive-app/rive-rs/blob/main/README.md)) | A second renderer, and the image meshes we need are its weak spot |
| **DragonBones** | No Rust runtime. JS/C++ only ([DragonBonesJS](https://github.com/DragonBones/DragonBonesJS)) | A port |
| **Live2D Cubism** | No Rust SDK (Native is C++), proprietary | GUI editor and a licence |
| **In-house** bones and skinned meshes on `draw_mesh` | Already in use (curls) | About 150 lines. Agents can write and test it, and it's plain Rust |

**Pick the in-house rig.** Every tool above assumes a person working in a GUI editor. Our animator is an agent writing code. The parts we need (two bones, a weighted mesh, swappable hand slots, keyed curves) are small, and we already have the mesh half working.

## Recommended approach for Bumbleina

1. **Technique:** do what Live2D and Spine do. Make **separate drawings for big pose changes**, add **small mesh bends** between them, and keep **hands in their own slot with swapped drawings**. Never rotate one drawing far from the pose it was drawn in.
2. **Arm rig (in-house, in `bumbleina.rs`):** the arm is a mesh about 6 columns by 16 rows, cut as in #100. It is driven by two bones: upper arm (shoulder pivot) and forearm (elbow pivot). Weights are computed from the distance along the arm axis, with a smoothstep blend over ~15 px around the elbow. This is the same "weights from geometry" approach as `sway`/`pinned`, so the elbow bends without a seam ([Godot]: extra vertices at the joint). The **hand** is a separate sprite or mesh slot on the forearm tip, with a little lag of its own (breaking joints).
3. **Drawings needed (dress first):** `arm-rest` (existing, closed hand, matches the original pixels). `arm-up`: upper arm out about 30°, forearm close to vertical, **open hand, palm toward the viewer**. `hand-open-tilt`: the same open hand tilted about 15°, for the ends of each swing. Also reuse the #100 body re-inpaint (seed 911) so the body behind the arm is painted. Make `arm-up` by inpainting the arm area plus the empty space above the shoulder with crop-and-stitch, the `bumbleina-v2` LoRA, and AnimeLineart control from a simple drawn guide. Run 16 seeds and have the owner pick.
4. **First gesture to redo: the wave on the win screen**, dress only, the same scope as #100.
5. **The wave (2.0 s, at 60 fps; the 24 fps frame counts are for planning):**

| Time | Beat | What moves |
|---|---|---|
| 0.00–0.15 s (4 fr) | Anticipation | `arm-rest` forearm dips ~5° and the eyes go to the happy-closed or open-smile mouth layer. Nothing else moves. |
| 0.15–0.25 s (2–3 fr) | Swap | A hard cut to `arm-up` while the motion is fastest, hand already open. Make the two drawings meet at the sleeve cuff so the overlap is small ([L2D] crossfade note). |
| 0.25–0.45 s (5 fr) | Settle up | The forearm eases in to vertical, overshoots ~8° and comes back (slow-in, follow-through). |
| 0.45–1.45 s | Wave ×2 | The forearm swings ±18° **on the elbow**, 0.5 s per full side-to-side cycle, eased at each end. The hand trails the forearm by ~0.08 s (2 fr) and adds ±6°. At the extremes it shows `hand-open-tilt` for 2–3 frames. The upper arm holds still. |
| 1.45–1.75 s (7 fr) | Lower | Swap back to `arm-rest` at the fastest point, then the forearm eases down. |
| 1.50–2.00 s | Follow-through | As the arm drops, the curls get a burst of extra sway (up to 1.6× the normal sway, peaking ~1.6 s) that dies out by 2.00 s. Then the arm is at rest, pixel-identical to the original; the curls are back to their usual sway. |

6. **Idle, later:** a breathing warp on chest and sleeves (period ~3.2 s, ≤1.5 px, pinned at neck and waist); blinks on the Cubism timing with half-eye frames; curls react to gestures.

## Inputs for the animator-agent brief

**Owns:** everything that moves Bumbleina: `app/src/bumbleina.rs`, the `tools/art/` split and paint scripts, `design/bumbleina-rig.md`, the art in `app/art/bumbleina/`.

**Rules**
- Animate parts and never the whole figure. No translate, scale or rotate on the body texture or the whole rig.
- At rest the rig must be pixel-identical to `body-<outfit>.orig.png`.
- Big pose changes get new drawings. Mesh bends stay small: about ≤25° per bone from the drawn pose.
- Gestures bend at the right joint: waves at the elbow, hand lag at the wrist. Hands come from drawn variants (closed/open/tilted), never from warping.
- Every gesture is a timing table in code (beat, start, end, easing) taken from the 12 principles: anticipation, follow-through, slow in/out, arcs, secondary action. Cite the beat names in comments.
- Art: local ComfyUI only, Animagine XL 4.0 + `bumbleina-v2` LoRA, BiRefNet. Inpaint in place so pixels outside the mask stay identical. Cute, not sexy. Boyish outfits must not read girly. The owner picks from 16+ seeds.
- Read `design/ui/README.md` before touching a screen. Hand back with the last line of `bros check`.

**Tools**
- macroquad 0.4.16 `draw_mesh` (u16 indices, 10k vertex batch) and an in-house 2-bone skinning helper next to `draw_curl`.
- ComfyUI: `rig.py paint`, plus crop-and-stitch and union ControlNet (AnimeLineart/depth). Lineart mode tried once in #228; depth mode still untested (draft PR #228, `tools/art/wave_art.py` (its own crop-and-stitch code; xinsir controlnet-union-sdxl promax installed on the desktop)); the models may need installing elsewhere. The GPL-3.0 ComfyUI-Inpaint-CropAndStitch pack is a tool only, never shipped. `rig.py alpha` for cut-outs.
- Preview: `SIGILS_BEE`, `SIGILS_SHOT`, `SIGILS_BANK=50`, run on the hidden Hyprland workspace. SIGILS_BANK runs are silent (#273); never call pactl.

**Acceptance checks**
1. Unit tests: at t=0 and after the gesture, every arm vertex is at its rest position. The timing table is monotonic. Elbow-weight vertices bend without inverted triangles (signed area > 0).
2. A **contact sheet** of the gesture, 12 frames at even times rendered into one PNG, attached to the PR for the owner. It must show the open hand during the wave and the forearm turning at the elbow.
3. Zoomed 3× crops at the elbow, the sleeve cuff and the swap frames: no seams, gaps or ghosts.
4. No whole-figure motion: the body draws at the same position on every frame (assert in a test).
5. A short GIF or video of the full gesture at real speed, plus the PR's "What to eyeball" list. The owner's eye is the final check.
