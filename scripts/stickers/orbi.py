"""Draws the Pippa sticker pack (SVG) into crates/subnet-native/ui/stickers.

    python scripts/stickers/orbi.py
"""
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "crates/subnet-native/ui/stickers"
INK = "#1b1036"


def body(a="#b44cf2", b="#6a3dff", hi="#e3a6ff"):
    return f"""
<defs>
  <radialGradient id="b" cx="0.38" cy="0.32" r="0.75">
    <stop offset="0" stop-color="{hi}"/><stop offset="0.45" stop-color="{a}"/><stop offset="1" stop-color="{b}"/>
  </radialGradient>
  <radialGradient id="glow" cx="0.5" cy="0.5" r="0.5">
    <stop offset="0" stop-color="{a}" stop-opacity="0.35"/><stop offset="1" stop-color="{a}" stop-opacity="0"/>
  </radialGradient>
</defs>
<ellipse cx="80" cy="146" rx="38" ry="6" fill="#000" opacity="0.18"/>
<circle cx="80" cy="88" r="70" fill="url(#glow)"/>
<path d="M 14 92 A 66 17 0 0 1 146 92" fill="none" stroke="#ffffff" stroke-opacity="0.35" stroke-width="4"/>
"""


ANTENNA = """
<line x1="80" y1="44" x2="80" y2="24" stroke="#d9a0ff" stroke-width="4" stroke-linecap="round"/>
<circle cx="80" cy="20" r="7" fill="#ffd97a"/><circle cx="78" cy="18" r="2.4" fill="#fff6d8"/>
"""

BALL = '<circle cx="80" cy="90" r="48" fill="url(#b)"/>'
RING = '<path d="M 14 92 A 66 17 0 0 0 146 92" fill="none" stroke="#ffffff" stroke-opacity="0.8" stroke-width="5" stroke-linecap="round"/>'
BLUSH = '<ellipse cx="54" cy="100" rx="7" ry="4" fill="#ff8fd8" opacity="0.75"/><ellipse cx="106" cy="100" rx="7" ry="4" fill="#ff8fd8" opacity="0.75"/>'


def eyes_open(dy=0, big=False):
    w, h = (12, 15) if big else (10, 12.5)
    out = ""
    for x in (64, 96):
        out += f'<ellipse cx="{x}" cy="{82+dy}" rx="{w}" ry="{h}" fill="#fff"/>'
        out += f'<ellipse cx="{x+1.5}" cy="{84+dy}" rx="{w*0.55}" ry="{h*0.6}" fill="{INK}"/>'
        out += f'<circle cx="{x+4}" cy="{80+dy}" r="{2.6 if not big else 3.4}" fill="#fff"/>'
    return out


def eyes_happy():
    return f'<path d="M 55 84 Q 64 74 73 84 M 87 84 Q 96 74 105 84" fill="none" stroke="{INK}" stroke-width="4.5" stroke-linecap="round"/>'


def eyes_closed():
    return f'<path d="M 55 84 Q 64 90 73 84 M 87 84 Q 96 90 105 84" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'


def heart(cx, cy, s, fill="#ff4d7d"):
    return (f'<path transform="translate({cx} {cy}) scale({s})" d="M 0 4 C -6 -2 -12 2 -10 8 C -8 13 0 18 0 18 C 0 18 8 13 10 8 C 12 2 6 -2 0 4 Z" '
            f'fill="{fill}"/>')


def smile(w=9, open_=False):
    if open_:
        return (f'<path d="M {80-w} 102 Q 80 {118} {80+w} 102 Z" fill="{INK}"/>'
                f'<path d="M {80-w*0.55} 109 Q 80 {114} {80+w*0.55} 109" fill="#ff7aa8"/>')
    return f'<path d="M {80-w} 103 Q 80 112 {80+w} 103" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'


def arm(x, y, rot=0):
    return f'<ellipse cx="{x}" cy="{y}" rx="9" ry="12" fill="url(#b)" stroke="#ffffff" stroke-opacity="0.25" transform="rotate({rot} {x} {y})"/>'


def sparkle(x, y, s=1.0, c="#ffd97a"):
    return f'<path transform="translate({x} {y}) scale({s})" d="M 0 -8 Q 1.2 -1.2 8 0 Q 1.2 1.2 0 8 Q -1.2 1.2 -8 0 Q -1.2 -1.2 0 -8 Z" fill="{c}"/>'


def svg(inner, a="#b44cf2", b="#6a3dff", hi="#e3a6ff", antenna=True, before=""):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 160" width="160" height="160">'
            f'{body(a, b, hi)}{before}{ANTENNA if antenna else ""}{BALL}{inner}{RING}</svg>')


STICKERS = {
    "hallo": svg(eyes_happy() + BLUSH + smile(10, True)
                 + arm(138, 52, -30)
                 + '<path d="M 146 30 Q 154 38 152 48 M 126 28 Q 130 22 138 22" fill="none" stroke="#ffd97a" stroke-width="3.5" stroke-linecap="round"/>'
                 + arm(28, 112, 20)),
    "verliebt": svg(heart(64, 74, 1.05) + heart(96, 74, 1.05) + BLUSH + smile(9, True)
                    + heart(132, 30, 0.9, "#ff5fa2") + heart(28, 40, 0.7, "#ff8fd8") + heart(146, 64, 0.55, "#ff4d7d")),
    "lol": svg(f'<path d="M 54 80 L 70 86 L 54 92 M 106 80 L 90 86 L 106 92" fill="none" stroke="{INK}" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"/>'
               + BLUSH + '<path d="M 62 100 Q 80 132 98 100 Z" fill="#1b1036"/><path d="M 68 112 Q 80 122 92 112 Q 80 116 68 112 Z" fill="#ff7aa8"/>'
               + '<path d="M 44 84 Q 30 80 26 92 Q 32 98 44 90 Z M 116 84 Q 130 80 134 92 Q 128 98 116 90 Z" fill="#7fd8ff"/>'
               + arm(30, 116, 30) + arm(130, 116, -30)),
    "wow": svg(eyes_open(-2, True) + BLUSH + f'<ellipse cx="80" cy="110" rx="8" ry="10" fill="{INK}"/>'
               + sparkle(28, 46, 1.2) + sparkle(136, 40, 1.0) + sparkle(144, 104, 0.8, "#ff8fd8")),
    "traurig": svg(f'<path d="M 54 78 L 72 74 M 106 78 L 88 74" stroke="{INK}" stroke-width="3.5" stroke-linecap="round"/>'
                   + eyes_open(6) + f'<path d="M 70 112 Q 80 102 90 112" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
                   + '<path d="M 56 98 Q 50 110 56 116 Q 62 110 56 98 Z" fill="#7fd8ff"/>', a="#9a5be8", b="#4f3bd6", hi="#c9a8ff"),
    "muede": svg(eyes_closed() + BLUSH + f'<ellipse cx="80" cy="108" rx="5" ry="4" fill="{INK}"/>'
                 + '<path d="M 112 36 h 14 l -14 16 h 14 M 132 18 h 10 l -10 12 h 10 M 146 4 h 7 l -7 8 h 7" fill="none" stroke="#c9b8ff" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>',
                 a="#8e5fe0", b="#4a3bc0", hi="#c4a6ff"),
    "party": svg(eyes_happy() + BLUSH + smile(11, True)
                 + ''.join(f'<rect x="{x}" y="{y}" width="7" height="4" rx="1.5" fill="{c}" transform="rotate({r} {x} {y})"/>'
                           for x, y, c, r in [(24, 40, "#ffd97a", 30), (132, 30, "#59e1d4", -20), (146, 70, "#ff5fa2", 45), (16, 80, "#7fd8ff", -35), (120, 132, "#ffd97a", 15), (30, 128, "#ff8fd8", 60)]),
                 antenna=False,
                 before='<path d="M 62 46 L 84 4 L 104 50 Z" fill="#ff5fa2"/><path d="M 70 31 L 97 34 M 66 40 L 101 43" stroke="#ffd97a" stroke-width="4"/><circle cx="84" cy="5" r="6" fill="#ffd97a"/>'),
    "daumen": svg(f'<path d="M 55 84 Q 64 76 73 84" fill="none" stroke="{INK}" stroke-width="4.5" stroke-linecap="round"/>'
                  + '<ellipse cx="96" cy="82" rx="10" ry="12.5" fill="#fff"/><ellipse cx="97.5" cy="84" rx="5.5" ry="7.5" fill="#1b1036"/><circle cx="100" cy="80" r="2.6" fill="#fff"/>'
                  + BLUSH + smile(10)
                  + '<rect x="122" y="78" width="26" height="24" rx="10" fill="url(#b)" stroke="#fff" stroke-opacity="0.35"/>'
                  + '<rect x="126" y="50" width="11" height="34" rx="5.5" fill="url(#b)" stroke="#fff" stroke-opacity="0.35"/>'
                  + sparkle(150, 44, 0.9)),
    "wuetend": svg(f'<path d="M 52 70 L 74 80 M 108 70 L 86 80" stroke="{INK}" stroke-width="5" stroke-linecap="round"/>'
                   + eyes_open(6) + f'<rect x="64" y="104" width="32" height="12" rx="4" fill="#fff" stroke="{INK}" stroke-width="3"/><path d="M 72 104 v 12 M 80 104 v 12 M 88 104 v 12" stroke="{INK}" stroke-width="2"/>'
                   + '<path d="M 26 40 q 6 -10 0 -18 M 36 34 q 6 -10 0 -18 M 124 34 q 6 -10 0 -18 M 134 40 q 6 -10 0 -18" fill="none" stroke="#ffb3b3" stroke-width="4" stroke-linecap="round"/>',
                   a="#ff4d6d", b="#b5179e", hi="#ff9fb0"),
    "cool": svg(f'<path d="M 46 76 H 114 L 110 92 Q 100 98 90 92 L 86 82 H 74 L 70 92 Q 60 98 50 92 Z" fill="{INK}"/>'
                + '<path d="M 54 80 L 64 80 L 58 88 Z M 92 80 L 102 80 L 96 88 Z" fill="#7fd8ff" opacity="0.8"/>'
                + BLUSH + f'<path d="M 68 106 Q 82 114 94 102" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
                + sparkle(138, 54, 1.1, "#ffffff")),
    "danke": svg(eyes_happy() + BLUSH + smile(8)
                 + heart(80, 112, 1.9, "#ff4d7d") + arm(56, 128, 50) + arm(104, 128, -50)
                 + sparkle(132, 36, 1.0) + sparkle(28, 52, 0.8, "#ff8fd8")),
    "hmm": svg(f'<path d="M 52 70 Q 62 62 74 68" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
               + eyes_open(4) + f'<path d="M 70 108 H 92" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
               + arm(118, 120, -20)
               + '<path d="M 124 28 Q 124 14 138 14 Q 152 14 152 27 Q 152 36 142 40 Q 138 42 138 50" fill="none" stroke="#ffd97a" stroke-width="6" stroke-linecap="round"/><circle cx="138" cy="62" r="4" fill="#ffd97a"/>'),
}


def gift_art():
    """Orbi peeking out of a gift box, used for gift cards (not a sticker)."""
    box = """
<defs>
  <linearGradient id="box" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ff7fd6"/><stop offset="1" stop-color="#c2179e"/></linearGradient>
  <linearGradient id="lid" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#ff9be0"/><stop offset="1" stop-color="#e03cb4"/></linearGradient>
</defs>
<rect x="30" y="104" width="100" height="50" rx="6" fill="url(#box)"/>
<rect x="74" y="104" width="12" height="50" fill="#59e1d4"/>
<rect x="24" y="92" width="112" height="18" rx="5" fill="url(#lid)"/>
<rect x="74" y="92" width="12" height="18" fill="#7ff0e4"/>
<g fill="#ffffff" fill-opacity="0.32"><circle cx="44" cy="120" r="4"/><circle cx="60" cy="140" r="3"/><circle cx="104" cy="118" r="3"/><circle cx="116" cy="140" r="4.5"/><circle cx="46" cy="146" r="2.5"/></g>
"""
    face = eyes_happy() + BLUSH + smile(9, True)
    paws = arm(52, 92, 70) + arm(108, 92, -70)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 160" width="160" height="160">'
            f'{body()}{ANTENNA}{BALL}{face}{RING}{box}{paws}'
            f'{sparkle(24, 40, 1.1)}{sparkle(140, 30, 0.9, "#ff8fd8")}{sparkle(146, 76, 0.7, "#ffffff")}</svg>')


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, s in STICKERS.items():
        (OUT / f"orbi-{name}.svg").write_text(s, encoding="utf-8")
    (OUT / "orbi-geschenk.svg").write_text(gift_art(), encoding="utf-8")
    print(f"{len(STICKERS)} stickers and the gift art -> {OUT}")


if __name__ == "__main__":
    main()
