"""Fiber Lifetime: the fiber strands cut like a diamond, with a light sweep baked into frames."""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
UI = os.path.join(HERE, "..", "..", "crates", "subnet-native", "ui", "badges")
FRAMES = 16

STRANDS = [
    "M14 50 C24 49.5 33 42 42 20",
    "M14 41.5 C24 41.5 33 36.5 46.5 24",
    "M14 33 C22 33.5 32 31 50.5 27.5",
]


def strands(stroke, width, extra=""):
    return "".join(f'<path d="{d}" stroke="{stroke}" stroke-width="{width}" stroke-linecap="round" fill="none" {extra}/>' for d in STRANDS)


def gem(cx, cy, s):
    # a small brilliant cut: table, crown and pavilion
    w, h1, h2 = 9 * s, 3.2 * s, 7.5 * s
    l, r, t = cx - w / 2, cx + w / 2, cy - h1
    tl, tr = cx - w * 0.28, cx + w * 0.28
    b = cy + h2
    out = f'<path d="M{l} {cy} L{tl} {t} L{tr} {t} L{r} {cy} L{cx} {b} Z" fill="url(#gem)" stroke="#2a2440" stroke-width="{0.9*s}" stroke-linejoin="round"/>'
    out += f'<path d="M{l} {cy} L{r} {cy} M{tl} {t} L{cx-w*0.12} {cy} L{cx} {b} M{tr} {t} L{cx+w*0.12} {cy} L{cx} {b} M{cx-w*0.12} {cy} L{cx} {t} L{cx+w*0.12} {cy}" stroke="#ffffff" stroke-opacity="0.75" stroke-width="{0.45*s}" fill="none"/>'
    return out


def star(cx, cy, r, op):
    k = r * 0.22
    return (f'<path d="M{cx},{cy-r} C{cx+k},{cy-k} {cx+k},{cy-k} {cx+r},{cy} C{cx+k},{cy+k} {cx+k},{cy+k} {cx},{cy+r} '
            f'C{cx-k},{cy+k} {cx-k},{cy+k} {cx-r},{cy} C{cx-k},{cy-k} {cx-k},{cy-k} {cx},{cy-r} Z" fill="#ffffff" opacity="{op}"/>')


def frame(pos):
    """pos: where the sweep is, 0..1 across the badge, or None for no sweep."""
    sweep = ""
    if pos is not None:
        c = -0.25 + pos * 1.5
        st = lambda o: max(0.0, min(1.0, c + o))
        sweep = (
            '<linearGradient id="sw" x1="8" y1="54" x2="56" y2="14" gradientUnits="userSpaceOnUse">'
            f'<stop offset="0" stop-color="#ffffff" stop-opacity="0"/>'
            f'<stop offset="{st(-0.16):.3f}" stop-color="#ff9ad5" stop-opacity="0"/>'
            f'<stop offset="{st(-0.07):.3f}" stop-color="#ff9ad5" stop-opacity="0.7"/>'
            f'<stop offset="{st(0):.3f}" stop-color="#ffffff" stop-opacity="1"/>'
            f'<stop offset="{st(0.07):.3f}" stop-color="#8ff0ff" stop-opacity="0.7"/>'
            f'<stop offset="{st(0.16):.3f}" stop-color="#8ff0ff" stop-opacity="0"/>'
            '<stop offset="1" stop-color="#ffffff" stop-opacity="0"/></linearGradient>'
        )
    s = ['<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none"><defs>',
         '<linearGradient id="dia" x1="12" y1="52" x2="52" y2="16" gradientUnits="userSpaceOnUse">'
         '<stop stop-color="#7fc8ff"/><stop offset="0.22" stop-color="#ffffff"/><stop offset="0.42" stop-color="#a48dff"/>'
         '<stop offset="0.6" stop-color="#ffffff"/><stop offset="0.78" stop-color="#ff94d4"/><stop offset="1" stop-color="#7fe6ff"/></linearGradient>',
         '<linearGradient id="gem" x1="0" y1="8" x2="0" y2="26" gradientUnits="userSpaceOnUse">'
         '<stop stop-color="#ffffff"/><stop offset="0.45" stop-color="#c9f2ff"/><stop offset="1" stop-color="#a99bff"/></linearGradient>',
         '<filter id="glow" x="0" y="0" width="64" height="64" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="2.4"/></filter>',
         '<filter id="sh" x="0" y="0" width="64" height="64" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="0.9"/></filter>',
         sweep, '</defs>',
         f'<g filter="url(#glow)" opacity="0.5">{strands("#cdbcff", 7)}</g>',
         f'<g filter="url(#sh)" opacity="0.55" transform="translate(0 1.6)">{strands("#0b0d16", 6.4)}</g>',
         strands("#2a2440", 6.8),
         strands("url(#dia)", 5),
         # facets: a darker and a bright line along each strand make it read as cut stone
         f'<g transform="translate(0.5 0.9)">{strands("#6f5fc4", 1.1, "stroke-opacity=\"0.55\"")}</g>',
         f'<g transform="translate(-0.5 -0.8)">{strands("#ffffff", 1.2, "stroke-opacity=\"0.95\"")}</g>',
         ]
    if pos is not None:
        s.append(strands("url(#sw)", 5.2))
    s += [star(44.5, 15.5, 3.2, 0.95), star(13, 22, 2.2, 0.8), star(53, 28.5, 1.7, 0.85)]
    if pos is not None:
        g = max(0.0, 1 - abs(pos - 0.85) * 5)
        if g > 0:
            s.append(star(44.5, 15.5, 5.5 * g + 0.1, round(g, 2)))
    s.append("</svg>")
    return "".join(s)


def main():
    with open(os.path.join(UI, "fiber-lifetime.svg"), "w", encoding="utf-8") as f:
        f.write(frame(None))
    out = os.path.join(UI, "lifetime")
    os.makedirs(out, exist_ok=True)
    for i in range(FRAMES):
        with open(os.path.join(out, f"fl-{i}.svg"), "w", encoding="utf-8") as f:
            f.write(frame(i / (FRAMES - 1)))


if __name__ == "__main__":
    main()
