# SUBNET

Local-first chat platform for Windows. Communities, chat and voice without a
central server. Proprietary software, see [LICENSE](LICENSE).

> Status: **v0.1.000** (alpha, no download yet)

![Konto erstellen](docs/screenshots/03-konto-ausgefuellt.png)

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
