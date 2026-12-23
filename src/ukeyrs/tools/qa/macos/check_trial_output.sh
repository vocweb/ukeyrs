#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
out="$tmp/shared output"
mkdir -p "$out/obj" "$out/icons"
printf 'keep' > "$out/obj/marker"
printf 'keep' > "$out/icons/marker"

build() {
    bash "$root/tools/package/macos/build_trial_app.sh" --no-install --skip-build --output-dir "$out"
}

build
[[ "$(cat "$out/obj/marker")" == keep && "$(cat "$out/icons/marker")" == keep ]]
build
codesign --verify --deep --strict "$out/UKeyRs.app"
codesign --verify --strict "$out/UKeyRsPanel.app"

mv "$out/UKeyRsPanel.app" "$tmp/panel"
mkdir "$out/UKeyRsPanel.app"
touch "$out/UKeyRsPanel.app/marker"
if build; then exit 1; fi
[[ -f "$out/UKeyRsPanel.app/marker" && -x "$out/UKeyRs.app/Contents/MacOS/UKeyRs" ]]
mv "$out/UKeyRsPanel.app" "$tmp/foreign"
ln -s "$tmp/panel" "$out/UKeyRsPanel.app"
if build; then exit 1; fi
[[ -L "$out/UKeyRsPanel.app" && -x "$tmp/panel/Contents/MacOS/ukeyrs" ]]

export HOME="$tmp/home"
installed="$HOME/Library/Input Methods/UKeyRs.app"
mkdir -p "$installed/stage"
touch "$installed/stage/marker"
ln -s "$installed" "$tmp/alias"
expect_trial_refusal() {
    local reason="$1"
    shift
    if bash "$root/tools/package/macos/build_trial_app.sh" --skip-build \
        --sign-identity invalid-test-identity "$@" > "$tmp/log" 2>&1; then
        exit 1
    fi
    grep -Fq "$reason" "$tmp/log"
    [[ -f "$installed/stage/marker" ]]
}
for dir in "$installed" "$installed/stage" "$tmp/alias/stage" "${installed%/*}"; do
    expect_trial_refusal 'output directory overlaps' --output-dir "$dir"
done
expect_trial_refusal 'refusing to replace' --output-dir "$tmp/build"
expect_trial_refusal 'refusing to replace' --uninstall
