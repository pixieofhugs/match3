"""Re-arrange an existing track: partial denoise from its audio under a new prompt, without the LM re-composing.
Keeps the source's progression and timing, lets the prompt change instruments and build.
Usage: python rearrange.py jobs.json src.flac out_name 0.5,0.6,0.7   (src must sit in ComfyUI/input)"""
import json, sys
from music_gen import workflow, run
job = json.load(open(sys.argv[1]))[0]
for d in map(float, sys.argv[4].split(",")):
    wf = workflow({**job, "name": f"{sys.argv[3]}_d{int(d * 100)}"})
    wf["5"]["inputs"]["generate_audio_codes"] = False   # no new composition: the source audio carries it
    wf["11"] = {"class_type": "LoadAudio", "inputs": {"audio": sys.argv[2]}}
    wf["7"] = {"class_type": "VAEEncodeAudio", "inputs": {"audio": ["11", 0], "vae": ["4", 0]}}
    wf["8"]["inputs"]["denoise"] = d
    print(sys.argv[3], d, run(wf), flush=True)
