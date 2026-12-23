#pragma once
#include "bridge.h"
#include <wrl/client.h>
#include <type_traits>
#include <utility>

namespace tsf {
using Microsoft::WRL::ComPtr;

template<class Derived, class Primary, class... Sinks>
class Object : public Primary, public Sinks... {
    volatile LONG refs_ = 1;

protected:
    Object() { InterlockedIncrement(&moduleLocks); }
    ~Object() { InterlockedDecrement(&moduleLocks); }
    Object(const Object&) = delete;
    Object& operator=(const Object&) = delete;

public:
    STDMETHODIMP QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid == IID_IUnknown || iid == __uuidof(Primary)) *out = static_cast<Primary*>(this);
        if constexpr (std::is_same_v<Primary, ITfTextInputProcessorEx>) {
            if (iid == __uuidof(ITfTextInputProcessor)) *out = static_cast<ITfTextInputProcessor*>(this);
        }
        ([&] { if (iid == __uuidof(Sinks)) *out = static_cast<Sinks*>(this); }(), ...);
        if (!*out) return E_NOINTERFACE;
        AddRef();
        return S_OK;
    }

    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs_); }
    STDMETHODIMP_(ULONG) Release() override {
        const ULONG left = InterlockedDecrement(&refs_);
        if (!left) delete static_cast<Derived*>(this);
        return left;
    }
};

class Advice {
    ComPtr<ITfSource> source_;
    DWORD cookie_ = TF_INVALID_COOKIE;

public:
    ~Advice() { reset(); }

    template<class Sink>
    HRESULT connect(IUnknown* host, Sink* sink) {
        ComPtr<ITfSource> source;
        HRESULT status = host->QueryInterface(IID_PPV_ARGS(&source));
        if (status != S_OK || !source) return E_NOINTERFACE;
        DWORD cookie = TF_INVALID_COOKIE;
        status = source->AdviseSink(__uuidof(Sink), sink, &cookie);
        if (status != S_OK) return status;
        source_ = std::move(source);
        cookie_ = cookie;
        return S_OK;
    }

    void reset() {
        auto source = std::move(source_);
        if (source) source->UnadviseSink(cookie_);
    }
};

}
