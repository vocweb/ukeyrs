//! C ABI のステータスコード定義です。
//! Định nghĩa mã trạng thái cho C ABI.

/// すべての C ABI 関数が返す安定したステータスコードです。
/// Mã trạng thái ổn định do mọi hàm C ABI trả về.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub(crate) enum Status {
    /// 操作が成功しました。
    /// Thao tác thành công.
    Ok = 0,
    /// 必須ポインタが null または引数が不正です。
    /// Con trỏ bắt buộc bị null hoặc tham số không hợp lệ.
    InvalidArgument = 1,
    /// 必須ポインタが null です。
    /// Con trỏ bắt buộc bị null.
    NullPointer = 2,
    /// ハンドルが登録済みセッションスロットを指していません。
    /// Handle không xác định được ô phiên nào đã đăng ký.
    InvalidHandle = 3,
    /// ハンドルが破棄済みまたは旧世代のセッションを指しています。
    /// Handle trỏ tới thế hệ phiên đã hủy hoặc đã bị thay thế.
    StaleHandle = 4,
    /// 別スレッドが同じセッションハンドルを使用中です。
    /// Luồng khác đang sử dụng cùng handle phiên.
    Busy = 5,
    /// 設定値が対応範囲外です。
    /// Giá trị cấu hình nằm ngoài miền được hỗ trợ.
    InvalidConfig = 6,
    /// 設定スキーマバージョンまたは構造サイズが未対応です。
    /// Phiên bản hoặc kích thước lược đồ cấu hình không được hỗ trợ.
    UnsupportedSchema = 7,
    /// 呼び出し元の出力バッファが小さすぎます。
    /// Bộ đệm đầu ra do nơi gọi cung cấp quá nhỏ.
    BufferTooSmall = 8,
    /// Unicode スカラー入力値が不正です。
    /// Giá trị điểm mã Unicode đầu vào không hợp lệ.
    InvalidUnicode = 9,
    /// FFI 境界で予期しない panic を捕捉しました。
    /// Đã bắt một panic bất ngờ tại biên FFI.
    InternalPanic = 10,
    /// 設定ファイルまたは IPC の入出力に失敗しました。
    /// Lỗi vào/ra của tệp cấu hình hoặc IPC.
    IoError = 11,
}

impl Status {
    /// 安定した C 整数値を返します。
    /// Trả về giá trị số nguyên C ổn định.
    #[must_use]
    pub(crate) const fn code(self) -> i32 {
        self as i32
    }
}
