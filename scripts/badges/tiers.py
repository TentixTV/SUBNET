"""Draws the tier badges (account age, Fiber, Fiber Classic, Uplinks) as SVG
into crates/subnet-native/ui/badges/tiers and writes src/tier_art.rs, which
embeds them in the app.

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


def badge(name, outer, inner, rim, core, glow, glyph, back="", front=""):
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
    with open(os.path.join(OUT, name + ".svg"), "w", encoding="utf-8") as f:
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
}

def mat(m):
    return M[m]

names = []

# ---------------------------------------------------------------- account age, 16 tiers
AGE = [
    ("bronze", circle(27), circle(20.5), g_spark, 0),
    ("bronze", poly(6, 28.5), poly(6, 21.5), g_flame, 0),
    ("bronze", poly(8, 28.5, -90 + 22.5), circle(20.5), g_comet, 0),
    ("silver", circle(27.5), circle(20.5), g_moon, 0),
    ("silver", poly(6, 29), poly(6, 22), g_cloud, 0),
    ("silver", star(8, 29.5, 26, -90 + 22.5), circle(21), g_star, 0),
    ("gold", poly(8, 29, -90 + 22.5), circle(21), g_twin, 0),
    ("gold", star(10, 29.5, 26), circle(21), g_pulsar, 0),
    ("gold", star(12, 30, 26), circle(21), g_quasar, 1),
    ("violet", star(8, 30, 25), circle(21), g_nova, 1),
    ("violet", star(12, 30.5, 25.5), circle(21), g_super, 1),
    ("violet", star(16, 30.5, 26.5), circle(21.5), g_galaxy, 2),
    ("aurora", star(12, 30.5, 25.5), circle(21.5), g_cluster, 2),
    ("aurora", star(16, 31, 26.5), circle(21.5), g_ring, 2),
    ("opal", star(16, 31, 25.5), circle(21.5), g_hole, 3),
    ("opal", star(24, 31, 27), circle(21.5), g_inf, 3),
]
for i, (m, outer, inner, glyph, sp) in enumerate(AGE):
    rim, core, glow = mat(m)
    back = rays(12, glow, 0.16) if i >= 8 else ""
    front = "".join([sparkle(50, 12, 3.6), sparkle(13, 50, 2.4, op=0.8), sparkle(52, 46, 2.2, op=0.7)][:sp])
    names.append(badge(f"age-{i+1}", outer, inner, rim, core, glow, glyph(), back, front))

# ---------------------------------------------------------------- Fiber tenure, 8 tiers
FIB = ["bronze", "silver", "gold", "platinum", "diamond", "emerald", "ruby", "opal"]
for i, m in enumerate(FIB):
    rim, core, glow = mat(m)
    outer = poly(4, 29.5) if i < 3 else (star(4, 30.5, 24) if i < 5 else star(8, 30.5, 25.5, -90))
    inner = poly(4, 22.5) if i < 5 else circle(20.5)
    back = rays(8, glow, 0.14 + 0.02 * i) if i >= 3 else ""
    front = sparkle(50, 13, 3.4) + (sparkle(14, 49, 2.4, op=0.8) if i >= 5 else "")
    names.append(badge(f"fiber-{i+1}", outer, inner, rim, core, glow, g_fiber(), back, front))

# ---------------------------------------------------------------- Fiber Classic, 2 badges
rim, core, glow = mat("cyan")
names.append(badge("classic-1", rounded(26.5, 9), rounded(20, 6.5), rim, core, glow, g_fiber(2.3), "", sparkle(50, 13, 3.2)))
rim, core, glow = mat("silver")
names.append(badge("classic-2", rounded(26.5, 9), rounded(20, 6.5), rim, ("#06142a", "#1d5c9a"), "#7fd0ff", g_fiber(2.3),
                   laurel("#ffd97a"), sparkle(50, 12, 3.6) + sparkle(14, 14, 2.4, op=0.85)))

# ---------------------------------------------------------------- Uplink tenure, 13 tiers (1 to 48 months)
UPL = ["pink", "pink", "pink", "orchid", "orchid", "orchid", "violet", "violet", "cyan", "cyan", "aurora", "aurora", "opal"]
for i, m in enumerate(UPL):
    rim, core, glow = mat(m)
    if i < 3:
        outer, inner = poly(6, 28.5), poly(6, 21.5)
    elif i < 6:
        outer, inner = poly(6, 29.5, -60), poly(6, 22, -60)
    elif i < 9:
        outer, inner = star(6, 30.5, 25, -90), poly(6, 21.5)
    else:
        outer, inner = star(12, 31, 26), circle(21.5)
    back = rays(12, glow, 0.16) if i >= 9 else ""
    front = pips(i % 3 + 1 if i < 12 else 3, rim[0]) + (sparkle(50, 12, 3.4) if i >= 6 else "")
    names.append(badge(f"uplink-{i+1}", outer, inner, rim, core, glow, g_uplink(i * 0.15), back, front))

with open(RS, "w", encoding="utf-8", newline="\n") as f:
    f.write("pub fn svg(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n")
    for n in names:
        f.write(f'        "{n}" => include_bytes!("../ui/badges/tiers/{n}.svg"),\n')
    f.write("        _ => return None,\n    })\n}\n")
print(len(names), "badges")
