#pragma once
#include "bridge.h"

namespace tsf {

enum class Action { Ignore, Toggle, RepeatToggle, Letter, Backspace, Separator, Command, Paste };

struct Key {
    Action action;
    uint32_t value = 0;
    ~Key() { SecureZeroMemory(&value, sizeof(value)); }
};

struct Keyboard {
    BYTE state[256];
    WCHAR text[8];
    ~Keyboard() { SecureZeroMemory(this, sizeof(*this)); }

    bool down(UINT vk) const { return (state[vk] & 0x80) != 0; }

    Key translate(UINT vk, LPARAM flags, uint32_t modifiers, uint32_t shortcut, bool isolated) {
        if (!GetKeyboardState(state)) return {Action::Command};
        const UINT held = (down(VK_SHIFT) ? MOD_SHIFT : 0) |
                          (down(VK_CONTROL) ? MOD_CONTROL : 0) |
                          (down(VK_MENU) ? MOD_ALT : 0) |
                          (down(VK_LWIN) || down(VK_RWIN) ? MOD_WIN : 0);
        switch (vk) {
        case VK_SHIFT: case VK_LSHIFT: case VK_RSHIFT:
        case VK_CONTROL: case VK_LCONTROL: case VK_RCONTROL:
        case VK_MENU: case VK_LMENU: case VK_RMENU:
        case VK_LWIN: case VK_RWIN: case VK_CAPITAL: case VK_NUMLOCK: case VK_SCROLL:
            return {Action::Ignore};
        }
        // AltGr の文字入力とシステムの言語切替を横取りしない。
        // Không chiếm tổ hợp nhập chữ AltGr hoặc đổi nguồn của hệ thống.
        if (vk == VK_SPACE && (held & MOD_WIN)) return {Action::Ignore};
        const bool reserved = down(VK_RMENU) && (held & MOD_CONTROL);
        if (!reserved && shortcut && vk == shortcut && held == modifiers) {
            return {(flags & (1L << 30)) ? Action::RepeatToggle : Action::Toggle};
        }
        if ((vk == 'V' && held == MOD_CONTROL) || (vk == VK_INSERT && held == MOD_SHIFT))
            return {Action::Paste};
        // ベトナム語配列の記号は Ctrl+Alt+Shift と数字の組み合わせでも入力される。
        // Bố cục Việt dùng Ctrl+Alt+Shift và hàng số để nhập dấu câu, không suy đoán ký tự từ mã phím.
        const HKL layout = GetKeyboardLayout(0);
        const bool symbol = isolated && held == (MOD_CONTROL | MOD_ALT | MOD_SHIFT) &&
                            vk >= '0' && vk <= '9' && HIWORD(layout) == 0x042a;
        if (!symbol && (held & (MOD_WIN | MOD_ALT | MOD_CONTROL)))
            return {Action::Command, UNIKEY_COMMAND_SHORTCUT};
        switch (vk) {
        case VK_BACK: return {Action::Backspace};
        case VK_RETURN: return {Action::Command, UNIKEY_COMMAND_ENTER};
        case VK_TAB: return {Action::Command, UNIKEY_COMMAND_TAB};
        case VK_LEFT: return {Action::Command, UNIKEY_COMMAND_ARROW_LEFT};
        case VK_RIGHT: return {Action::Command, UNIKEY_COMMAND_ARROW_RIGHT};
        case VK_UP: return {Action::Command, UNIKEY_COMMAND_ARROW_UP};
        case VK_DOWN: return {Action::Command, UNIKEY_COMMAND_ARROW_DOWN};
        case VK_ESCAPE: return {Action::Command, UNIKEY_COMMAND_ESCAPE};
        case VK_PACKET: case VK_PROCESSKEY: return {Action::Command};
        }
        // ベトナム語配列では ToUnicodeEx が数字を声調などに変換し、VNI のキーが失われる。
        // Với bố cục tiếng Việt, ToUnicodeEx đổi hàng số thành chữ và dấu trước khi VNI nhận phím.
        if (!held && vk >= '0' && vk <= '9' && HIWORD(layout) == 0x042a)
            return {Action::Letter, vk};
        // 試行と実行のどちらでもデッドキーの状態を変えない。
        // Không thay đổi trạng thái phím chết khi thăm dò hoặc thực thi.
        constexpr UINT preserveState = 1u << 2;
        const UINT scan = (static_cast<UINT>(flags) >> 16) & 0xff;
        if (ToUnicodeEx(vk, scan, state, text, ARRAYSIZE(text), preserveState,
                        layout) != 1 ||
            IS_HIGH_SURROGATE(text[0]) || IS_LOW_SURROGATE(text[0]))
            return {Action::Command};
        const WCHAR c = text[0];
        const bool letter = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
                            (c >= '0' && c <= '9');
        if (symbol && (letter || c < L'!' || c > L'~'))
            return {Action::Command, UNIKEY_COMMAND_SHORTCUT};
        return {letter ? Action::Letter : Action::Separator, c};
    }
};

}
