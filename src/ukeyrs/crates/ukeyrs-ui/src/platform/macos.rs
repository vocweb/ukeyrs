//! macOS の公開 TIS API による入力ソース状態と OS 操作です。
//! Trạng thái nguồn nhập qua API TIS công khai và thao tác OS trên macOS.

use std::path::Path;

use ukeyrs_config::KeyCombo;
use ukeyrs_platform::{
    ActivationOutcome, ActivationReason, AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck,
    ShortcutConflict, SourceStatus,
};

use super::build_info;
use super::{run_command, validate_config_path, validate_https_url};

/// UKeyRs 入力ソースの識別子です（M2 の IMK バンドルと一致させます）。
/// Mã nhận diện nguồn nhập UKeyRs (khớp với gói IMK ở M2).
pub const UKEYRS_INPUT_SOURCE_ID: &str = "com.vocweb.inputmethod.ukeyrs";

/// UKeyRs 入力モードの TIS 識別子です（単一モードの input method 用）。
/// Mã TIS của chế độ nhập UKeyRs (dùng cho input method một mode).
pub const UKEYRS_INPUT_MODE_ID: &str = "com.vocweb.inputmethod.ukeyrs.vietnamese";

/// 現在の入力ソースが UKeyRs 本体またはその入力モードか判定します。
/// Kiểm tra nguồn nhập hiện tại có phải UKeyRs hoặc mode nhập của nó hay không.
#[must_use]
pub fn is_ukeyrs_input_source_id(id: &str) -> bool {
    id == UKEYRS_INPUT_SOURCE_ID
        || id == UKEYRS_INPUT_MODE_ID
        || id.starts_with("com.vocweb.inputmethod.ukeyrs.")
}

/// macOS の既定ショートカットとして OS が予約する組み合わせです。
/// Các tổ hợp macOS mặc định do hệ điều hành giữ.
const MACOS_RESERVED_COMBOS: &[&str] = &[
    "ctrl+space",
    "ctrl+alt+space",
    "meta+space",
    "meta+tab",
    "shift+meta+3",
    "shift+meta+4",
    "shift+meta+5",
    "meta+q",
    "ctrl+meta+q",
    "alt+meta+escape",
];

/// macOS 向け `PlatformHost` 実装です。
/// Cài đặt `PlatformHost` cho macOS.
pub struct MacPlatformHost;

impl PlatformHost for MacPlatformHost {
    fn source_status(&self) -> SourceStatus {
        match query_current_input_source_id() {
            Some(id) if is_ukeyrs_input_source_id(&id) => SourceStatus::Active,
            Some(_) => SourceStatus::Inactive,
            None => SourceStatus::Unverified,
        }
    }

    fn activate_input_source(&self, _reason: ActivationReason) -> ActivationOutcome {
        activate(&mut carbon::Tis)
    }

    fn check_shortcut(&self, combo: &KeyCombo) -> ShortcutCheck {
        if MACOS_RESERVED_COMBOS.iter().any(|reserved| {
            KeyCombo::parse(reserved)
                .map(|parsed| parsed == *combo)
                .unwrap_or(false)
        }) {
            ShortcutCheck::Conflict(ShortcutConflict::OsReserved)
        } else {
            ShortcutCheck::Available
        }
    }

    fn open_keyboard_settings(&self) -> PlatformOutcome {
        run_command(
            "/usr/bin/open",
            &["x-apple.systempreferences:com.apple.Keyboard-Settings.extension"],
        )
    }

    fn reveal_config_file(&self, path: &Path) -> PlatformOutcome {
        if let Err(reason) = validate_config_path(path) {
            return PlatformOutcome::Failed(reason);
        }
        let path_text = path.to_string_lossy();
        run_command("/usr/bin/open", &["-R", path_text.as_ref()])
    }

    fn open_url(&self, url: &str) -> PlatformOutcome {
        if let Err(reason) = validate_https_url(url) {
            return PlatformOutcome::Failed(reason);
        }
        run_command("/usr/bin/open", &[url])
    }

    fn open_installed_apps(&self) -> PlatformOutcome {
        let Ok(exe) = std::env::current_exe() else {
            return PlatformOutcome::Unavailable;
        };
        let mut package = exe.clone();
        for ancestor in exe.ancestors() {
            if ancestor.extension().is_some_and(|ext| ext == "app") {
                package = ancestor.to_path_buf();
                break;
            }
        }
        self.reveal_config_file(&package)
    }

    fn open_notification_settings(&self) -> PlatformOutcome {
        run_command(
            "/usr/bin/open",
            &["x-apple.systempreferences:com.apple.Notifications-Settings.extension"],
        )
    }

    fn app_metadata(&self) -> AppMetadata {
        build_info::metadata()
    }
}

/// 有効化に使う TIS の操作です。実機のソースを変えずに手順を検証できるよう分けています。
/// Các thao tác TIS dùng khi kích hoạt, tách riêng để kiểm thử trình tự mà không đổi nguồn thật.
trait SourceApi {
    fn current(&mut self) -> Option<String>;
    /// `id` と完全一致するソースの状態です。
    /// Trạng thái của nguồn khớp chính xác `id`.
    fn find(&mut self, id: &str) -> Option<SourceState>;
    fn enable(&mut self, id: &str) -> Result<(), i32>;
    fn select(&mut self, id: &str) -> Result<(), i32>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SourceState {
    enabled: bool,
    can_enable: bool,
    can_select: bool,
}

fn activate(api: &mut impl SourceApi) -> ActivationOutcome {
    let Some(before) = api.current() else {
        return ActivationOutcome::NeedsUser;
    };
    // サービスの応答はここでは確認できないため、選択できても準備完了とは報告しません。
    // Chưa xác minh được phản hồi của dịch vụ tại đây nên dù đã chọn cũng không báo sẵn sàng.
    if before == UKEYRS_INPUT_MODE_ID {
        return ActivationOutcome::Pending;
    }
    let Some(source) = api.find(UKEYRS_INPUT_MODE_ID) else {
        return ActivationOutcome::NeedsUser;
    };
    if !source.enabled {
        if !source.can_enable {
            return ActivationOutcome::NeedsUser;
        }
        // 入力モードは親の入力メソッドが有効でないと選択できません。
        // Chế độ gõ chỉ chọn được khi bộ gõ cha đã bật.
        let parent = api.find(UKEYRS_INPUT_SOURCE_ID);
        if parent.is_some_and(|parent| !parent.enabled && parent.can_enable)
            && let Err(status) = api.enable(UKEYRS_INPUT_SOURCE_ID)
        {
            return ActivationOutcome::Failed(format!("TISEnableInputSource {status}"));
        }
        if api.current().as_ref() != Some(&before) {
            return ActivationOutcome::Cancelled;
        }
        if let Err(status) = api.enable(UKEYRS_INPUT_MODE_ID) {
            return ActivationOutcome::Failed(format!("TISEnableInputSource {status}"));
        }
    }
    if !api
        .find(UKEYRS_INPUT_MODE_ID)
        .is_some_and(|source| source.enabled && source.can_select)
    {
        return ActivationOutcome::NeedsUser;
    }
    // 待っている間に利用者が別のソースを選んだら、その選択を優先します。
    // Nếu người dùng đổi nguồn trong lúc chờ thì tôn trọng lựa chọn đó.
    if api.current().as_ref() != Some(&before) {
        return ActivationOutcome::Cancelled;
    }
    if let Err(status) = api.select(UKEYRS_INPUT_MODE_ID) {
        return ActivationOutcome::Failed(format!("TISSelectInputSource {status}"));
    }
    if api.current().as_deref() == Some(UKEYRS_INPUT_MODE_ID) {
        ActivationOutcome::Pending
    } else {
        ActivationOutcome::NeedsUser
    }
}

fn query_current_input_source_id() -> Option<String> {
    carbon::current_input_source_id()
}

mod carbon {
    use std::ffi::c_void;

    use super::{SourceApi, SourceState};

    type CfTypeRef = *const c_void;

    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn TISCopyCurrentKeyboardInputSource() -> CfTypeRef;
        fn TISGetInputSourceProperty(source: CfTypeRef, property_key: CfTypeRef) -> CfTypeRef;
        fn TISCreateInputSourceList(properties: CfTypeRef, include_all_installed: u8) -> CfTypeRef;
        fn TISEnableInputSource(source: CfTypeRef) -> i32;
        fn TISSelectInputSource(source: CfTypeRef) -> i32;
        static kTISPropertyInputSourceID: CfTypeRef;
        static kTISPropertyInputSourceIsEnabled: CfTypeRef;
        static kTISPropertyInputSourceIsEnableCapable: CfTypeRef;
        static kTISPropertyInputSourceIsSelectCapable: CfTypeRef;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringGetCString(
            string: CfTypeRef,
            buffer: *mut u8,
            buffer_size: isize,
            encoding: u32,
        ) -> u8;
        fn CFRelease(value: CfTypeRef);
        fn CFArrayGetCount(array: CfTypeRef) -> isize;
        fn CFArrayGetValueAtIndex(array: CfTypeRef, index: isize) -> CfTypeRef;
        fn CFBooleanGetValue(value: CfTypeRef) -> u8;
    }

    /// 公開 TIS API による実装です。TIS の制約によりメインスレッドで呼びます。
    /// Triển khai bằng API TIS công khai, phải gọi trên luồng chính theo ràng buộc của TIS.
    pub(super) struct Tis;

    /// `id` と完全一致するソースへの処理を、一覧が生きている間に実行します。
    /// Thao tác trên nguồn khớp chính xác `id` trong lúc danh sách còn sống.
    fn with_source<T>(id: &str, operation: impl FnOnce(CfTypeRef) -> T) -> Option<T> {
        // 安全性: null は全件取得を表し、返る配列の所有権は呼び出し側にあります。
        // An toàn: null nghĩa là lấy tất cả, mảng trả về thuộc quyền sở hữu của nơi gọi.
        let list = unsafe { TISCreateInputSourceList(std::ptr::null(), 1) };
        if list.is_null() {
            return None;
        }
        // 安全性: 添字は配列の範囲内で、要素は配列の解放まで有効です。
        // An toàn: chỉ số nằm trong mảng và phần tử còn hợp lệ tới khi giải phóng mảng.
        let found = (0..unsafe { CFArrayGetCount(list) })
            .map(|index| unsafe { CFArrayGetValueAtIndex(list, index) })
            .find(|source| source_id(*source).as_deref() == Some(id))
            .map(operation);
        // 安全性: 所有する配列を一度だけ解放します。
        // An toàn: giải phóng đúng một lần mảng đang sở hữu.
        unsafe { CFRelease(list) };
        found
    }

    fn flag(source: CfTypeRef, key: CfTypeRef) -> bool {
        // 安全性: source は有効な TISInputSourceRef、key は CFBoolean を返す公開キーです。
        // An toàn: source là TISInputSourceRef hợp lệ, key là khóa công khai trả về CFBoolean.
        unsafe {
            let value = TISGetInputSourceProperty(source, key);
            !value.is_null() && CFBooleanGetValue(value) != 0
        }
    }

    fn status(result: Option<i32>) -> Result<(), i32> {
        // -50 は paramErr で、対象のソースが消えた場合に使います。
        // -50 là paramErr, dùng khi nguồn cần thao tác không còn.
        match result.unwrap_or(-50) {
            0 => Ok(()),
            status => Err(status),
        }
    }

    impl SourceApi for Tis {
        fn current(&mut self) -> Option<String> {
            current_input_source_id()
        }

        fn find(&mut self, id: &str) -> Option<SourceState> {
            // 安全性: キー定数は Carbon が公開する有効な CFStringRef です。
            // An toàn: các hằng khóa là CFStringRef hợp lệ do Carbon công bố.
            with_source(id, |source| unsafe {
                SourceState {
                    enabled: flag(source, kTISPropertyInputSourceIsEnabled),
                    can_enable: flag(source, kTISPropertyInputSourceIsEnableCapable),
                    can_select: flag(source, kTISPropertyInputSourceIsSelectCapable),
                }
            })
        }

        fn enable(&mut self, id: &str) -> Result<(), i32> {
            // 安全性: source は一覧が生きている間だけ渡されます。
            // An toàn: source chỉ được truyền khi danh sách còn sống.
            status(with_source(id, |source| unsafe {
                TISEnableInputSource(source)
            }))
        }

        fn select(&mut self, id: &str) -> Result<(), i32> {
            // 安全性: source は一覧が生きている間だけ渡されます。
            // An toàn: source chỉ được truyền khi danh sách còn sống.
            status(with_source(id, |source| unsafe {
                TISSelectInputSource(source)
            }))
        }
    }

    pub(super) fn current_input_source_id() -> Option<String> {
        // 安全性: TIS API は公開 C API で、返る CFTypeRef は呼び出し後に所有権を持ちます。
        // An toàn: TIS API là C API công khai, CFTypeRef trả về thuộc quyền sở hữu của nơi gọi.
        let source = unsafe { TISCopyCurrentKeyboardInputSource() };
        if source.is_null() {
            return None;
        }
        let result = source_id(source);
        // 安全性: TISCopyCurrentKeyboardInputSource が返した所有参照を一度だけ解放します。
        // An toàn: Giải phóng đúng một lần tham chiếu sở hữu do TISCopyCurrentKeyboardInputSource trả về.
        unsafe {
            CFRelease(source);
        }
        result
    }

    fn source_id(source: CfTypeRef) -> Option<String> {
        // 安全性: キー定数は Carbon が公開する有効な CFStringRef です。
        // An toàn: Hằng khóa là CFStringRef công khai hợp lệ của Carbon.
        let property_key = unsafe { kTISPropertyInputSourceID };
        // 安全性: source が生きている間だけプロパティ参照を取得します。
        // An toàn: Chỉ lấy tham chiếu thuộc tính khi source còn sống.
        let property = unsafe { TISGetInputSourceProperty(source, property_key) };
        let mut result = None;
        if !property.is_null() {
            let mut buffer = [0_u8; 256];
            // 安全性: 出力バッファはローカルで、サイズを正しく渡します。
            // An toàn: Bộ đệm đầu ra cục bộ và kích thước được truyền đúng.
            let ok = unsafe {
                CFStringGetCString(
                    property,
                    buffer.as_mut_ptr(),
                    buffer.len() as isize,
                    K_CF_STRING_ENCODING_UTF8,
                )
            };
            if ok != 0
                && let Some(end) = buffer.iter().position(|byte| *byte == 0)
            {
                result = std::str::from_utf8(&buffer[..end]).ok().map(str::to_string);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_id_matches_parent_or_mode_prefix_only() {
        assert!(is_ukeyrs_input_source_id(UKEYRS_INPUT_SOURCE_ID));
        assert!(is_ukeyrs_input_source_id(UKEYRS_INPUT_MODE_ID));
        assert!(is_ukeyrs_input_source_id(
            "com.vocweb.inputmethod.ukeyrs.other"
        ));
        assert!(!is_ukeyrs_input_source_id("com.vocweb.inputmethod.ukeyrs2"));
        assert!(!is_ukeyrs_input_source_id("com.apple.keylayout.US"));
    }

    const ABC: &str = "com.apple.keylayout.ABC";

    /// 呼び出しを記録し、実機のソースには触れない代役です。
    /// Bản giả ghi lại lời gọi và không chạm vào nguồn thật.
    struct Fake {
        current: Vec<Option<&'static str>>,
        mode: Option<SourceState>,
        enable: Result<(), i32>,
        select: Result<(), i32>,
        calls: Vec<String>,
    }

    impl Fake {
        fn new(current: &[&'static str]) -> Self {
            Self {
                current: current.iter().rev().map(|id| Some(*id)).collect(),
                mode: Some(SourceState {
                    enabled: false,
                    can_enable: true,
                    can_select: true,
                }),
                enable: Ok(()),
                select: Ok(()),
                calls: Vec::new(),
            }
        }
    }

    impl SourceApi for Fake {
        fn current(&mut self) -> Option<String> {
            self.current.pop().flatten().map(str::to_owned)
        }
        fn find(&mut self, id: &str) -> Option<SourceState> {
            (id == UKEYRS_INPUT_MODE_ID).then_some(self.mode).flatten()
        }
        fn enable(&mut self, id: &str) -> Result<(), i32> {
            self.calls.push(format!("enable {id}"));
            if let (Ok(()), Some(mode)) = (self.enable, &mut self.mode) {
                mode.enabled = true;
            }
            self.enable
        }
        fn select(&mut self, id: &str) -> Result<(), i32> {
            self.calls.push(format!("select {id}"));
            self.select
        }
    }

    #[test]
    fn activation_enables_then_selects_once_and_waits_for_the_service() {
        let mut api = Fake::new(&[ABC, ABC, ABC, UKEYRS_INPUT_MODE_ID]);
        assert_eq!(activate(&mut api), ActivationOutcome::Pending);
        assert_eq!(
            api.calls,
            [
                format!("enable {UKEYRS_INPUT_MODE_ID}"),
                format!("select {UKEYRS_INPUT_MODE_ID}")
            ]
        );
        let mut api = Fake::new(&[UKEYRS_INPUT_MODE_ID]);
        assert_eq!(activate(&mut api), ActivationOutcome::Pending);
        assert!(api.calls.is_empty());
    }

    #[test]
    fn activation_never_selects_over_a_newer_user_choice() {
        let other = "com.apple.inputmethod.Kotoeri";
        for (sources, calls) in [(&[ABC, other][..], 0), (&[ABC, ABC, other], 1)] {
            let mut api = Fake::new(sources);
            assert_eq!(activate(&mut api), ActivationOutcome::Cancelled);
            assert_eq!(api.calls.len(), calls);
            assert!(!api.calls.iter().any(|call| call.starts_with("select")));
        }
    }

    #[test]
    fn missing_refused_and_failing_sources_are_reported_without_retry() {
        let mut api = Fake::new(&[ABC]);
        api.mode = None;
        assert_eq!(activate(&mut api), ActivationOutcome::NeedsUser);
        assert!(api.calls.is_empty());

        let mut api = Fake::new(&[]);
        assert_eq!(activate(&mut api), ActivationOutcome::NeedsUser);

        let mut api = Fake::new(&[ABC, ABC, ABC, ABC]);
        assert_eq!(activate(&mut api), ActivationOutcome::NeedsUser);

        let mut api = Fake::new(&[ABC, ABC]);
        api.enable = Err(-1);
        assert!(matches!(activate(&mut api), ActivationOutcome::Failed(_)));
        assert_eq!(api.calls.len(), 1);

        let mut api = Fake::new(&[ABC, ABC, ABC]);
        api.select = Err(-2);
        assert!(matches!(activate(&mut api), ActivationOutcome::Failed(_)));
        assert_eq!(api.calls.len(), 2);
    }
}
