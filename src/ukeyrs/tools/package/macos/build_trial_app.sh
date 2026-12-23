#!/usr/bin/env bash
# UKeyRs の macOS InputMethodKit 試験バンドルと任意の GPUI パネルヘルパーを構築します。
# Dựng gói dùng thử UKeyRs InputMethodKit macOS và ứng dụng bảng điều khiển GPUI tùy chọn.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
NATIVE_DIR="$ROOT/crates/ukeyrs-macos-ime/native"
RESOURCE_DIR="$ROOT/crates/ukeyrs-macos-ime/resources"
INFO_TEMPLATE="$RESOURCE_DIR/Info.plist.template"
OUT_DIR="$ROOT/target/macos-trial"
INSTALL=1
BUILD=1
UNINSTALL=0
SIGN_IDENTITY="${UKEYRS_SIGN_IDENTITY:-}"
LAUNCH_AGENT_LABEL="com.vocweb.inputmethod.ukeyrs"
LAUNCH_AGENTS_DIR="$HOME/Library/LaunchAgents"
LAUNCH_AGENT_PLIST="$LAUNCH_AGENTS_DIR/$LAUNCH_AGENT_LABEL.plist"

usage() {
    cat <<'EOF'
Usage: build_trial_app.sh [options]

Options:
  --no-install            Build bundles without copying into ~/Library/Input Methods
  --skip-build            Reuse existing cargo release artifacts
  --uninstall             Stop/remove UKeyRs.app and its user LaunchAgent, then exit
  --output-dir <dir>      Stage apps here; only verified UKeyRs bundles are replaced
  --sign-identity <name>  Codesign identity for local trial (default: ad-hoc)
  -h, --help              Show this help

Environment:
  UKEYRS_SIGN_IDENTITY    Same as --sign-identity (flag wins)
EOF
}

stop_trial_launch_agent() {
    # ad-hoc 署名では再インストール後の imklaunchagent 起動が拒否されるため、常駐 LaunchAgent を外します。
    # Do ký ad-hoc khiến imklaunchagent từ chối khởi chạy sau khi cài lại nên gỡ LaunchAgent thường trú.
    if [[ -f "$LAUNCH_AGENT_PLIST" ]]; then
        launchctl bootout "gui/$(id -u)/$LAUNCH_AGENT_LABEL" >/dev/null 2>&1 || true
    fi
}

clear_input_menu_cache() {
    # 入力メニューは独自の並び順ペーストボードに古い一覧を保持することがあるため、その名前付きペーストボードだけを消して再構築させます。
    # Menu nhập có thể giữ danh sách cũ trong pasteboard thứ tự riêng; chỉ xóa pasteboard tên đó để buộc dựng lại, không đụng clipboard thường.
    if command -v osascript >/dev/null 2>&1; then
        osascript -l JavaScript -e 'ObjC.import("AppKit"); $.NSPasteboard.pasteboardWithName("AppleInputSourcesInUIOrderPasteboard").clearContents;' >/dev/null 2>&1 || true
        pkill -x TextInputMenuAgent >/dev/null 2>&1 || true
    fi
}

stop_installed_process() {
    local executable="$1"
    if pgrep -f "$executable" >/dev/null 2>&1; then
        # 実行中の旧バイナリを消したまま残さないよう、入れ替え・削除前に停止します。
        # Dừng tiến trình cũ trước khi thay hoặc xóa gói để không để tiến trình chạy bản đã bị xóa.
        echo "stopping running input method: $executable"
        pkill -f "$executable" || true
        for _ in $(seq 1 30); do
            pgrep -f "$executable" >/dev/null 2>&1 || break
            sleep 0.1
        done
    fi
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --no-install)
            INSTALL=0
            shift
            ;;
        --skip-build)
            BUILD=0
            shift
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        --output-dir)
            if [[ $# -lt 2 || -z "${2:-}" ]]; then
                echo "missing value for --output-dir" >&2
                exit 2
            fi
            OUT_DIR="$2"
            shift 2
            ;;
        --sign-identity)
            if [[ $# -lt 2 ]]; then
                echo "missing value for --sign-identity" >&2
                exit 2
            fi
            SIGN_IDENTITY="$2"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "build_trial_app.sh only runs on macOS" >&2
    exit 1
fi

if [[ -z "${HOME:-}" ]]; then
    echo "HOME is required" >&2
    exit 1
fi

check_output_bundle() {
    local path="$1" identifier="$2"
    if [[ ! -e "$path" && ! -L "$path" ]]; then
        return
    fi
    if [[ -L "$path" || ! -d "$path" ]] || ! codesign --verify --strict \
        -R="identifier \"$identifier\"" "$path" 2>/dev/null; then
        echo "refusing to replace unrecognized output: $path" >&2
        exit 1
    fi
}

INSTALL_ROOT="$HOME/Library/Input Methods"
INSTALLED_APP="$INSTALL_ROOT/UKeyRs.app"
INSTALLED_EXEC="$INSTALLED_APP/Contents/MacOS/UKeyRs"
if [[ "$UNINSTALL" -eq 1 ]]; then
    check_output_bundle "$INSTALLED_APP" "$LAUNCH_AGENT_LABEL"
    stop_trial_launch_agent
    if [[ -f "$LAUNCH_AGENT_PLIST" ]]; then
        rm -f "$LAUNCH_AGENT_PLIST"
        echo "removed launch agent: $LAUNCH_AGENT_PLIST"
    fi
    stop_installed_process "$INSTALLED_EXEC"
    if [[ -d "$INSTALLED_APP" ]]; then
        rm -rf "$INSTALLED_APP"
        echo "removed: $INSTALLED_APP"
    else
        echo "not installed: $INSTALLED_APP"
    fi
    echo "Select a system input source (for example ABC), remove UKeyRs from Input Sources if still listed, and log out/in if the menu keeps a stale entry."
    exit 0
fi

cd "$ROOT"

if [[ -n "${CARGO_TARGET_DIR:-}" && "${CARGO_TARGET_DIR}" != /* ]]; then
    CARGO_TARGET_DIR="$ROOT/$CARGO_TARGET_DIR"
fi
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
RELEASE_DIR="$TARGET_DIR/release"
if [[ "$OUT_DIR" != /* ]]; then
    OUT_DIR="$ROOT/$OUT_DIR"
fi

if [[ "$BUILD" -eq 1 ]]; then
    cargo build --release --locked -p ukeyrs-macos-ime
    cargo build --release --locked -p ukeyrs-ui --bin ukeyrs
fi

STATIC_LIB="$RELEASE_DIR/libukeyrs_macos_ime.a"
UI_BIN="$RELEASE_DIR/ukeyrs"
if [[ ! -f "$STATIC_LIB" ]]; then
    echo "missing static library: $STATIC_LIB" >&2
    exit 1
fi
if [[ ! -x "$UI_BIN" ]]; then
    echo "missing UI binary: $UI_BIN" >&2
    exit 1
fi

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
if [[ -z "$VERSION" ]]; then
    VERSION="0.1.0"
fi
BUILD_HASH="${UKEYRS_BUILD_HASH:-${GITHUB_SHA:-}}"
if [[ -n "$BUILD_HASH" ]]; then
    BUILD_HASH="${BUILD_HASH:0:12}"
else
    BUILD_HASH="$(git -C "$ROOT" rev-parse --short=12 HEAD 2>/dev/null || true)"
fi
if [[ -z "$BUILD_HASH" ]]; then
    BUILD_HASH="unknown"
fi
BUILD_NUMBER="$(git -C "$ROOT" rev-list --count HEAD 2>/dev/null || true)"
if [[ -z "$BUILD_NUMBER" ]]; then
    BUILD_NUMBER="1"
fi

mkdir -p "$OUT_DIR"
if [[ "$INSTALL" -eq 1 ]]; then
    # シンボリックリンク経由でも、置換時にビルド元が消えないようにします。
    # Kiểm tra cả đường dẫn qua liên kết để việc thay ứng dụng không xóa nguồn cài đặt.
    ancestor="$(cd "$OUT_DIR" && pwd -P)"
    while [[ -n "$ancestor" ]]; do
        if [[ "$ancestor" -ef "$INSTALLED_APP" || "$OUT_DIR" -ef "$INSTALL_ROOT" ]]; then
            echo "output directory overlaps the installed application" >&2
            exit 1
        fi
        ancestor="${ancestor%/*}"
    done
    check_output_bundle "$INSTALLED_APP" "$LAUNCH_AGENT_LABEL"
fi

# 出力先には別のプロジェクトのファイルもあるため、作業領域だけを後片付けします。
# Thư mục đầu ra có thể chứa dữ liệu dự án khác nên chỉ dọn vùng làm việc riêng.
WORK_DIR="$(mktemp -d "$OUT_DIR/.ukeyrs.XXXXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT
IMK_APP="$WORK_DIR/UKeyRs.app"
PANEL_APP="$WORK_DIR/UKeyRsPanel.app"
OBJ_DIR="$WORK_DIR/obj"
ICON_DIR="$WORK_DIR/icons"
mkdir -p "$OBJ_DIR" "$ICON_DIR"
mkdir -p "$IMK_APP/Contents/MacOS" "$IMK_APP/Contents/Resources"
mkdir -p "$PANEL_APP/Contents/MacOS"

python3 "$ROOT/tools/package/macos/generate_icons.py" "$ICON_DIR"
cp "$ICON_DIR"/*.tiff "$IMK_APP/Contents/Resources/"
# TIS とメニューが入力モード名を表示できるよう、InfoPlist.strings を配置します。
# Đặt InfoPlist.strings để TIS và menu hiển thị tên chế độ gõ thay vì mã ID.
mkdir -p "$IMK_APP/Contents/Resources/en.lproj"
cp "$RESOURCE_DIR/InfoPlist.strings" "$IMK_APP/Contents/Resources/en.lproj/InfoPlist.strings"

sed \
    -e "s/__VERSION__/$VERSION/g" \
    -e "s/__BUILD_NUMBER__/$BUILD_NUMBER/g" \
    "$INFO_TEMPLATE" > "$IMK_APP/Contents/Info.plist"
if grep -Eq '__[A-Z_]+__' "$IMK_APP/Contents/Info.plist"; then
    echo "unreplaced placeholder remains in Info.plist" >&2
    exit 1
fi

cat > "$PANEL_APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>UKeyRs</string>
    <key>CFBundleExecutable</key>
    <string>ukeyrs</string>
    <key>CFBundleIdentifier</key>
    <string>com.vocweb.ukeyrs.panel</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>UKeyRs</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleVersion</key>
    <string>$BUILD_NUMBER</string>
    <key>LSMinimumSystemVersion</key>
    <string>15.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
</dict>
</plist>
EOF

echo "APPL????" > "$IMK_APP/Contents/PkgInfo"
echo "APPL????" > "$PANEL_APP/Contents/PkgInfo"
cp "$UI_BIN" "$PANEL_APP/Contents/MacOS/ukeyrs"
chmod +x "$PANEL_APP/Contents/MacOS/ukeyrs"

clang -fobjc-arc -fmodules -mmacosx-version-min=15.0 -Wall -Wextra \
    -Wno-unused-parameter -I"$NATIVE_DIR" \
    -c "$NATIVE_DIR/UKeyRsInputController.m" -o "$OBJ_DIR/UKeyRsInputController.o"
clang -fobjc-arc -fmodules -mmacosx-version-min=15.0 -Wall -Wextra \
    -Wno-unused-parameter -I"$NATIVE_DIR" \
    -c "$NATIVE_DIR/UKeyRsServer.m" -o "$OBJ_DIR/UKeyRsServer.o"
clang -mmacosx-version-min=15.0 \
    -o "$IMK_APP/Contents/MacOS/UKeyRs" \
    "$OBJ_DIR/UKeyRsInputController.o" \
    "$OBJ_DIR/UKeyRsServer.o" \
    "$STATIC_LIB" \
    -framework Cocoa \
    -framework InputMethodKit \
    -framework Carbon \
    -framework CoreFoundation \
    -framework Security \
    -lpthread -lm -liconv
chmod +x "$IMK_APP/Contents/MacOS/UKeyRs"

# Panel を先に、次に外側の Input Method bundle を署名します。
# Ký panel trước, sau đó ký bundle Input Method bên ngoài.
SIGN_ID="${SIGN_IDENTITY:--}"
if [[ -n "$SIGN_IDENTITY" ]]; then
    echo "signing identity: $SIGN_IDENTITY"
else
    echo "signing: ad-hoc"
    # ad-hoc はローカル試用向けで、配布時は codesigning identity を使います。
    # Ad-hoc dành cho thử nghiệm cục bộ; bản phát hành nên dùng codesigning identity.
    echo "note: ad-hoc signing is for local trial only; pass --sign-identity <identity> for distribution." >&2
fi
codesign --force --sign "$SIGN_ID" --timestamp=none "$PANEL_APP"
mkdir -p "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/MacOS"
cp "$PANEL_APP/Contents/Info.plist" "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/Info.plist"
cp "$PANEL_APP/Contents/MacOS/ukeyrs" "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/MacOS/ukeyrs"
chmod +x "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/MacOS/ukeyrs"
echo "APPL????" > "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/PkgInfo"
codesign --force --sign "$SIGN_ID" --timestamp=none "$IMK_APP/Contents/Resources/UKeyRsPanel.app"
codesign --force --deep --sign "$SIGN_ID" --timestamp=none "$IMK_APP"

plutil -lint "$IMK_APP/Contents/Info.plist" >/dev/null
plutil -lint "$PANEL_APP/Contents/Info.plist" >/dev/null
codesign --verify --deep --strict "$IMK_APP"

check_output_bundle "$OUT_DIR/UKeyRs.app" "$LAUNCH_AGENT_LABEL"
check_output_bundle "$OUT_DIR/UKeyRsPanel.app" "com.vocweb.ukeyrs.panel"
rm -rf "$OUT_DIR/UKeyRs.app" "$OUT_DIR/UKeyRsPanel.app"
mv "$IMK_APP" "$PANEL_APP" "$OUT_DIR/"
IMK_APP="$OUT_DIR/UKeyRs.app"
PANEL_APP="$OUT_DIR/UKeyRsPanel.app"

BINARY_HASH="$(shasum -a 256 "$IMK_APP/Contents/MacOS/UKeyRs" | awk '{print $1}')"
echo "built: $IMK_APP"
echo "panel: $PANEL_APP"
echo "version: $VERSION ($BUILD_HASH, build $BUILD_NUMBER)"
echo "binary sha256: $BINARY_HASH"

if [[ "$INSTALL" -eq 1 ]]; then
    stop_trial_launch_agent
    stop_installed_process "$INSTALLED_EXEC"
    mkdir -p "$INSTALL_ROOT"
    rm -rf "$INSTALLED_APP"
    cp -R "$IMK_APP" "$INSTALLED_APP"
    echo "installed: $INSTALLED_APP"
    mkdir -p "$LAUNCH_AGENTS_DIR"
    # MachServices を宣言せず、バイナリ自身の IMKServer 登録に任せます。
    # Không khai báo MachServices để IMKServer trong binary tự đăng ký dịch vụ.
    cat > "$LAUNCH_AGENT_PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>$LAUNCH_AGENT_LABEL</string>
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
    plutil -lint "$LAUNCH_AGENT_PLIST" >/dev/null
    if launchctl bootstrap "gui/$(id -u)" "$LAUNCH_AGENT_PLIST"; then
        echo "loaded launch agent: $LAUNCH_AGENT_PLIST"
    else
        echo "warning: could not load launch agent; imklaunchagent must launch UKeyRs on selection" >&2
    fi
    for _ in $(seq 1 30); do
        if pgrep -f "$INSTALLED_EXEC" >/dev/null 2>&1; then
            break
        fi
        sleep 0.1
    done
    if pgrep -f "$INSTALLED_EXEC" >/dev/null 2>&1; then
        echo "running: $(pgrep -f "$INSTALLED_EXEC" | head -n 1)"
    else
        echo "warning: UKeyRs is not running after launch agent load" >&2
    fi
    for _ in $(seq 1 50); do
        if launchctl print "gui/$(id -u)" 2>/dev/null | grep -q 'com.vocweb.inputmethod.ukeyrs_Connection'; then
            break
        fi
        sleep 0.1
    done
    CACHE_DIR="$(getconf DARWIN_USER_CACHE_DIR 2>/dev/null || true)"
    if [[ -n "$CACHE_DIR" ]]; then
        # TIS の列挙キャッシュを消してから登録・再列挙します。
        # Xóa cache liệt kê TIS trước khi đăng ký và liệt kê lại.
        rm -f "$CACHE_DIR"/com.apple.IntlDataCache.le*
        rm -f "$CACHE_DIR"/com.apple.Keyboard-Settings.extension/com.apple.IntlDataCache.le* 2>/dev/null || true
    fi
    LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
    if [[ -x "$LSREGISTER" ]]; then
        # 置換直後の LaunchServices レコードを更新してから TIS 登録を依頼します。
        # Làm mới bản ghi LaunchServices sau khi thay gói rồi mới yêu cầu TIS đăng ký.
        "$LSREGISTER" -f "$INSTALLED_APP" >/dev/null 2>&1 || true
    fi
    echo "registering input source (best effort):"
    if ! "$INSTALLED_EXEC" --register-input-source; then
        echo "warning: TISRegisterInputSource returned an error; UKeyRs may be absent from this session." >&2
    fi
    clear_input_menu_cache
    echo "Open System Settings > Keyboard > Input Sources, add UKeyRs, then select it."
    echo "If UKeyRs is still absent from the input menu, rerun this script or log out and in."
fi
