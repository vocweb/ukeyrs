//! 設定変更をブリッジへ伝える改訂番号付き IPC（ACK 必須）です。
//! Kênh IPC có bản sửa đổi truyền thay đổi cấu hình tới cầu nối (bắt buộc ACK).

use std::fmt;
use std::io;
#[cfg(unix)]
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::schema::{AppConfig, MAX_CONFIG_BYTES, SchemaError};

/// 1 つの IPC フレームで許す最大バイト数です。
/// Số byte tối đa cho phép trong một khung IPC.
pub const MAX_MESSAGE_BYTES: usize = MAX_CONFIG_BYTES + 1024;

/// クライアントが ACK を待つ既定時間です。
/// Thời gian mặc định client chờ ACK.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(3);

/// サーバーが要求を拒否した理由です。
/// Lý do máy chủ từ chối yêu cầu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectCode {
    /// 送られた改訂番号が適用済み以下です。
    /// Bản sửa đổi gửi tới không mới hơn bản đã áp dụng.
    StaleRevision,
    /// 設定の検証に失敗しました。
    /// Xác thực cấu hình thất bại.
    InvalidConfig,
    /// 未対応のスキーマバージョンです。
    /// Phiên bản lược đồ không được hỗ trợ.
    UnsupportedSchema,
    /// メッセージの JSON が不正です。
    /// JSON của thông điệp không hợp lệ.
    Malformed,
    /// メッセージが上限バイト数を超えています。
    /// Thông điệp vượt quá số byte tối đa.
    TooLarge,
}

impl RejectCode {
    /// C ABI 用の安定した整数コードを返します。
    /// Trả về mã số nguyên ổn định cho C ABI.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::StaleRevision => 1,
            Self::InvalidConfig => 2,
            Self::UnsupportedSchema => 3,
            Self::Malformed => 4,
            Self::TooLarge => 5,
        }
    }
}

/// 設定同期の待受エンドポイントです。
/// Điểm cuối lắng nghe đồng bộ cấu hình.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IpcEndpoint {
    raw: String,
}

impl IpcEndpoint {
    /// 生のエンドポイント文字列から作成します。
    /// Tạo từ chuỗi điểm cuối thô.
    pub fn new(raw: impl Into<String>) -> Result<Self, IpcError> {
        let raw = raw.into();
        if raw.is_empty() || raw.len() > 512 || raw.contains('\0') {
            return Err(IpcError::InvalidEndpoint(raw));
        }
        Ok(Self { raw })
    }

    /// Unix ドメインソケットのパスから作成します。
    /// Tạo từ đường dẫn Unix domain socket.
    #[must_use]
    pub fn unix_socket(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self {
            raw: path.to_string_lossy().into_owned(),
        }
    }

    /// Windows 名前付きパイプ名から作成します。
    /// Tạo từ tên named pipe của Windows.
    #[must_use]
    pub fn named_pipe(name: &str) -> Self {
        Self {
            raw: format!(r"\\.\pipe\{name}"),
        }
    }

    /// 生のエンドポイント文字列を返します。
    /// Trả về chuỗi điểm cuối thô.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }
}

/// IPC のエラーです。
/// Lỗi của IPC.
#[derive(Debug)]
pub enum IpcError {
    /// 入出力エラー。
    /// Lỗi vào/ra.
    Io(io::Error),
    /// 設定の検証に失敗しました。
    /// Xác thực cấu hình thất bại.
    InvalidConfig(SchemaError),
    /// メッセージが大きすぎます。
    /// Thông điệp quá lớn.
    TooLarge {
        /// 実際のバイト数。
        /// Số byte thực tế.
        bytes: usize,
        /// 上限バイト数。
        /// Số byte tối đa.
        max: usize,
    },
    /// メッセージ形式が不正です。
    /// Định dạng thông điệp không hợp lệ.
    Malformed(String),
    /// サーバーが要求を拒否しました。
    /// Máy chủ từ chối yêu cầu.
    Rejected(RejectCode),
    /// ACK が時間内に来ませんでした。
    /// ACK không đến kịp thời gian.
    Timeout,
    /// 既に別のサーバーが待ち受けています。
    /// Máy chủ khác đã lắng nghe sẵn.
    AlreadyRunning,
    /// エンドポイント文字列が不正です。
    /// Chuỗi điểm cuối không hợp lệ.
    InvalidEndpoint(String),
}

impl fmt::Display for IpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "IPC I/O error: {error}"),
            Self::InvalidConfig(error) => write!(f, "invalid config: {error}"),
            Self::TooLarge { bytes, max } => {
                write!(f, "IPC message too large: {bytes} bytes > {max}")
            }
            Self::Malformed(reason) => write!(f, "malformed IPC message: {reason}"),
            Self::Rejected(code) => write!(f, "IPC request rejected: {code:?}"),
            Self::Timeout => f.write_str("IPC acknowledgement timed out"),
            Self::AlreadyRunning => f.write_str("IPC endpoint is already in use"),
            Self::InvalidEndpoint(reason) => write!(f, "invalid IPC endpoint: {reason}"),
        }
    }
}

impl std::error::Error for IpcError {}

impl From<io::Error> for IpcError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<SchemaError> for IpcError {
    fn from(value: SchemaError) -> Self {
        Self::InvalidConfig(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum IpcRequest {
    Apply { config: AppConfig },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum IpcResponse {
    Ack { revision: u64 },
    Reject { code: RejectCode },
}

/// RAM 上の現在設定を保持し、より新しい改訂番号だけ適用します。
/// Giữ cấu hình hiện tại trong RAM và chỉ áp dụng bản sửa đổi mới hơn.
#[derive(Debug)]
pub struct ConfigChannel {
    current: Mutex<(ConfigVersion, AppConfig)>,
}

/// 適用済み設定の版です。復旧後は改訂番号が重複し得るため、数え直した回数も含めます。
/// Phiên bản cấu hình đã áp dụng. Sau khi phục hồi, số bản sửa đổi có thể trùng nên phải kèm số lần đếm lại.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConfigVersion {
    restarts: u64,
    revision: u64,
}

impl ConfigVersion {
    /// 読み込んだ直後の設定の版を作ります。
    /// Tạo phiên bản cho cấu hình vừa đọc lúc khởi động.
    #[must_use]
    pub const fn initial(config: &AppConfig) -> Self {
        Self {
            restarts: 0,
            revision: config.revision,
        }
    }

    /// 同じ系列の中で改訂番号だけを進めます。
    /// Chỉ đổi số bản sửa đổi trong cùng một lượt đếm.
    #[must_use]
    pub const fn at(self, revision: u64) -> Self {
        Self { revision, ..self }
    }
}

impl ConfigChannel {
    /// 初期設定でチャネル状態を作ります。
    /// Tạo trạng thái kênh với cấu hình ban đầu.
    #[must_use]
    pub fn new(initial: AppConfig) -> Self {
        Self {
            current: Mutex::new((ConfigVersion::initial(&initial), initial)),
        }
    }

    /// 現在の設定スナップショットを返します。
    /// Trả về ảnh chụp cấu hình hiện tại.
    #[must_use]
    pub fn snapshot(&self) -> AppConfig {
        match self.current.lock() {
            Ok(guard) => guard.1.clone(),
            Err(poisoned) => poisoned.into_inner().1.clone(),
        }
    }

    /// `seen` と版が異なる場合だけ、現在の設定を版と一緒に返します。
    /// Chỉ trả cấu hình hiện tại kèm phiên bản khi nó khác `seen`.
    #[must_use]
    pub fn changed_since(&self, seen: ConfigVersion) -> Option<(ConfigVersion, AppConfig)> {
        let guard = match self.current.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        (guard.0 != seen).then(|| guard.clone())
    }

    /// 現在の改訂番号を返します。
    /// Trả về bản sửa đổi hiện tại.
    #[must_use]
    pub fn revision(&self) -> u64 {
        match self.current.lock() {
            Ok(guard) => guard.1.revision,
            Err(poisoned) => poisoned.into_inner().1.revision,
        }
    }

    /// 破損復旧後の設定を改訂番号に関係なく適用します。
    /// Áp dụng cấu hình sau phục hồi tệp hỏng bất kể bản sửa đổi.
    pub fn apply_recovered(&self, incoming: &AppConfig) -> Result<u64, RejectCode> {
        incoming.validate().map_err(|error| match error {
            SchemaError::UnsupportedSchema { .. } => RejectCode::UnsupportedSchema,
            _ => RejectCode::InvalidConfig,
        })?;
        let encoded = serde_json::to_vec(incoming).map_err(|_| RejectCode::Malformed)?;
        if encoded.len() > MAX_CONFIG_BYTES {
            return Err(RejectCode::TooLarge);
        }
        let mut guard = match self.current.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if guard.1 != *incoming {
            let restarts = guard.0.restarts + 1;
            *guard = (
                ConfigVersion {
                    restarts,
                    revision: incoming.revision,
                },
                incoming.clone(),
            );
        }
        Ok(incoming.revision)
    }

    /// 検証済みの新しい設定を適用し、新しい改訂番号を返します。
    /// Áp dụng cấu hình mới đã xác thực và trả về bản sửa đổi mới.
    pub fn apply(&self, incoming: &AppConfig) -> Result<u64, RejectCode> {
        incoming.validate().map_err(|error| match error {
            SchemaError::UnsupportedSchema { .. } => RejectCode::UnsupportedSchema,
            _ => RejectCode::InvalidConfig,
        })?;
        let encoded = serde_json::to_vec(incoming).map_err(|_| RejectCode::Malformed)?;
        if encoded.len() > MAX_CONFIG_BYTES {
            return Err(RejectCode::TooLarge);
        }
        let mut guard = match self.current.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if incoming.revision <= guard.1.revision {
            return Err(RejectCode::StaleRevision);
        }
        *guard = (guard.0.at(incoming.revision), incoming.clone());
        Ok(incoming.revision)
    }
}

fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, IpcError> {
    if payload.len() > MAX_MESSAGE_BYTES {
        return Err(IpcError::TooLarge {
            bytes: payload.len(),
            max: MAX_MESSAGE_BYTES,
        });
    }
    let mut frame = Vec::with_capacity(payload.len() + 4);
    let length = u32::try_from(payload.len()).map_err(|_| IpcError::TooLarge {
        bytes: payload.len(),
        max: MAX_MESSAGE_BYTES,
    })?;
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}

#[cfg(unix)]
fn write_frame<W: Write>(writer: &mut W, payload: &[u8]) -> Result<(), IpcError> {
    let frame = encode_frame(payload)?;
    writer.write_all(&frame)?;
    writer.flush()?;
    Ok(())
}

#[cfg(unix)]
fn read_frame<R: Read>(reader: &mut R) -> Result<Vec<u8>, IpcError> {
    let mut length_bytes = [0_u8; 4];
    reader.read_exact(&mut length_bytes).map_err(IpcError::Io)?;
    let length = u32::from_be_bytes(length_bytes) as usize;
    if length == 0 {
        return Err(IpcError::Malformed("empty IPC frame".into()));
    }
    if length > MAX_MESSAGE_BYTES {
        return Err(IpcError::TooLarge {
            bytes: length,
            max: MAX_MESSAGE_BYTES,
        });
    }
    let mut payload = vec![0_u8; length];
    reader.read_exact(&mut payload).map_err(IpcError::Io)?;
    Ok(payload)
}

fn reject_response(code: RejectCode) -> Vec<u8> {
    serde_json::to_vec(&IpcResponse::Reject { code })
        .unwrap_or_else(|_| br#"{"type":"reject","code":"malformed"}"#.to_vec())
}

fn process_request(payload: &[u8], channel: &ConfigChannel) -> Vec<u8> {
    match serde_json::from_slice::<IpcRequest>(payload) {
        Ok(IpcRequest::Apply { config }) => match channel.apply(&config) {
            Ok(revision) => serde_json::to_vec(&IpcResponse::Ack { revision })
                .unwrap_or_else(|_| reject_response(RejectCode::Malformed)),
            Err(code) => reject_response(code),
        },
        Err(_) => reject_response(RejectCode::Malformed),
    }
}

/// 設定同期 IPC のサーバーです。
/// Máy chủ IPC đồng bộ cấu hình.
pub struct ConfigIpcServer {
    endpoint: IpcEndpoint,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    #[cfg(windows)]
    stop_event: std::os::windows::io::OwnedHandle,
    #[cfg(unix)]
    socket_path: Option<PathBuf>,
}

impl ConfigIpcServer {
    /// エンドポイントで待ち受けを開始します。
    /// Bắt đầu lắng nghe tại điểm cuối.
    pub fn start(endpoint: IpcEndpoint, channel: Arc<ConfigChannel>) -> Result<Self, IpcError> {
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(unix)]
        let (socket_path, join) = start_unix_server(&endpoint, channel, Arc::clone(&stop))?;
        #[cfg(windows)]
        let (stop_event, join) = start_windows_server(&endpoint, channel, Arc::clone(&stop))?;
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (endpoint, channel, stop);
            return Err(IpcError::InvalidEndpoint(
                "IPC not supported on this platform".into(),
            ));
        }
        Ok(Self {
            endpoint,
            stop,
            join: Some(join),
            #[cfg(windows)]
            stop_event,
            #[cfg(unix)]
            socket_path,
        })
    }

    /// 待受エンドポイントを返します。
    /// Trả về điểm cuối đang lắng nghe.
    #[must_use]
    pub fn endpoint(&self) -> &IpcEndpoint {
        &self.endpoint
    }

    /// 待受を停止し、スレッド終了を待ちます。
    /// Dừng lắng nghe và chờ luồng kết thúc.
    pub fn shutdown(mut self) {
        self.stop_threads();
    }

    fn stop_threads(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::System::Threading::SetEvent;

            // ワーカー自身が保留中の I/O を解除し、停止側は同期 I/O のキャンセルを呼ばない。
            // Worker tự hủy I/O đang chờ, phía dừng không gọi hàm hủy I/O đồng bộ theo luồng.
            // 安全性: 所有イベントはワーカーを join するまで有効。
            // An toàn: Sự kiện sở hữu còn hợp lệ đến khi join worker hoàn tất.
            unsafe { SetEvent(self.stop_event.as_raw_handle()) };
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        #[cfg(unix)]
        if let Some(path) = self.socket_path.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Drop for ConfigIpcServer {
    fn drop(&mut self) {
        if self.join.is_some() {
            self.stop_threads();
        }
    }
}

#[cfg(unix)]
fn start_unix_server(
    endpoint: &IpcEndpoint,
    channel: Arc<ConfigChannel>,
    stop: Arc<AtomicBool>,
) -> Result<(Option<PathBuf>, JoinHandle<()>), IpcError> {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::os::unix::net::{UnixListener, UnixStream};

    let path = PathBuf::from(endpoint.as_str());
    if path.exists() {
        if UnixStream::connect(&path).is_ok() {
            return Err(IpcError::AlreadyRunning);
        }
        let _ = fs::remove_file(&path);
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
        crate::fs_security::restrict_dir(parent)?;
    }
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    let join = thread::Builder::new()
        .name("ukeyrs-config-ipc".into())
        .spawn(move || unix_accept_loop(listener, channel, stop))
        .map_err(IpcError::Io)?;
    Ok((Some(path), join))
}

#[cfg(unix)]
fn handle_unix_connection(mut stream: std::os::unix::net::UnixStream, channel: &ConfigChannel) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let payload = match read_frame(&mut stream) {
        Ok(payload) => payload,
        Err(IpcError::TooLarge { .. }) => {
            let response = reject_response(RejectCode::TooLarge);
            let _ = write_frame(&mut stream, &response);
            return;
        }
        Err(IpcError::Malformed(_)) => {
            let response = reject_response(RejectCode::Malformed);
            let _ = write_frame(&mut stream, &response);
            return;
        }
        Err(_) => return,
    };
    let response = process_request(&payload, channel);
    let _ = write_frame(&mut stream, &response);
}

#[cfg(unix)]
fn unix_accept_loop(
    listener: std::os::unix::net::UnixListener,
    channel: Arc<ConfigChannel>,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => handle_unix_connection(stream, &channel),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// 設定同期クライアントです。
/// Client đồng bộ cấu hình.
pub struct ConfigIpcClient;

impl ConfigIpcClient {
    /// 新しい設定を通知し、サーバーの ACK を待ちます。
    /// Thông báo cấu hình mới và chờ ACK từ máy chủ.
    pub fn notify(
        endpoint: &IpcEndpoint,
        config: &AppConfig,
        timeout: Duration,
    ) -> Result<u64, IpcError> {
        config.validate()?;
        let request = IpcRequest::Apply {
            config: config.clone(),
        };
        let payload =
            serde_json::to_vec(&request).map_err(|error| IpcError::Malformed(error.to_string()))?;
        if payload.len() > MAX_MESSAGE_BYTES {
            return Err(IpcError::TooLarge {
                bytes: payload.len(),
                max: MAX_MESSAGE_BYTES,
            });
        }
        #[cfg(unix)]
        {
            notify_unix(endpoint, &payload, config.revision, timeout)
        }
        #[cfg(windows)]
        {
            notify_windows(endpoint, &payload, config.revision, timeout)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (endpoint, payload, timeout);
            Err(IpcError::InvalidEndpoint(
                "IPC not supported on this platform".into(),
            ))
        }
    }
}

fn parse_response(payload: &[u8], expected_revision: u64) -> Result<u64, IpcError> {
    match serde_json::from_slice::<IpcResponse>(payload) {
        Ok(IpcResponse::Ack { revision }) => {
            if revision == expected_revision {
                Ok(revision)
            } else {
                Err(IpcError::Malformed(format!(
                    "ack revision {revision} does not match sent revision {expected_revision}"
                )))
            }
        }
        Ok(IpcResponse::Reject { code }) => Err(IpcError::Rejected(code)),
        Err(error) => Err(IpcError::Malformed(error.to_string())),
    }
}

#[cfg(unix)]
fn notify_unix(
    endpoint: &IpcEndpoint,
    request_payload: &[u8],
    expected_revision: u64,
    timeout: Duration,
) -> Result<u64, IpcError> {
    use std::os::unix::net::UnixStream;

    let deadline = Instant::now() + timeout;
    let mut stream = loop {
        match UnixStream::connect(endpoint.as_str()) {
            Ok(stream) => break stream,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound
                        | io::ErrorKind::ConnectionRefused
                        | io::ErrorKind::WouldBlock
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err(IpcError::Timeout);
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => return Err(IpcError::Io(error)),
        }
    };
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .unwrap_or(Duration::from_millis(1));
    stream.set_read_timeout(Some(remaining.max(Duration::from_millis(1))))?;
    stream.set_write_timeout(Some(remaining.max(Duration::from_millis(1))))?;
    write_frame(&mut stream, request_payload)?;
    let response = read_frame(&mut stream).map_err(|error| match error {
        IpcError::Io(io_error) if io_error.kind() == io::ErrorKind::WouldBlock => IpcError::Timeout,
        other => other,
    })?;
    parse_response(&response, expected_revision)
}

#[cfg(windows)]
mod windows_ipc {
    use std::ffi::OsStr;
    use std::io;
    use std::os::windows::ffi::OsStrExt as _;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_IO_PENDING, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, GENERIC_READ,
        GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED,
        OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
        WaitNamedPipeW,
    };
    use windows_sys::Win32::System::Threading::{
        CreateEventW, INFINITE, ResetEvent, WaitForMultipleObjects,
    };

    use super::{
        ConfigChannel, IpcEndpoint, IpcError, MAX_MESSAGE_BYTES, RejectCode, encode_frame,
        parse_response, process_request, reject_response,
    };

    fn wide(text: &str) -> Vec<u16> {
        OsStr::new(text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub(super) fn create_event() -> io::Result<OwnedHandle> {
        // 安全性: 名前なし・非継承イベントを作り、このプロセス内だけで所有する。
        // An toàn: Tạo sự kiện không tên, không kế thừa và chỉ sở hữu trong tiến trình này.
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        // 安全性: 作成に成功したハンドルの唯一の所有権を受け取る。
        // An toàn: Nhận quyền sở hữu duy nhất của handle vừa tạo thành công.
        Ok(unsafe { OwnedHandle::from_raw_handle(event) })
    }

    pub(super) struct ServerIo {
        completed: OwnedHandle,
        stop: usize,
    }

    impl ServerIo {
        pub(super) fn new(stop: &OwnedHandle) -> io::Result<Self> {
            Ok(Self {
                completed: create_event()?,
                // 停止イベントの所有元は join 後まで保持するため、ワーカーには借用だけ渡す。
                // Phía sở hữu giữ sự kiện dừng đến sau join nên chỉ truyền handle mượn cho worker.
                stop: stop.as_raw_handle() as usize,
            })
        }

        fn perform(
            &self,
            pipe: HANDLE,
            begin: impl FnOnce(*mut OVERLAPPED) -> i32,
        ) -> io::Result<u32> {
            let event = self.completed.as_raw_handle();
            // 安全性: 完了イベントはワーカーだけが再利用し、前回の I/O は終了済み。
            // An toàn: Chỉ worker dùng lại sự kiện hoàn tất sau khi I/O trước đã kết thúc.
            if unsafe { ResetEvent(event) } == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut overlapped = OVERLAPPED {
                hEvent: event,
                ..OVERLAPPED::default()
            };
            if begin(&mut overlapped) == 0 {
                // 安全性: 直前の Windows API のエラーを同じスレッドで取得する。
                // An toàn: Đọc mã lỗi của Windows API vừa gọi trên cùng luồng.
                let error = unsafe { GetLastError() };
                if error == ERROR_PIPE_CONNECTED {
                    return Ok(0);
                }
                if error != ERROR_IO_PENDING {
                    return Err(io::Error::from_raw_os_error(error as i32));
                }
                let events = [self.stop as HANDLE, event];
                // 安全性: 両イベントと配列は待機中も有効で、停止を先に判定する。
                // An toàn: Hai sự kiện và mảng còn hợp lệ trong lúc chờ; ưu tiên sự kiện dừng.
                let wait = unsafe { WaitForMultipleObjects(2, events.as_ptr(), 0, INFINITE) };
                if wait != WAIT_OBJECT_0 + 1 {
                    let error = if wait == WAIT_OBJECT_0 {
                        io::Error::new(io::ErrorKind::Interrupted, "configuration IPC stopped")
                    } else {
                        io::Error::last_os_error()
                    };
                    let mut transferred = 0;
                    // OVERLAPPED とバッファを解放する前に、指定 I/O のキャンセル完了を待つ。
                    // Chờ hủy xong đúng I/O trước khi giải phóng OVERLAPPED và bộ đệm.
                    // 安全性: 保留中の操作が参照するローカル領域は、この待機終了まで生存する。
                    // An toàn: Vùng nhớ cục bộ mà thao tác đang chờ tham chiếu còn sống đến hết lần đợi này.
                    unsafe {
                        CancelIoEx(pipe, &overlapped);
                        GetOverlappedResult(pipe, &overlapped, &mut transferred, 1);
                    }
                    return Err(error);
                }
            }
            let mut transferred = 0;
            // 安全性: 即時完了または完了イベントを確認済みで、出力先はローカル変数。
            // An toàn: Đã xác nhận hoàn tất ngay hoặc qua sự kiện; đầu ra là biến cục bộ.
            if unsafe { GetOverlappedResult(pipe, &overlapped, &mut transferred, 0) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(transferred)
        }

        fn connect(&self, pipe: HANDLE) -> io::Result<()> {
            self.perform(pipe, |overlapped| {
                // 安全性: 所有パイプと OVERLAPPED は完了またはキャンセルまで有効。
                // An toàn: Pipe sở hữu và OVERLAPPED còn hợp lệ đến khi hoàn tất hoặc hủy.
                unsafe { ConnectNamedPipe(pipe, overlapped) }
            })
            .map(|_| ())
        }

        fn read_exact(&self, pipe: HANDLE, mut buffer: &mut [u8]) -> io::Result<()> {
            while !buffer.is_empty() {
                let read = self.perform(pipe, |overlapped| {
                    // 安全性: 書き込み先は perform が I/O 完了を待つ間、有効なまま。
                    // An toàn: Đích ghi còn hợp lệ trong khi perform chờ I/O hoàn tất.
                    unsafe {
                        ReadFile(
                            pipe,
                            buffer.as_mut_ptr(),
                            buffer.len() as u32,
                            std::ptr::null_mut(),
                            overlapped,
                        )
                    }
                })?;
                if read == 0 {
                    return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
                }
                buffer = &mut buffer[read as usize..];
            }
            Ok(())
        }

        fn write_all(&self, pipe: HANDLE, mut buffer: &[u8]) -> io::Result<()> {
            while !buffer.is_empty() {
                let written = self.perform(pipe, |overlapped| {
                    // 安全性: 読み取り元は perform が I/O 完了を待つ間、有効なまま。
                    // An toàn: Nguồn đọc còn hợp lệ trong khi perform chờ I/O hoàn tất.
                    unsafe {
                        WriteFile(
                            pipe,
                            buffer.as_ptr(),
                            buffer.len() as u32,
                            std::ptr::null_mut(),
                            overlapped,
                        )
                    }
                })?;
                if written == 0 {
                    return Err(io::Error::from(io::ErrorKind::WriteZero));
                }
                buffer = &buffer[written as usize..];
            }
            Ok(())
        }
    }

    pub(super) fn create_pipe_instance(name: &str, first: bool) -> io::Result<OwnedHandle> {
        let name_w = wide(name);
        let sddl = wide("D:P(A;;FA;;;OW)");
        let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // 安全性: SDDL 文字列と出力ポインタはローカルで有効です。
        // An toàn: Chuỗi SDDL và con trỏ đầu ra hợp lệ cục bộ.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let mut open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
        if first {
            open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
        }
        // 安全性: 名前・属性・記述子は呼び出しの間だけ有効です。
        // An toàn: Tên, thuộc tính và descriptor chỉ cần hợp lệ trong lời gọi.
        let handle = unsafe {
            CreateNamedPipeW(
                name_w.as_ptr(),
                open_mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                64 * 1024,
                64 * 1024,
                0,
                &attributes,
            )
        };
        let error = std::io::Error::last_os_error();
        // 安全性: descriptor は上で割り当てたものをここで一度だけ解放します。
        // An toàn: descriptor được cấp phát ở trên được giải phóng một lần tại đây.
        let _ = unsafe { LocalFree(descriptor) };
        if handle == INVALID_HANDLE_VALUE {
            Err(error)
        } else {
            // 安全性: 新規ハンドルはこの所有値だけが一度閉じる。
            // An toàn: Chỉ giá trị sở hữu này đóng handle mới đúng một lần.
            Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
        }
    }

    fn read_exact_handle(handle: HANDLE, mut buffer: &mut [u8]) -> std::io::Result<()> {
        while !buffer.is_empty() {
            let mut read = 0_u32;
            // 安全性: 有効なパイプハンドルと書き込み可能なローカルバッファを渡します。
            // An toàn: Truyền handle pipe hợp lệ và bộ đệm cục bộ có thể ghi.
            let ok = unsafe {
                ReadFile(
                    handle,
                    buffer.as_mut_ptr(),
                    buffer.len() as u32,
                    &mut read,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(std::io::Error::last_os_error());
            }
            if read == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "named pipe closed",
                ));
            }
            buffer = &mut buffer[read as usize..];
        }
        Ok(())
    }

    fn write_all_handle(handle: HANDLE, buffer: &[u8]) -> std::io::Result<()> {
        let mut written_total = 0_usize;
        while written_total < buffer.len() {
            let mut written = 0_u32;
            // 安全性: 有効なパイプハンドルと有効な読み取り可能バッファを渡します。
            // An toàn: Truyền handle pipe hợp lệ và bộ đệm đọc hợp lệ.
            let ok = unsafe {
                WriteFile(
                    handle,
                    buffer[written_total..].as_ptr(),
                    (buffer.len() - written_total) as u32,
                    &mut written,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(std::io::Error::last_os_error());
            }
            if written == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::WriteZero,
                    "named pipe write returned zero",
                ));
            }
            written_total += written as usize;
        }
        Ok(())
    }

    fn close_handle(handle: HANDLE) {
        // 安全性: 有効なハンドルをここで一度だけ閉じます。
        // An toàn: Đóng handle hợp lệ một lần tại đây.
        let _ = unsafe { CloseHandle(handle) };
    }

    pub(super) fn server_loop(
        endpoint: IpcEndpoint,
        channel: std::sync::Arc<ConfigChannel>,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        first_pipe: OwnedHandle,
        io: ServerIo,
    ) {
        let mut pending_first = Some(first_pipe);
        while !stop.load(std::sync::atomic::Ordering::SeqCst) {
            let pipe = match pending_first.take() {
                Some(pipe) => pipe,
                None => match create_pipe_instance(endpoint.as_str(), false) {
                    Ok(pipe) => pipe,
                    Err(_) => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                        continue;
                    }
                },
            };
            let handle = pipe.as_raw_handle();
            if io.connect(handle).is_err() {
                continue;
            }
            let request = read_request(handle, &io);
            if stop.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            let response = match request {
                Ok(payload) => process_request(&payload, &channel),
                Err(reject) => reject_response(reject),
            };
            if let Ok(frame) = encode_frame(&response)
                && io.write_all(handle, &frame).is_ok()
            {
                // 応答を読んだクライアントの切断を待ち、停止イベントでも確実に解除する。
                // Chờ client đóng sau khi đọc phản hồi; sự kiện dừng cũng giải phóng lần chờ này.
                let mut remaining = [0_u8; 1];
                let _ = io.read_exact(handle, &mut remaining);
            }
            // 安全性: 保留中の操作は完了済みで、所有パイプだけを切断する。
            // An toàn: Thao tác đang chờ đã kết thúc; chỉ ngắt pipe đang sở hữu.
            unsafe { DisconnectNamedPipe(handle) };
        }
    }

    fn read_request(pipe: HANDLE, io: &ServerIo) -> Result<Vec<u8>, RejectCode> {
        let mut length_bytes = [0_u8; 4];
        io.read_exact(pipe, &mut length_bytes)
            .map_err(|_| RejectCode::Malformed)?;
        let length = u32::from_be_bytes(length_bytes) as usize;
        if length == 0 {
            return Err(RejectCode::Malformed);
        }
        if length > MAX_MESSAGE_BYTES {
            return Err(RejectCode::TooLarge);
        }
        let mut payload = vec![0_u8; length];
        io.read_exact(pipe, &mut payload)
            .map_err(|_| RejectCode::Malformed)?;
        Ok(payload)
    }

    pub(super) fn notify(
        endpoint: &IpcEndpoint,
        request_payload: &[u8],
        expected_revision: u64,
        timeout: std::time::Duration,
    ) -> Result<u64, IpcError> {
        let deadline = std::time::Instant::now() + timeout;
        let name_w = wide(endpoint.as_str());
        let handle = loop {
            // 安全性: 名前は NUL 終端済みで、同期モードの読み書きハンドルを要求します。
            // An toàn: Tên đã kết thúc NUL và yêu cầu handle đọc/ghi đồng bộ.
            let handle = unsafe {
                CreateFileW(
                    name_w.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    std::ptr::null_mut(),
                )
            };
            if handle != INVALID_HANDLE_VALUE {
                break handle;
            }
            // 安全性: GetLastError は追加ポインタを取りません。
            // An toàn: GetLastError không nhận thêm con trỏ nào.
            let error = unsafe { GetLastError() };
            if std::time::Instant::now() >= deadline {
                return Err(IpcError::Timeout);
            }
            if error == ERROR_PIPE_BUSY {
                let remaining = deadline
                    .saturating_duration_since(std::time::Instant::now())
                    .as_millis()
                    .min(u128::from(u32::MAX)) as u32;
                // 安全性: NUL 終端済みのパイプ名を渡します。
                // An toàn: Truyền tên pipe đã kết thúc NUL.
                unsafe {
                    WaitNamedPipeW(name_w.as_ptr(), remaining.max(1));
                }
            } else {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        let result = (|| -> Result<Vec<u8>, IpcError> {
            let frame = encode_frame(request_payload)?;
            write_all_handle(handle, &frame).map_err(IpcError::Io)?;
            let mut length_bytes = [0_u8; 4];
            read_exact_handle(handle, &mut length_bytes).map_err(IpcError::Io)?;
            let length = u32::from_be_bytes(length_bytes) as usize;
            if length == 0 || length > MAX_MESSAGE_BYTES {
                return Err(IpcError::Malformed("invalid response frame".into()));
            }
            let mut payload = vec![0_u8; length];
            read_exact_handle(handle, &mut payload).map_err(IpcError::Io)?;
            Ok(payload)
        })();
        close_handle(handle);
        let response = result?;
        parse_response(&response, expected_revision)
    }
}

#[cfg(windows)]
fn start_windows_server(
    endpoint: &IpcEndpoint,
    channel: Arc<ConfigChannel>,
    stop: Arc<AtomicBool>,
) -> Result<(std::os::windows::io::OwnedHandle, JoinHandle<()>), IpcError> {
    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_PIPE_BUSY};

    let first_handle = match windows_ipc::create_pipe_instance(endpoint.as_str(), true) {
        Ok(handle) => handle,
        Err(error)
            if error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32)
                || error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) =>
        {
            return Err(IpcError::AlreadyRunning);
        }
        Err(error) => return Err(IpcError::Io(error)),
    };
    let stop_event = windows_ipc::create_event()?;
    let io = windows_ipc::ServerIo::new(&stop_event)?;
    let endpoint = endpoint.clone();
    let thread = thread::Builder::new()
        .name("ukeyrs-config-ipc".into())
        .spawn(move || {
            windows_ipc::server_loop(endpoint, channel, stop, first_handle, io);
        })
        .map_err(IpcError::Io)?;
    Ok((stop_event, thread))
}

#[cfg(windows)]
fn notify_windows(
    endpoint: &IpcEndpoint,
    request_payload: &[u8],
    expected_revision: u64,
    timeout: Duration,
) -> Result<u64, IpcError> {
    windows_ipc::notify(endpoint, request_payload, expected_revision, timeout)
}
