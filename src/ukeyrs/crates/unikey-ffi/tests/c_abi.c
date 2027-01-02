/*
 * C ヘッダーのレイアウトと公開 API を直接検証します。
 * Kiểm tra trực tiếp bố cục và API công khai của header C.
 */

#include "unikey.h"

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#if defined(_MSC_VER) && !defined(__cplusplus)
#define UNIKEY_STATIC_ASSERT(cond, name) typedef char unikey_static_assert_##name[(cond) ? 1 : -1]
#else
#define UNIKEY_STATIC_ASSERT(cond, name) _Static_assert(cond, #name)
#endif

UNIKEY_STATIC_ASSERT(sizeof(UnikeyConfig) == 40, config_size);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyConfig, schema_version) == 4, schema_offset);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyConfig, revision) == 36, revision_offset);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyConfigSnapshot) == 52, snapshot_size);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyConfigStoreHandle) == 8, config_store_handle_size);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyMenuSnapshotEntry) == 216, menu_entry_size);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyMenuSnapshot) == 6936, menu_snapshot_size);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyConfigSnapshot, generation) == 8, generation_offset);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyConfigSnapshot, config) == 12, snapshot_config_offset);
UNIKEY_STATIC_ASSERT(sizeof(UnikeySessionHandle) == 8, handle_size);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyBuffer, len) == sizeof(void *), buffer_len_offset);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyBuffer, cap) == sizeof(void *) + sizeof(size_t), buffer_cap_offset);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyOutcome) == 16, outcome_size);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyOutcome, reserved) == 12, outcome_reserved_offset);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyEvent) == 24, event_size);
UNIKEY_STATIC_ASSERT(offsetof(UnikeyEvent, reserved) == 20, event_reserved_offset);
UNIKEY_STATIC_ASSERT(sizeof(UnikeyMacro) == 4 * sizeof(size_t), macro_size);

static UnikeyConfig default_config(void) {
    UnikeyConfig config;
    memset(&config, 0, sizeof(config));
    config.struct_size = (uint32_t)sizeof(UnikeyConfig);
    config.schema_version = UNIKEY_CONFIG_SCHEMA_VERSION;
    config.method = UNIKEY_METHOD_TELEX;
    config.modern_style = 1;
    config.free_marking = 1;
    config.spell_check = 1;
    config.auto_restore = 0;
    config.viet_key = 1;
    config.charset = UNIKEY_CHARSET_UTF8_NFC;
    config.revision = 1;
    return config;
}

static int process_text(UnikeySessionHandle handle, const char *text) {
    UnikeyOutcome outcome;
    const unsigned char *p = (const unsigned char *)text;
    while (*p != 0) {
        int32_t status = unikey_session_process_char(handle, (uint32_t)*p, &outcome);
        if (status != UNIKEY_STATUS_OK) {
            return 1;
        }
        p++;
    }
    return 0;
}

int unikey_c_abi_harness(void) {
    if (unikey_abi_version() != UNIKEY_ABI_VERSION ||
        unikey_ffi_abi_version() != UNIKEY_FFI_ABI_VERSION ||
        unikey_config_schema_version() != UNIKEY_CONFIG_SCHEMA_VERSION) {
        return 1;
    }
    UnikeyConfig config = default_config();
    if (unikey_config_validate(&config) != UNIKEY_STATUS_OK) {
        return 2;
    }
    if (unikey_config_validate(NULL) != UNIKEY_STATUS_NULL_POINTER) {
        return 3;
    }
    UnikeyConfig bad = config;
    bad.schema_version = 99;
    if (unikey_config_validate(&bad) != UNIKEY_STATUS_UNSUPPORTED_SCHEMA) {
        return 4;
    }
    UnikeyConfigSnapshot snapshot;
    if (unikey_config_snapshot(&config, 7u, &snapshot) != UNIKEY_STATUS_OK) {
        return 5;
    }
    if (snapshot.generation != 7u || snapshot.config.method != UNIKEY_METHOD_TELEX ||
        snapshot.config.struct_size != sizeof(UnikeyConfig)) {
        return 6;
    }

    UnikeySessionHandle handle;
    memset(&handle, 0, sizeof(handle));
    if (unikey_session_create(&config, &handle) != UNIKEY_STATUS_OK) {
        return 7;
    }
    if (handle.opaque == 0) {
        return 8;
    }
    if (process_text(handle, "tieengs") != 0) {
        return 9;
    }
    const uint8_t expected_tieng[] = {0x74, 0x69, 0xE1, 0xBA, 0xBF, 0x6E, 0x67};
    size_t length = 0;
    if (unikey_session_output_len(handle, &length) != UNIKEY_STATUS_OK ||
        length != sizeof(expected_tieng)) {
        return 10;
    }
    uint8_t small[2];
    size_t needed = 0;
    if (unikey_session_output_copy(handle, small, sizeof(small), &needed) !=
            UNIKEY_STATUS_BUFFER_TOO_SMALL ||
        needed != sizeof(expected_tieng)) {
        return 11;
    }
    uint8_t exact[16];
    needed = 0;
    if (unikey_session_output_copy(handle, exact, sizeof(exact), &needed) != UNIKEY_STATUS_OK ||
        needed != sizeof(expected_tieng) ||
        memcmp(exact, expected_tieng, sizeof(expected_tieng)) != 0) {
        return 12;
    }
    UnikeyBuffer buffer;
    memset(&buffer, 0, sizeof(buffer));
    if (unikey_session_output_buffer(handle, &buffer) != UNIKEY_STATUS_OK ||
        buffer.len != sizeof(expected_tieng) || buffer.ptr == NULL ||
        buffer.cap != buffer.len) {
        return 13;
    }
    if (memcmp(buffer.ptr, expected_tieng, sizeof(expected_tieng)) != 0) {
        return 14;
    }
    if (unikey_buffer_zeroize(&buffer) != UNIKEY_STATUS_OK) {
        return 15;
    }
    for (size_t i = 0; i < buffer.len; i++) {
        if (buffer.ptr[i] != 0) {
            return 16;
        }
    }
    if (unikey_buffer_free(&buffer) != UNIKEY_STATUS_OK || buffer.ptr != NULL ||
        buffer.len != 0 || buffer.cap != 0) {
        return 17;
    }
    if (unikey_buffer_free(&buffer) != UNIKEY_STATUS_OK) {
        return 18;
    }
    if (unikey_buffer_free(NULL) != UNIKEY_STATUS_NULL_POINTER) {
        return 19;
    }

    uint32_t revision = 0;
    if (unikey_session_config_revision(handle, &revision) != UNIKEY_STATUS_OK ||
        revision == 0) {
        return 20;
    }
    UnikeyConfig vni = config;
    vni.method = UNIKEY_METHOD_VNI;
    vni.revision = 2;
    uint32_t new_revision = 0;
    if (unikey_session_update_config(handle, &vni, &new_revision) != UNIKEY_STATUS_OK ||
        new_revision <= revision) {
        return 21;
    }
    if (unikey_session_reset(handle) != UNIKEY_STATUS_OK) {
        return 22;
    }
    if (unikey_session_process_char(handle, 'a', NULL) != UNIKEY_STATUS_OK ||
        unikey_session_process_char(handle, '1', NULL) != UNIKEY_STATUS_OK) {
        return 23;
    }
    UnikeyBuffer vni_out;
    memset(&vni_out, 0, sizeof(vni_out));
    if (unikey_session_output_buffer(handle, &vni_out) != UNIKEY_STATUS_OK) {
        return 24;
    }
    const uint8_t expected_a_acute[] = {0xC3, 0xA1};
    if (vni_out.len != sizeof(expected_a_acute) ||
        memcmp(vni_out.ptr, expected_a_acute, sizeof(expected_a_acute)) != 0) {
        return 25;
    }
    if (unikey_buffer_free(&vni_out) != UNIKEY_STATUS_OK) {
        return 26;
    }
    if (unikey_session_process_char(handle, 0x110000u, NULL) != UNIKEY_STATUS_INVALID_UNICODE) {
        return 27;
    }

    UnikeyEvent event;
    memset(&event, 0, sizeof(event));
    event.struct_size = (uint32_t)sizeof(UnikeyEvent);
    event.kind = UNIKEY_EVENT_MODE_TOGGLE;
    event.flags = UNIKEY_EVENT_FLAG_VIET_KEY;
    UnikeyOutcome outcome;
    if (unikey_session_process_event(handle, &event, &outcome) != UNIKEY_STATUS_OK ||
        outcome.outcome != UNIKEY_OUTCOME_MODE_CHANGED) {
        return 28;
    }

    UnikeySessionHandle stale = handle;
    if (unikey_session_destroy(handle) != UNIKEY_STATUS_OK) {
        return 29;
    }
    if (unikey_session_destroy(handle) != UNIKEY_STATUS_STALE_HANDLE) {
        return 30;
    }
    if (unikey_session_process_char(stale, 'a', NULL) != UNIKEY_STATUS_STALE_HANDLE) {
        return 31;
    }
    if (unikey_session_create(NULL, &handle) != UNIKEY_STATUS_NULL_POINTER) {
        return 32;
    }
    return 0;
}

int unikey_c_config_store_harness(const char *dir_path) {
    UnikeyConfigStoreHandle handle;
    uint32_t warning = 99u;
    if (unikey_config_store_abi_version() != UNIKEY_CONFIG_STORE_ABI_VERSION) {
        return 1;
    }
    if (dir_path == NULL) {
        return 2;
    }
    int32_t status = unikey_config_store_open((const uint8_t *)dir_path, strlen(dir_path), &handle,
                                              &warning);
    if (status != UNIKEY_STATUS_OK || handle.opaque == 0u || warning != UNIKEY_CONFIG_WARNING_NONE) {
        return 3;
    }
    UnikeyConfigSnapshot snapshot;
    if (unikey_config_store_snapshot(handle, &snapshot) != UNIKEY_STATUS_OK) {
        return 4;
    }
    if (snapshot.struct_size != sizeof(UnikeyConfigSnapshot) ||
        snapshot.schema_version != UNIKEY_CONFIG_SCHEMA_VERSION ||
        snapshot.config.method != UNIKEY_METHOD_TELEX || snapshot.config.viet_key != 1u ||
        snapshot.config.modern_style != 1u || snapshot.config.charset != UNIKEY_CHARSET_UTF8_NFC ||
        snapshot.config.revision != 0u || snapshot.generation != 0u) {
        return 5;
    }
    if (unikey_config_store_snapshot(handle, NULL) != UNIKEY_STATUS_NULL_POINTER) {
        return 6;
    }
    uint32_t changed = 7u;
    if (unikey_config_store_reload(handle, &changed) != UNIKEY_STATUS_OK || changed != 0u) {
        return 7;
    }
    if (unikey_config_store_start_ipc(handle, NULL, 0) != UNIKEY_STATUS_OK) {
        return 8;
    }
    if (unikey_config_store_start_ipc(handle, NULL, 0) != UNIKEY_STATUS_BUSY) {
        return 9;
    }
    if (unikey_config_store_stop_ipc(handle) != UNIKEY_STATUS_OK) {
        return 10;
    }
    if (unikey_config_store_start_watch(handle) != UNIKEY_STATUS_OK) {
        return 11;
    }
    if (unikey_config_store_stop_watch(handle) != UNIKEY_STATUS_OK) {
        return 12;
    }
    if (unikey_menu_abi_version() != UNIKEY_MENU_ABI_VERSION) {
        return 20;
    }
    UnikeyMenuSnapshot menu;
    memset(&menu, 0, sizeof(menu));
    if (unikey_menu_snapshot(handle, UNIKEY_MENU_PLATFORM_LINUX, &menu) != UNIKEY_STATUS_OK) {
        return 21;
    }
    if (menu.struct_size != sizeof(UnikeyMenuSnapshot) ||
        menu.abi_version != UNIKEY_MENU_ABI_VERSION || menu.platform != UNIKEY_MENU_PLATFORM_LINUX ||
        menu.entry_count != 13u || menu.truncated != 0u) {
        return 22;
    }
    if (menu.entries[0].kind != UNIKEY_MENU_KIND_SECTION_HEADER || menu.entries[0].label_len == 0u ||
        menu.entries[0].label[0] != 'U') {
        return 23;
    }
    if (menu.entries[1].kind != UNIKEY_MENU_KIND_ITEM || menu.entries[1].action_id != 1u ||
        menu.entries[1].checked != 1u) {
        return 24;
    }
    uint32_t applied_revision = 0u;
    if (unikey_menu_apply_action(handle, 2u, &applied_revision) != UNIKEY_STATUS_OK ||
        applied_revision != 1u) {
        return 25;
    }
    memset(&menu, 0, sizeof(menu));
    if (unikey_menu_snapshot(handle, UNIKEY_MENU_PLATFORM_LINUX, &menu) != UNIKEY_STATUS_OK ||
        menu.entries[1].checked != 0u || menu.entries[2].checked != 1u) {
        return 26;
    }
    if (unikey_menu_apply_action(handle, 99u, &applied_revision) != UNIKEY_STATUS_INVALID_ARGUMENT) {
        return 27;
    }
    if (unikey_menu_snapshot(handle, 99u, &menu) != UNIKEY_STATUS_INVALID_ARGUMENT) {
        return 28;
    }
    if (unikey_config_store_close(handle) != UNIKEY_STATUS_OK) {
        return 13;
    }
    if (unikey_config_store_close(handle) != UNIKEY_STATUS_STALE_HANDLE) {
        return 14;
    }
    if (unikey_config_store_open(NULL, 1u, &handle, &warning) != UNIKEY_STATUS_NULL_POINTER) {
        return 15;
    }
    if (unikey_config_store_open((const uint8_t *)dir_path, strlen(dir_path), NULL, &warning) !=
        UNIKEY_STATUS_NULL_POINTER) {
        return 16;
    }
    return 0;
}
