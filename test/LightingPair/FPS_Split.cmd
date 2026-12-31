@echo off
setlocal
set "DARNER_PAIR=1"
set "DARNER_PAIR_AB=0"
rem Trial starts with the standard 30 us policy. No scripted changes in gameplay.
set "DARNER_JOB_POLICY=trial"
set "DARNER_SUBRENDER_WORKERS=8"
set "DARNER_PARALLEL_COMPUTE=0"
set "DARNER_LIGHT_TRIAL=0"
set "DARNER_SCENE="
set "DARNER_REFLEX=off"
cd /d "%~dp0"
echo Waiting up to 45 seconds for any previous Darner session to close...
powershell.exe -NoProfile -Command "$end=(Get-Date).AddSeconds(45); while(Get-Process -Name darner -ErrorAction SilentlyContinue){if((Get-Date) -gt $end){exit 2}; Start-Sleep -Milliseconds 500}; exit 0"
if errorlevel 1 (
 echo Close the other Darner session and retry.
 pause
 exit /b 2
)
if not exist runs mkdir runs
if exist "%~n0.log" copy /y "%~n0.log" "runs\%~n0-%RANDOM%-%RANDOM%.log" >nul
set "DARNER_PC_RENDER_OFFLOAD=0"
set "DARNER_UPSCALER_SCALE=quality"
set "DARNER_CACHE_DIR=%~dp0..\LightingTest\cache"
set "DARNER_LOG_FILE=%~dp0%~n0.log"
cd /d "%~dp0"
set "DARNER_GAME_DIR=C:\games\by Decepticon\GTA.6.Recomp-InsaneRamZes\Game"
set "DARNER_LIGHT_FIRST=0"
set "DARNER_PC_JOB_ORDER=1"
set "DARNER_PC_JOB_LOOK=30"
darner.exe
if errorlevel 1 pause
