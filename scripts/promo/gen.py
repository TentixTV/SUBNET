"""Builds the README pictures in docs/readme from the app screenshots in docs/readme/app.
Run: py scripts/promo/gen.py [name ...]   (needs Chrome and Pillow)"""
import math, random, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "docs/readme"
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
BD = (ROOT / "crates/subnet-native/ui/badges").as_uri() + "/"
SS = (OUT / "app").as_uri() + "/"
PAGES = {}

def stars(seed, n=34):
    r = random.Random(seed); s = []
    for _ in range(n):
        x, y = r.randint(0, 1600), r.randint(0, 900); o = r.choice([.25, .4, .55, .8]); z = r.choice([2, 2, 3, 4])
        s.append(f'<span style="left:{x}px;top:{y}px;width:{z}px;height:{z}px;opacity:{o}"></span>')
    return '<div class="stars">' + "".join(s) + "</div>"

def glows(a, b, c, cols=("#ff5fa2", "#5b8cff", "#8b6cff")):
    return "".join(f'<div class="glow" style="width:{w}px;height:{w}px;background:{k};left:{p[0]}px;top:{p[1]}px;opacity:{o}"></div>'
                   for p, w, o, k in ((a, 560, .5, cols[0]), (b, 640, .32, cols[1]), (c, 460, .42, cols[2]))) + '<div class="grain"></div>'

def spark(x, y, size, rot=0, pink=False):
    return f'<div class="spark{" pink" if pink else ""}" style="left:{x:.0f}px;top:{y:.0f}px;width:{size}px;height:{size}px;transform:rotate({rot}deg)"></div>'

def orbit(cx, cy, rx, ry, rot, gid, front=True, spark_at=None):
    s = (f'<svg class="orbit" style="z-index:{6 if front else 1}" viewBox="0 0 1600 900"><defs><linearGradient id="{gid}" x1="0" x2="1">'
         f'<stop offset="0" stop-color="#6a3dff" stop-opacity="0"/><stop offset=".25" stop-color="#6a3dff"/><stop offset=".7" stop-color="#b44cf2"/>'
         f'<stop offset="1" stop-color="#ff8fd8"/></linearGradient></defs><g transform="rotate({rot} {cx} {cy})">')
    if front:
        arc = f'<path d="M {cx-rx} {cy} A {rx} {ry} 0 0 0 {cx+rx} {cy}" fill="none" stroke="url(#{gid})"'
        s += f'{arc} stroke-width="10" opacity=".18"/>{arc} stroke-width="3" stroke-linecap="round"/>'
    else:
        s += f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="none" stroke="url(#{gid})" stroke-width="2" opacity=".45"/>'
    s += "</g></svg>"
    if spark_at is not None:
        r = math.radians(rot)
        def at(deg):
            a = math.radians(deg); ex, ey = rx * math.cos(a), ry * math.sin(a)
            return cx + ex * math.cos(r) - ey * math.sin(r), cy + ex * math.sin(r) + ey * math.cos(r)
        x, y = at(spark_at); s += spark(x - 17, y - 17, 34)
        for k in range(1, 9):   # comet tail
            x, y = at(spark_at + k * 2.6); z = 7 - k * 0.6
            s += f'<i style="position:absolute;z-index:6;left:{x-z/2:.0f}px;top:{y-z/2:.0f}px;width:{z:.1f}px;height:{z:.1f}px;border-radius:50%;background:#f1e8ff;opacity:{0.9-k*0.1:.2f};box-shadow:0 0 10px #c7a8ff"></i>'
    return s

def pippa(mood, x, y, size, rot=0):
    return img((OUT / f"pippa-{mood}.png").as_uri(), x, y, size, rot)

def badge(name, x, y, size, rot=0):
    return img(BD + name, x, y, size, rot)

def img(src, x, y, size, rot):
    return f'<img class="sticker" src="{src}" style="left:{x}px;top:{y}px;width:{size}px;height:{size}px;object-fit:contain;transform:rotate({rot}deg)">'

def chip(x, y, rot, title, sub="", dot=None, icon=None):
    head = f'<div class="ic">{icon}</div>' if icon else f'<i style="background:{dot};color:{dot}"></i>'
    return (f'<div class="fchip" style="left:{x}px;top:{y}px;transform:rotate({rot}deg)">{head}<div>{title}'
            + (f"<small>{sub}</small>" if sub else "") + "</div></div>")

def win(name, x, y, tf, origin):
    return (f'<div class="win" style="width:1200px;height:850px;left:{x}px;top:{y}px;background-image:url({SS}{name}.png);'
            f'transform:{tf};transform-origin:{origin}"></div>')

def crop(name, box, x, y, k, tf, rad=18, z=7):
    """Cuts box (x, y, w, h in app pixels) out of a screenshot and lays it on the page, k times as large."""
    bx, by, w, h = box
    return (f'<div class="crop glass" style="left:{x}px;top:{y}px;width:{w*k:.0f}px;height:{h*k:.0f}px;background-image:url({SS}{name}.png);'
            f'background-size:{1200*k:.0f}px auto;background-position:{-bx*k:.0f}px {-by*k:.0f}px;border-radius:{rad}px;transform:{tf};z-index:{z}"></div>')

def copy(h1, lead, chips):
    return (f'<div class="copy"><div class="brand"><i></i>SUBNET</div><h1>{h1}</h1><p class="lead">{lead}</p>'
            f'<div class="chips">{"".join(f"<b>{c}</b>" for c in chips)}</div></div>')

LOCK = '<svg width="20" height="20" viewBox="0 0 20 20"><rect x="4" y="9" width="12" height="9" rx="2.5" fill="#fff"/><path d="M6.5 9V6.5a3.5 3.5 0 0 1 7 0V9" stroke="#fff" stroke-width="2" fill="none"/></svg>'
R, L = "right center", "left center"
FLOOR, FLOOR_L = '<div class="floor"></div>', '<div class="floor" style="left:-100px;right:700px"></div>'
STAGE, STAGE_L = '<div class="stage">', '<div class="stage" style="perspective-origin:30% 50%">'
RIGHT, LEFT = ((980, -200), (1150, 520), (-120, 560)), ((-150, -180), (250, 560), (1180, 520))

def page(name, body, glow, flip=False, css="", cols=None):
    PAGES[name] = ('<!doctype html><html><head><meta charset="utf-8">'
                   f'<link rel="stylesheet" href="{(HERE / "base.css").as_uri()}"><link rel="stylesheet" href="{(HERE / "info.css").as_uri()}"><style>{css}</style></head>'
                   f'<body class="{"flip" if flip else ""}">{glows(*glow, *([cols] if cols else []))}{body}</body></html>')

# App pictures: copy on one side, the window turned away on the other, details float around it
page("hero", stars(1) + orbit(1130, 470, 640, 150, -14, "a", front=False) + FLOOR
     + copy("Dein Chat.<br>Deine Leute.", "Nachrichten, Server, Anrufe und ganz viel Persönlichkeit. Was du schreibst, wird auf deinem PC verschlüsselt, bevor es losfliegt.",
            ["Direktchats", "Server", "Anrufe", "51 Abzeichen", "16 Themen"])
     + STAGE + win("direktchat", 690, 50, "rotateY(-20deg) rotateX(7deg) rotateZ(1.5deg) scale(.8)", L)
     + crop("freunde", (936, 780, 246, 50), 590, 590, 1.5, "rotateZ(-6deg)")
     + "</div>" + orbit(1130, 470, 640, 150, -14, "b", spark_at=60)
     + pippa("hallo", 1270, 560, 330, 6) + badge("tiers/fiber-6.png", 1440, 40, 110, 10) + badge("tiers/age-3.png", 690, 60, 100, -10)
     + chip(1080, 80, -4, "Ende-zu-Ende verschlüsselt", "deine Nachrichten, nur für euch", icon=LOCK)
     + spark(620, 190, 26, 10) + spark(1530, 400, 18, 0, True) + spark(980, 830, 22, 20), RIGHT)

page("freunde", stars(2) + orbit(470, 460, 470, 150, 12, "a", front=False) + FLOOR_L
     + copy("Freunde,<br>ganz nah.", "Wer ist da, wer spielt was, wer hört was? Direktchats, Gruppen und Anrufe liegen einen Klick weiter, das Profil gleich daneben.",
            ["Gerade aktiv", "Anrufe mit Video", "Gruppen", "Großes Profil", "Nickname und Notiz"])
     + STAGE_L + win("freunde", -300, 50, "rotateY(20deg) rotateX(6deg) rotateZ(-1.5deg) scale(.8)", R)
     + crop("mitglied", (617, 80, 338, 520), 655, 465, .78, "rotateY(8deg) rotateZ(4deg)", 22) + "</div>"
     + orbit(470, 460, 470, 150, 12, "b", spark_at=130)
     + chip(80, 70, -5, "Luna hört Musik", "Mondlicht auf Kassette", dot="#3ddc84") + pippa("verliebt", 30, 590, 270, -8)
     + spark(330, 840, 26, 15, True) + spark(880, 150, 20), LEFT, True)

page("server", stars(3) + FLOOR
     + copy("Dein Server,<br>deine Regeln.", "Kategorien, Rollen mit eigenen Farben, Rechte pro Kanal und eine AutoMod, die aufpasst, wenn du schläfst. Alle Mitglieder sehen dasselbe, auf jedem PC.",
            ["Rollen", "AutoMod", "Audit-Log", "Einladungslinks", "Sprachkanäle"])
     + STAGE + win("server", 700, 70, "rotateY(-22deg) rotateX(4deg) rotateZ(-2deg) scale(.78)", L)
     + crop("kanalmenue", (91, 271, 270, 494), 625, 330, .98, "rotateZ(-5deg)")
     + crop("rollen", (303, 155, 770, 335), 1010, 540, .74, "rotateY(-10deg) rotateZ(3deg)", 18, 6) + "</div>"
     + orbit(1150, 430, 560, 130, 10, "a", spark_at=40)
     + badge("verified.png", 1440, 60, 120, 8) + badge("partner.png", 660, 130, 110, -10) + pippa("cool", 1330, 310, 230, 8)
     + spark(1540, 250, 22, 10, True) + spark(880, 70, 24), RIGHT)

page("chat", stars(4) + FLOOR_L
     + copy("Mehr sagen<br>als Worte.", "Pippa tanzt, lacht und schmollt in 12 bewegten Stickern. Dazu GIFs, über 500 Emojis, eigene Emojis und Geschenke, aus denen Pippa springt.",
            ["Pippa-Sticker", "GIF-Favoriten", "Antworten", "Reaktionen", "Geschenke"])
     + STAGE_L + win("direktchat", -330, 70, "rotateY(18deg) rotateX(-4deg) rotateZ(2deg) scale(.8)", R)
     + crop("sticker", (334, 181, 488, 497), 455, 300, .98, "rotateY(10deg) rotateZ(-5deg)") + "</div>"
     + orbit(460, 480, 480, 160, -10, "a", spark_at=110)
     + pippa("party", 680, 5, 270, 10) + pippa("lol", 10, 600, 270, -10) + pippa("wuetend", 60, 40, 210, -8)
     + spark(640, 70, 22, 0, True) + spark(930, 420, 22, 20) + spark(330, 830, 18), LEFT, True)

TIERS = [("fiber-2", 650, 70, 110, -12), ("fiber-4", 790, 20, 120, -4), ("fiber-7", 1330, 10, 125, 6), ("fiber-8", 1460, 90, 125, 12)]
page("profil", stars(5) + orbit(1100, 470, 600, 140, -18, "a", front=False) + FLOOR
     + copy("Dein Profil,<br>deine Art.", "Banner, GIF-Bild, Board mit Lieblingsspielen und ein Status, den du selbst zeichnest. Dazu Abzeichen, die mit dir wachsen und leuchten.",
            ["51 Abzeichen", "Status-Studio", "Board", "Musik live", "Verknüpfungen"])
     + STAGE + win("abzeichen-stufen", 690, 80, "rotateY(-16deg) rotateX(-3deg) rotateZ(2deg) scale(.8)", L)
     + crop("profil", (9, 158, 338, 416), 650, 440, 1.05, "rotateY(8deg) rotateZ(-5deg)", 22) + "</div>"
     + orbit(1100, 470, 600, 140, -18, "b", spark_at=45)
     + "".join(badge(f"tiers/{n}.png", x, y, z, r) for n, x, y, z, r in TIERS)
     + badge("tiers/age-10.png", 1420, 610, 170, 6) + badge("tiers/uplink-9.png", 1300, 730, 130, -8)
     + spark(1080, 840, 24, 0, True) + spark(1540, 330, 20, 15), RIGHT)

page("fiber", stars(6) + orbit(460, 430, 480, 150, 14, "a", front=False) + FLOOR_L
     + copy("Fiber.<br>Danke sagen.", "Alles Wichtige bleibt gratis. Wer SUBNET unterstützen will, bekommt 150 eigene Emojis, ein Zweitkonto und ein Abzeichen in neun Stufen. Oder verschenkt es.",
            ["Eigene Emojis", "Neun Stufen", "Zweitkonto", "Verschenken"])
     + STAGE_L + win("fiber", -300, 50, "rotateY(20deg) rotateX(5deg) rotateZ(-2deg) scale(.8)", R)
     + crop("fiber2", (358, 378, 806, 240), 330, 585, .78, "rotateY(8deg) rotateZ(-3deg)", 20) + "</div>"
     + orbit(460, 430, 480, 150, 14, "b", spark_at=25)
     + pippa("geschenk", 640, 40, 290, 8) + badge("tiers/fiber-9.png", 60, 60, 150, -10) + badge("fiber-lifetime.png", 90, 690, 150, 8)
     + spark(250, 110, 26, 0, True) + spark(900, 500, 22, 10), LEFT, True, cols=("#ff4fb0", "#7a5cff", "#b44cf2"))

page("wallet", stars(7) + FLOOR
     + copy("Schenken<br>leicht gemacht.", "Guthaben aufladen mit Code, Fiber für einen Monat oder ein Jahr verschenken, mit eigener Nachricht und Konfetti. Nicht eingelöst? Einfach zurücknehmen.",
            ["Wallet-Karte", "Geschenkcodes", "Konfetti", "Sternenregen"])
     + STAGE + win("geschenk", 690, 60, "rotateY(-18deg) rotateX(5deg) rotateZ(2deg) scale(.78)", L)
     + crop("wallet", (317, 130, 782, 222), 590, 590, .74, "perspective(1200px) rotateY(12deg) rotateZ(-6deg)", 22) + "</div>"
     + orbit(1130, 470, 600, 140, -10, "a", spark_at=70)
     + pippa("danke", 1290, 560, 290, 8) + pippa("geschenk", 640, 10, 220, -8)
     + spark(900, 60, 24, 0, True) + spark(1540, 480, 20, 10), RIGHT)

page("look", stars(8) + FLOOR_L
     + copy("Sieht gut aus.<br>Klingt gut.", "Sechzehn Farbthemen, Sounds wie aus einem echten Raum und eine Rauschunterdrückung, die Lüfter und Tastatur direkt auf deinem PC wegfiltert.",
            ["16 Themen", "Rauschfilter", "Soundboard", "Mikrofontest"])
     + STAGE_L + win("synthwave", -290, 0, "rotateY(14deg) rotateZ(-7deg) scale(.72)", R)
     + win("darstellung", -400, 190, "rotateY(20deg) rotateX(5deg) rotateZ(3deg) scale(.76)", R) + "</div>"
     + orbit(460, 500, 490, 140, -8, "a", spark_at=75) + pippa("daumen", 680, 560, 290, 8)
     + chip(80, 80, -5, "Zuckerwatte", "eins von sechzehn Themen", dot="#ff8fd8") + spark(700, 60, 24) + spark(60, 560, 20, 10, True), LEFT, True)

# Info pictures
def info(name, seed, title, sub, css, body, mood, orb):
    page(name, stars(seed) + orbit(*orb, "a", front=False) + orbit(*orb, "b", spark_at=90) + pippa(mood, 1300, 10, 270, 8)
         + spark(1230, 70, 28, 0, True) + spark(60, 330, 20, 10)
         + f'<div class="wrap"><div class="top"><div><div class="brand"><i></i>SUBNET</div><h2 style="margin-top:18px">{title}</h2><p class="sub">{sub}</p></div></div>{body}</div>',
         ((900, -180), (1100, 520), (-120, 560)), css=css + ".orbit{z-index:1!important}")

info("schutz", 9, "So bleibt dein Chat bei dir", "Deine Nachrichten werden auf deinem PC verschlüsselt und erst beim Empfänger wieder lesbar. Sie gehören zu deinem Konto.", """
.row{flex:1;display:grid;grid-template-columns:1fr 320px 1fr;align-items:center}
.pc{padding:34px}.pc h3{font-size:28px;font-weight:800;margin-bottom:6px}.who{font-size:16px;color:#b9acdb;margin-bottom:22px}
.it{display:flex;align-items:center;gap:14px;padding:13px 16px;border-radius:14px;background:rgba(255,255,255,.07);margin-top:10px;font-size:19px;font-weight:600}
.it i{width:12px;height:12px;border-radius:4px;background:linear-gradient(135deg,#ff7fd6,#8b6cff);box-shadow:0 0 12px #ff7fd6}
.mid{display:flex;flex-direction:column;align-items:center;gap:22px;font-weight:700;font-size:18px;text-align:center}.mid small{display:block;font-size:15px;color:#b9acdb;font-weight:600;line-height:1.5;margin-top:6px;max-width:250px}
.srv{width:96px;height:96px;border-radius:28px;display:flex;align-items:center;justify-content:center;background:linear-gradient(135deg,#ff7fd6,#8b6cff);box-shadow:0 0 50px rgba(180,76,242,.7);transform:rotate(-6deg)}.srv svg{width:52px;height:52px}
.line{width:100%;height:4px;border-radius:2px;background:linear-gradient(90deg,#8b6cff,#ff7fd6,#8b6cff);box-shadow:0 0 18px #c58bff}
.row>.card:first-child{transform:perspective(1400px) rotateY(12deg)}.row>.card:last-child{transform:perspective(1400px) rotateY(-12deg)}.foot{margin-top:30px;font-size:18px;color:#c9bde8}""",
     '<div class="row"><div class="card pc"><h3>Dein PC</h3><div class="who">hier wird verschlüsselt</div>'
     + "".join(f'<div class="it"><i></i>{t}</div>' for t in ("Dein privater Schlüssel", "Dein Chatverlauf", "Deine Einstellungen", "Rauschfilter und Link-Schutz"))
     + f'</div><div class="mid"><div class="srv">{LOCK}</div><div>SUBNET-Server<small>kennt dein Konto, deine Freunde und dein Profil, und bewahrt deine Chats auf, kann sie aber nicht lesen</small></div><div class="line"></div></div>'
     '<div class="card pc"><h3>PC deiner Freunde</h3><div class="who">hier wird wieder lesbar</div>'
     + "".join(f'<div class="it"><i></i>{t}</div>' for t in ("Ihr privater Schlüssel", "Ihr Chatverlauf", "Ihre Einstellungen", "Rauschfilter und Link-Schutz"))
     + '</div></div><div class="foot">X25519 und ChaCha20-Poly1305 für Nachrichten, Argon2id für Passwörter, Ed25519 für Updates, Codes und Abzeichen</div>', "wow", (800, 600, 700, 120, -4))

NUM = [("51", "Abzeichen", "Team, Alter, Fiber, Uplinks und Bug Hunter"), ("12", "Pippa-Sticker", "alle bewegt, alle kostenlos"), ("500+", "Emojis", "mit deutscher Suche, dazu eigene"),
       ("16", "Farbthemen", "vier davon leben im Hintergrund"), ("16", "Rechte", "in fünf Gruppen, jedes erklärt"), ("5", "Status", "einer davon selbst gezeichnet"),
       ("58", "Versionen", "seit dem Start am 9.12.2026"), ("50k", "Zeilen Code", "fast alles in Rust und Slint")]
info("zahlen", 10, "SUBNET in Zahlen", "Stand v0.4.055, mitten in der Alpha.", """
.grid{display:grid;grid-template-columns:repeat(4,1fr);gap:22px;flex:1}.card{padding:28px 30px 26px;display:flex;flex-direction:column;justify-content:space-between}
.n{font-size:72px;font-weight:800;letter-spacing:-.03em;line-height:1;background:linear-gradient(135deg,#fff 0%,#e3c8ff 60%,#ff9fdc 100%);-webkit-background-clip:text;color:transparent}
.l{font-size:21px;font-weight:700}.d{font-size:16px;color:#c3b6e4;margin-top:6px;line-height:1.4}.card:nth-child(odd){transform:rotate(-1.4deg) translateY(6px)}.card:nth-child(even){transform:rotate(1.2deg) translateY(-6px)}
.card:first-child{background:linear-gradient(140deg,rgba(139,108,255,.4),rgba(255,95,162,.25))}""",
     '<div class="grid">' + "".join(f'<div class="card"><div class="n">{n}</div><div><div class="l">{l}</div><div class="d">{d}</div></div></div>' for n, l, d in NUM) + "</div>", "party", (800, 560, 860, 180, 8))

RIGHTS = [("Allgemein", "#c9b5ff", "Was die Rolle am Server selbst darf.", ["Kanäle ansehen", "Kanäle verwalten", "Rollen verwalten", "Server verwalten", "Audit-Log ansehen", "Einladungen erstellen"]),
          ("Mitglieder", "#ffb3d9", "Wie die Rolle mit anderen umgehen darf.", ["Mitglieder kicken", "Mitglieder bannen"]),
          ("Textkanäle", "#9fd6ff", "Was die Rolle beim Schreiben darf.", ["Nachrichten senden", "Dateien anhängen", "@everyone erwähnen", "Nachrichten verwalten"]),
          ("Sprachkanäle", "#9ff0c8", "Was die Rolle in Sprachkanälen darf.", ["Beitreten", "Sprechen", "Kamera und Bildschirm"]),
          ("Erweitert", "#ffd58f", "Ein Schalter für alles. Mit Vorsicht.", ["Administrator"])]
info("rechte", 11, "Rechte, die man versteht", "16 Rechte in fünf Gruppen. Jedes ist in der App in ganzen Sätzen erklärt, und alle greifen wirklich.", """
.cols{flex:1;display:grid;grid-template-columns:repeat(5,1fr);gap:18px}.card{padding:26px 20px}.card h3{font-size:24px;font-weight:800}.q{font-size:15px;color:#b9acdb;margin:6px 0 16px;line-height:1.4;min-height:42px}
.r{font-size:16.5px;font-weight:600;padding:11px 12px;border-radius:12px;background:rgba(255,255,255,.08);margin-top:9px;display:flex;align-items:center;gap:10px}.r b{width:24px;height:14px;border-radius:7px;background:#8b6cff;position:relative;flex:none}
.r b::after{content:"";position:absolute;right:2px;top:2px;width:10px;height:10px;border-radius:50%;background:#fff}.card:nth-child(odd){transform:rotate(-1.2deg)}.card:nth-child(even){transform:rotate(1.1deg) translateY(-8px)}
.card:last-child{background:linear-gradient(160deg,rgba(255,181,71,.25),rgba(255,255,255,.05))}.card:last-child b{background:#ffb547}.foot{margin-top:28px;font-size:18px;color:#c9bde8}""",
     '<div class="cols">' + "".join(f'<div class="card"><h3 style="color:{c}">{t}</h3><div class="q">{q}</div>' + "".join(f'<div class="r"><b></b>{x}</div>' for x in rs) + "</div>" for t, c, q, rs in RIGHTS)
     + '</div><div class="foot">In jedem Kanal kann eine Rolle erlaubt, gesperrt oder neutral sein. Der Inhaber darf immer alles.</div>', "cool", (800, 520, 820, 170, -6))

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        for name in sys.argv[1:] or PAGES:
            src, png = Path(tmp) / f"{name}.html", Path(tmp) / f"{name}.png"
            src.write_text(PAGES[name], encoding="utf-8")
            subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files", "--force-device-scale-factor=1.5",
                            "--window-size=1600,900", "--virtual-time-budget=4000", f"--user-data-dir={tmp}/p", f"--screenshot={png}", src.as_uri()], check=True, capture_output=True)
            Image.open(png).convert("RGB").save(OUT / f"{name}.webp", quality=88, method=6)
            print(name, (OUT / f"{name}.webp").stat().st_size // 1024, "KB")
