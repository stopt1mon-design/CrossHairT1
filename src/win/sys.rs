// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Utilidades pequeñas sobre la API de Windows: textos UTF-16, rutas, portapapeles y diálogos.

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{GlobalFree, HWND, MAX_PATH};
use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Shell::{SHGetFolderPathW, CSIDL_LOCAL_APPDATA};

use crate::i18n::tr;

const CF_UNICODETEXT: u32 = 13;
/// APPMODEL_ERROR_NO_PACKAGE: la app no se ejecuta como paquete MSIX.
const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;

/// Texto terminado en cero para la API de Windows.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn wide_os(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// Texto de un búfer UTF-16 que puede acabar en cero.
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn exe_path() -> PathBuf {
    let mut buf = vec![0u16; MAX_PATH as usize];
    loop {
        let n = unsafe { GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
        if n == 0 {
            return PathBuf::new();
        }
        if n < buf.len() {
            return PathBuf::from(OsString::from_wide(&buf[..n]));
        }
        buf.resize(buf.len() * 2, 0);
    }
}

pub fn exe_dir() -> PathBuf {
    exe_path().parent().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// true si la app se ejecuta instalada como paquete MSIX (versión de Microsoft Store).
pub fn is_packaged() -> bool {
    static PACKAGED: OnceLock<bool> = OnceLock::new();
    *PACKAGED.get_or_init(|| {
        let mut len = 0u32;
        unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) != APPMODEL_ERROR_NO_PACKAGE }
    })
}

/// true si el .exe está en una biblioteca de Steam (Steam lo actualiza).
pub fn is_steam() -> bool {
    exe_path().to_string_lossy().to_lowercase().contains("\\steamapps\\")
}

/// Ruta de crosshair.ini: junto al .exe, o en %LOCALAPPDATA%\CrosshairT1 en la versión de Microsoft Store.
pub fn config_path() -> PathBuf {
    if is_packaged() {
        // La carpeta de instalación de un paquete MSIX es de solo lectura: la configuración va a
        // %LOCALAPPDATA%\CrosshairT1, que Windows guarda aparte para este paquete y borra al desinstalarlo.
        // Se pide a Windows (no a una variable de entorno, que cualquiera puede cambiar).
        let mut buf = [0u16; MAX_PATH as usize];
        let hr = unsafe {
            SHGetFolderPathW(
                std::ptr::null_mut(),
                CSIDL_LOCAL_APPDATA as i32,
                std::ptr::null_mut(),
                0,
                buf.as_mut_ptr(),
            )
        };
        if hr >= 0 {
            let dir = PathBuf::from(OsString::from_wide(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]))
                .join("CrosshairT1");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("crosshair.ini");
        }
    }
    exe_dir().join("crosshair.ini")
}

/// Ruta absoluta tal cual; relativa, junto al .exe.
pub fn resolve_app_path(path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if path.is_empty() || p.is_absolute() || path.starts_with('\\') || path.starts_with('/') {
        p
    } else {
        exe_dir().join(p)
    }
}

pub fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

pub fn copy_text(owner: HWND, text: &str) {
    let w = wide(text);
    unsafe {
        if OpenClipboard(owner) == 0 {
            return;
        }
        EmptyClipboard();
        let bytes = w.len() * 2;
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if !mem.is_null() {
            let dst = GlobalLock(mem) as *mut u16;
            if !dst.is_null() {
                std::ptr::copy_nonoverlapping(w.as_ptr(), dst, w.len());
                GlobalUnlock(mem);
                if SetClipboardData(CF_UNICODETEXT, mem).is_null() {
                    GlobalFree(mem);
                }
            } else {
                GlobalFree(mem);
            }
        }
        CloseClipboard();
    }
}

pub fn paste_text(owner: HWND) -> String {
    let mut text = String::new();
    unsafe {
        if OpenClipboard(owner) == 0 {
            return text;
        }
        let data = GetClipboardData(CF_UNICODETEXT);
        if !data.is_null() {
            let ptr = GlobalLock(data) as *const u16;
            if !ptr.is_null() {
                let mut n = 0;
                while *ptr.add(n) != 0 && n < 4096 {
                    n += 1;
                }
                text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n));
                GlobalUnlock(data);
            }
        }
        CloseClipboard();
    }
    text
}

/// Diálogo de Windows para elegir una imagen. Vacío si se cancela.
pub fn pick_image(owner: HWND) -> String {
    let mut file = [0u16; 1024];
    let filter: Vec<u16> = tr(
        "Imágenes (PNG, BMP, JPG, GIF)\0*.png;*.bmp;*.jpg;*.jpeg;*.gif\0\0",
        "Images (PNG, BMP, JPG, GIF)\0*.png;*.bmp;*.jpg;*.jpeg;*.gif\0\0",
    )
    .encode_utf16()
    .collect();
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file.as_mut_ptr();
    ofn.nMaxFile = file.len() as u32;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        from_wide(&file)
    } else {
        String::new()
    }
}

pub fn hiword(v: usize) -> u32 {
    ((v >> 16) & 0xFFFF) as u32
}

/// Coordenadas con signo de un LPARAM de ratón.
pub fn point_from_lparam(lp: isize) -> (i32, i32) {
    ((lp & 0xFFFF) as u16 as i16 as i32, ((lp >> 16) & 0xFFFF) as u16 as i16 as i32)
}
