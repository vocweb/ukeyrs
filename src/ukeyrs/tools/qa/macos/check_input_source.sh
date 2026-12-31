#!/usr/bin/env bash
# TIS の登録状態を読み取り専用で確認します。
# Kiểm tra trạng thái đăng ký TIS ở chế độ chỉ đọc.

set -euo pipefail

usage() {
    cat <<'EOF'
Usage: check_input_source.sh [bundle-path]

Read-only check of TIS input-source discovery. Prints only identifiers and
property flags; does not change input sources or capture text.

Arguments:
  bundle-path   UKeyRs input-method bundle path
                (default: ~/Library/Input Methods/UKeyRs.app)

Exit status:
  0 when at least one UKeyRs input source is listed by TIS, 1 otherwise.
EOF
}

case "${1:-}" in
    -h|--help)
        usage
        exit 0
        ;;
esac

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "check_input_source.sh only runs on macOS" >&2
    exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROBE_SOURCE="$SCRIPT_DIR/check_tis.m"
BUNDLE="${1:-$HOME/Library/Input Methods/UKeyRs.app}"

if [[ ! -f "$PROBE_SOURCE" ]]; then
    echo "missing probe source: $PROBE_SOURCE" >&2
    exit 1
fi

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/ukeyrs-tis.XXXXXX")"
cleanup() {
    rm -rf "$WORK_DIR"
}
trap cleanup EXIT

clang -fobjc-arc -Wall -Wextra -Werror \
    -framework Foundation -framework Carbon \
    "$PROBE_SOURCE" -o "$WORK_DIR/check_tis"

"$WORK_DIR/check_tis" "$BUNDLE"
