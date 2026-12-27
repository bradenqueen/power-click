#!/usr/bin/env python3
"""Draw the app icon (the in-game logo: gold bolt on electric blue). Needs Pillow.

Usage: python3 scripts/make_icon.py mobile/ios/PowerTycoon/Assets.xcassets/AppIcon.appiconset/AppIcon.png
iOS wants one opaque 1024 px square and rounds the corners itself. Android draws the same
bolt from res/drawable/ic_launcher_foreground.xml, so keep BOLT in step with it.
"""
import sys

from PIL import Image, ImageDraw, ImageFilter

SIZE, AA = 1024, 4
TOP, BOTTOM = (0x3D, 0xA9, 0xFF), (0x12, 0x4B, 0xA8)
BOLT = [(58, 24), (32, 56), (48, 56), (42, 80), (72, 46), (55, 46)]


def bolt(n, dx=0, dy=0):
    # Centre the bolt and let it fill about two thirds of the height.
    k = n * 0.66 / 56
    return [((x - 52) * k + n / 2 + dx * n, (y - 52) * k + n / 2 + dy * n) for x, y in BOLT]


def mask(n, **kw):
    big = Image.new("L", (n * AA, n * AA))
    ImageDraw.Draw(big).polygon(bolt(n * AA, **kw), fill=255)
    return big.resize((n, n), Image.LANCZOS)


def gradient(n, a, b):
    col = Image.new("RGB", (1, n))
    for y in range(n):
        t = y / (n - 1)
        col.putpixel((0, y), tuple(round(p + (q - p) * t) for p, q in zip(a, b)))
    return col.resize((n, n))


icon = gradient(SIZE, TOP, BOTTOM)
shadow = mask(SIZE, dx=0.02, dy=0.03).filter(ImageFilter.GaussianBlur(14)).point(lambda v: v * 0.55)
icon.paste((6, 20, 56), mask=shadow)
icon.paste(gradient(SIZE, (0xFF, 0xDF, 0x7A), (0xFF, 0xA8, 0x1F)), mask=mask(SIZE))
icon.save(sys.argv[1], optimize=True)
