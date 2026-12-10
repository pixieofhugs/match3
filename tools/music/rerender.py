"""Keep one take's composition (text/LM seed) and re-render it with other sampler seeds.
Usage: python rerender.py jobs.json idx out_name seed1,seed2,..."""
import json, sys
from music_gen import workflow, run
job = json.load(open(sys.argv[1]))[int(sys.argv[2])]
for s in map(int, sys.argv[4].split(",")):
    wf = workflow({**job, "name": f"{sys.argv[3]}_r{s}"})
    wf["8"]["inputs"]["seed"] = s  # node 5 keeps job["seed"]: same codes, new render
    print(sys.argv[3], s, run(wf), flush=True)
