# A/B of Darner performance profiles under identical conditions.
# Usage:  .\PerfAB.ps1 -Profiles stock,pair,pair_offload -Rounds 3
# Profiles are interleaved (A B C A B C ...) so heat, background load and
# caches affect every profile alike. Each run starts from a copy of the same
# save and settings and plays the same scene (perf.txt), then quits.
param(
  [string[]]$Profiles = @('stock','pair'),
  [int]$Rounds = 3,
  [string]$GameDir = $env:DARNER_GAME_DIR,
  [string]$Darner = "$PSScriptRoot\..\LightingPair\darner.exe"
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (-not $GameDir) { throw 'Set -GameDir or DARNER_GAME_DIR to the game folder' }
if (-not (Test-Path $Darner)) { throw "darner.exe not found at $Darner" }
$env:DARNER_GAME_DIR   = $GameDir
$env:DARNER_HOME       = "$env:LOCALAPPDATA\darner"
$env:DARNER_SKIP_START = 'on'
$env:DARNER_SCENE      = "$PSScriptRoot\perf.txt"
$env:DARNER_SCENE_END  = 'quit'
$env:DARNER_LIGHT_TRIAL = '1'   # only adds the median/p95/p99 line per measure
$env:DARNER_REFLEX     = 'off'
# Nothing else may choose the switches the profiles set.
'DARNER_PAIR','DARNER_PAIR_AB','DARNER_JOB_POLICY','DARNER_PC_RENDER_OFFLOAD','DARNER_LIGHT_FIRST' |
  ForEach-Object { Remove-Item "env:$_" -ErrorAction Ignore }
$src  = "$env:LOCALAPPDATA\darner\data\7952987A"
$root = "$PSScriptRoot\runs\$(Get-Date -Format yyyyMMdd-HHmmss)"
for ($r = 1; $r -le $Rounds; $r++) {
  foreach ($p in $Profiles) {
    if (Get-Process darner -ErrorAction Ignore) { throw 'Darner is running' }
    $name = "$p.r$r"
    $env:DARNER_PERF_PROFILE = $p
    $env:DARNER_DATA_DIR = "$root\$name"
    $dest = "$env:DARNER_DATA_DIR\7952987A"
    New-Item -ItemType Directory $dest | Out-Null
    foreach ($item in 'settings.ini','controls.ini','saves','storage','GraphicsProfiles') {
      if (Test-Path "$src\$item") { Copy-Item "$src\$item" $dest -Recurse }
    }
    $env:DARNER_LOG_FILE = "$root\$name.log"
    Write-Output "run $name"
    $proc = Start-Process $Darner -PassThru -WindowStyle Hidden
    if (-not $proc.WaitForExit(600000)) { Stop-Process $proc -Force; throw "Timeout in $name" }
    Start-Sleep 5
  }
}
python "$PSScriptRoot\results.py" $root
