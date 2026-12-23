#include <windows.h>
#include <msctf.h>
#include <shellapi.h>
#include <wrl/client.h>
#include "profile.h"
#include "input_channel.h"

extern "C" int ukeyrs_active_profile() {
    const HRESULT init = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    if (FAILED(init) && init != RPC_E_CHANGED_MODE) return -1;
    Microsoft::WRL::ComPtr<ITfInputProcessorProfileMgr> manager;
    TF_INPUTPROCESSORPROFILE profile{};
    int result = -1;
    if (SUCCEEDED(CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                                   IID_PPV_ARGS(&manager))) &&
        manager->GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD, &profile) == S_OK) {
        result = profile.clsid == serviceId && profile.guidProfile == profileId;
    }
    manager.Reset();
    if (SUCCEEDED(init)) CoUninitialize();
    return result;
}

namespace {
constexpr UINT callback = WM_APP + 1;
NOTIFYICONDATAW icon{};
UINT taskbarCreated;
using Notify = void (*)(bool);
Notify notify;

using input_channel::ComPtr;
ComPtr<ITfThreadMgr> threadManager;
ComPtr<ITfCompartment> settings;
TfClientId client = TF_CLIENTID_NULL;
DWORD published = 0;
void connectInput() {
    if (CoCreateInstance(CLSID_TF_ThreadMgr, nullptr, CLSCTX_INPROC_SERVER,
                         IID_PPV_ARGS(&threadManager)) != S_OK ||
        FAILED(threadManager->Activate(&client))) return;
    settings = input_channel::open(threadManager.Get(), input_channel::settings);
}

HICON modeIcon(bool vietnamese) {
    const int size = GetSystemMetrics(SM_CXSMICON);
    HDC screen = GetDC(nullptr);
    HDC dc = CreateCompatibleDC(screen);
    HBITMAP color = CreateCompatibleBitmap(screen, size, size);
    HBITMAP mask = CreateBitmap(size, size, 1, 1, nullptr);
    ReleaseDC(nullptr, screen);
    auto previous = SelectObject(dc, mask);
    PatBlt(dc, 0, 0, size, size, BLACKNESS);
    SelectObject(dc, color);
    HBRUSH brush = CreateSolidBrush(vietnamese ? RGB(0, 102, 204) : RGB(70, 75, 83));
    RECT bounds{0, 0, size, size};
    FillRect(dc, &bounds, brush);
    HFONT font = CreateFontW(-size + 2, 0, 0, 0, FW_BOLD, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
                             0, 0, ANTIALIASED_QUALITY, DEFAULT_PITCH, L"Segoe UI");
    auto oldFont = SelectObject(dc, font);
    SetTextColor(dc, RGB(255, 255, 255));
    SetBkMode(dc, TRANSPARENT);
    DrawTextW(dc, vietnamese ? L"V" : L"E", 1, &bounds, DT_SINGLELINE | DT_CENTER | DT_VCENTER);
    SelectObject(dc, oldFont);
    SelectObject(dc, previous);
    ICONINFO info{TRUE, 0, 0, mask, color};
    HICON result = CreateIconIndirect(&info);
    DeleteObject(font);
    DeleteObject(brush);
    DeleteObject(mask);
    DeleteObject(color);
    DeleteDC(dc);
    return result;
}

LRESULT CALLBACK messages(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    if (msg == callback) {
        if (l == WM_LBUTTONUP || l == WM_RBUTTONUP) notify(l == WM_RBUTTONUP);
        return 0;
    }
    // Explorer の再起動時は、以前の登録が消えている。
    // Khi Explorer khởi động lại, biểu tượng đã đăng ký trước đó không còn.
    if (msg == taskbarCreated && icon.hIcon) Shell_NotifyIconW(NIM_ADD, &icon);
    return DefWindowProcW(hwnd, msg, w, l);
}
}

extern "C" bool tray_publish(DWORD bits) {
    if (!settings || bits >= (1u << 18)) return false;
    // 同じ設定でも新しい世代なら一時的な入力モードを上書きする。
    // Phân biệt lần phát mới để thay chế độ tạm kể cả khi cấu hình không đổi.
    const DWORD generation = (published >> 18) % 0x3fff + 1;
    published = (generation << 18) | bits;
    if (input_channel::write(settings.Get(), client, published)) return true;
    published = 0;
    return false;
}

extern "C" void tray_close() {
    published = 0;
    if (settings) input_channel::write(settings.Get(), client, 0);
    settings.Reset();
    if (client != TF_CLIENTID_NULL) threadManager->Deactivate();
    client = TF_CLIENTID_NULL;
    threadManager.Reset();
    if (icon.hWnd) {
        Shell_NotifyIconW(NIM_DELETE, &icon);
        DestroyWindow(icon.hWnd);
    }
    if (icon.hIcon) DestroyIcon(icon.hIcon);
    icon = {};
}

extern "C" bool tray_mode(bool vietnamese) {
    HICON image = modeIcon(vietnamese);
    if (!image) return false;
    const DWORD op = icon.hIcon ? NIM_MODIFY : NIM_ADD;
    if (icon.hIcon) DestroyIcon(icon.hIcon);
    icon.hIcon = image;
    wcscpy_s(icon.szTip, vietnamese ? L"UKeyRs (V)" : L"UKeyRs (E)");
    return Shell_NotifyIconW(op, &icon) != FALSE;
}

extern "C" bool tray_open(Notify handler, bool vietnamese) {
    notify = handler;
    taskbarCreated = RegisterWindowMessageW(L"TaskbarCreated");
    WNDCLASSW wc{};
    wc.lpfnWndProc = messages;
    wc.hInstance = GetModuleHandleW(nullptr);
    wc.lpszClassName = L"UKeyRs.Tray";
    if (!RegisterClassW(&wc)) return false;
    icon.cbSize = sizeof(icon);
    icon.hWnd = CreateWindowW(wc.lpszClassName, L"UKeyRs", WS_POPUP, 0, 0, 0, 0,
                             nullptr, nullptr, wc.hInstance, nullptr);
    icon.uID = 1;
    icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    icon.uCallbackMessage = callback;
    if (icon.hWnd && tray_mode(vietnamese)) {
        connectInput();
        return true;
    }
    tray_close();
    return false;
}

extern "C" UINT tray_show(HMENU menu) {
    POINT point{};
    if (!GetCursorPos(&point)) return 0;
    SetForegroundWindow(icon.hWnd);
    const UINT action = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                                       point.x, point.y, 0, icon.hWnd, nullptr);
    PostMessageW(icon.hWnd, WM_NULL, 0, 0);
    return action;
}
