"""The light behind the Fiber and Uplink badges: 96 pictures each, white with alpha, coloured in
the app. A cell is 240x120 and the badge sits in its middle, 100 wide.
Run from the repository root: py scripts/badges/light.py"""
import numpy as np
from PIL import Image

W, H, N, COLS = 240, 120, 96, 12
Y, X = np.mgrid[0:H, 0:W].astype(float) + 0.5
CX, CY = 120, 62
rnd = np.random.default_rng(7)
# everything fades before it reaches the edge of its cell
EDGE = np.clip(np.minimum(X, W - X) / 34, 0, 1) ** 1.2 * np.clip(np.minimum(Y, H - Y) / 12, 0, 1)


def glow(d, core, halo):
    return np.exp(-((d / core) ** 2)) + 0.28 * np.exp(-((d / halo) ** 2))


def strand(p, n=160):
    """Distance to a curve and how far along it the nearest point is, for every pixel."""
    u = np.linspace(0, 1, n)
    q = 1 - u
    pts = np.stack([q**3 * a + 3 * q * q * u * b + 3 * q * u * u * c + u**3 * d for a, b, c, d in zip(*p)], -1)
    d = np.hypot(X[..., None] - pts[:, 0], Y[..., None] - pts[:, 1])
    i = d.argmin(-1)
    return np.take_along_axis(d, i[..., None], -1)[..., 0], u[i]


def fiber():
    lines = []
    for side in (-1, 1):
        for k in range(9):
            v = k / 8
            # a bundle that comes up from below, opens wide and closes again behind the badge
            p = [(CX + side * (124 - 30 * v), 8 + 118 * v), (CX + side * (96 - 12 * v), 42 + 52 * v), (CX + side * 66, 52 + 34 * v), (CX + side * 4, 40 + 44 * v)]
            d, u = strand(p)
            lines.append((d, u, p, rnd.random(), 1 + k % 2, 0.65 + 0.35 * rnd.random()))
    for f in range(N):
        t, a = f / N, np.zeros((H, W))
        for d, u, p, ph, turns, power in lines:
            a += 0.22 * glow(d, 0.75, 3.5) * (0.35 + 0.65 * u)
            for e in (0, 0.5):
                # a round point of light with a long tail, faster the closer it gets
                h = (((t * turns + ph + e) % 1) * 1.35) ** 1.3
                a += 1.1 * power * np.where(u <= h, np.exp((u - h) / 0.14), 0) * np.exp(-((d / 1.15) ** 2)) * min(1, h * 5)
                if h < 1:
                    q = 1 - h
                    x, y = (q**3 * c[0] + 3 * q * q * h * c[1] + 3 * q * h * h * c[2] + h**3 * c[3] for c in zip(*p))
                    r = np.hypot(X - x, Y - y)
                    a += power * min(1, h * 5) * (1.3 * np.exp(-((r / 1.9) ** 2)) + 0.5 * np.exp(-((r / 6.5) ** 2)))
        # where it all arrives the light breathes
        r = np.hypot((X - CX) / 1.15, Y - CY)
        a += (0.5 + 0.12 * np.sin(2 * np.pi * t)) * np.exp(-((r / 42) ** 2))
        yield a


def uplink():
    sparks = [(rnd.uniform(-88, 88), rnd.random(), rnd.integers(1, 3), rnd.uniform(0.5, 1), rnd.uniform(9, 24)) for _ in range(34)]
    for f in range(N):
        t, a = f / N, np.zeros((H, W))
        # arrows of light climb out of the depth, wider and brighter as they come up
        for j in range(4):
            q = (t + j / 4) % 1
            s = 0.35 + 0.85 * q
            top = 112 - 112 * q**0.9
            dx = np.abs(X - CX)
            d = np.abs((Y - top) - dx * 0.56) * 0.872
            reach = np.clip((96 * s - dx) / (40 * s), 0, 1)
            # the light runs from the tip to both ends
            run = 0.55 + 0.45 * np.cos(np.clip(dx / (96 * s), 0, 1) * np.pi)
            a += np.sin(np.pi * q) ** 0.8 * reach * run * glow(d, 1.1 + 0.8 * s, 7 * s) * 0.95
        for x0, ph, turns, power, long in sparks:
            q = (t * turns + ph) % 1
            x = CX + x0 * (0.75 + 0.35 * q)
            b = Y - (122 - 128 * q)
            tail = np.where(b >= 0, np.exp(-b / long), np.exp(-((b / 1.1) ** 2)))
            a += 0.7 * power * np.sin(np.pi * q) * tail * glow(X - x, 0.75, 3)
        r = np.hypot((X - CX) / 1.1, Y - CY)
        a += (0.32 + 0.08 * np.sin(2 * np.pi * t)) * np.exp(-((r / 38) ** 2))
        yield a


for name, make in (("fiber", fiber), ("uplink", uplink)):
    sheet = np.zeros((H * N // COLS, W * COLS), np.uint8)
    for i, a in enumerate(make()):
        y, x = i // COLS * H, i % COLS * W
        sheet[y : y + H, x : x + W] = (255 * (1 - np.exp(-1.25 * a * EDGE))).round()
    out = np.full((*sheet.shape, 2), 255, np.uint8)
    out[..., 1] = sheet
    Image.fromarray(out, "LA").save(f"crates/subnet-native/ui/badges/fx/{name}-light.png", optimize=True)
