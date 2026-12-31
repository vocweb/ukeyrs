//! IPC 通知・ACK・競合・多プロセス同期のテストです。
//! Kiểm thử thông báo IPC, ACK, tranh chấp và đồng bộ đa tiến trình.

#[cfg(unix)]
use std::io::{Read, Write};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[cfg(unix)]
use ukeyrs_config::MAX_MESSAGE_BYTES;
use ukeyrs_config::{
    AppConfig, ConfigChannel, ConfigIpcClient, ConfigIpcServer, ConfigPaths, ConfigStore,
    IpcEndpoint, IpcError, MacroEntry, RejectCode, ToneStyle, TypingMethod,
};

fn endpoint_for(dir: &std::path::Path) -> IpcEndpoint {
    ConfigPaths::from_dir(dir.join("profile")).ipc_endpoint()
}

fn changed_config(revision: u64) -> AppConfig {
    AppConfig {
        revision,
        mode: ukeyrs_config::InputMode::Direct,
        typing_method: TypingMethod::Vni,
        tone_style: ToneStyle::Classic,
        onboarding_completed: true,
        ..AppConfig::default()
    }
}

#[cfg(windows)]
#[test]
fn shutdown_does_not_wait_for_an_incomplete_pipe_frame() {
    use std::io::Write;

    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), channel).unwrap();
    let mut client = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(endpoint.as_str())
        .unwrap();
    client.write_all(&[0, 0]).unwrap();
    // サーバーがヘッダーの前半を読み終えるまで待つ。
    // Chờ máy chủ đọc nửa đầu tiêu đề trước khi yêu cầu dừng.
    client.sync_all().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = thread::spawn(move || {
        server.shutdown();
        let _ = tx.send(());
    });
    let result = rx.recv_timeout(Duration::from_secs(2));
    drop(client);
    worker.join().unwrap();
    result.expect("shutdown blocked on partial frame");
}

#[cfg(windows)]
#[test]
fn shutdown_does_not_wait_for_an_unread_pipe_response() {
    use std::io::Write;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Pipes::PeekNamedPipe;

    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), channel.clone()).unwrap();
    let mut client = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(endpoint.as_str())
        .unwrap();
    let payload = serde_json::to_vec(&serde_json::json!({
        "type": "apply",
        "config": changed_config(1),
    }))
    .unwrap();
    client
        .write_all(&(payload.len() as u32).to_be_bytes())
        .unwrap();
    client.write_all(&payload).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let mut available = 0;
        // 未読応答が存在するまで待ち、flush が待機する状態を確実に通す。
        // Chờ có phản hồi chưa đọc để chắc chắn kiểm tra trạng thái flush phải chờ.
        // 安全性: 開いたクライアントとローカルの出力変数だけを渡し、データは読まない。
        // An toàn: Chỉ truyền client đang mở và biến đầu ra cục bộ, không đọc dữ liệu.
        let ok = unsafe {
            PeekNamedPipe(
                client.as_raw_handle(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut available,
                std::ptr::null_mut(),
            )
        };
        assert_ne!(ok, 0, "{}", std::io::Error::last_os_error());
        if available != 0 {
            break;
        }
        assert!(Instant::now() < deadline, "server did not queue a response");
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(channel.revision(), 1);
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = thread::spawn(move || {
        server.shutdown();
        let _ = tx.send(());
    });
    let result = rx.recv_timeout(Duration::from_secs(2));
    drop(client);
    worker.join().unwrap();
    result.expect("shutdown blocked on unread response");
}

#[test]
fn notify_receives_ack_after_applying_newer_revision() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), Arc::clone(&channel)).unwrap();

    let first = changed_config(1);
    let ack = ConfigIpcClient::notify(&endpoint, &first, Duration::from_secs(2)).unwrap();
    assert_eq!(ack, 1);
    assert_eq!(channel.revision(), 1);
    assert_eq!(channel.snapshot(), first);

    let mut stale = changed_config(1);
    stale.onboarding_completed = false;
    let error = ConfigIpcClient::notify(&endpoint, &stale, Duration::from_secs(2))
        .expect_err("same revision must be rejected");
    assert!(matches!(
        error,
        IpcError::Rejected(RejectCode::StaleRevision)
    ));
    assert_eq!(channel.snapshot(), first);

    let mut older = changed_config(0);
    older.onboarding_completed = false;
    assert!(matches!(
        ConfigIpcClient::notify(&endpoint, &older, Duration::from_secs(2)),
        Err(IpcError::Rejected(RejectCode::StaleRevision))
    ));
    assert_eq!(channel.snapshot(), first);

    let second = AppConfig {
        revision: 2,
        ui_language: ukeyrs_config::Language::En,
        ..AppConfig::default()
    };
    assert_eq!(
        ConfigIpcClient::notify(&endpoint, &second, Duration::from_secs(2)).unwrap(),
        2
    );
    assert_eq!(channel.snapshot(), second);
    server.shutdown();
}

#[test]
fn second_server_on_same_endpoint_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), Arc::clone(&channel)).unwrap();
    let error = ConfigIpcServer::start(endpoint, Arc::clone(&channel))
        .err()
        .expect("second server must fail");
    assert!(matches!(error, IpcError::AlreadyRunning));
    drop(server);
}

#[test]
fn concurrent_clients_serialize_and_newest_revision_wins() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), Arc::clone(&channel)).unwrap();

    let mut handles = Vec::new();
    for revision in 1..=8_u64 {
        let endpoint = endpoint.clone();
        handles.push(thread::spawn(move || {
            let config = AppConfig {
                revision,
                macros: ukeyrs_config::MacroConfig {
                    enabled: true,
                    entries: vec![MacroEntry {
                        abbreviation: format!("r{revision}"),
                        replacement: "x".into(),
                    }],
                },
                ..AppConfig::default()
            };
            (
                revision,
                ConfigIpcClient::notify(&endpoint, &config, Duration::from_secs(5)),
            )
        }));
    }
    let mut outcomes = Vec::new();
    for handle in handles {
        outcomes.push(handle.join().expect("client thread"));
    }
    for (revision, result) in &outcomes {
        match result {
            Ok(acked) => assert_eq!(acked, revision),
            Err(IpcError::Rejected(RejectCode::StaleRevision)) => {}
            Err(other) => panic!("unexpected concurrent outcome: {other:?}"),
        }
    }
    assert!(
        outcomes
            .iter()
            .any(|(revision, result)| *revision == 8 && matches!(result, Ok(8)))
    );
    assert_eq!(channel.revision(), 8);
    let snapshot = channel.snapshot();
    assert_eq!(snapshot.macros.entries[0].abbreviation, "r8");
    server.shutdown();
}

#[test]
fn client_rejects_invalid_config_before_sending() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), Arc::clone(&channel)).unwrap();

    let mut invalid = changed_config(1);
    invalid.macros.entries.push(MacroEntry {
        abbreviation: String::new(),
        replacement: "x".into(),
    });
    let error = ConfigIpcClient::notify(&endpoint, &invalid, Duration::from_secs(1))
        .expect_err("invalid config must not be sent");
    assert!(matches!(error, IpcError::InvalidConfig(_)));
    assert_eq!(channel.revision(), 0);
    server.shutdown();
}

#[test]
fn notify_times_out_when_no_server_is_listening() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let started = Instant::now();
    let error = ConfigIpcClient::notify(&endpoint, &changed_config(1), Duration::from_millis(150))
        .expect_err("no server must time out");
    assert!(matches!(error, IpcError::Timeout));
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[cfg(unix)]
fn raw_request(
    endpoint: &IpcEndpoint,
    payload: &[u8],
    declared_length: Option<u32>,
) -> serde_json::Value {
    use std::os::unix::net::UnixStream;

    let mut stream = UnixStream::connect(endpoint.as_str()).expect("connect raw");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let length = declared_length.unwrap_or(payload.len() as u32);
    stream.write_all(&length.to_be_bytes()).unwrap();
    if declared_length.is_none() {
        stream.write_all(payload).unwrap();
    }
    stream.flush().unwrap();
    let mut length_bytes = [0_u8; 4];
    stream.read_exact(&mut length_bytes).unwrap();
    let response_length = u32::from_be_bytes(length_bytes) as usize;
    let mut response = vec![0_u8; response_length];
    stream.read_exact(&mut response).unwrap();
    serde_json::from_slice(&response).expect("json response")
}

#[cfg(unix)]
#[test]
fn server_rejects_malformed_unsupported_and_oversized_frames_before_apply() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = endpoint_for(dir.path());
    let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
    let server = ConfigIpcServer::start(endpoint.clone(), Arc::clone(&channel)).unwrap();

    let malformed = raw_request(&endpoint, b"{not json", None);
    assert_eq!(malformed["type"], "reject");
    assert_eq!(malformed["code"], "malformed");

    let unsupported = raw_request(
        &endpoint,
        br#"{"type":"apply","config":{"schema_version":99}}"#,
        None,
    );
    assert_eq!(unsupported["code"], "unsupported_schema");

    let invalid = raw_request(
        &endpoint,
        br#"{"type":"apply","config":{"schema_version":1,"revision":1,"shortcut":{"enabled":true,"combo":"v"}}}"#,
        None,
    );
    assert_eq!(invalid["code"], "malformed");

    let oversized = raw_request(&endpoint, b"", Some((MAX_MESSAGE_BYTES + 1) as u32));
    assert_eq!(oversized["code"], "too_large");

    assert_eq!(channel.revision(), 0);
    assert_eq!(channel.snapshot(), AppConfig::default());

    let valid = changed_config(1);
    assert_eq!(
        ConfigIpcClient::notify(&endpoint, &valid, Duration::from_secs(2)).unwrap(),
        1
    );
    assert_eq!(channel.snapshot(), valid);
    drop(server);
}

const MULTI_PROCESS_ENV: &str = "UKEYRS_IPC_MULTI_PROCESS_CHILD";
const MULTI_PROCESS_DIR: &str = "UKEYRS_IPC_MULTI_PROCESS_DIR";
const MULTI_PROCESS_REVISION: &str = "UKEYRS_IPC_MULTI_PROCESS_REVISION";

#[test]
fn multi_process_config_update_applies_before_next_key() {
    if std::env::var(MULTI_PROCESS_ENV).as_deref() == Ok("serve") {
        let dir = std::env::var(MULTI_PROCESS_DIR).expect("child dir");
        let expected_revision: u64 = std::env::var(MULTI_PROCESS_REVISION)
            .expect("child revision")
            .parse()
            .expect("numeric revision");
        let endpoint = ConfigPaths::from_dir(dir).ipc_endpoint();
        let channel = Arc::new(ConfigChannel::new(AppConfig::default()));
        let server = ConfigIpcServer::start(endpoint, Arc::clone(&channel)).expect("child server");
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if channel.revision() == expected_revision {
                let snapshot = channel.snapshot();
                assert_eq!(snapshot.mode, ukeyrs_config::InputMode::Direct);
                assert_eq!(snapshot.typing_method, TypingMethod::Vni);
                assert!(snapshot.onboarding_completed);
                server.shutdown();
                return;
            }
            if Instant::now() >= deadline {
                panic!("child bridge did not receive the config update");
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let profile_dir = dir.path().join("profile");
    let store = ConfigStore::new(ConfigPaths::from_dir(profile_dir.clone()));
    let updated = store
        .update(0, |config| {
            config.mode = ukeyrs_config::InputMode::Direct;
            config.typing_method = TypingMethod::Vni;
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    assert_eq!(updated.revision, 1);

    let exe = std::env::current_exe().expect("test binary path");
    let child = std::process::Command::new(exe)
        .args([
            "--exact",
            "multi_process_config_update_applies_before_next_key",
            "--nocapture",
        ])
        .env(MULTI_PROCESS_ENV, "serve")
        .env(MULTI_PROCESS_DIR, &profile_dir)
        .env(MULTI_PROCESS_REVISION, updated.revision.to_string())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn child bridge");

    let endpoint = ConfigPaths::from_dir(profile_dir).ipc_endpoint();
    let ack = match ConfigIpcClient::notify(&endpoint, &updated, Duration::from_secs(10)) {
        Ok(ack) => ack,
        Err(error) => {
            let output = child.wait_with_output().expect("child output");
            panic!(
                "notify failed: {error:?}; child status {:?}; stderr: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    };
    assert_eq!(ack, updated.revision);
    let output = child.wait_with_output().expect("wait child");
    assert!(
        output.status.success(),
        "child bridge failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
