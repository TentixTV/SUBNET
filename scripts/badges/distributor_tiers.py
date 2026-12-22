"""Data Distributor, steps 2 to 4: the badges from their source pictures (cleaned of the
specks and the dark seam the cut-out left), and a scene behind each card.
Run from the repository root: py scripts/badges/distributor_tiers.py"""
import numpy as np
from PIL import Image, ImageFilter
from scenes import R, rgb, glow, beams, specks, stars, facets, crystals, rings, noise, finish

ART = "crates/subnet-native/ui/badges/"


def clean(im):
    """Drops loose specks around the picture and trims the dark seam along its edge."""
    a = im.getchannel("A")
    solid = a.point(lambda v: 255 if v > 90 else 0)
    # an opening: anything smaller than the filter disappears, the badge itself stays
    opened = solid.filter(ImageFilter.MinFilter(9)).filter(ImageFilter.MaxFilter(9))
    # grow back a little so thin tips stay, then soften the edge
    keep = opened.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1.2))
    seam = a.filter(ImageFilter.MinFilter(3))
    alpha = np.minimum(np.asarray(keep, dtype=np.float32), np.asarray(seam, dtype=np.float32))
    out = im.copy()
    out.putalpha(Image.fromarray(alpha.clip(0, 255).astype("uint8")))
    return out


def badge(n):
    im = clean(Image.open(f"scripts/badges/src/distributor{n}.png").convert("RGBA"))
    im = im.crop(im.getchannel("A").point(lambda a: 255 if a > 24 else 0).getbbox())
    s = int(max(im.size) * 1.04)
    sq = Image.new("RGBA", (s, s))
    sq.paste(im, ((s - im.width) // 2, (s - im.height) // 2))
    sq.resize((256, 256), Image.LANCZOS).save(ART + f"distributor{n}.png")


TONES = {
    2: ("#9a1030", "#ff4a3d", "#ffb04a", "#ff2f6a"),
    3: ("#6a0c5a", "#ff3d9a", "#ffc06a", "#b03dff"),
    4: ("#2a1280", "#8a6cff", "#bfe8ff", "#ff7fe0"),
}


def scene(n):
    rnd = np.random.default_rng(600 + n)
    b, l, gold, h = map(rgb, TONES[n])
    white = np.ones(3)
    s = [
        (0.6 * glow(110 + 10 * n), l),
        (0.3 * beams(rnd, 10 + 4 * n, 40), l * 0.6 + gold * 0.4),
        (0.45 * noise(rnd, 3) ** 2.4, h * 0.7),
        (0.15 * facets(rnd, 40 + 10 * n) * np.exp(-((R - 190) / 110) ** 2), l),
        (0.55 * crystals(rnd, 12 + 4 * n, 150, 230), gold),
        (0.3 * rings(rnd, n - 1), gold * 0.6 + 0.4),
        (0.9 * specks(rnd, 70 + 30 * n), gold * 0.5 + 0.5),
        (0.8 * stars(rnd, 4 + 2 * n, 7), white),
    ]
    finish(f"distributor{n}", (b * 0.75, b * 0.04, 300), s, 0)


if __name__ == "__main__":
    for n in (2, 3, 4):
        badge(n)
        scene(n)
