"""Builds the Scorch icon files from pre-scaled crops of the logo artwork.

Input: <dir>/<size>.bgra (straight BGRA, square) for each size, cropped to
the rounded square of the artwork. The corners outside the rounded square
are made transparent here.

Writes assets/scorch.ico, assets/scorch_64.rgba (window icon) and
assets/scorch_logo.rgba (128 px, in-app logo). Run from the project root:
    python installer/make_icon.py <dir>
"""
import math, struct, sys, zlib

SIZES = [16, 24, 32, 48, 64, 128, 256]
RADIUS = 0.235  # corner radius as a fraction of the side
SS = 4


def mask(n, x, y):
    """Coverage of pixel (x, y) by the rounded square, supersampled."""
    r = RADIUS * n
    hit = 0
    for sj in range(SS):
        for si in range(SS):
            px = x + (si + 0.5) / SS
            py = y + (sj + 0.5) / SS
            qx = max(abs(px - n / 2) - (n / 2 - 0.5 - r), 0.0)
            qy = max(abs(py - n / 2) - (n / 2 - 0.5 - r), 0.0)
            hit += math.hypot(qx, qy) <= r
    return hit / (SS * SS)


def rgba(n, src):
    data = open(f"{src}/{n}.bgra", "rb").read()
    out = bytearray(n * n * 4)
    for y in range(n):
        for x in range(n):
            i = (y * n + x) * 4
            b, g, r, a = data[i : i + 4]
            out[i : i + 4] = bytes([r, g, b, round(a * mask(n, x, y))])
    return bytes(out)


def png(n, pixels):
    raw = b"".join(b"\x00" + pixels[y * n * 4 : (y + 1) * n * 4] for y in range(n))
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", n, n, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


src = sys.argv[1]
images = {n: rgba(n, src) for n in SIZES}
pngs = [png(n, images[n]) for n in SIZES]
offset = 6 + 16 * len(SIZES)
entries = b""
for n, data in zip(SIZES, pngs):
    entries += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
    offset += len(data)
open("assets/scorch.ico", "wb").write(struct.pack("<HHH", 0, 1, len(SIZES)) + entries + b"".join(pngs))
open("assets/scorch_64.rgba", "wb").write(images[64])
open("assets/scorch_logo.rgba", "wb").write(images[128])
open(f"{src}/preview.png", "wb").write(pngs[-1])
print("ok")
