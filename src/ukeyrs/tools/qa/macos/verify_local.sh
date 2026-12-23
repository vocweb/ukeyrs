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

assert_plist_string CFBundleIdentifier "com.vocweb.inputmethod.ukeyrs"
assert_plist_string InputMethodConnectionName "com.vocweb.inputmethod.ukeyrs_Connection"
assert_plist_string InputMethodServerControllerClass "UKeyRsInputController"
assert_plist_string TISInputSourceID "com.vocweb.inputmethod.ukeyrs"
assert_plist_string LSUIElement "true"
MODE_ID="$(/usr/libexec/PlistBuddy -c 'Print :ComponentInputModeDict:tsInputModeListKey:com.vocweb.inputmethod.ukeyrs.vietnamese:TISInputSourceID' "$PLIST" 2>/dev/null)" || {
    echo "missing UKeyRs input mode in ComponentInputModeDict" >&2
    exit 1
}
if [[ "$MODE_ID" != "com.vocweb.inputmethod.ukeyrs.vietnamese" ]]; then
    echo "unexpected input mode ID: '$MODE_ID'" >&2
    exit 1
fi
REPERTOIRE="$(/usr/libexec/PlistBuddy -c 'Print :tsInputMethodCharacterRepertoireKey:0' "$PLIST" 2>/dev/null)" || {
    echo "missing root tsInputMethodCharacterRepertoireKey" >&2
    exit 1
}
if [[ "$REPERTOIRE" != "Latn" ]]; then
    echo "unexpected repertoire: '$REPERTOIRE'" >&2
    exit 1
fi
MODE_SCRIPT="$(/usr/libexec/PlistBuddy -c 'Print :ComponentInputModeDict:tsInputModeListKey:com.vocweb.inputmethod.ukeyrs.vietnamese:tsInputModeScriptKey' "$PLIST" 2>/dev/null)" || {
    echo "missing input mode script key" >&2
    exit 1
}
if [[ "$MODE_SCRIPT" != "smUnicodeScript" ]]; then
    echo "unexpected input mode script key: '$MODE_SCRIPT'" >&2
    exit 1
fi
STRINGS_FILE="$BUNDLE/Contents/Resources/en.lproj/InfoPlist.strings"
if ! grep -q '"com.vocweb.inputmethod.ukeyrs.vietnamese"' "$STRINGS_FILE" 2>/dev/null; then
    echo "missing localized input mode name in $STRINGS_FILE" >&2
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
SIGN_DETAILS="$(codesign -dv --verbose=4 "$BUNDLE/Contents/MacOS/UKeyRs" 2>&1 || true)"
if printf '%s\n' "$SIGN_DETAILS" | grep -q '^Signature=adhoc'; then
    # ad-hoc はローカル試用向けで、配布時は codesigning identity を使います。
    # Ad-hoc dành cho thử nghiệm cục bộ; bản phát hành nên dùng codesigning identity.
    echo "warning: bundle is ad-hoc signed (local trial only; use --sign-identity for distribution)"
    echo "current TIS discovery (read-only):"
    if [[ -x "$(dirname "$0")/check_input_source.sh" ]]; then
        bash "$(dirname "$0")/check_input_source.sh" "$BUNDLE" || true
    fi
fi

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
