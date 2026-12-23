#pragma once
#include <windows.h>
#include <msctf.h>
#include <wrl/client.h>

namespace input_channel {
using Microsoft::WRL::ComPtr;
// セッション内の TSF では DWORD 一つで設定と世代を不可分に渡す。
// Một DWORD trong phiên TSF chuyển đồng thời cấu hình và thế hệ, không để lộ bản ghi dở dang.
inline constexpr GUID settings = {0xc6cf74b0,0x52c5,0x40bb,{0xb6,0xa6,0x57,0xae,0x57,0x96,0xdd,0x9e}};

inline ComPtr<ITfCompartment> open(ITfThreadMgr* thread, REFGUID id) {
    ComPtr<ITfCompartmentMgr> manager;
    ComPtr<ITfCompartment> slot;
    if (thread->GetGlobalCompartment(&manager) == S_OK && manager)
        manager->GetCompartment(id, &slot);
    return slot;
}

inline DWORD read(ITfCompartment* slot) {
    if (!slot) return 0;
    VARIANT data{};
    const bool valid = slot->GetValue(&data) == S_OK && data.vt == VT_I4;
    const DWORD value = valid ? static_cast<DWORD>(data.lVal) : 0;
    VariantClear(&data);
    return value;
}

inline bool write(ITfCompartment* slot, TfClientId client, DWORD value) {
    VARIANT data{};
    data.vt = VT_I4;
    data.lVal = static_cast<LONG>(value);
    return slot && slot->SetValue(client, &data) == S_OK;
}
}
