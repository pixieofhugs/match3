"""Queue Stable Audio sound-effect jobs on the desktop's ComfyUI and print the saved file names.
Usage: python sfx_gen.py jobs.json   (runs on the desktop next to music_gen.py)
jobs.json: [{"name","prompt","seconds","seed","n","model"}]
model "sa3" (default) = Stable Audio 3 small SFX, "open" = Stable Audio Open 1.0. n = variations.
Output lands in ComfyUI/output/sfx/. Stability Community License: free under $1M/yr revenue."""
import json, sys, time
from music_gen import run

def workflow(j):
    sa3 = j.get("model", "sa3") == "sa3"
    secs, seed = j.get("seconds", 2), j.get("seed", 1)
    ckpt, te = (("stable_audio_3_small_sfx.safetensors", "t5gemma_b_b_ul2.safetensors") if sa3
                else ("stable-audio-open-1.0.safetensors", "t5-base.safetensors"))
    steps, cfg, sampler, sched = (8, 1.0, "lcm", "simple") if sa3 else (50, 5.0, "dpmpp_3m_sde_gpu", "exponential")
    return {
        "1": {"class_type": "CheckpointLoaderSimple", "inputs": {"ckpt_name": ckpt}},
        "2": {"class_type": "CLIPLoader", "inputs": {"clip_name": te, "type": "stable_audio", "device": "default"}},
        "3": {"class_type": "CLIPTextEncode", "inputs": {"text": j["prompt"], "clip": ["2", 0]}},
        "4": {"class_type": "CLIPTextEncode", "inputs": {"text": j.get("neg", ""), "clip": ["2", 0]}},
        "5": {"class_type": "EmptyLatentAudio", "inputs": {"seconds": secs, "batch_size": j.get("n", 4)}},
        "6": {"class_type": "KSampler", "inputs": {"seed": seed, "steps": steps, "cfg": cfg, "sampler_name": sampler,
              "scheduler": sched, "denoise": 1.0, "model": ["1", 0], "positive": ["3", 0],
              "negative": ["4", 0], "latent_image": ["5", 0]}},
        "7": {"class_type": "VAEDecodeAudio", "inputs": {"samples": ["6", 0], "vae": ["1", 2]}},
        "8": {"class_type": "SaveAudioAdvanced", "inputs": {"audio": ["7", 0],
              "filename_prefix": f"sfx/{j['name']}", "format": "flac"}},
    }

if __name__ == "__main__":
    for j in json.load(open(sys.argv[1])):
        t0 = time.time()
        files = run(workflow(j))
        print(f"{j['name']}: {files} in {time.time() - t0:.0f}s", flush=True)
