#include <windows.h>
#include <msctf.h>
#include <richedit.h>
#include <wrl/client.h>
#include <cstdio>
#include "../../../crates/ukeyrs-windows-tsf/native/composition.h"

volatile LONG moduleLocks = 0;

using Microsoft::WRL::ComPtr;

static void check(bool ok, int line) {
    if (!ok) {
        printf("Composition probe failed at line %d\n", line);
        ExitProcess(1);
    }
}
#define REQUIRE(expr) check((expr), __LINE__)

static void pump(DWORD ms) {
    const auto end = GetTickCount64() + ms;
    for (;;) {
        const auto now = GetTickCount64();
        if (now >= end) return;
        MsgWaitForMultipleObjects(0, nullptr, FALSE, static_cast<DWORD>(end - now), QS_ALLINPUT);
        MSG msg;
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) DispatchMessageW(&msg);
    }
}

static bool composing(ITfContextComposition* owner) {
    ComPtr<IEnumITfCompositionView> views;
    REQUIRE(owner->EnumCompositions(&views) == S_OK && views);
    ComPtr<ITfCompositionView> view;
    ULONG count = 0;
    HRESULT hr = views->Next(1, &view, &count);
    REQUIRE((hr == S_OK && count == 1 && view) || (hr == S_FALSE && !count));
    return count == 1;
}

class ApplyLetter final : public tsf::Object<ApplyLetter, ITfEditSession> {
public:
    ComPtr<ITfContext> context;
    ComPtr<tsf::Composition> word;
    STDMETHODIMP DoEditSession(TfEditCookie cookie) override {
        auto selection = tsf::allowedSelection(context.Get(), cookie);
        REQUIRE(selection);
        const UnikeyConfig config{sizeof(UnikeyConfig), UNIKEY_CONFIG_SCHEMA_VERSION,
                                  UNIKEY_METHOD_TELEX, 0, 1, 1, 1, 1, UNIKEY_CHARSET_UTF8_NFC, 1};
        bool limit = false;
        REQUIRE(word->apply(cookie, selection.Get(), config, {tsf::Action::Letter, 'd'}, 1, limit));
        return S_OK;
    }
};

static void run(ITfThreadMgr* manager, TfClientId client, HWND edit) {
    ComPtr<ITfDocumentMgr> doc;
    REQUIRE(manager->GetFocus(&doc) == S_OK && doc);
    ComPtr<ITfContext> context;
    REQUIRE(doc->GetTop(&context) == S_OK && context);
    ComPtr<ITfContextComposition> owner;
    REQUIRE(context.As(&owner) == S_OK && !composing(owner.Get()));
    ComPtr<ApplyLetter> session;
    session.Attach(new ApplyLetter);
    session->context = context;
    auto type = [&] {
        if (!session->word || session->word->closed())
            session->word.Attach(new tsf::Composition(client, context.Get(), doc.Get()));
        HRESULT result = E_FAIL;
        REQUIRE(context->RequestEditSession(client, session.Get(), TF_ES_SYNC | TF_ES_READWRITE, &result) == S_OK);
        REQUIRE(result == S_OK);
    };
    auto expect = [&](const wchar_t* text) {
        wchar_t actual[8]{};
        REQUIRE(GetFocus() == edit && GetWindowTextW(edit, actual, 8) > 0 && wcscmp(actual, text) == 0);
    };
    type();
    type();
    pump(300);
    expect(L"\u0111");
    REQUIRE(composing(owner.Get()));
    CHARRANGE before{}, after{};
    SendMessageW(edit, EM_EXGETSEL, 0, reinterpret_cast<LPARAM>(&before));
    POINT origin{};
    REQUIRE(GetPhysicalCursorPos(&origin) && WindowFromPhysicalPoint(origin) == edit);
    puts("Move outside the editor without clicking now.");
    fflush(stdout);
    const auto end = GetTickCount64() + 8000;
    while (composing(owner.Get()) && GetTickCount64() < end) pump(30);
    pump(200);
    POINT current{};
    REQUIRE(GetPhysicalCursorPos(&current) && (current.x != origin.x || current.y != origin.y));
    REQUIRE(WindowFromPhysicalPoint(current) != edit && !composing(owner.Get()) && session->word->closed());
    SendMessageW(edit, EM_EXGETSEL, 0, reinterpret_cast<LPARAM>(&after));
    REQUIRE(before.cpMin == after.cpMin && before.cpMax == after.cpMax);
    expect(L"\u0111");
    type();
    expect(L"\u0111d");
    session->word->requestFinish(TF_ES_SYNC);
    REQUIRE(!composing(owner.Get()));
    printf("RichEdit OK: %zu bits, composition ended, focus and selection unchanged, next word independent\n", sizeof(void*) * 8);
}

int main() {
    REQUIRE(SUCCEEDED(OleInitialize(nullptr)));
    REQUIRE(LoadLibraryExW(L"msftedit.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32) != nullptr);
    ComPtr<ITfThreadMgr> manager;
    REQUIRE(CoCreateInstance(CLSID_TF_ThreadMgr, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&manager)) == S_OK);
    TfClientId client;
    REQUIRE(manager->Activate(&client) == S_OK);
    HWND window = CreateWindowW(L"STATIC", L"UKeyRs - RichEdit",
                                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN | SS_WHITERECT,
                                100, 100, 480, 200, nullptr, nullptr, nullptr, nullptr);
    HWND edit = CreateWindowW(MSFTEDIT_CLASS, nullptr, WS_VISIBLE | WS_CHILD | ES_MULTILINE,
                              10, 10, 400, 100, window, nullptr, nullptr, nullptr);
    REQUIRE(window && edit);
    SendMessageW(edit, EM_SETEDITSTYLE, SES_USECTF, SES_USECTF);
    HMODULE msctf = LoadLibraryExW(L"msctf.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    REQUIRE(msctf);
    auto scope = reinterpret_cast<decltype(&SetInputScope)>(GetProcAddress(msctf, "SetInputScope"));
    REQUIRE(scope && scope(edit, IS_TEXT) == S_OK);
    SetFocus(edit);
    pump(300);
    REQUIRE(GetFocus() == edit);
    // アプリと入力サービスの編集権限を分離して、実際の TSF コンテキストを検証する。
    // Tách quyền sửa của ứng dụng và bộ gõ để kiểm tra đúng context TSF thật.
    ComPtr<ITfClientId> ids;
    REQUIRE(manager.As(&ids) == S_OK);
    TfClientId service;
    REQUIRE(ids->GetClientId(serviceId, &service) == S_OK);
    run(manager.Get(), service, edit);
    DestroyWindow(window);
    manager->Deactivate();
    manager.Reset();
    OleUninitialize();
}
