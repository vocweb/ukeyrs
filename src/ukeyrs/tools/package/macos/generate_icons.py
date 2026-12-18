#!/usr/bin/env python3
"""テンプレート V/E アイコンを生成します。
Tạo biểu tượng mẫu V/E cho gói IMK macOS chỉ bằng PNG thư viện chuẩn + sips.
"""

from __future__ import annotations

import math
import struct
import subprocess
import sys
import zlib
from pathlib import Path


def write_png(path: Path, width: int, height: int, pixels: list[list[int]]) -> None:
    raw = bytearray()
    for row in pixels:
        raw.append(0)
        for alpha in row:
            raw.extend((0, 0, 0, alpha))

    def chunk(kind: bytes, payload: bytes) -> bytes:
        return struct.pack(">I", len(payload)) + kind + payload + struct.pack(
            ">I", zlib.crc32(kind + payload) & 0xFFFFFFFF
        )

    data = b"\x89PNG\r\n\x1a\n"
    data += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    data += chunk(b"IEND", b"")
    path.write_bytes(data)


def stroke_segment(
    pixels: list[list[int]], width: int, height: int, x0: float, y0: float, x1: float, y1: float, radius: float
) -> None:
    min_x = max(0, int(math.floor(min(x0, x1) - radius)))
    max_x = min(width - 1, int(math.ceil(max(x0, x1) + radius)))
    min_y = max(0, int(math.floor(min(y0, y1) - radius)))
    max_y = min(height - 1, int(math.ceil(max(y0, y1) + radius)))
    dx = x1 - x0
    dy = y1 - y0
    length_sq = dx * dx + dy * dy
    for y in range(min_y, max_y + 1):
        for x in range(min_x, max_x + 1):
            px = x + 0.5
            py = y + 0.5
            if length_sq == 0:
                distance = math.hypot(px - x0, py - y0)
            else:
                t = max(0.0, min(1.0, ((px - x0) * dx + (py - y0) * dy) / length_sq))
                nearest_x = x0 + t * dx
                nearest_y = y0 + t * dy
                distance = math.hypot(px - nearest_x, py - nearest_y)
            if distance <= radius:
                coverage = max(0.0, min(1.0, radius + 0.5 - distance))
                pixels[y][x] = max(pixels[y][x], int(round(coverage * 255)))


def blank(size: int) -> list[list[int]]:
    return [[0 for _ in range(size)] for _ in range(size)]


def draw_v(size: int) -> list[list[int]]:
    pixels = blank(size)
    radius = max(1.0, size * 0.09)
    margin = size * 0.18
    mid = size * 0.5
    bottom = size - margin
    stroke_segment(pixels, size, size, margin, margin, mid, bottom, radius)
    stroke_segment(pixels, size, size, size - margin, margin, mid, bottom, radius)
    return pixels


def draw_e(size: int) -> list[list[int]]:
    pixels = blank(size)
    radius = max(1.0, size * 0.09)
    left = size * 0.24
    right = size * 0.78
    top = size * 0.2
    middle = size * 0.5
    bottom = size * 0.8
    stroke_segment(pixels, size, size, left, top, left, bottom, radius)
    stroke_segment(pixels, size, size, left, top, right, top, radius)
    stroke_segment(pixels, size, size, left, middle, right * 0.9, middle, radius)
    stroke_segment(pixels, size, size, left, bottom, right, bottom, radius)
    return pixels


def draw_combined(size: int) -> list[list[int]]:
    pixels = blank(size)
    radius = max(0.8, size * 0.055)
    top = size * 0.22
    bottom = size * 0.78
    # 左の V です。
    # Chữ V bên trái.
    v_left = size * 0.12
    v_mid = size * 0.31
    v_right = size * 0.48
    stroke_segment(pixels, size, size, v_left, top, v_mid, bottom, radius)
    stroke_segment(pixels, size, size, v_right, top, v_mid, bottom, radius)
    # 右の E です。
    # Chữ E bên phải.
    e_left = size * 0.58
    e_right = size * 0.88
    stroke_segment(pixels, size, size, e_left, top, e_left, bottom, radius)
    stroke_segment(pixels, size, size, e_left, top, e_right, top, radius)
    stroke_segment(pixels, size, size, e_left, size * 0.5, e_right * 0.95, size * 0.5, radius)
    stroke_segment(pixels, size, size, e_left, bottom, e_right, bottom, radius)
    return pixels


def png_to_tiff(png: Path, tiff: Path) -> None:
    subprocess.run(
        ["/usr/bin/sips", "-s", "format", "tiff", str(png), "--out", str(tiff)],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def emit_icon(out_dir: Path, name: str, pixels_for_size) -> None:
    for size, suffix in ((16, ""), (32, "@2x")):
        png_path = out_dir / f"{name}{suffix}.png"
        tiff_path = out_dir / f"{name}{suffix}.tiff"
        write_png(png_path, size, size, pixels_for_size(size))
        png_to_tiff(png_path, tiff_path)
        png_path.unlink()


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: generate_icons.py <output-dir>", file=sys.stderr)
        return 2
    out_dir = Path(sys.argv[1])
    out_dir.mkdir(parents=True, exist_ok=True)
    emit_icon(out_dir, "UKeyRsTemplate", draw_combined)
    emit_icon(out_dir, "UKeyRsV", draw_v)
    emit_icon(out_dir, "UKeyRsE", draw_e)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
