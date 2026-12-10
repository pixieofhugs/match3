"""Queue SDXL txt2img jobs on a local ComfyUI and print the saved file names.
Usage: python comfy_gen.py jobs.json   (runs on the desktop; ComfyUI at 127.0.0.1:8188)
jobs.json: [{"name","prompt","neg","w","h","seed","n"}]"""
import json, sys, time, urllib.request

API = "http://127.0.0.1:8188"

def post(path, body):
    req = urllib.request.Request(API + path, json.dumps(body).encode(), {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(req))

def workflow(j):
    model, clip = ["4", 0], ["4", 1]
    wf = {
        "4": {"class_type": "CheckpointLoaderSimple", "inputs": {"ckpt_name": "animagine-xl-4.0-opt.safetensors"}},
    }
    if j.get("lora"):  # optional: {"lora": "bumbleina.safetensors", "lora_strength": 0.8}
        s = j.get("lora_strength", 0.8)
        wf["10"] = {"class_type": "LoraLoader", "inputs": {"lora_name": j["lora"], "strength_model": s,
                    "strength_clip": s, "model": model, "clip": clip}}
        model, clip = ["10", 0], ["10", 1]
    if j.get("init"):  # img2img: {"init": "<file in ComfyUI/input>", "denoise": 0.6}
        latent = {"class_type": "RepeatLatentBatch", "inputs": {"amount": j.get("n", 4), "samples": ["12", 0]}}
        wf["11"] = {"class_type": "LoadImage", "inputs": {"image": j["init"]}}
        wf["12"] = {"class_type": "VAEEncode", "inputs": {"pixels": ["11", 0], "vae": ["4", 2]}}
        if j.get("mask"):  # inpaint: only white areas of this ComfyUI/input image get redrawn
            wf["13"] = {"class_type": "LoadImageMask", "inputs": {"image": j["mask"], "channel": "red"}}
            wf["14"] = {"class_type": "SetLatentNoiseMask", "inputs": {"samples": ["12", 0], "mask": ["13", 0]}}
            latent["inputs"]["samples"] = ["14", 0]
    else:
        latent = {"class_type": "EmptyLatentImage", "inputs": {"width": j["w"], "height": j["h"], "batch_size": j.get("n", 4)}}
    return wf | {
        "5": latent,
        "6": {"class_type": "CLIPTextEncode", "inputs": {"text": j["prompt"], "clip": clip}},
        "7": {"class_type": "CLIPTextEncode", "inputs": {"text": j["neg"], "clip": clip}},
        "3": {"class_type": "KSampler", "inputs": {"seed": j.get("seed", 1), "steps": 28, "cfg": 5.0,
              "sampler_name": "euler_ancestral", "scheduler": "normal", "denoise": j.get("denoise", 1.0),
              "model": model, "positive": ["6", 0], "negative": ["7", 0], "latent_image": ["5", 0]}},
        "8": {"class_type": "VAEDecode", "inputs": {"samples": ["3", 0], "vae": ["4", 2]}},
        "9": {"class_type": "SaveImage", "inputs": {"filename_prefix": j["name"], "images": ["8", 0]}},
    }

def run(wf):
    """Queue an API-format workflow, wait for it, return the saved image file names."""
    pid = post("/prompt", {"prompt": wf})["prompt_id"]
    while True:
        h = json.load(urllib.request.urlopen(f"{API}/history/{pid}"))
        if pid in h:
            break
        time.sleep(1)
    st = h[pid].get("status", {})
    assert st.get("status_str") == "success", st
    return [i["filename"] for o in h[pid]["outputs"].values() for i in o.get("images", [])]

if __name__ == "__main__":
    for j in json.load(open(sys.argv[1])):
        t0 = time.time()
        files = run(workflow(j))
        print(f"{j['name']}: {len(files)} images in {time.time() - t0:.0f}s -> {files}", flush=True)
