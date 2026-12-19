<#
  Builds the native SUBNET app (Rust + Slint, no web view, no DLL) and puts
  SUBNET.exe in the project root so it can be started straight from there.
  Next to it lands SUBNET_Installer.exe, which carries the same build.
  A GIF search key in %USERPROFILE%\.subnet\keys\gif.key is baked in when present.

#>
param(
  [string]$TargetDir = "target\alt"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

try {
  Push-Location $root
  $env:CARGO_TARGET_DIR = $TargetDir
  $gifKey = Join-Path $env:USERPROFILE ".subnet\keys\gif.key"
  if (Test-Path $gifKey) { $env:SUBNET_GIF_KEY = (Get-Content $gifKey -Raw).Trim() }
  cmd /c "cargo build -p subnet-native --release 2>&1" | Out-Host
  if ($LASTEXITCODE -ne 0) { throw "native build failed ($LASTEXITCODE)" }

  $exe = Join-Path $root "$TargetDir\release\SUBNET.exe"
  $env:SUBNET_PAYLOAD = $exe
  cmd /c "cargo build -p subnet-installer --release 2>&1" | Out-Host
  if ($LASTEXITCODE -ne 0) { throw "installer build failed ($LASTEXITCODE)" }

  $setup = Join-Path $root "$TargetDir\release\SUBNET_Installer.exe"
  $dest = Join-Path $root "SUBNET.exe"
  $destSetup = Join-Path $root "SUBNET_Installer.exe"
  # a running SUBNET.exe cannot be overwritten, only renamed; the app deletes the old one at its next start
  if (Test-Path $dest) { Move-Item $dest (Join-Path $root "SUBNET.old.exe") -Force }
  Copy-Item $exe $dest -Force
  Copy-Item $setup $destSetup -Force
  Get-Item $dest, $destSetup | Select-Object Name, Length, LastWriteTime
}
finally {
  Pop-Location
  Remove-Item Env:CARGO_TARGET_DIR, Env:SUBNET_PAYLOAD, Env:SUBNET_GIF_KEY -ErrorAction SilentlyContinue
}
