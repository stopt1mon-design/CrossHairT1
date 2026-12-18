@echo off
rem Compila con Visual Studio (ejecutar desde "Developer Command Prompt for VS").
if not exist build mkdir build
rc /nologo /fo build\app.res res\app.rc
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /O2 /MT /W4 /EHsc /utf-8 /DUNICODE /D_UNICODE /DNOMINMAX ^
   src\main.cpp src\ui.cpp src\image.cpp src\config.cpp src\consent.cpp src\crosshair.cpp src\update.cpp src\update_core.cpp ^
   build\app.res /Fo:build\ /Fe:build\CrosshairT1.exe ^
   /link /SUBSYSTEM:WINDOWS /MANIFEST:NO user32.lib gdi32.lib shell32.lib gdiplus.lib dwmapi.lib advapi32.lib comdlg32.lib winhttp.lib
if errorlevel 1 exit /b 1
echo Listo: build\CrosshairT1.exe
