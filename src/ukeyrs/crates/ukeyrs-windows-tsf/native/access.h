#pragma once
#include "bridge.h"
#include <wrl/client.h>
#include <initguid.h>
#include <inputscope.h>

namespace tsf {
using Microsoft::WRL::ComPtr;

template<class T>
ComPtr<T> query(IUnknown* object) {
    ComPtr<T> result;
    if (object) object->QueryInterface(IID_PPV_ARGS(&result));
    return result;
}

inline bool sameObject(IUnknown* a, IUnknown* b) {
    if (!a || !b) return false;
    if (a == b) return true;
    const auto left = query<IUnknown>(a);
    return left && left.Get() == query<IUnknown>(b).Get();
}

struct Value {
    VARIANT data{};
    ~Value() { VariantClear(&data); }
};

inline bool enabled(ITfCompartment* compartment) {
    Value value;
    if (FAILED(compartment->GetValue(&value.data))) return false;
    return value.data.vt == VT_EMPTY || (value.data.vt == VT_I4 && value.data.lVal == 0);
}

inline bool keyboardEnabled(ITfContext* context) {
    const auto manager = query<ITfCompartmentMgr>(context);
    ComPtr<ITfCompartment> disabled, empty;
    return manager &&
           manager->GetCompartment(GUID_COMPARTMENT_KEYBOARD_DISABLED, &disabled) == S_OK &&
           disabled && enabled(disabled.Get()) &&
           manager->GetCompartment(GUID_COMPARTMENT_EMPTYCONTEXT, &empty) == S_OK &&
           empty && enabled(empty.Get());
}

inline bool publicScopes(const VARIANT& value) {
    if (value.vt != VT_UNKNOWN) return false;
    const auto input = query<ITfInputScope>(value.punkVal);
    if (!input) return false;
    InputScope* scopes = nullptr;
    UINT count = 0;
    bool allowed = input->GetInputScopes(&scopes, &count) == S_OK && (!count || scopes);
    for (UINT i = 0; allowed && i < count; ++i) {
        switch (scopes[i]) {
        case IS_PASSWORD: case IS_NUMERIC_PASSWORD: case IS_NUMERIC_PIN:
        case IS_ALPHANUMERIC_PIN: case IS_ALPHANUMERIC_PIN_SET: case IS_PRIVATE:
            allowed = false;
            break;
        }
    }
    CoTaskMemFree(scopes);
    return allowed;
}

inline bool publicRange(ITfContext* context, TfEditCookie cookie, ITfRange* range) {
    ComPtr<ITfReadOnlyProperty> property;
    const HRESULT status = context->GetAppProperty(GUID_PROP_INPUTSCOPE, &property);
    if (status == S_FALSE || status == E_NOTIMPL) return true;
    if (status != S_OK || !property) return false;
    Value value;
    const HRESULT read = property->GetValue(cookie, range, &value.data);
    if (read == S_OK && value.data.vt != VT_EMPTY) return publicScopes(value.data);
    if (FAILED(read)) return false;

    // 空の値は、選択範囲に複数の入力スコープが混在する場合にも返る。
    // Giá trị rỗng cũng có thể do vùng chọn chứa nhiều phạm vi nhập khác nhau.
    BOOL empty = FALSE;
    if (range->IsEmpty(cookie, &empty) != S_OK) return false;
    if (empty) return true;
    ComPtr<IEnumTfRanges> parts;
    if (property->EnumRanges(cookie, &parts, range) != S_OK || !parts) return false;
    for (;;) {
        ComPtr<ITfRange> part;
        ULONG fetched = 0;
        const HRESULT next = parts->Next(1, &part, &fetched);
        if (next == S_FALSE) return true;
        if (next != S_OK || !part || fetched != 1) return false;
        Value scope;
        if (FAILED(property->GetValue(cookie, part.Get(), &scope.data)) ||
            (scope.data.vt != VT_EMPTY && !publicScopes(scope.data))) return false;
    }
}

inline ComPtr<ITfRange> allowedSelection(ITfContext* context, TfEditCookie cookie) {
    if (!keyboardEnabled(context)) return {};
    TF_SELECTION selection{};
    ULONG fetched = 0;
    const HRESULT status = context->GetSelection(cookie, TF_DEFAULT_SELECTION, 1, &selection, &fetched);
    ComPtr<ITfRange> range;
    range.Attach(selection.range);
    if (status != S_OK || fetched != 1 || !range || selection.style.fInterimChar ||
        !publicRange(context, cookie, range.Get())) return {};
    return range;
}

}
