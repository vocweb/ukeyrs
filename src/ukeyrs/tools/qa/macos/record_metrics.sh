#!/usr/bin/env bash
# M2 の計測用に環境・表示・バンドル・プロセスの footprint を読み取り専用で出力します。
# In tham chiếu đo M2: chỉ đọc và in môi trường, màn hình, gói và footprint tiến trình.
# 入力内容やキーイベントは読み取りません。
# Không đọc nội dung nhập hay sự kiện phím.

set -euo pipefail

BUNDLE="${HOME}/Library/Input Methods/UKeyRs.app"
PID=""

usage() {
    cat <<'EOF'
Usage: record_metrics.sh [options]

Read-only sampler for M2 metrics evidence. Prints machine, display, bundle
metadata and (when a process exists or --pid is given) process footprint.

Options:
  --bundle <path>   UKeyRs input-method bundle (default: ~/Library/Input Methods/UKeyRs.app)
  --pid <pid>       Measure this process instead of locating the installed UKeyRs process
  -h, --help        Show this help
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --bundle)
            if [[ $# -lt 2 ]]; then
                echo "missing value for --bundle" >&2
                exit 2
            fi
            BUNDLE="$2"
            shift 2
            ;;
        --pid)
            if [[ $# -lt 2 ]]; then
                echo "missing value for --pid" >&2
                exit 2
            fi
            PID="$2"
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
    echo "record_metrics.sh only runs on macOS" >&2
    exit 1
fi

echo "== timestamp =="
date -u '+%Y-%m-%dT%H:%M:%SZ'

echo "== machine =="
sw_vers
uname -m
if [[ -n "$(sysctl -n machdep.cpu.brand_string 2>/dev/null || true)" ]]; then
    printf 'cpu: %s\n' "$(sysctl -n machdep.cpu.brand_string)"
fi
if [[ -n "$(sysctl -n hw.memsize 2>/dev/null || true)" ]]; then
    printf 'memory_bytes: %s\n' "$(sysctl -n hw.memsize)"
fi
printf 'uptime: %s\n' "$(uptime)"

echo "== display =="
system_profiler SPDisplaysDataType 2>/dev/null |
    grep -E 'Display Type:|Resolution:|Main Display:|Mirror:|Online:|Refresh Rate:|UI Looks like:' || true

echo "== bundle =="
if [[ -d "$BUNDLE" ]]; then
    echo "path: $BUNDLE"
    plutil -lint "$BUNDLE/Contents/Info.plist" >/dev/null
    printf 'version: %s\n' "$(plutil -extract CFBundleShortVersionString raw -o - "$BUNDLE/Contents/Info.plist" 2>/dev/null || echo unknown)"
    printf 'build: %s\n' "$(plutil -extract CFBundleVersion raw -o - "$BUNDLE/Contents/Info.plist" 2>/dev/null || echo unknown)"
    printf 'binary_sha256: %s\n' "$(shasum -a 256 "$BUNDLE/Contents/MacOS/UKeyRs" | awk '{print $1}')"
    codesign -dv --verbose=4 "$BUNDLE/Contents/MacOS/UKeyRs" 2>&1 |
        grep -E '^(Identifier|Signature|TeamIdentifier|Authority)=' || true
else
    echo "path: $BUNDLE (missing)"
fi

echo "== process =="
if [[ -z "$PID" ]]; then
    if [[ -d "$BUNDLE" ]]; then
        PID="$(pgrep -f "$BUNDLE/Contents/MacOS/UKeyRs" | head -n 1 || true)"
    fi
fi
if [[ -z "$PID" ]]; then
    echo "no UKeyRs process found (start the input source or pass --pid)"
elif ! ps -o pid,rss,vsz,lstart,etime,comm -p "$PID"; then
    echo "process $PID not found"
else
    if command -v footprint >/dev/null 2>&1; then
        echo "footprint:"
        footprint -p "$PID" 2>&1 |
            grep -E 'Footprint:|TOTAL[[:space:]]*$' || true
    fi
fi

echo "== end =="
