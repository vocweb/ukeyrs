# ukeyrs-macos-ime

InputMethodKit bridge for macOS. The crate also builds a static library linked into the
Objective-C IMK server.

## Bundle structure

`tools/package/macos/build_trial_app.sh` builds:

- `UKeyRs.app` (input method kept in `~/Library/Input Methods/UKeyRs.app`)
  - `Contents/MacOS/UKeyRs`: Objective-C IMK server linked with `libukeyrs_macos_ime.a`
  - `Contents/Resources/Info.plist`: input source `com.vocweb.inputmethod.ukeyrs`, connection
    `com.vocweb.inputmethod.ukeyrs_Connection`, template icons `UKeyRsTemplate.tiff` and `@2x`
  - `Contents/Resources/UKeyRsPanel.app`: GPUI control panel helper launched from menu commands
- `UKeyRsPanel.app`: standalone stage copy of the GPUI panel (`com.vocweb.ukeyrs.panel`; kept
  without `inputmethod` in its bundle ID so TIS/TextInputMenuAgent does not enumerate it)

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

Local install (writes `~/Library/Input Methods/UKeyRs.app` and the user LaunchAgent
`~/Library/LaunchAgents/com.vocweb.inputmethod.ukeyrs.plist`):

```bash
bash tools/package/macos/build_trial_app.sh
```

The trial script signs ad-hoc by default, which registered as an input source on macOS 15.8
when the bundle identifier contains the `inputmethod` segment (`com.vocweb.inputmethod.ukeyrs`);
TextInputMenuAgent's enumerator filters out bundles whose CFBundleIdentifier lacks that
substring before reading Info.plist. Replacing an ad-hoc bundle also gives it new inodes, and
`imklaunchagent` can then return `LaunchInputMethod() Error, status=-50` and refuse to spawn
it on selection. The local trial therefore loads a user LaunchAgent (no `MachServices` key;
`IMKServer` registers the Mach service itself) so UKeyRs is already running when selected.
For distribution, pass `--sign-identity <identity>` (or set `UKEYRS_SIGN_IDENTITY`):

```bash
bash tools/package/macos/build_trial_app.sh --sign-identity "Developer ID Application: ..."
```

After copying the bundle, the install step clears the user TIS enumeration cache
(`com.apple.IntlDataCache.le*`), refreshes LaunchServices, runs
`UKeyRs --register-input-source` (calls `TISRegisterInputSource` for the bundle URL), clears
the input menu's stale separate list (`AppleInputSourcesInUIOrderPasteboard` only, never the
general clipboard) and restarts `TextInputMenuAgent` so the menu is rebuilt. The bundle
contains `en.lproj/InfoPlist.strings` for the localized name and the mode uses
`tsInputModeScriptKey=smUnicodeScript`. If UKeyRs still does not appear in System Settings or
the input menu, rerun `build_trial_app.sh --skip-build`, then log out and log in so the macOS
input-source cache refreshes. Record the exact state (`check_input_source.sh` output,
signature type, `--register-input-source` output) instead of claiming the input source was
selected when it was not.

After the login refresh, or in a separate GUI test account, verify TIS discovery with the
read-only probe (it prints only identifiers and flags, never text):

```bash
bash tools/qa/macos/check_input_source.sh "$HOME/Library/Input Methods/UKeyRs.app"
```

The probe exits `0` only when TIS lists at least one UKeyRs input source.

## Trial use, rollback and sensitive fields

1. Open System Settings > Keyboard > Input Sources, add UKeyRs, then select it.
2. Switch to ABC (or another system input source) before typing passwords, payment data or
   other secrets. UKeyRs doesn't receive a per-field sensitive signal on macOS; when an app
   stops offering UKeyRs for a field (for example Chromium password fields), the bridge
   cancels and clears its session without writing to that field. If an app does not signal a
   sensitive field, use a system input source instead of disabling protection.
3. To roll back, select a system input source, remove UKeyRs from Input Sources, then delete
   `~/Library/Input Methods/UKeyRs.app` and
   `~/Library/LaunchAgents/com.vocweb.inputmethod.ukeyrs.plist`, or run
   `bash tools/package/macos/build_trial_app.sh --uninstall` (which unloads/removes the trial
   LaunchAgent and bundle only). Japanese input settings are left untouched.
4. Menu entries open the bundled GPUI helper with `--open main|settings|about`; a second
   helper instance signals the running one and exits, so only one panel instance serves the
   session.

`tools/qa/macos/record_metrics.sh` prints the machine, display, bundle and optional process
footprint details for the M2 rig without reading typed content.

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
