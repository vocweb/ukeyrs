//! 設定ファイル・ディレクトリ・ロックの OS 権限制限と排他制御です。
//! Giới hạn quyền tệp, thư mục cấu hình và khóa loại trừ theo hệ điều hành.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;

/// 所有権限 0600 で書き込み専用ファイルを開きます（Unix）／現在ユーザー ACL を設定します（Windows）。
/// Mở tệp với quyền 0600 (Unix) / đặt ACL chỉ người dùng hiện tại (Windows).
pub(crate) fn open_private_file(path: &Path, create_new: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    if create_new {
        options.create_new(true);
    } else {
        options.create(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let file = options.open(path)?;
    restrict_file(path)?;
    Ok(file)
}

/// 設定ファイルを現在ユーザーのみ読み書き可能にします。
/// Hạn chế tệp cấu hình chỉ người dùng hiện tại được đọc/ghi.
pub(crate) fn restrict_file(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
    }
    #[cfg(windows)]
    {
        restrict_windows_acl(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Ok(())
    }
}

/// 設定ディレクトリを現在ユーザーのみアクセス可能にします。
/// Hạn chế thư mục cấu hình chỉ người dùng hiện tại truy cập được.
#[cfg(not(windows))]
pub(crate) fn restrict_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Ok(())
    }
}

/// 設定ロックファイル用のパスから `OpenOptions` を開きます。
/// Mở tệp khóa cấu hình với quyền riêng tư.
pub(crate) fn open_lock_file(path: &Path) -> io::Result<File> {
    open_private_file(path, false)
}

/// 非ブロッキングで排他ロックを試します。取得できた場合だけ `true` を返します。
/// Thử khóa độc quyền không chặn; chỉ trả `true` khi giành được khóa.
pub(crate) fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd as _;
        loop {
            // 安全性: fd は有効な File に属し、LOCK_NB は呼び出しをブロックしません。
            // An toàn: fd thuộc File hợp lệ và LOCK_NB không làm lời gọi bị chặn.
            let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if result == 0 {
                return Ok(true);
            }
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            if error.kind() == io::ErrorKind::WouldBlock {
                return Ok(false);
            }
            return Err(error);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle as _;
        use windows_sys::Win32::Foundation::{ERROR_LOCK_VIOLATION, HANDLE};
        use windows_sys::Win32::Storage::FileSystem::{
            LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY, LockFileEx,
        };
        use windows_sys::Win32::System::IO::OVERLAPPED;

        // 安全性: ゼロ初期化したローカル OVERLAPPED を呼び出しの間だけ参照します。
        // An toàn: OVERLAPPED cục bộ khởi tạo bằng 0 chỉ được tham chiếu trong lời gọi.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        // 安全性: File の有効なハンドルを渡し、OS がロック状態を管理します。
        // An toàn: Truyền handle hợp lệ của File và OS quản lý trạng thái khóa.
        let ok = unsafe {
            LockFileEx(
                file.as_raw_handle() as HANDLE,
                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                0,
                u32::MAX,
                u32::MAX,
                &mut overlapped,
            )
        };
        if ok != 0 {
            Ok(true)
        } else {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_LOCK_VIOLATION as i32) {
                Ok(false)
            } else {
                Err(error)
            }
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = file;
        Ok(true)
    }
}

/// 排他ロックを取得します（ブロック）。
/// Giành khóa độc quyền (chặn).
pub(crate) fn lock_exclusive(file: &File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd as _;
        loop {
            // 安全性: fd は呼び出し元の有効な File から取得しており、flock は fd のみを参照します。
            // An toàn: fd lấy từ File hợp lệ của nơi gọi và flock chỉ tham chiếu fd.
            let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) };
            if result == 0 {
                return Ok(());
            }
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle as _;
        use windows_sys::Win32::Foundation::HANDLE;
        use windows_sys::Win32::Storage::FileSystem::{LOCKFILE_EXCLUSIVE_LOCK, LockFileEx};
        use windows_sys::Win32::System::IO::OVERLAPPED;

        // 安全性: OVERLAPPED はゼロ初期化されたローカル構造体で、呼び出しの間だけ参照されます。
        // An toàn: OVERLAPPED được khởi tạo bằng 0 cục bộ và chỉ được tham chiếu trong lời gọi.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        // 安全性: File の有効なハンドルを渡し、OS がロックを保持します。
        // An toàn: Truyền handle hợp lệ của File và hệ điều hành giữ khóa.
        let ok = unsafe {
            LockFileEx(
                file.as_raw_handle() as HANDLE,
                LOCKFILE_EXCLUSIVE_LOCK,
                0,
                u32::MAX,
                u32::MAX,
                &mut overlapped,
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = file;
        Ok(())
    }
}

/// 排他ロックを解放します。
/// Giải phóng khóa độc quyền.
pub(crate) fn unlock(file: &File) {
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd as _;
        // 安全性: fd は有効な File のもので、LOCK_UN は追加メモリを参照しません。
        // An toàn: fd thuộc File hợp lệ và LOCK_UN không tham chiếu thêm bộ nhớ nào.
        let _ = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle as _;
        use windows_sys::Win32::Foundation::HANDLE;
        use windows_sys::Win32::Storage::FileSystem::UnlockFileEx;
        use windows_sys::Win32::System::IO::OVERLAPPED;

        // 安全性: OVERLAPPED はゼロ初期化されたローカル構造体です。
        // An toàn: OVERLAPPED là cấu trúc cục bộ được khởi tạo bằng 0.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        // 安全性: File の有効なハンドルと同じロック範囲を解除します。
        // An toàn: Mở khóa đúng phạm vi khóa bằng handle hợp lệ của File.
        let _ = unsafe {
            UnlockFileEx(
                file.as_raw_handle() as HANDLE,
                0,
                u32::MAX,
                u32::MAX,
                &mut overlapped,
            )
        };
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = file;
    }
}

#[cfg(windows)]
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt as _;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(windows)]
fn process_user_sid() -> io::Result<&'static str> {
    use std::ffi::CStr;
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::{HANDLE, LocalFree};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidA;
    use windows_sys::Win32::Security::{
        GetTokenInformation, SECURITY_MAX_SID_SIZE, TOKEN_USER, TokenUser,
    };

    static SID: OnceLock<String> = OnceLock::new();
    if let Some(sid) = SID.get() {
        return Ok(sid);
    }

    // 昇格すると所有者が Administrators になり得るため、プロセスのユーザー SID を使う。
    // Dùng SID của tài khoản chạy tiến trình vì khi nâng quyền, chủ sở hữu có thể là Administrators.
    #[repr(C)]
    struct UserBuffer {
        user: TOKEN_USER,
        sid: [u8; SECURITY_MAX_SID_SIZE as usize],
    }
    let mut buffer = std::mem::MaybeUninit::<UserBuffer>::uninit();
    let mut length = 0;
    // GetCurrentProcessToken() は SDK のマクロで、閉じる必要のない疑似ハンドルを返す。
    // Macro GetCurrentProcessToken() của SDK trả về handle giả không cần đóng.
    const PROCESS_TOKEN: HANDLE = -4isize as HANDLE;
    let ok = unsafe {
        GetTokenInformation(
            PROCESS_TOKEN,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size_of::<UserBuffer>() as u32,
            &mut length,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SID はバッファ内を指すため、変換が終わるまでバッファを移動しない。
    // SID trỏ vào bộ đệm nên không di chuyển bộ đệm cho đến khi chuyển đổi xong.
    let mut text = std::ptr::null_mut();
    if unsafe { ConvertSidToStringSidA((*buffer.as_ptr()).user.User.Sid, &mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let sid = unsafe { CStr::from_ptr(text.cast()) }
        .to_str()
        .map(str::to_owned);
    unsafe { LocalFree(text.cast()) };
    let sid = sid.map_err(io::Error::other)?;
    Ok(SID.get_or_init(|| sid))
}

#[cfg(windows)]
fn windows_descriptor(
    inheritance: &str,
) -> io::Result<windows_sys::Win32::Security::PSECURITY_DESCRIPTOR> {
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::PSECURITY_DESCRIPTOR;

    let sid = process_user_sid()?;
    let sddl: Vec<u16> = format!("D:P(A;{inheritance};FA;;;{sid})")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // 安全性: SDDL 文字列と出力ポインタはこの関数内の有効なローカル変数です。
    // An toàn: Chuỗi SDDL và con trỏ đầu ra là biến cục bộ hợp lệ trong hàm này.
    let ok = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(descriptor)
}

#[cfg(windows)]
fn restrict_windows_acl(path: &Path) -> io::Result<()> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{SE_FILE_OBJECT, SetNamedSecurityInfoW};
    use windows_sys::Win32::Security::{
        ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl,
        PROTECTED_DACL_SECURITY_INFORMATION,
    };
    let descriptor = windows_descriptor("")?;
    let mut present = 0;
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut defaulted = 0;
    // 安全性: descriptor は上で生成した有効な記述子で、出力先はローカル変数です。
    // An toàn: descriptor hợp lệ vừa được tạo và đầu ra là biến cục bộ.
    let ok =
        unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) };
    if ok == 0 || present == 0 {
        // 安全性: descriptor は ConvertStringSecurityDescriptorToSecurityDescriptorW が割り当てたものです。
        // An toàn: descriptor được cấp phát bởi ConvertStringSecurityDescriptorToSecurityDescriptorW.
        let _ = unsafe { LocalFree(descriptor) };
        return Err(io::Error::last_os_error());
    }
    let wide_path = wide(path);
    // 安全性: パスは NUL 終端済みで、DACL は有効な descriptor が生存している間だけ使います。
    // An toàn: Đường dẫn đã kết thúc NUL và DACL chỉ dùng khi descriptor còn sống.
    let result = unsafe {
        SetNamedSecurityInfoW(
            wide_path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            dacl,
            std::ptr::null_mut(),
        )
    };
    // 安全性: descriptor はローカルで一度だけ確保されたためここで解放します。
    // An toàn: descriptor được cấp phát cục bộ một lần nên được giải phóng ở đây.
    let _ = unsafe { LocalFree(descriptor) };
    if result != 0 {
        Err(io::Error::from_raw_os_error(result as i32))
    } else {
        Ok(())
    }
}

/// 設定ディレクトリを作成し、所有権限を制限します。
/// Tạo thư mục cấu hình và giới hạn quyền sở hữu.
#[cfg(not(windows))]
pub(crate) fn ensure_private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    restrict_dir(path)
}

#[cfg(windows)]
pub(crate) fn ensure_private_dir(path: &Path) -> io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    use std::path::Component;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::Storage::FileSystem::{CreateDirectoryW, FILE_ATTRIBUTE_REPARSE_POINT};

    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsafe configuration directory",
        )
    };
    if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return Err(invalid());
    }
    let parent = path.parent().ok_or_else(invalid)?;
    fs::create_dir_all(parent)?;
    // 既存の共有フォルダーや子孫の ACL を変更しないよう、作成時だけ権限を渡す。
    // Chỉ truyền quyền lúc tạo để không đổi ACL của thư mục dùng chung và các tệp con có sẵn.
    let name = wide(path);
    let descriptor = windows_descriptor("OICI")?;
    let attributes = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    let created = unsafe { CreateDirectoryW(name.as_ptr(), &attributes) };
    let error = io::Error::last_os_error();
    unsafe { LocalFree(descriptor) };
    if created != 0 {
        return Ok(());
    }
    if error.kind() != io::ErrorKind::AlreadyExists {
        return Err(error);
    }
    let metadata = path.symlink_metadata()?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(invalid());
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().ok_or_else(invalid)?;
        if !entry.file_type()?.is_file()
            || !(matches!(
                name,
                "config.json"
                    | "config.lock"
                    | "config.json.corrupt"
                    | crate::install_request::INSTALL_REQUEST_FILE
                    | crate::single_instance::INSTANCE_LOCK_FILE
                    | crate::single_instance::ACTIVATE_SIGNAL_FILE
            ) || name.starts_with("config.json.corrupt.")
                || name.starts_with(".config.json.tmp.")
                || name.starts_with(".activate.tmp."))
        {
            return Err(invalid());
        }
    }
    Ok(())
}
