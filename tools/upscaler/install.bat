@echo off
rem Installs the upscaler for Lap into C:\LapUpscaler (own Python environment, nothing is changed system-wide).
rem Needs: uv (https://docs.astral.sh/uv/) and an up-to-date NVIDIA driver. Safe to run again (repairs the install).
set ROOT=C:\LapUpscaler
set PY=%ROOT%\venv\Scripts\python.exe
where uv >nul 2>nul
if errorlevel 1 (
  echo uv was not found. Install it first: https://docs.astral.sh/uv/getting-started/installation/
  goto :failed
)
if not exist "%ROOT%\models" mkdir "%ROOT%\models"
if not exist "%PY%" (
  uv venv "%ROOT%\venv" --python 3.12 || goto :failed
)
rem PyTorch with CUDA. torchvision has to come from the same index: otherwise installing spandrel replaces
rem torch with the processor-only build from PyPI. See https://pytorch.org/get-started/locally/ if cu128 is gone.
uv pip install --python "%PY%" --reinstall-package torch --reinstall-package torchvision torch torchvision --index-url https://download.pytorch.org/whl/cu128 || goto :failed
uv pip install --python "%PY%" spandrel pillow numpy || goto :failed
copy /Y "%~dp0lap_upscale.py" "%ROOT%\lap_upscale.py" >nul || goto :failed
echo.
echo Cards visible to CUDA (the number in front of the name is the value for "Graphics card" in Lap):
"%PY%" -c "import torch; print('torch', torch.__version__, 'CUDA available:', torch.cuda.is_available()); [print(i, torch.cuda.get_device_name(i)) for i in range(torch.cuda.device_count())]; raise SystemExit(0 if torch.cuda.is_available() else 1)"
if errorlevel 1 (
  echo.
  echo PyTorch does not see the NVIDIA card: it is the processor-only build or the driver is missing.
  goto :failed
)
echo.
echo Done. Next: put the model file into %ROOT%\models and set up Lap (see README.md).
pause
exit /b 0

:failed
echo.
echo The installation failed. Copy the text above when asking for help.
pause
exit /b 1
