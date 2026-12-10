"""Bumbleina rig art on the desktop's ComfyUI (run there, next to comfy_gen.py):
  python rig.py alpha  <image> <prefix>                      background-removal mask (white = her)
  python rig.py paint  <image> <mask> <prefix> <tags> [n]    inpaint the mask's white area, n seeds
Image and mask names are files in ComfyUI/input. Pixels outside the mask stay identical,
which is what keeps every layer and outfit aligned to the same body. See design/bumbleina-rig.md."""
import sys
from comfy_gen import run

BASE = ("bumbleina, 1girl, solo, light purple hair, full body, standing, front view, looking at viewer, "
        "masterpiece, high score, great score, absurdres")
NEG = ("lowres, bad anatomy, bad hands, text, error, worst quality, low quality, low score, bad score, average score, "
       "signature, watermark, blurry, white hair, makeup, breasts, cleavage, curvy, sexy")

def alpha(image, prefix):
    return run({
        "2": {"class_type": "LoadImage", "inputs": {"image": image}},
        "20": {"class_type": "LoadBackgroundRemovalModel", "inputs": {"bg_removal_name": "birefnet.safetensors"}},
        "21": {"class_type": "RemoveBackground", "inputs": {"bg_removal_model": ["20", 0], "image": ["2", 0], "resolution": 1024}},
        "22": {"class_type": "MaskToImage", "inputs": {"mask": ["21", 0]}},
        "23": {"class_type": "SaveImage", "inputs": {"filename_prefix": prefix, "images": ["22", 0]}},
    })

def paint(image, mask, prefix, tags, seed, neg=""):
    return run({
        "1": {"class_type": "CheckpointLoaderSimple", "inputs": {"ckpt_name": "animagine-xl-4.0-opt.safetensors"}},
        "10": {"class_type": "LoraLoader", "inputs": {"lora_name": "bumbleina-v2.safetensors", "strength_model": 0.8,
               "strength_clip": 0.8, "model": ["1", 0], "clip": ["1", 1]}},
        "2": {"class_type": "LoadImage", "inputs": {"image": image}},
        "3": {"class_type": "LoadImageMask", "inputs": {"image": mask, "channel": "red"}},
        "6": {"class_type": "CLIPTextEncode", "inputs": {"text": f"{BASE}, {tags}", "clip": ["10", 1]}},
        "7": {"class_type": "CLIPTextEncode", "inputs": {"text": f"{NEG}, {neg}" if neg else NEG, "clip": ["10", 1]}},
        "8": {"class_type": "InpaintModelConditioning", "inputs": {"positive": ["6", 0], "negative": ["7", 0],
              "vae": ["1", 2], "pixels": ["2", 0], "mask": ["3", 0], "noise_mask": True}},
        "9": {"class_type": "KSampler", "inputs": {"seed": seed, "steps": 28, "cfg": 5.0, "sampler_name": "euler_ancestral",
              "scheduler": "normal", "denoise": 1.0 if "outfit" in prefix else 0.9, "model": ["10", 0],
              "positive": ["8", 0], "negative": ["8", 1], "latent_image": ["8", 2]}},
        "11": {"class_type": "VAEDecode", "inputs": {"samples": ["9", 0], "vae": ["1", 2]}},
        "12": {"class_type": "ImageCompositeMasked", "inputs": {"destination": ["2", 0], "source": ["11", 0],
               "x": 0, "y": 0, "resize_source": False, "mask": ["3", 0]}},
        "13": {"class_type": "SaveImage", "inputs": {"filename_prefix": prefix, "images": ["12", 0]}},
    })

if __name__ == "__main__":
    cmd, *a = sys.argv[1:]
    if cmd == "alpha":
        print(alpha(*a))
    else:
        image, mask, prefix, tags, *rest = a
        neg = "dress, skirt, frills, petticoat" if "prince" in prefix else "dress, skirt"
        for s in range(int(rest[0]) if rest else 4):
            print(paint(image, mask, f"{prefix}{s}", tags, 900 + s, neg), flush=True)
