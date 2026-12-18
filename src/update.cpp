// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Actualizaciones opcionales (desactivadas hasta que el usuario las acepta).
//
// Es el ÚNICO archivo que usa la red, y solo así:
//   1. GET a la API pública de GitHub con la última versión de este repositorio (kUpdateApiUrl), como mucho una
//      vez al día o al pulsar "Buscar ahora". No se envía ningún dato del usuario ni de la app.
//   2. Si hay una versión mayor, descarga CrosshairT1.exe y SHA256SUMS.txt solo desde las Releases de este
//      repositorio (kUpdateDownloadPrefix), por HTTPS.
//   3. Comprueba la huella SHA-256 y deja el .exe nuevo en lugar del actual; se usa al volver a abrir la app.
// La versión de Steam no usa esto: Steam la actualiza solo.
#include "app.h"

#include <winhttp.h>

#include <atomic>
#include <ctime>

#include "resource.h"
#include "update_core.h"

#ifndef WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
#define WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY 4
#endif

namespace {

constexpr long long kCheckEverySeconds = 24 * 60 * 60;
constexpr size_t kMaxJson = 1 << 20;        // 1 MB
constexpr size_t kMaxExe = 32 << 20;        // 32 MB
constexpr size_t kMaxSums = 64 << 10;       // 64 KB

HWND gNotify = nullptr;
UINT gNotifyMsg = 0;
std::atomic<bool> gRunning{false};
CRITICAL_SECTION gLock;
std::wstring gStatus;       // protegido por gLock
std::string gStagedTag;     // versión ya instalada para el próximo inicio (protegido por gLock)
bool gInitialized = false;

std::wstring Widen(const std::string& s) {
    int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), static_cast<int>(s.size()), nullptr, 0);
    std::wstring out(n, L'\0');
    MultiByteToWideChar(CP_UTF8, 0, s.data(), static_cast<int>(s.size()), out.data(), n);
    return out;
}

void SetStatus(const std::wstring& text) {
    EnterCriticalSection(&gLock);
    gStatus = text;
    LeaveCriticalSection(&gLock);
}

std::wstring ExePath() {
    std::wstring path(MAX_PATH, L'\0');
    for (;;) {
        DWORD n = GetModuleFileNameW(nullptr, path.data(), static_cast<DWORD>(path.size()));
        if (n == 0) return L"";
        if (n < path.size()) {
            path.resize(n);
            return path;
        }
        path.resize(path.size() * 2);
    }
}

struct Handle {
    HINTERNET h = nullptr;
    explicit Handle(HINTERNET v) : h(v) {}
    ~Handle() {
        if (h) WinHttpCloseHandle(h);
    }
    Handle(const Handle&) = delete;
    Handle& operator=(const Handle&) = delete;
};

// GET por HTTPS. WinHTTP sigue las redirecciones de GitHub a su almacenamiento (también HTTPS).
bool HttpGet(const std::string& url, size_t maxBytes, std::string* out) {
    out->clear();
    std::wstring wurl = Widen(url);
    URL_COMPONENTS uc = {};
    uc.dwStructSize = sizeof(uc);
    wchar_t host[256] = {}, path[2048] = {};
    uc.lpszHostName = host;
    uc.dwHostNameLength = 256;
    uc.lpszUrlPath = path;
    uc.dwUrlPathLength = 2048;
    if (!WinHttpCrackUrl(wurl.c_str(), 0, 0, &uc) || uc.nScheme != INTERNET_SCHEME_HTTPS) return false;

    std::wstring agent = L"CrosshairT1-updater/" + Widen(CT1_VERSION_STR);
    Handle session(WinHttpOpen(agent.c_str(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_NO_PROXY_NAME,
                               WINHTTP_NO_PROXY_BYPASS, 0));
    if (!session.h) {  // Windows anteriores a 8.1
        session.h = WinHttpOpen(agent.c_str(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_NO_PROXY_NAME,
                                WINHTTP_NO_PROXY_BYPASS, 0);
    }
    if (!session.h) return false;
    WinHttpSetTimeouts(session.h, 10000, 10000, 15000, 30000);
    Handle conn(WinHttpConnect(session.h, host, uc.nPort, 0));
    if (!conn.h) return false;
    Handle request(WinHttpOpenRequest(conn.h, L"GET", path, nullptr, WINHTTP_NO_REFERER,
                                      WINHTTP_DEFAULT_ACCEPT_TYPES, WINHTTP_FLAG_SECURE));
    if (!request.h) return false;
    const wchar_t* headers = L"Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n";
    bool api = wcscmp(host, L"api.github.com") == 0;
    if (!WinHttpSendRequest(request.h, api ? headers : WINHTTP_NO_ADDITIONAL_HEADERS, api ? -1L : 0,
                            WINHTTP_NO_REQUEST_DATA, 0, 0, 0) ||
        !WinHttpReceiveResponse(request.h, nullptr)) {
        return false;
    }
    DWORD status = 0, size = sizeof(status);
    if (!WinHttpQueryHeaders(request.h, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                             WINHTTP_HEADER_NAME_BY_INDEX, &status, &size, WINHTTP_NO_HEADER_INDEX) ||
        status != 200) {
        return false;
    }
    for (;;) {
        DWORD available = 0;
        if (!WinHttpQueryDataAvailable(request.h, &available)) return false;
        if (available == 0) return true;
        if (out->size() + available > maxBytes) return false;
        size_t old = out->size();
        out->resize(old + available);
        DWORD read = 0;
        if (!WinHttpReadData(request.h, out->data() + old, available, &read)) return false;
        out->resize(old + read);
    }
}

bool WriteFileAll(const std::wstring& path, const std::string& data) {
    HANDLE f = CreateFileW(path.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (f == INVALID_HANDLE_VALUE) return false;
    DWORD written = 0;
    bool ok = WriteFile(f, data.data(), static_cast<DWORD>(data.size()), &written, nullptr) && written == data.size();
    ok = FlushFileBuffers(f) && ok;
    CloseHandle(f);
    if (!ok) DeleteFileW(path.c_str());
    return ok;
}

enum class Result { UpToDate, Installed, Failed, NoWrite };

Result Check(std::string* tag) {
    std::string json;
    if (!HttpGet(kUpdateApiUrl, kMaxJson, &json)) return Result::Failed;
    *tag = JsonStringValue(json, "tag_name");
    if (!IsNewerVersion(*tag, CT1_VERSION_STR)) return Result::UpToDate;
    EnterCriticalSection(&gLock);
    bool staged = gStagedTag == *tag;
    LeaveCriticalSection(&gLock);
    if (staged) return Result::Installed;

    std::string exeUrl = ReleaseAssetUrl(json, "CrosshairT1.exe");
    std::string sumsUrl = ReleaseAssetUrl(json, "SHA256SUMS.txt");
    if (exeUrl.empty() || sumsUrl.empty()) return Result::Failed;
    std::string sums, exe;
    if (!HttpGet(sumsUrl, kMaxSums, &sums)) return Result::Failed;
    std::string expected = ChecksumFor(sums, "CrosshairT1.exe");
    if (expected.empty() || !HttpGet(exeUrl, kMaxExe, &exe)) return Result::Failed;
    // Un archivo dañado o cambiado no se instala nunca.
    if (exe.size() < 2 || exe[0] != 'M' || exe[1] != 'Z' || Sha256Hex(exe.data(), exe.size()) != expected) {
        return Result::Failed;
    }

    // Windows deja renombrar un .exe en uso: el actual pasa a .old (se borra en el próximo inicio) y el nuevo
    // ocupa su lugar. Si algo falla, se deja todo como estaba.
    std::wstring current = ExePath();
    if (current.empty()) return Result::Failed;
    std::wstring fresh = current + L".new", old = current + L".old";
    if (!WriteFileAll(fresh, exe)) return Result::NoWrite;
    DeleteFileW(old.c_str());
    if (!MoveFileExW(current.c_str(), old.c_str(), MOVEFILE_REPLACE_EXISTING)) {
        DeleteFileW(fresh.c_str());
        return Result::NoWrite;
    }
    if (!MoveFileExW(fresh.c_str(), current.c_str(), 0)) {
        MoveFileExW(old.c_str(), current.c_str(), 0);
        DeleteFileW(fresh.c_str());
        return Result::NoWrite;
    }
    EnterCriticalSection(&gLock);
    gStagedTag = *tag;
    LeaveCriticalSection(&gLock);
    return Result::Installed;
}

DWORD WINAPI Worker(LPVOID) {
    std::string tag;
    Result r = Check(&tag);
    std::wstring wtag = Widen(tag);
    switch (r) {
        case Result::UpToDate:
            SetStatus(Tr(L"Tienes la última versión (", L"You have the latest version (") +
                      Widen(CT1_VERSION_STR) + L").");
            break;
        case Result::Installed:
            SetStatus(Tr(L"Crosshair T1 ", L"Crosshair T1 ") + wtag +
                      Tr(L" está lista: se usará la próxima vez que abras la app.",
                         L" is ready: it will be used the next time you open the app."));
            break;
        case Result::NoWrite:
            SetStatus(Tr(L"Hay una versión nueva (", L"A new version is out (") + wtag +
                      Tr(L"), pero no se puede escribir en la carpeta de la app. Descárgala desde GitHub.",
                         L"), but the app folder is not writable. Download it from GitHub."));
            break;
        case Result::Failed:
            SetStatus(Tr(L"No se pudo comprobar. Se volverá a intentar más tarde.",
                         L"Could not check. It will try again later."));
            break;
    }
    gRunning = false;
    if (gNotify) PostMessageW(gNotify, gNotifyMsg, r == Result::Installed ? 1 : 0, 0);
    return 0;
}

}  // namespace

bool UpdateSupported() {
    // Las versiones de Steam y de Microsoft Store las actualiza su tienda (la de Microsoft Store, además, está en
    // una carpeta de solo lectura y la política de la tienda no permite que la app se actualice sola).
    if (AppIsPackaged()) return false;
    std::wstring path = ExePath();
    CharLowerW(path.data());
    return path.find(L"\\steamapps\\") == std::wstring::npos;
}

void UpdateInit(HWND notify, UINT msg) {
    if (!gInitialized) {
        InitializeCriticalSection(&gLock);
        gInitialized = true;
    }
    gNotify = notify;
    gNotifyMsg = msg;
    // Restos de una actualización anterior.
    std::wstring current = ExePath();
    if (!current.empty()) {
        DeleteFileW((current + L".old").c_str());
        DeleteFileW((current + L".new").c_str());
    }
}

void UpdateCheckNow() {
    if (!gInitialized || !UpdateSupported() || AppSettings().updates != 1 || gRunning.exchange(true)) return;
    AppSettings().updatesLastCheck = static_cast<long long>(std::time(nullptr));
    AppChanged(false);  // guarda la hora de la comprobación
    SetStatus(Tr(L"Buscando actualizaciones…", L"Checking for updates…"));
    HANDLE thread = CreateThread(nullptr, 0, Worker, nullptr, 0, nullptr);
    if (thread) {
        CloseHandle(thread);
    } else {
        gRunning = false;
    }
}

void UpdateMaybeCheck() {
    long long now = static_cast<long long>(std::time(nullptr));
    long long last = AppSettings().updatesLastCheck;
    if (now - last >= kCheckEverySeconds || last > now) UpdateCheckNow();
}

std::wstring UpdateStatus() {
    if (!UpdateSupported()) {
        if (AppIsPackaged()) return Tr(L"La versión de Microsoft Store se actualiza desde Microsoft Store.",
                                       L"The Microsoft Store version is updated by Microsoft Store.");
        return Tr(L"La versión de Steam se actualiza sola desde Steam.", L"The Steam version is updated by Steam.");
    }
    if (AppSettings().updates != 1) {
        return Tr(L"Desactivadas: la app no se conecta a internet. Versión ", L"Off: the app never goes online. Version ") +
               Widen(CT1_VERSION_STR) + L".";
    }
    std::wstring s;
    if (gInitialized) {
        EnterCriticalSection(&gLock);
        s = gStatus;
        LeaveCriticalSection(&gLock);
    }
    if (s.empty()) {
        s = Tr(L"Se comprueba una vez al día en las versiones oficiales de GitHub. Versión ",
               L"Checked once a day against the official GitHub releases. Version ") +
            Widen(CT1_VERSION_STR) + L".";
    }
    return s;
}
