/*
 * UKeyRs macOS IMK bridge の C ABI です。
 * C ABI của cầu nối UKeyRs macOS IMK.
 */

#ifndef UKEYRS_BRIDGE_H
#define UKEYRS_BRIDGE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define UKEYRS_BRIDGE_ABI_VERSION 1u
#define UKEYRS_DECISION_TEXT_BYTES 1024u
#define UKEYRS_MENU_MAX_ENTRIES 32u
#define UKEYRS_MENU_LABEL_BYTES 160u
#define UKEYRS_MENU_SHORTCUT_BYTES 64u

/* ブリッジ呼び出しのステータスコードです。 */
/* Mã trạng thái của lời gọi cầu nối. */
#define UKEYRS_STATUS_OK 0
#define UKEYRS_STATUS_INVALID_ARGUMENT 1
#define UKEYRS_STATUS_NULL_POINTER 2
#define UKEYRS_STATUS_UNKNOWN_SESSION 3
#define UKEYRS_STATUS_STALE_GENERATION 4
#define UKEYRS_STATUS_CONFIG 5
#define UKEYRS_STATUS_INTERNAL 6

/* ホストへ適用するアクションです。 */
/* Hành động áp dụng lên chủ phiên. */
#define UKEYRS_ACTION_NONE 0u
#define UKEYRS_ACTION_SET_MARKED 1u
#define UKEYRS_ACTION_CLEAR_MARKED 2u
#define UKEYRS_ACTION_INSERT_TEXT 3u

/* メニュー操作から開く GPUI ウィンドウの種別です。 */
/* Loại cửa sổ GPUI mở từ thao tác menu. */
#define UKEYRS_OPEN_NONE 0u
#define UKEYRS_OPEN_PANEL 1u
#define UKEYRS_OPEN_SETTINGS 2u
#define UKEYRS_OPEN_ABOUT 3u

/* メニュー項目の種別です。 */
/* Loại mục menu. */
#define UKEYRS_MENU_KIND_SECTION 0u
#define UKEYRS_MENU_KIND_ITEM 1u
#define UKEYRS_MENU_KIND_SUBMENU 2u
#define UKEYRS_MENU_KIND_SEPARATOR 3u

/* 修飾キーのビットです。 */
/* Các bit phím bổ trợ. */
#define UKEYRS_MODIFIER_CONTROL (1u << 0)
#define UKEYRS_MODIFIER_OPTION (1u << 1)
#define UKEYRS_MODIFIER_SHIFT (1u << 2)
#define UKEYRS_MODIFIER_COMMAND (1u << 3)
#define UKEYRS_MODIFIER_FUNCTION (1u << 4)
#define UKEYRS_MODIFIER_CAPS_LOCK (1u << 5)

/* クライアントの選択・マーク範囲（UTF-16 単位）です。 */
/* Vùng chọn và vùng đánh dấu của client (đơn vị UTF-16). */
typedef struct UkeyrsClientState {
    uint32_t supports_unicode;
    uint32_t has_marked;
    uint32_t marked_location;
    uint32_t marked_length;
    uint32_t has_selection;
    uint32_t selection_location;
    uint32_t selection_length;
    uint32_t reserved;
} UkeyrsClientState;

/* NSEvent から取り出したキー入力です。 */
/* Đầu vào phím lấy từ NSEvent. */
typedef struct UkeyrsKeyEvent {
    uint32_t kind;
    uint32_t key_code;
    uint32_t modifiers;
    uint32_t is_repeat;
    const uint8_t *characters_utf8;
    size_t characters_len;
    const uint8_t *key_name_utf8;
    size_t key_name_len;
} UkeyrsKeyEvent;

/* ブリッジが Objective-C コントローラへ返す判断です。 */
/* Quyết định cầu nối trả lại cho controller Objective-C. */
typedef struct UkeyrsDecision {
    uint32_t action;
    uint32_t consume;
    uint32_t mode_viet;
    uint32_t menu_changed;
    uint32_t open_target;
    uint32_t flags;
    uint64_t session_id;
    uint64_t generation;
    uint64_t client_token;
    uint32_t text_len;
    uint32_t has_replacement;
    uint32_t replacement_location;
    uint32_t replacement_length;
    uint32_t selection_location;
    uint32_t selection_length;
    uint8_t text[UKEYRS_DECISION_TEXT_BYTES];
} UkeyrsDecision;

/* メニューの 1 項目です。 */
/* Một mục menu. */
typedef struct UkeyrsMenuEntry {
    uint32_t kind;
    uint32_t owner;
    uint32_t action_id;
    uint32_t checked;
    uint32_t enabled;
    uint32_t depth;
    uint32_t parent_index;
    char label[UKEYRS_MENU_LABEL_BYTES];
    char shortcut[UKEYRS_MENU_SHORTCUT_BYTES];
} UkeyrsMenuEntry;

/* 現在の設定から構築したメニューです。 */
/* Menu dựng từ cấu hình hiện tại. */
typedef struct UkeyrsMenuSnapshot {
    uint32_t count;
    UkeyrsMenuEntry entries[UKEYRS_MENU_MAX_ENTRIES];
} UkeyrsMenuSnapshot;

uint32_t ukeyrs_bridge_abi_version(void);

int32_t ukeyrs_bridge_init(const char *config_dir_utf8, size_t config_dir_len);
void ukeyrs_bridge_shutdown(void);

int32_t ukeyrs_bridge_session_create(uint64_t *out_session_id, uint64_t *out_generation);
int32_t ukeyrs_bridge_session_destroy(uint64_t session_id, uint64_t generation);

int32_t ukeyrs_bridge_activate(uint64_t session_id, uint64_t generation, uint64_t client_token,
                               const UkeyrsClientState *client_state, UkeyrsDecision *out_decision);
int32_t ukeyrs_bridge_deactivate(uint64_t session_id, uint64_t generation, uint64_t client_token,
                                 const UkeyrsClientState *client_state,
                                 UkeyrsDecision *out_decision);
int32_t ukeyrs_bridge_commit_composition(uint64_t session_id, uint64_t generation,
                                         uint64_t client_token,
                                         const UkeyrsClientState *client_state,
                                         UkeyrsDecision *out_decision);
int32_t ukeyrs_bridge_client_changed(uint64_t session_id, uint64_t generation,
                                     uint64_t client_token, UkeyrsDecision *out_decision);
int32_t ukeyrs_bridge_handle_key(uint64_t session_id, uint64_t generation, uint64_t client_token,
                                 const UkeyrsKeyEvent *event, const UkeyrsClientState *client_state,
                                 uint32_t source_active, UkeyrsDecision *out_decision);

int32_t ukeyrs_bridge_apply_menu_action(uint64_t session_id, uint64_t generation,
                                        uint64_t client_token, const UkeyrsClientState *client_state,
                                        uint32_t action_id, UkeyrsDecision *out_decision);
int32_t ukeyrs_bridge_menu_snapshot(UkeyrsMenuSnapshot *out_snapshot);

#ifdef __cplusplus
}
#endif

#endif /* UKEYRS_BRIDGE_H */
