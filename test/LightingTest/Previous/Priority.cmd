@echo off
setlocal
set "DARNER_UPSCALER_SCALE=quality"
set "DARNER_CACHE_DIR=%~dp0cache"
set "DARNER_LOG_FILE=%~dp0%~n0.log"
cd /d "%~dp0"
set "DARNER_GAME_DIR=C:\games\by Decepticon\GTA.6.Recomp-InsaneRamZes\Game"
set "DARNER_LIGHT_FIRST=1"
set "DARNER_PC_JOB_ORDER=1"
set "DARNER_PC_JOB_LOOK=30"
darner.exe
if errorlevel 1 pause
