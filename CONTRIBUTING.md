# Contributing to UKeyRs

Thanks for helping improve UKeyRs. This document covers the workflow and repository rules.

## Before you start

- Read the public project documents: `README.md`, `SECURITY.md` and `NOTICE`.
- Open or find a GitHub Issue before starting a large change.
- Do not add internal business documents, design exports, prompts, plans, evidence reports or agent instructions to this repository. They are intentionally excluded and ignored by git.
- Do not commit secrets, certificates, signing material, local environment files or personal data.

## Development setup

- Install `rustup` and let it provision the toolchain pinned in `src/ukeyrs/rust-toolchain.toml`.
- All project source code lives under `src/ukeyrs`. Do not create a parallel source tree at the repository root.
- Use exact version pins for critical dependencies; `Cargo.lock` is committed and CI builds with `--locked`.

Run the checks before opening a pull request:

```bash
cd src/ukeyrs
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

## Code conventions

- Keep the Rust core free of `unsafe`; `unikey-core` forbids unsafe code. FFI `unsafe` belongs only at the C ABI boundary in `unikey-ffi`.
- Write source comments to explain why the code is implemented this way.
- Write every source comment in Japanese and Vietnamese, one line per language, using full Vietnamese diacritics.
- Do not put OS-specific UI or input event handling into the Rust core.
- Keep privacy commitments in mind: never add telemetry, keyboard logging, network calls while typing, clipboard monitoring or storage of typed content.

## Commits and pull requests

- Use conventional commit subjects such as `feat:`, `fix:`, `docs:`, `ci:` and `refactor:`.
- Keep pull requests focused on one behavior change.
- Include the commands you ran and their results in the pull request description.
- Do not force-push or rewrite published history without agreement from maintainers.
- Never use `--no-verify` or bypass required CI checks.

## Licensing and clean-room rules

By contributing you agree that your contribution is licensed under the repository license (MIT).

- Do not copy or translate source code or data tables from UniKey, X-UniKey, fcitx5-unikey or other GPL/LGPL projects into this repository. The M0 audit confirmed the upstream engine files are GPL-2.0-or-later or LGPL-2.0-or-later, while UKeyRs is MIT.
- Implement behavior independently from the project specifications, acceptance matrix and public behavior descriptions. Using observed outputs from a pinned reference binary as test fixtures is allowed; record the binary version and hash.
- If a future contribution needs third-party code or data under another license, record the source, license and required notices in `NOTICE` and update the release distribution checklist before merging.

## Reporting security issues

Follow `SECURITY.md`. Do not open a public Issue for a vulnerability.
