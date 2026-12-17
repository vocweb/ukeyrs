#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! 入力エンジンの土台として、ホストと共有する ABI 情報だけを定義します。
//! Định nghĩa thông tin ABI dùng chung với host làm nền cho lõi xử lý.

/// Rust コアと C 境界の間で共有する ABI バージョンです。
/// Phiên bản ABI dùng chung giữa lõi Rust và biên C.
pub const ABI_VERSION: u32 = 1;
