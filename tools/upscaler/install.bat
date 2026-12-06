@echo off
rem Installs the upscaler for Lap into C:\LapUpscaler (own Python environment, nothing is changed system-wide).
rem Needs: uv (https://docs.astral.sh/uv/) and an up-to-date NVIDIA driver.
set ROOT=C:\LapUpscaler
where uv >nul 2>nul
if errorlevel 1 (
  echo uv was not found. Install it first: https://docs.astral.sh/uv/getting-started/installation/
  exit /b 1
)
if not exist "%ROOT%" mkdir "%ROOT%"
if not exist "%ROOT%\models" mkdir "%ROOT%\models"
uv venv "%ROOT%\venv" --python 3.12 || exit /b 1
rem PyTorch with CUDA (see https://pytorch.org/get-started/locally/ if cu128 is no longer offered)
uv pip install --python "%ROOT%\venv\Scripts\python.exe" torch --index-url https://download.pytorch.org/whl/cu128 || exit /b 1
uv pip install --python "%ROOT%\venv\Scripts\python.exe" spandrel pillow numpy || exit /b 1
copy /Y "%~dp0lap_upscale.py" "%ROOT%\lap_upscale.py" >nul || exit /b 1
echo.
echo Cards visible to CUDA (the number in front of the name is the value for "Graphics card" in Lap):
"%ROOT%\venv\Scripts\python.exe" -c "import torch; print('CUDA available:', torch.cuda.is_available()); [print(i, torch.cuda.get_device_name(i)) for i in range(torch.cuda.device_count())]"
echo.
echo Done. Next: put the model file into %ROOT%\models and set up Lap (see README.md).
