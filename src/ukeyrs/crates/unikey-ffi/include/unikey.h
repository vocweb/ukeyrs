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

/* 入力方式の値です。 */
/* Giá trị kiểu gõ đầu vào. */
#define UNIKEY_METHOD_TELEX 1u
#define UNIKEY_METHOD_VNI 2u

/* 出力文字集合の値です。M1 は UTF-8 NFC のみ対応します。 */
/* Giá trị bảng mã đầu ra. M1 chỉ hỗ trợ UTF-8 NFC. */
#define UNIKEY_CHARSET_UTF8_NFC 1u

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

#ifdef __cplusplus
}
#endif

#endif /* UNIKEY_H */
