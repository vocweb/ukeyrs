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

usage() {
    cat <<'EOF'
Usage: build_trial_app.sh [options]

Options:
  --no-install         Build bundles without copying into ~/Library/Input Methods
  --skip-build         Reuse existing cargo release artifacts
  --output-dir <dir>   Directory for staged UKeyRs.app / UKeyRsPanel.app
  -h, --help           Show this help
EOF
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
        --output-dir)
            if [[ $# -lt 2 ]]; then
                echo "missing value for --output-dir" >&2
                exit 2
            fi
            OUT_DIR="$2"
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

IMK_APP="$OUT_DIR/UKeyRs.app"
PANEL_APP="$OUT_DIR/UKeyRsPanel.app"
OBJ_DIR="$OUT_DIR/obj"
ICON_DIR="$OUT_DIR/icons"

mkdir -p "$OUT_DIR"
rm -rf "$IMK_APP" "$PANEL_APP" "$OBJ_DIR" "$ICON_DIR"
mkdir -p "$OBJ_DIR" "$ICON_DIR"
mkdir -p "$IMK_APP/Contents/MacOS" "$IMK_APP/Contents/Resources"
mkdir -p "$PANEL_APP/Contents/MacOS"

python3 "$ROOT/tools/package/macos/generate_icons.py" "$ICON_DIR"
cp "$ICON_DIR"/*.tiff "$IMK_APP/Contents/Resources/"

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

# Panel を先に、次に外側の Input Method bundle を ad-hoc 署名します。
# Ký panel trước, sau đó ký bundle Input Method bên ngoài bằng ad-hoc.
codesign --force --sign - --timestamp=none "$PANEL_APP"
mkdir -p "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/MacOS"
cp "$PANEL_APP/Contents/Info.plist" "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/Info.plist"
cp "$PANEL_APP/Contents/MacOS/ukeyrs" "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/MacOS/ukeyrs"
chmod +x "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/MacOS/ukeyrs"
echo "APPL????" > "$IMK_APP/Contents/Resources/UKeyRsPanel.app/Contents/PkgInfo"
codesign --force --sign - --timestamp=none "$IMK_APP/Contents/Resources/UKeyRsPanel.app"
codesign --force --deep --sign - --timestamp=none "$IMK_APP"

plutil -lint "$IMK_APP/Contents/Info.plist" >/dev/null
plutil -lint "$PANEL_APP/Contents/Info.plist" >/dev/null
codesign --verify --deep --strict "$IMK_APP"

BINARY_HASH="$(shasum -a 256 "$IMK_APP/Contents/MacOS/UKeyRs" | awk '{print $1}')"
echo "built: $IMK_APP"
echo "panel: $PANEL_APP"
echo "version: $VERSION ($BUILD_HASH, build $BUILD_NUMBER)"
echo "binary sha256: $BINARY_HASH"

if [[ "$INSTALL" -eq 1 ]]; then
    INSTALL_ROOT="$HOME/Library/Input Methods"
    mkdir -p "$INSTALL_ROOT"
    rm -rf "$INSTALL_ROOT/UKeyRs.app"
    cp -R "$IMK_APP" "$INSTALL_ROOT/UKeyRs.app"
    echo "installed: $INSTALL_ROOT/UKeyRs.app"
    echo "Open System Settings > Keyboard > Input Sources, add UKeyRs, then select it."
    echo "If UKeyRs is not listed immediately, log out and log in again (macOS input source cache)."
fi
