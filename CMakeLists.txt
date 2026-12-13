cmake_minimum_required(VERSION 3.16)
project(CrosshairT1 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_executable(CrosshairT1 WIN32 src/main.cpp src/ui.cpp src/image.cpp src/config.cpp src/consent.cpp src/crosshair.cpp
  src/update.cpp src/update_core.cpp res/app.rc)
target_compile_definitions(CrosshairT1 PRIVATE UNICODE _UNICODE NOMINMAX)
# Solo bibliotecas que ya vienen con Windows. winhttp solo la usa src/update.cpp (actualizaciones opcionales).
target_link_libraries(CrosshairT1 PRIVATE user32 gdi32 shell32 gdiplus dwmapi advapi32 comdlg32 winhttp)

# Pruebas del dibujo, de los códigos de CS2 y del actualizador (no dependen de Windows).
add_executable(crosshair_test tests/crosshair_test.cpp src/crosshair.cpp src/update_core.cpp)
enable_testing()
add_test(NAME crosshair_test COMMAND crosshair_test)

if(MSVC)
  # Runtime estático: el .exe no necesita instalar Visual C++ Redistributable.
  set_property(TARGET CrosshairT1 crosshair_test PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
  target_compile_options(CrosshairT1 PRIVATE /W4 /utf-8)
  # El manifiesto va dentro de res/app.rc.
  target_link_options(CrosshairT1 PRIVATE /MANIFEST:NO)
  target_compile_options(crosshair_test PRIVATE /W4 /utf-8)
else()
  target_compile_options(CrosshairT1 PRIVATE -Wall -Wextra)
  target_link_options(CrosshairT1 PRIVATE -static -s -municode)
endif()
