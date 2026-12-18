// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Actualizaciones opcionales (desactivadas hasta que el usuario las acepta).
//!
//! Es el ÚNICO archivo que usa la red, y solo así:
//!   1. GET a la API pública de GitHub con la última versión de este repositorio (`update_core::API_URL`), como
//!      mucho una vez al día o al pulsar "Buscar ahora". No se envía ningún dato del usuario ni de la app.
//!   2. Si hay una versión mayor, descarga CrosshairT1.exe y SHA256SUMS.txt solo desde las Releases de este
//!      repositorio (`update_core::DOWNLOAD_PREFIX`), por HTTPS.
//!   3. Comprueba la huella SHA-256 y deja el .exe nuevo en lugar del actual; se usa al volver a abrir la app.
//!
//! Las versiones de Steam y de Microsoft Store no usan esto: las actualiza su tienda.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
    URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

use super::sys::{exe_path, is_packaged, is_steam, wide};
use crate::i18n::tr;
use crate::update_core::{
    checksum_for, is_newer_version, json_string_value, release_asset_url, sha256_hex, API_URL, VERSION,
};

pub const CHECK_EVERY_SECONDS: i64 = 24 * 60 * 60;
const MAX_JSON: usize = 1 << 20; // 1 MB
const MAX_EXE: usize = 32 << 20; // 32 MB
const MAX_SUMS: usize = 64 << 10; // 64 KB
const SCHEME_HTTPS: i32 = 2;

static NOTIFY: AtomicUsize = AtomicUsize::new(0);
static NOTIFY_MSG: AtomicUsize = AtomicUsize::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
static STATUS: Mutex<String> = Mutex::new(String::new());
/// Versión ya instalada para el próximo inicio.
static STAGED: Mutex<String> = Mutex::new(String::new());

/// false en las versiones de Steam y de Microsoft Store (las actualiza su tienda; la de Microsoft Store, además,
/// está en una carpeta de solo lectura y la política de la tienda no permite que la app se actualice sola).
pub fn supported() -> bool {
    !is_packaged() && !is_steam()
}

/// Borra restos de la última actualización y guarda a quién avisar al terminar.
pub fn init(notify: HWND, msg: u32) {
    NOTIFY.store(notify as usize, Ordering::Relaxed);
    NOTIFY_MSG.store(msg as usize, Ordering::Relaxed);
    let current = exe_path();
    if !current.as_os_str().is_empty() {
        let _ = std::fs::remove_file(current.with_extension("exe.old"));
        let _ = std::fs::remove_file(current.with_extension("exe.new"));
    }
}

fn set_status(text: String) {
    if let Ok(mut s) = STATUS.lock() {
        *s = text;
    }
}

/// Texto para la ventana de configuración. `enabled`: si el usuario activó las actualizaciones.
pub fn status(enabled: bool) -> String {
    if !supported() {
        return if is_packaged() {
            tr(
                "La versión de Microsoft Store se actualiza desde Microsoft Store.",
                "The Microsoft Store version is updated by Microsoft Store.",
            )
            .into()
        } else {
            tr("La versión de Steam se actualiza sola desde Steam.", "The Steam version is updated by Steam.").into()
        };
    }
    if !enabled {
        return format!(
            "{}{VERSION}.",
            tr("Desactivadas: la app no se conecta a internet. Versión ", "Off: the app never goes online. Version ")
        );
    }
    let s = STATUS.lock().map(|s| s.clone()).unwrap_or_default();
    if s.is_empty() {
        format!(
            "{}{VERSION}.",
            tr(
                "Se comprueba una vez al día en las versiones oficiales de GitHub. Versión ",
                "Checked once a day against the official GitHub releases. Version "
            )
        )
    } else {
        s
    }
}

/// Inicia una comprobación en segundo plano. false si ya había una en marcha.
pub fn start_check() -> bool {
    if !supported() || RUNNING.swap(true, Ordering::SeqCst) {
        return false;
    }
    set_status(tr("Buscando actualizaciones…", "Checking for updates…").into());
    let spawned = std::thread::Builder::new().name("actualizador".into()).spawn(worker);
    if spawned.is_err() {
        RUNNING.store(false, Ordering::SeqCst);
        return false;
    }
    true
}

struct Handle(*mut core::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// GET por HTTPS. WinHTTP sigue las redirecciones de GitHub a su almacenamiento (también HTTPS).
fn http_get(url: &str, max_bytes: usize) -> Option<Vec<u8>> {
    let wurl = wide(url);
    let mut host = [0u16; 256];
    let mut path = [0u16; 2048];
    let mut uc: URL_COMPONENTS = unsafe { std::mem::zeroed() };
    uc.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
    uc.lpszHostName = host.as_mut_ptr();
    uc.dwHostNameLength = host.len() as u32;
    uc.lpszUrlPath = path.as_mut_ptr();
    uc.dwUrlPathLength = path.len() as u32;
    unsafe {
        if WinHttpCrackUrl(wurl.as_ptr(), 0, 0, &mut uc) == 0 || uc.nScheme != SCHEME_HTTPS {
            return None;
        }
        let agent = wide(&format!("CrosshairT1-updater/{VERSION}"));
        let mut session = Handle(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        ));
        if session.0.is_null() {
            // Windows anteriores a 8.1.
            session = Handle(WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            ));
        }
        if session.0.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000);
        let conn = Handle(WinHttpConnect(session.0, host.as_ptr(), uc.nPort, 0));
        if conn.0.is_null() {
            return None;
        }
        let verb = wide("GET");
        let request = Handle(WinHttpOpenRequest(
            conn.0,
            verb.as_ptr(),
            path.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return None;
        }
        let api = super::sys::from_wide(&host) == "api.github.com";
        let headers = wide("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
        let (hptr, hlen) = if api { (headers.as_ptr(), u32::MAX) } else { (std::ptr::null(), 0) };
        if WinHttpSendRequest(request.0, hptr, hlen, std::ptr::null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0
        {
            return None;
        }
        let mut code = 0u32;
        let mut size = 4u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut code as *mut u32 as *mut _,
            &mut size,
            std::ptr::null_mut(),
        ) == 0
            || code != 200
        {
            return None;
        }
        let mut out = Vec::new();
        loop {
            let mut available = 0u32;
            if WinHttpQueryDataAvailable(request.0, &mut available) == 0 {
                return None;
            }
            if available == 0 {
                return Some(out);
            }
            if out.len() + available as usize > max_bytes {
                return None;
            }
            let old = out.len();
            out.resize(old + available as usize, 0);
            let mut read = 0u32;
            if WinHttpReadData(request.0, out[old..].as_mut_ptr() as *mut _, available, &mut read) == 0 {
                return None;
            }
            out.truncate(old + read as usize);
        }
    }
}

enum Outcome {
    UpToDate,
    Installed(String),
    Failed,
    NoWrite(String),
}

fn check() -> Outcome {
    let Some(json) = http_get(API_URL, MAX_JSON) else { return Outcome::Failed };
    let json = String::from_utf8_lossy(&json);
    let tag = json_string_value(&json, "tag_name");
    if !is_newer_version(&tag, VERSION) {
        return Outcome::UpToDate;
    }
    if STAGED.lock().map(|s| *s == tag).unwrap_or(false) {
        return Outcome::Installed(tag);
    }
    let exe_url = release_asset_url(&json, "CrosshairT1.exe");
    let sums_url = release_asset_url(&json, "SHA256SUMS.txt");
    if exe_url.is_empty() || sums_url.is_empty() {
        return Outcome::Failed;
    }
    let Some(sums) = http_get(&sums_url, MAX_SUMS) else { return Outcome::Failed };
    let expected = checksum_for(&String::from_utf8_lossy(&sums), "CrosshairT1.exe");
    if expected.is_empty() {
        return Outcome::Failed;
    }
    let Some(exe) = http_get(&exe_url, MAX_EXE) else { return Outcome::Failed };
    // Un archivo dañado o cambiado no se instala nunca.
    if exe.len() < 2 || &exe[..2] != b"MZ" || sha256_hex(&exe) != expected {
        return Outcome::Failed;
    }

    // Windows deja renombrar un .exe en uso: el actual pasa a .old (se borra en el próximo inicio) y el nuevo
    // ocupa su lugar. Si algo falla, se deja todo como estaba.
    let current = exe_path();
    if current.as_os_str().is_empty() {
        return Outcome::Failed;
    }
    let fresh = current.with_extension("exe.new");
    let old = current.with_extension("exe.old");
    let written = std::fs::File::create(&fresh).and_then(|mut f| {
        use std::io::Write;
        f.write_all(&exe)?;
        f.sync_all()
    });
    if written.is_err() {
        let _ = std::fs::remove_file(&fresh);
        return Outcome::NoWrite(tag);
    }
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(&current, &old).is_err() {
        let _ = std::fs::remove_file(&fresh);
        return Outcome::NoWrite(tag);
    }
    if std::fs::rename(&fresh, &current).is_err() {
        let _ = std::fs::rename(&old, &current);
        let _ = std::fs::remove_file(&fresh);
        return Outcome::NoWrite(tag);
    }
    if let Ok(mut s) = STAGED.lock() {
        *s = tag.clone();
    }
    Outcome::Installed(tag)
}

fn worker() {
    let outcome = check();
    let installed = matches!(outcome, Outcome::Installed(_));
    set_status(match outcome {
        Outcome::UpToDate => {
            format!("{}{VERSION}).", tr("Tienes la última versión (", "You have the latest version ("))
        }
        Outcome::Installed(tag) => format!(
            "Crosshair T1 {tag}{}",
            tr(
                " está lista: se usará la próxima vez que abras la app.",
                " is ready: it will be used the next time you open the app."
            )
        ),
        Outcome::NoWrite(tag) => format!(
            "{}{tag}{}",
            tr("Hay una versión nueva (", "A new version is out ("),
            tr(
                "), pero no se puede escribir en la carpeta de la app. Descárgala desde GitHub.",
                "), but the app folder is not writable. Download it from GitHub."
            )
        ),
        Outcome::Failed => {
            tr("No se pudo comprobar. Se volverá a intentar más tarde.", "Could not check. It will try again later.")
                .into()
        }
    });
    RUNNING.store(false, Ordering::SeqCst);
    let hwnd = NOTIFY.load(Ordering::Relaxed) as HWND;
    if !hwnd.is_null() {
        unsafe { PostMessageW(hwnd, NOTIFY_MSG.load(Ordering::Relaxed) as u32, installed as usize, 0) };
    }
}
