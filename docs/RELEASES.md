# Releases, signing and auto-update

## Channels

The build's channel is compiled in (`CHANNEL` in `src-tauri/src/lib.rs`) and
shown in the title bar. Today there is only **alpha**. Beta and stable follow
later; `v1.0.000` is set by Sandro only.

## Signing key (never in the repo)

Updates are only installed if they are signed with the SUBNET updater key.

- Private key: `%USERPROFILE%\.subnet\keys\subnet-updater.key`
- Its password: `%USERPROFILE%\.subnet\keys\subnet-updater.password`
- Public key: embedded in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`)

Back up the private key and password somewhere safe (e.g. a password manager).
If they are lost, installed apps can no longer be updated and users have to
reinstall manually. `.gitignore` blocks `*.key`, `keys/` and `.env` files.

## Build

```powershell
.\scripts\build-alpha.ps1
```

The script loads the key into environment variables only for the build and
removes them afterwards. Output in `target\release\bundle\nsis\`:

- `SUBNET_<version>_x64-setup.exe`: installer (per user, no admin)
- `SUBNET_<version>_x64-setup.exe.sig`: update signature

## Publishing an update (not active yet)

The app checks
`https://github.com/TentixTV/SUBNET/releases/download/channel-alpha/latest.json`.
**This repo is private, so that URL is not reachable for the app.** Before the
first update goes out, pick one of:

1. a separate public repo only for release files (e.g. `TentixTV/subnet-releases`), or
2. own static hosting (any HTTPS URL).

Then change the endpoint in `tauri.conf.json`. `latest.json` looks like:

```json
{
  "version": "0.0.2",
  "notes": "v0.0.002",
  "pub_date": "2026-12-10T12:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "<contents of the .sig file>",
      "url": "https://<host>/SUBNET_0.0.2_x64-setup.exe"
    }
  }
}
```

Until then, update checks fail quietly and the app runs normally.
