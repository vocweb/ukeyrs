#!/usr/bin/env bash
# macOS のプレビュー版を現在のアカウントへ入れ、他の入力方式には触れない。
# Cài bản xem trước macOS cho tài khoản hiện tại, không đụng tới bộ gõ khác.
set -euo pipefail

# 展開したディレクトリ（UKeyRs.app と UKeyRsPanel.app を含む）で実行する。
# Chạy trong thư mục giải nén chứa UKeyRs.app và UKeyRsPanel.app.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SOURCE_APP="$SCRIPT_DIR/UKeyRs.app"
LABEL="com.vocweb.inputmethod.ukeyrs"
INSTALL_ROOT="$HOME/Library/Input Methods"
INSTALLED_APP="$INSTALL_ROOT/UKeyRs.app"
INSTALLED_EXEC="$INSTALLED_APP/Contents/MacOS/UKeyRs"
AGENTS_DIR="$HOME/Library/LaunchAgents"
AGENT_PLIST="$AGENTS_DIR/$LABEL.plist"

# 別アプリを消さないよう、識別子が一致するバンドルだけを置き換える。
# Chỉ thay bundle đúng định danh để tránh xóa nhầm ứng dụng khác.
if [[ ! -d "$SOURCE_APP" ]] || ! codesign --verify --strict \
    -R="identifier \"$LABEL\"" "$SOURCE_APP" 2>/dev/null; then
    echo "missing or invalid UKeyRs.app next to this script" >&2
    exit 1
fi

if [[ ! -d "$SCRIPT_DIR/UKeyRsPanel.app" ]]; then
    echo "missing UKeyRsPanel.app next to this script" >&2
    exit 1
fi

# インストール済みのバンドルが識別子の一致しない別物なら削除しない。
# Không xóa bản đang cài nếu nó không phải bundle đúng định danh.
if [[ -e "$INSTALLED_APP" || -L "$INSTALLED_APP" ]]; then
    if [[ -L "$INSTALLED_APP" || ! -d "$INSTALLED_APP" ]] || ! codesign --verify --strict \
        -R="identifier \"$LABEL\"" "$INSTALLED_APP" 2>/dev/null; then
        echo "refusing to replace unrecognized installed bundle: $INSTALLED_APP" >&2
        exit 1
    fi
fi

mkdir -p "$INSTALL_ROOT" "$AGENTS_DIR"
# 差し替え前に実行中の版を止め、削除済みファイルを指すプロセスを残さない。
# Dừng bản đang chạy trước khi thay bundle để không để tiến trình trỏ vào tệp đã xóa.
launchctl bootout "gui/$(id -u)/$LABEL" >/dev/null 2>&1 || true
pkill -f "$INSTALLED_EXEC" >/dev/null 2>&1 || true
for _ in $(seq 1 30); do
    pgrep -f "$INSTALLED_EXEC" >/dev/null 2>&1 || break
    sleep 0.1
done
rm -rf "$INSTALLED_APP"
cp -R "$SOURCE_APP" "$INSTALLED_APP"
chmod +x "$INSTALLED_EXEC"

# 再インストール後の ad-hoc 署名版を imklaunchagent が起動できるよう LaunchAgent を置く。
# LaunchAgent giúp bản ký ad-hoc được imklaunchagent khởi chạy sau khi cài lại.
cat > "$AGENT_PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>$LABEL</string>
    <key>ProgramArguments</key>
    <array>
        <string>$INSTALLED_EXEC</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
    </dict>
    <key>ProcessType</key>
    <string>Interactive</string>
    <key>LimitLoadToSessionType</key>
    <string>Aqua</string>
</dict>
</plist>
EOF
plutil -lint "$AGENT_PLIST" >/dev/null
launchctl bootstrap "gui/$(id -u)" "$AGENT_PLIST" \
    || echo "warning: could not load launch agent; imklaunchagent must launch UKeyRs on selection" >&2

# TIS の列挙キャッシュを消し、新しい入力ソースをメニューに出す。
# Dọn cache liệt kê TIS để nguồn nhập mới xuất hiện trong menu.
CACHE_DIR="$(getconf DARWIN_USER_CACHE_DIR 2>/dev/null || true)"
if [[ -n "$CACHE_DIR" ]]; then
    rm -f "$CACHE_DIR"/com.apple.IntlDataCache.le*
    rm -f "$CACHE_DIR"/com.apple.Keyboard-Settings.extension/com.apple.IntlDataCache.le* 2>/dev/null || true
fi
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [[ -x "$LSREGISTER" ]]; then
    "$LSREGISTER" -f "$INSTALLED_APP" >/dev/null 2>&1 || true
fi
if ! "$INSTALLED_EXEC" --register-input-source; then
    echo "warning: TISRegisterInputSource returned an error; UKeyRs may be absent from this session." >&2
fi
if command -v osascript >/dev/null 2>&1; then
    osascript -l JavaScript -e 'ObjC.import("AppKit"); $.NSPasteboard.pasteboardWithName("AppleInputSourcesInUIOrderPasteboard").clearContents;' >/dev/null 2>&1 || true
    pkill -x TextInputMenuAgent >/dev/null 2>&1 || true
fi
echo "installed: $INSTALLED_APP"
echo "Open System Settings > Keyboard > Input Sources, add UKeyRs and select it."
echo "If UKeyRs does not appear, log out and back in."
