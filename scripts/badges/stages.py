"""The stage badges made from pictures: Uplink 1 to 13, Bug Hunter 1 to 3, Moderator and Fiber Classic.
Writes the still badges, a sheet of light (two ways of eight steps each per badge) and a sheet of the
parts that move on their own. ui/badge.slint plays them. Run from the repository root:
py scripts/badges/stages.py"""
import numpy as np
from PIL import Image, ImageFilter

OUT = "crates/subnet-native/ui/badges/"
ROWS = [f"uplink-{n}" for n in range(1, 14)] + ["bughunter1", "bughunter2", "bughunter3", "moderator", "classic-1"]
L, P, STEPS = 128, 192, 8
Y, X = (np.mgrid[0:L, 0:L] + 0.5) / L
XX, YY = X - 0.5, Y - 0.5
R = np.hypot(XX, YY)
rnd = np.random.default_rng(11)


def noise(n, size=L):
    """Soft noise between 0 and 1 with n cells across."""
    a = Image.fromarray((rnd.random((n, n)) * 255).astype("uint8")).resize((size, size), Image.BICUBIC)
    v = np.asarray(a) / 255
    return (v - v.min()) / (v.max() - v.min())


def cells(n):
    """Hard-edged cells with a random number each: facets that catch the light on their own."""
    p = rnd.random((n, 2))
    i = np.hypot(X[..., None] - p[:, 0], Y[..., None] - p[:, 1]).argmin(-1)
    return rnd.random(n)[i]


def diamond(cx, cy, a, b):
    return np.clip((1 - np.abs(X - cx) / a - np.abs(Y - cy) / b) * 9, 0, 1)


up, out = 1 - Y, np.clip(np.abs(XX) / 0.5, 0, 1)
ONE = np.ones((L, L))
root = np.hypot(X - 0.03, Y - 0.97) / 1.25
# name: (way of the first light, where it may shine, width, way of the second light, where, width, only on bright lines)
WAYS = {
    "uplink-1": (up, ONE, 0.10, cells(10), ONE, 0.07, 0),
    "uplink-2": (up, ONE, 0.09, np.clip(np.hypot(XX, Y - 0.62) / 0.3, 0, 1), (R < 0.3) * 1.0, 0.12, 0),
    "uplink-3": (np.clip(up * 0.8 + noise(7) * 0.35 - 0.05, 0, 1), ONE, 0.08, noise(9), ONE, 0.09, 0),
    "uplink-4": (np.clip(np.hypot(XX, Y - 0.47) / 0.55, 0, 1), ONE, 0.08, cells(26), ONE, 0.07, 0),
    "uplink-5": (np.where(X < 0.5, up, Y), ONE, 0.09, cells(34), ONE, 0.07, 0),
    "uplink-6": (np.clip(np.maximum(np.abs(XX) * 1.155, np.abs(Y - 0.43) + np.abs(XX) * 0.577) / 0.6, 0, 1), ONE, 0.07, up, ONE, 0.06, 1),
    "uplink-7": (X, ONE, 0.09, np.clip(np.abs(Y - 0.45) / 0.5, 0, 1), ONE, 0.10, 1),
    "uplink-8": (Y, (np.abs(XX) < 0.13) * 1.0, 0.10, cells(60), ONE, 0.06, 0),
    "uplink-9": (np.clip(R / 0.5 + 0.12 * np.cos(8 * np.arctan2(YY, XX)), 0, 1), ONE, 0.07, np.where(XX * YY < 0, X, 1 - X), ONE, 0.09, 1),
    "uplink-10": (np.clip(R / 0.5 * 0.75 + noise(14) * 0.35 - 0.05, 0, 1), ONE, 0.06, np.clip(np.abs(Y - 0.47) / 0.25, 0, 1), diamond(0.5, 0.47, 0.17, 0.26), 0.2, 0),
    "uplink-11": (cells(44), diamond(0.5, 0.48, 0.3, 0.3), 0.07, out, ONE, 0.08, 0),
    "uplink-12": (np.where(Y < 0.5, X, 1 - X), ONE, 0.10, np.clip(out + 0.18 * np.sin(Y * 40), 0, 1), ONE, 0.08, 1),
    "uplink-13": (np.clip((X + Y) / 2 + 0.05 * np.sin(Y * 18), 0, 1), ONE, 0.11, cells(70), ONE, 0.06, 0),
    "bughunter1": (root, ONE, 0.07, Y, (Y > 0.5) * 1.0, 0.07, 0),
    "bughunter2": (root, ONE, 0.07, np.clip(np.hypot(X - 0.65, Y - 0.72) / 0.4, 0, 1), (Y > 0.4) * 1.0, 0.07, 0),
    "bughunter3": (root, ONE, 0.07, cells(40), ONE, 0.06, 0),
    "moderator": (np.clip(np.where(YY < XX * -0.35, X, 1 - X) * 0.5 + (YY >= XX * -0.35) * 0.5, 0, 1), ONE, 0.07, np.clip(R / 0.4, 0, 1), ONE, 0.1, 0),
    "classic-1": (root, ONE, 0.09, np.clip((np.arctan2(0.97 - Y, X - 0.03) / (np.pi / 2)), 0, 1), ONE, 0.10, 0),
}


def label(a):
    """The pieces of a picture that do not touch each other, the biggest first."""
    seen, pieces = np.zeros(a.shape, bool), []
    for s in zip(*np.nonzero(a)):
        if seen[s]:
            continue
        seen[s], todo, mine = True, [s], []
        while todo:
            y, x = todo.pop()
            mine.append((y, x))
            for q in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= q[0] < a.shape[0] and 0 <= q[1] < a.shape[1] and a[q] and not seen[q]:
                    seen[q] = True
                    todo.append(q)
        pieces.append(mine)
    return sorted(pieces, key=len, reverse=True)


def art(name, size):
    a = np.asarray(Image.open(f"scripts/badges/art/{name}.png")).astype(float)
    a[..., :3] *= a[..., 3:] / 255
    im = np.stack([np.asarray(Image.fromarray(a[..., c].astype("float32"), "F").resize((size, size), Image.LANCZOS)) for c in range(4)], -1)
    im = np.clip(im, 0, 255)
    im[..., :3] = np.clip(im[..., :3] * 255 / np.maximum(im[..., 3:], 1), 0, 255)
    return im


def box(a, r):
    """The sum over a square of 2r+1 pixels."""
    for ax in (0, 1):
        w = [(0, 0)] * a.ndim
        w[ax] = (r + 1, r)
        c = np.cumsum(np.pad(a, w), axis=ax)
        n = a.shape[ax]
        a = np.take(c, range(2 * r + 1, 2 * r + 1 + n), ax) - np.take(c, range(n), ax)
    return a


def picture(a):
    """RGBA whose clear pixels carry the colour next to them: the app draws them without premultiplying."""
    im = Image.fromarray(np.clip(a, 0, 255).astype("uint8"), "RGBA")
    rgb = np.asarray(im.convert("RGB")).astype(float)
    w = (a[..., 3] > 8).astype(float)
    num, den = rgb * w[..., None], w.copy()
    for r in (2, 5, 12, 30):
        n2, d2 = box(num, r), box(den, r)
        hole = (den < 1e-3) & (d2 > 1e-4)
        num[hole], den[hole] = n2[hole] / d2[hole][:, None], 1
    c = np.where(den[..., None] > 1e-3, num / np.maximum(den, 1e-3)[..., None], 0)
    return Image.fromarray(np.dstack([np.where(w[..., None] > 0, rgb, c), a[..., 3]]).clip(0, 255).astype("uint8"), "RGBA")


def hue(t):
    return 0.5 + 0.5 * np.cos(2 * np.pi * (t + np.array([0, 0.33, 0.67])))


def light():
    sheet = Image.new("RGBA", (L * STEPS * 2, L * len(ROWS)))
    for r, name in enumerate(ROWS):
        a = art(name, L)
        lum = a[..., :3].max(-1) / 255
        wa, ma, sa, wb, mb, sb, lines = WAYS[name]
        for way, (u, m, s) in enumerate(((wa, ma, sa), (wb, mb, sb))):
            keen = np.clip((a[..., :3].min(-1) / 255 - 0.35) * 2.6, 0.25, 1) if lines and way == 0 else np.clip(lum * 1.15, 0, 1)
            for i in range(STEPS):
                g = np.exp(-(((u - (i + 0.5) / STEPS) / s) ** 2)) * m * keen
                if name in ("uplink-4", "uplink-5"):
                    # their stone turns on its axis, the light must not stay behind in the air
                    g = g * np.clip((Y - 0.2 - 0.25 * np.abs(XX)) * 30, 0, 1)
                # the badge's own colour at full power, a little towards white: never milky
                rgb = 255 * (0.58 * a[..., :3] / np.maximum(a[..., :3].max(-1, keepdims=True), 1) + 0.42)
                if name == "uplink-13" and way == 0:
                    rgb = rgb * 0.35 + 255 * 0.65 * (0.35 + 0.65 * hue(i / STEPS + X[..., None] * 0.6))
                cell = np.dstack([rgb, a[..., 3] * np.clip(g, 0, 1)])
                sheet.paste(picture(cell), ((way * STEPS + i) * L, r * L))
    sheet.save(OUT + "stage-light.png", optimize=True)


# parts that move on their own: (badge, kind, centre x, centre y, half width, half height); free pieces are found by themselves
MOVES = [("uplink-6", 0.5, 0.425, 0.1, 0.11), ("uplink-7", 0.5, 0.44, 0.12, 0.2), ("uplink-8", 0.5, 0.45, 0.09, 0.2), ("uplink-9", 0.5, 0.47, 0.15, 0.2),
         ("uplink-10", 0.5, 0.46, 0.14, 0.24), ("uplink-11", 0.5, 0.48, 0.17, 0.17), ("uplink-12", 0.5, 0.48, 0.1, 0.12), ("uplink-13", 0.5, 0.49, 0.18, 0.25),
         ("moderator", 0.48, 0.49, 0.17, 0.18)]
BUGS = [("bughunter1", 0.70, 0.78), ("bughunter2", 0.50, 0.75), ("bughunter2", 0.77, 0.63), ("bughunter2", 0.65, 0.84),
        ("bughunter3", 0.41, 0.71), ("bughunter3", 0.59, 0.70), ("bughunter3", 0.76, 0.61), ("bughunter3", 0.73, 0.81), ("bughunter3", 0.505, 0.86)]


def parts():
    py, px = (np.mgrid[0:P, 0:P] + 0.5) / P
    out = []
    for n in range(1, 6):
        a = art(f"uplink-{n}", P)
        body, pieces = a.copy(), label(a[..., 3] > 90)
        loose = [p for p in pieces[1:] if len(p) > 40][:1]
        m = np.zeros((P, P))
        for p in loose:
            m[tuple(np.array(p).T)] = 1
        # with the soft edge around it
        m = (np.asarray(Image.fromarray((m * 255).astype("uint8")).filter(ImageFilter.MaxFilter(5))) > 0) * 1.0
        body[..., 3] *= 1 - m
        top = a.copy()
        top[..., 3] *= m
        out += [(f"uplink-{n} body", body), (f"uplink-{n} top", top)]
    for name, cx, cy, w, h in MOVES:
        a = art(name, P)
        a[..., 3] *= np.clip((1 - np.abs(px - cx) / w - np.abs(py - cy) / h) * 8, 0, 1)
        out.append((name, a))
    for name, cx, cy in BUGS:
        a = art(name, P)
        a[..., 3] *= np.clip((1 - np.hypot(px - cx, py - cy) / 0.125) * 4, 0, 1)
        out.append((name, a))
    sheet = Image.new("RGBA", (P * 7, P * 4))
    for i, (name, a) in enumerate(out):
        print(i, name)
        sheet.paste(picture(a), (i % 7 * P, i // 7 * P))
    sheet.save(OUT + "stage-parts.png", optimize=True)


for name in ROWS:
    picture(art(name, P)).save(OUT + ("tiers/" if "-" in name else "") + name + ".png", optimize=True)
light()
parts()
