# <img src="src/ukeyrs/crates/ukeyrs-ui/assets/brand/app-icon-128.png" width="48" alt=""> UKeyRs

[![CI](https://github.com/vocweb/ukeyrs/actions/workflows/ci.yml/badge.svg)](https://github.com/vocweb/ukeyrs/actions/workflows/ci.yml)
[![Version](https://img.shields.io/badge/version-0.1.0-blue)](src/ukeyrs/Cargo.toml)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![GitHub stars](https://img.shields.io/github/stars/vocweb/ukeyrs)](https://github.com/vocweb/ukeyrs/stargazers)

English · [Tiếng Việt](README.vi.md)

UKeyRs lets you type Vietnamese with Telex or VNI on macOS and Windows. If you often switch between Vietnamese and English, you can turn accents on and off without changing keyboards. On a Mac, you can keep your Japanese input source alongside UKeyRs.

| Input mode | Keys you type | What appears |
| --- | --- | --- |
| V · Telex | `tieengs Vieejt` | tiếng Việt |
| V · VNI | `tie61ng Vie65t` | tiếng Việt |
| E | `tieengs Vieejt` | tieengs Vieejt |

## Features

- Add a tone at the end of a syllable. In Telex, `vuawf` gives `vừa` and `chuaw` gives `chưa`.
- Change the typing method or customize the V/E shortcut in the Vietnamese or English control panel.
- Type offline. UKeyRs keeps the current composition in memory, doesn't log keystrokes and doesn't read the clipboard as you type.
- Use the macOS input menu or the Windows system tray. On macOS, ordinary typing needs neither Accessibility nor Input Monitoring permission.

## Try a local build

The macOS build is a trial. The Windows build has passed internal beta checks on Windows 10 x64. Neither is a signed public release. Pushes to `master` publish clearly marked unsigned preview builds as [GitHub prereleases](https://github.com/vocweb/ukeyrs/releases) for testing; they are not official releases. Linux users can build the shared components, but there's no Linux input method to install yet.

Install Git and [rustup](https://rustup.rs/). The workspace pins Rust 1.100.1. Start here and run all subsequent commands from `src/ukeyrs`:

```sh
git clone https://github.com/vocweb/ukeyrs.git
cd ukeyrs/src/ukeyrs
```

### macOS 15 or later

Install Xcode Command Line Tools (`xcode-select --install`) and make sure `python3` is available. To build and install for your account:

```bash
bash tools/package/macos/build_trial_app.sh
```

The script installs `~/Library/Input Methods/UKeyRs.app` and a user LaunchAgent. In **System Settings > Keyboard > Input Sources**, add UKeyRs, then select it from the input menu.

To build without installing, pass `--no-install`. Use `--output-dir` to choose a separate staging directory. The script signs locally by default. If you have a signing identity, set `UKEYRS_SIGN_IDENTITY` or pass `--sign-identity`. See the [macOS guide](src/ukeyrs/crates/ukeyrs-macos-ime/README.md) for details.

### Windows 10 or 11 x64 with WOW64

Use 64-bit PowerShell, Rust MSVC, Visual Studio 2022 with **Desktop development with C++** and the Windows SDK. Put CMake and Inno Setup 6.3 or later (`ISCC.exe`) on `PATH`. The test machine needs both x64 and x86 [Visual C++ v14 runtimes](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist).

```powershell
rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc
powershell -NoProfile -File .\tools\package\windows\build_installer.ps1 -UnsignedPreview
```

Find `*-UNSIGNED-PREVIEW.exe` under `target/windows-installer/`. Run local unsigned builds only in an isolated test environment. Don't redistribute local unsigned builds or disable Windows security checks. The release workflow publishes its own clearly marked unsigned previews as GitHub prereleases for testing only. Open UKeyRs from Start, add the UKeyRs keyboard under Vietnamese language options if needed, then press **Win+Space** to select it. See the [Windows guide](src/ukeyrs/tools/package/windows/README.md) for verification and removal.

## Try it in a text editor

1. Open TextEdit or Notepad. Select UKeyRs, choose Telex and switch to **V**. Type `dd aa` followed by Space. You should see `đ â`.
2. Press **Control+Option+V** on macOS or **Ctrl+Alt+V** on Windows. In **E**, the same keys produce `dd aa`.
3. Switch back to **V**, choose VNI and type `d9 a1` using the number row. You should see `đ á`.

Type the examples one key at a time. Pasting text skips conversion. For passwords and other secrets, select a system keyboard. **E** turns conversion off but keeps UKeyRs active, and some apps don't identify sensitive fields.

## Build and test

The Rust engine applies the typing rules. The platform bridge manages focus and the word being edited in each app. The GPUI Kit panel changes settings independently of the engine.

```text
src/ukeyrs/
├── crates/
│   ├── unikey-core/          Typing rules and regression tests
│   ├── unikey-ffi/           C interface to the engine
│   ├── unikey-testkit/       Reference cases and benchmarks
│   ├── ukeyrs-macos-ime/     InputMethodKit
│   ├── ukeyrs-windows-tsf/   Text Services Framework
│   ├── ukeyrs-platform/      Shared platform utilities
│   ├── ukeyrs-config/        Settings and synchronization
│   └── ukeyrs-ui/            Control panel
├── fuzz/                     Fuzz targets
└── tools/                    Packaging and platform checks
```

For the engine alone, run `cargo test --locked -p unikey-core`. For the whole workspace, install the [platform dependencies](src/ukeyrs/README.md#gpui-kit-100-system-requirements) and run:

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Troubleshooting

**Why isn't UKeyRs in the Mac input menu?** Run `bash tools/package/macos/build_trial_app.sh --skip-build` to register the existing build again. If it's still missing, sign out and back in. To uninstall, select a system keyboard, remove UKeyRs from Input Sources and run `bash tools/package/macos/build_trial_app.sh --uninstall`.

**Why do I sometimes get `dd` instead of `đ` on a Mac?** The first keys after Control+Space can arrive before the source changes. Wait for the input indicator, or keep UKeyRs selected and use Control+Option+V for English. If conversion doesn't resume, select U.S. or ABC, then reselect UKeyRs.

**Why can't Windows replace a DLL?** Switch keyboards, quit the panel and close apps that used UKeyRs. If the file is still in use, restart Windows before retrying. Don't delete the DLL by hand.

## Roadmap

Open work includes the first keystrokes after switching sources on macOS, wider Windows compatibility checks and signed distribution. Linux integration is planned through Fcitx5 or IBus, with separate testing on Wayland and X11.

## Contributing

Use [GitHub Issues](https://github.com/vocweb/ukeyrs/issues) for questions, feature requests and bug reports. For a typing bug, include the OS, app version, input method, a made-up key sequence and the expected and actual results. Report security or privacy concerns [privately](SECURITY.md).

Discuss large changes in an issue first. Work on a separate branch, use English commit subjects such as `fix: handle late Telex tones`, and keep each pull request focused on one change. Include the checks you ran and their results. Follow [CONTRIBUTING.md](CONTRIBUTING.md). Keep feedback about the change and leave personal data out of examples.

## License and credits

The [MIT License](LICENSE) lets you use, modify and distribute UKeyRs, including commercially. Keep the copyright and permission notices in copies or substantial portions of the software.

Tien Chu and the [contributors](https://github.com/vocweb/ukeyrs/graphs/contributors) develop UKeyRs. Phạm Kim Long's [UniKey](https://www.unikey.org/) serves as a reference for typing behavior. UKeyRs implements the rules independently in Rust without copying UniKey code or data tables. The panel uses GPUI Kit, Inter and Lucide. See [NOTICE](NOTICE) for attributions and third-party licenses.
