"""Draws the waving Pippa GIF for the README into docs/promo/pippa.gif.

    python scripts/stickers/pippa_gif.py

Every frame is an SVG; Chrome renders them all in one shot, then the
frames are cut apart and saved as a looping GIF.
"""
import math
import subprocess
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
from orbi import INK, BLUSH, eyes_open, eyes_closed, smile, sparkle, heart  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs/promo/pippa.gif"
TMP = ROOT / "target/pippa"
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
N = 48          # frames
SIZE = 360      # output pixels
COLS = 8


def frame(i):
    t = i / N
    hop = abs(math.sin(math.pi * 2 * t))          # two hops per loop
    y = -12 * hop
    squash = 1 + 0.06 * (1 - hop) ** 6             # a little squish on landing
    wave = -30 + 28 * math.sin(math.pi * 4 * t)
    glow = 0.55 + 0.45 * math.sin(math.pi * 2 * t)
    blink = 0.62 < t < 0.68
    eyes = eyes_closed() if blink else eyes_open(0, True)
    shadow = 38 - 10 * hop
    sp = ""
    for k, (x, yy, ph) in enumerate([(26, 40, 0.0), (140, 120, 0.33), (132, 22, 0.66), (18, 128, 0.15)]):
        s = max(0.0, math.sin(math.pi * 2 * (t + ph)))
        if s > 0.05:
            sp += sparkle(x, yy, 0.4 + 0.6 * s, "#ffd97a" if k % 2 == 0 else "#ffb3e6")
    h = ""
    ht = (t * 2) % 1
    h += f'<g opacity="{max(0, 1 - ht):.2f}">{heart(8, 76 - 44 * ht, 0.55 + 0.2 * ht)}</g>'
    body = f"""
<g transform="translate(0 {y:.2f}) translate(80 138) scale({squash:.3f} {1/squash:.3f}) translate(-80 -138)">
<circle cx="80" cy="88" r="70" fill="url(#glow)"/>
<path d="M 14 92 A 66 17 0 0 1 146 92" fill="none" stroke="#ffffff" stroke-opacity="0.35" stroke-width="4"/>
<line x1="80" y1="44" x2="80" y2="24" stroke="#d9a0ff" stroke-width="4" stroke-linecap="round"/>
<circle cx="80" cy="20" r="{10 + 4 * glow:.1f}" fill="#ffd97a" opacity="{0.25 * glow:.2f}"/>
<circle cx="80" cy="20" r="7" fill="#ffd97a"/><circle cx="78" cy="18" r="2.4" fill="#fff6d8"/>
<circle cx="80" cy="90" r="48" fill="url(#b)"/>
{eyes}{BLUSH}{smile(10, True)}
<ellipse cx="136" cy="58" rx="9" ry="12" fill="url(#b)" stroke="#ffffff" stroke-opacity="0.25" transform="rotate({wave:.1f} 122 80)"/>
<ellipse cx="28" cy="112" rx="9" ry="12" fill="url(#b)" stroke="#ffffff" stroke-opacity="0.25" transform="rotate(20 28 112)"/>
<path d="M 14 92 A 66 17 0 0 0 146 92" fill="none" stroke="#ffffff" stroke-opacity="0.8" stroke-width="5" stroke-linecap="round"/>
</g>"""
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -20 200 200" width="{SIZE}" height="{SIZE}">
<defs>
  <radialGradient id="b" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="#e3a6ff"/><stop offset="0.45" stop-color="#b44cf2"/><stop offset="1" stop-color="#6a3dff"/></radialGradient>
  <radialGradient id="glow" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#b44cf2" stop-opacity="0.35"/><stop offset="1" stop-color="#b44cf2" stop-opacity="0"/></radialGradient>
  <radialGradient id="bg" cx="0.5" cy="0.42" r="0.75"><stop offset="0" stop-color="#3a2170"/><stop offset="0.6" stop-color="#1d1240"/><stop offset="1" stop-color="#120a24"/></radialGradient>
</defs>
<rect x="-20" y="-20" width="200" height="200" fill="url(#bg)"/>
<circle cx="-2" cy="4" r="1.2" fill="#fff" opacity=".6"/><circle cx="160" cy="70" r="1" fill="#fff" opacity=".5"/><circle cx="150" cy="168" r="1.3" fill="#fff" opacity=".45"/><circle cx="4" cy="160" r="1" fill="#fff" opacity=".5"/>
<ellipse cx="80" cy="152" rx="{shadow:.1f}" ry="6" fill="#000" opacity="0.28"/>
{sp}{h}{body}
</svg>"""


def main():
    TMP.mkdir(parents=True, exist_ok=True)
    rows = math.ceil(N / COLS)
    cells = "".join(f'<div>{frame(i)}</div>' for i in range(N))
    html = (f'<html><body style="margin:0;background:#000"><div style="display:grid;grid-template-columns:repeat({COLS},{SIZE}px);gap:0">'
            f'{cells}</div><style>div>div{{width:{SIZE}px;height:{SIZE}px}} svg{{display:block}}</style></body></html>')
    page = TMP / "frames.html"
    page.write_text(html, encoding="utf-8")
    shot = TMP / "frames.png"
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                    f"--window-size={COLS*SIZE},{rows*SIZE}", f"--screenshot={shot}", page.as_uri()], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    sheet = Image.open(shot).convert("RGB")
    frames = []
    for i in range(N):
        x, y = (i % COLS) * SIZE, (i // COLS) * SIZE
        frames.append(sheet.crop((x, y, x + SIZE, y + SIZE)).quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG))
    frames[0].save(OUT, save_all=True, append_images=frames[1:], duration=50, loop=0, disposal=2, optimize=True)
    print(OUT, OUT.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()
