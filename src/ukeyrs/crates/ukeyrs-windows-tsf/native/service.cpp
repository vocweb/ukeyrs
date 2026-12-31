#include "bridge.h"
#include "composition.h"
#include <imm.h>
#include "../../ukeyrs-platform/native/input_channel.h"
#include <memory>
#include <new>

namespace tsf {

// キーは同期ロック内だけで処理し、返却後に呼ばれたセッションには入力を残さない。
// Chỉ xử lý phím trong khóa đồng bộ, không để phím cho phiên được gọi sau khi trả về.
template<class Callback>
class KeyEdit WrlFinal : public Object<KeyEdit<Callback>, ITfEditSession> {
    Callback* callback_;

public:
    explicit KeyEdit(Callback& callback) : callback_(&callback) {}
    STDMETHODIMP DoEditSession(TfEditCookie cookie) override {
        auto callback = std::exchange(callback_, nullptr);
        if (!callback) return E_ABORT;
        (*callback)(cookie);
        return S_OK;
    }

    bool request(ITfContext* context, TfClientId client, bool test) {
        HRESULT edit = E_FAIL;
        const DWORD access = test ? TF_ES_READ : TF_ES_READWRITE;
        const HRESULT result = context->RequestEditSession(client, this, TF_ES_SYNC | access, &edit);
        return !std::exchange(callback_, nullptr) && result == S_OK && edit == S_OK;
    }
};

constexpr GUID toggleId = {0x84cc42c1,0x1dce,0x47e8,{0xbb,0x5c,0x7e,0xdf,0x41,0x7d,0x52,0xa2}};

constexpr GUID symbolId(UINT digit) {
    return {0x1ee76340 + digit, 0x8c2c, 0x4a91, {0xbe,0xb5,0x7f,0x04,0x79,0xc2,0x5a,0x10}};
}

constexpr UINT symbolModifiers = TF_MOD_CONTROL | TF_MOD_ALT | TF_MOD_SHIFT;

struct Activation {
    const TfClientId client;
    const ComPtr<ITfThreadMgr> manager;
    ComPtr<ITfKeystrokeMgr> keys;
    Advice documents, focus;
    void* bridge = nullptr;
    bool listening = false;
    bool isolated = false;
    ComPtr<ITfCompartment> settings;
    Advice changes;
    DWORD published = 0;
    TF_PRESERVEDKEY chord{};
    bool held = false;
    bool symbols[10]{};
    bool symbolsEnabled = false;

    void updateSymbols(bool enable) {
        if (!isolated || enable == symbolsEnabled) return;
        symbolsEnabled = enable;
        for (UINT i = 0; i < ARRAYSIZE(symbols); ++i) {
            const TF_PRESERVEDKEY key{'0' + i, symbolModifiers};
            const bool wanted = enable &&
                (key.uVKey != chord.uVKey || key.uModifiers != chord.uModifiers);
            if (wanted == symbols[i]) continue;
            if (wanted) {
                symbols[i] = keys->PreserveKey(client, symbolId(i), &key, nullptr, 0) == S_OK;
            } else {
                keys->UnpreserveKey(symbolId(i), &key);
                symbols[i] = false;
            }
        }
    }

    void updateChord() {
        UnikeyConfig config{};
        uint32_t modifiers = 0, vk = 0;
        if (!bridge_snapshot(bridge, &config, &modifiers, &vk)) return;
        if (chord.uVKey == vk && chord.uModifiers == modifiers) return;
        const bool restore = symbolsEnabled;
        updateSymbols(false);
        if (chord.uVKey) keys->UnpreserveKey(toggleId, &chord);
        chord = {vk, modifiers};
        if (vk && keys->PreserveKey(client, toggleId, &chord, nullptr, 0) != S_OK)
            chord = {};
        updateSymbols(restore && config.viet_key);
        held = false;
    }

    void refresh() {
        const DWORD value = input_channel::read(settings.Get());
        if (!value || value == published || !bridge_apply_input(bridge, value)) return;
        published = value;
        updateChord();
    }

    Activation(ITfThreadMgr* thread, TfClientId id) : client(id), manager(thread) {}
    ~Activation() {
        changes.reset();
        updateSymbols(false);
        if (chord.uVKey) keys->UnpreserveKey(toggleId, &chord);
        if (listening) keys->UnadviseKeyEventSink(client);
        documents.reset();
        focus.reset();
        if (bridge) {
            bridge_focus(bridge, false);
            bridge_close(bridge);
        }
    }
};

class Service final : public Object<Service, ITfTextInputProcessorEx, ITfKeyEventSink,
                                    ITfThreadMgrEventSink, ITfThreadFocusSink, ITfCompartmentEventSink> {
    std::shared_ptr<Activation> active_;
    ComPtr<Composition> word_;
    ComPtr<ITfContext> bypass_;
    uint64_t generation_ = 0;
    bool activating_ = false;
    bool cancelled_ = false;
    bool keyboard_ = false;
    bool focused_ = false;
    ITfContext* handling_ = nullptr;

    bool current(uint64_t generation) const {
        return active_ && keyboard_ && focused_ && generation == generation_;
    }

    void discard() {
        ++generation_;
        auto word = std::move(word_);
        bypass_.Reset();
        if (auto active = active_) active->updateSymbols(false);
        if (word) word->abandon();
    }

    void boundary() {
        ++generation_;
        auto word = word_;
        bypass_.Reset();
        if (auto active = active_) active->updateSymbols(false);
        if (word) word->requestFinish();
    }

    void focusChanged() {
        const bool enabled = keyboard_ && focused_;
        auto active = active_;
        if (active) {
            if (!enabled) active->held = false;
            bridge_focus(active->bridge, enabled);
            if (enabled && active->settings) active->refresh();
            if (enabled && !active->isolated) active->updateChord();
        }
        if (!enabled) boundary();
    }

    HRESULT connect(ITfThreadMgr* manager, TfClientId client) {
        std::shared_ptr<Activation> next;
        try {
            next = std::make_shared<Activation>(manager, client);
        } catch (const std::bad_alloc&) {
            return E_OUTOFMEMORY;
        }
        DWORD container = 0, bytes = 0;
        if (!GetTokenInformation(GetCurrentProcessToken(), TokenIsAppContainer,
                                 &container, sizeof(container), &bytes))
            return HRESULT_FROM_WIN32(GetLastError());
        next->isolated = container != 0;
        next->bridge = bridge_open(next->isolated);
        if (!next->bridge) return E_FAIL;
        next->keys = query<ITfKeystrokeMgr>(manager);
        if (!next->keys) return E_NOINTERFACE;
        HRESULT status = next->documents.connect(manager, static_cast<ITfThreadMgrEventSink*>(this));
        if (status != S_OK) return status;
        status = next->focus.connect(manager, static_cast<ITfThreadFocusSink*>(this));
        if (status != S_OK) return status;
        keyboard_ = true;
        status = next->keys->AdviseKeyEventSink(client, this, TRUE);
        if (status != S_OK) return status;
        next->listening = true;
        if (next->isolated) {
            next->settings = input_channel::open(manager, input_channel::settings);
            if (next->settings)
                next->changes.connect(next->settings.Get(), static_cast<ITfCompartmentEventSink*>(this));
        }
        // Chrome では Alt を含む組み合わせの文字キーが通常のキー通知を通らない。
        // Chrome có thể bỏ qua thông báo phím thường của TSF với tổ hợp chứa Alt.
        next->updateChord();
        BOOL focused = FALSE;
        if (manager->IsThreadFocus(&focused) != S_OK || cancelled_) return E_ABORT;
        focused_ = focused != FALSE;
        ++generation_;
        active_ = std::move(next);
        focusChanged();
        return S_OK;
    }

    void finishBeforePass(Composition* word, HWND focus, uint64_t generation) {
        bypass_.Reset();
        if (!word || !word->open() || !current(generation)) return;
        // 一時コンテキストでは IMM の確定が元のキーより遅れることがある。
        // Với context tạm, IMM có thể giao chữ đã chốt sau phím gốc.
        if (focus && focus == ::GetFocus()) {
            if (HIMC input = ImmGetContext(focus)) {
                if (word->open() && current(generation) && focus == ::GetFocus())
                    ImmNotifyIME(input, NI_COMPOSITIONSTR, CPS_COMPLETE, 0);
                ImmReleaseContext(focus, input);
            }
        }
        if (word->open() && current(generation)) word->requestFinish(TF_ES_SYNC);
    }

    void dispatch(ITfContext* context, ITfDocumentMgr* document, TfEditCookie cookie,
                  WPARAM vk, LPARAM flags, uint64_t generation, bool test, BOOL& eaten,
                  bool transitory, bool& handoff, bool preserved) {
        if (!current(generation)) return;
        auto selection = allowedSelection(context, cookie);
        if (!current(generation)) return;
        UnikeyConfig config{};
        uint32_t modifiers = 0, shortcut = 0;
        if (!selection || !bridge_snapshot(active_->bridge, &config, &modifiers, &shortcut)) {
            discard();
            return;
        }
        if (preserved && (shortcut != vk || modifiers != active_->chord.uModifiers)) return;
        const auto key = preserved ? Key{Action::Toggle}
                                   : Keyboard{}.translate(static_cast<UINT>(vk), flags, modifiers,
                                                          shortcut, active_->isolated);
        if (!current(generation)) return;
        auto word = word_;
        const bool composing = word && !word->closed();
        const bool toggle = key.action == Action::Toggle || key.action == Action::RepeatToggle;
        const bool changeMode = !config.viet_key && composing;
        if (key.action == Action::Ignore && !changeMode) {
            if (composing && (vk == VK_CONTROL || vk == VK_LCONTROL || vk == VK_RCONTROL)) {
                // 一時コンテキストでは選択後に確定文字が届くと選択範囲を上書きする。
                // Với context tạm, chữ chốt sau lệnh chọn sẽ ghi đè vùng vừa chọn.
                if (test && transitory) handoff = true;
                // Chrome は事前確認なしで Ctrl だけを渡し、続く AltGr 文字を自分で挿入する。
                // Chrome có thể chỉ giao Ctrl mà không thăm dò rồi tự chèn dấu AltGr ngoài TSF.
                if (!test && !active_->isolated && word->open()) word->finish(cookie);
            }
            return;
        }
        if (!toggle && !changeMode && !config.viet_key) {
            bypass_.Reset();
            return;
        }
        const bool space = vk == VK_SPACE && key.action == Action::Separator && key.value == L' ' &&
                           LOWORD(flags) == 1 && !(GetKeyState(VK_SHIFT) & 0x8000);
        if (!toggle && !composing && !bypass_ && key.action != Action::Letter) {
            // 記号で確定した直後の空白も次の語より先に届ける。選択文字は置換しない。
            // Sau khi chốt dấu câu, ghi khoảng trắng trước từ kế tiếp, không thay văn bản đang chọn.
            if (!active_->isolated || !space) return;
            BOOL empty = FALSE;
            if (selection->IsEmpty(cookie, &empty) != S_OK || !empty || !current(generation)) return;
            if (test) {
                eaten = TRUE;
                return;
            }
            if (selection->SetText(cookie, 0, L" ", 1) != S_OK) return;
            eaten = TRUE;
            if (current(generation) && selection->Collapse(cookie, TF_ANCHOR_END) == S_OK && current(generation)) {
                TF_SELECTION caret{selection.Get(), {TF_AE_NONE, FALSE}};
                context->SetSelection(cookie, 1, &caret);
            }
            return;
        }
        if (bypass_ && (key.action == Action::Letter || key.action == Action::Backspace)) return;
        // 直接の書き込みでは、端末が直前の更新を処理する前に Space を受け取る場合がある。
        // Với đường ghi trực tiếp, terminal có thể nhận Space trước khi xử lý xong lần cập nhật cuối.
        const bool directSpace = !test && space;
        if ((active_->isolated || directSpace) && composing && config.viet_key && key.action == Action::Separator &&
            key.value >= L' ' && key.value <= L'~' && LOWORD(flags) == 1 &&
            (vk != VK_SPACE || space) &&
            word->open() && !word->cursorMovedSinceStart() &&
            word->atCaret(cookie, selection.Get()) && current(generation)) {
            eaten = test || word->commitWithSeparator(cookie, static_cast<WCHAR>(key.value));
            return;
        }
        if (!current(generation)) return;
        if (test) {
            // 試行時に受理すると、後で返しても元のキーがアプリに届かないことがある。
            // Nếu nhận phím lúc thăm dò, ứng dụng có thể mất phím gốc dù bước sau trả lại.
            if (key.action == Action::Separator || key.action == Action::Paste ||
                (key.action == Action::Command &&
                 (key.value == UNIKEY_COMMAND_ENTER || key.value == UNIKEY_COMMAND_TAB ||
                  key.value == UNIKEY_COMMAND_SHORTCUT))) {
                handoff = true;
                return;
            }
            eaten = TRUE;
            return;
        }
        if (key.action == Action::RepeatToggle) {
            eaten = TRUE;
            return;
        }
        bypass_.Reset();
        if (!current(generation)) return;
        if (composing) {
            const bool moved = word->pending() || word->cursorMovedSinceStart() ||
                               !word->atCaret(cookie, selection.Get());
            if (!current(generation) || word->closed()) return;
            if (moved || changeMode) {
                word->finish(cookie);
                if (!current(generation)) return;
                if (!toggle) {
                    if (!config.viet_key || key.action != Action::Letter) return;
                    selection = allowedSelection(context, cookie);
                    if (!selection || !current(generation)) return;
                }
            }
        }
        if ((!word || word->closed()) && key.action == Action::Letter) {
            word.Attach(new (std::nothrow) Composition(active_->client, context, document));
            if (!word || !current(generation)) return;
            word_ = word;
        }
        if (word && word->open()) {
            bool limit = false;
            eaten = word->apply(cookie, selection.Get(), config, key, LOWORD(flags), limit);
            if (!current(generation)) return;
            if (limit) bypass_ = context;
        }
        if (toggle && current(generation) && allowedSelection(context, cookie) && current(generation)) {
            auto active = active_;
            eaten = bridge_toggle(active->bridge);
        }
    }

    HRESULT keyDown(ITfContext* context, WPARAM vk, LPARAM flags, BOOL* eaten, bool test,
                    bool preserved = false) {
        if (!eaten) return E_POINTER;
        *eaten = FALSE;
        if (!context || !active_ || !keyboard_ || !focused_) return S_OK;
        const ComPtr<Service> keep(this);
        if (handling_) {
            discard();
            return S_OK;
        }
        handling_ = context;
        const auto manager = active_->manager;
        const auto client = active_->client;
        const auto generation = generation_;
        ComPtr<ITfDocumentMgr> document;
        ComPtr<ITfContext> top;
        TF_STATUS status{};
        if (manager->GetFocus(&document) == S_OK && document && current(generation) &&
            document->GetTop(&top) == S_OK && sameObject(top.Get(), context) && current(generation) &&
            context->GetStatus(&status) == S_OK && !(status.dwDynamicFlags & TS_SD_READONLY) &&
            current(generation)) {
            const auto previous = word_;
            if (previous && !previous->closed() && !previous->owns(context)) previous->abandon();
            if (bypass_ && !sameObject(bypass_.Get(), context)) bypass_.Reset();
            const HWND focus = test && previous && (status.dwStaticFlags & TF_SS_TRANSITORY)
                             ? ::GetFocus() : nullptr;
            bool handoff = false;
            auto execute = [&](TfEditCookie cookie) {
                dispatch(context, document.Get(), cookie, vk, flags, generation, test, *eaten,
                         focus != nullptr, handoff, preserved);
            };
            ComPtr<KeyEdit<decltype(execute)>> edit;
            edit.Attach(new (std::nothrow) KeyEdit<decltype(execute)>(execute));
            if (current(generation) && (!edit || !edit->request(context, client, test)) && current(generation)) {
                if (test) *eaten = FALSE;
                discard();
            } else if (handoff && current(generation)) {
                // 読み取りロックを解放してから、元のキーを渡す前に確定する。
                // Chỉ chốt sau khi nhả khóa đọc và trước khi giao phím gốc cho ứng dụng.
                finishBeforePass(previous.Get(), focus, generation);
            }
        } else if (current(generation) && (!top || sameObject(top.Get(), context))) {
            discard();
        }
        // 予約したキーは未処理でもアプリに戻らないため、変換中だけ予約する。
        // Phím đã đăng ký có thể không về ứng dụng dù trả lại, nên chỉ đăng ký khi đang soạn.
        if (auto active = active_; active && active->isolated)
            active->updateSymbols(current(generation) && word_ && word_->open() &&
                                  HIWORD(GetKeyboardLayout(0)) == 0x042a);
        handling_ = nullptr;
        return S_OK;
    }

    static HRESULT pass(BOOL* eaten) {
        if (!eaten) return E_POINTER;
        *eaten = FALSE;
        return S_OK;
    }

public:
    ~Service() { discard(); }

    STDMETHODIMP Activate(ITfThreadMgr* manager, TfClientId client) override {
        return ActivateEx(manager, client, 0);
    }

    STDMETHODIMP ActivateEx(ITfThreadMgr* manager, TfClientId client, DWORD) override {
        if (!manager || client == TF_CLIENTID_NULL) return E_INVALIDARG;
        if (active_ || activating_) return E_UNEXPECTED;
        const ComPtr<Service> keep(this);
        activating_ = true;
        cancelled_ = false;
        const HRESULT status = connect(manager, client);
        activating_ = false;
        return status;
    }

    STDMETHODIMP Deactivate() override {
        const ComPtr<Service> keep(this);
        cancelled_ = true;
        auto previous = std::move(active_);
        keyboard_ = focused_ = false;
        discard();
        return S_OK;
    }

    STDMETHODIMP OnTestKeyDown(ITfContext* context, WPARAM vk, LPARAM flags, BOOL* eaten) override {
        return keyDown(context, vk, flags, eaten, true);
    }
    STDMETHODIMP OnKeyDown(ITfContext* context, WPARAM vk, LPARAM flags, BOOL* eaten) override {
        return keyDown(context, vk, flags, eaten, false);
    }
    STDMETHODIMP OnTestKeyUp(ITfContext* context, WPARAM vk, LPARAM flags, BOOL* eaten) override {
        // FALSE を返すと OnKeyUp が呼ばれないため、確認段階でも解放を記録する。
        // Khi trả FALSE, TSF có thể bỏ qua OnKeyUp nên phải ghi nhận nhả phím ngay lúc thăm dò.
        return OnKeyUp(context, vk, flags, eaten);
    }
    STDMETHODIMP OnKeyUp(ITfContext*, WPARAM vk, LPARAM, BOOL* eaten) override {
        if (active_ && (active_->chord.uVKey == vk || vk == VK_CONTROL ||
                        vk == VK_MENU || vk == VK_SHIFT)) active_->held = false;
        return pass(eaten);
    }
    STDMETHODIMP OnPreservedKey(ITfContext* context, REFGUID id, BOOL* eaten) override {
        auto active = active_;
        if (!eaten) return E_POINTER;
        // Search が AltGr 記号を後から挿入しないよう、所有中の語だけを通常の区切り処理に渡す。
        // Để Search không chèn dấu AltGr muộn, chỉ xử lý phân cách khi còn sở hữu từ đang soạn.
        const UINT digit = id.Data1 - symbolId(0).Data1;
        if (active && digit < ARRAYSIZE(active->symbols) && active->symbols[digit] &&
            id == symbolId(digit) && word_ && word_->open() && HIWORD(GetKeyboardLayout(0)) == 0x042a &&
            (GetKeyState(VK_CONTROL) & GetKeyState(VK_MENU) & GetKeyState(VK_SHIFT) & 0x8000)) {
            const UINT vk = '0' + digit;
            const LPARAM flags = 1 | (MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) << 16);
            return keyDown(context, vk, flags, eaten, false);
        }
        if (id != toggleId || !active || !active->chord.uVKey ||
            (GetKeyState(VK_RMENU) & 0x8000) || (GetKeyState(VK_LWIN) & 0x8000) ||
            (GetKeyState(VK_RWIN) & 0x8000)) return pass(eaten);
        if (active->held) {
            *eaten = TRUE;
            return S_OK;
        }
        const HRESULT result = keyDown(context, active->chord.uVKey, 0, eaten, false, true);
        active->held = *eaten != FALSE;
        return result;
    }
    STDMETHODIMP OnChange(REFGUID id) override {
        const ComPtr<Service> keep(this);
        auto active = active_;
        if (active && id == input_channel::settings) active->refresh();
        return S_OK;
    }

    STDMETHODIMP OnSetFocus(BOOL foreground) override {
        const ComPtr<Service> keep(this);
        keyboard_ = foreground != FALSE;
        focusChanged();
        return S_OK;
    }
    STDMETHODIMP OnSetThreadFocus() override {
        const ComPtr<Service> keep(this);
        focused_ = true;
        focusChanged();
        return S_OK;
    }
    STDMETHODIMP OnKillThreadFocus() override {
        const ComPtr<Service> keep(this);
        focused_ = false;
        focusChanged();
        return S_OK;
    }
    STDMETHODIMP OnInitDocumentMgr(ITfDocumentMgr*) override { return S_OK; }
    STDMETHODIMP OnUninitDocumentMgr(ITfDocumentMgr* document) override {
        const ComPtr<Service> keep(this);
        const auto word = word_;
        if ((word && word->in(document)) || bypass_) discard();
        return S_OK;
    }
    STDMETHODIMP OnSetFocus(ITfDocumentMgr* next, ITfDocumentMgr* previous) override {
        const ComPtr<Service> keep(this);
        if (!sameObject(next, previous)) boundary();
        return S_OK;
    }
    STDMETHODIMP OnPushContext(ITfContext* context) override {
        const ComPtr<Service> keep(this);
        const auto word = word_;
        ComPtr<ITfDocumentMgr> document;
        if (context && context->GetDocumentMgr(&document) == S_OK &&
            ((word && word->in(document.Get()) && !word->owns(context)) || bypass_)) boundary();
        return S_OK;
    }
    STDMETHODIMP OnPopContext(ITfContext* context) override {
        const ComPtr<Service> keep(this);
        const auto word = word_;
        if ((word && word->owns(context)) || sameObject(bypass_.Get(), context) ||
            sameObject(handling_, context)) discard();
        return S_OK;
    }
};

}

HRESULT createService(REFIID iid, void** out) noexcept {
    if (!out) return E_POINTER;
    *out = nullptr;
    auto service = new (std::nothrow) tsf::Service;
    if (!service) return E_OUTOFMEMORY;
    const HRESULT status = service->QueryInterface(iid, out);
    service->Release();
    return status;
}
