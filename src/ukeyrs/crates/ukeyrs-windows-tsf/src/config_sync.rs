use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use ukeyrs_config::{
    AppConfig, Charset, ConfigChannel, ConfigIpcServer, ConfigPaths, ConfigStore, ConfigVersion,
    ConfigWatch, InputMode, IpcError, KeyCombo, RevisionGate, TypingMethod,
};
use unikey_ffi::UnikeyConfig;

fn shortcut(combo: &KeyCombo) -> (u32, u32) {
    if combo.reserved_on_windows() {
        return (0, 0);
    }
    let m = combo.modifiers();
    let modifiers = u32::from(m.alt) | (u32::from(m.ctrl) << 1) | (u32::from(m.shift) << 2);
    let key = match combo.key() {
        "space" => 32,
        "tab" => 9,
        "enter" => 13,
        "escape" => 27,
        "backspace" => 8,
        "delete" => 46,
        "insert" => 45,
        "home" => 36,
        "end" => 35,
        "pageup" => 33,
        "pagedown" => 34,
        "left" => 37,
        "right" => 39,
        "up" => 38,
        "down" => 40,
        "minus" => 189,
        "equal" => 187,
        "comma" => 188,
        "period" => 190,
        "slash" => 191,
        "semicolon" => 186,
        "quote" => 222,
        "bracketleft" => 219,
        "bracketright" => 221,
        "backslash" => 220,
        "backquote" => 192,
        key if key.len() == 1 => u32::from(key.as_bytes()[0].to_ascii_uppercase()),
        key => match key.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
            Some(n @ 1..=12) => 111 + n,
            _ => return (0, 0),
        },
    };
    (modifiers, key)
}

#[derive(Clone, Copy)]
struct Snapshot {
    revision: u64,
    config: UnikeyConfig,
    shortcut: (u32, u32),
}
impl Snapshot {
    // TSF 側は記号キーを区切り文字として確定し、確定時に文字列を再挿入しない。M4 の方式・文字集合・復元を
    // 渡すと表示と確定がずれるため、対応するまでは Telex/VNI と NFC だけを渡す。
    // Cầu TSF chốt dấu câu như ký tự phân cách và không chèn lại chữ khi chốt. Nếu chuyển kiểu gõ, bảng mã
    // và tự khôi phục của M4 thì chữ hiển thị sẽ lệch chữ chốt, nên chỉ chuyển Telex/VNI và NFC tới khi hỗ trợ.
    fn supported(app: &AppConfig) -> AppConfig {
        AppConfig {
            typing_method: match app.typing_method {
                TypingMethod::Vni => TypingMethod::Vni,
                _ => TypingMethod::Telex,
            },
            charset: Charset::UnicodeNfc,
            auto_restore: false,
            ..app.clone()
        }
    }

    fn new(app: &AppConfig) -> Option<Self> {
        Some(Self {
            revision: app.revision,
            config: UnikeyConfig::try_from(&Self::supported(app)).ok()?,
            shortcut: if app.shortcut.enabled {
                shortcut(&app.shortcut.combo)
            } else {
                (0, 0)
            },
        })
    }
}

enum Change {
    Focus(bool),
    Mode(InputMode),
}
struct State {
    current: AppConfig,
    cached: Snapshot,
    version: ConfigVersion,
    pending: usize,
}
impl State {
    fn refresh(&mut self, channel: Option<&ConfigChannel>) -> Option<()> {
        let Some(channel) = channel else {
            return Some(());
        };
        if self.pending == 0
            && let Some((version, app)) =
                channel.changed_since(self.version.at(self.current.revision))
        {
            self.cached = Snapshot::new(&app)?;
            self.version = version;
            self.current = app;
        }
        Some(())
    }
}

pub(super) struct Bridge {
    state: Arc<Mutex<State>>,
    channel: Option<Arc<ConfigChannel>>,
    sender: Option<SyncSender<Change>>,
    worker: Option<JoinHandle<()>>,
}
impl Bridge {
    // AppContainer ではユーザー専用の設定ファイルや IPC に触れず、切替をこのセッションに限定する。
    // Trong AppContainer, chỉ đổi chế độ trong phiên để không truy cập tệp và IPC riêng của người dùng.
    pub(super) fn isolated() -> Option<Self> {
        let current = AppConfig::default();
        Some(Self {
            state: Arc::new(Mutex::new(State {
                cached: Snapshot::new(&current)?,
                version: ConfigVersion::initial(&current),
                current,
                pending: 0,
            })),
            channel: None,
            sender: None,
            worker: None,
        })
    }

    pub(super) fn apply_input(&self, word: u32) -> Option<()> {
        if self.channel.is_some() {
            return None;
        }
        let mut app = ukeyrs_config::windows_input::decode(word)?;
        let mut state = self.state.lock().ok()?;
        app.revision = state.current.revision.checked_add(1)?;
        state.cached = Snapshot::new(&app)?;
        state.current = app;
        Some(())
    }

    pub(super) fn open(paths: ConfigPaths) -> Option<Self> {
        let store = ConfigStore::new(paths);
        let current = store.load().ok()?.config;
        let cached = Snapshot::new(&current)?;
        let channel = Arc::new(ConfigChannel::new(current.clone()));
        let state = Arc::new(Mutex::new(State {
            version: ConfigVersion::initial(&current),
            current,
            cached,
            pending: 0,
        }));
        let (sender, rx) = mpsc::sync_channel(64);
        let updates = channel.clone();
        let shared = state.clone();
        let watch_channel = channel.clone();
        let watch = ConfigWatch::start(
            store.clone(),
            Arc::new(RevisionGate::new(cached.revision)),
            move |outcome| {
                if outcome.restarts_revisions() {
                    let _ = watch_channel.apply_recovered(&outcome.config);
                } else {
                    let _ = watch_channel.apply(&outcome.config);
                }
            },
        )
        .ok()?;
        let worker = thread::Builder::new()
            .name("UKeyRs-config".into())
            .spawn(move || {
                let _watch = watch;
                let mut server = None;
                let mut focused = false;
                loop {
                    let command = if focused && server.is_none() {
                        match ConfigIpcServer::start(store.paths().ipc_endpoint(), updates.clone())
                        {
                            Ok(s) => server = Some(s),
                            Err(IpcError::AlreadyRunning) => {}
                            Err(_) => focused = false,
                        }
                        match rx.recv_timeout(Duration::from_millis(100)) {
                            Ok(c) => c,
                            Err(mpsc::RecvTimeoutError::Timeout) => continue,
                            Err(_) => break,
                        }
                    } else {
                        match rx.recv() {
                            Ok(c) => c,
                            Err(_) => break,
                        }
                    };
                    match command {
                        Change::Focus(active) => {
                            focused = active;
                            if !active {
                                server = None;
                            } else if let Ok(loaded) = store.load() {
                                let _ = updates.apply(&loaded.config);
                            }
                        }
                        Change::Mode(mode) => {
                            let revision = updates.revision();
                            let saved = store.update(revision, |app| {
                                app.mode = mode;
                                Ok(())
                            });
                            if let Ok(app) = saved {
                                let _ = updates.apply(&app);
                            } else if let Ok(latest) = store.load() {
                                let _ = updates.apply(&latest.config);
                            }
                            if let Ok(mut state) = shared.lock() {
                                state.pending -= 1;
                                if state.pending == 0 {
                                    let app = updates.snapshot();
                                    if let Some(snapshot) = Snapshot::new(&app) {
                                        state.current = app;
                                        state.cached = snapshot;
                                    }
                                }
                            }
                        }
                    }
                }
            })
            .ok()?;
        Some(Self {
            state,
            channel: Some(channel),
            sender: Some(sender),
            worker: Some(worker),
        })
    }
    pub(super) fn focus(&self, active: bool) {
        if let Some(tx) = &self.sender {
            let _ = tx.try_send(Change::Focus(active));
        }
    }
    pub(super) fn snapshot(&self) -> Option<(UnikeyConfig, u32, u32)> {
        let mut state = self.state.lock().ok()?;
        state.refresh(self.channel.as_deref())?;
        let s = state.cached;
        Some((s.config, s.shortcut.0, s.shortcut.1))
    }
    pub(super) fn toggle(&self) -> bool {
        let Ok(mut state) = self.state.lock() else {
            return false;
        };
        if state.refresh(self.channel.as_deref()).is_none() {
            return false;
        }
        let mode = if state.current.mode.is_vietnamese() {
            InputMode::Direct
        } else {
            InputMode::Vietnamese
        };
        if let Some(sender) = &self.sender {
            if sender.try_send(Change::Mode(mode)).is_err() {
                return false;
            }
            state.pending += 1;
        } else {
            state.current.revision += 1;
        }
        state.current.mode = mode;
        state.cached = Snapshot::new(&state.current).expect("validated mode");
        true
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ukeyrs_config::ConfigIpcClient;
    #[test]
    fn isolated_updates_are_atomic_and_do_not_overwrite_desktop_settings() {
        let bridge = Bridge::isolated().unwrap();
        let mut app = AppConfig {
            typing_method: TypingMethod::Vni,
            ..AppConfig::default()
        };
        app.shortcut.enabled = false;
        let word = ukeyrs_config::windows_input::encode(&app).unwrap() | (1 << 18);
        bridge.apply_input(word).unwrap();
        app.revision += 1;
        let expected = Some((UnikeyConfig::try_from(&app).unwrap(), 0, 0));
        assert_eq!(bridge.snapshot(), expected);
        assert_eq!(bridge.apply_input(u32::MAX), None);
        assert_eq!(bridge.snapshot(), expected);
        let dir = tempfile::tempdir().unwrap();
        let desktop = Bridge::open(ConfigPaths::from_dir(dir.path())).unwrap();
        assert_eq!(desktop.apply_input(word), None);
        assert_eq!(desktop.snapshot(), Bridge::isolated().unwrap().snapshot());
    }

    #[test]
    fn unsupported_m4_options_never_reach_the_tsf_engine() {
        let baseline = Snapshot::new(&AppConfig::default()).unwrap().config;
        for typing_method in [
            TypingMethod::SimpleTelex,
            TypingMethod::Viqr,
            TypingMethod::Custom,
        ] {
            let app = AppConfig {
                typing_method,
                charset: Charset::Tcvn3Abc,
                auto_restore: true,
                ..AppConfig::default()
            };
            assert_eq!(Snapshot::new(&app).unwrap().config, baseline);
        }
    }

    #[test]
    fn isolated_mode_survives_focus_changes_but_not_deactivation() {
        let bridge = Bridge::isolated().unwrap();
        let initial = bridge.snapshot().unwrap();
        assert!(bridge.toggle());
        bridge.focus(false);
        bridge.focus(true);
        let mut expected = AppConfig {
            mode: InputMode::Direct,
            ..AppConfig::default()
        };
        expected.revision += 1;
        assert_eq!(
            bridge.snapshot().unwrap().0,
            UnikeyConfig::try_from(&expected).unwrap()
        );
        assert_eq!(Bridge::isolated().unwrap().snapshot(), Some(initial));
        assert!(bridge.toggle());
        expected.mode = InputMode::Vietnamese;
        expected.revision += 1;
        assert_eq!(
            bridge.snapshot().unwrap().0,
            UnikeyConfig::try_from(&expected).unwrap()
        );
    }

    #[test]
    fn acknowledged_revision_and_shortcut_reach_next_key() {
        // Windows の ACK と終了の競合を繰り返し、停止した段階を有限時間で特定する。
        // Lặp lại tranh chấp ACK và đóng phiên trên Windows, xác định bước bị kẹt trong thời gian hữu hạn.
        let repetitions = if cfg!(windows) { 32 } else { 1 };
        for _ in 0..repetitions {
            let (progress, completed) = mpsc::channel();
            let worker = thread::spawn(move || {
                let dir = tempfile::tempdir().unwrap();
                let paths = ConfigPaths::from_dir(dir.path());
                let bridge = Bridge::open(paths.clone()).unwrap();
                progress.send("opened").unwrap();
                bridge.focus(true);
                let mut config = AppConfig::default();
                config.revision += 1;
                config.typing_method = TypingMethod::Vni;
                config.shortcut.combo = KeyCombo::parse("ctrl+shift+f12").unwrap();
                let endpoint = paths.ipc_endpoint();
                let end = std::time::Instant::now() + Duration::from_secs(3);
                loop {
                    match ConfigIpcClient::notify(&endpoint, &config, Duration::from_millis(200)) {
                        Ok(ack) => {
                            assert_eq!(ack, config.revision);
                            break;
                        }
                        Err(e) => {
                            assert!(std::time::Instant::now() < end, "{e}");
                            thread::sleep(Duration::from_millis(10));
                        }
                    }
                }
                let expected = (UnikeyConfig::try_from(&config).unwrap(), 6, 123);
                assert_eq!(bridge.snapshot(), Some(expected));
                progress.send("acknowledged").unwrap();
                config.shortcut.enabled = false;
                assert!(
                    ConfigIpcClient::notify(&endpoint, &config, Duration::from_secs(1)).is_err()
                );
                assert_eq!(bridge.snapshot(), Some(expected));
                progress.send("stale rejected").unwrap();
                bridge.focus(false);
                drop(bridge);
                progress.send("bridge closed").unwrap();
            });
            for stage in ["opened", "acknowledged", "stale rejected", "bridge closed"] {
                assert_eq!(
                    completed.recv_timeout(Duration::from_secs(30)),
                    Ok(stage),
                    "configuration synchronization stalled before {stage}",
                );
            }
            worker.join().unwrap();
        }
    }
    #[test]
    fn toggle_reaches_next_key_and_persists_before_unload() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::from_dir(dir.path());
        let bridge = Bridge::open(paths.clone()).unwrap();
        assert!(bridge.toggle());
        let current = bridge.state.lock().unwrap().current.clone();
        assert_eq!(current.mode, InputMode::Direct);
        drop(bridge);
        assert_eq!(
            ConfigStore::new(paths).load().unwrap().config.mode,
            InputMode::Direct
        );
    }
    #[test]
    fn windows_system_and_editing_chords_are_never_claimed() {
        for combo in ["meta+space", "ctrl+v", "alt+tab", "shift+insert"] {
            assert_eq!(shortcut(&KeyCombo::parse(combo).unwrap()), (0, 0));
        }
        assert_eq!(shortcut(&KeyCombo::parse("ctrl+alt+v").unwrap()), (3, 86));
    }
}
