"""Kleiner Schwimmer: draws the sheet of faces the app plays at 60 pictures a second.

Reads badges/schwimmer.png (never changed) and writes
  schwimmer-body.png  the same badge without eyes and mouth
  schwimmer-face.png  160 faces, 16 in a row, 104x48 each, placed at 44,92 on the badge
Face 0 is the original one, 1-20 a blink, 21-159 the happy look with the tongue.

py scripts/badges/schwimmer.py [preview.webp]
"""
import math, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

DIR = Path(__file__).parents[2] / "crates/subnet-native/ui/badges"
X, Y, W, H = 44, 92, 104, 48
S = 8  # drawn this much bigger, then shrunk
INK = (20, 10, 40, 255)
EYES = [(61.0, 108.0), (131.4, 108.0)]
MOUTH = (96.2, 118.5)

src = Image.open(DIR / "schwimmer.png").convert("RGBA")


def zone(parts, grow=0.0):
    """A soft mask over the given ellipses (cx, cy, rx, ry)."""
    m = Image.new("L", (192 * 4, 192 * 4), 0)
    d = ImageDraw.Draw(m)
    for cx, cy, rx, ry in parts:
        d.ellipse([(cx - rx - grow) * 4, (cy - ry - grow) * 4, (cx + rx + grow) * 4, (cy + ry + grow) * 4], fill=255)
    return m.resize((192, 192), Image.LANCZOS)


eye_zone = [(x, y, 13.6, 13.0) for x, y in EYES]
mouth_zone = [(MOUTH[0], MOUTH[1] + 0.3, 15.0, 5.6)]


def body():
    """Fills eyes and mouth with the skin around them."""
    a = np.asarray(src).astype(float)
    hole = np.asarray(zone(eye_zone + mouth_zone)) > 8
    rgb = a[..., :3].copy()
    rgb[hole] = rgb[~hole & (a[..., 3] > 250)].mean(0)
    for _ in range(3000):
        mean = (np.roll(rgb, 1, 0) + np.roll(rgb, -1, 0) + np.roll(rgb, 1, 1) + np.roll(rgb, -1, 1)) / 4
        rgb[hole] = mean[hole]
    return Image.fromarray(np.dstack([rgb, a[..., 3]]).round().astype("uint8"), "RGBA")


def ease(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def bump(t, a, b, c, d):
    return ease((t - a) / (b - a)) * (1 - ease((t - c) / (d - c)))


def stroke(d, pts, w):
    pts = [(x * S, y * S) for x, y in pts]
    d.line(pts, fill=INK, width=round(w * S), joint="curve")
    r = w * S / 2
    for x, y in (pts[0], pts[-1]):
        d.ellipse([x - r, y - r, x + r, y + r], fill=INK)


def features(box, ink):
    """The original pixels of eyes or mouth, big, ready to be masked. Of the mouth only the line, so the
    tongue shows around it."""
    a, b = np.asarray(src).astype(float), np.asarray(plain).astype(float)
    alpha = (np.asarray(zone(box)) > 8) * 255.0
    if ink:
        line = np.array(INK[:3], float)
        alpha *= (((b - a)[..., :3] * (b[..., :3] - line)).sum(2) / ((b[..., :3] - line) ** 2).sum(2)).clip(0, 1)
        a = np.full_like(a, 0) + np.array(INK, float)
    a[..., 3] = alpha
    f = Image.fromarray(a.round().astype("uint8"), "RGBA")
    return f.crop((X, Y, X + W, Y + H)).resize((W * S, H * S), Image.NEAREST)


plain = body()
eyes_big = features(eye_zone, False)
mouth_big = features(mouth_zone, True)


def face(blink, joy, tongue, swing):
    out = Image.new("RGBA", (W * S, H * S), (0, 0, 0, 0))
    d = ImageDraw.Draw(out)
    # eyes: a lid comes down (blink) or the cheek pushes up (joy)
    shut = max(blink, joy)
    if shut < 0.97:
        e = eyes_big
        if shut > 0:
            m = Image.new("L", e.size, 255)
            md = ImageDraw.Draw(m)
            for cx, cy in EYES:
                cx, cy = cx - X, cy - Y
                for k in range(-15 * S, 15 * S + 1):
                    u = k / S / 13.0
                    px = cx * S + k
                    if blink:
                        md.line([px, 0, px, (cy - 14 + 19.5 * blink + (1 - u * u) * (7.6 * blink * blink - 5)) * S], fill=0)
                    else:
                        md.line([px, (cy + 14 - 15 * joy - 6.0 * (1 - u * u) * joy) * S, px, H * S], fill=0)
            e = e.copy()
            e.putalpha(Image.composite(e.getchannel("A"), Image.new("L", e.size, 0), m))
        out.alpha_composite(e)
    if shut > 0:
        grow = ease((shut - 0.2) / 0.35)  # no line before the lid reaches the eye
        for cx, cy in EYES:
            cx, cy = cx - X, cy - Y
            pts = []
            for k in range(25):
                u = k / 12 - 1
                # the line hugs the eye while it closes and ends as a small bow
                reach = (12.0 * math.sqrt(max(0.0, 1 - ((-13 + 17 * shut if blink else 13 - 17 * shut) / 14.5) ** 2))) * (1 - shut) + 10.2 * shut
                if blink:
                    y = cy - 14 + 19.5 * blink + (1 - u * u) * (7.6 * blink * blink - 5)
                else:
                    y = cy + 14 - 15 * joy - 6.0 * (1 - u * u) * joy
                pts.append((cx + u * reach, y))
            if grow > 0:
                stroke(d, pts, 2.7 * grow)
    # mouth: opens under the little w, the tongue hangs out and swings
    mx, my = MOUTH[0] - X, MOUTH[1] - Y
    if tongue > 0.01:
        o = tongue
        w, h = 6.6, 8.2 * o
        pts = [(mx - w, my + 0.6)] + [(mx - w * math.cos(a), my + 0.6 + h * math.sin(a)) for a in np.linspace(0, math.pi, 30)]
        pts = [(x * S, y * S) for x, y in pts]
        d.polygon(pts, fill=(122, 22, 92, 255))
        d.line(pts + pts[:2], fill=INK, width=round(1.7 * S), joint="curve")
        # the tongue bends: the tip swings further than the root
        ln = 12.5 * o
        left, right, mid = [], [], []
        for k in range(31):
            v = k / 30
            bend = swing * 5.2 * v ** 1.6
            half = 3.9 * (0.86 + 0.14 * math.sin(v * math.pi)) * (1 if v < 0.62 else math.sqrt(max(0, 1 - ((v - 0.62) / 0.38) ** 2)))
            y = my + 3.2 + ln * v - abs(swing) * 1.1 * v * v
            left.append(((mx + bend - half) * S, y * S))
            right.append(((mx + bend + half) * S, y * S))
            mid.append(((mx + bend) * S, y * S))
        shape = left + right[::-1]
        d.line(shape + shape[:1], fill=INK, width=round(3.0 * S), joint="curve")
        d.polygon(shape, fill=(255, 104, 170, 255))
        # a lighter side like the facets of the badge, and the line down the middle
        d.polygon(left[:27] + [(x - 0.9 * S, y) for x, y in mid[:27]][::-1], fill=(255, 158, 204, 255))
        d.line(mid[2:19], fill=(206, 46, 128, 255), width=round(1.1 * S), joint="curve")
    out.alpha_composite(mouth_big)
    # shrink with the colour weighted by alpha, so no dark edge appears
    a = np.asarray(out).astype("float32") / 255
    a[..., :3] *= a[..., 3:]
    a = a.reshape(H, S, W, S, 4).mean((1, 3))
    a[..., :3] /= np.maximum(a[..., 3:], 1e-6)
    # empty pixels carry the skin colour: the app mixes them in at the edges, black would leave a ring
    skin = np.asarray(plain.crop((X, Y, X + W, Y + H))).astype("float32") / 255
    a[..., :3] = np.where(a[..., 3:] > 0, a[..., :3], skin[..., :3])
    return Image.fromarray((a.clip(0, 1) * 255).round().astype("uint8"), "RGBA")


def frame(n):
    if n == 0:
        return face(0, 0, 0, 0)
    if n <= 20:
        return face(bump(n / 60, 0, 0.12, 0.15, 0.35), 0, 0, 0)
    t = (n - 21) / 60  # 2.3 s
    tongue = bump(t, 0.10, 0.34, 1.90, 2.14)
    swing = math.sin((t - 0.34) / 0.52 * 2 * math.pi) * bump(t, 0.30, 0.55, 1.70, 1.94)
    return face(0, bump(t, 0, 0.2, 2.06, 2.3), tongue, swing)


if __name__ == "__main__":
    b = plain
    b.save(DIR / "schwimmer-body.png", optimize=True)
    sheet = Image.new("RGBA", (16 * W, 10 * H), (0, 0, 0, 0))
    faces = [frame(n) for n in range(160)]
    for n, f in enumerate(faces):
        sheet.paste(f, (n % 16 * W, n // 16 * H))
    sheet.save(DIR / "schwimmer-face.png", optimize=True)
    # face 0 on the body has to be the badge as it was
    still = b.copy()
    still.alpha_composite(faces[0], (X, Y))
    off = np.abs(np.asarray(still).astype(int) - np.asarray(src).astype(int)).max()
    print("largest difference to the original:", off)
    assert off <= 24, "the badge at rest no longer looks like the original"
    if len(sys.argv) > 1:
        pick = [2, 3, 4, 5, 7, 12, 15, 17, 24, 27, 29, 33, 60, 76, 140, 152]
        o = Image.new("RGBA", (8 * 384, 2 * 384), (30, 26, 44, 255))
        for k, n in enumerate(pick):
            i = b.copy()
            i.alpha_composite(faces[n], (X, Y))
            o.alpha_composite(i.resize((384, 384), Image.LANCZOS), (k % 8 * 384, k // 8 * 384))
        o.convert("RGB").crop((0, 0, 3072, 768)).resize((2048, 512), Image.LANCZOS).save(sys.argv[1])
