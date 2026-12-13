"""Bug Hunter badges: a butterfly in three stages, no disc behind it.

Stage 1 copper, stage 2 ice silver with eye spots, stage 3 gold and emerald
with ornate wings and a halo. Writes ui/badges/bughunter{1,2,3}.svg.
"""
import os, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "crates", "subnet-native", "ui", "badges")


def mirror(d):
    """Mirror a path given in absolute 'x,y' pairs around x = 32."""
    out = []
    for tok in d.split():
        if "," in tok:
            x, y = tok.split(",")
            out.append(f"{64 - float(x):.2f},{y}")
        else:
            out.append(tok)
    return " ".join(out)


# right wings, drawn once and mirrored
UPPER = "M 33.6,27.5 C 38,17 47,8.5 55.5,9.5 C 61.5,10.3 61.5,19 58,25.5 C 55,31 46,34.5 33.8,33.4 Z"
LOWER = "M 33.8,34.6 C 42,34 51.5,36.5 52.5,44 C 53.4,51 46.5,56.5 41,54.5 C 36.5,52.8 34.5,44 33.6,37.6 Z"
# the inner field of each wing, a little smaller, for the second tone
UPPER_IN = "M 35.5,28.4 C 39.5,20 47,13 54,13.4 C 58,13.8 57.8,19.5 55.4,24 C 52.6,29 45.5,31.6 35.8,31.6 Z"
LOWER_IN = "M 35.8,36 C 42.5,36 49,38.5 49.6,44 C 50.2,48.6 46,52 42.4,51 C 38.8,50 36.8,43.5 35.8,38.6 Z"
VEINS = ("M 34.5,30 C 41,25 48,18 54.5,13.5 M 35,31 C 43,29 51,27 57,24 M 35,36.5 C 41,40 46,45 48.5,51 "
         "M 35,35.8 C 42,37 48.5,40 51.5,44")


def stage(n, wing, wing_in, edge, body, glow, spots="", extra_back="", extra_front=""):
    w0, w1, w2 = wing
    i0, i1 = wing_in
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="w" x1="32" y1="8" x2="60" y2="56" gradientUnits="userSpaceOnUse"><stop stop-color="{w0}"/><stop offset="0.5" stop-color="{w1}"/><stop offset="1" stop-color="{w2}"/></linearGradient>
<linearGradient id="wl" x1="32" y1="8" x2="4" y2="56" gradientUnits="userSpaceOnUse"><stop stop-color="{w0}"/><stop offset="0.5" stop-color="{w1}"/><stop offset="1" stop-color="{w2}"/></linearGradient>
<radialGradient id="in" cx="32" cy="32" r="28" gradientUnits="userSpaceOnUse"><stop stop-color="{i0}"/><stop offset="1" stop-color="{i1}"/></radialGradient>
<linearGradient id="b" x1="32" y1="20" x2="32" y2="50" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff"/><stop offset="0.4" stop-color="{body}"/><stop offset="1" stop-color="{w2}"/></linearGradient>
<linearGradient id="hi" x1="32" y1="8" x2="32" y2="30" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.55"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></linearGradient>
<filter id="blur" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="sh" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="1"/></filter>
</defs>
{extra_back}
<g opacity="0.6" filter="url(#blur)" fill="{glow}"><path d="{UPPER}"/><path d="{LOWER}"/><path d="{mirror(UPPER)}"/><path d="{mirror(LOWER)}"/></g>
<g filter="url(#sh)" opacity="0.5" fill="#000" transform="translate(0 1.4)"><path d="{UPPER}"/><path d="{LOWER}"/><path d="{mirror(UPPER)}"/><path d="{mirror(LOWER)}"/></g>
<g stroke="{edge}" stroke-width="1.1" stroke-linejoin="round">
<path d="{UPPER}" fill="url(#w)"/><path d="{LOWER}" fill="url(#w)"/>
<path d="{mirror(UPPER)}" fill="url(#wl)"/><path d="{mirror(LOWER)}" fill="url(#wl)"/>
</g>
<g fill="url(#in)" opacity="0.92"><path d="{UPPER_IN}"/><path d="{LOWER_IN}"/><path d="{mirror(UPPER_IN)}"/><path d="{mirror(LOWER_IN)}"/></g>
<g stroke="{edge}" stroke-opacity="0.55" stroke-width="0.6" stroke-linecap="round"><path d="{VEINS}"/><path d="{mirror(VEINS)}"/></g>
{spots}
<g fill="url(#hi)"><path d="{UPPER}"/><path d="{mirror(UPPER)}"/></g>
<path d="M 30.8,22.5 C 28.5,17 26.5,13.5 23.5,11.5 M 33.2,22.5 C 35.5,17 37.5,13.5 40.5,11.5" stroke="{body}" stroke-width="1.1" stroke-linecap="round"/>
<circle cx="23.3" cy="11.3" r="1.5" fill="{w0}"/><circle cx="40.7" cy="11.3" r="1.5" fill="{w0}"/>
<ellipse cx="32" cy="36" rx="2.4" ry="12" fill="url(#b)" stroke="{edge}" stroke-width="0.6"/>
<circle cx="32" cy="22.8" r="2.7" fill="url(#b)" stroke="{edge}" stroke-width="0.6"/>
{extra_front}
</svg>
'''
    with open(os.path.join(OUT, f"bughunter{n}.svg"), "w", encoding="utf-8", newline="\n") as f:
        f.write(svg)


def spot(x, y, r, outer, inner):
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="{outer}"/><circle cx="{x}" cy="{y}" r="{r*0.55:.2f}" fill="{inner}"/>'
            f'<circle cx="{x - r*0.25:.2f}" cy="{y - r*0.3:.2f}" r="{r*0.2:.2f}" fill="#ffffff"/>'
            f'<circle cx="{64 - x}" cy="{y}" r="{r}" fill="{outer}"/><circle cx="{64 - x}" cy="{y}" r="{r*0.55:.2f}" fill="{inner}"/>'
            f'<circle cx="{64 - x - r*0.25:.2f}" cy="{y - r*0.3:.2f}" r="{r*0.2:.2f}" fill="#ffffff"/>')


def sparkle(x, y, r, color="#fff", op=0.95):
    k = r * 0.22
    return (f'<path d="M{x},{y-r} C{x+k},{y-k} {x+k},{y-k} {x+r},{y} C{x+k},{y+k} {x+k},{y+k} {x},{y+r} '
            f'C{x-k},{y+k} {x-k},{y+k} {x-r},{y} C{x-k},{y-k} {x-k},{y-k} {x},{y-r} Z" fill="{color}" opacity="{op}"/>')


def dots(col):
    """small pearls along the outer edge of the upper wings"""
    pts = [(56.5, 12.5), (58.6, 17.5), (57.6, 22.5)]
    return "".join(f'<circle cx="{x}" cy="{y}" r="0.9" fill="{col}"/><circle cx="{64 - x}" cy="{y}" r="0.9" fill="{col}"/>' for x, y in pts)


# stage 1: copper
stage(1, ("#ffd9a8", "#e0894a", "#8a3f16"), ("#ffbf7a", "#b4561f"), "#5a2408", "#ffe2c0", "#e09a5a")

# stage 2: ice silver with eye spots
stage(2, ("#ffffff", "#a9d8f0", "#3f6f96"), ("#e8f7ff", "#5fa9d6"), "#1d3a57", "#e8f6ff", "#8fe3ff",
      spots=spot(47.5, 20.5, 3.2, "#1d3a57", "#8fe3ff") + spot(44.5, 46, 2.2, "#1d3a57", "#bff0ff"),
      extra_front=sparkle(57, 41, 2.6) + sparkle(7.5, 40, 2.0, "#dff6ff", 0.85))

# stage 3: gold and emerald, a halo of light behind and pearls on the wings
halo = ('<circle cx="32" cy="32" r="27" fill="none" stroke="#ffd166" stroke-opacity="0.45" stroke-width="0.8" stroke-dasharray="1.2 2.4"/>'
        '<circle cx="32" cy="32" r="24" fill="#14a070" opacity="0.18" filter="url(#blur)"/>')
stage(3, ("#fff4cf", "#f2b234", "#8a4c10"), ("#7dffc8", "#0f7a55"), "#4a2a06", "#fff4cf", "#ffd166",
      spots=spot(47.5, 20.5, 3.4, "#4a2a06", "#ffd166") + spot(44.5, 46, 2.4, "#4a2a06", "#9dffd6") + dots("#fff4cf"),
      extra_back=halo,
      extra_front=sparkle(57.5, 42, 3.0) + sparkle(6.5, 41, 2.4, "#fff4cf") + sparkle(32, 5.5, 2.6, "#ffe9a8"))
