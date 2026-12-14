"""Loop-seam check for app/audio/music-*.ogg (#355). Exit 1 if any track fails.
Usage: python seam.py [file.ogg ...]   (default: every app/audio/music-*.ogg; needs ffmpeg, numpy)
A track fails when its quiet tail or head runs over 0.25 s (125 ms windows 12 dB under the median), or when
its first or last 250 ms sits more than 3 dB from the other end or from the body (median of 250 ms windows),
and music-focus (a level timer backdrop) also fails if any 500 ms window sits more than 6 dB under its median."""
import glob, os, subprocess, sys
import numpy as np

SR = 44100

def load(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", "1", "-ar", str(SR), "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32)

def levels(x, win_s):
    """dB RMS per non-overlapping window."""
    n = int(win_s * SR)
    w = x[: len(x) // n * n].reshape(-1, n)
    return 20 * np.log10(np.sqrt((w ** 2).mean(1)) + 1e-9)

def measure(x, dip=6):
    """(quiet head s, quiet tail s, first 250 ms dB vs body, last 250 ms dB vs body, 500 ms windows under median-6) for a mono signal."""
    db = levels(x, 0.125)
    q = db < np.median(db) - 12
    head = 0 if not q[0] else (len(q) if q.all() else int(np.argmin(q)))
    tail = 0 if not q[-1] else (len(q) if q.all() else int(np.argmin(q[::-1])))
    body = np.median(levels(x, 0.25))
    return head * .125, tail * .125, levels(x[: SR // 4], 0.25)[0] - body, levels(x[-(SR // 4):], 0.25)[0] - body, int((levels(x, 0.5) < np.median(levels(x, 0.5)) - dip).sum())

def check(path):
    flat = "focus" in os.path.basename(path)
    x = load(path)
    head, tail, first, last, dips = measure(x)
    errs = []
    if tail > 0.25: errs.append(f"quiet tail {tail:.2f}s")
    if head > 0.25: errs.append(f"quiet head {head:.2f}s")
    if abs(first - last) > 3: errs.append(f"ends differ {abs(first - last):.1f}dB")
    if abs(first) > 3: errs.append(f"head {first:+.1f}dB from body")
    if flat and dips: errs.append(f"{dips} windows under median-6dB")
    if abs(last) > 3: errs.append(f"tail {last:+.1f}dB from body")
    print(f"{'FAIL' if errs else 'ok  '} {os.path.basename(path):18s} {len(x) / SR:6.2f}s  quiet head {head:.3f}s "
          f"tail {tail:.3f}s  first {first:+.1f} last {last:+.1f} dB vs body" + ("  " + "; ".join(errs) if errs else ""))
    return not errs

if __name__ == "__main__":
    files = sys.argv[1:] or sorted(glob.glob(os.path.join(os.path.dirname(__file__), "../../app/audio/music-*.ogg")))
    sys.exit(0 if all([check(f) for f in files]) else 1)
