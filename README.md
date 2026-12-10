<div align="center">

<img src="assets/brand/subnet-mark.png" width="120" alt="SUBNET Logo">

# SUBNET

**Die Chat-App für deine Leute. Lokal, ohne zentralen Server, mit allem, was man braucht.**

![Version](https://img.shields.io/badge/version-v0.1.005-7c4dff?style=flat-square)
![Phase](https://img.shields.io/badge/phase-alpha-ff5fa2?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows-2ec4d6?style=flat-square)
![Lizenz](https://img.shields.io/badge/lizenz-propriet%C3%A4r-8a849e?style=flat-square)

[Was ist SUBNET?](#was-ist-subnet) · [Funktionen](#funktionen-im-%C3%BCberblick) · [Screenshots](#so-sieht-subnet-aus-v01004) · [Woran wir arbeiten](#woran-wir-gerade-arbeiten) · [Roadmap](#roadmap) · [Für Entwickler](#f%C3%BCr-entwickler)

</div>

> **Status:** v0.1.005, Alpha. Es gibt noch keinen öffentlichen Download.
>
> **Neu:** SUBNET wird gerade zur komplett eigenen App. Die neue `SUBNET.exe` zeichnet ihre Oberfläche selbst, direkt über die Grafikkarte. Kein Browser, kein Edge, kein WebView, keine DLL daneben.

![SUBNET v0.1.005: das Status-Studio in der nativen App](docs/screenshots/51-nativ-status-studio.png)

## Was ist SUBNET?

SUBNET ist eine Chat-App für Communitys, Freunde und Gruppen, die ohne zentralen Server auskommt.
Dein Konto, deine Server und deine Nachrichten liegen auf deinem Gerät. Niemand in der Mitte liest
mit, und nichts geht verloren, wenn irgendwo ein Rechenzentrum ausfällt. Später verbinden sich die
Geräte direkt miteinander.

**Die Ideen dahinter:**

- **Local first:** alles funktioniert auf deinem PC, auch ohne Internet.
- **Kostenlos, was wichtig ist:** Nachrichten, Anrufe, eigene Server, GIF-Profilbilder und dein selbst gezeichneter Status kosten nie etwas.
- **Mehr Persönlichkeit:** ein fünfter Status, den du Pixel für Pixel selbst zeichnest, mit eigener Hover-Bubble.
- **Eine echte eigene App:** keine Webseite in einem Fenster, sondern ein eigenes Programm, das schnell startet und wenig Speicher braucht.
- **Sicher von Anfang an:** Links werden auf deinem Gerät geprüft, Abzeichen sind fälschungssicher signiert, Passwörter werden mit Argon2 gehasht.

## Funktionen im Überblick

### Konto und Profil
- Lokale Konten mit Benutzername und Passwort, "Angemeldet bleiben" und mehrere Konten auf einem PC.
- Profilbild und Banner als PNG, JPG, WEBP oder animiertes GIF, Profilfarbe, Statustext und "Über mich".
- Deine SUBNET-ID (zum Beispiel `1A2B-3C4D-5E6F-7A8B`), mit der dich Freunde finden.

### Status
- **Online**, **Beschäftigt**, **Nicht stören** und **Offline**, jeweils für 15 Minuten bis "für immer".
- Das Status-Menü öffnet sich beim Drüberfahren, die Dauer gleich daneben.
- **Eigener Status:** im Status-Studio zeichnest du einen runden 16×16-Punkt, auf Wunsch animiert. Es sind genau so viele Bilder, wie du zeichnest. Du gibst ihm einen Namen und gestaltest die Bubble, die beim Drüberfahren erscheint.

### Server und Chat
- Server selbst erstellen oder mit einer Vorlage starten: Gaming, Freunde, Lerngruppe, Schulklub, Creator & Community und Musik, jeweils mit passenden Kanälen.
- Einem Server per Einladung beitreten (`subnet://join/…`) oder öffentliche Communitys unter **Entdecken** finden. Beides geht mit dem Netzwerk-Update live.
- Text- und Sprachkanäle, Rechtsklick-Menüs, ungelesene Nachrichten und Server-Wechsel mit Strg+K.
- Nachrichten bearbeiten (Pfeil hoch) und löschen, Tagestrenner, eigener Nachrichten-Sound.
- **Link-Schutz:** gefälschte Marken-Domains, Kurz-Links und Lockwörter bekommen eine Warnung, bevor sie sich öffnen.

### Freunde
- Freunde-Seite mit Online, Alle, Ausstehend und Blockiert, dazu Nachrichtenanfragen mit Spam-Filter.
- **Gerade aktiv:** rechts siehst du, was deine Freunde gerade spielen, hören oder in welchem Sprachkanal sie sind.

### Abzeichen
- Abzeichen erscheinen als Icons auf dem Profil, der Name beim Drüberfahren. Ab einer gewissen Anzahl zeigt "+N" alle.
- Alpha-Tester, Founder, Moderator, Supporter der ersten Stunde und Bug Hunter in drei Stufen.
- Team-Abzeichen sind mit einem Ed25519-Schlüssel signiert und gelten nur für eine SUBNET-ID. Eine bearbeitete Datei schaltet nichts frei.
- Founder und Moderatoren bekommen eine eigene Moderations-Ansicht.

### Fiber (freiwillige Unterstützung)
- **Fiber:** Dateien bis 5 GB, 4 Uplinks, Profil-Themes, animierte Profilkante, eigene Emojis.
- **Fiber Classic:** Dateien bis 500 MB, eigene Emojis, Classic-Rahmen.
- **Uplinks:** Fiber-Mitglieder geben Servern Uplinks. Ab 2, 7 und 14 Uplinks steigt ein Server eine Stufe: bis 250 Emojis, 384 kbps, 4K-Bildschirm teilen, 500 MB Uploads für alle, Banner, Rollen-Icons und eine eigene Einladung.
- Wer in der Startphase unterstützt, bekommt "Supporter der ersten Stunde". Noch nicht kaufbar.

### Sprache und Töne
- Animierte Knöpfe für Mikrofon und Ton, mit eigenen Schalter-Sounds.
- Mikrofon und Ausgabegerät wählen, Lautsprecher-Test, Mikrofon-Pegel und "Mich selbst hören".
- Eigene UI-Sounds für Stumm, Ton aus, Nachrichten und den Start, alles mit eigener Lautstärke.

## So sieht SUBNET aus (v0.1.005)

### Die neue native App

| | |
|---|---|
| ![Anmelden](docs/screenshots/41-nativ-anmelden.png) | ![Startseite](docs/screenshots/42-nativ-start.png) |
| **Anmelden:** Konto liegt nur auf deinem PC | **Startseite:** Freunde, Anfragen, Fiber und "Gerade aktiv" |
| ![Server-Chat](docs/screenshots/44-nativ-chat.png) | ![Server erstellen](docs/screenshots/43-nativ-server-erstellen.png) |
| **Server-Chat:** Kanäle, Nachrichten, Sprachkanäle | **Server erstellen:** eigene Icons für jede Vorlage |
| ![Einstellungen](docs/screenshots/46-nativ-einstellungen.png) | ![Datenschutz](docs/screenshots/47-nativ-datenschutz.png) |
| **Einstellungen:** Konto, Profil, Passwort, Konto löschen | **Datenschutz:** Link-Schutz, Spamfilter, Anfragen |
| ![Abzeichen](docs/screenshots/48-nativ-abzeichen.png) | ![Status-Studio](docs/screenshots/51-nativ-status-studio.png) |
| **Abzeichen:** Galerie und signierte Team-Codes | **Status-Studio:** eigener animierter Status-Punkt |
| ![Fiber](docs/screenshots/49-nativ-fiber.png) | ![Uplinks](docs/screenshots/50-nativ-uplinks.png) |
| **Fiber:** die zwei Unterstützer-Stufen | **Uplinks:** was ein Server pro Stufe bekommt |

### Alles, was schon da ist (bisherige Oberfläche)

Diese Bereiche ziehen nach und nach in die native App um.

| | |
|---|---|
| ![Status-Menü](docs/screenshots/31-status-menue.png) | ![Abzeichen](docs/screenshots/35-abzeichen.png) |
| **Status-Menü:** Hover öffnet den Status, daneben die Dauer | **Abzeichen:** Galerie, seltene Stufen, Code einlösen |
| ![Server erstellen](docs/screenshots/32-server-erstellen.png) | ![Server beitreten](docs/screenshots/33-server-beitreten.png) |
| **Server erstellen:** selbst oder mit Vorlage | **Server beitreten:** mit Einladung |
| ![Entdecken](docs/screenshots/34-entdecken.png) | ![Fiber](docs/screenshots/36-fiber.png) |
| **Entdecken:** öffentliche Communitys finden | **Fiber und Fiber Classic:** neu gestaltet |
| ![Status-Studio](docs/screenshots/16-status-studio.png) | ![Sprache](docs/screenshots/37-mikrofon.png) |
| **Status-Studio:** dein eigener, runder Status | **Sprache & Video:** Mikrofon und Lautsprecher testen |
| ![Uplinks](docs/screenshots/40-uplinks-stufen.png) | ![Vorlagen](docs/screenshots/38-vorlagen-icons.png) |
| **Uplinks:** was ein Server pro Stufe bekommt | **Vorlagen:** eigene Icons statt Emojis |
| ![Server-Chat](docs/screenshots/13-server-chat.png) | ![Link-Schutz](docs/screenshots/14-link-schutz.png) |
| **Server-Chat:** Kanäle, Nachrichten, Sprachkanäle | **Link-Schutz:** Fake-Links werden lokal erkannt |

Was sich in jeder Version geändert hat: [CHANGELOG.md](CHANGELOG.md).

## Woran wir gerade arbeiten

- **Native App:** SUBNET hat jetzt eine komplett eigene Oberfläche in Rust (mit Slint), ohne Browser darunter. Fertig: Fensterleiste, Anmelden mit weichen Übergängen, Server, Kanäle, Chat, Freunde, Entdecken, alle Einstellungen, Status-Studio, Abzeichen, Fiber und Uplinks. Als Nächstes: E-Mail-Adresse beim Konto erstellen und neue Mute/Unmute-Sounds.
- **Netzwerk-Update:** Geräte verbinden sich direkt, ohne zentralen Server. Damit gehen Direktnachrichten, Freundschaftsanfragen, Einladungen und "Gerade aktiv" live.
- **Server mit anderen teilen:** Mitglieder, Rollen und Rechte.
- **Sprachkanäle:** Anrufe direkt zwischen den Geräten.
- **Moderation:** Meldungen und Nutzer-Prüfung für das Team.
- **Fiber:** freischalten, sobald alles andere stabil läuft.

Fertig ist bisher: lokale Konten, Server mit Vorlagen, Kanäle, Chat, die 5 Status mit Status-Studio, Profile mit GIFs, Abzeichen, eigene Sounds, Link-Schutz und Einstellungen.

## Roadmap

| Phase | Inhalt | Stand |
|---|---|---|
| v0.0.x | Fundament, Anmeldung, Orbit-Intro, Updater | fertig |
| v0.1.x | Haupt-App: Server, Chat, Status, Profile, Abzeichen, Fiber-Vorschau | läuft |
| v0.2.x | Netzwerk: Geräte direkt verbinden, Direktnachrichten, Freunde | geplant |
| v0.3.x | Sprachkanäle und Anrufe | geplant |
| v1.0.000 | offizielle Veröffentlichung | wird von Sandro festgelegt |

## Für Entwickler

### Technik

| Ebene | Technik | Warum |
|---|---|---|
| Native App | Rust + Slint (`crates/subnet-native`) | zeichnet die Oberfläche selbst über die GPU (OpenGL, sonst Software), kein Browser, keine DLL |
| Bisherige App-Hülle | Tauri 2 (Rust) | bisheriger Installer mit signierten Auto-Updates, bis die native App alles kann |
| Kern-Logik | Rust-Crates in `crates/` | ohne UI-Abhängigkeiten, später auch für iOS und Android nutzbar |
| Oberfläche | React 19, TypeScript, Vite | schnelle Entwicklung, volle Kontrolle über das Design |
| Installer | NSIS (pro Benutzer, Deutsch und Englisch) | keine Admin-Rechte nötig |

Die native Oberfläche ist mit [Slint](https://slint.dev) gebaut (Royalty-free License).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-dark.svg)](https://slint.dev)

### Ordner

```
assets/brand/        Logo (subnet-mark.png) und App-Icon
assets/sounds/       eigene UI-Sounds
crates/subnet-core/  plattformunabhängiger Kern: Konten, Daten, Medien, Sitzung, Versionen
crates/subnet-native/ die neue native App (Slint-Oberfläche in ui/, Logik in src/)
src/                 Oberfläche (app/, components/, ui/, lib/, styles/)
src-tauri/           Desktop-Hülle: Fenster, Befehle, Updater, Installer
scripts/             Build-Helfer und Abzeichen-Codes
docs/                Designsystem, Release-Anleitung, Screenshots
```

### Entwickeln

Voraussetzungen: Node 20+, Rust (stable), WebView2 (ist in Windows 11 dabei).

```powershell
npm install
npm run app:dev        # startet die App mit Hot Reload
cargo test -p subnet-core
npm run typecheck
```

`npm run dev` allein öffnet nur die Oberfläche im Browser mit einem Ersatz-Backend, für Design-Vorschauen.

### Native App bauen

```powershell
.\scripts\build-native.ps1
```

Legt die fertige `SUBNET.exe` direkt in den Projektordner. Sie nutzt dieselben Daten wie die bisherige App
(`%APPDATA%\net.subnet.desktop`), Konten und Server bleiben also erhalten.

### Signierten Alpha-Installer bauen

```powershell
.\scripts\build-alpha.ps1
```

Ergebnis: `target\release\bundle\nsis\SUBNET_<version>_x64-setup.exe` samt `.sig`, dazu eine Kopie als `SUBNET_Installer.exe` im Projektordner.
Schlüssel, Kanäle und Updates: [docs/RELEASES.md](docs/RELEASES.md).

### Versionen

Intern SemVer (`0.1.4`), angezeigt als `v0.1.005`. `v1.0.000` ist die offizielle Veröffentlichung und wird nur von Sandro festgelegt.

---

<div align="center">

SUBNET ist proprietäre Software, siehe [LICENSE](LICENSE). © SUBNET

</div>
