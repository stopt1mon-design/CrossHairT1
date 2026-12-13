// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Ventana de términos de uso y privacidad: se acepta la primera vez y cada vez que sube kTermsVersion.
// Los textos son los de docs/legal (van dentro del .exe como recursos), así que lo que se acepta en la app
// es exactamente lo publicado en el repositorio.
#include <algorithm>
#include <cmath>

#include <dwmapi.h>

#include "app.h"
#include "resource.h"

namespace {

const wchar_t kConsentClass[] = L"CrosshairT1Terms";

const COLORREF kBgRef = RGB(10, 10, 12);
const COLORREF kPanelRef = RGB(16, 16, 19);
const COLORREF kFieldRef = RGB(26, 26, 31);
const COLORREF kFieldHotRef = RGB(36, 36, 42);
const COLORREF kBorderRef = RGB(40, 40, 47);
const COLORREF kTextRef = RGB(232, 232, 236);
const COLORREF kMutedRef = RGB(128, 128, 138);
const COLORREF kAccentRef = RGB(229, 72, 77);
const COLORREF kAccentHotRef = RGB(240, 96, 100);

enum Id { kIdText = 10, kIdTabTerms, kIdTabPrivacy, kIdCheck, kIdAccept, kIdExit, kIdLanguage };

struct State {
    HWND hwnd = nullptr;
    HWND title = nullptr, intro = nullptr, text = nullptr;
    HWND tabTerms = nullptr, tabPrivacy = nullptr, check = nullptr, accept = nullptr, exit = nullptr;
    HWND language = nullptr;
    HFONT titleFont = nullptr, font = nullptr, textFont = nullptr;
    HBRUSH bg = nullptr, panel = nullptr;
    bool askToAccept = false;  // false: solo lectura (abierta desde la bandeja)
    bool checked = false;
    bool accepted = false;
    bool english = false;
    bool privacyTab = false;
    double s = 1.0;
} st;

std::wstring Utf8ToWide(const char* data, size_t size) {
    if (size >= 3 && static_cast<unsigned char>(data[0]) == 0xEF) {  // BOM
        data += 3;
        size -= 3;
    }
    int n = MultiByteToWideChar(CP_UTF8, 0, data, static_cast<int>(size), nullptr, 0);
    std::wstring out(n, L'\0');
    MultiByteToWideChar(CP_UTF8, 0, data, static_cast<int>(size), out.data(), n);
    return out;
}

std::wstring LoadDoc(int id) {
    HRSRC res = FindResourceW(nullptr, MAKEINTRESOURCEW(id), MAKEINTRESOURCEW(10));  // RT_RCDATA
    if (!res) return L"";
    HGLOBAL mem = LoadResource(nullptr, res);
    if (!mem) return L"";
    return Utf8ToWide(static_cast<const char*>(LockResource(mem)), SizeofResource(nullptr, res));
}

void ReplaceAll(std::wstring& s, const std::wstring& from, const std::wstring& to) {
    for (size_t p = s.find(from); p != std::wstring::npos; p = s.find(from, p + to.size())) s.replace(p, from.size(), to);
}

std::wstring Trim(const std::wstring& s) {
    size_t a = s.find_first_not_of(L" \t\r");
    if (a == std::wstring::npos) return L"";
    return s.substr(a, s.find_last_not_of(L" \t\r") - a + 1);
}

// "[texto](url)" pasa a "texto (url)", y si el texto ya es la url, solo la url.
std::wstring PlainLinks(const std::wstring& line) {
    std::wstring out;
    size_t i = 0;
    while (i < line.size()) {
        size_t open = line.find(L'[', i);
        size_t mid = open == std::wstring::npos ? open : line.find(L"](", open);
        size_t close = mid == std::wstring::npos ? mid : line.find(L')', mid);
        if (close == std::wstring::npos) {
            out += line.substr(i);
            break;
        }
        std::wstring label = line.substr(open + 1, mid - open - 1);
        std::wstring url = line.substr(mid + 2, close - mid - 2);
        out += line.substr(i, open - i) + label;
        if (url.rfind(L"http", 0) == 0 && url != label) out += L" (" + url + L")";
        i = close + 1;
    }
    return out;
}

std::vector<std::wstring> Cells(const std::wstring& row) {
    std::vector<std::wstring> cells;
    std::wstring r = Trim(row);
    size_t start = 1;
    while (start < r.size()) {
        size_t bar = r.find(L'|', start);
        if (bar == std::wstring::npos) break;
        cells.push_back(Trim(r.substr(start, bar - start)));
        start = bar + 1;
    }
    return cells;
}

// Convierte el Markdown sencillo de docs/legal en texto plano legible en un cuadro de texto.
std::wstring MarkdownToText(const std::wstring& md) {
    std::vector<std::wstring> lines;
    size_t start = 0;
    while (start <= md.size()) {
        size_t nl = md.find(L'\n', start);
        lines.push_back(md.substr(start, nl == std::wstring::npos ? std::wstring::npos : nl - start));
        if (nl == std::wstring::npos) break;
        start = nl + 1;
    }

    std::wstring out;
    std::vector<std::wstring> header;
    for (size_t i = 0; i < lines.size(); ++i) {
        std::wstring line = Trim(lines[i]);
        ReplaceAll(line, L"**", L"");
        ReplaceAll(line, L"`", L"");
        line = PlainLinks(line);
        if (line.rfind(L"|", 0) == 0) {
            std::vector<std::wstring> cells = Cells(line);
            bool separator = !cells.empty() && cells[0].find_first_not_of(L"-: ") == std::wstring::npos;
            if (separator) continue;
            bool isHeader = i + 1 < lines.size() && Trim(lines[i + 1]).rfind(L"|-", 0) == 0;
            if (isHeader) {
                header = cells;
                continue;
            }
            // Cada fila de la tabla queda como "• Primera celda" y debajo "Encabezado: celda".
            out += L"• " + (cells.empty() ? L"" : cells[0]) + L"\r\n";
            for (size_t c = 1; c < cells.size(); ++c) {
                std::wstring name = c < header.size() ? header[c] + L": " : L"";
                out += L"    " + name + cells[c] + L"\r\n";
            }
            continue;
        }
        header.clear();
        if (line.rfind(L"#", 0) == 0) {
            size_t level = line.find_first_not_of(L'#');
            std::wstring h = Trim(line.substr(level == std::wstring::npos ? line.size() : level));
            // Los apartados en mayúsculas para que se distingan del texto.
            if (level > 1) CharUpperW(h.data());
            out += h + L"\r\n";
            continue;
        }
        if (line.rfind(L"- ", 0) == 0) line = L"• " + line.substr(2);
        out += line + L"\r\n";
    }
    return out;
}

int Px(double v) { return static_cast<int>(std::lround(v * st.s)); }

void SetTexts() {
    bool en = st.english;
    SetWindowTextW(st.hwnd, en ? L"Crosshair T1: terms and privacy" : L"Crosshair T1: términos y privacidad");
    SetWindowTextW(st.title, st.askToAccept ? (en ? L"Before you start" : L"Antes de empezar")
                                            : (en ? L"Terms and privacy" : L"Términos y privacidad"));
    SetWindowTextW(st.intro,
                   en ? L"Crosshair T1 is free, has no ads and collects no data. It only goes online if you turn "
                        L"on updates. Some games and tournaments ban external crosshairs; check their rules."
                      : L"Crosshair T1 es gratis, sin anuncios y no recopila datos. Solo usa internet si activas las "
                        L"actualizaciones. Algunos juegos y torneos prohíben miras externas; revisa sus normas.");
    SetWindowTextW(st.tabTerms, en ? L"Terms of use" : L"Términos de uso");
    SetWindowTextW(st.tabPrivacy, en ? L"Privacy and permissions" : L"Privacidad y permisos");
    SetWindowTextW(st.check, en ? L"I have read and accept the Terms of use and the Privacy policy"
                                : L"He leído y acepto los Términos de uso y la Política de privacidad");
    SetWindowTextW(st.accept, st.askToAccept ? (en ? L"Accept and continue" : L"Aceptar y continuar")
                                             : (en ? L"Close" : L"Cerrar"));
    SetWindowTextW(st.exit, en ? L"Decline and exit" : L"Rechazar y salir");
    SetWindowTextW(st.language, en ? L"Español" : L"English");

    int id = st.privacyTab ? (en ? IDR_PRIVACY_EN : IDR_PRIVACY_ES) : (en ? IDR_TERMS_EN : IDR_TERMS_ES);
    SetWindowTextW(st.text, MarkdownToText(LoadDoc(id)).c_str());
    SendMessageW(st.text, EM_SETSEL, 0, 0);
    SendMessageW(st.text, EM_SCROLLCARET, 0, 0);
    for (HWND b : {st.tabTerms, st.tabPrivacy, st.check, st.accept, st.exit, st.language}) InvalidateRect(b, nullptr, TRUE);
}

void Layout() {
    RECT rc;
    GetClientRect(st.hwnd, &rc);
    int w = rc.right, h = rc.bottom, m = Px(24);
    MoveWindow(st.language, w - m - Px(90), m, Px(90), Px(28), TRUE);
    MoveWindow(st.title, m, m, w - 2 * m - Px(100), Px(32), TRUE);
    MoveWindow(st.intro, m, m + Px(40), w - 2 * m, Px(42), TRUE);
    int y = m + Px(92);
    MoveWindow(st.tabTerms, m, y, Px(150), Px(32), TRUE);
    MoveWindow(st.tabPrivacy, m + Px(156), y, Px(190), Px(32), TRUE);
    y += Px(40);
    int bottom = h - m - Px(38) - (st.askToAccept ? Px(44) : 0);
    MoveWindow(st.text, m + Px(1), y + Px(1), w - 2 * m - Px(2), bottom - y - Px(12), TRUE);
    if (st.askToAccept) MoveWindow(st.check, m, bottom, w - 2 * m, Px(30), TRUE);
    int by = h - m - Px(38);
    MoveWindow(st.accept, w - m - Px(200), by, Px(200), Px(38), TRUE);
    MoveWindow(st.exit, w - m - Px(200) - Px(12) - Px(170), by, Px(170), Px(38), TRUE);
}

void DrawButton(const DRAWITEMSTRUCT* d) {
    HDC dc = d->hDC;
    RECT r = d->rcItem;
    wchar_t text[256];
    GetWindowTextW(d->hwndItem, text, 256);
    int id = static_cast<int>(d->CtlID);
    bool enabled = IsWindowEnabled(d->hwndItem) != FALSE;
    bool pressed = (d->itemState & ODS_SELECTED) != 0;
    FillRect(dc, &r, st.bg);
    SetBkMode(dc, TRANSPARENT);
    SelectObject(dc, st.font);

    if (id == kIdCheck) {
        int box = Px(18);
        RECT b{r.left, r.top + (r.bottom - r.top - box) / 2, r.left + box, 0};
        b.bottom = b.top + box;
        HBRUSH fill = CreateSolidBrush(st.checked ? kAccentRef : kFieldRef);
        FillRect(dc, &b, fill);
        DeleteObject(fill);
        if (st.checked) {
            HPEN pen = CreatePen(PS_SOLID, std::max(2, Px(2)), RGB(255, 255, 255));
            HGDIOBJ old = SelectObject(dc, pen);
            MoveToEx(dc, b.left + box * 22 / 100, b.top + box * 52 / 100, nullptr);
            LineTo(dc, b.left + box * 42 / 100, b.top + box * 72 / 100);
            LineTo(dc, b.left + box * 78 / 100, b.top + box * 30 / 100);
            SelectObject(dc, old);
            DeleteObject(pen);
        } else {
            HBRUSH border = CreateSolidBrush(kBorderRef);
            FrameRect(dc, &b, border);
            DeleteObject(border);
        }
        RECT t = r;
        t.left = b.right + Px(10);
        SetTextColor(dc, kTextRef);
        DrawTextW(dc, text, -1, &t, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        if (d->itemState & ODS_FOCUS) DrawFocusRect(dc, &t);
        return;
    }

    bool primary = id == kIdAccept;
    bool selectedTab = (id == kIdTabTerms && !st.privacyTab) || (id == kIdTabPrivacy && st.privacyTab);
    COLORREF fillColor = kFieldRef, textColor = kTextRef;
    if (primary) {
        fillColor = !enabled ? kFieldRef : pressed ? kAccentHotRef : kAccentRef;
        textColor = enabled ? RGB(255, 255, 255) : kMutedRef;
    } else if (id == kIdTabTerms || id == kIdTabPrivacy) {
        fillColor = selectedTab ? kFieldHotRef : kBgRef;
        textColor = selectedTab ? kTextRef : kMutedRef;
    } else if (pressed) {
        fillColor = kFieldHotRef;
    }
    HBRUSH fill = CreateSolidBrush(fillColor);
    HPEN pen = CreatePen(PS_SOLID, 1, selectedTab ? kAccentRef : primary && enabled ? fillColor : kBorderRef);
    HGDIOBJ oldBrush = SelectObject(dc, fill), oldPen = SelectObject(dc, pen);
    RoundRect(dc, r.left, r.top, r.right, r.bottom, Px(8), Px(8));
    SelectObject(dc, oldBrush);
    SelectObject(dc, oldPen);
    DeleteObject(fill);
    DeleteObject(pen);
    SetTextColor(dc, textColor);
    DrawTextW(dc, text, -1, &r, DT_SINGLELINE | DT_CENTER | DT_VCENTER);
    if (d->itemState & ODS_FOCUS) {
        RECT f = r;
        InflateRect(&f, -Px(3), -Px(3));
        DrawFocusRect(dc, &f);
    }
}

void Finish(bool accepted) {
    st.accepted = accepted;
    DestroyWindow(st.hwnd);
}

LRESULT CALLBACK ConsentProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
        case WM_CTLCOLORSTATIC: {
            HDC dc = reinterpret_cast<HDC>(wp);
            HWND ctl = reinterpret_cast<HWND>(lp);
            bool field = ctl == st.text;
            SetTextColor(dc, ctl == st.intro ? kMutedRef : kTextRef);
            SetBkColor(dc, field ? kPanelRef : kBgRef);
            return reinterpret_cast<LRESULT>(field ? st.panel : st.bg);
        }
        case WM_ERASEBKGND: {
            RECT rc;
            GetClientRect(hwnd, &rc);
            FillRect(reinterpret_cast<HDC>(wp), &rc, st.bg);
            // Marco del cuadro de texto.
            RECT t;
            GetWindowRect(st.text, &t);
            MapWindowPoints(nullptr, hwnd, reinterpret_cast<POINT*>(&t), 2);
            InflateRect(&t, 1, 1);
            HBRUSH border = CreateSolidBrush(kBorderRef);
            FrameRect(reinterpret_cast<HDC>(wp), &t, border);
            DeleteObject(border);
            return 1;
        }
        case WM_DRAWITEM:
            DrawButton(reinterpret_cast<const DRAWITEMSTRUCT*>(lp));
            return TRUE;
        case WM_COMMAND:
            switch (LOWORD(wp)) {
                case kIdTabTerms:
                case kIdTabPrivacy:
                    st.privacyTab = LOWORD(wp) == kIdTabPrivacy;
                    SetTexts();
                    return 0;
                case kIdLanguage:
                    st.english = !st.english;
                    SetTexts();
                    Layout();
                    return 0;
                case kIdCheck:
                    st.checked = !st.checked;
                    EnableWindow(st.accept, st.checked);
                    InvalidateRect(st.check, nullptr, TRUE);
                    return 0;
                case kIdAccept:
                    if (st.askToAccept && !st.checked) return 0;
                    Finish(st.askToAccept);
                    return 0;
                case kIdExit:
                case IDCANCEL:
                    Finish(false);
                    return 0;
            }
            break;
        case WM_CLOSE:
            Finish(false);
            return 0;
        case WM_DESTROY:
            DeleteObject(st.titleFont);
            DeleteObject(st.font);
            DeleteObject(st.textFont);
            DeleteObject(st.bg);
            DeleteObject(st.panel);
            st.hwnd = nullptr;
            return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

HFONT MakeFont(int size, int weight) {
    return CreateFontW(-Px(size), 0, 0, 0, weight, FALSE, FALSE, FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                       CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, DEFAULT_PITCH, L"Segoe UI");
}

void Open(bool askToAccept) {
    if (st.hwnd) {
        SetForegroundWindow(st.hwnd);
        return;
    }
    HINSTANCE instance = GetModuleHandleW(nullptr);
    static bool registered = false;
    if (!registered) {
        WNDCLASSEXW wc = {};
        wc.cbSize = sizeof(wc);
        wc.lpfnWndProc = ConsentProc;
        wc.hInstance = instance;
        wc.hIcon = AppIcon(32);
        wc.hIconSm = AppIcon(16);
        wc.hCursor = LoadCursor(nullptr, IDC_ARROW);
        wc.lpszClassName = kConsentClass;
        RegisterClassExW(&wc);
        registered = true;
    }

    st = State{};
    st.askToAccept = askToAccept;
    st.english = UiEnglish();
    HDC screen = GetDC(nullptr);
    st.s = GetDeviceCaps(screen, LOGPIXELSY) / 96.0;
    ReleaseDC(nullptr, screen);
    st.titleFont = MakeFont(22, FW_SEMIBOLD);
    st.font = MakeFont(14, FW_NORMAL);
    st.textFont = MakeFont(14, FW_NORMAL);
    st.bg = CreateSolidBrush(kBgRef);
    st.panel = CreateSolidBrush(kPanelRef);

    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    RECT r{0, 0, Px(680), Px(640)};
    AdjustWindowRectEx(&r, style, FALSE, 0);
    RECT work;
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &work, 0);
    int ww = r.right - r.left, wh = std::min<int>(r.bottom - r.top, work.bottom - work.top);
    st.hwnd = CreateWindowExW(0, kConsentClass, kAppTitle, style, work.left + (work.right - work.left - ww) / 2,
                              work.top + (work.bottom - work.top - wh) / 2, ww, wh, nullptr, nullptr, instance,
                              nullptr);
    if (!st.hwnd) return;
    BOOL dark = TRUE;
    DwmSetWindowAttribute(st.hwnd, 20, &dark, sizeof(dark));  // DWMWA_USE_IMMERSIVE_DARK_MODE
    COLORREF caption = kBgRef;
    DwmSetWindowAttribute(st.hwnd, 35, &caption, sizeof(caption));  // DWMWA_CAPTION_COLOR (Windows 11)

    auto make = [&](const wchar_t* cls, DWORD s, int id) {
        return CreateWindowExW(0, cls, L"", WS_CHILD | WS_VISIBLE | s, 0, 0, 10, 10, st.hwnd,
                               reinterpret_cast<HMENU>(static_cast<INT_PTR>(id)), instance, nullptr);
    };
    st.title = make(L"STATIC", SS_LEFT, 0);
    st.intro = make(L"STATIC", SS_LEFT, 0);
    st.tabTerms = make(L"BUTTON", BS_OWNERDRAW | WS_TABSTOP, kIdTabTerms);
    st.tabPrivacy = make(L"BUTTON", BS_OWNERDRAW | WS_TABSTOP, kIdTabPrivacy);
    st.text = make(L"EDIT", ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL | WS_TABSTOP, kIdText);
    st.check = make(L"BUTTON", BS_OWNERDRAW | WS_TABSTOP, kIdCheck);
    st.exit = make(L"BUTTON", BS_OWNERDRAW | WS_TABSTOP, kIdExit);
    st.accept = make(L"BUTTON", BS_OWNERDRAW | WS_TABSTOP, kIdAccept);
    st.language = make(L"BUTTON", BS_OWNERDRAW | WS_TABSTOP, kIdLanguage);
    SendMessageW(st.title, WM_SETFONT, reinterpret_cast<WPARAM>(st.titleFont), FALSE);
    for (HWND c : {st.intro, st.tabTerms, st.tabPrivacy, st.check, st.exit, st.accept, st.language})
        SendMessageW(c, WM_SETFONT, reinterpret_cast<WPARAM>(st.font), FALSE);
    SendMessageW(st.text, WM_SETFONT, reinterpret_cast<WPARAM>(st.textFont), FALSE);
    SendMessageW(st.text, EM_SETMARGINS, EC_LEFTMARGIN | EC_RIGHTMARGIN, MAKELPARAM(Px(12), Px(12)));
    if (askToAccept) {
        EnableWindow(st.accept, FALSE);
    } else {
        ShowWindow(st.check, SW_HIDE);
        ShowWindow(st.exit, SW_HIDE);
    }

    SetTexts();
    Layout();
    ShowWindow(st.hwnd, SW_SHOW);
    SetForegroundWindow(st.hwnd);
    SetFocus(askToAccept ? st.check : st.accept);
}

}  // namespace

bool ConsentEnsure() {
    Settings& s = AppSettings();
    if (s.termsAccepted >= kTermsVersion) return true;
    Open(true);
    MSG msg;
    while (st.hwnd && GetMessageW(&msg, nullptr, 0, 0) > 0) {
        if (!IsDialogMessageW(st.hwnd, &msg)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if (!st.accepted) return false;
    s.termsAccepted = kTermsVersion;
    SaveSettings(s);
    return true;
}

void ConsentShow() { Open(false); }
