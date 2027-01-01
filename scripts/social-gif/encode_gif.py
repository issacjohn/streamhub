# -*- coding: utf-8 -*-
"""Encode stage frames into the social GIF with adaptive palettes and delta frames.
Usage: python encode_gif.py <frames_dir> <out.gif> [fps_step_ms]
"""
import glob, hashlib, os, sys
from PIL import Image


def main():
    frames_dir, out = sys.argv[1], sys.argv[2]
    step_ms = int(sys.argv[3]) if len(sys.argv) > 3 else 70
    files = sorted(glob.glob(os.path.join(frames_dir, "frame-*.png")))
    if not files:
        raise SystemExit("no frames in " + frames_dir)
    frames = []
    durations = []
    prev_hash = None
    merged = 0
    for f in files:
        im = Image.open(f).convert("RGB")
        q = im.quantize(colors=224, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
        hsh = hashlib.md5(im.tobytes()).hexdigest()
        if hsh == prev_hash:
            durations[-1] += step_ms
            merged += 1
            continue
        prev_hash = hsh
        frames.append(q)
        durations.append(step_ms)
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=durations, loop=0, optimize=True, disposal=1)
    size = os.path.getsize(out)
    print("GIF: %s | %d frames (+%d merged) | %.2f s | %.2f MB" % (out, len(frames), merged, sum(durations) / 1000.0, size / 1048576.0))


if __name__ == "__main__":
    main()
