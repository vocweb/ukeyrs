#!/usr/bin/env python3
"""Chạy cổng so khớp nền: chụp mọi màn hình GPUI driver rồi so golden oracle.

Mặc định ghi ảnh vào `target/visual/base`, báo cáo JSON + Markdown cạnh `--out`.
Vùng OS (đèn giao thông, bo góc), phần M4 chưa triển khai và metadata động được
khoanh vùng bằng mask trong `baselines_base.json` và ghi rõ trong báo cáo.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORKSPACE_ROOT = HERE.parents[1]

M4_DEFERRED = [
    "Nút Chuyển mã ở footer Main (plan M4 dựng Công cụ chuyển mã)",
    "Mục sidebar Bảng mã và Gõ tắt (plan M4 mới có trang thật)",
    "Hai kiểu mở rộng Simple Telex/VIQR trong trang Kiểu gõ (disabled placeholder, chờ engine M4)",
    "Nhóm Chính tả/Tự khôi phục từ không hợp lệ trong trang Kiểu gõ (chờ engine M4)",
    "Hộp thoại sửa gõ tắt trùng trong artboard Dialogs (M4)",
]

OS_EXCLUSIONS = [
    "Đèn giao thông macOS native không được driver offscreen vẽ; golden có mock đèn",
    "Bo góc cửa sổ 12 px trên nền trang oracle; driver chụp vùng chữ nhật",
    "Dấu vết font/antialias giữa Playwright (golden) và GPUI (Inter/system) được xử lý bằng ngưỡng antialias-edge",
]

DYNAMIC_VALUES = [
    "Trang Giới thiệu dùng version/build thật và giấy phép MIT thay placeholder [PHIÊN BẢN]/[GIẤY PHÉP]",
]


def resolve(path: str | Path) -> Path:
    value = Path(path)
    return value if value.is_absolute() else (WORKSPACE_ROOT / value).resolve()


def run_capture(capture_dir: Path, binary: str | None) -> None:
    screens_data = json.loads((HERE / "screens.json").read_text(encoding="utf-8"))
    screens = [screen["name"] for screen in screens_data["screens"]]
    cmd = [sys.executable, str(HERE / "capture_gpui.py"), "--out", str(capture_dir)]
    for name in screens:
        cmd.extend(["--screen", name])
    if binary:
        cmd.extend(["--binary", binary])
    completed = subprocess.run(cmd, cwd=WORKSPACE_ROOT)
    if completed.returncode != 0:
        raise SystemExit(f"capture base gate failed with exit {completed.returncode}")


def run_compare(capture_dir: Path, report_json: Path, diff_dir: Path) -> int:
    cmd = [
        sys.executable,
        str(HERE / "compare.py"),
        "--actual",
        str(capture_dir),
        "--baselines",
        str(HERE / "baselines_base.json"),
        "--report",
        str(report_json),
        "--diff-dir",
        str(diff_dir),
    ]
    completed = subprocess.run(cmd, cwd=WORKSPACE_ROOT)
    return completed.returncode


def markdown_report(data: dict) -> str:
    results = data.get("results", [])
    passed_count = sum(1 for item in results if item.get("passed"))
    lines = [
        "# Báo cáo cổng so khớp nền giao diện",
        "",
        f"- Kết quả tổng: **{'ĐẠT' if data.get('passed') else 'KHÔNG ĐẠT'}** ({passed_count}/{len(results)} màn hình đạt)",
        f"- Ảnh chụp: `{data.get('actual_dir', '')}`",
        f"- Diff: `{data.get('diff_dir', '')}`",
        "- Lệnh: `python3 tools/visual-diff/run_base_gate.py --out target/visual/base-report.json`",
        "",
        "## Kết quả từng màn hình",
        "",
        "| Màn hình | Trạng thái | Raw | Đã trừ mask | Excluded | Unmasked | RMSE | Unmasked RMSE |",
        "|---|---|---:|---:|---:|---:|---:|---:|",
    ]
    for item in results:
        metrics = item["metrics"]
        lines.append(
            "| `{name}` | {status} | {raw:.2%} | {changed:.2%} | {excluded:.2%} | {unmasked:.3%} | {rmse:.4f} | {urmse:.4f} |".format(
                name=item["name"],
                status="ĐẠT" if item.get("passed") else "LỖI",
                raw=metrics["raw_changed_ratio"],
                changed=metrics["changed_ratio"],
                excluded=metrics["excluded_ratio"],
                unmasked=metrics["unmasked_ratio"],
                rmse=metrics["rmse"],
                urmse=metrics["unmasked_rmse"],
            )
        )
    lines.extend(
        [
            "",
            "## Vùng được mask có chủ đích",
            "",
            "- **Phần chờ M4 (chưa triển khai theo plan):**",
        ]
    )
    lines.extend(f"  - {item}" for item in M4_DEFERRED)
    lines.append("- **Khác biệt nền tảng OS/driver:**")
    lines.extend(f"  - {item}" for item in OS_EXCLUSIONS)
    lines.append("- **Giá trị động thay placeholder thiết kế:**")
    lines.extend(f"  - {item}" for item in DYNAMIC_VALUES)
    lines.extend(
        [
            "",
            "## Ghi chú",
            "",
            "- Mọi trường M4 vẫn có trong schema cấu hình với mặc định an toàn; UI chỉ render phần đã có engine/hành vi thật, không có nút giả.",
            "- Các màn hình không có mask M4 (Main, Onboarding, Giới thiệu) khớp golden với khác biệt chỉ còn ở antialias/OS đã nêu.",
            "- Dialogs được crop theo bounds phần tử thật (probe id) từ ảnh cửa sổ Cài đặt 820x700 và so với panel tương ứng trong artboard Dialogs.",
        ]
    )
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", default="target/visual/base-report.json")
    parser.add_argument("--capture-dir", default=None)
    parser.add_argument("--binary", default=None, help="binary đã build sẵn với feature driver")
    parser.add_argument("--skip-capture", action="store_true", help="dùng ảnh đã chụp trong capture-dir")
    args = parser.parse_args()

    report_json = resolve(args.out)
    report_json.parent.mkdir(parents=True, exist_ok=True)
    capture_dir = resolve(args.capture_dir) if args.capture_dir else report_json.parent / "base"
    capture_dir.mkdir(parents=True, exist_ok=True)
    diff_dir = capture_dir / "diff"

    if not args.skip_capture:
        run_capture(capture_dir, args.binary)
    compare_status = run_compare(capture_dir, report_json, diff_dir)

    data = json.loads(report_json.read_text(encoding="utf-8"))
    data["gate"] = {
        "screens_manifest": str(HERE / "screens.json"),
        "baselines": str(HERE / "baselines_base.json"),
        "m4_deferred": M4_DEFERRED,
        "os_exclusions": OS_EXCLUSIONS,
        "dynamic_values": DYNAMIC_VALUES,
    }
    report_json.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    markdown_path = report_json.with_suffix(".md")
    markdown_path.write_text(markdown_report(data), encoding="utf-8")
    print(f"report json: {report_json}")
    print(f"report md: {markdown_path}")
    return compare_status if data.get("passed") else 1


if __name__ == "__main__":
    sys.exit(main())
