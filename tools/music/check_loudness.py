"""Check game music with FFmpeg: python3 tools/music/check_loudness.py [track.ogg ...]."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import sys


AUDIO = Path(__file__).resolve().parents[2] / "app" / "audio"
TARGET_LUFS = -18
MAX_DBTP = -1


def measure(track):
    result = subprocess.run(
        ["ffmpeg", "-hide_banner", "-nostats", "-nostdin", "-i", str(track),
         "-af", "loudnorm=print_format=json", "-f", "null", "-"],
        capture_output=True, text=True, check=True,
    )
    # FFmpeg prints one loudnorm JSON report to stderr at the end of the stream.
    start = result.stderr.rindex("\n{") + 1
    report, _ = json.JSONDecoder().raw_decode(result.stderr[start:])
    return float(report["input_i"]), float(report["input_tp"])


def main():
    tracks = [Path(arg) for arg in sys.argv[1:]] or sorted(AUDIO.glob("music-*.ogg"))
    if not tracks:
        sys.exit(f"No game music found in {AUDIO}")
    failed = False
    print(f"{'Track':32}    LUFS    dBTP")
    with ThreadPoolExecutor(max_workers=3) as pool:
        for track, (lufs, peak) in zip(tracks, pool.map(measure, tracks)):
            passed = abs(lufs - TARGET_LUFS) <= 1 and peak <= MAX_DBTP
            print(f"{track.name:32} {lufs:7.2f} {peak:7.2f}" + ("" if passed else "  FAIL"), flush=True)
            failed |= not passed
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
