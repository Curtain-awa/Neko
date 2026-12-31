#!/usr/bin/env python3
r"""Send an image to Neko via the KGP side channel (\\.\pipe\neko-kitty).

ConPTY strips APC sequences on Windows, so Neko accepts Kitty Graphics Protocol
payloads through a named pipe instead. Requires Pillow to read images.

Usage: python neko-kitty.py <image.png> [--cols N] [--rows N]
"""
import argparse, base64, os, sys

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("image")
    ap.add_argument("--cols", type=int, default=0)
    ap.add_argument("--rows", type=int, default=0)
    ap.add_argument("--pipe", default=r"\\.\pipe\neko-kitty")
    args = ap.parse_args()
    data = open(args.image, "rb").read()
    if data.startswith(b"\x89PNG\r\n\x1a\n"):
        # PNG passthrough (KGP f=100, decoded by Neko; Pillow is optional).
        w = h = 0
        try:
            from PIL import Image
            with Image.open(args.image) as im:
                w, h = im.size
        except Exception:
            pass
        ctrl = f"a=T,f=100,s={w},v={h}"
        raw = data
    else:
        try:
            from PIL import Image
        except Exception:
            print("非 PNG 需要 Pillow: pip install pillow", file=sys.stderr)
            return 1
        im = Image.open(args.image).convert("RGBA")
        w, h = im.size
        raw = im.tobytes()
        ctrl = f"a=T,f=32,s={w},v={h}"
    if args.cols > 0:
        ctrl += f",c={args.cols}"
    if args.rows > 0:
        ctrl += f",r={args.rows}"
    payload = f"G{ctrl};{base64.b64encode(raw).decode('ascii')}".encode("ascii")
    with open(args.pipe, "wb") as f:
        f.write(payload)
    print(f"sent {w}x{h} image to {args.pipe}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
