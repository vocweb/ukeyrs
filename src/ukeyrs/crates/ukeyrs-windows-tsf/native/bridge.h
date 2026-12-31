#pragma once
#include <windows.h>
#include <msctf.h>
#include "unikey.h"

extern HMODULE moduleHandle;
extern volatile LONG moduleLocks;
#include "../../ukeyrs-platform/native/profile.h"
HRESULT createService(REFIID, void**) noexcept;
HRESULT registerService() noexcept;
HRESULT unregisterService() noexcept;
HRESULT WINAPI getClassObject(REFCLSID, REFIID, void**) noexcept;
HRESULT WINAPI canUnloadNow() noexcept;

extern "C" {
void* bridge_open(bool appContainer);
bool bridge_apply_input(void*, uint32_t);
void bridge_close(void*);
bool bridge_snapshot(void*, UnikeyConfig*, uint32_t* modifiers, uint32_t* vk);
bool bridge_toggle(void*);
void bridge_focus(void*, bool);
}
