#![deny(missing_docs)]

//! OS ブリッジが安全にリンクできる C ABI の出口です。
//! Điểm xuất C ABI để cầu nối hệ điều hành liên kết an toàn.

/// リンクされたコアが実装する ABI バージョンを返します。
/// Trả về phiên bản ABI mà lõi được liên kết đang triển khai.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_abi_version() -> u32 {
    unikey_core::ABI_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_matches_core() {
        assert_eq!(unikey_abi_version(), unikey_core::ABI_VERSION);
    }
}
