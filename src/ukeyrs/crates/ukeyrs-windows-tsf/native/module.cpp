#include "bridge.h"

// Rust 側の DLL 初期化と競合せず、自分の DLL からアイコンを取得するため。
// Dùng chính DLL này để lấy biểu tượng mà không xung đột với khởi tạo DLL của Rust.
extern "C" IMAGE_DOS_HEADER __ImageBase;
HMODULE moduleHandle = reinterpret_cast<HMODULE>(&__ImageBase);
volatile LONG moduleLocks = 0;

namespace {
class ClassFactory final : public IClassFactory {
    volatile LONG serverLocks = 0;

public:
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** object) noexcept override {
        if (!object) return E_POINTER;
        *object = nullptr;
        if (iid != IID_IUnknown && iid != IID_IClassFactory) return E_NOINTERFACE;
        *object = static_cast<IClassFactory*>(this);
        AddRef();
        return S_OK;
    }

    ULONG STDMETHODCALLTYPE AddRef() noexcept override {
        return InterlockedIncrement(&moduleLocks);
    }

    ULONG STDMETHODCALLTYPE Release() noexcept override {
        return InterlockedDecrement(&moduleLocks);
    }

    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer, REFIID iid, void** object) noexcept override {
        if (!object) return E_POINTER;
        *object = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        return createService(iid, object);
    }

    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) noexcept override {
        if (lock) {
            InterlockedIncrement(&moduleLocks);
            InterlockedIncrement(&serverLocks);
        } else {
            LONG count = InterlockedCompareExchange(&serverLocks, 0, 0);
            for (;;) {
                if (count == 0) return E_UNEXPECTED;
                const LONG previous = InterlockedCompareExchange(&serverLocks, count - 1, count);
                if (previous == count) break;
                count = previous;
            }
            InterlockedDecrement(&moduleLocks);
        }
        return S_OK;
    }
};

ClassFactory factory;
}

HRESULT WINAPI getClassObject(REFCLSID clsid, REFIID iid, void** object) noexcept {
    if (!object) return E_POINTER;
    *object = nullptr;
    if (clsid != serviceId) return CLASS_E_CLASSNOTAVAILABLE;
    return factory.QueryInterface(iid, object);
}

HRESULT WINAPI canUnloadNow() noexcept {
    return InterlockedCompareExchange(&moduleLocks, 0, 0) == 0 ? S_OK : S_FALSE;
}

extern "C" HRESULT WINAPI bridge_class_object(const CLSID* clsid, const IID* iid, void** object) noexcept {
    if (!clsid || !iid) {
        if (object) *object = nullptr;
        return E_POINTER;
    }
    return getClassObject(*clsid, *iid, object);
}

extern "C" HRESULT WINAPI bridge_can_unload() noexcept {
    return canUnloadNow();
}

extern "C" HRESULT WINAPI bridge_register() noexcept {
    return registerService();
}

extern "C" HRESULT WINAPI bridge_unregister() noexcept {
    return unregisterService();
}
