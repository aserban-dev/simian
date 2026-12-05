#!/usr/bin/env python3
"""Regenerate the store and launcher PNGs from the SVG sources (story 13.1).

Run from the repository root:

    python3 store/assets/generate.py

Needs `rsvg-convert` (librsvg) on PATH; everything else is the Python standard
library. Each SVG is rendered by rsvg-convert, then flattened onto an opaque
background and re-encoded as 8-bit RGB (PNG colour type 2), so no output has an
alpha channel (the App Store rejects an icon with alpha, Play a feature graphic
with alpha).
"""

import json
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ASSETS = Path(__file__).resolve().parent
REPO = ASSETS.parent.parent
SRC = ASSETS / "src"
ICON_SVG = SRC / "icon.svg"
FEATURE_SVG = SRC / "feature-graphic.svg"

APPICONSET = REPO / "mobile/ios/Runner/Assets.xcassets/AppIcon.appiconset"
ANDROID_RES = REPO / "mobile/android/app/src/main/res"
ANDROID_LEGACY = {
    "mipmap-mdpi": 48,
    "mipmap-hdpi": 72,
    "mipmap-xhdpi": 96,
    "mipmap-xxhdpi": 144,
    "mipmap-xxxhdpi": 192,
}

BANANA = (0xF5, 0xC4, 0x3A)
CREAM = (0xFF, 0xF8, 0xEE)

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


# --- PNG (stdlib only) ---------------------------------------------------------


def read_chunks(data):
    """Yield (type, body) for every chunk of a PNG."""
    if data[:8] != PNG_SIGNATURE:
        raise ValueError("not a PNG")
    pos = 8
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        kind = data[pos + 4 : pos + 8]
        yield kind, data[pos + 8 : pos + 8 + length]
        pos += 12 + length


def _paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def decode_rgba(data):
    """Decode an 8-bit RGB or RGBA, non-interlaced PNG to (w, h, rows of RGBA)."""
    ihdr = None
    idat = b""
    for kind, body in read_chunks(data):
        if kind == b"IHDR":
            ihdr = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
    width, height, depth, colour, _, _, interlace = ihdr
    if depth != 8 or colour not in (2, 6) or interlace:
        raise ValueError(f"unsupported PNG: depth {depth}, colour {colour}")
    bpp = 4 if colour == 6 else 3
    stride = width * bpp
    raw = zlib.decompress(idat)
    rows = []
    prev = bytearray(stride)
    pos = 0
    for _ in range(height):
        ftype = raw[pos]
        line = bytearray(raw[pos + 1 : pos + 1 + stride])
        pos += 1 + stride
        for i in range(stride):
            left = line[i - bpp] if i >= bpp else 0
            up = prev[i]
            if ftype == 1:
                line[i] = (line[i] + left) & 0xFF
            elif ftype == 2:
                line[i] = (line[i] + up) & 0xFF
            elif ftype == 3:
                line[i] = (line[i] + ((left + up) >> 1)) & 0xFF
            elif ftype == 4:
                upleft = prev[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + _paeth(left, up, upleft)) & 0xFF
        prev = line
        if bpp == 3:
            rgba = bytearray()
            for i in range(0, stride, 3):
                rgba += line[i : i + 3] + b"\xff"
            line = rgba
        rows.append(bytes(line))
    return width, height, rows


def chunk(kind, body):
    return (
        struct.pack(">I", len(body))
        + kind
        + body
        + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
    )


def encode_rgb(width, height, rows):
    """Encode rows of RGB bytes as a colour-type-2 PNG (filter 0, no alpha)."""
    raw = b"".join(b"\x00" + row for row in rows)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (
        PNG_SIGNATURE
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def flatten(png, background):
    """Composite an RGBA PNG over an opaque colour; return an RGB PNG."""
    width, height, rows = decode_rgba(png)
    out = []
    for row in rows:
        rgb = bytearray()
        for i in range(0, len(row), 4):
            alpha = row[i + 3]
            for c in range(3):
                rgb.append((row[i + c] * alpha + background[c] * (255 - alpha) + 127) // 255)
        out.append(bytes(rgb))
    return encode_rgb(width, height, out)


# --- rendering -----------------------------------------------------------------


def render(svg, width, height, background):
    png = subprocess.run(
        ["rsvg-convert", "-w", str(width), "-h", str(height), str(svg)],
        check=True,
        capture_output=True,
    ).stdout
    return flatten(png, background)


def appicon_targets():
    """(path, px) for every entry of the iOS AppIcon Contents.json."""
    contents = json.loads((APPICONSET / "Contents.json").read_text())
    targets = []
    for image in contents["images"]:
        points = float(image["size"].split("x")[0])
        scale = int(image["scale"].rstrip("x"))
        targets.append((APPICONSET / image["filename"], round(points * scale)))
    return targets


def targets():
    """Every output as (path, svg, width, height, background)."""
    out = [(path, ICON_SVG, px, px, BANANA) for path, px in appicon_targets()]
    out += [
        (ANDROID_RES / folder / "ic_launcher.png", ICON_SVG, px, px, BANANA)
        for folder, px in ANDROID_LEGACY.items()
    ]
    out += [
        (ASSETS / "ios-icon-1024.png", ICON_SVG, 1024, 1024, BANANA),
        (ASSETS / "play-icon-512.png", ICON_SVG, 512, 512, BANANA),
        (ASSETS / "feature-graphic-1024x500.png", FEATURE_SVG, 1024, 500, CREAM),
    ]
    return out


def main():
    cache = {}
    for path, svg, width, height, background in targets():
        key = (svg, width, height)
        if key not in cache:
            cache[key] = render(svg, width, height, background)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(cache[key])
        print(f"{path.relative_to(REPO)} {width}x{height}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
