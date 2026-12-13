"""Draws the tier badges (account age, Fiber, Fiber Classic, Uplinks) plus the
Alpha and verified-server badges as SVG into crates/subnet-native/ui/badges and
writes src/tier_art.rs, which embeds them in the app and says which move.

    py scripts/badges/tiers.py
"""
import math, os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "crates", "subnet-native", "ui", "badges", "tiers")
RS = os.path.join(ROOT, "crates", "subnet-native", "src", "tier_art.rs")
os.makedirs(OUT, exist_ok=True)


def poly(n, r, rot=-90, cx=32, cy=32):
    pts = [f"{cx + r*math.cos(math.radians(rot + i*360/n)):.2f},{cy + r*math.sin(math.radians(rot + i*360/n)):.2f}" for i in range(n)]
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


def rounded(r, k):
    # squircle-ish rounded square
    a, b = 32 - r, 32 + r
    return (f"M{a+k},{a} H{b-k} Q{b},{a} {b},{a+k} V{b-k} Q{b},{b} {b-k},{b} H{a+k} Q{a},{b} {a},{b-k} V{a+k} Q{a},{a} {a+k},{a} Z")


def sparkle(x, y, r, color="#fff", op=0.95):
    k = r * 0.22
    return (f'<path d="M{x},{y-r} C{x+k},{y-k} {x+k},{y-k} {x+r},{y} C{x+k},{y+k} {x+k},{y+k} {x},{y+r} '
            f'C{x-k},{y+k} {x-k},{y+k} {x-r},{y} C{x-k},{y-k} {x-k},{y-k} {x},{y-r} Z" fill="{color}" opacity="{op}"/>')


def rays(n, col, op=0.18, r=31, w=4):
    return "".join(
        f'<path d="M32,32 L{32+r*math.cos(math.radians(a-w)):.2f},{32+r*math.sin(math.radians(a-w)):.2f} '
        f'L{32+r*math.cos(math.radians(a+w)):.2f},{32+r*math.sin(math.radians(a+w)):.2f} Z" fill="{col}" opacity="{op}"/>'
        for a in range(0, 360, 360 // n))


def badge(name, outer, inner, rim, core, glow, glyph, back="", front="", out=None):
    r0, r1, r2 = rim
    c0, c1 = core
    sh = glyph.replace("url(#gl)", "#000")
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
{back}
<path d="{outer}" fill="url(#rim)"/>
<path d="{outer}" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6" fill="none"/>
<path d="{inner}" fill="url(#core)"/>
<path d="{inner}" stroke="#000000" stroke-opacity="0.35" stroke-width="0.8" fill="none"/>
<g clip-path="url(#ic)">
<path d="M0,0 H64 V30 C44,24 20,24 0,30 Z" fill="url(#shine)"/>
<circle cx="32" cy="34" r="17" fill="{glow}" opacity="0.28" filter="url(#blur)"/>
</g>
<g filter="url(#sh)" opacity="0.55" transform="translate(0 1.2)"><g fill="#000">{sh}</g></g>
{glyph}
{front}
</svg>'''
    with open(os.path.join(out or OUT, name + ".svg"), "w", encoding="utf-8") as f:
        f.write(svg)
    return name


G = 'fill="url(#gl)" stroke="#fff" stroke-opacity="0.55" stroke-width="0.6" stroke-linejoin="round"'
S = 'stroke="url(#gl)" stroke-linecap="round" stroke-linejoin="round" fill="none"'

# ---------------------------------------------------------------- glyphs
def g_spark(): return sparkle(32, 33, 10.5, "url(#gl)", 1)
def g_flame(): return f'<path d="M32 21 C38 27 41 31 41 36.5 A9 9 0 0 1 23 36.5 C23 32 26 29.5 28 26 C29 29 30 30.5 32 31 C31.5 27.5 31 24.5 32 21 Z" {G}/>'
def g_comet(): return (f'<circle cx="37.5" cy="27.5" r="5.2" {G}/>' f'<path d="M33.5 31.5 L19.5 45.5 M35.5 34 L24.5 45 M31 29.5 L20 40.5" stroke-width="2.4" {S}/>')
def g_moon(): return f'<path d="M37.5 22.5 A11 11 0 1 0 41.5 39 A9 9 0 0 1 37.5 22.5 Z" {G}/>'
def g_cloud(): return (f'<path d="M22 31 C22 25 28 22 32 26 C35 21 43 23 42.5 29.5 C46 30.5 45.5 36 41 36 H24.5 C20 36 19.5 31.5 22 31 Z" {G}/>' f'<path d="M24 41 H40 M28 45 H37" stroke-width="2" {S}/>')
def g_star(): return f'<path d="{star(5, 12, 5.2, cy=33.5)}" {G}/>'
def g_twin(): return f'<path d="{star(5, 9, 3.8, cx=27, cy=36)}" {G}/><path d="{star(5, 6, 2.5, cx=39.5, cy=26)}" {G}/>'
def g_pulsar(): return (f'<circle cx="32" cy="33" r="5" {G}/>' f'<path d="M32 18 V25 M32 41 V48 M20 33 H25.5 M38.5 33 H44" stroke-width="2.6" {S}/>' f'<circle cx="32" cy="33" r="9.5" stroke-width="1.2" {S}/>')
def g_quasar(): return (f'<ellipse cx="32" cy="33" rx="13" ry="4.2" stroke-width="2.2" {S}/>' f'<circle cx="32" cy="33" r="4.4" {G}/>' f'<path d="M32 16.5 L33.6 26 H30.4 Z M32 49.5 L33.6 40 H30.4 Z" {G}/>')
def g_nova(): return f'<path d="{star(8, 13, 4.5, cy=33)}" {G}/>'
def g_super(): return f'<path d="{star(12, 14.5, 5.5, cy=33)}" {G}/><circle cx="32" cy="33" r="3.2" fill="#fff"/>'
def g_galaxy(): return (f'<path d="M32 33 C32 27 40 26 41.5 31 C43.5 38 33 44 26 39.5 C18 34 23 21 33.5 20.5" stroke-width="2.6" {S}/>' f'<path d="M32 33 C32 39 24 40 22.5 35 C20.5 28 31 22 38 26.5 C46 32 41 45 30.5 45.5" stroke-width="2.6" {S}/>' f'<circle cx="32" cy="33" r="2.6" fill="#fff"/>')
def g_cluster(): return "".join(f'<path d="{star(4, r, r*0.38, cx=x, cy=y)}" {G}/>' for x, y, r in [(32, 25, 5.5), (24, 34, 4.5), (40, 35, 5), (31, 43, 4), (38.5, 24.5, 2.6), (23, 25.5, 2.4)])
def g_ring(): return (f'<circle cx="32" cy="33" r="8" {G}/>' f'<ellipse cx="32" cy="33" rx="15.5" ry="4.6" transform="rotate(-18 32 33)" stroke-width="2.2" {S}/>')
def g_hole(): return (f'<circle cx="32" cy="33" r="11" stroke-width="3.4" {S}/>' f'<circle cx="32" cy="33" r="6.2" fill="#05010d" stroke="#fff" stroke-opacity="0.6" stroke-width="0.8"/>' f'<ellipse cx="32" cy="33" rx="16" ry="3.2" stroke-width="1.4" {S}/>')
def g_inf(): return f'<path d="M32 33 C28 27 20 27 20 33 C20 39 28 39 32 33 C36 27 44 27 44 33 C44 39 36 39 32 33 Z" stroke-width="3.4" {S}/>'

def g_fiber(w=2.6):
    return (f'<path d="M20 44 C27 43.5 33 38 39 24" stroke-width="{w}" {S}/>'
            f'<path d="M20 38 C26.5 38 33 34.5 42 26" stroke-width="{w}" {S}/>'
            f'<path d="M20 32 C25 32.5 32 30.5 44.5 28.5" stroke-width="{w}" {S}/>'
            + sparkle(41, 24.5, 3.6, "#fff") + sparkle(44, 28.8, 2.4, "#fff", 0.8))

def g_uplink(k=1.0):
    return (f'<path d="M32 {19-k} L{43+k} 31 H36.5 V45 H27.5 V31 H{21-k} Z" {G}/>'
            f'<path d="M24.5 48.5 H39.5" stroke-width="2.4" {S}/>')

def laurel(col):
    leaves = ""
    for i in range(5):
        a = math.radians(115 + i * 22)
        x, y = 32 + 25 * math.cos(a), 33 + 25 * math.sin(a)
        leaves += f'<ellipse cx="{x:.2f}" cy="{y:.2f}" rx="3.2" ry="1.5" transform="rotate({math.degrees(a)+90:.1f} {x:.2f} {y:.2f})" fill="{col}"/>'
        x2 = 64 - x
        leaves += f'<ellipse cx="{x2:.2f}" cy="{y:.2f}" rx="3.2" ry="1.5" transform="rotate({90-math.degrees(a):.1f} {x2:.2f} {y:.2f})" fill="{col}"/>'
    return leaves


def pips(n, col):
    if n <= 0:
        return ""
    xs = [32 + (i - (n - 1) / 2) * 6.4 for i in range(n)]
    return "".join(sparkle(round(x, 2), 55, 2.6, col) for x in xs)

# ---------------------------------------------------------------- materials
M = {
    "bronze":   (("#ffe2c0", "#cf8346", "#6e3a14"), ("#22100a", "#6a3417"), "#e09a5a"),
    "silver":   (("#ffffff", "#b4c2da", "#5e6a86"), ("#0d1624", "#33476a"), "#b8d2ff"),
    "gold":     (("#fff4cf", "#f2b234", "#8a4c10"), ("#2a1404", "#7a4210"), "#ffbf4d"),
    "platinum": (("#ffffff", "#d7e4ee", "#7d93a6"), ("#0b1a26", "#2f5a74"), "#cfefff"),
    "diamond":  (("#f2feff", "#8fe3ff", "#2f7fb3"), ("#04182a", "#1572a8"), "#8fe3ff"),
    "emerald":  (("#e6fff3", "#3ddc97", "#0f6b47"), ("#03201a", "#0f7f5a"), "#3ddc97"),
    "ruby":     (("#ffe6ea", "#ff4d6d", "#7d0f26"), ("#28030c", "#8a1430"), "#ff4d6d"),
    "opal":     (("#ffffff", "#c9b6ff", "#5fd0ff"), ("#150a30", "#6a3dff"), "#ff8fd8"),
    "violet":   (("#f1e9ff", "#9b6cff", "#3a1d8a"), ("#120838", "#4b2bb8"), "#9b6cff"),
    "aurora":   (("#eafff8", "#59e1d4", "#6a3dff"), ("#061a2a", "#1d5c8a"), "#59e1d4"),
    "pink":     (("#fff0f8", "#ff6fbf", "#8f2466"), ("#2a0828", "#8a1f78"), "#ff5fc0"),
    "orchid":   (("#fbeaff", "#c86bff", "#5a1d8a"), ("#1c0830", "#7a2bb8"), "#d17bff"),
    "cyan":     (("#eafdff", "#3fd4ff", "#0e5f8a"), ("#03192a", "#0d6a9a"), "#3fd4ff"),
    "rose":     (("#fff0f4", "#ff7fa6", "#8f1f4a"), ("#2a0616", "#8a1f4c"), "#ff8fb4"),
    "coral":    (("#fff1ea", "#ff8a5c", "#93361a"), ("#2a0e06", "#8a3417"), "#ff9a6c"),
    "amber":    (("#fff6e0", "#ffab2e", "#8f5208"), ("#2a1604", "#7a4a0c"), "#ffbe4d"),
    "lime":     (("#f4ffe0", "#a6e23a", "#3f7a10"), ("#102006", "#3f7a12"), "#b8f05a"),
    "teal":     (("#e6fffa", "#2fd8c4", "#0b6a64"), ("#03201e", "#0b6a64"), "#4fe8d6"),
    "azure":    (("#eaf3ff", "#5b9bff", "#1d4aae"), ("#06142e", "#1d4aae"), "#6fa8ff"),
    "indigo":   (("#efeaff", "#7a6bff", "#3420a8"), ("#0e0838", "#3a2bb8"), "#8a7bff"),
}

def mat(m):
    return M[m]

names = []


# ---------------------------------------------------------------- extra pieces
TEAM_OUT = os.path.dirname(OUT)
FX = {}

def gem(k=1.0, cx=32, cy=32):
    pts = [(32, 4.8), (48.5, 21.3), (48.5, 41.6), (32, 59.2), (15.5, 41.6), (15.5, 21.3)]
    return "M" + " L".join(f"{cx + (x-32)*k:.2f},{cy + (y-32)*k:.2f}" for x, y in pts) + " Z"

def chevrons(n, top=25, gap=7, w=3.0):
    out = ""
    for i in range(n):
        y = top + i * gap
        out += f'<path d="M24.5 {y+6} L32 {y-1.5} L39.5 {y+6}" stroke-width="{w}" {S}/>'
    return out

def wings(col, big=1.0, op=0.95):
    out = ""
    for side in (-1, 1):
        for i in range(4):
            ang = 200 + i * 24 if side < 0 else -20 - i * 24
            L = (13 - i * 1.6) * big
            x0 = 32 + side * 21
            y0 = 30 + i * 4
            a = math.radians(ang)
            x1, y1 = x0 + L * math.cos(a), y0 + L * math.sin(a)
            out += (f'<path d="M{x0:.2f},{y0:.2f} Q{(x0+x1)/2 + side*2:.2f},{(y0+y1)/2 - 4:.2f} {x1:.2f},{y1:.2f} '
                    f'Q{(x0+x1)/2 - side*1:.2f},{(y0+y1)/2 + 2:.2f} {x0:.2f},{y0+3:.2f} Z" fill="{col}" opacity="{op - i*0.12:.2f}"/>')
    return out

def crown(col, y=2.5):
    return (f'<path d="M23 {y+9} L24.5 {y+1.5} L28.5 {y+5.5} L32 {y} L35.5 {y+5.5} L39.5 {y+1.5} L41 {y+9} Z" fill="{col}" '
            f'stroke="#fff" stroke-opacity="0.6" stroke-width="0.5" stroke-linejoin="round"/>'
            f'<circle cx="32" cy="{y+0.4}" r="1.4" fill="#fff"/><circle cx="24.5" cy="{y+1.6}" r="1" fill="#fff"/><circle cx="39.5" cy="{y+1.6}" r="1" fill="#fff"/>')

def orbit(col, tilt=-20):
    return (f'<ellipse cx="32" cy="33" rx="30" ry="8" transform="rotate({tilt} 32 33)" stroke="{col}" stroke-width="1.3" fill="none" opacity="0.85"/>'
            f'<circle cx="{32 + 28*math.cos(math.radians(tilt+200)):.2f}" cy="{33 + 28*math.sin(math.radians(tilt+200))*0.6:.2f}" r="2.2" fill="#fff"/>')

def shards(col):
    out = ""
    for a in range(0, 360, 45):
        r = math.radians(a - 90 + 22.5)
        x, y = 32 + 32 * math.cos(r), 32 + 32 * math.sin(r)
        bx, by = 32 + 24 * math.cos(r + 0.2), 32 + 24 * math.sin(r + 0.2)
        cx_, cy_ = 32 + 24 * math.cos(r - 0.2), 32 + 24 * math.sin(r - 0.2)
        out += f'<path d="M{x:.2f},{y:.2f} L{bx:.2f},{by:.2f} L{cx_:.2f},{cy_:.2f} Z" fill="{col}" opacity="0.8"/>'
    return out

# stroke font for the numbers on the account age badges (5 wide, 8 high)
DIG = {
    "0": "M0,1.6 Q0,0 2.5,0 Q5,0 5,1.6 V6.4 Q5,8 2.5,8 Q0,8 0,6.4 Z",
    "1": "M1.1,1.7 L3,0 V8",
    "2": "M0.3,1.7 Q0.8,0 2.6,0 Q4.8,0 4.8,2 Q4.8,3.6 2.8,5 L0.2,8 H5",
    "3": "M0.4,0.9 Q1.5,0 2.6,0 Q4.7,0 4.7,2 Q4.7,3.8 2.3,3.8 Q4.9,3.8 4.9,5.9 Q4.9,8 2.5,8 Q1,8 0.2,7.1",
    "4": "M3.8,8 V0 L0,5.6 H5.2",
    "5": "M4.7,0 H0.9 L0.5,3.6 Q1.4,3 2.6,3 Q5,3 5,5.5 Q5,8 2.5,8 Q1,8 0.2,7.1",
    "6": "M4.4,0.7 Q3.6,0 2.6,0 Q0,0 0,4.5 V5.3 Q0,8 2.5,8 Q5,8 5,5.4 Q5,3 2.6,3 Q0.6,3 0,4.8",
    "7": "M0,0 H5 L1.8,8",
    "8": "M2.5,3.7 Q0.4,3.7 0.4,1.85 Q0.4,0 2.5,0 Q4.6,0 4.6,1.85 Q4.6,3.7 2.5,3.7 Q0,3.7 0,5.85 Q0,8 2.5,8 Q5,8 5,5.85 Q5,3.7 2.5,3.7 Z",
    "9": "M0.6,7.3 Q1.4,8 2.4,8 Q5,8 5,3.5 V2.7 Q5,0 2.5,0 Q0,0 0,2.6 Q0,5 2.4,5 Q4.4,5 5,3.2",
    "M": "M0,8 V0 L2.5,4.4 L5,0 V8",
    "J": "M4,0 V5.8 Q4,8 2,8 Q0.4,8 0,6.7",
    ",": "M1,7 L0.4,9.2",
}
WID = {"1": 3.6, ",": 1.6, "J": 4.4}

def label(text, cy=51.5, h=7.0, col="#fff"):
    k = h / 8
    gap = 1.5
    total = sum(WID.get(c, 5) for c in text) + gap * (len(text) - 1)
    x = 32 - total * k / 2
    body = ""
    for c in text:
        body += f'<path transform="translate({x:.2f} {cy - h/2:.2f}) scale({k:.3f})" d="{DIG[c]}"/>'
        x += (WID.get(c, 5) + gap) * k
    return f'<g stroke="{col}" stroke-width="{1.9/k:.2f}" stroke-linecap="round" stroke-linejoin="round" fill="none">{body}</g>', total * k

def ribbon(text, rim, core):
    glyphs, w = label(text)
    half = max(9.0, w / 2 + 4.5)
    l, r = 32 - half, 32 + half
    return (f'<path d="M{l-4:.2f},46 L{l:.2f},46 L{l:.2f},57 L{l-4:.2f},57 L{l-1.6:.2f},51.5 Z" fill="{rim[2]}"/>'
            f'<path d="M{r+4:.2f},46 L{r:.2f},46 L{r:.2f},57 L{r+4:.2f},57 L{r+1.6:.2f},51.5 Z" fill="{rim[2]}"/>'
            f'<rect x="{l:.2f}" y="45" width="{2*half:.2f}" height="13" rx="3.2" fill="{core[0]}" stroke="{rim[1]}" stroke-width="1.2"/>'
            + glyphs)

names = []

# ---------------------------------------------------------------- the years as big numbers
NUM = {
    1: (("#f0fffd", "#7fd0c6", "#2c6a66"), "#153a3a", "#7fd6cc"),
    2: (("#f2ffe8", "#74d65e", "#23742c"), "#103d18", "#7fe36a"),
    3: (("#e6fff6", "#2fd8a0", "#0e6e58"), "#06392e", "#3ddc97"),
    4: (("#ecfdff", "#3fd4ff", "#0e6a9a"), "#05304a", "#3fd4ff"),
    5: (("#eaf2ff", "#5b8cff", "#1d3fae"), "#0c1c5c", "#5b8cff"),
    6: (("#efebff", "#7f6dff", "#3420a8"), "#170e5a", "#7c6cff"),
    7: (("#f6ebff", "#b46bff", "#5a1fb0"), "#2a0d5c", "#b46bff"),
    8: (("#ffebfb", "#ff5fd0", "#9a1f86"), "#4a0a40", "#ff5fc0"),
    9: (("#ffe9ee", "#ff4d6d", "#8a1430"), "#45081a", "#ff4d6d"),
    10: (("#fff7da", "#ffc24d", "#a8620e"), "#4f2c05", "#ffbf4d"),
}

def g_num(n, cy=30.0):
    """A year as a solid, bevelled number that sits in the middle of a badge."""
    text = str(n)
    h = 19.0 if n < 10 else 15.5
    k = h / 8
    gap = 1.2 if n < 10 else 2.6
    total = sum(WID.get(c, 5) for c in text) + gap * (len(text) - 1)
    x0 = 32 - total * k / 2
    y0 = cy - h / 2
    paths = ""
    x = 0.0
    for c in text:
        paths += f'<path transform="translate({x:.2f} 0)" d="{DIG[c]}"/>'
        x += WID.get(c, 5) + gap
    def layer(stroke, w, extra="", dy=0.0):
        return (f'<g transform="translate({x0:.2f} {y0 + dy:.2f}) scale({k:.3f})" stroke="{stroke}" stroke-width="{w / k:.2f}" '
                f'stroke-linecap="round" stroke-linejoin="round" fill="none" {extra}>{paths}</g>')
    return (layer("#000", 6.4, 'opacity="0.45"', 0.9)
            + layer("url(#rim)", 6.0)
            + layer("#ffffff", 6.0, 'stroke-opacity="0.35"', -0.5)
            + layer("url(#gl)", 4.2))


def numeral(name, n):
    (top, mid, bot), edge, glow = NUM[n]
    text = str(n)
    h = 40.0 if n < 10 else 33.0
    k = h / 8
    gap = 1.0
    total = sum(WID.get(c, 5) for c in text) + gap * (len(text) - 1)
    x0 = 32 - total * k / 2
    y0 = 31.5 - h / 2
    sw = 2.15
    paths = ""
    x = 0.0
    for c in text:
        paths += f'<path transform="translate({x:.2f} 0)" d="{DIG[c]}"/>'
        x += WID.get(c, 5) + gap
    def layer(stroke, w, extra="", dx=0.0, dy=0.0):
        return (f'<g transform="translate({dx:.2f} {dy:.2f})" stroke="{stroke}" stroke-width="{w:.2f}" stroke-linecap="round" '
                f'stroke-linejoin="round" fill="none" {extra}>{paths}</g>')
    depth = "".join(layer(edge, sw + 0.5, "", 0.09 * i, 0.15 * i) for i in range(6, 0, -1))
    body = (layer(glow, sw + 2.2, 'opacity="0.55" filter="url(#nb)"', 0.2, 0.4)
            + depth
            + layer("#08040f", sw + 0.62, 'opacity="0.55"')
            + layer("url(#ng)", sw)
            + layer("url(#nh)", sw * 0.36, 'opacity="0.75"', -0.16, -0.24))
    back = ""
    if n >= 4:
        back += rays(8 + 2 * (n >= 7) * 2, glow, 0.08 + 0.012 * n)
    if n == 10:
        back = orbit("#fff3c4", -16) + back
    front = ""
    spk = [(52, 12, 3.6, 0.95), (11, 47, 2.6, 0.85), (53, 46, 2.2, 0.75), (13, 15, 2.0, 0.7)]
    for (sx, sy, sr, so) in spk[: 1 + (n >= 3) + (n >= 6) + (n >= 9)]:
        front += sparkle(sx, sy, sr, "#fff", so)
    if n == 10:
        front += crown(mid, 1.5)
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="ng" x1="0" y1="0" x2="0" y2="8" gradientUnits="userSpaceOnUse"><stop stop-color="{top}"/><stop offset="0.42" stop-color="{mid}"/><stop offset="1" stop-color="{bot}"/></linearGradient>
<linearGradient id="nh" x1="0" y1="0" x2="0" y2="8" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.95"/><stop offset="0.6" stop-color="#ffffff" stop-opacity="0.25"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></linearGradient>
<filter id="nb" filterUnits="userSpaceOnUse" x="-6" y="-6" width="24" height="20"><feGaussianBlur stdDeviation="0.55"/></filter>
</defs>
{back}
<g transform="translate({x0:.2f} {y0:.2f}) scale({k:.3f})">{body}</g>
{front}
</svg>'''
    with open(os.path.join(OUT, name + ".svg"), "w", encoding="utf-8") as f:
        f.write(svg)
    return name

# ---------------------------------------------------------------- account age, 15 tiers: the number is the badge
# Every stage is its own number, cut from the app's display face, in its own
# material. No disc behind it; what grows around it shows how far along it is.
def _glyphs():
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont
    from fontTools.pens.svgPathPen import SVGPathPen
    font = TTFont(os.path.join(ROOT, "crates", "subnet-native", "ui", "fonts", "sora.ttf"))
    font = instantiateVariableFont(font, {"wght": 800})
    gs, cmap = font.getGlyphSet(), font.getBestCmap()
    out = {}
    for ch in "0123456789":
        name = cmap[ord(ch)]
        pen = SVGPathPen(gs)
        gs[name].draw(pen)
        out[ch] = (pen.getCommands(), gs[name].width)
    return out

GLYPHS = _glyphs()

AGE = [
    # number, (top, mid, bottom), edge, glow, ornaments
    ("1", ("#fff1e2", "#e0955a", "#7a3e14"), "#3a1a08", "#e09a5a", ["s1"]),
    ("2", ("#fff0ea", "#ff8a5c", "#93361a"), "#40150a", "#ff9a6c", ["s2"]),
    ("3", ("#fff6e0", "#ffab2e", "#8f5208"), "#3d2204", "#ffbe4d", ["s2", "dots"]),
    ("6", ("#ffffff", "#b4c2da", "#5e6a86"), "#1d2638", "#b8d2ff", ["s3", "dots"]),
    ("9", ("#e6fffa", "#2fd8c4", "#0b6a64"), "#062e2b", "#4fe8d6", ["s3", "rays8"]),
    ("1", ("#fff7da", "#ffc24d", "#a8620e"), "#4f2c05", "#ffbf4d", ["s3", "laurel"]),
    ("2", ("#f2feff", "#8fe3ff", "#2f7fb3"), "#0a2c45", "#8fe3ff", ["s4", "laurel", "rays8"]),
    ("3", ("#eaf3ff", "#5b9bff", "#1d4aae"), "#0c1c5c", "#6fa8ff", ["s4", "wings", "rays8"]),
    ("4", ("#efeaff", "#7a6bff", "#3420a8"), "#170e5a", "#8a7bff", ["s4", "wings", "laurel"]),
    ("5", ("#f6ebff", "#b46bff", "#5a1fb0"), "#2a0d5c", "#c38bff", ["s4", "wings", "laurel", "rays12"]),
    ("6", ("#ffebfb", "#ff5fd0", "#9a1f86"), "#4a0a40", "#ff5fc0", ["s4", "shards", "laurel"]),
    ("7", ("#ffe9ee", "#ff4d6d", "#8a1430"), "#45081a", "#ff4d6d", ["s4", "orbit", "wings", "rays12"]),
    ("8", ("#eafff8", "#59e1d4", "#6a3dff"), "#10204a", "#59e1d4", ["s4", "wings", "laurel", "rays16"]),
    ("9", ("#ffffff", "#c9b6ff", "#5fd0ff"), "#221048", "#ff8fd8", ["s4", "orbit", "shards", "wings"]),
    ("10", ("#fffbe6", "#ffd25e", "#ff6fbf"), "#3c1430", "#ffd25e", ["s4", "orbit", "wings", "laurel", "rays16"]),
]


def branches(col, edge):
    """Two laurel branches climbing up both sides of the number, open at the top."""
    out = ""
    for side in (-1, 1):
        pts = []
        for t in [i / 7 for i in range(8)]:
            a = math.radians(118 + t * 100)
            x = 32 + 24 * math.cos(a)
            pts.append((x if side < 0 else 64 - x, 31.5 + 24 * math.sin(a)))
        d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in pts)
        out += f'<path d="{d}" stroke="{edge}" stroke-width="1.1" fill="none" stroke-linecap="round" opacity="0.9"/>'
        for i, (x, y) in enumerate(pts[1:], 1):
            px, py = pts[i - 1]
            ang = math.degrees(math.atan2(y - py, x - px))
            for flip in (-1, 1):
                rot = ang + flip * 38
                cx = x + 2.2 * math.cos(math.radians(rot))
                cy = y + 2.2 * math.sin(math.radians(rot))
                out += (f'<ellipse cx="{cx:.2f}" cy="{cy:.2f}" rx="2.9" ry="1.25" transform="rotate({rot:.1f} {cx:.2f} {cy:.2f})" '
                        f'fill="{col}" stroke="{edge}" stroke-width="0.35"/>')
    return out


def age_badge(name, text, grad, edge, glow, orn):
    top, mid, bot = grad
    # glyph outlines in font units (y up); cap height of Sora digits is about 700
    adv = sum(GLYPHS[c][1] for c in text) - 30 * (len(text) - 1)
    h = 38.0 if len(text) == 1 else 33.0
    k = h / 700
    x0 = 32 - adv * k / 2
    base = 31.5 + h / 2
    paths = ""
    x = 0.0
    for c in text:
        d, w = GLYPHS[c]
        paths += f'<path transform="translate({x:.1f} 0)" d="{d}"/>'
        x += w - 30
    tf = f'translate({x0:.2f} {base:.2f}) scale({k:.5f} {-k:.5f})'
    def layer(fill, extra="", dx=0.0, dy=0.0):
        return f'<g transform="translate({dx:.2f} {dy:.2f}) {tf}" fill="{fill}" {extra}>{paths}</g>'
    depth = "".join(layer(edge, "", 0.12 * i, 0.22 * i) for i in range(7, 0, -1))
    sw = 1.1 / k
    body = (layer(glow, f'opacity="0.55" filter="url(#nb)"', 0.3, 0.6)
            + depth
            + layer("none", f'stroke="#08040f" stroke-opacity="0.55" stroke-width="{sw*1.4:.1f}" stroke-linejoin="round"')
            + layer("url(#ng)")
            + f'<g clip-path="url(#nc)"><g transform="translate(-0.55 -0.75)"><g transform="{tf}" fill="none" stroke="#ffffff" stroke-opacity="0.75" stroke-width="{sw:.1f}">{paths}</g></g></g>'
            + layer("url(#nh)", 'opacity="0.55"'))
    back = ""
    if "rays8" in orn: back += rays(8, glow, 0.13)
    if "rays12" in orn: back += rays(12, glow, 0.15)
    if "rays16" in orn: back += rays(16, glow, 0.17)
    if "orbit" in orn: back += orbit(top, -18)
    if "shards" in orn: back += shards(mid)
    if "wings" in orn: back += wings(mid, 0.95, 0.9)
    if "laurel" in orn: back += branches(mid, edge)
    if "dots" in orn:
        back += "".join(f'<circle cx="{32 + 26*math.cos(math.radians(a)):.2f}" cy="{32 + 26*math.sin(math.radians(a)):.2f}" r="1.3" fill="{glow}" opacity="0.8"/>' for a in range(-150, 151, 60) if abs(a) != 90)
    front = ""
    spk = [(52, 11, 3.6, 0.95), (11, 47, 2.6, 0.85), (54, 46, 2.2, 0.75), (12, 13, 2.0, 0.7)]
    n = next((int(o[1]) for o in orn if o.startswith("s")), 0)
    for (sx, sy, sr, so) in spk[:n]:
        front += sparkle(sx, sy, sr, "#fff", so)
    top_y, bot_y = base - h, base
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="ng" x1="0" y1="720" x2="0" y2="-10" gradientUnits="userSpaceOnUse"><stop stop-color="{top}"/><stop offset="0.45" stop-color="{mid}"/><stop offset="1" stop-color="{bot}"/></linearGradient>
<linearGradient id="nh" x1="0" y1="720" x2="0" y2="380" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff" stop-opacity="0.7"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></linearGradient>
<filter id="nb" filterUnits="userSpaceOnUse" x="0" y="0" width="64" height="64"><feGaussianBlur stdDeviation="1.6"/></filter>
<clipPath id="nc"><g transform="{tf}">{paths}</g></clipPath>
</defs>
{back}
{body}
{front}
</svg>"""
    with open(os.path.join(OUT, name + ".svg"), "w", encoding="utf-8") as f:
        f.write(svg)
    return name


for f_ in os.listdir(OUT):
    if f_.startswith("age-"):
        os.remove(os.path.join(OUT, f_))
for i, (text, grad, edge, glow, orn) in enumerate(AGE):
    names.append(age_badge(f"age-{i+1}", text, grad, edge, glow, orn))
    FX[f"age-{i+1}"] = 0 if i < 5 else (1 if i < 10 else 2)

# ---------------------------------------------------------------- Fiber, 9 badges: one right away, then up to four years
FIB = ["violet", "bronze", "silver", "gold", "platinum", "diamond", "emerald", "ruby", "opal"]
for i, m in enumerate(FIB):
    rim, core, glow = mat(m)
    if i == 0:
        outer, inner = circle(26), circle(20)
    elif i < 3:
        outer, inner = poly(4, 29.5), poly(4, 22.5)
    elif i < 5:
        outer, inner = star(4, 30.5, 24), poly(4, 22.5)
    elif i == 5:
        outer, inner = star(8, 30.5, 25.5, -90), poly(8, 21.5, -90 + 22.5)
    else:
        outer, inner = star(12, 30.5, 26), circle(21)
    back = ""
    if i >= 3:
        back += rays(8 + 4 * (i >= 6), glow, 0.12 + 0.02 * i)
    if i >= 4:
        back += laurel("#ffd97a" if m != "opal" else "#ffffff")
    if i >= 6:
        back = shards(glow) + back
    if i == 8:
        back = orbit("#ffffff", -14) + back
    front = (sparkle(50, 13, 3.4) if i >= 1 else "") + (sparkle(14, 49, 2.4, op=0.8) if i >= 3 else "") + (sparkle(52, 44, 2.0, op=0.7) if i >= 5 else "")
    if i >= 7:
        front += crown("url(#rim)")
    names.append(badge(f"fiber-{i+1}", outer, inner, rim, core, glow, g_fiber(2.4 + 0.05 * i), back, front))
    FX[f"fiber-{i+1}"] = 0 if i < 4 else (1 if i < 7 else 2)

# ---------------------------------------------------------------- Fiber Classic: one badge, the Fiber mark in silver, free-standing
def classic():
    strands = ['M14 50 C24 49.5 33 42 42 20', 'M14 41.5 C24 41.5 33 36.5 46.5 24', 'M14 33 C22 33.5 32 31 50.5 27.5']
    def lay(stroke, w, extra=""):
        return "".join(f'<path d="{d}" stroke="{stroke}" stroke-width="{w}" stroke-linecap="round" fill="none" {extra}/>' for d in strands)
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="ag" x1="14" y1="18" x2="48" y2="52" gradientUnits="userSpaceOnUse"><stop stop-color="#ffffff"/><stop offset="0.35" stop-color="#e3e8f2"/><stop offset="0.6" stop-color="#9aa5bb"/><stop offset="0.8" stop-color="#dfe5ef"/><stop offset="1" stop-color="#7d879d"/></linearGradient>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.6"/></filter>
<filter id="sh" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="0.9"/></filter>
</defs>
<g filter="url(#glow)" opacity="0.55">{lay("#dfe8ff", 7)}</g>
<g filter="url(#sh)" opacity="0.55" transform="translate(0 1.6)">{lay("#0b0d16", 6.4)}</g>
{lay("#3c4256", 6.6)}
{lay("url(#ag)", 5)}
<g transform="translate(-0.4 -0.7)">{lay("#ffffff", 1.2, 'stroke-opacity="0.75"')}</g>
{sparkle(44.5, 18.5, 5.4, "#ffffff")}
{sparkle(51, 24.5, 3.2, "#eef2fa", 0.9)}
{sparkle(13, 22, 2.2, "#ffffff", 0.75)}
</svg>'''
    with open(os.path.join(OUT, "classic-1.svg"), "w", encoding="utf-8") as f:
        f.write(svg)
    names.append("classic-1")
    FX["classic-1"] = 0

classic()
for k in range(2, 9):
    old = os.path.join(OUT, f"classic-{k}.svg")
    if os.path.exists(old):
        os.remove(old)

# ---------------------------------------------------------------- Uplinks, 13 badges: from a quiet outline to everything at once
UPL = ["rose", "pink", "coral", "amber", "gold", "lime", "emerald", "teal", "cyan", "azure", "indigo", "violet", "opal"]
ARROWS = [1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5]

def arrows(n, w):
    g = 7.0 if n <= 3 else (5.8 if n == 4 else 5.0)
    hb = (n - 1) * g + 7.5
    top = 32.5 - hb / 2 + 1.5
    return chevrons(n, top=top, gap=g, w=w)
for i, m in enumerate(UPL):
    rim, core, glow = mat(m)
    outer, inner = gem(0.86 + 0.012 * i), gem(0.66 + 0.006 * i)
    n = ARROWS[i]
    glyph = arrows(n, 3.0 if n <= 3 else 2.6)
    back = ""
    if i >= 4:
        back += rays(6 + 2 * (i // 3), glow, 0.1 + 0.015 * i)
    if i >= 6:
        back = wings(rim[1], 0.8 + 0.05 * (i - 6)) + back
    if i >= 9:
        back = shards(glow) + back
    if i == 12:
        back = orbit("#ffffff", -24) + back
    front = ""
    if i >= 2:
        front += sparkle(50, 12, 2.6 + 0.12 * i)
    if i >= 5:
        front += sparkle(13, 48, 2.3, op=0.8)
    if i >= 8:
        front += sparkle(52, 44, 2.1, op=0.7) + sparkle(12, 16, 1.8, op=0.7)
    if i >= 10:
        front += crown("url(#rim)", 0.5)
    if i < 2:
        # the first steps stay flat and quiet: no glow, thin rim
        glow_c = core[1]
    else:
        glow_c = glow
    names.append(badge(f"uplink-{i+1}", outer, inner, rim, core, glow_c, glyph, back, front))
    FX[f"uplink-{i+1}"] = 0 if i < 6 else (1 if i < 10 else 2)

# ---------------------------------------------------------------- Alpha: a real medal, not a letter in a box
alpha = ('<path d="M40.5 23.5 C38.6 33 35 42.5 27.5 42.5 C22.5 42.5 19.5 38.6 19.5 33.5 C19.5 27.6 23.4 23.2 28.4 23.2 C34.6 23.2 36.4 31.2 39.2 37.2 C40.6 40.2 42.2 42.4 45.2 42.4" '
         'stroke="url(#gl)" stroke-width="4.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>')
rim = ("#e8fcff", "#5fd0ff", "#2459c9")
core = ("#06163d", "#1c56b8")
badge("alpha", star(12, 30.5, 27), poly(6, 22, -90), rim, core, "#45b4ff", alpha,
      rays(12, "#7fd0ff", 0.16) + orbit("#bfe9ff", -18),
      sparkle(50, 11, 3.6) + sparkle(13, 50, 2.4, op=0.85) + sparkle(53, 45, 2.0, op=0.7), out=TEAM_OUT)
FX["alpha"] = 1

# ---------------------------------------------------------------- verified community server: blue and white rosette
check = '<path d="M23.5 33 L29.5 39 L41.5 26.5" stroke="#ffffff" stroke-width="4.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>'
badge("verified", star(16, 30, 26.5), circle(21), ("#ffffff", "#5b8cff", "#1f3f9e"), ("#0b2a8a", "#3d7bff"), "#7fb2ff", check,
      "", sparkle(50, 12, 3.2), out=TEAM_OUT)
FX["verified"] = 0

# ---------------------------------------------------------------- partner server: two links held together, free-standing
def partner():
    a = '<rect x="9" y="25" width="30" height="16" rx="8" transform="rotate(-38 24 33)"'
    b = '<rect x="25" y="25" width="30" height="16" rx="8" transform="rotate(-38 40 33)"'
    # the right link passes over the left one at the lower crossing and under it at the upper one
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 64 64" fill="none">
<defs>
<linearGradient id="la" x1="8" y1="20" x2="40" y2="48" gradientUnits="userSpaceOnUse"><stop stop-color="#fff0fb"/><stop offset="0.45" stop-color="#ff6fbf"/><stop offset="1" stop-color="#b03a9a"/></linearGradient>
<linearGradient id="lb" x1="24" y1="18" x2="58" y2="46" gradientUnits="userSpaceOnUse"><stop stop-color="#f4e8ff"/><stop offset="0.45" stop-color="#a86bff"/><stop offset="1" stop-color="#5a2bb8"/></linearGradient>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="sh" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="0.9"/></filter>
<clipPath id="up"><circle cx="36.8" cy="25.3" r="5.5"/></clipPath>
</defs>
<g filter="url(#glow)" opacity="0.6">{a} stroke="#ff7fd0" stroke-width="7" fill="none"/>{b} stroke="#9d6bff" stroke-width="7" fill="none"/></g>
<g filter="url(#sh)" opacity="0.5" transform="translate(0 1.6)">{a} stroke="#14051f" stroke-width="6" fill="none"/>{b} stroke="#14051f" stroke-width="6" fill="none"/></g>
{a} stroke="url(#la)" stroke-width="5.2" fill="none"/>
<g transform="translate(-0.6 -0.8)">{a} stroke="#ffffff" stroke-opacity="0.6" stroke-width="1.1" fill="none"/></g>
{b} stroke="#2a0838" stroke-opacity="0.45" stroke-width="7" fill="none"/>
{b} stroke="url(#lb)" stroke-width="5.2" fill="none"/>
<g transform="translate(-0.6 -0.8)">{b} stroke="#ffffff" stroke-opacity="0.6" stroke-width="1.1" fill="none"/></g>
<g clip-path="url(#up)">
{a} stroke="#2a0838" stroke-opacity="0.45" stroke-width="7" fill="none"/>
{a} stroke="url(#la)" stroke-width="5.2" fill="none"/>
<g transform="translate(-0.6 -0.8)">{a} stroke="#ffffff" stroke-opacity="0.6" stroke-width="1.1" fill="none"/></g>
</g>
{sparkle(50, 13, 3.4)}
{sparkle(13, 50, 2.4, op=0.85)}
{sparkle(55, 44, 1.7, op=0.7)}
</svg>'''
    with open(os.path.join(TEAM_OUT, "partner.svg"), "w", encoding="utf-8") as f:
        f.write(svg)

partner()
FX["partner"] = 1

with open(RS, "w", encoding="utf-8", newline="\n") as f:
    f.write("pub fn svg(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n")
    for n in names:
        f.write(f'        "{n}" => include_bytes!("../ui/badges/tiers/{n}.svg"),\n')
    f.write("        _ => return None,\n    })\n}\n\n")
    # tens: which animation family the badge has, ones: how lively it is (0 to 2)
    FAMILY = {"age": 1, "fiber": 2, "classic": 3, "uplink": 4, "alpha": 5, "verified": 6, "partner": 7}
    f.write("/// How a badge moves. Tens pick the animation family (1 age, 2 Fiber, 3 Classic,\n/// 4 Uplink, 5 Alpha, 6 verified, 7 partner), ones how lively it is (0 to 2).\npub fn fx(id: &str) -> i32 {\n    match id {\n")
    groups = {}
    for n, v in FX.items():
        fam = FAMILY[n.split("-")[0]]
        groups.setdefault(fam * 10 + v, []).append(n)
    for k in sorted(groups):
        f.write("        " + " | ".join(f'"{n}"' for n in groups[k]) + f" => {k},\n")
    f.write("        _ => 0,\n    }\n}\n")
print(len(names), "tier badges")
