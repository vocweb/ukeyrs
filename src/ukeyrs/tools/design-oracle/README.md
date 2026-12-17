# UKeyRs design oracle

Browser capture harness for the internal Claude Design export. It renders every `.dc.html` artboard with real JavaScript in Chromium, saves golden PNGs, and extracts computed styles, i18n strings, icon geometry, window sizes and state coverage.

The design export and every generated file stay under `docs/design/`, which is ignored by git. Never commit the design source, golden images or generated JSON.

## Requirements

- Python 3.12 or newer.
- Playwright `1.57.0` with its pinned Chromium build `chromium-1200` (`143.0.7499.4`).
- Inter variable font bundled in `fonts/Inter-Variable.ttf` (SIL OFL 1.1, license in `fonts/OFL.txt`).
- The extracted design at `docs/design/oracle/src` (or pass the design zip to `--design`).

Install and pin the Python runtime:

```bash
python3 -m pip install -r src/ukeyrs/tools/design-oracle/requirements.lock.txt
python3 -m playwright install chromium
```

## Capture

From the repository root:

```bash
python3 src/ukeyrs/tools/design-oracle/capture_design.py \
  --design docs/design/oracle/src \
  --out docs/design/oracle
```

To extract from the design zip first, pass `--design docs/design/UKeyRs-project-design.zip`. The zip is extracted into `<out>/src` before capture.

The harness fails instead of silently degrading when:

- the installed Playwright version or Chromium revision does not match `requirements.lock.txt`;
- the pinned Inter font or its SHA-256 does not match `fonts/SHA256SUMS`;
- the canvas does not contain all 13 artboards;
- an external request is not blocked, or a page raises a script error;
- `document.fonts.check` fails for the target font or Chromium reports a fallback font outside the allowed baseline families;
- a golden PNG size differs from the artboard viewport multiplied by `device_scale_factor = 2`.

## Offline and loopback rules

- A local HTTP server binds only `127.0.0.1` on an ephemeral port, serves only the extracted design directory plus the harness font and variant directories, disables directory listing, refuses `/` and path traversal, and shuts down in `finally`.
- Every request outside `http://127.0.0.1:<port>/` is aborted with Playwright routing. The Google Fonts stylesheet request is blocked; its host is recorded in `manifest.json`.
- `Inter-Variable.ttf` is injected as a local `@font-face` through the loopback server so Windows and Linux can use the pinned Inter baseline without network access.
- The macOS baseline uses the system SF Pro stack (`-apple-system`, `-apple-system` resolves to `.SF NS`); Chromium CDP `CSS.getPlatformFontsForNode` verifies the actual rendered families. macOS text must be at least 90% SF Pro; `.Hiragino Kaku Gothic Interface` is allowed only for the Japanese sample glyph in `InputMenu`. Windows and Linux baselines require bundled Inter to dominate text. Never compare goldens across font baselines.

## States and prop overrides

- Every artboard gets its default state and, where the UI has no language switch, a `lang_en` state produced from a temporary copy whose `data-props` default for `lang` is changed. The original design files are verified unchanged by SHA-256.
- `Main` covers V/E (`mode_e`), VI/EN (`lang_en`), both combined, and `sourceActive=false` (`source_inactive`, `source_inactive_lang_en`) through temporary prop-default copies because the UI has no control for `sourceActive`.
- `Onboarding` covers all four steps (`step_1` to `step_4`) by clicking the next button. The four step states are verified through the rendered DOM.
- Other artboards are static according to the export scripts; `state-map.json` records which states are initial, interactive or prop override.

## Outputs

| File | Content |
|---|---|
| `manifest.json` | OS, Python/Playwright/Chromium versions, baseline/target font, pinned font SHA-256, server checks, blocked hosts, source file hashes, artboard viewports, window panels, every golden hash and prop override |
| `computed-styles.json` | Key computed styles with DOM selectors for visible controls and text surfaces on all 13 pages, plus a focus probe |
| `i18n-source.json` | All `L.vi` and `L.en` entries per page keyed as `t.<key>`, referenced template keys, and missing-key checks |
| `state-map.json` | Per-page interactive handlers from the templates and state activation method |
| `inventory.json` | Inline SVG icon signatures (Lucide style declared on Foundations), declared font stacks, observed platform fonts and window panel sizes |
| `golden/<Artboard>/<state>.png` | 2x PNG captures |
| `variants/` | Temporary `.dc.html` copies that change only `data-props` defaults; never edited by hand |

The manifest omits timestamps and ephemeral ports so two runs on the same OS, browser and font baseline produce byte-identical JSON and PNG hashes.
