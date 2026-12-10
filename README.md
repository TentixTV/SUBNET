# SUBNET

Local-first chat platform for Windows. Communities, chat and voice without a
central server. Proprietary software, see [LICENSE](LICENSE).

> Status: **v0.1.001** (alpha, no download yet)

![SUBNET v0.1.000: Server-Chat](docs/screenshots/13-server-chat.png)

## So sieht SUBNET aus (v0.1.001)

| | |
|---|---|
| ![Freunde](docs/screenshots/10-freunde.png) | ![Profil und Status](docs/screenshots/11-profil-status.png) |
| **Freunde:** Startseite mit Leer-Zustand, Nachrichtenanfragen und Fiber | **Profil-Bar:** 5 Status, Statustext, Profil bearbeiten |
| ![Nicht stören](docs/screenshots/12-dnd-dauer.png) | ![Link-Schutz](docs/screenshots/14-link-schutz.png) |
| **Nicht stören / Offline:** mit Dauer von 30 Minuten bis 7 Tage | **Link-Schutz:** Fake-Links werden lokal erkannt |
| ![Status-Studio](docs/screenshots/16-status-studio.png) | ![Fiber](docs/screenshots/17-fiber.png) |
| **Status-Studio:** eigener Status, bis 60 Frames | **Fiber und Fiber Classic:** reine Unterstützung, 4 Uplinks |
| ![Einstellungen](docs/screenshots/22-einstellungen-farben.png) | ![GIF-Profilbild](docs/screenshots/20-gif-profilbild.png) |
| **Einstellungen:** jede Kategorie in eigener Farbe, Fiber-Logo animiert | **Profil:** Bild oder GIF, Banner, Farbe |

| ![Fiber](docs/screenshots/21-fiber-seite.png) | ![Uplinks](docs/screenshots/23-uplinks.png) |
| **Fiber-Seite:** der aktive Bereich leuchtet in seiner Farbe | **Uplinks:** neues Kristall-Icon |

Was sich in jeder Version geändert hat: [CHANGELOG.md](CHANGELOG.md).

## Woran wir gerade arbeiten

- **Direktnachrichten von Gerät zu Gerät:** verschlüsselt und ohne zentralen Server, mit der SUBNET-ID.
- **Freundschaftsanfragen:** senden, annehmen und blockieren, inklusive Spam-Filter für Fremde.
- **Server mit anderen teilen:** Leute einladen, Mitglieder und Rollen.
- **Sprachkanäle:** Anrufe direkt zwischen den Geräten.
- **Fiber:** freischalten, sobald alles andere stabil läuft.

Fertig ist bisher: lokale Konten, Server, Kanäle, Chat, die 5 Status mit Status-Studio, Profile mit GIFs, eigene Sounds, Link-Schutz und Einstellungen.

## Stack

| Layer | Technology | Why |
|---|---|---|
| App shell | Tauri 2 (Rust) | native Windows `.exe`, small (~2.6 MB installer), signed auto-updates |
| Core logic | Rust crates in `crates/` | no UI dependencies, reusable for iOS/Android later |
| UI | React 19 + TypeScript + Vite | fast iteration, full control over the design |
| Installer | NSIS (per-user, German/English) | no admin rights needed |

## Folder layout

```
assets/brand/        logo (subnet-mark.png) and app icon source (app-icon.png)
crates/subnet-core/  platform-independent core: accounts, user data, media, session, versioning
src/                 UI (components/, screens/, lib/, styles/)
src-tauri/           desktop shell: window, commands, updater, bundle config
scripts/             build helpers (build-alpha.ps1)
docs/                design system, release + updater guide, screenshots
```

## Develop

Requirements: Node 20+, Rust (stable), WebView2 (ships with Windows 11).

```powershell
npm install
npm run app:dev        # starts the app with hot reload
cargo test -p subnet-core
npm run typecheck
```

`npm run dev` alone opens the UI in a browser with a stand-in backend, only for
design previews.

## Build a signed alpha installer

```powershell
.\scripts\build-alpha.ps1
```

Result: `target\release\bundle\nsis\SUBNET_<version>_x64-setup.exe` plus `.sig`.
Details on signing keys, channels and update publishing: [docs/RELEASES.md](docs/RELEASES.md).

## Versions

Internal versions are SemVer (`0.0.1`), shown to users as `v0.0.001`.
`v1.0.000` is the official release and is only set by Sandro.
