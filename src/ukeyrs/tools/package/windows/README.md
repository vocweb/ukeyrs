# UKeyRs for Windows x64 and WOW64

## Install, switch keyboards and recover

Use Windows 10 or 11 x64 with WOW64 and both current [Visual C++ v14 Redistributables](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist) (x64 and x86). Setup does not fetch prerequisites. Keep the previous signed installer and its trusted SHA-256 digest before updating.

1. Compare `Get-FileHash -Algorithm SHA256 -LiteralPath .\UKeyRs-0.1.0-windows-x64-x86.exe` with the published digest for that release. Check the expected publisher and valid timestamp in **Properties > Digital Signatures**. Do not disable SmartScreen, signature checks or other protections.
2. Press **Win+Space** to select another keyboard. Exit the UKeyRs panel and close applications using the input service. Run the verified installer and approve elevation. Use the Start menu to open UKeyRs as your normal user.
3. Open **Settings > Time & language > Language & region** (Windows 10: **Language**). Add Vietnamese if absent. Under **Vietnamese > Language options > Keyboards**, add **UKeyRs** if needed. Sign out and back in if Windows has cached the list. Select UKeyRs with **Win+Space**. Each user chooses their own keyboard.
4. Use **Ctrl+Alt+V** for V/E unless you changed or disabled it. Prefer a system keyboard for secrets, including terminal prompts. E mode is not the same as leaving UKeyRs. AppContainer, protected fields and older hosts can restrict TSF; there is no keyboard-hook fallback.

For an update, repeat the install steps with the newer signed package. If registration fails, let Setup roll back. Keep the system keyboard active until you verify both views. To restore the previous release, verify its signature and digest again, close hosts, then run that older installer with `/ROLLBACK=1`. For example, from PowerShell:

```powershell
Start-Process -FilePath .\UKeyRs-0.1.0-windows-x64-x86.exe -ArgumentList '/ROLLBACK=1' -Wait
```

When reinstalling a previously installed build, Setup keeps each matching executable or DLL in place and registers both TSF servers again. It checks SHA-256, not just the file name or version. If a different file is still in use, close the application or restart Windows before retrying. Do not force-delete the file.

If the older installer uses a different Inno Setup version, uninstall the current package first to avoid mixing uninstall scripts. To remove UKeyRs, select another keyboard, remove UKeyRs from your Vietnamese keyboards, close hosts, then use **Settings > Apps > UKeyRs > Uninstall**. Restart if requested to release loaded DLLs. Never delete a registered DLL or edit TSF keys by hand. Setup does not modify `%APPDATA%\UKeyRs\config.json`, other keyboards or their settings. Check schema compatibility before opening an older UI.

## Build without installing

Use a trusted checkout, x64 PowerShell, Git, the workspace Rust toolchain, both MSVC Rust targets below, VS 2022 Desktop C++ tools, Windows SDK, CMake and Inno Setup 6.3 or later (`ISCC.exe` on `PATH`). Use the same Inno compiler version for the upgrade and rollback pair. Run commands from `src\ukeyrs`.

```powershell
powershell -NoProfile -File tools\package\windows\build_installer.ps1 -UnsignedPreview
```

**Unsigned preview is only for isolated tests.** It uses both architectures, has no release signature or reviewed dependency notice bundle and cannot update a signed installation. Do not redistribute local unsigned builds. The repository's `Preview release` workflow builds clearly marked unsigned previews from `master` and publishes them as GitHub prereleases for testing only. A successful build does not prove registration, compatibility, privacy or M3 acceptance.

For a local unsigned preview only, a trusted source archive can replace the Git checkout. Preserve the repository layout including `LICENSE` and `NOTICE` at the root and `src\ukeyrs` underneath. Without `.git`, `build.json` records `commit: null` and `dirty: true`. CI and signed builds reject such archives. The Windows installer CI job builds the preview and checks its commit and SHA-256 without installing or publishing it.

The build stages only the named files. It checks the PE machine and image type before copying the x64 GPUI app and two in-process servers. The app embeds the Inter font, icons, theme and Vietnamese/English locales. Setup and the Start menu use an ICO assembled from the project's PNGs. The installer, its `.sha256` and `build.json` appear under `target\windows-installer\<payload-id>`. The manifest records the checkout, lockfile hash, targets, version, preview state and staged file hashes. The first 24 hex digits of its SHA-256 identify the payload. The installer embeds a copy of the manifest.

### Release review and signing

1. Freeze the clean, reviewed candidate and pin the tools. Match the TSF and UI versions. Archive the corresponding source, `Cargo.lock`, build instructions, tool versions and CI run with the release. A tag or signature alone does not establish acceptance.
2. Review the actual linked dependency trees, their licenses and bundled assets. For each target use `cargo tree --locked -p ukeyrs-windows-tsf --target <triple> --edges normal`; repeat for `ukeyrs-ui` on x64. Check native and statically linked inputs too. Keep the root MIT `LICENSE`, `NOTICE`, Inter OFL, Lucide/Feather and GPUI attributions. The clean-room implementation does not license upstream UniKey code or tables for inclusion. Do not bundle reference binaries. If copyleft code enters the product, stop for license review, including source distribution, notices, applicable GPL terms and LGPL relinkable objects, modifications and relinking instructions.
3. Prepare the reviewed UTF-8 third-party license and copyright texts outside the checkout. Include the exact line `Cargo.lock SHA256: <hash>` using `(Get-FileHash .\Cargo.lock -Algorithm SHA256).Hash`. The build checks the binding, not legal sufficiency. Inspect the final notices and payload before distribution.
4. Use a protected signing machine with Windows SDK `signtool.exe` on `PATH` and a code-signing certificate in `CurrentUser\My` backed by an external key. Provision `UKEYRS_SIGN_THUMBPRINT` with its 40-hex thumbprint. Never pass a PFX, token, PIN or password in arguments, files, logs or PR jobs. For GitHub Actions use a protected `v<version>` tag and approved release environment with required reviewers, minimal permissions and no untrusted code. Signing requires timestamp-service access on the build host, not during typing.

```powershell
powershell -NoProfile -File tools\package\windows\build_installer.ps1 -ThirdPartyNotices C:\Release\THIRD-PARTY.txt
```

`sign.ps1` selects the certificate by thumbprint, uses SHA-256 and an RFC 3161 timestamp, then checks Authenticode trust, signer and timestamp. Inno invokes it for Setup and the signed uninstaller; the build signs the staged DLLs and UI before compression. No missing certificate or failing verification silently switches to preview. To verify an older installer with `sign.ps1 -Path <file> -VerifyOnly`, use that release's independently trusted thumbprint, which may differ after rotation. Publish the installer digest and authenticated provenance linking it to the reviewed commit and run.

## Developer registration in a disposable VM

Take a snapshot before registering anything. Do not mix developer registration and an installed package. Build the DLLs as an ordinary user, then use elevated x64 PowerShell only for `Register` and `Unregister`. The dev script loads local binaries as administrator, so use only trusted builds.

```powershell
cargo build --locked --release -p ukeyrs-windows-tsf --target i686-pc-windows-msvc --target-dir target
cargo build --locked --release -p ukeyrs-windows-tsf --target x86_64-pc-windows-msvc --target-dir target
.\tools\package\windows\dev_registration.ps1 -Action Register
.\tools\package\windows\dev_registration.ps1 -Action Status
.\tools\package\windows\dev_registration.ps1 -Action Unregister
```

The script copies each `ukeyrs_windows_tsf.dll` into a protected `UKeyRs-Dev` directory under the matching Program Files root and runs the matching `regsvr32`. Switch keyboards and close hosts before unregistering or rebuilding. If a DLL remains loaded, sign out or restart and retry cleanup. `Status` reads both machine COM views and the current user's enabled keyboard list. Run it as the actual test user. An enabled entry is not proof the service loaded.

## Clean Windows VM checklist (AC10.2)

Record each case separately on Windows 10 and 11 x64. Use only synthetic text. Record tester, snapshot, OS, application version and bitness, keyboard layout, source, mode, load, release, digest, signing result, steps, expected and observed state, failures/attempts and recovery. Separate automated and interactive evidence. Mark unexecuted cases **Chưa thử**.

- Start from a clean snapshot with a working fallback keyboard. Record both COM views, Vietnamese keyboard list and other input profiles before setup. Check the missing-runtime and wrong-architecture rejection paths separately.
- Install the signed package. Verify both DLL signatures and hashes, app, uninstaller, manifest and notices. The [side-by-side TSF servers](https://learn.microsoft.com/windows/win32/tsf/64-bit-platform-considerations) use CLSID `{7C0C5A52-6B8E-4E37-9E1A-2F4B7D91C3A1}`. Expect `Program Files (x86)\UKeyRs\<payload-id>\UKeyRsTSF32.dll` in the 32-bit view and `Program Files\UKeyRs\<payload-id>\UKeyRsTSF64.dll` in the 64-bit view. Check Vietnamese `0x042A`, keyboard category and profile `{B4F2A1D0-5C7E-4B3A-8D6F-9A1E2C3B4D5E}` in TSF and Settings.
- Select UKeyRs, switch to another profile and back. Check synthetic input in Notepad and a confirmed 32-bit WOW64 host. Change a setting, upgrade, restart the hosts and repeat both tests. Check the same profile IDs, the new paths and preserved settings. Previously installed payloads stay under Program Files until uninstall so loaded older DLLs are not overwritten by a newer build.
- Restore the older signed installer and repeat. On a separate snapshot interrupt an upgrade and exercise a failed second registration. Verify both previous registrations and the previous UI are usable or restore the previous signed package before continuing.
- Keep both Notepad hosts open with build B loaded, switch to the system keyboard, restore A, then reinstall B. Verify both COM paths point to B, binary hashes and last-write times are unchanged, and typing works without a restart. Repeat B over B. In a disposable snapshot, replace one unloaded B binary with its A counterpart and repeat: Setup must repair the mismatch, not reuse it. Verify clean uninstall separately with the hosts closed.
- On a separate snapshot with B active and the input service unused, substitute A's x86 DLL for B's and hold it open without delete sharing. Reinstall B. Expect failure and `Skipping COM restore` in the setup log, not registration of the mismatched DLL. Keep the system keyboard selected, release the lock, rerun B and verify both hashes and registrations before switching back.
- Remove UKeyRs and restart. Check both COM views, TSF enumeration, Settings, Start menu and both payload roots for leftovers. Confirm user settings remain and other keyboards still work. On a failed cleanup retain the error and restore the snapshot, not a passing result.
