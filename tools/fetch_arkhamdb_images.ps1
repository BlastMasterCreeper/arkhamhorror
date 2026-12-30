param(
    [string]$OutDir = "assets\cards\en"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$TargetDir = Join-Path $RepoRoot $OutDir
New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null
$gdIgnorePath = Join-Path $TargetDir ".gdignore"
if (-not (Test-Path $gdIgnorePath)) {
    Set-Content -Path $gdIgnorePath -Value "# Loaded directly via FileAccess + magic-byte decoding in CardArtCache."
}

# Scenario I: The Gathering (Night of the Zealot) + Roland Banks Revised Core deck
$Cards = @(
    @{ code = "01104"; back = $true },  # The Gathering (Scenario Ref)
    @{ code = "01105"; back = $true },  # Agenda 1a/1b
    @{ code = "01106"; back = $true },  # Agenda 2a/2b
    @{ code = "01107"; back = $true },  # Agenda 3a/3b
    @{ code = "01108"; back = $true },  # Act 1a/1b
    @{ code = "01109"; back = $true },  # Act 2a/2b
    @{ code = "01110"; back = $true },  # Act 3a/3b
    @{ code = "01111"; back = $true },  # Study
    @{ code = "01112"; back = $true },  # Hallway
    @{ code = "01113"; back = $true },  # Attic
    @{ code = "01114"; back = $true },  # Cellar
    @{ code = "01115"; back = $true },  # Parlor
    @{ code = "01116"; back = $false }, # Ghoul Priest
    @{ code = "01117"; back = $false }, # Lita Chantler
    @{ code = "01118"; back = $false }, # Flesh-Eater
    @{ code = "01119"; back = $false }, # Icy Ghoul
    @{ code = "01159"; back = $false }, # Swarm of Rats
    @{ code = "01160"; back = $false }, # Ghoul Minion
    @{ code = "01161"; back = $false }, # Ravenous Ghoul
    @{ code = "01162"; back = $false }, # Grasping Hands
    @{ code = "01163"; back = $false }, # Rotting Remains
    @{ code = "01164"; back = $false }, # Frozen in Fear
    @{ code = "01165"; back = $false }, # Dissonant Voices
    @{ code = "01166"; back = $false }, # Ancient Evils
    @{ code = "01167"; back = $false }, # Crypt Chill
    @{ code = "01168"; back = $false }, # Obscuring Fog
    @{ code = "01501"; back = $true },  # Roland Banks
    @{ code = "01506"; back = $false }, # Roland's .38 Special
    @{ code = "01507"; back = $false }, # Cover Up
    @{ code = "01516"; back = $false }, # .45 Automatic
    @{ code = "01518"; back = $false }, # Beat Cop
    @{ code = "01520"; back = $false }, # Machete
    @{ code = "01521"; back = $false }, # Guard Dog
    @{ code = "01522"; back = $false }, # Evidence!
    @{ code = "01523"; back = $false }, # Dodge
    @{ code = "01525"; back = $false }, # Vicious Blow
    @{ code = "01530"; back = $false }, # Magnifying Glass
    @{ code = "01533"; back = $false }, # Dr. Milan Christopher
    @{ code = "01537"; back = $false }, # Working a Hunch
    @{ code = "01539"; back = $false }, # Deduction
    @{ code = "01564"; back = $false }, # Drawn to the Flame
    @{ code = "01587"; back = $false }, # Flashlight
    @{ code = "01588"; back = $false }, # Emergency Cache
    @{ code = "01589"; back = $false }, # Guts
    @{ code = "01590"; back = $false }, # Perception
    @{ code = "01591"; back = $false }, # Overpower
    @{ code = "01593"; back = $false }, # Unexpected Courage
    @{ code = "01596"; back = $false }, # Amnesia
    @{ code = "01597"; back = $false }, # Paranoia
    @{ code = "01598"; back = $false }, # Haunted
    @{ code = "01599"; back = $false }, # Psychosis
    @{ code = "01600"; back = $false }  # Hypochondria
)

$downloaded = 0
$skipped = 0

function Download-CardFile([string]$FileName) {
    $dest = Join-Path $TargetDir $FileName
    if ((Test-Path $dest) -and ((Get-Item $dest).Length -gt 1024)) {
        $script:skipped++
        return
    }
    $url = "https://arkhamdb.com/bundles/cards/$FileName"
    Invoke-WebRequest -Uri $url -OutFile $dest -TimeoutSec 20 -UseBasicParsing
    $script:downloaded++
}

foreach ($entry in $Cards) {
    $code = $entry.code
    Download-CardFile "$code.png"
    if ($entry.back) {
        Download-CardFile "${code}b.png"
    }
}

$totalFiles = (Get-ChildItem $TargetDir -Filter "*.png").Count
$totalMB = [math]::Round(((Get-ChildItem $TargetDir -Filter "*.png" | Measure-Object Length -Sum).Sum / 1MB), 2)
Write-Host "ArkhamDB Scenario 1 images ready: $totalFiles PNGs ($totalMB MB) in $TargetDir (downloaded=$downloaded, skipped=$skipped)"
