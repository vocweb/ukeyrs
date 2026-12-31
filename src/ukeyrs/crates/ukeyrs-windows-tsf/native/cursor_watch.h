#pragma once
#include <windows.h>
#include <commctrl.h>

namespace tsf {

class CursorWatch final {
    using Callback = void (*)(void*);
    static constexpr UINT_PTR timer = 1;
    static constexpr UINT intervalMs = 16;
    HWND window_ = nullptr;
    POINT origin_{};
    void* owner_ = nullptr;
    Callback notify_ = nullptr;

    static LRESULT CALLBACK dispatch(HWND window, UINT message, WPARAM w, LPARAM l,
                                     UINT_PTR id, DWORD_PTR data) {
        auto& watch = *reinterpret_cast<CursorWatch*>(data);
        if (message == WM_TIMER && w == timer) {
            if (watch.window_ == window && watch.moved()) watch.notify_(watch.owner_);
            return 0;
        }
        if (message == WM_NCDESTROY) {
            RemoveWindowSubclass(window, dispatch, id);
            watch.reset();
        }
        return DefSubclassProc(window, message, w, l);
    }

    void reset() {
        window_ = nullptr;
        origin_ = {};
        owner_ = nullptr;
        notify_ = nullptr;
    }

public:
    CursorWatch() = default;
    CursorWatch(const CursorWatch&) = delete;
    CursorWatch& operator=(const CursorWatch&) = delete;
    ~CursorWatch() { stop(); }

    bool start(void* owner, Callback notify) {
        if (window_) return true;
        POINT origin;
        if (!GetPhysicalCursorPos(&origin)) return false;
        // KillTimer 後の通知が DLL の関数を呼ばないよう、単語専用のウィンドウに送る。
        // Gửi vào cửa sổ riêng của từ để thông báo sau KillTimer không gọi hàm trong DLL đã gỡ.
        HWND window = CreateWindowExW(0, L"STATIC", nullptr, 0, 0, 0, 0, 0, HWND_MESSAGE,
                                      nullptr, nullptr, nullptr);
        if (!window) return false;
        if (!SetWindowSubclass(window, dispatch, timer, reinterpret_cast<DWORD_PTR>(this))) {
            DestroyWindow(window);
            return false;
        }
        window_ = window;
        origin_ = origin;
        owner_ = owner;
        notify_ = notify;
        if (SetTimer(window, timer, intervalMs, nullptr)) return true;
        stop();
        return false;
    }

    bool moved() const {
        POINT point;
        return window_ && GetPhysicalCursorPos(&point) && (point.x != origin_.x || point.y != origin_.y);
    }

    void stop() {
        HWND window = window_;
        if (!window) return;
        reset();
        KillTimer(window, timer);
        RemoveWindowSubclass(window, dispatch, timer);
        DestroyWindow(window);
    }
};

}
