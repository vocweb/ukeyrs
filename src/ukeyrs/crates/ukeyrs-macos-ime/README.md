# ukeyrs-macos-ime

InputMethodKit bridge for macOS. The crate also builds a static library linked into the
Objective-C IMK server.

## Bundle structure

`tools/package/macos/build_trial_app.sh` builds:

- `UKeyRs.app` (input method kept in `~/Library/Input Methods/UKeyRs.app`)
  - `Contents/MacOS/UKeyRs`: Objective-C IMK server linked with `libukeyrs_macos_ime.a`
  - `Contents/Resources/Info.plist`: input source `com.vocweb.ukeyrs`, connection
    `com.vocweb.ukeyrs_Connection`, template icons `UKeyRsTemplate.tiff` and `@2x`
  - `Contents/Resources/UKeyRsPanel.app`: GPUI control panel helper launched from menu commands
- `UKeyRsPanel.app`: standalone stage copy of the GPUI panel (`com.vocweb.ukeyrs.panel`)

The helper receives `--open main|settings|about`. A second helper instance signals the
existing process through `SingleInstance` and exits; the existing process opens or
activates the requested window.

## Build and verify

```bash
cd src/ukeyrs
cargo test -p ukeyrs-macos-ime --locked
cargo build -p ukeyrs-macos-ime --release --locked
bash tools/package/macos/build_trial_app.sh --no-install
```

Local install (writes only `~/Library/Input Methods/UKeyRs.app`):

```bash
bash tools/package/macos/build_trial_app.sh
```

If UKeyRs does not appear in System Settings immediately after installation, log out and
log in again so the macOS input-source cache refreshes.

After the login refresh, or in a separate GUI test account, verify TIS discovery with the
read-only probe (it prints only identifiers and flags, never text):

```bash
bash tools/qa/macos/check_input_source.sh "$HOME/Library/Input Methods/UKeyRs.app"
```

The probe exits `0` only when TIS lists at least one UKeyRs input source.

Rollback: select a system input source (for example ABC), remove UKeyRs from Input
Sources, then delete `~/Library/Input Methods/UKeyRs.app`. Japanese input settings are
untouched.

## Architecture

- `native/ukeyrs_bridge.h`: C ABI between the Objective-C controller and Rust.
- `src/bridge.rs`: session registry, config revision handling, composition decisions,
  menu commands and host signals.
- `src/config_sync.rs`: RAM config snapshot, `ukeyrs-config` IPC revision/ack primary
  channel and watcher fallback. Per-key handling never reads config from disk.
- `src/event_mapper.rs`, `src/shortcut.rs`, `src/composition.rs`,
  `src/client_guard.rs`, `src/sensitivity.rs`, `src/host_signals.rs`: pure Rust mapping
  and guard logic with unit/integration tests.
- `src/menu.rs`: builds the IMK menu from the headless `ukeyrs-platform` menu model and
  omits macOS-owned system entries.
- No `CGEventTap`, `CGEventPost`, clipboard, synthetic Backspace or global keyboard hook
  is used; the crate has a policy test that scans its sources and manifest.
