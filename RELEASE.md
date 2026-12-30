# UKeyRs release runbook

## Preview releases on `master`

This repository does not yet have Apple Developer ID or Windows code-signing credentials, so it publishes only unsigned previews.

- `.github/workflows/release.yml` runs on every push to `master` and on manual dispatch.
- Each run builds:
  - macOS host-architecture ad-hoc signed bundles packaged as `UKeyRs-<version>-macOS-<arch>-UNSIGNED-PREVIEW.zip`, including `install_preview.sh`.
  - Windows x64/x86 installer `UKeyRs-<version>-windows-x64-x86-UNSIGNED-PREVIEW.exe` and its `build.json`.
- The publish job creates a GitHub prerelease tagged `v<version>-preview.<run-number>.<attempt>`, never marked latest, with `SHA256SUMS`.
- Preview tags and assets are for testing only. Do not present them as signed releases.

Delete a bad preview with:

```bash
gh release delete "v<version>-preview.<run-number>.<attempt>" --cleanup-tag
```

## Signed release prerequisites

A signed release must wait until all of these exist:

- macOS `.pkg` installer with Developer ID Application/Installer signatures, notarization and stapling, covering both arm64 and x86_64.
- Windows signed installer using the reviewed `THIRD-PARTY.txt`, Authenticode and timestamping.
- Linux `.deb` package for the supported distribution.
- Protected release environment with required reviewers, protected `v<version>` tags, minimal token permissions and documented signing secrets.
- Candidate freeze after the required fuzz/soak run, with checksums and provenance tied to the tagged commit.

Do not add signing secrets to pull request jobs or log them. Do not route signed builds through the preview workflow.
