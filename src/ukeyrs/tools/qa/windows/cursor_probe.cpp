#include "../../../crates/ukeyrs-windows-tsf/native/cursor_watch.h"
#include <cstdio>

namespace {
struct Trial {
    tsf::CursorWatch watch;
    unsigned calls = 0;
    DWORD thread = GetCurrentThreadId();

    static void moved(void* data) {
        auto& trial = *static_cast<Trial*>(data);
        if (GetCurrentThreadId() != trial.thread) ExitProcess(10);
        ++trial.calls;
        trial.watch.stop();
    }
};

void pump(DWORD milliseconds) {
    const auto end = GetTickCount64() + milliseconds;
    for (;;) {
        const auto now = GetTickCount64();
        if (now >= end) return;
        MsgWaitForMultipleObjects(0, nullptr, FALSE, static_cast<DWORD>(end - now), QS_ALLINPUT);
        MSG message;
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) DispatchMessageW(&message);
    }
}
}

int main() {
    const HWND foreground = GetForegroundWindow();
    Trial cancelled, active;
    if (!foreground || !cancelled.watch.start(&cancelled, Trial::moved)) return 1;
    pump(500);
    if (cancelled.calls || cancelled.watch.moved()) return 2;
    // 古いタイマー通知をキューに残してから、別の単語に切り替える。
    // Giữ thông báo cũ trong hàng đợi để thử chuyển sang từ khác trước khi xử lý.
    Sleep(50);
    MSG pending;
    if (!PeekMessageW(&pending, nullptr, WM_TIMER, WM_TIMER, PM_NOREMOVE)) return 3;
    cancelled.watch.stop();
    if (!active.watch.start(&active, Trial::moved)) return 4;
    pump(150);
    if (cancelled.calls || active.calls) return 5;
    puts("Move the pointer without clicking now.");
    fflush(stdout);
    const auto end = GetTickCount64() + 8000;
    while (!active.calls && GetTickCount64() < end) pump(50);
    pump(250);
    if (GetForegroundWindow() != foreground) return 6;
    if (active.calls != 1 || cancelled.calls || active.watch.moved()) return 7;
    printf("Cursor OK: %zu bits, stationary=0 cancelled=0 moved=1 focus unchanged\n", sizeof(void*) * 8);
}
