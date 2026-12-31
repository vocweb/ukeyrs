#include "bridge.h"
#include <cwchar>
#include <wrl/client.h>

namespace {
using Microsoft::WRL::ComPtr;

constexpr LANGID language = 0x042a;
constexpr wchar_t displayName[] = L"UKeyRs";
constexpr wchar_t inproc[] = L"InprocServer32";
constexpr wchar_t threading[] = L"ThreadingModel";
constexpr wchar_t apartment[] = L"Apartment";
constexpr DWORD pathCapacity = 32768;
constexpr REGSAM view = sizeof(void*) == 8 ? KEY_WOW64_64KEY : KEY_WOW64_32KEY;

struct Key {
    HKEY handle = nullptr;
    bool created = false;

    ~Key() {
        if (handle) RegCloseKey(handle);
    }

    LSTATUS open(HKEY parent, const wchar_t* name, bool create) noexcept {
        constexpr REGSAM access = KEY_READ | KEY_WRITE | view;
        if (!create) return RegOpenKeyExW(parent, name, 0, access, &handle);
        DWORD disposition = 0;
        const LSTATUS status = RegCreateKeyExW(parent, name, 0, nullptr, REG_OPTION_NON_VOLATILE,
                                               access, nullptr, &handle, &disposition);
        created = status == ERROR_SUCCESS && disposition == REG_CREATED_NEW_KEY;
        return status;
    }
};

HRESULT setString(HKEY key, const wchar_t* name, const wchar_t* value) noexcept {
    if (!value) return HRESULT_FROM_WIN32(RegDeleteValueW(key, name));
    const DWORD bytes = static_cast<DWORD>((std::wcslen(value) + 1) * sizeof(wchar_t));
    return HRESULT_FROM_WIN32(RegSetValueExW(key, name, 0, REG_SZ,
                                           reinterpret_cast<const BYTE*>(value), bytes));
}

HRESULT hasProfile(ITfInputProcessorProfileMgr* profiles) noexcept {
    ComPtr<IEnumTfInputProcessorProfiles> items;
    HRESULT hr = profiles->EnumProfiles(language, items.GetAddressOf());
    if (FAILED(hr)) return hr;
    TF_INPUTPROCESSORPROFILE item{};
    ULONG fetched = 0;
    while ((hr = items->Next(1, &item, &fetched)) == S_OK && fetched == 1) {
        if (item.dwProfileType == TF_PROFILETYPE_INPUTPROCESSOR &&
            item.clsid == serviceId && item.guidProfile == profileId) return S_OK;
    }
    return FAILED(hr) ? hr : S_FALSE;
}

HRESULT updateProfile(bool install, const wchar_t* path, DWORD length) noexcept {
    ComPtr<ITfInputProcessorProfileMgr> profiles;
    HRESULT hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles, nullptr, CLSCTX_INPROC_SERVER,
                                  IID_PPV_ARGS(profiles.GetAddressOf()));
    if (FAILED(hr)) return hr;
    ComPtr<ITfCategoryMgr> categories;
    hr = CoCreateInstance(CLSID_TF_CategoryMgr, nullptr, CLSCTX_INPROC_SERVER,
                          IID_PPV_ARGS(categories.GetAddressOf()));
    if (FAILED(hr)) return hr;

    if (!install) {
        hr = profiles->UnregisterProfile(serviceId, language, profileId, 0);
        if (FAILED(hr) && hasProfile(profiles.Get()) != S_FALSE) return hr;
    }

    // Windows Search ではキーボード登録だけでなく、没入型アプリへの対応宣言も必要。
    // Windows Search cần khai báo hỗ trợ ứng dụng immersive ngoài đăng ký bàn phím.
    const GUID* required[] = {&GUID_TFCAT_TIP_KEYBOARD, &GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT};
    bool added[_countof(required)]{};
    for (size_t i = 0; i < _countof(required); ++i) {
        GUID existing{};
        hr = categories->FindClosestCategory(serviceId, &existing, &required[i], 1);
        if (FAILED(hr)) break;
        const bool registered = existing == *required[i];
        if (registered == install) continue;
        hr = install ? categories->RegisterCategory(serviceId, *required[i], serviceId)
                     : categories->UnregisterCategory(serviceId, *required[i], serviceId);
        if (FAILED(hr)) break;
        added[i] = install;
    }
    if (!install) return FAILED(hr) ? hr : S_OK;

    // 更新に失敗しても、旧版が登録したカテゴリは残す。
    // Giữ các danh mục của bản cũ nếu cập nhật thất bại.
    if (SUCCEEDED(hr)) {
        hr = profiles->RegisterProfile(serviceId, language, profileId, displayName,
                                       _countof(displayName) - 1, path, length, 0, nullptr, 0, TRUE, 0);
    }
    if (FAILED(hr)) {
        for (size_t i = _countof(required); i-- > 0;) {
            if (!added[i]) continue;
            const HRESULT undo = categories->UnregisterCategory(serviceId, *required[i], serviceId);
            if (FAILED(undo)) hr = undo;
        }
    }
    return hr;
}

HRESULT updateServer(HKEY server, bool install, const wchar_t* path, DWORD length) noexcept {
    wchar_t previous[pathCapacity];
    DWORD bytes = sizeof(previous);
    LSTATUS status = RegGetValueW(server, nullptr, nullptr, RRF_RT_REG_SZ, nullptr, previous, &bytes);
    if (status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND) return HRESULT_FROM_WIN32(status);
    const bool hadPath = status == ERROR_SUCCESS;
    const bool samePath = hadPath && CompareStringOrdinal(previous, -1, path, -1, TRUE) == CSTR_EQUAL;
    if (!install) {
        // 古いインストーラーが別の場所にある新版を削除しないため。
        // Tránh để bộ cài cũ gỡ phiên bản mới ở đường dẫn khác.
        if (hadPath && !samePath) return S_FALSE;
        return updateProfile(false, path, length);
    }

    wchar_t model[_countof(apartment)];
    bytes = sizeof(model);
    status = RegGetValueW(server, nullptr, threading, RRF_RT_REG_SZ, nullptr, model, &bytes);
    if (status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND) return HRESULT_FROM_WIN32(status);
    const bool hadModel = status == ERROR_SUCCESS;
    if (hadModel && CompareStringOrdinal(model, -1, apartment, -1, TRUE) != CSTR_EQUAL) {
        return HRESULT_FROM_WIN32(ERROR_INVALID_DATA);
    }

    HRESULT hr = hadModel ? S_OK : setString(server, threading, apartment);
    if (FAILED(hr)) return hr;
    if (!samePath) hr = setString(server, nullptr, path);
    if (SUCCEEDED(hr)) {
        hr = updateProfile(true, path, length);
        if (FAILED(hr) && !samePath) {
            const HRESULT undo = setString(server, nullptr, hadPath ? previous : nullptr);
            if (FAILED(undo)) hr = undo;
        }
    }
    if (FAILED(hr) && !hadModel) {
        const HRESULT undo = setString(server, threading, nullptr);
        if (FAILED(undo)) return undo;
    }
    return hr;
}

HRESULT updateRegistration(bool install) noexcept {
    wchar_t path[pathCapacity];
    const DWORD length = GetModuleFileNameW(moduleHandle, path, pathCapacity);
    if (!length) return HRESULT_FROM_WIN32(GetLastError());
    if (length == pathCapacity) return HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
    wchar_t id[39];
    if (!StringFromGUID2(serviceId, id, _countof(id))) return E_FAIL;

    // 各 DLL は自身のビット幅の登録だけを管理し、他方の DLL を上書きしない。
    // Mỗi DLL chỉ quản lý nhánh đăng ký cùng kiến trúc để không ghi đè DLL còn lại.
    Key classes, clsid, server;
    LSTATUS status = classes.open(HKEY_LOCAL_MACHINE, L"SOFTWARE\\Classes\\CLSID", false);
    if (status != ERROR_SUCCESS) return HRESULT_FROM_WIN32(status);
    status = clsid.open(classes.handle, id, install);
    if (status == ERROR_FILE_NOT_FOUND && !install) return updateProfile(false, path, length);
    if (status != ERROR_SUCCESS) return HRESULT_FROM_WIN32(status);

    status = server.open(clsid.handle, inproc, install);
    HRESULT hr;
    if (status == ERROR_SUCCESS) {
        hr = updateServer(server.handle, install, path, length);
    } else if (status == ERROR_FILE_NOT_FOUND && !install) {
        hr = updateProfile(false, path, length);
    } else {
        hr = HRESULT_FROM_WIN32(status);
    }
    if (install ? SUCCEEDED(hr) : hr != S_OK) return hr;

    if (server.created || (!install && server.handle)) {
        status = RegDeleteKeyExW(clsid.handle, inproc, view, 0);
        if (status != ERROR_SUCCESS) return HRESULT_FROM_WIN32(status);
    }
    if (clsid.created || !install) {
        status = RegDeleteKeyExW(classes.handle, id, view, 0);
        if (status != ERROR_SUCCESS) return HRESULT_FROM_WIN32(status);
    }
    return hr;
}

HRESULT withCom(bool install) noexcept {
    const HRESULT init = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    if (FAILED(init) && init != RPC_E_CHANGED_MODE) return init;
    const HRESULT hr = updateRegistration(install);
    if (SUCCEEDED(init)) CoUninitialize();
    return hr;
}
}

HRESULT registerService() noexcept {
    return withCom(true);
}

HRESULT unregisterService() noexcept {
    return withCom(false);
}
