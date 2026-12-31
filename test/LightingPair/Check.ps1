$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$env:DARNER_PAIR='1'
$env:DARNER_SUBRENDER_WORKERS='8'
$env:DARNER_PARALLEL_COMPUTE='0'
$env:DARNER_PAIR_AB='1'
$env:DARNER_LIGHT_TRIAL='1'
$env:DARNER_JOB_POLICY="trial"
$env:DARNER_REFLEX='off'
$env:DARNER_MFG_UNLOCKER='on'
$env:DARNER_HOME="$env:LOCALAPPDATA\darner"
$env:DARNER_SKIP_START="on"
$env:DARNER_GAME_DIR='C:\games\by Decepticon\GTA.6.Recomp-InsaneRamZes\Game'
$env:DARNER_CACHE_DIR="$PWD\..\LightingTest\cache"
$env:DARNER_SCENE="$PWD\check.txt"
$env:DARNER_SCENE_END='quit'
$env:DARNER_UPSCALER_SCALE='quality'
$env:DARNER_PC_JOB_ORDER='1'
$env:DARNER_PC_JOB_LOOK='30'
$src="$env:LOCALAPPDATA\darner\data\7952987A"
$root="$PWD\runs\$(Get-Date -Format yyyyMMdd-HHmmss)"
foreach($mode in $args){
 if($mode -notin 'LightingWorker','Stock','Priority'){throw 'Unknown test'}
 if(Get-Process darner -ErrorAction Ignore){throw 'Darner is running'}
 $env:DARNER_DATA_DIR="$root\$mode"
 $dest="$env:DARNER_DATA_DIR\7952987A"
 New-Item -ItemType Directory $dest | Out-Null
 foreach($item in 'settings.ini','controls.ini','saves','storage','GraphicsProfiles'){
 if(Test-Path "$src\$item"){Copy-Item "$src\$item" $dest -Recurse}
 }
 $env:DARNER_LOG_FILE="$root\$mode.log"
 $env:DARNER_LIGHT_FIRST=if($mode -eq 'Stock'){'0'}else{'1'}
 $env:DARNER_PC_RENDER_OFFLOAD=if($mode -eq 'LightingWorker'){'lighting'}else{'0'}
 Write-Output "$mode $root"
 $p=Start-Process "$PWD\darner.exe" -PassThru -WindowStyle Hidden
 if(!$p.WaitForExit(400000)){throw 'Timeout'}
 Start-Sleep 3
 Get-Content $env:DARNER_LOG_FILE -Tail 2
}






