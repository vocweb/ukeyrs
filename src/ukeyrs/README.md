# UKeyRs workspace

Rust workspace for the UKeyRs input engine, C ABI and platform bridges. All project source code lives under `src/ukeyrs`.

## Toolchain and dependencies

- `rust-toolchain.toml` pins stable Rust `1.100.1` with `rustfmt` and `clippy`.
- `cargo-fuzz` needs nightly. The workspace stays on stable `1.100.1`; `fuzz/rust-toolchain.toml` pins `nightly-2026-11-29` separately for the fuzz crate only.
- `Cargo.lock` is committed in the repository. CI and local verification use `--locked`.
- Critical dependencies are pinned to exact versions. GPUI Kit `1.0.0` pulls `gpui-pre 0.3.16` (`gpui 0.3.0`) and `rust-i18n 4.2.4` is pinned separately when UI crates are added.
- The workspace uses `members = ["crates/*"]` so bridge plans can add crates without editing the root manifest. Only one owner may edit `src/ukeyrs/Cargo.toml` at a time.

## Crates

| Crate | Purpose |
|---|---|
| `crates/unikey-core` | Pure Rust engine, `#![forbid(unsafe_code)]` |
| `crates/unikey-ffi` | C ABI surface, the only crate allowed to use `unsafe` for FFI |
| `crates/unikey-testkit` | Corpus loader/runner and M1 `golden`/`bench` binaries |

## Commands

```bash
cd src/ukeyrs
rustc --version
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked

# M1 exact-corpus report, release latency/allocation report, and fuzz smoke
cargo run --release --locked -p unikey-testkit --bin golden -- --fixtures crates/unikey-core/tests/fixtures --out target/evidence/m1/golden.json
cargo run --release --locked -p unikey-testkit --bin bench -- --out target/evidence/m1/bench.json
(cd fuzz && cargo fuzz run core_session -- -runs=10000 && cargo fuzz run ffi_session -- -runs=10000)
```

## GPUI Kit 1.0.0 system requirements

Verified from the GPUI Kit 1.0.0 installation documentation:

| OS | Requirements |
|---|---|
| macOS | macOS 15 or later; Xcode Command Line Tools (`xcode-select --install`) |
| Windows | Windows 10 or later; Visual Studio 2022 Build Tools or Community with "Desktop development with C++" (MSVC and Windows SDK); CMake on `PATH`; use the MSVC Rust toolchain |
| Linux | Ubuntu 24.04 packages: `gcc g++ clang libfontconfig-dev libwayland-dev libwebkit2gtk-4.1-dev libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libasound2-dev vulkan-validationlayers libvulkan1`, plus a Wayland or X11 session with a working Vulkan driver |

GPUI Kit 1.0.0 requires Rust 1.100 or later because `gpui-pre-macros 0.3.16` uses `str::trim_prefix`.

## CI and native build ownership

`.github/workflows/ci.yml` runs `fmt`, `clippy -D warnings`, tests and build on `macos-latest`, `windows-latest` and `ubuntu-latest` with `--locked` and verifies `Cargo.lock` stays unchanged.

Native bridge builds are owned by the phase that introduces the bridge, not by the release phase:

| Bridge | Owner | Added build |
|---|---|---|
| C harness / FFI | M1 phase 4 | C ABI consumer build |
| macOS IMK bundle | M2 phase 1 | Input Method bundle build |
| Windows TSF | Windows phase 1 | TSF DLL and C++ shim build |
| Linux Fcitx5 | Linux phase 1 | CMake addon build |
