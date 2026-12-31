//! C ABI 出力バッファの所有権・ゼロ化・解放を管理します。
//! Quản lý quyền sở hữu, xóa bộ nhớ và giải phóng bộ đệm đầu ra C ABI.

use ::zeroize::Zeroize;

use crate::error::Status;

/// Rust 所有の出力バッファ記述子で、C 呼び出し元へ渡します。呼び出し元は `unikey_buffer_free` のみで解放してください。
/// Mô tả bộ đệm đầu ra do Rust sở hữu, giao cho nơi gọi C. Nơi gọi phải giải phóng nó duy nhất bằng `unikey_buffer_free`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnikeyBuffer {
    pub(crate) ptr: *mut u8,
    pub(crate) len: usize,
    pub(crate) cap: usize,
}

impl UnikeyBuffer {
    /// 空のバッファ記述子です。
    /// Mô tả bộ đệm rỗng.
    pub(crate) const EMPTY: Self = Self {
        ptr: core::ptr::null_mut(),
        len: 0,
        cap: 0,
    };
}

/// バイト列を Rust 所有の新しい割り当てへコピーします。
/// Sao chép byte vào vùng cấp phát mới do Rust sở hữu.
pub(crate) fn allocate_output(bytes: &[u8]) -> UnikeyBuffer {
    if bytes.is_empty() {
        return UnikeyBuffer::EMPTY;
    }
    let boxed: Box<[u8]> = bytes.into();
    let len = boxed.len();
    let ptr = Box::into_raw(boxed) as *mut u8;
    UnikeyBuffer { ptr, len, cap: len }
}

/// 呼び出し元の usize 出力パラメータへ値を書き込みます。
/// Ghi giá trị vào tham số đầu ra usize của nơi gọi.
pub(crate) fn write_usize(ptr: *mut usize, value: usize) -> Result<(), Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が書き込み可能な usize 領域を渡します。
    // An toàn: nơi gọi cung cấp vùng usize có thể ghi.
    unsafe {
        ptr.write(value);
    }
    Ok(())
}

/// 所有テキストを呼び出し元バッファへコピーし、必要長を返します。
/// Sao chép văn bản đang sở hữu vào bộ đệm nơi gọi và trả độ dài cần thiết.
pub(crate) fn copy_output(
    buf: *mut u8,
    cap: usize,
    bytes: &[u8],
    out_len: *mut usize,
) -> Result<(), Status> {
    if out_len.is_null() {
        return Err(Status::NullPointer);
    }
    let required = bytes.len();
    if cap < required {
        write_usize(out_len, required)?;
        return Err(Status::BufferTooSmall);
    }
    if required > 0 {
        if buf.is_null() {
            write_usize(out_len, required)?;
            return Err(Status::NullPointer);
        }
        // 安全性: 呼び出し元は cap >= required の書き込み可能バッファを渡します。
        // An toàn: nơi gọi truyền bộ đệm có thể ghi với cap >= required.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, required);
        }
    }
    write_usize(out_len, required)
}

/// 呼び出し元の生ポインタへバッファ記述子を書き込みます。
/// Ghi mô tả bộ đệm vào con trỏ thô của nơi gọi.
pub(crate) fn write_buffer(ptr: *mut UnikeyBuffer, buffer: UnikeyBuffer) -> Result<(), Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が書き込み可能なバッファ記述子領域を渡します。
    // An toàn: nơi gọi cung cấp vùng mô tả bộ đệm có thể ghi.
    unsafe {
        ptr.write(buffer);
    }
    Ok(())
}

/// 呼び出し元の生ポインタからバッファ記述子を読み取ります。
/// Đọc mô tả bộ đệm từ con trỏ thô của nơi gọi.
pub(crate) fn read_buffer(ptr: *const UnikeyBuffer) -> Result<UnikeyBuffer, Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が有効なバッファ記述子ポインタを渡します。
    // An toàn: nơi gọi truyền con trỏ mô tả bộ đệm hợp lệ.
    let value = unsafe { ptr.read() };
    Ok(value)
}

/// 所有バイト領域をその場でゼロに上書きします。安全性: `ptr` は `len` が割り当てと一致する `Box<[u8]>` 由来である必要があります。
/// Ghi đè vùng byte đang sở hữu bằng số không ngay tại chỗ. An toàn: `ptr` phải đến từ `Box<[u8]>` với `len` khớp vùng cấp phát.
unsafe fn zeroize_region(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    // 安全性: 発行元の Box スライスと同じ長さで領域を再構築します。
    // An toàn: dựng lại vùng nhớ với đúng độ dài của Box slice gốc.
    let slice = unsafe { core::slice::from_raw_parts_mut(ptr, len) };
    slice.zeroize();
}

/// Rust 所有の Box 割り当てを再構築して破棄します。安全性: `ptr` と `len` は `allocate_output` が生成した値と完全一致する必要があります。
/// Dựng lại và thả vùng cấp phát Box do Rust sở hữu. An toàn: `ptr` và `len` phải đúng bằng giá trị `allocate_output` đã tạo.
unsafe fn deallocate_region(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    // 安全性: 発行元の Box<[u8]> を正確なポインタと長さで復元します。
    // An toàn: khôi phục đúng Box<[u8]> gốc bằng con trỏ và độ dài chính xác.
    let slice = unsafe { core::slice::from_raw_parts_mut(ptr, len) };
    // 安全性: スライスは元の Box 割り当てと同一なので Box::from_raw が有効です。
    // An toàn: lát cắt trùng với cấp phát Box gốc nên Box::from_raw hợp lệ.
    let boxed = unsafe { Box::from_raw(slice) };
    drop(boxed);
}

/// 解放せずに Rust 所有バッファを消去します（呼び出し元のコピー／テスト用）。
/// Xóa bộ nhớ vùng đệm do Rust sở hữu mà không giải phóng (dùng cho bản sao/kiểm thử).
pub(crate) fn zeroize_buffer(ptr: *mut UnikeyBuffer) -> Result<(), Status> {
    let buffer = read_buffer(ptr)?;
    if buffer.ptr.is_null() {
        return if buffer.len == 0 && buffer.cap == 0 {
            Ok(())
        } else {
            Err(Status::InvalidArgument)
        };
    }
    if buffer.len == 0 || buffer.cap != buffer.len {
        return Err(Status::InvalidArgument);
    }
    // 安全性: 記述子は allocate_output が発行した有効な Rust 所有領域を指します。
    // An toàn: mô tả trỏ tới vùng hợp lệ do Rust sở hữu và `allocate_output` phát hành.
    unsafe {
        zeroize_region(buffer.ptr, buffer.len);
    }
    Ok(())
}

/// Rust 所有バッファを消去して解放し、記述子をゼロに戻します。
/// Xóa bộ nhớ rồi giải phóng vùng đệm do Rust sở hữu, sau đó đưa mô tả về rỗng.
pub(crate) fn free_buffer(ptr: *mut UnikeyBuffer) -> Result<(), Status> {
    let buffer = read_buffer(ptr)?;
    if buffer.ptr.is_null() {
        return if buffer.len == 0 && buffer.cap == 0 {
            // 既に解放済みの記述子は二重解放せず安全に成功を返します。
            // Mô tả đã giải phóng không bị giải phóng hai lần mà trả thành công an toàn.
            reset_descriptor(ptr)?;
            Ok(())
        } else {
            Err(Status::InvalidArgument)
        };
    }
    if buffer.len == 0 || buffer.cap != buffer.len {
        return Err(Status::InvalidArgument);
    }
    // 安全性: 記述子は allocate_output が発行した有効な Rust 所有領域を指します。
    // An toàn: mô tả trỏ tới vùng hợp lệ do Rust sở hữu và `allocate_output` phát hành.
    unsafe {
        zeroize_region(buffer.ptr, buffer.len);
        deallocate_region(buffer.ptr, buffer.len);
    }
    reset_descriptor(ptr)?;
    Ok(())
}

fn reset_descriptor(ptr: *mut UnikeyBuffer) -> Result<(), Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が有効な書き込み可能バッファ記述子を渡します。
    // An toàn: nơi gọi truyền con trỏ mô tả bộ đệm hợp lệ và có thể ghi.
    unsafe {
        ptr.write(UnikeyBuffer::EMPTY);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroize_region_clears_owned_bytes_before_deallocation() {
        let bytes: Box<[u8]> = vec![0xAA_u8; 16].into_boxed_slice();
        let len = bytes.len();
        let ptr = Box::into_raw(bytes) as *mut u8;
        // 安全性: ポインタは直前に Box::into_raw が返した有効な割り当てです。
        // An toàn: con trỏ vừa do Box::into_raw trả về từ cấp phát hợp lệ.
        unsafe {
            zeroize_region(ptr, len);
            let slice = core::slice::from_raw_parts(ptr, len);
            assert!(slice.iter().all(|byte| *byte == 0));
            deallocate_region(ptr, len);
        }
    }

    #[test]
    fn double_free_of_zeroed_descriptor_is_safe() {
        let mut buffer = allocate_output(b"abc");
        assert_eq!(free_buffer(&mut buffer), Ok(()));
        assert_eq!(buffer, UnikeyBuffer::EMPTY);
        assert_eq!(free_buffer(&mut buffer), Ok(()));
    }
}
