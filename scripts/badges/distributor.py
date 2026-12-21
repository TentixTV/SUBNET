"""Data Distributor: the badge itself from its source picture, and the amber scene behind its card.
Run from the repository root: py scripts/badges/distributor.py"""
import numpy as np
from PIL import Image
from scenes import H, W, X, Y, CX, CY, R, A, rgb, glow, beams, specks, stars, facets, crystals, rings, noise, finish

ART = "crates/subnet-native/ui/badges/"


def badge():
    """Cut to the picture, made square and 256 wide like the other badges."""
    im = Image.open("scripts/badges/src/distributor.png").convert("RGBA")
    im = im.crop(im.getchannel("A").point(lambda a: 255 if a > 24 else 0).getbbox())
    s = int(max(im.size) * 1.04)
    sq = Image.new("RGBA", (s, s))
    sq.paste(im, ((s - im.width) // 2, (s - im.height) // 2))
    sq.resize((256, 256), Image.LANCZOS).save(ART + "distributor.png")


def streams(rnd, n):
    """Rows of data that run out from the prism, like packets on their way."""
    v = np.zeros((H, W))
    for _ in range(n):
        a = rnd.uniform(0, 6.283)
        w = np.abs(np.sin(A - a)) * R
        along = np.cos(A - a) > 0
        dots = (0.5 + 0.5 * np.cos(R / rnd.uniform(5, 9) + rnd.uniform(0, 6))) ** 6
        v += along * np.exp(-((w / 1.2) ** 2)) * dots * np.clip((R - 70) / 40, 0, 1) * np.exp(-R / 260)
    return v


def scene():
    rnd = np.random.default_rng(510)
    b, l, h = rgb("#b8400a"), rgb("#ff7a1a"), rgb("#ff3d6a")
    white = np.ones(3)
    s = [
        (0.55 * glow(110), rgb("#ff7a20")),
        (0.25 * beams(rnd, 12, 40), rgb("#ff9440")),
        (0.45 * noise(rnd, 3) ** 2.4, h * 0.7),
        (0.12 * facets(rnd, 40) * np.exp(-((R - 190) / 110) ** 2), l),
        (0.5 * crystals(rnd, 14, 150, 225), rgb("#ffb347")),
        (0.25 * rings(rnd, 1), rgb("#ffd08a")),
        (1.0 * streams(rnd, 16), rgb("#fff0d0")),
        (0.8 * specks(rnd, 80), rgb("#ffd9a0")),
        (0.75 * stars(rnd, 6, 7), white),
    ]
    finish("distributor", (b * 0.75, b * 0.04, 300), s, 0)


if __name__ == "__main__":
    badge()
    scene()
