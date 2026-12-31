#pragma once
#include "bridge.h"
#include "com_object.h"
#include "access.h"
#include "key.h"
#include "cursor_watch.h"

namespace tsf {

struct Replacement {
    uint8_t bytes[768];
    WCHAR text[256];
    LONG length = 0;
    ~Replacement() { SecureZeroMemory(this, sizeof(*this)); }

    bool read(UnikeySessionHandle engine) {
        size_t count = 0;
        if (unikey_session_output_copy(engine, bytes, sizeof(bytes), &count) != UNIKEY_STATUS_OK)
            return false;
        if (!count) return true;
        length = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                                     reinterpret_cast<const char*>(bytes), static_cast<int>(count),
                                     text, ARRAYSIZE(text));
        return length > 0;
    }
};

// 単語ごとにシンクを分け、遅延した終了通知やマウス通知を次の語に渡さない。
// Mỗi từ có sink riêng để thông báo kết thúc hoặc chuột đến muộn không tác động từ sau.
class Composition WrlFinal : public Object<Composition, ITfCompositionSink, ITfTextEditSink,
                                        ITfMouseSink, ITfCompartmentEventSink, ITfEditSession> {
    enum class State { Open, Pending, Ending, Closed };
    State state_ = State::Open;
    const TfClientId client_;
    ComPtr<ITfContext> context_;
    ComPtr<ITfDocumentMgr> document_;
    ComPtr<ITfComposition> composition_;
    Advice edits_, disabled_, empty_;
    ComPtr<ITfMouseTracker> tracker_;
    DWORD mouseCookie_ = TF_INVALID_COOKIE;
    CursorWatch cursor_;
    UnikeySessionHandle engine_{};
    uint32_t revision_ = 0;
    uint32_t accepted_ = 0;

    void clearEngine() {
        if (engine_.opaque) unikey_session_destroy(std::exchange(engine_, UnikeySessionHandle{}));
    }

    void untrack() {
        auto tracker = std::move(tracker_);
        if (tracker) tracker->UnadviseMouseSink(mouseCookie_);
    }

    static void cursorMoved(void* owner) {
        const ComPtr<Composition> keep(static_cast<Composition*>(owner));
        keep->requestFinish(TF_ES_ASYNC);
    }

    void track(ITfContext* context, ITfRange* range) {
        untrack();
        if (!open()) return;
        cursor_.start(this, cursorMoved);
        if (!open()) {
            cursor_.stop();
            return;
        }
        const auto tracker = query<ITfMouseTracker>(context);
        DWORD cookie = TF_INVALID_COOKIE;
        if (tracker && open() && tracker->AdviseMouseSink(range, this, &cookie) == S_OK) {
            if (!open()) {
                tracker->UnadviseMouseSink(cookie);
                return;
            }
            tracker_ = tracker;
            mouseCookie_ = cookie;
        }
    }

    void watch(ITfCompartmentMgr* manager, REFGUID key, Advice& advice) {
        ComPtr<ITfCompartment> compartment;
        if (open() && manager->GetCompartment(key, &compartment) == S_OK && compartment && open()) {
            advice.connect(compartment.Get(), static_cast<ITfCompartmentEventSink*>(this));
            if (!open()) advice.reset();
        }
    }

    bool begin(TfEditCookie cookie, ITfRange* selection, const UnikeyConfig& config) {
        const auto context = context_;
        const auto owner = query<ITfContextComposition>(context.Get());
        if (!owner || !open() || unikey_session_create(&config, &engine_) != UNIKEY_STATUS_OK)
            return false;
        revision_ = config.revision;
        const auto manager = query<ITfCompartmentMgr>(context.Get());
        if (manager) {
            watch(manager.Get(), GUID_COMPARTMENT_KEYBOARD_DISABLED, disabled_);
            watch(manager.Get(), GUID_COMPARTMENT_EMPTYCONTEXT, empty_);
        }
        if (!open()) return false;
        const HRESULT advised = edits_.connect(context.Get(), static_cast<ITfTextEditSink*>(this));
        if (!open()) edits_.reset();
        if (advised != S_OK || !open() || !keyboardEnabled(context.Get()) || !open()) return false;
        ComPtr<ITfComposition> started;
        const HRESULT result = owner->StartComposition(cookie, selection, this, &started);
        if (result != S_OK || !started || !open()) return false;
        composition_ = std::move(started);
        return true;
    }

    void rejected(TfEditCookie cookie) {
        if (!open()) return;
        if (engine_.opaque) {
            const UnikeyEvent event{sizeof(UnikeyEvent), UNIKEY_EVENT_COMPOSITION_REJECTED, 0, 0,
                                    accepted_, 0};
            unikey_session_process_event(engine_, &event, nullptr);
        }
        finish(cookie);
    }

    bool replace(TfEditCookie cookie, WCHAR separator = 0) {
        const auto context = context_;
        const auto composition = composition_;
        ComPtr<ITfRange> range;
        Replacement replacement;
        if (!replacement.read(engine_) || composition->GetRange(&range) != S_OK || !range || !open()) {
            rejected(cookie);
            return false;
        }
        if (separator) {
            if (!replacement.length || replacement.length >= static_cast<LONG>(ARRAYSIZE(replacement.text))) {
                finish(cookie);
                return false;
            }
            replacement.text[replacement.length++] = separator;
        }
        const auto selection = allowedSelection(context.Get(), cookie);
        if (!selection || !open() || !publicRange(context.Get(), cookie, range.Get())) {
            abandon();
            return false;
        }
        if (!open()) return false;
        BOOL start = FALSE, end = FALSE;
        const bool stillOwned = accepted_ ? atCaret(cookie, selection.Get()) :
            (selection->IsEqualStart(cookie, range.Get(), TF_ANCHOR_START, &start) == S_OK &&
             start && open() && selection->IsEqualEnd(cookie, range.Get(), TF_ANCHOR_END, &end) == S_OK &&
             end && open());
        if (!stillOwned) {
            rejected(cookie);
            return false;
        }
        if (range->SetText(cookie, 0, replacement.text, replacement.length) != S_OK) {
            rejected(cookie);
            return false;
        }
        // 書き込み後の失敗で同じキーをアプリに再配信しない。
        // Sau khi đã ghi, không trả lại cùng phím cho ứng dụng nếu bước kế tiếp lỗi.
        if (!open()) return true;
        accepted_ = 0;
        for (LONG i = 0; i < replacement.length; ++i)
            if (!IS_LOW_SURROGATE(replacement.text[i])) ++accepted_;
        ComPtr<ITfRange> caret;
        if (range->Clone(&caret) != S_OK || !caret || !open() ||
            caret->Collapse(cookie, TF_ANCHOR_END) != S_OK || !open()) {
            finish(cookie);
            return true;
        }
        TF_SELECTION nextSelection{caret.Get(), {TF_AE_NONE, FALSE}};
        if (context->SetSelection(cookie, 1, &nextSelection) != S_OK || !replacement.length || separator)
            finish(cookie);
        else if (open()) track(context.Get(), range.Get());
        return true;
    }

public:
    Composition(TfClientId client, ITfContext* context, ITfDocumentMgr* document)
        : client_(client), context_(context), document_(document) {}
    ~Composition() { clearEngine(); }
    bool open() const { return state_ == State::Open; }
    bool pending() const { return state_ == State::Pending; }
    bool closed() const { return state_ == State::Closed; }
    bool cursorMovedSinceStart() const { return open() && cursor_.moved(); }
    bool owns(ITfContext* context) const { return sameObject(context_.Get(), context); }
    bool in(ITfDocumentMgr* document) const { return sameObject(document_.Get(), document); }

    void abandon() {
        if (closed()) return;
        state_ = State::Closed;
        clearEngine();
        cursor_.stop();
        untrack();
        edits_.reset();
        disabled_.reset();
        empty_.reset();
        composition_.Reset();
        context_.Reset();
        document_.Reset();
    }

    bool atCaret(TfEditCookie cookie, ITfRange* selection) const {
        const auto composition = composition_;
        ComPtr<ITfRange> range;
        BOOL empty = FALSE, equal = FALSE;
        return composition && selection->IsEmpty(cookie, &empty) == S_OK && empty && open() &&
               composition->GetRange(&range) == S_OK && range && open() &&
               selection->IsEqualStart(cookie, range.Get(), TF_ANCHOR_END, &equal) == S_OK && equal && open();
    }

    bool commitWithSeparator(TfEditCookie cookie, WCHAR separator) {
        return replace(cookie, separator);
    }

    bool apply(TfEditCookie cookie, ITfRange* selection, const UnikeyConfig& config,
               const Key& key, UINT repeat, bool& limit) {
        if (!composition_ && !begin(cookie, selection, config)) {
            rejected(cookie);
            return false;
        }
        if (revision_ != config.revision) {
            uint32_t revision = 0;
            if (unikey_session_update_config(engine_, &config, &revision) != UNIKEY_STATUS_OK) {
                finish(cookie);
                return false;
            }
            revision_ = config.revision;
        }
        UnikeyOutcome outcome{};
        int32_t status;
        if (key.action == Action::Backspace || key.action == Action::Letter || key.action == Action::Separator) {
            // 合算された入力は全体を受理できるまで書き込まない。部分的な再送はできない。
            // Chỉ ghi khi nhận được cả nhóm phím lặp vì không thể trả riêng một phần cho ứng dụng.
            UINT processed = 0;
            do {
                status = key.action == Action::Backspace
                       ? unikey_session_process_backspace(engine_, &outcome)
                       : unikey_session_process_char(engine_, key.value, &outcome);
                if (status != UNIKEY_STATUS_OK || outcome.outcome != UNIKEY_OUTCOME_COMPOSE) break;
            } while (++processed < repeat);
        } else {
            const uint32_t kind = key.action == Action::Paste ? UNIKEY_EVENT_PASTE :
                                  key.action == Action::Toggle ? UNIKEY_EVENT_MODE_TOGGLE : UNIKEY_EVENT_COMMAND;
            const UnikeyEvent event{sizeof(UnikeyEvent), kind, 0, key.value, 0, 0};
            status = unikey_session_process_event(engine_, &event, &outcome);
        }
        if (status != UNIKEY_STATUS_OK) {
            rejected(cookie);
            return false;
        }
        if (outcome.outcome == UNIKEY_OUTCOME_HANDLED_BY_APP) {
            finish(cookie);
            return false;
        }
        if (outcome.flags & UNIKEY_OUTCOME_FLAG_CANCEL) {
            abandon();
            return false;
        }
        if (outcome.flags & UNIKEY_OUTCOME_FLAG_FINALIZE) {
            limit = outcome.outcome == UNIKEY_OUTCOME_LIMIT_REACHED;
            finish(cookie);
            return false;
        }
        return outcome.outcome == UNIKEY_OUTCOME_COMPOSE &&
               (outcome.flags & UNIKEY_OUTCOME_FLAG_CONSUMED) && replace(cookie);
    }

    void finish(TfEditCookie cookie) {
        if (!open() && !pending()) return;
        state_ = State::Ending;
        clearEngine();
        cursor_.stop();
        if (closed()) return;
        const auto context = context_;
        const auto composition = composition_;
        ComPtr<ITfRange> range;
        // 表示済みの範囲を確定するだけで、文字列を再挿入しない。
        // Chỉ chốt vùng đang hiển thị, không chèn lại chuỗi.
        if (composition && allowedSelection(context.Get(), cookie) && !closed() &&
            composition->GetRange(&range) == S_OK && range && !closed() &&
            publicRange(context.Get(), cookie, range.Get()) && !closed()) {
            composition->EndComposition(cookie);
        }
        abandon();
    }

    void requestFinish(DWORD timing = TF_ES_ASYNCDONTCARE) {
        if (!open()) return;
        if (!composition_) {
            abandon();
            return;
        }
        state_ = State::Pending;
        clearEngine();
        cursor_.stop();
        if (!pending()) return;
        const auto context = context_;
        HRESULT edit = E_FAIL;
        const HRESULT request = context->RequestEditSession(client_, this, timing | TF_ES_READWRITE, &edit);
        if (pending() && (request != S_OK || edit != TF_S_ASYNC)) abandon();
    }

    STDMETHODIMP DoEditSession(TfEditCookie cookie) override {
        const ComPtr<Composition> keep(this);
        if (pending()) finish(cookie);
        return S_OK;
    }

    STDMETHODIMP OnCompositionTerminated(TfEditCookie, ITfComposition*) override {
        const ComPtr<Composition> keep(this);
        abandon();
        return S_OK;
    }

    STDMETHODIMP OnChange(REFGUID) override {
        const ComPtr<Composition> keep(this);
        const auto context = context_;
        if (context && !keyboardEnabled(context.Get())) abandon();
        return S_OK;
    }

    STDMETHODIMP OnMouseEvent(ULONG, ULONG, DWORD, BOOL* eaten) override {
        if (!eaten) return E_POINTER;
        *eaten = FALSE;
        const ComPtr<Composition> keep(this);
        if (tracker_) requestFinish();
        return S_OK;
    }

    STDMETHODIMP OnEndEdit(ITfContext* context, TfEditCookie cookie, ITfEditRecord* record) override {
        const ComPtr<Composition> keep(this);
        if (!open() || !composition_ || !owns(context)) return S_OK;
        const auto selection = allowedSelection(context, cookie);
        if (!selection) {
            abandon();
            return S_OK;
        }
        BOOL ours = FALSE;
        if (context->InWriteSession(client_, &ours) == S_OK && ours) return S_OK;
        ComPtr<IEnumTfRanges> updates;
        ComPtr<ITfRange> changed;
        ULONG fetched = 0;
        if (!atCaret(cookie, selection.Get()) || !record ||
            record->GetTextAndPropertyUpdates(TF_GTP_INCL_TEXT, nullptr, 0, &updates) != S_OK ||
            !updates || updates->Next(1, &changed, &fetched) != S_FALSE) {
            requestFinish(TF_ES_ASYNC);
        }
        return S_OK;
    }
};

}
