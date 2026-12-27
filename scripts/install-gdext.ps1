# Build and install arkham_gdext.dll into Godot addon bin folder on Windows.
param(
    [ValidateSet("debug", "release")]
    [string]$Profile = "debug"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$BinDir = Join-Path $Root "addons\arkham_rules\bin"
New-Item -ItemType Directory -Force -Path $BinDir | Out-Null

$Manifest = Join-Path $Root "arkham_gdext\Cargo.toml"
if ($Profile -eq "release") {
    cargo build --manifest-path $Manifest --release
} else {
    cargo build --manifest-path $Manifest
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$Src = Join-Path $Root "target\$Profile\arkham_gdext.dll"
$Dst = Join-Path $BinDir "arkham_gdext.dll"
if (-not (Test-Path $Src)) {
    Write-Error "Built cdylib not found at $Src"
}
Copy-Item -Force $Src $Dst
Write-Output "Installed $Dst"
