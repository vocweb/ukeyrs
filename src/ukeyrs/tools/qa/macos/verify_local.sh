#!/usr/bin/env bash
# ユーザー内容を収集せずに構築済み・インストール済みの UKeyRs IMK バンドルを検証します。
# Kiểm tra gói UKeyRs IMK đã dựng/cài đặt mà không thu thập nội dung người dùng.

set -euo pipefail

BUNDLE="${1:-$HOME/Library/Input Methods/UKeyRs.app}"
if [[ ! -d "$BUNDLE" ]]; then
    echo "bundle not found: $BUNDLE" >&2
    exit 1
fi

echo "== machine =="
sw_vers
uname -m

echo "== bundle =="
plutil -lint "$BUNDLE/Contents/Info.plist"
plutil -p "$BUNDLE/Contents/Info.plist" | grep -E 'CFBundleIdentifier|CFBundleShortVersionString|InputMethodConnectionName|InputMethodServerControllerClass|TISInputSourceID|LSUIElement|tsInputMethodIconFileKey'
test -x "$BUNDLE/Contents/MacOS/UKeyRs"
file "$BUNDLE/Contents/MacOS/UKeyRs"
echo "panel helper:"
if [[ -d "$BUNDLE/Contents/Resources/UKeyRsPanel.app" ]]; then
    plutil -lint "$BUNDLE/Contents/Resources/UKeyRsPanel.app/Contents/Info.plist"
    test -x "$BUNDLE/Contents/Resources/UKeyRsPanel.app/Contents/MacOS/ukeyrs"
    echo "present"
else
    echo "missing"
fi

echo "== signature =="
codesign --verify --deep --strict --verbose=2 "$BUNDLE"

echo "== privacy/permission keys =="
if plutil -p "$BUNDLE/Contents/Info.plist" | grep -Eq 'NSInputMonitoringUsageDescription|NSAccessibilityUsageDescription|NSAppleEventsUsageDescription'; then
    echo "unexpected permission usage description found" >&2
    exit 1
fi
echo "no extra permission usage descriptions"

echo "== forbidden API strings in non-comment sources =="
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
if grep -RIn --include='*.m' --include='*.h' --include='*.rs' \
    -E 'CGEventTap|CGEventPost|CGEventCreateKeyboardEvent|NSPasteboard|IsSecureEventInputEnabled' \
    "$ROOT/crates/ukeyrs-macos-ime/src" "$ROOT/crates/ukeyrs-macos-ime/native"; then
    echo "forbidden API token found" >&2
    exit 1
fi
echo "none"

echo "== done =="
