#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Coral arc-gauge hero mirroring the web UI: semicircle showing the day's
completion (54.5% in the demo), stat cards and routine rows.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
CORAL = "#ff7a66"
PEACH = "#ffb26b"


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=1.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (28, 13, 16))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        r = int(28 + 14 * y / H); g = int(13 + 6 * y / H); b = int(16 + 12 * y / H)
        d.line([(0, y), (W, y)], fill=(r, g, b))
    d.ellipse([-200, -240, 440, 300], fill=hx(CORAL) + (52,))
    d.ellipse([840, 440, 1380, 920], fill=hx(PEACH) + (42,))
    # top bar pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1155 · Kids Companion", font=font(26, True), fill=(255, 241, 236))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(CORAL) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(61, 15, 8) if i == 0 else (255, 217, 207))
    d.text((52, 118), "Luna · 48 months · today's routine", font=font(30, True), fill=(255, 241, 236))
    # hero panel with arc gauge
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255, 255, 255, 16), outline=(255, 255, 255, 50), width=2)
    pct = 54.5 * (0.25 + 0.75 * t)
    box = [130, 250, 618, 738]  # semicircle arc, center (374, 494), r=244
    d.arc(box, start=180, end=360, fill=(255, 255, 255, 40), width=44)
    # gradient-ish foreground: segments coral -> peach
    steps = 60
    for i in range(steps):
        a0 = 180 + (pct / 100 * 180) * i / steps
        a1 = 180 + (pct / 100 * 180) * (i + 1) / steps + 1.5
        f = i / steps
        col = tuple(int(hx(CORAL)[k] + (hx(PEACH)[k] - hx(CORAL)[k]) * f) for k in range(3))
        d.arc(box, start=a0, end=a1, fill=col, width=44)
    # sun at arc center
    cx, cy = 374, 494
    d.ellipse([cx - 34, cy - 66, cx + 34, cy + 2], fill=hx(PEACH))
    for ang in (200, 245, 290, 335):
        rad = math.radians(ang)
        d.line([(cx + 48 * math.cos(rad), cy - 32 + 48 * math.sin(rad)),
                (cx + 68 * math.cos(rad), cy - 32 + 68 * math.sin(rad))],
               fill=hx(CORAL), width=7)
    label = f"{pct:.1f}%"
    d.text((cx, cy + 28), label, font=font(64, True), fill=(255, 255, 255), anchor="ma")
    d.text((cx, cy + 108), "of the day done · 6/11 tasks", font=font(24, True),
           fill=(243, 198, 184), anchor="ma")
    # side cards
    cards = [("PUNCTUALITY (±30 MIN)", "83.3%"), ("SLEEP DONE", "90 min"),
             ("MEALS DONE", "60 min"), ("NEXT UP", "Reading 16:00")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
        d.text((762, y + 18), lab, font=font(19, True), fill=hx(PEACH))
        d.text((762, y + 48), val, font=font(38, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
