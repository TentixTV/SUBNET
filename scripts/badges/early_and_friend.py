"""Beta badge (violet sibling of Alpha) and the badge for being friends with t3x.

Writes ui/badges/beta.svg and ui/badges/founder-friend.svg.
"""
import math, os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "crates", "subnet-native", "ui", "badges")


def beta():
    s = open(os.path.join(OUT, "alpha.svg"), encoding="utf-8").read()
    for a, b in [
        ("#e8fcff", "#fbeaff"), ("#5fd0ff", "#c88bff"), ("#2459c9", "#5b1fb0"),
        ("#1c56b8", "#4b1a9c"), ("#06163d", "#17063a"), ("#45b4ff", "#b06bff"),
        ("#7fd0ff", "#d7a8ff"), ("#bfe9ff", "#ecd4ff"),
    ]:
        s = s.replace(a, b)
    alpha = "M40.5 23.5 C38.6 33 35 42.5 27.5 42.5 C22.5 42.5 19.5 38.6 19.5 33.5 C19.5 27.6 23.4 23.2 28.4 23.2 C34.6 23.2 36.4 31.2 39.2 37.2 C40.6 40.2 42.2 42.4 45.2 42.4"
    b = ("M26.5 49 V24.5 C26.5 19.6 29.4 17 33.4 17 C37.4 17 40 19.6 40 23 C40 26.6 37.2 29.2 32.8 29.2 "
         "C38.4 29.2 42 32.2 42 36.8 C42 41.4 38.4 44.2 33.6 44.2 C30.4 44.2 28 43 26.5 41")
    assert s.count(alpha) == 2
    s = s.replace(alpha, b)
    open(os.path.join(OUT, "beta.svg"), "w", encoding="utf-8", newline="\n").write(s)


def star(cx, cy, r, op):
    k = r * 0.22
    return (f'<path d="M{cx},{cy-r} C{cx+k},{cy-k} {cx+k},{cy-k} {cx+r},{cy} C{cx+k},{cy+k} {cx+k},{cy+k} {cx},{cy+r} '
            f'C{cx-k},{cy+k} {cx-k},{cy+k} {cx-r},{cy} C{cx-k},{cy-k} {cx-k},{cy-k} {cx},{cy-r} Z" fill="#fff" opacity="{op}"/>')


def friend():
    heart = "M32 55 C21 47 7.5 37.5 7.5 23.8 C7.5 15.4 13.6 9.5 21 9.5 C25.8 9.5 29.8 12 32 16 C34.2 12 38.2 9.5 43 9.5 C50.4 9.5 56.5 15.4 56.5 23.8 C56.5 37.5 43 47 32 55 Z"
    inner = "M32 48.6 C23.4 42.2 13.6 34.8 13.6 24.4 C13.6 18.6 17.6 14.8 22.2 14.8 C26.2 14.8 29.6 17.4 32 22 C34.4 17.4 37.8 14.8 41.8 14.8 C46.4 14.8 50.4 18.6 50.4 24.4 C50.4 34.8 40.6 42.2 32 48.6 Z"
    # facets: from a point a little above the middle out to the edge of the inner heart
    c = (32, 27)
    edge = [(32, 22), (41.8, 14.8), (50.4, 24.4), (44, 38.5), (32, 48.6), (20, 38.5), (13.6, 24.4), (22.2, 14.8)]
    tones = ["#ffe3f1", "#ffb3d6", "#ff86bd", "#e0508f", "#c2306f", "#e0508f", "#ff86bd", "#ffc6e1"]
    facets = "".join(
        f'<path d="M{c[0]},{c[1]} L{a[0]},{a[1]} L{b[0]},{b[1]} Z" fill="{t}" opacity="0.55"/>'
        for a, b, t in zip(edge, edge[1:] + edge[:1], tones)
    )
    # orbit with the founder's little star riding on it
    ang = math.radians(-20)
    sx, sy = 32 + 29 * math.cos(math.radians(200)), 31 + 8 * math.sin(math.radians(200))
    rx = 32 + (sx - 32) * math.cos(ang) - (sy - 31) * math.sin(ang)
    ry = 31 + (sx - 32) * math.sin(ang) + (sy - 31) * math.cos(ang)
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="rim" x1="12" y1="8" x2="52" y2="56" gradientUnits="userSpaceOnUse"><stop stop-color="#fff4d6"/><stop offset="0.35" stop-color="#ffc36b"/><stop offset="0.7" stop-color="#e07a3c"/><stop offset="1" stop-color="#ffd89a"/></linearGradient>
<linearGradient id="gem" x1="18" y1="12" x2="44" y2="50" gradientUnits="userSpaceOnUse"><stop stop-color="#ffd1e8"/><stop offset="0.5" stop-color="#ff5fa2"/><stop offset="1" stop-color="#8e1450"/></linearGradient>
<linearGradient id="shine" x1="32" y1="12" x2="32" y2="30" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.6"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></linearGradient>
<filter id="blur" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="2.8"/></filter>
<clipPath id="ic"><path d="{inner}"/></clipPath>
</defs>
<path d="{heart}" fill="#ff5fa2" opacity="0.5" filter="url(#blur)"/>
<ellipse cx="32" cy="31" rx="29" ry="8" transform="rotate(-20 32 31)" stroke="#ffd89a" stroke-width="1.2" fill="none" opacity="0.55"/>
<path d="{heart}" fill="url(#rim)"/>
<path d="{heart}" stroke="#ffffff" stroke-opacity="0.5" stroke-width="0.6" fill="none"/>
<path d="{inner}" fill="url(#gem)"/>
<g clip-path="url(#ic)">{facets}
<path d="M0,0 H64 V22 C46,18 18,20 0,26 Z" fill="url(#shine)"/>
</g>
<path d="{inner}" stroke="#5a0b33" stroke-opacity="0.45" stroke-width="0.7" fill="none"/>
<path d="M18.5 20.5 C19.6 17.6 22 16.2 24.6 16.4" stroke="#fff" stroke-width="1.6" stroke-linecap="round" opacity="0.85"/>
<path d="M 4.4,33.6 A 29 8 -20 0 0 58.6,24.4" stroke="#ffe2b0" stroke-width="1.3" fill="none" opacity="0.95"/>
{star(round(rx, 2), round(ry, 2), 4.2, 1)}
{star(52, 9, 2.6, 0.95)}{star(10, 50, 2.0, 0.8)}{star(56, 44, 1.6, 0.7)}
</svg>
'''
    open(os.path.join(OUT, "founder-friend.svg"), "w", encoding="utf-8", newline="\n").write(svg)


beta()
friend()
