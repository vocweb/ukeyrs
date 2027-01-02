/*
 * UKeyRs C ABI v1 の公開ヘッダーです。
 * Tệp tiêu đề công khai cho C ABI v1 của UKeyRs.
 */

#ifndef UNIKEY_H
#define UNIKEY_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* バージョンとスキーマ定数です。 */
/* Hằng số phiên bản và lược đồ. */
#define UNIKEY_ABI_VERSION 1u
#define UNIKEY_FFI_ABI_VERSION 1u
#define UNIKEY_CONFIG_SCHEMA_VERSION 1u
#define UNIKEY_CONFIG_STORE_ABI_VERSION 1u
#define UNIKEY_CONFIG_WARNING_NONE 0u
#define UNIKEY_CONFIG_WARNING_CORRUPT_FILE 1u
#define UNIKEY_CONFIG_WARNING_MIGRATED 2u
#define UNIKEY_MENU_ABI_VERSION 1u
#define UNIKEY_MENU_MAX_ENTRIES 32u
#define UNIKEY_MENU_LABEL_BYTES 128u
#define UNIKEY_MENU_SHORTCUT_TOKENS 4u
#define UNIKEY_MENU_SHORTCUT_TOKEN_BYTES 12u
#define UNIKEY_MENU_KIND_SECTION_HEADER 0u
#define UNIKEY_MENU_KIND_ITEM 1u
#define UNIKEY_MENU_KIND_SUBMENU 2u
#define UNIKEY_MENU_KIND_SEPARATOR 3u
#define UNIKEY_MENU_OWNER_USER 0u
#define UNIKEY_MENU_OWNER_SYSTEM 1u
#define UNIKEY_MENU_PLATFORM_MACOS 0u
#define UNIKEY_MENU_PLATFORM_WINDOWS 1u
#define UNIKEY_MENU_PLATFORM_LINUX 2u
#define UNIKEY_MENU_NO_PARENT UINT32_MAX

/* 入力方式の値です。 */
/* Giá trị kiểu gõ đầu vào. */
#define UNIKEY_METHOD_TELEX 1u
#define UNIKEY_METHOD_VNI 2u
#define UNIKEY_METHOD_SIMPLE_TELEX 3u
#define UNIKEY_METHOD_VIQR 4u
#define UNIKEY_METHOD_CUSTOM 5u

/* 出力文字集合の値です。どの値でも出力は UTF-8 です。 */
/* Giá trị bảng mã đầu ra. Với mọi giá trị, đầu ra luôn là UTF-8. */
#define UNIKEY_CHARSET_UTF8_NFC 1u
#define UNIKEY_CHARSET_UTF8_NFD 2u
#define UNIKEY_CHARSET_TCVN3 3u
#define UNIKEY_CHARSET_VNI_WINDOWS 4u
#define UNIKEY_CHARSET_VIQR 5u

/* 省略入力表の上限と、1 回の出力の最大 UTF-8 バイト数です。 */
/* Giới hạn bảng gõ tắt và số byte UTF-8 tối đa của một lần xuất. */
#define UNIKEY_MAX_MACROS 256u
#define UNIKEY_MAX_OUTPUT_BYTES 1536u

/* C ABI のステータスコードです。 */
/* Mã trạng thái C ABI. */
#define UNIKEY_STATUS_OK 0
#define UNIKEY_STATUS_INVALID_ARGUMENT 1
#define UNIKEY_STATUS_NULL_POINTER 2
#define UNIKEY_STATUS_INVALID_HANDLE 3
#define UNIKEY_STATUS_STALE_HANDLE 4
#define UNIKEY_STATUS_BUSY 5
#define UNIKEY_STATUS_INVALID_CONFIG 6
#define UNIKEY_STATUS_UNSUPPORTED_SCHEMA 7
#define UNIKEY_STATUS_BUFFER_TOO_SMALL 8
#define UNIKEY_STATUS_INVALID_UNICODE 9
#define UNIKEY_STATUS_INTERNAL_PANIC 10
#define UNIKEY_STATUS_IO_ERROR 11

/* 出力結果フラグのビットです。 */
/* Các bit cờ kết quả đầu ra. */
#define UNIKEY_OUTCOME_FLAG_CONSUMED 1u
#define UNIKEY_OUTCOME_FLAG_FINALIZE (1u << 1)
#define UNIKEY_OUTCOME_FLAG_CANCEL (1u << 2)
#define UNIKEY_OUTCOME_FLAG_PASS_THROUGH (1u << 3)
#define UNIKEY_OUTCOME_FLAG_MODE_VIET (1u << 4)
#define UNIKEY_OUTCOME_FLAG_COMPOSING (1u << 5)
#define UNIKEY_OUTCOME_FLAG_LIMIT (1u << 6)

/* 結果種別の値です。UnikeyOutcome.outcome と比較します。 */
/* Giá trị loại kết quả, so sánh với UnikeyOutcome.outcome. */
#define UNIKEY_OUTCOME_COMPOSE 1u
#define UNIKEY_OUTCOME_COMMIT_BEFORE_SEPARATOR 2u
#define UNIKEY_OUTCOME_COMMIT_INCLUDING_SEPARATOR 3u
#define UNIKEY_OUTCOME_COMMIT_AND_HAND_COMMAND 4u
#define UNIKEY_OUTCOME_COMMIT_BEFORE_MOVE 13u
#define UNIKEY_OUTCOME_HANDLED_BY_APP 5u
#define UNIKEY_OUTCOME_MODE_CHANGED 6u
#define UNIKEY_OUTCOME_CANCELED 7u
#define UNIKEY_OUTCOME_COMPOSITION_REJECTED 8u
#define UNIKEY_OUTCOME_PROTECTED 9u
#define UNIKEY_OUTCOME_PASTE_PASS_THROUGH 10u
#define UNIKEY_OUTCOME_LIMIT_REACHED 11u
#define UNIKEY_OUTCOME_IGNORED 12u

/* イベント種別の値です。 */
/* Giá trị loại sự kiện. */
#define UNIKEY_EVENT_SENSITIVE_FIELD 1u
#define UNIKEY_EVENT_OWNERSHIP_LOST 2u
#define UNIKEY_EVENT_OWNERSHIP_ACQUIRED 3u
#define UNIKEY_EVENT_FOCUS_WILL_CHANGE 4u
#define UNIKEY_EVENT_MODE_TOGGLE 5u
#define UNIKEY_EVENT_COMPOSITION_REJECTED 6u
#define UNIKEY_EVENT_COMMAND 7u
#define UNIKEY_EVENT_PASTE 8u
#define UNIKEY_EVENT_OTHER 9u
#define UNIKEY_EVENT_RESTORE_KEYS 10u

/* イベントフラグのビットです。 */
/* Các bit cờ sự kiện. */
#define UNIKEY_EVENT_FLAG_ALLOWS_COMMIT 1u
#define UNIKEY_EVENT_FLAG_AUTO_REPEAT (1u << 1)
#define UNIKEY_EVENT_FLAG_HOST_CANCEL (1u << 2)
#define UNIKEY_EVENT_FLAG_ACTIVE (1u << 3)
#define UNIKEY_EVENT_FLAG_VIET_KEY (1u << 4)

/* ホストコマンドの値です。 */
/* Giá trị lệnh chủ phiên. */
#define UNIKEY_COMMAND_OTHER 0u
#define UNIKEY_COMMAND_ENTER 1u
#define UNIKEY_COMMAND_TAB 2u
#define UNIKEY_COMMAND_ARROW_LEFT 3u
#define UNIKEY_COMMAND_ARROW_RIGHT 4u
#define UNIKEY_COMMAND_ARROW_UP 5u
#define UNIKEY_COMMAND_ARROW_DOWN 6u
#define UNIKEY_COMMAND_ESCAPE 7u
#define UNIKEY_COMMAND_SHORTCUT 8u

/* 制限理由の値です。 */
/* Giá trị lý do giới hạn. */
#define UNIKEY_LIMIT_NONE 0u
#define UNIKEY_LIMIT_RAW_KEYS 1u
#define UNIKEY_LIMIT_TEMP_UTF8_BYTES 2u
#define UNIKEY_LIMIT_TEMP_UTF16_UNITS 3u
#define UNIKEY_LIMIT_TEMP_SCALARS 4u
#define UNIKEY_LIMIT_TEMP_GRAPHEMES 5u
#define UNIKEY_LIMIT_COMPOSITION_REJECTED 6u

/* バージョン付き設定レイアウトです。struct_size は sizeof(UnikeyConfig) です。 */
/* Bố cục cấu hình có phiên bản. struct_size phải bằng sizeof(UnikeyConfig). */
typedef struct UnikeyConfig {
    uint32_t struct_size;
    uint32_t schema_version;
    uint32_t method;
    uint32_t modern_style;
    uint32_t free_marking;
    uint32_t spell_check;
    uint32_t auto_restore;
    uint32_t viet_key;
    uint32_t charset;
    uint32_t revision;
} UnikeyConfig;

/* 検証済み設定のスナップショットです。 */
/* Ảnh chụp cấu hình đã kiểm tra. */
typedef struct UnikeyConfigSnapshot {
    uint32_t struct_size;
    uint32_t schema_version;
    uint32_t generation;
    UnikeyConfig config;
} UnikeyConfigSnapshot;

/* 設定ストアの世代付き不透明ハンドルです。 */
/* Handle trong suốt có thế hệ của kho cấu hình. */
typedef struct UnikeyConfigStoreHandle {
    uint64_t opaque;
} UnikeyConfigStoreHandle;

/* メニューの 1 エントリを表す固定長レイアウトです。 */
/* Bố cục cố định biểu diễn một mục menu. */
typedef struct UnikeyMenuSnapshotEntry {
    uint32_t kind;
    uint32_t owner;
    uint32_t action_id;
    uint32_t checked;
    uint32_t enabled;
    uint32_t parent_index;
    uint32_t depth;
    uint32_t shortcut_count;
    uint32_t label_len;
    uint8_t label[UNIKEY_MENU_LABEL_BYTES];
    uint8_t shortcut_len[UNIKEY_MENU_SHORTCUT_TOKENS];
    uint8_t shortcut_tokens[UNIKEY_MENU_SHORTCUT_TOKENS][UNIKEY_MENU_SHORTCUT_TOKEN_BYTES];
} UnikeyMenuSnapshotEntry;

/* 現在設定から構築したメニュー全体のスナップショットです。 */
/* Ảnh chụp toàn bộ menu dựng từ cấu hình hiện tại. */
typedef struct UnikeyMenuSnapshot {
    uint32_t struct_size;
    uint32_t abi_version;
    uint32_t locale;
    uint32_t platform;
    uint32_t entry_count;
    uint32_t truncated;
    UnikeyMenuSnapshotEntry entries[UNIKEY_MENU_MAX_ENTRIES];
} UnikeyMenuSnapshot;

/* 不透明なセッションハンドルです。破棄後は STALE_HANDLE になります。 */
/* Handle phiên không trong suốt. Sau khi hủy sẽ trả STALE_HANDLE. */
typedef struct UnikeySessionHandle {
    uint64_t opaque;
} UnikeySessionHandle;

/* Rust 所有の出力バッファです。呼び出し元は直接 free せず unikey_buffer_free を使います。 */
/* Bộ đệm đầu ra do Rust sở hữu. Nơi gọi không tự free mà dùng unikey_buffer_free. */
typedef struct UnikeyBuffer {
    uint8_t *ptr;
    size_t len;
    size_t cap;
} UnikeyBuffer;

/* 1 回の処理結果です。reserved は 0 を渡します。 */
/* Kết quả một lần xử lý. reserved phải bằng 0. */
typedef struct UnikeyOutcome {
    uint32_t outcome;
    uint32_t flags;
    uint32_t limit_reason;
    uint32_t reserved;
} UnikeyOutcome;

/* ホストイベントです。struct_size は sizeof(UnikeyEvent)、reserved は 0 です。 */
/* Sự kiện chủ phiên. struct_size bằng sizeof(UnikeyEvent), reserved bằng 0. */
typedef struct UnikeyEvent {
    uint32_t struct_size;
    uint32_t kind;
    uint32_t flags;
    uint32_t command;
    uint32_t accepted_scalars;
    uint32_t reserved;
} UnikeyEvent;

/* リンクされたコアの ABI バージョンを返します。 */
/* Trả về phiên bản ABI của lõi được liên kết. */
uint32_t unikey_abi_version(void);

/* ブリッジ向け FFI ABI バージョンを返します。 */
/* Trả về phiên bản ABI FFI dành cho cầu nối. */
uint32_t unikey_ffi_abi_version(void);

/* 設定スキーマバージョンを返します。 */
/* Trả về phiên bản lược đồ cấu hình. */
uint32_t unikey_config_schema_version(void);

/* 設定レイアウトと値を検証します。 */
/* Kiểm tra bố cục và giá trị cấu hình. */
int32_t unikey_config_validate(const UnikeyConfig *config);

/* 検証済み設定のスナップショットを書き出します。 */
/* Ghi ảnh chụp cấu hình đã kiểm tra. */
int32_t unikey_config_snapshot(const UnikeyConfig *config, uint32_t generation,
                               UnikeyConfigSnapshot *out_snapshot);

/* セッションを作成し世代付きハンドルを返します。 */
/* Tạo phiên và trả về handle có thế hệ. */
int32_t unikey_session_create(const UnikeyConfig *config, UnikeySessionHandle *out_handle);

/* セッションを破棄します。二重破棄は STALE_HANDLE を返します。 */
/* Hủy phiên. Hủy hai lần trả STALE_HANDLE. */
int32_t unikey_session_destroy(UnikeySessionHandle handle);

/* 設定とモードを保ったまま一時状態を初期化します。 */
/* Đặt lại trạng thái tạm thời trong khi giữ cấu hình và chế độ. */
int32_t unikey_session_reset(UnikeySessionHandle handle);

/* 所有テキストを保ったまま設定を更新しリビジョンを返します。 */
/* Cập nhật cấu hình khi giữ văn bản đang sở hữu và trả về phiên bản. */
int32_t unikey_session_update_config(UnikeySessionHandle handle, const UnikeyConfig *config,
                                     uint32_t *out_revision);

/* 省略入力 1 件です。文字列は NUL 終端不要で、呼び出し中だけ参照されます。 */
/* Một mục gõ tắt. Chuỗi không cần kết thúc NUL và chỉ được đọc trong lúc gọi. */
typedef struct UnikeyMacro {
    const uint8_t *abbreviation;
    size_t abbreviation_len;
    const uint8_t *replacement;
    size_t replacement_len;
} UnikeyMacro;

/* UNIKEY_METHOD_CUSTOM の 10 個のキー欄を改行区切りで設定します。 */
/* Đặt mười ô phím của UNIKEY_METHOD_CUSTOM, cách nhau bằng ký tự xuống dòng. */
int32_t unikey_session_set_custom_keys(UnikeySessionHandle handle, const uint8_t *keys_utf8,
                                       size_t keys_len);

/* 省略入力表を差し替えます。count が 0 なら消去します。 */
/* Thay bảng gõ tắt. count bằng 0 thì xóa bảng. */
int32_t unikey_session_set_macros(UnikeySessionHandle handle, const UnikeyMacro *items,
                                  size_t count);

/* 設定リビジョンを取得します。 */
/* Lấy phiên bản cấu hình. */
int32_t unikey_session_config_revision(UnikeySessionHandle handle, uint32_t *out_revision);

/* Unicode スカラーを 1 文字処理します。out_outcome は NULL でも構いません。 */
/* Xử lý một điểm mã Unicode như phím ký tự. out_outcome có thể NULL. */
int32_t unikey_session_process_char(UnikeySessionHandle handle, uint32_t codepoint,
                                    UnikeyOutcome *out_outcome);

/* Backspace を処理します。out_outcome は NULL でも構いません。 */
/* Xử lý Backspace. out_outcome có thể NULL. */
int32_t unikey_session_process_backspace(UnikeySessionHandle handle, UnikeyOutcome *out_outcome);

/* ホストイベントを処理します。out_outcome は NULL でも構いません。 */
/* Xử lý sự kiện chủ phiên. out_outcome có thể NULL. */
int32_t unikey_session_process_event(UnikeySessionHandle handle, const UnikeyEvent *event,
                                     UnikeyOutcome *out_outcome);

/* 所有テキストの UTF-8 バイト長を返します。 */
/* Trả về độ dài byte UTF-8 của văn bản đang sở hữu. */
int32_t unikey_session_output_len(UnikeySessionHandle handle, size_t *out_len);

/* 所有テキストを呼び出し元バッファへコピーします。NUL 終端は付けません。 */
/* Sao chép văn bản đang sở hữu vào bộ đệm nơi gọi, không thêm NUL. */
int32_t unikey_session_output_copy(UnikeySessionHandle handle, uint8_t *buf, size_t cap,
                                   size_t *out_len);

/* Rust 所有の出力バッファを割り当てて返します。 */
/* Cấp phát rồi trả về bộ đệm đầu ra do Rust sở hữu. */
int32_t unikey_session_output_buffer(UnikeySessionHandle handle, UnikeyBuffer *out_buffer);

/* バッファをゼロ化して解放し記述子を空にします。空記述子への再呼び出しは安全です。 */
/* Zero hóa rồi giải phóng bộ đệm và làm rỗng mô tả. Gọi lại trên mô tả rỗng an toàn. */
int32_t unikey_buffer_free(UnikeyBuffer *buffer);

/* 解放せずにバッファ内容をゼロ化します。 */
/* Zero hóa nội dung bộ đệm mà không giải phóng. */
int32_t unikey_buffer_zeroize(UnikeyBuffer *buffer);

/* 設定ストア C ABI のバージョンを返します。 */
/* Trả về phiên bản C ABI của kho cấu hình. */
uint32_t unikey_config_store_abi_version(void);

/* 設定ストアを開き、検証済み設定を RAM に保持します。config_dir が NULL/0 なら OS 既定パスです。 */
/* Mở kho cấu hình và giữ cấu hình đã xác thực trong RAM; NULL/0 dùng đường dẫn mặc định của OS. */
int32_t unikey_config_store_open(const uint8_t *config_dir_utf8, size_t config_dir_len,
                                 UnikeyConfigStoreHandle *out_handle, uint32_t *out_warning);

/* 設定ストアを閉じ、IPC と監視を停止してハンドルを無効化します。 */
/* Đóng kho cấu hình, dừng IPC và theo dõi rồi vô hiệu hóa handle. */
int32_t unikey_config_store_close(UnikeyConfigStoreHandle handle);

/* ディスクから再読み込みし、より新しい設定なら適用して changed に 1 を返します。 */
/* Đọc lại từ đĩa, áp dụng nếu mới hơn và ghi 1 vào changed. */
int32_t unikey_config_store_reload(UnikeyConfigStoreHandle handle, uint32_t *out_changed);

/* RAM 上の現在設定スナップショットをコピーします。 */
/* Sao chép ảnh chụp cấu hình hiện tại trong RAM. */
int32_t unikey_config_store_snapshot(UnikeyConfigStoreHandle handle,
                                     UnikeyConfigSnapshot *out_snapshot);

/* 設定同期 IPC の待受を開始します。endpoint が NULL/0 なら既定エンドポイントです。 */
/* Bắt đầu lắng nghe IPC đồng bộ cấu hình; NULL/0 dùng điểm cuối mặc định. */
int32_t unikey_config_store_start_ipc(UnikeyConfigStoreHandle handle,
                                      const uint8_t *endpoint_utf8, size_t endpoint_len);

/* 設定同期 IPC の待受を停止します。 */
/* Dừng lắng nghe IPC đồng bộ cấu hình. */
int32_t unikey_config_store_stop_ipc(UnikeyConfigStoreHandle handle);

/* ファイル監視フォールバックを開始します。 */
/* Bắt đầu theo dõi tệp dự phòng. */
int32_t unikey_config_store_start_watch(UnikeyConfigStoreHandle handle);

/* ファイル監視フォールバックを停止します。 */
/* Dừng theo dõi tệp dự phòng. */
int32_t unikey_config_store_stop_watch(UnikeyConfigStoreHandle handle);

/* メニュー C ABI のバージョンを返します。 */
/* Trả về phiên bản C ABI của menu. */
uint32_t unikey_menu_abi_version(void);

/* ストアの現在設定からメニュースナップショットを書き出します。 */
/* Ghi ảnh chụp menu từ cấu hình hiện tại của kho. */
int32_t unikey_menu_snapshot(UnikeyConfigStoreHandle store, uint32_t platform,
                             UnikeyMenuSnapshot *out_snapshot);

/* メニュー操作を設定へ反映し、成功時の改訂番号を返します。 */
/* Áp dụng thao tác menu vào cấu hình và trả về bản sửa đổi khi thành công. */
int32_t unikey_menu_apply_action(UnikeyConfigStoreHandle store, uint32_t action_id,
                                 uint32_t *out_revision);

#ifdef __cplusplus
}
#endif

#endif /* UNIKEY_H */
