# Changelog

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
