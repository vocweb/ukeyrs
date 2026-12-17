# UKeyRs

UKeyRs is a cross-platform Vietnamese input method with a clean-room Rust core compatible with UniKey behavior. It targets macOS (Input Method Kit), Windows (Text Services Framework) and Linux (Fcitx5) from one shared input engine and one shared GPUI Kit interface.

## Status

The project is at milestone M0 (repository and evidence foundation). There is no working input method build yet. The repository currently contains the Rust workspace skeleton at `src/ukeyrs`, continuous integration configuration, and public project documents. Do not expect a usable app until M2/M3.

## Design goals

- Offline operation from first launch. No telemetry, no network updates, no keyboard logging and no clipboard reads while typing.
- Telex and VNI typing with the same core on every platform.
- Minimal OS permissions: on macOS the input source uses Input Method Kit without requiring Input Monitoring or Accessibility grants for ordinary fields.
- One GPUI Kit interface on macOS, Windows and Linux; components owned by the OS stay native.

## Platforms

| Platform | Integration | Status |
|---|---|---|
| macOS 15+ | Input Method Kit | Planned |
| Windows 10+ (MSVC) | Text Services Framework | Planned |
| Linux (Wayland/X11, Fcitx5) | Fcitx5 addon | Planned |

## Build and test

Requirements:

- Rust stable 1.100 or newer, pinned by `src/ukeyrs/rust-toolchain.toml` (installed automatically by `rustup` when the pinned toolchain is used).
- A C toolchain and platform graphics/linker prerequisites for your OS. GPUI Kit system requirements are documented in `src/ukeyrs/README.md`.

```bash
cd src/ukeyrs
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

## License

UKeyRs is released under the MIT License. See [LICENSE](LICENSE) and [NOTICE](NOTICE). The M0 provenance audit approved a clean-room implementation of the Vietnamese input rules with a pinned reference binary used only as a behavioral oracle; no GPL/LGPL UniKey source code or data tables are copied into this repository.

## Contact and security

- Report bugs and ask questions through GitHub Issues on this repository.
- Report security or privacy vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
- Contribution rules are in [CONTRIBUTING.md](CONTRIBUTING.md).
