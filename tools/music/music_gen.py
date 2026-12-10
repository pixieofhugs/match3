"""Queue ACE-Step 1.5 XL music jobs on the desktop's ComfyUI and print the saved file names.
Usage: python music_gen.py jobs.json   (runs on the desktop; ComfyUI at 127.0.0.1:8188)
jobs.json: [{"name","tags","lyrics","seconds","bpm","key","seed","fast"}]
lyrics "[Instrumental]" gives no vocals. "fast": true uses XL-turbo (8 steps) for drafts.
Output lands in ComfyUI/output/music/. ACE-Step 1.5 is MIT: fine for a sold game."""
import json, sys, time, urllib.request

API = "http://127.0.0.1:8188"

def post(path, body):
    req = urllib.request.Request(API + path, json.dumps(body).encode(), {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(req))

def workflow(j):
    fast, secs, seed = j.get("fast", False), j.get("seconds", 90), j.get("seed", 1)
    unet = "acestep_v1.5_xl_turbo_bf16.safetensors" if fast else "acestep_v1.5_xl_sft_bf16.safetensors"
    return {
        "1": {"class_type": "UNETLoader", "inputs": {"unet_name": unet, "weight_dtype": "default"}},
        "2": {"class_type": "ModelSamplingAuraFlow", "inputs": {"shift": 3, "model": ["1", 0]}},
        "3": {"class_type": "DualCLIPLoader", "inputs": {"clip_name1": "qwen_0.6b_ace15.safetensors",
              "clip_name2": "qwen_4b_ace15.safetensors", "type": "ace", "device": "default"}},
        "4": {"class_type": "VAELoader", "inputs": {"vae_name": "ace_1.5_vae.safetensors"}},
        "5": {"class_type": "TextEncodeAceStepAudio1.5", "inputs": {"clip": ["3", 0], "tags": j["tags"],
              "lyrics": j.get("lyrics", "[Instrumental]"), "seed": seed, "bpm": j.get("bpm", 120),
              "duration": secs, "timesignature": "4", "language": "en", "keyscale": j.get("key", "C major"),
              "generate_audio_codes": True, "cfg_scale": 2.0, "temperature": 0.85, "top_p": 0.9,
              "top_k": 0, "min_p": 0.0}},
        "6": {"class_type": "ConditioningZeroOut", "inputs": {"conditioning": ["5", 0]}},
        "7": {"class_type": "EmptyAceStep1.5LatentAudio", "inputs": {"seconds": secs, "batch_size": 1}},
        "8": {"class_type": "KSampler", "inputs": {"seed": seed, "steps": 8 if fast else 50,
              "cfg": 1.0 if fast else 7.0, "sampler_name": "euler", "scheduler": "simple", "denoise": 1.0,
              "model": ["2", 0], "positive": ["5", 0], "negative": ["6", 0], "latent_image": ["7", 0]}},
        "9": {"class_type": "VAEDecodeAudio", "inputs": {"samples": ["8", 0], "vae": ["4", 0]}},
        "10": {"class_type": "SaveAudioAdvanced", "inputs": {"audio": ["9", 0],
               "filename_prefix": f"music/{j['name']}", "format": "flac"}},
    }

def run(wf):
    """Queue an API-format workflow, wait for it, return the saved audio file names."""
    pid = post("/prompt", {"prompt": wf})["prompt_id"]
    while True:
        h = json.load(urllib.request.urlopen(f"{API}/history/{pid}"))
        if pid in h:
            break
        time.sleep(2)
    st = h[pid].get("status", {})
    assert st.get("status_str") == "success", st
    return [a["filename"] for o in h[pid]["outputs"].values() for a in o.get("audio", [])]

if __name__ == "__main__":
    for j in json.load(open(sys.argv[1])):
        t0 = time.time()
        files = run(workflow(j))
        print(f"{j['name']}: {files} in {time.time() - t0:.0f}s", flush=True)
