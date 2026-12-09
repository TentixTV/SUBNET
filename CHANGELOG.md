# Changelog

## v0.0.006 (alpha)

- Removed the "Lokal gespeichert" label from the sign-in screen.
- Removed the Alpha badge from the title bar.

## v0.0.005 (alpha)

- Smoother orbit: ring, satellite and its glowing comet tail now run on one frame-accurate clock instead of separate CSS/SVG animations.
- The satellite bursts into clean sparks with a soft light flash and shock ring when the orbit closes.
- Startup sound is now "Glass", retimed to the burst (tiny spark plings on the burst moment) and much quieter (about -8 dB).
- Intro timeline shared between animation and sound (`src/components/introTimeline.ts`).

![Funken](docs/screenshots/06-orbit-funken.png)

## v0.0.004 (alpha)

- New default startup sound "Air": a soft breath that moves with the satellite, air that gently sings in a chord, and a light high bell with a long airy tail when the orbit closes.
- "Bloom", "Glass" and "Deep" stay in `assets/sounds/` for comparison; only the selected sound is bundled.

## v0.0.003 (alpha)

- New startup sound "Bloom": a warm chord that blooms with the orbit, glass notes riding along with the satellite, and a soft bell when the orbit closes. Replaces the v0.0.002 sound.
- Sound is rendered offline by `scripts/sound/render-startup.mjs` (with reverb and stereo movement); two more variants, "Glass" and "Deep", are in `assets/sounds/` for comparison.

## v0.0.002 (alpha)

- Startup sound for the orbit intro: an airy sweep that travels with the satellite (left, right, left) and a clean two-note chime when the orbit closes. Synthesised live, no audio files. Stops when the intro is skipped; off when the system asks for reduced motion.
- WebView2 may now play the startup sound without a click first.

## v0.0.001 "Project Genesis" (alpha)

- Project foundation: Tauri 2 + Rust core crate + React/TypeScript UI.
- Portrait 600×800 frameless window with custom title bar and glowing window controls.
- Orbit startup animation (skippable with click or any key).
- Local accounts: create account and sign in, passwords stored only as Argon2id hash.
- Design system v1 (tokens, typography, icon set), see docs/DESIGN.md.
- Signed auto-update foundation (alpha channel) and NSIS installer.
- Proprietary license.
