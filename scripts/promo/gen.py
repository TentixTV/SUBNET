"""Builds the showcase pictures in docs/promo (hero, social, server, chat,
profile, wallet, look) as HTML. Render each with headless Chrome at 1600x900."""
import math, random
from pathlib import Path
OUT = Path(__file__).resolve().parents[2] / "docs/promo"
ST = "../../crates/subnet-native/ui/stickers/"
BD = "../../crates/subnet-native/ui/badges/"
SS = "../screenshots/"

def stars(seed, n=34):
    r = random.Random(seed); s = []
    for _ in range(n):
        x, y = r.randint(0, 1600), r.randint(0, 900); o = r.choice([.25, .4, .55, .8]); z = r.choice([2, 2, 3, 4])
        s.append(f'<span style="left:{x}px;top:{y}px;width:{z}px;height:{z}px;opacity:{o}"></span>')
    return '<div class="stars">' + "".join(s) + "</div>"

def glows(a, b, c):
    return (f'<div class="glow" style="width:560px;height:560px;background:#ff5fa2;left:{a[0]}px;top:{a[1]}px;opacity:.5"></div>'
            f'<div class="glow" style="width:640px;height:640px;background:#5b8cff;left:{b[0]}px;top:{b[1]}px;opacity:.32"></div>'
            f'<div class="glow" style="width:460px;height:460px;background:#8b6cff;left:{c[0]}px;top:{c[1]}px;opacity:.42"></div><div class="grain"></div>')

def orbit(cx, cy, rx, ry, rot, gid, front=True, spark_at=None, op=1):
    s = (f'<svg class="orbit" style="z-index:{6 if front else 1}" viewBox="0 0 1600 900"><defs><linearGradient id="{gid}" x1="0" x2="1">'
         f'<stop offset="0" stop-color="#6a3dff" stop-opacity="0"/><stop offset=".25" stop-color="#6a3dff"/><stop offset=".7" stop-color="#b44cf2"/>'
         f'<stop offset="1" stop-color="#ff8fd8"/></linearGradient></defs><g transform="rotate({rot} {cx} {cy})" opacity="{op}">')
    if front:
        s += (f'<path d="M {cx-rx} {cy} A {rx} {ry} 0 0 0 {cx+rx} {cy}" fill="none" stroke="url(#{gid})" stroke-width="10" opacity=".18"/>'
              f'<path d="M {cx-rx} {cy} A {rx} {ry} 0 0 0 {cx+rx} {cy}" fill="none" stroke="url(#{gid})" stroke-width="3" stroke-linecap="round"/>')
    else:
        s += (f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="none" stroke="url(#{gid})" stroke-width="2" opacity=".45"/>')
    s += "</g></svg>"
    if spark_at is not None:
        a = math.radians(spark_at); r = math.radians(rot)
        ex, ey = rx * math.cos(a), ry * math.sin(a)
        x = cx + ex * math.cos(r) - ey * math.sin(r); y = cy + ex * math.sin(r) + ey * math.cos(r)
        s += spark(x - 17, y - 17, 34, 0)
        for k in range(1, 9):   # comet tail
            a2 = math.radians(spark_at + k * 2.6); e2x, e2y = rx * math.cos(a2), ry * math.sin(a2)
            x2 = cx + e2x * math.cos(r) - e2y * math.sin(r); y2 = cy + e2x * math.sin(r) + e2y * math.cos(r)
            sz = 7 - k * 0.6
            s += f'<i style="position:absolute;z-index:6;left:{x2-sz/2:.0f}px;top:{y2-sz/2:.0f}px;width:{sz:.1f}px;height:{sz:.1f}px;border-radius:50%;background:#f1e8ff;opacity:{0.9-k*0.1:.2f};box-shadow:0 0 10px #c7a8ff"></i>'
    return s

def spark(x, y, size, rot, pink=False):
    return f'<div class="spark{" pink" if pink else ""}" style="left:{x:.0f}px;top:{y:.0f}px;width:{size}px;height:{size}px;transform:rotate({rot}deg)"></div>'

def beam(x, y, w, rot):
    return f'<div class="beam" style="left:{x}px;top:{y}px;width:{w}px;transform:rotate({rot}deg)"></div>'

def sticker(src, x, y, size, rot):
    return f'<img class="sticker" src="{src}" style="left:{x}px;top:{y}px;width:{size}px;height:{size}px;transform:rotate({rot}deg)">'

def chip(x, y, rot, title, sub="", dot=None, icon=None):
    head = f'<i style="background:{dot};color:{dot}"></i>' if dot else ""
    if icon: head = f'<div class="ic">{icon}</div>'
    body = f"<div>{title}{f'<small>{sub}</small>' if sub else ''}</div>"
    return f'<div class="fchip" style="left:{x}px;top:{y}px;transform:rotate({rot}deg)">{head}{body}</div>'

def win(img, x, y, tf, origin, pos="top left"):
    return (f'<div class="win" style="width:1200px;height:850px;left:{x}px;top:{y}px;background-image:url({SS}{img});background-position:{pos};'
            f'transform:{tf};transform-origin:{origin}"></div>')

def crop(img, x, y, w, h, bp, tf, rad=16, z=5):
    return (f'<div class="crop glass" style="width:{w}px;height:{h}px;left:{x}px;top:{y}px;background-image:url({SS}{img});background-position:{bp};'
            f'border-radius:{rad}px;transform:{tf};z-index:{z}"></div>')

def copy(h1, lead, chips):
    return (f'<div class="copy"><div class="brand"><i></i>SUBNET</div><h1>{h1}</h1><p class="lead">{lead}</p>'
            f'<div class="chips">{"".join(f"<b>{c}</b>" for c in chips)}</div></div>')

LOCK = '<svg width="20" height="20" viewBox="0 0 20 20"><rect x="4" y="9" width="12" height="9" rx="2.5" fill="#fff"/><path d="M6.5 9V6.5a3.5 3.5 0 0 1 7 0V9" stroke="#fff" stroke-width="2" fill="none"/></svg>'
NOTE = '<svg width="20" height="20" viewBox="0 0 24 24"><path fill="#fff" d="M12 0C5.4 0 0 5.4 0 12s5.4 12 12 12 12-5.4 12-12S18.66 0 12 0zm5.52 17.34c-.24.36-.66.48-1.02.24-2.82-1.74-6.36-2.1-10.56-1.14-.42.12-.78-.18-.9-.54-.12-.42.18-.78.54-.9 4.56-1.02 8.52-.6 11.64 1.32.42.18.48.66.3 1.02zm1.44-3.3c-.3.42-.84.6-1.26.3-3.24-1.98-8.16-2.58-11.94-1.38-.48.12-.99-.12-1.11-.6-.12-.48.12-.99.6-1.11 4.38-1.32 9.78-.66 13.5 1.62.36.18.54.78.21 1.17zm.12-3.36C15.24 8.4 8.82 8.16 5.16 9.3c-.6.18-1.2-.18-1.38-.72-.18-.6.18-1.2.72-1.38 4.26-1.26 11.28-1.02 15.72 1.62.54.3.72 1.02.42 1.56-.3.42-1.02.6-1.56.3z"/></svg>'

def page(name, flip, body, glow):
    html = ('<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="base.css"></head>'
            f'<body class="{"flip" if flip else ""}">{glows(*glow)}{body}</body></html>')
    (OUT / f"{name}.html").write_text(html, encoding="utf-8")

R = "right center"; L = "left center"

# 1 hero: copy left, window turned away to the right, everything floats around it
page("hero", False, stars(1) + orbit(1130, 470, 640, 150, -14, "o1", front=False) + '<div class="floor"></div>'
     + copy("Dein Netz.<br>Verschlüsselt.", "v0.1.008 bringt Kategorien, ein großes Kanal-Menü, Freunde, Direktchats, Rollen mit Rechten und Spotify live. Deine Daten liegen auf deinem PC.",
            ["Freunde &amp; DMs", "Rollen &amp; Rechte", "Kanal-Menü", "Spotify live", "Zweitkonto"])
     + '<div class="stage">' + win("74-nativ-direktnachricht.png", 660, 60, "rotateY(-20deg) rotateX(7deg) rotateZ(1.5deg) scale(.8)", L)
     + crop("87-nativ-spotify-karte.png", 600, 500, 300, 150, "-8px -350px", "rotateZ(-6deg)", 18, 7)
     + crop("81-nativ-wallet-karte.png", 1080, 610, 500, 220, "-310px -118px", "rotateY(-12deg) rotateZ(5deg)", 24, 6) + "</div>"
     + orbit(1130, 470, 640, 150, -14, "o1b", spark_at=60)
     + sticker("pippa-still.png", 1400, -10, 190, 12)
     + chip(1120, 120, -4, "Ende-zu-Ende verschlüsselt", "Server lesen nicht mit", icon=LOCK)
     + spark(620, 120, 26, 10) + spark(1530, 470, 18, 0, True) + spark(980, 830, 22, 20) + beam(700, 40, 380, -12),
     ((980, -200), (1150, 520), (-120, 560)))

# 2 social: flipped, window turned to the left
page("social", True, stars(2) + orbit(470, 460, 470, 150, 12, "o2", front=False) + '<div class="floor" style="left:-100px;right:700px"></div>'
     + copy("Freunde,<br>ganz nah.", "Freunde per SUBNET-ID oder Name, Direktchats mit Profil daneben, Mitglieder nach Status sortiert und was gerade läuft, von Spotify bis zum Spiel. Live auch bei den anderen.",
            ["Online zuerst", "Gerade aktiv", "Spotify für alle", "Fiber schenken"])
     + '<div class="stage" style="perspective-origin:30% 50%">' + win("87-nativ-spotify-karte.png", -300, 50, "rotateY(20deg) rotateX(6deg) rotateZ(-1.5deg) scale(.8)", R)
     + crop("87-nativ-spotify-karte.png", 560, 520, 330, 140, "-860px -200px", "rotateZ(5deg) scale(1.15)", 18, 7) + "</div>"
     + orbit(470, 460, 470, 150, 12, "o2b", spark_at=130)
     + chip(80, 80, -5, "Test hört Funkstille", "Polarlicht · 0:21 / 3:20", icon=NOTE)
     + chip(660, 250, 4, "T3x ist online", "seit 3 Tagen befreundet", dot="#3ddc84")
     + sticker(ST + "orbi-verliebt.svg", 760, 640, 170, -10)
     + spark(90, 700, 26, 15, True) + spark(860, 110, 20, 0) + beam(40, 860, 420, -6),
     ((-200, -150), (300, 560), (1200, 500)))

# 3 server: copy left, window steeper, role chips spill out
page("server", False, stars(3) + '<div class="floor"></div>'
     + copy("Dein Server,<br>deine Regeln.", "Kategorien zum Einklappen, ein Rechtsklick-Menü mit allem, Rollen mit Rangfolge und Rechte pro Kanal. Kick und Bann nur mit Begründung, alles steht im Audit-Log.",
            ["Kategorien", "Kanal-Menü", "@everyone", "Administrator", "Audit-Log"])
     + '<div class="stage">' + win("78-nativ-rollen.png", 700, 110, "rotateY(-24deg) rotateX(4deg) rotateZ(-2deg) scale(.76)", L)
     + crop("93-nativ-kanal-menue.png", 640, 200, 520, 560, "-128px -250px", "rotateZ(-4deg) scale(.95)", 16, 7)
     + crop("77-nativ-kanal-rechte.png", 1060, 600, 520, 230, "-450px -300px", "rotateY(-10deg) rotateZ(4deg)", 18, 6) + "</div>"
     + orbit(1150, 430, 560, 130, 10, "o3", spark_at=40)
     + chip(1260, 60, 5, "Administrator", "kann alles", dot="#ffb547")
     + chip(1330, 170, -3, "Moderator", "kicken, bannen", dot="#8b6cff")
     + sticker(ST + "orbi-cool.svg", 540, 690, 150, -12)
     + spark(1500, 380, 22, 10, True) + spark(880, 70, 24, 0) + beam(1000, 880, 420, -8),
     ((1000, -200), (1100, 560), (-150, 520)))

# 4 chat: flipped, stickers burst out of the window
page("chat", True, stars(4) + '<div class="floor" style="left:-100px;right:700px"></div>'
     + copy("Mehr sagen<br>als Worte.", "GIFs, Sticker und über 500 Emojis in einem Fenster. Dazu Geschenke mit Konfetti, Formatierung und leises Tippen.",
            ["GIF-Favoriten", "Pippa-Sticker", "Emoji-Suche", "Fiber verschenken"])
     + '<div class="stage" style="perspective-origin:30% 50%">' + win("71-nativ-geschenk-im-chat.png", -320, 70, "rotateY(18deg) rotateX(-4deg) rotateZ(2deg) scale(.8)", R)
     + crop("88-nativ-pippa-sticker.png", 520, 250, 420, 430, "-455px -270px", "rotateY(14deg) rotateZ(-5deg)", 18, 6) + "</div>"
     + orbit(460, 480, 480, 160, -10, "o4", spark_at=110)
     + sticker(ST + "orbi-party.svg", 700, 30, 190, 14) + sticker(ST + "orbi-lol.svg", 40, 640, 180, -14)
     + sticker(ST + "orbi-wow.svg", 740, 700, 150, 10)
     + chip(70, 70, -6, "GIF", "Favoriten mit Stern", dot="#ff7fd6")
     + spark(640, 70, 22, 0, True) + spark(900, 420, 26, 20) + spark(300, 830, 18, 0) + beam(100, 30, 460, 8),
     ((-150, -180), (200, 560), (1200, 540)))

# 5 profile: copy left, window tilted the other way round, badges float
page("profile", False, stars(5) + '<div class="floor"></div>'
     + copy("Dein Profil,<br>deine Art.", "Ein Status, den du selbst zeichnest, Abzeichen mit Stufen, GIF-Profilbilder für alle und dein Spotify-Song mit Cover und Zeitleiste.",
            ["Status-Studio", "46 Abzeichen", "Spotify live", "Pronomen und Bio"])
     + '<div class="stage">' + win("51-nativ-status-studio.png", 690, 80, "rotateY(-16deg) rotateX(-5deg) rotateZ(2.5deg) scale(.8)", L)
     + crop("87-nativ-spotify-karte.png", 1240, 260, 300, 640, "-8px -130px", "rotateY(-18deg) rotateZ(-4deg) scale(.86)", 22, 7) + "</div>"
     + orbit(1100, 470, 600, 140, -18, "o5", spark_at=150)
     + sticker(BD + "founder.svg", 610, 110, 110, -14) + sticker(BD + "alpha.svg", 1170, 20, 96, 10)
     + sticker(BD + "bughunter3.svg", 620, 700, 100, 8) + sticker(BD + "verified.svg", 1500, 760, 80, -8)
     + spark(980, 830, 24, 0, True) + spark(1540, 200, 20, 15) + beam(760, 40, 360, 6),
     ((1050, -220), (1150, 540), (-120, 560)))

# 6 wallet: flipped, the card flies out big
page("wallet", True, stars(6) + '<div class="floor" style="left:-100px;right:700px"></div>'
     + copy("Ein Konto.<br>Oder zwei.", "Die Wallet-Karte zeigt Guthaben und Kontonummer. Mit Fiber gibt es ein Zweitkonto, das sich Guthaben und Aufgaben mit dem Hauptkonto teilt.",
            ["Animierte Karte", "Geschenkcodes", "Zweitkonto", "Zusammenführen"])
     + '<div class="stage" style="perspective-origin:30% 50%">' + win("81-nativ-wallet-karte.png", -280, 90, "rotateY(22deg) rotateX(5deg) rotateZ(-2deg) scale(.78)", R)
     + crop("81-nativ-wallet-karte.png", 300, 160, 560, 240, "-310px -118px", "perspective(1200px) rotateY(16deg) rotateX(8deg) rotateZ(-8deg) scale(1.12)", 26, 8)
     + crop("80-nativ-konten.png", 520, 560, 440, 250, "-360px -250px", "rotateZ(5deg)", 18, 7) + "</div>"
     + orbit(460, 430, 470, 140, 16, "o6", spark_at=25)
     + sticker(ST + "orbi-geschenk.svg", 40, 600, 190, -10)
     + chip(120, 80, -4, "22,21 €", "Guthaben, wieder da", dot="#3ddc84")
     + spark(880, 120, 26, 0, True) + spark(260, 840, 20, 10) + beam(80, 470, 380, -10),
     ((-150, -160), (250, 560), (1150, 520)))

# 7 look: copy left, dark and light window fanned out
page("look", False, stars(7) + '<div class="floor"></div>'
     + copy("Sieht gut aus.<br>Klingt gut.", "Zwölf Farbthemen, ein Startsound mit Pling, ruhige eigene Sounds und eine Rauschunterdrückung, die komplett auf deinem PC läuft.",
            ["12 Themen", "Rauschfilter", "Mikrofontest", "Eigene Sounds"])
     + '<div class="stage">' + win("74-nativ-direktnachricht.png", 760, 40, "rotateY(-14deg) rotateZ(6deg) scale(.66)", L)
     + win("59-nativ-farbthemen.png", 640, 150, "rotateY(-20deg) rotateX(5deg) rotateZ(-3deg) scale(.74)", L)
     + crop("64-nativ-mikrofon.png", 1020, 600, 540, 250, "-305px -478px", "rotateY(-10deg) rotateZ(4deg)", 18, 7) + "</div>"
     + orbit(1120, 500, 600, 140, -8, "o7", spark_at=75)
     + sticker(ST + "orbi-hallo.svg", 1420, 20, 170, 12)
     + chip(1180, 60, -5, "Sakura", "eins von zwölf Themen", dot="#ff8fd8")
     + spark(640, 90, 24, 0) + spark(1540, 560, 20, 10, True) + beam(700, 880, 420, -6),
     ((1000, -200), (1100, 560), (-150, 520)))

# 8 update v0.2.000: the badges climb in an arc, the call dock flies out
nums = [("age-6", 600, 610, 86, -12), ("age-8", 655, 470, 92, -6), ("age-9", 760, 360, 98, 4), ("age-10", 900, 290, 104, 8),
        ("age-11", 1050, 260, 108, -4), ("age-12", 1200, 270, 112, 6), ("age-13", 1340, 320, 116, -8), ("age-14", 1460, 410, 118, 5)]
ups = [("uplink-3", 1250, 650, 92, -10), ("uplink-7", 1360, 600, 104, 6), ("uplink-10", 1470, 560, 112, -4)]
page("update", False, stars(8) + orbit(1100, 520, 620, 170, -12, "o8", front=False) + '<div class="floor"></div>'
     + copy("Reinhören.<br>Aufsteigen.", "v0.2.000 bringt Sprachkanäle mit Soundboard, einen Spotify-Player unten links, Abzeichen mit Fortschritt, Zahlen für jedes Jahr, Uplinks in 13 Farben und einen Status mit Emoji.",
            ["Sprachkanäle", "Spotify-Player", "Abzeichen-Fortschritt", "Uplinks", "Status mit Emoji"])
     + '<div class="stage">' + win("94-nativ-abzeichen-fortschritt.png", 720, 90, "rotateY(-18deg) rotateX(5deg) rotateZ(2deg) scale(.74)", L)
     + crop("96-nativ-sprachkanal.png", 600, 470, 330, 330, "0px -520px", "rotateY(10deg) rotateZ(-5deg)", 18, 7) + "</div>"
     + orbit(1100, 520, 620, 170, -12, "o8b", spark_at=95)
     + "".join(sticker(BD + "tiers/" + n + ".svg", x, y, z, r) for n, x, y, z, r in nums[:2])
     + "".join(sticker(BD + "tiers/" + n + ".svg", x, y, z, r) for n, x, y, z, r in [("age-15", 1440, 40, 130, 8), ("age-16", 1290, 110, 120, -10)])
     + "".join(sticker(BD + "tiers/" + n + ".svg", x, y, z, r) for n, x, y, z, r in ups)
     + sticker(BD + "partner.svg", 640, 120, 96, -8)
     + chip(1040, 790, -3, "Sprachchat verbunden", "Lounge / Kais Gaming", dot="#3ddc84")
     + spark(980, 60, 24, 0, True) + spark(1560, 470, 20, 10) + spark(560, 420, 18, 0) + beam(760, 880, 420, -6),
     ((1000, -200), (1100, 560), (-150, 520)))
print("ok")
