"""The scenes behind the stage badges: Uplink 1 to 13, Fiber 1 to 9, Bug Hunter 1 to 3 and Moderator.
Every step keeps what the one before had and adds something, so the first is a calm glow and the last
is wild. The badge stands at the upper middle, the text on the dark lower half.
Run from the repository root: py scripts/badges/scenes.py"""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

W, H, OUT = 472, 600, "crates/subnet-native/ui/badges/cards/"
CX, CY = W / 2, 165
Y, X = np.mgrid[0:H, 0:W].astype(float) + 0.5
DX, DY = X - CX, Y - CY
R, A = np.hypot(DX, DY), np.arctan2(DY, DX)


def rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255


def soft(a, r):
    return np.asarray(Image.fromarray((np.clip(a, 0, 1) * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(r))) / 255


def noise(rnd, n):
    """Clouds: four layers of soft noise."""
    v = np.zeros((H, W))
    for o in range(4):
        k = n * 2**o
        g = Image.fromarray((rnd.random((int(k * H / W) + 2, k + 2)) * 255).astype("uint8")).resize((W, H), Image.BICUBIC)
        v += np.asarray(g) / 255 / 2**o
    return (v - v.min()) / (v.max() - v.min())


def draw(fn, blur=0):
    """Shapes drawn at double size, so their edges stay clean."""
    im = Image.new("L", (W * 2, H * 2))
    fn(ImageDraw.Draw(im))
    a = np.asarray(im.resize((W, H), Image.LANCZOS)) / 255
    return soft(a, blur) if blur else a


def glow(r):
    return np.exp(-((R / r) ** 2))


def beams(rnd, n, sharp):
    v = sum(rnd.uniform(0.4, 1) * np.clip(np.cos(A - rnd.uniform(0, 6.28)), 0, 1) ** rnd.uniform(sharp, sharp * 3) for _ in range(n))
    return v * np.exp(-R / 300) * np.clip(R / 50, 0, 1)


def specks(rnd, n, big=1.0):
    v = np.zeros((H, W))
    for _ in range(n):
        x, y, s = rnd.uniform(0, W), rnd.uniform(0, 400), rnd.uniform(0.7, 1.8) * big
        v += rnd.uniform(0.3, 1) * np.exp(-(((X - x) ** 2 + (Y - y) ** 2) / (2 * s * s)))
    return v


def stars(rnd, n, size):
    """Four-pointed glints."""
    v = np.zeros((H, W))
    for _ in range(n):
        a, d, s = rnd.uniform(0, 6.28), rnd.uniform(95, 215), rnd.uniform(0.5, 1) * size
        x, y = np.abs(X - CX - d * np.cos(a)), np.abs(Y - CY - d * np.sin(a) * 0.85)
        v += np.exp(-x / s - y * 1.6) + np.exp(-y / s - x * 1.6) + np.exp(-((x * x + y * y) / (s * 0.5) ** 2))
    return v


def facets(rnd, n):
    p = np.stack([rnd.uniform(-20, W + 20, n), rnd.uniform(-20, 430, n)], -1)
    d = np.sort((((X[..., None] - p[:, 0]) ** 2 + (Y[..., None] - p[:, 1]) ** 2) ** 0.5), -1)
    i = (((X[..., None] - p[:, 0]) ** 2 + (Y[..., None] - p[:, 1]) ** 2)).argmin(-1)
    return rnd.random(n)[i] * 0.5 + np.exp(-((d[..., 1] - d[..., 0]) / 1.6)) * 0.6


def hexes(size):
    def f(d):
        for j in range(-1, 16):
            for i in range(-1, 14):
                x, y = (i + (j % 2) / 2) * size * 1.732 + CX % (size * 1.732), j * size * 1.5 + CY % (size * 1.5)
                d.polygon([(2 * (x + size * np.cos(a)), 2 * (y + size * np.sin(a))) for a in np.arange(6) * np.pi / 3 + np.pi / 6], outline=255, width=2)
    return draw(f)


def curtains(rnd, n):
    """Hanging light, like the northern lights."""
    v = np.zeros((H, W))
    for k in range(n):
        y = 70 + 190 * k / max(1, n - 1) + 34 * np.sin(X / rnd.uniform(38, 70) + rnd.uniform(0, 6)) + 16 * np.sin(X / 19 + rnd.uniform(0, 6))
        up = y - Y
        v += np.where(up > 0, np.exp(-up / rnd.uniform(50, 95)), np.exp(-((up / 5) ** 2))) * (0.55 + 0.45 * np.sin(X / rnd.uniform(5, 9) + k))
    return np.clip(v, 0, 2)


def crystals(rnd, n, near, far):
    """Shards that burst away from the middle, each with a light and a dark side."""
    v = np.zeros((H, W))
    for k in range(n):
        a = 6.283 * (k + rnd.uniform(-0.3, 0.3)) / n
        d, l, w = rnd.uniform(near, far), rnd.uniform(26, 78), rnd.uniform(7, 17)
        u, s = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)])
        c = np.array([CX, CY]) + u * d
        t, b, m = c + u * l, c - u * l * 0.5, c + u * l * 0.1
        for side, shade in ((1, 0.95), (-1, 0.4)):
            v = np.maximum(v, shade * draw(lambda q: q.polygon([tuple(p * 2) for p in (t, m + s * w * side, b)], fill=255)))
    return v


def bolts(rnd, n):
    def f(d):
        for _ in range(n):
            a, r = rnd.uniform(0, 6.28), 62
            p = [(CX + r * np.cos(a), CY + r * np.sin(a))]
            while r < 330:
                r += rnd.uniform(12, 30)
                a += rnd.uniform(-0.16, 0.16)
                p.append((CX + r * np.cos(a), CY + r * np.sin(a)))
                if rnd.random() < 0.25:
                    q, b = [p[-1]], a
                    for e in range(3):
                        b += rnd.uniform(-0.1, 0.22)
                        q.append((CX + (r + 18 * (e + 1)) * np.cos(b), CY + (r + 18 * (e + 1)) * np.sin(b)))
                    d.line([(2 * x, 2 * y) for x, y in q], fill=150, width=2)
            d.line([(2 * x, 2 * y) for x, y in p], fill=255, width=4)
    a = draw(f)
    return a + 1.6 * soft(a, 5) + 1.4 * soft(a, 16)


def rings(rnd, n):
    v = np.zeros((H, W))
    for k in range(n):
        t, rx = rnd.uniform(-0.6, 0.6), 105 + 42 * k
        u, w = DX * np.cos(t) + DY * np.sin(t), -DX * np.sin(t) + DY * np.cos(t)
        e = np.abs(np.hypot(u / rx, w / (rx * 0.36)) - 1) * rx * 0.5
        v += np.exp(-((e / 1.3) ** 2)) * (0.35 + 0.65 * (0.5 + 0.5 * np.cos(np.arctan2(w, u) - rnd.uniform(0, 6)))) + 0.2 * np.exp(-e / 7)
    return v


def whirl(arms, turns):
    """A vortex the badge sits in."""
    s = 0.5 + 0.5 * np.cos(arms * A + turns * np.log(R + 8) * 3)
    return s**3 * np.exp(-((R - 130) / 150) ** 2) * np.clip(R / 60, 0, 1)


def rainbow(shift=0.0):
    t = A / 6.283 + R / 420 + shift
    return 0.55 + 0.45 * np.cos(6.283 * (t[..., None] + np.array([0, 0.33, 0.67])))


def finish(name, base, layers, shade=0.0):
    """Adds light on light the way a camera sees it, then darkens the part the text stands on."""
    img = np.zeros((H, W, 3)) + base[0] * (0.25 + 0.75 * np.exp(-((R / base[2]) ** 2)))[..., None] + base[1]
    for a, c in layers:
        img += a[..., None] * c
    # wild scenes leave a calm place for the badge
    img = (1 - np.exp(-1.35 * img)) * (1 - shade * np.exp(-((R / 105) ** 4)))[..., None]
    fade = np.clip((Y - 285) / 130, 0, 1)
    img *= (1 - 0.86 * fade**0.8)[..., None]
    Image.fromarray((np.clip(img, 0, 1) * 255).astype("uint8")).save(f"{OUT}{name}.jpg", quality=86)


UP = [("#8a2f4a", "#ff9db4"), ("#8a0f52", "#ff4fa6"), ("#8f2c08", "#ff9a4a"), ("#7a4a00", "#ffd24a"), ("#6b4a22", "#ffe6bc"), ("#0c5a24", "#5cff80"), ("#045a48", "#52ffd0"),
      ("#0a5870", "#8af0ff"), ("#0c2c94", "#5fa0ff"), ("#34108c", "#a78aff"), ("#6a0c86", "#ff6cff"), ("#2c0c74", "#b07cff"), ("#3c3070", "#f2e8ff")]


def uplink(n):
    rnd, (b, l) = np.random.default_rng(40 + n), map(rgb, UP[n - 1])
    white = np.ones(3)
    s = [(0.5 * glow(95 + 4 * n), l)]
    if n == 1:
        return finish("uplink-1", (b * 0.8, b * 0.12, 260), s)
    s.append((0.3 * beams(rnd, 3 + n, 30), l))
    if n >= 3:
        s.append((0.9 * specks(rnd, 14 * n), l * 0.5 + 0.5))
    if n == 3:  # embers with a tail
        s.append((0.9 * curtains(rnd, 3) * noise(rnd, 6) ** 3, rgb("#ff5a1e")))
    if n in (4, 5):
        s.append((0.5 * beams(rnd, 26, 160), white * 0.4 + l * 0.6))
        s.append(((0.14 if n == 4 else 0.3) * facets(rnd, 46) * np.exp(-R / 260), l))
    if n in (6, 7):
        s.append((0.45 * hexes(26) * np.exp(-((R - 110) / 130) ** 2), l))
    if n in (7, 8, 13):
        s.append((0.5 * curtains(rnd, 3), l if n != 13 else rainbow(0.2)))
    if n >= 8:
        s.append((0.5 * crystals(rnd, 8 + 2 * (n - 8), 120, 190), l))
        s.append((0.8 * stars(rnd, 3 + (n - 8), 5 + 0.6 * (n - 8)), white))
    if n >= 9:
        s.append((0.75 * noise(rnd, 3) ** 2.2, b * 1.5 + l * 0.35))
        s.append((0.45 * rings(rnd, 1 + (n - 9) // 2), l * 0.6 + 0.4))
    if n in (10, 12, 13):
        s.append((0.5 * bolts(rnd, 4 if n == 10 else 3), l * 0.5 + 0.5))
    if n >= 11:
        s.append(((0.5 if n == 11 else 0.8) * whirl(3 if n == 11 else 5, 1.4 if n == 11 else 2.2), l if n < 13 else rainbow()))
        s.append((0.3 * facets(rnd, 90) * np.exp(-((R - 180) / 110) ** 2), l))
    if n == 12:
        s.append((0.5 * whirl(2, -1.8), rgb("#4ad0ff")))
    if n == 13:
        s.append((0.9 * beams(rnd, 22, 90), rainbow(0.5)))
        s.append((0.5 * crystals(rnd, 26, 175, 260), rainbow(0.35)))
    finish(f"uplink-{n}", (b * (0.8 + 0.03 * n), b * 0.1, 250 + 8 * n), s, 0.62 if n == 13 else 0.4 if n > 10 else 0)


FI = [("#50545c", "#e8ecf4"), ("#7a3814", "#ffb07c"), ("#3c4c6c", "#d6e4ff"), ("#7a5200", "#ffd458"), ("#4a4680", "#dedaff"), ("#12407c", "#86c4ff"), ("#04583a", "#4cffa8"), ("#7c0820", "#ff5c78"), ("#42127c", "#d8b0ff")]


def fibres(rnd, n, curl):
    """Threads of glass that come up from below and end in the badge, more of them at every step."""
    v = np.zeros((H, W))
    for k in range(n):
        s = (k + 0.5) / n * 2 - 1 + rnd.uniform(-0.03, 0.03)
        u = np.clip((430 - Y) / 265, 0, 1)
        x = CX + s * (235 * (1 - u) ** 1.9 + 46) + curl * 16 * np.sin(u * 7 + k * 1.7) * (1 - u)
        on = np.clip((Y - CY) / 24, 0, 1) * np.clip((430 - Y) / 60, 0, 1) * rnd.uniform(0.5, 1)
        head = np.exp(-((u - rnd.random()) / 0.06) ** 2)
        d = np.abs(X - x)
        v += on * (np.exp(-((d / 0.9) ** 2)) * (0.55 + 1.6 * head) + 0.18 * np.exp(-d / 5) + 0.5 * head * np.exp(-((d / 4) ** 2)))
    return v


def fiber(n):
    rnd, (b, l) = np.random.default_rng(80 + n), map(rgb, FI[n - 1])
    c = l if n < 9 else rainbow()
    s = [(0.45 * glow(90 + 6 * n), l), (0.75 * fibres(rnd, 4 + 4 * n, 0 if n < 3 else n / 5), c)]
    if n >= 2:
        s.append((0.35 * beams(rnd, 3 + 2 * n, 40), l))
    if n >= 3:
        s.append((0.9 * specks(rnd, 16 * n), l * 0.5 + 0.5))
    if n >= 4:
        s.append((0.4 * beams(rnd, 5 * n, 200), l * 0.5 + 0.5))
    if n >= 5:
        s.append((0.7 * stars(rnd, n - 3, 3 + 0.7 * n), np.ones(3)))
    if n >= 6:
        s.append((0.45 * rings(rnd, n - 5), l * 0.6 + 0.4))
    if n >= 7:
        s.append((0.7 * noise(rnd, 3) ** 2.2, b * 1.4 + l * 0.3))
    if n >= 8:
        s.append((0.45 * bolts(rnd, n - 5), l * 0.5 + 0.5))
    if n == 9:
        s.append((0.7 * whirl(4, 1.8), rainbow(0.4)))
    finish(f"fiber-{n}", (b * 0.85, b * 0.1, 240 + 12 * n), s, 0.45 if n == 9 else 0)


def web(spokes, steps):
    """A net behind the net."""
    k = np.pi / spokes
    a = (A % (2 * k)) - k
    sag = R * np.cos(a) / np.cos(k) * (1 - 0.1 * np.cos(a / k * np.pi / 2))
    v = np.exp(-(np.abs(np.abs(a) - k) * R / 1.1) ** 2)
    for i in range(steps):
        v += np.exp(-((sag - 34 - 27 * i * (1 + 0.035 * i)) / 1.1) ** 2)
    return np.clip(v, 0, 1)


def leaves(rnd, n, size):
    """Dark blades of grass and leaves that frame the lower edge."""
    def f(d):
        for _ in range(n):
            x, l, b = rnd.uniform(-20, W + 20), rnd.uniform(0.5, 1) * size, rnd.uniform(-0.5, 0.5)
            w = l * rnd.uniform(0.05, 0.12)
            t = [(x + b * l * u * u + s * w * np.sin(np.pi * min(1, u * 0.95 + 0.05)), 330 - l * u) for s, us in ((1, np.linspace(0, 1, 12)), (-1, np.linspace(1, 0, 12))) for u in us]
            d.polygon([(2 * p, 2 * q) for p, q in t], fill=255)
        d.rectangle((0, 2 * 304, 2 * W, 2 * H), fill=255)
    return draw(f)


def hunter(n):
    rnd = np.random.default_rng(120 + n)
    b, l = [(rgb("#0c6a36"), rgb("#7dffb0")), (rgb("#0a3a92"), rgb("#7cc4ff")), (rgb("#5a1a78"), rgb("#ffc84a"))][n - 1]
    s = [(0.5 * glow(105), l), (0.25 * beams(rnd, 6, 20), l), ((0.1 + 0.07 * n) * web(10 + 2 * n, 8), l)]
    if n >= 2:
        s += [(0.9 * specks(rnd, 60), np.ones(3)), (0.5 * noise(rnd, 3) ** 2.4, l), (0.4 * rings(rnd, 1), l)]
    if n == 3:
        s += [(0.5 * beams(rnd, 24, 150), l), (0.6 * stars(rnd, 7, 8), rgb("#fff0c0")), (0.5 * whirl(6, 1.2), rgb("#d060ff")), (0.35 * crystals(rnd, 14, 150, 215), rgb("#ffcf60"))]
    # fireflies
    s += [(0.8 * specks(rnd, 9 * n, 2.4), l)]
    g = leaves(rnd, 60 + 40 * n, 70 + 22 * n)
    s = [(a * (1 - 0.8 * g), c) for a, c in s]
    finish(f"bughunter{n}", (b * 0.95 * (1 - 0.78 * g)[..., None], b * 0.08, 290), s)


def moderator():
    rnd = np.random.default_rng(7)
    b, l, c = rgb("#3a129c"), rgb("#b06cff"), rgb("#4aa0ff")
    s = [(0.5 * glow(110), l), (0.3 * beams(rnd, 10, 40), c), (0.6 * noise(rnd, 3) ** 2.2, rgb("#5a30ff")), (0.8 * specks(rnd, 70), np.ones(3)), (0.6 * stars(rnd, 5, 7), np.ones(3))]
    # shields that echo outwards, the badge's own outline
    p = np.array([(-1, -0.62), (1.02, -1.05), (0.82, 0.12), (-0.02, 1.08), (-0.94, 0.16)])
    for i in range(5):
        q = [(2 * (CX + x * (92 + 40 * i)), 2 * (CY + y * (92 + 40 * i))) for x, y in p]
        a = draw(lambda d: d.polygon(q, outline=255, width=5))
        s += [((0.75 - 0.13 * i) * (a + 1.2 * soft(a, 7)), l if i % 2 == 0 else c)]
    finish("moderator", (b * 0.95, b * 0.1, 270), s)


if __name__ == "__main__":
    for i in range(1, 14):
        uplink(i)
    for i in range(1, 10):
        fiber(i)
    for i in range(1, 4):
        hunter(i)
    moderator()
