<#
  Builds a signed SUBNET alpha installer (NSIS .exe) plus updater artifacts.

  The updater signing key never lives in the repository. By default it is read
  from %USERPROFILE%\.subnet\keys\ (created once with `npx tauri signer generate`).
  Override with -KeyDir if you keep it elsewhere.

  Output: target\release\bundle\nsis\
#>
param(
  [string]$KeyDir = (Join-Path $env:USERPROFILE ".subnet\keys")
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$key = Join-Path $KeyDir "subnet-updater.key"
$pass = Join-Path $KeyDir "subnet-updater.password"

if (-not (Test-Path $key)) {
  throw "Signing key not found at $key. Generate one with: npx tauri signer generate -w `"$key`""
}

$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content -Raw $key
if (Test-Path $pass) {
  $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (Get-Content -Raw $pass).Trim()
}

try {
  Push-Location $root
  npm run app:build
  if ($LASTEXITCODE -ne 0) { throw "tauri build failed ($LASTEXITCODE)" }
  Get-ChildItem (Join-Path $root "target\release\bundle\nsis") | Select-Object Name, Length
}
finally {
  Pop-Location
  Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
}
