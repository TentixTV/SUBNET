import math, sys, os
out = sys.argv[1]

def poly(n, r, rot=-90, cx=32, cy=32):
    pts = []
    for i in range(n):
        a = math.radians(rot + i * 360 / n)
        pts.append(f"{cx + r*math.cos(a):.2f},{cy + r*math.sin(a):.2f}")
    return "M" + " L".join(pts) + " Z"

def star(n, r1, r2, rot=-90, cx=32, cy=32):
    pts = []
    for i in range(n * 2):
        r = r1 if i % 2 == 0 else r2
        a = math.radians(rot + i * 180 / n)
        pts.append(f"{cx + r*math.cos(a):.2f},{cy + r*math.sin(a):.2f}")
    return "M" + " L".join(pts) + " Z"

def circle(r, cx=32, cy=32):
    return f"M{cx-r},{cy} a{r},{r} 0 1,0 {2*r},0 a{r},{r} 0 1,0 {-2*r},0 Z"

def shield(s=1.0):
    def p(x, y): return f"{32+(x-32)*s:.2f} {32+(y-32)*s:.2f}"
    return (f"M{p(32,5)} L{p(54,12)} L{p(54,30)} C{p(54,44)} {p(44,54)} {p(32,59.5)} "
            f"C{p(20,54)} {p(10,44)} {p(10,30)} L{p(10,12)} Z")

def diamond(r, rr=5):
    return poly(4, r, -90)

def sparkle(x, y, r, color="#fff", op=0.95):
    k = r * 0.22
    return (f'<path d="M{x},{y-r} C{x+k},{y-k} {x+k},{y-k} {x+r},{y} C{x+k},{y+k} {x+k},{y+k} {x},{y+r} '
            f'C{x-k},{y+k} {x-k},{y+k} {x-r},{y} C{x-k},{y-k} {x-k},{y-k} {x},{y-r} Z" fill="{color}" opacity="{op}"/>')

def badge(name, outer, inner, rim, core, glow, glyph, extra_back="", extra_front=""):
    r0, r1, r2 = rim
    c0, c1 = core
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="rim" x1="14" y1="4" x2="50" y2="60" gradientUnits="userSpaceOnUse"><stop stop-color="{r0}"/><stop offset="0.45" stop-color="{r1}"/><stop offset="0.7" stop-color="{r2}"/><stop offset="1" stop-color="{r1}"/></linearGradient>
<radialGradient id="core" cx="32" cy="22" r="36" gradientUnits="userSpaceOnUse"><stop stop-color="{c1}"/><stop offset="1" stop-color="{c0}"/></radialGradient>
<linearGradient id="shine" x1="32" y1="6" x2="32" y2="34" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.38"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></linearGradient>
<linearGradient id="gl" x1="20" y1="16" x2="44" y2="48" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff"/><stop offset="0.55" stop-color="{r0}"/><stop offset="1" stop-color="{r1}"/></linearGradient>
<filter id="blur" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="2.6"/></filter>
<filter id="sh" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="0.9"/></filter>
<clipPath id="ic"><path d="{inner}"/></clipPath>
</defs>
<path d="{outer}" fill="{glow}" opacity="0.55" filter="url(#blur)"/>
{extra_back}
<path d="{outer}" fill="url(#rim)"/>
<path d="{outer}" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6" fill="none"/>
<path d="{inner}" fill="url(#core)"/>
<path d="{inner}" stroke="#000000" stroke-opacity="0.35" stroke-width="0.8" fill="none"/>
<g clip-path="url(#ic)">
<path d="M0,0 H64 V30 C44,24 20,24 0,30 Z" fill="url(#shine)"/>
<circle cx="32" cy="34" r="17" fill="{glow}" opacity="0.28" filter="url(#blur)"/>
</g>
<g filter="url(#sh)" opacity="0.6" transform="translate(0 1.2)"><g fill="#000">{glyph.replace('url(#gl)', '#000')}</g></g>
{glyph}
{extra_front}
</svg>'''
    open(os.path.join(out, name + ".svg"), "w").write(svg)

crown = ('<path d="M19 40.5 L17 25 L25 31.5 L32 20 L39 31.5 L47 25 L45 40.5 Z" fill="url(#gl)" stroke="#fff" stroke-opacity="0.6" stroke-width="0.6" stroke-linejoin="round"/>'
         '<rect x="19" y="42.2" width="26" height="4.2" rx="2.1" fill="url(#gl)"/>'
         '<circle cx="32" cy="34" r="2.6" fill="#ff5f7a"/><circle cx="25.5" cy="36.5" r="1.6" fill="#7ad7ff"/><circle cx="38.5" cy="36.5" r="1.6" fill="#7ad7ff"/>'
         '<circle cx="17" cy="24.4" r="1.7" fill="url(#gl)"/><circle cx="47" cy="24.4" r="1.7" fill="url(#gl)"/><circle cx="32" cy="19.2" r="1.9" fill="url(#gl)"/>')
founder_rays = "".join(
    f'<path d="M32,32 L{32+31*math.cos(math.radians(a-4)):.2f},{32+31*math.sin(math.radians(a-4)):.2f} L{32+31*math.cos(math.radians(a+4)):.2f},{32+31*math.sin(math.radians(a+4)):.2f} Z" fill="#ffd97a" opacity="0.18"/>'
    for a in range(0, 360, 30))
def founder(name="founder"):
    """The founder: a free-standing white crystal, ringed by the SUBNET orbit. No disc, no crown."""
    tilt = -18
    ring = f'<ellipse cx="32" cy="34" rx="27.5" ry="8.2" transform="rotate({tilt} 32 34)"'
    gem = "M32,3.5 L43.5,15.5 L42,43 L32,60.5 L22,43 L20.5,15.5 Z"
    left = "M32,3.5 L20.5,15.5 L22,43 L32,60.5 L29.2,31 Z"
    right = "M32,3.5 L43.5,15.5 L42,43 L32,60.5 L34.8,31 Z"
    mid = "M32,3.5 L34.8,31 L32,60.5 L29.2,31 Z"
    top = "M32,3.5 L43.5,15.5 L32,19.5 L20.5,15.5 Z"
    rays = "".join(
        f'<path d="M32,30 L{32+30*math.cos(math.radians(a-2.2)):.2f},{30+30*math.sin(math.radians(a-2.2)):.2f} '
        f'L{32+30*math.cos(math.radians(a+2.2)):.2f},{30+30*math.sin(math.radians(a+2.2)):.2f} Z" fill="url(#ray)"/>'
        for a in range(-90, 270, 45))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<radialGradient id="ray" cx="32" cy="30" r="30" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.55"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
<linearGradient id="fl" x1="20" y1="8" x2="32" y2="60" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff"/><stop offset="0.5" stop-color="#e9ecff"/><stop offset="1" stop-color="#b8bfe6"/></linearGradient>
<linearGradient id="fr" x1="44" y1="8" x2="32" y2="60" gradientUnits="userSpaceOnUse"><stop stop-color="#f3f1ff"/><stop offset="0.45" stop-color="#c9cdf0"/><stop offset="1" stop-color="#8f96c7"/></linearGradient>
<linearGradient id="fm" x1="32" y1="4" x2="32" y2="60" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff"/><stop offset="0.6" stop-color="#ffffff"/><stop offset="1" stop-color="#d9dcf7"/></linearGradient>
<linearGradient id="iri" x1="20" y1="10" x2="44" y2="56" gradientUnits="userSpaceOnUse"><stop stop-color="#ffd6f5"/><stop offset="0.35" stop-color="#ffffff"/><stop offset="0.65" stop-color="#c8f2ff"/><stop offset="1" stop-color="#e2d4ff"/></linearGradient>
<linearGradient id="rg" x1="4" y1="34" x2="60" y2="34" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.35"/><stop offset="0.5" stop-color="#ffffff"/><stop offset="1" stop-color="#ffffff" stop-opacity="0.35"/></linearGradient>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3.2"/></filter>
<filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="0.8"/></filter>
<clipPath id="back"><rect x="0" y="0" width="64" height="31"/></clipPath>
<clipPath id="front"><rect x="0" y="31" width="64" height="33"/></clipPath>
</defs>
{rays}
<path d="{gem}" fill="#ffffff" opacity="0.55" filter="url(#glow)"/>
<g clip-path="url(#back)">{ring} stroke="url(#rg)" stroke-width="1.6" opacity="0.7"/></g>
<path d="{gem}" fill="#1a1530" opacity="0.35" transform="translate(0 1.4)" filter="url(#soft)"/>
<path d="{left}" fill="url(#fl)"/>
<path d="{right}" fill="url(#fr)"/>
<path d="{mid}" fill="url(#fm)" opacity="0.9"/>
<path d="{top}" fill="#ffffff"/>
<path d="M20.5,15.5 L32,19.5 L43.5,15.5" stroke="#c9cdf0" stroke-width="0.5" fill="none"/>
<path d="M32,19.5 L32,60.5" stroke="#ffffff" stroke-width="0.5" opacity="0.8"/>
<path d="{gem}" stroke="#5b548f" stroke-opacity="0.45" stroke-width="1.8" stroke-linejoin="round" fill="none"/>
<path d="{gem}" stroke="url(#iri)" stroke-width="1.1" stroke-linejoin="round" fill="none"/>
<path d="M22,43 L32,47.5 L42,43 M29.2,31 L32,26 L34.8,31" stroke="#aeb3e0" stroke-width="0.45" fill="none" opacity="0.9"/>
<circle cx="32" cy="31" r="6.5" fill="#8f7bff" opacity="0.75" filter="url(#glow)"/>
<path d="M23,18 L23.8,40" stroke="#ffffff" stroke-width="1.1" stroke-linecap="round" opacity="0.9"/>
{sparkle(32, 31, 6.2, "#ffffff", 1)}
<circle cx="32" cy="31" r="1.6" fill="#f0ebff"/>
<g clip-path="url(#front)">{ring} stroke="#ffffff" stroke-width="2" opacity="0.95"/>{ring} stroke="url(#iri)" stroke-width="0.7" opacity="0.9"/></g>
<circle cx="{32 + 27.5*math.cos(math.radians(150 + 0)) * math.cos(math.radians(tilt)) - 8.2*math.sin(math.radians(150))*math.sin(math.radians(tilt)):.2f}" cy="{34 + 27.5*math.cos(math.radians(150))*math.sin(math.radians(tilt)) + 8.2*math.sin(math.radians(150))*math.cos(math.radians(tilt)):.2f}" r="2.3" fill="#ffffff"/>
{sparkle(52, 9, 3.4, "#ffffff", 0.95)}
{sparkle(10.5, 52, 2.4, "#ffffff", 0.8)}
{sparkle(55, 50, 1.8, "#e6e0ff", 0.75)}
</svg>'''
    open(os.path.join(out, name + ".svg"), "w").write(svg)

founder()

mod = ('<path d="M22.5 33 L29.5 40 L42.5 25" stroke="url(#gl)" stroke-width="5.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>'
       + sparkle(32, 17.5, 3.4, "#e6ecff"))
badge("moderator", shield(1.0), shield(0.78), ("#f6f8ff", "#9aa6d6", "#4d5584"), ("#160f45", "#4b39c7"), "#7c6cff", mod,
      extra_front=sparkle(51, 10, 3.6, op=0.85))

heart = ('<path d="M32 44.5 C24.5 39.8 20.5 35.8 20.5 30.6 A5.6 5.6 0 0 1 32 27.8 A5.6 5.6 0 0 1 43.5 30.6 C43.5 35.8 39.5 39.8 32 44.5 Z" fill="url(#gl)" stroke="#fff" stroke-opacity="0.7" stroke-width="0.6"/>'
         '<path d="M14.5 45.5 C19 44 23 41 26.5 36.5" stroke="#ffd1ee" stroke-width="1.6" stroke-linecap="round" opacity="0.85"/>'
         '<path d="M12.5 39.5 C16.5 39 20 37.5 23 35" stroke="#ffd1ee" stroke-width="1.1" stroke-linecap="round" opacity="0.6"/>'
         + sparkle(41, 19.5, 3.6) + sparkle(23, 20.5, 1.8, op=0.75))
badge("supporter", poly(4, 29, -90), poly(4, 22.5, -90), ("#fff0f8", "#ff6fbf", "#8f2466"), ("#2a0828", "#8a1f78"), "#ff5fc0", heart,
      extra_front=sparkle(50, 50, 3.2, op=0.85))

# The Alpha badge is drawn by tiers.py.

def bug(col):
    legs = "".join(
        f'<path d="M{x1} {y1} L{x2} {y2}" stroke="{col}" stroke-width="1.9" stroke-linecap="round"/>'
        for (x1, y1, x2, y2) in [(26, 31, 19.5, 27.5), (25.5, 36, 18.5, 36), (26, 41, 19.5, 45), (38, 31, 44.5, 27.5), (38.5, 36, 45.5, 36), (38, 41, 44.5, 45)])
    return (legs +
            '<path d="M29 23.5 L26 19 M35 23.5 L38 19" stroke="' + col + '" stroke-width="1.6" stroke-linecap="round"/>'
            '<circle cx="32" cy="26" r="4" fill="url(#gl)"/>'
            '<ellipse cx="32" cy="37" rx="7.5" ry="9.5" fill="url(#gl)" stroke="#fff" stroke-opacity="0.5" stroke-width="0.6"/>'
            '<path d="M32 28.5 V46" stroke="#000" stroke-opacity="0.35" stroke-width="1"/>')

def pips(n, col):
    xs = {1: [32], 2: [27.5, 36.5], 3: [24, 32, 40]}[n]
    return "".join(sparkle(x, 53.4, 2.9, col) for x in xs)

badge("bughunter1", circle(28), circle(21.5), ("#ffe2c0", "#cf8346", "#6e3a14"), ("#0d2219", "#2a6a4a"), "#e09a5a", bug("#ffe2c0"),
      extra_front=pips(1, "#ffe2c0"))
badge("bughunter2", star(8, 29, 26, -90 + 22.5), circle(21.5), ("#ffffff", "#b4c2da", "#5e6a86"), ("#061f27", "#1d7186"), "#8fe3ff", bug("#e8f6ff"),
      extra_front=pips(2, "#ffffff"))
badge("bughunter3", star(16, 30, 25.5), circle(21.5), ("#fff4cf", "#f2b234", "#8a4c10"), ("#03241a", "#14a070"), "#ffd166", bug("#fff4cf"),
      extra_back=founder_rays.replace("#ffd97a", "#9dffd6"),
      extra_front=pips(3, "#fff4cf") + sparkle(51, 11, 3.6))
