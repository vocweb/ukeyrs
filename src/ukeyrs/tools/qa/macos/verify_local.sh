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
PLIST="$BUNDLE/Contents/Info.plist"
plutil -lint "$PLIST"
plutil -p "$PLIST" | grep -E 'CFBundleIdentifier|CFBundleShortVersionString|InputMethodConnectionName|InputMethodServerControllerClass|TISInputSourceID|LSUIElement|tsInputMethodIconFileKey'

assert_plist_string() {
    local keypath="$1"
    local expected="$2"
    local actual
    actual="$(plutil -extract "$keypath" raw -o - "$PLIST" 2>/dev/null)" || {
        echo "missing plist key: $keypath" >&2
        exit 1
    }
    if [[ "$actual" != "$expected" ]]; then
        echo "unexpected $keypath: got '$actual', expected '$expected'" >&2
        exit 1
    fi
}

assert_plist_string CFBundleIdentifier "com.vocweb.ukeyrs"
assert_plist_string InputMethodConnectionName "com.vocweb.ukeyrs_Connection"
assert_plist_string InputMethodServerControllerClass "UKeyRsInputController"
assert_plist_string TISInputSourceID "com.vocweb.ukeyrs"
assert_plist_string LSUIElement "true"
MODE_ID="$(/usr/libexec/PlistBuddy -c 'Print :ComponentInputModeDict:tsInputModeListKey:com.vocweb.ukeyrs.vietnamese:TISInputSourceID' "$PLIST" 2>/dev/null)" || {
    echo "missing UKeyRs input mode in ComponentInputModeDict" >&2
    exit 1
}
if [[ "$MODE_ID" != "com.vocweb.ukeyrs.vietnamese" ]]; then
    echo "unexpected input mode ID: '$MODE_ID'" >&2
    exit 1
fi
for icon in UKeyRsTemplate.tiff UKeyRsTemplate@2x.tiff UKeyRsV.tiff UKeyRsV@2x.tiff UKeyRsE.tiff UKeyRsE@2x.tiff; do
    test -f "$BUNDLE/Contents/Resources/$icon" || {
        echo "missing icon resource: $icon" >&2
        exit 1
    }
done

test -x "$BUNDLE/Contents/MacOS/UKeyRs"
file "$BUNDLE/Contents/MacOS/UKeyRs"
echo "panel helper:"
if [[ -d "$BUNDLE/Contents/Resources/UKeyRsPanel.app" ]]; then
    plutil -lint "$BUNDLE/Contents/Resources/UKeyRsPanel.app/Contents/Info.plist"
    test -x "$BUNDLE/Contents/Resources/UKeyRsPanel.app/Contents/MacOS/ukeyrs"
    echo "present"
else
    echo "missing panel helper" >&2
    exit 1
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
