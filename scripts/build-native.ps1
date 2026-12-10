<#
  Builds the native SUBNET app (Rust + Slint, no web view, no DLL) and puts
  SUBNET.exe in the project root so it can be started straight from there.

  The previous web-view build, if one is in the root, is kept as SUBNET-alt.exe.
#>
param(
  [string]$TargetDir = "target\alt"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

try {
  Push-Location $root
  $env:CARGO_TARGET_DIR = $TargetDir
  cmd /c "cargo build -p subnet-native --release 2>&1" | Out-Host
  if ($LASTEXITCODE -ne 0) { throw "native build failed ($LASTEXITCODE)" }

  $exe = Join-Path $root "$TargetDir\release\SUBNET.exe"
  $dest = Join-Path $root "SUBNET.exe"
  $old = Join-Path $root "SUBNET-alt.exe"
  # Keep an older web-view build (it needs WebView2Loader.dll next to it).
  if ((Test-Path $dest) -and (Test-Path (Join-Path $root "WebView2Loader.dll")) -and -not (Test-Path $old)) {
    Move-Item $dest $old
  }
  Copy-Item $exe $dest -Force
  Get-Item $dest | Select-Object Name, Length, LastWriteTime
}
finally {
  Pop-Location
  Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
}
