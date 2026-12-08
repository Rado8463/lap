@echo off
rem Starts supir_test.py (it has to lie next to this file) with the Python of the Lap upscaler (the script only starts
rem the real work in the SUPIR environment).
chcp 65001 >nul
set PYTHONUTF8=1
set PYTHONIOENCODING=utf-8
set PY=E:\INSTALL\SOFTWARE - NEW\LapUpscaler\venv\Scripts\python.exe
if not exist "%PY%" set PY=python
"%PY%" "%~dp0supir_test.py"
echo.
pause
