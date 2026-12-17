#!/usr/bin/env python3
"""Capture parity screenshots of the real GPUI gallery through the GPUI Kit driver.

Mỗi baseline chạy example component_gallery với feature driver, đặt logical
window size qua GPUI_KIT_DRIVER_SIZE, chọn section qua UKEYRS_GALLERY_SECTION,
gửi các lệnh wait/screenshot/find/quit qua stdin và lưu PNG + JSON reply.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORKSPACE_ROOT = HERE.parents[1]  # src/ukeyrs
REPO_ROOT = HERE.parents[3]  # repo root


NAME_RE = re.compile(r"^[A-Za-z0-9_-]+$")
SECTION_RE = re.compile(r"^[a-z0-9_]+$")
PROBE_RE = re.compile(r"^[A-Za-z0-9_.:-]+$")


def require_safe(value: object, pattern: re.Pattern[str], label: str) -> str:
    text = str(value)
    if not pattern.fullmatch(text):
        raise SystemExit(f"invalid {label}: {text!r}")
    return text


def require_single_line_path(path: Path) -> str:
    text = str(path)
    if not text or any(ord(ch) < 32 or ch == "\x7f" for ch in text):
        raise SystemExit(f"invalid screenshot path (control characters): {text!r}")
    return text


def quote_token(token: str) -> str:
    """Quote one driver protocol token using the driver's double-quote grammar."""
    return '"' + token.replace("\\", "\\\\").replace('"', '\\"') + '"'


def load_baselines(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    if data.get("schema") != 1:
        raise SystemExit(f"unsupported baselines schema in {path}: {data.get('schema')!r}")
    return data


def prepare_commands(baseline: dict, screenshot: Path) -> str:
    screenshot_text = require_single_line_path(screenshot)
    lines = [
        "# GPUI Kit driver capture",
        f"wait {int(baseline.get('settle_ms', 50))}",
        "frame 30",
        f"screenshot {quote_token(screenshot_text)}",
    ]
    for probe in baseline.get("probes", []):
        safe_probe = require_safe(probe, PROBE_RE, "probe id")
        lines.append(f"find id:{safe_probe}")
    lines.append("quit")
    return "\n".join(lines) + "\n"


def parse_replies(stdout: str) -> list[dict]:
    replies = []
    for line in stdout.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            replies.append(json.loads(line))
        except json.JSONDecodeError:
            replies.append({"ok": False, "raw": line})
    return replies


def capture_one(baseline: dict, out_dir: Path, binary: str | None) -> dict:
    name = require_safe(baseline["name"], NAME_RE, "baseline name")
    section = require_safe(baseline["section"], SECTION_RE, "section")
    width, height = baseline["logical_size"]
    if not (isinstance(width, (int, float)) and isinstance(height, (int, float))):
        raise SystemExit(f"invalid logical_size for {name}: {baseline['logical_size']!r}")
    if width <= 0 or height <= 0:
        raise SystemExit(f"non-positive logical_size for {name}: {baseline['logical_size']!r}")
    screenshot = (out_dir / f"{name}.png").resolve()
    screenshot.parent.mkdir(parents=True, exist_ok=True)
    if screenshot.exists():
        screenshot.unlink()

    env = os.environ.copy()
    env.update(
        {
            "GPUI_KIT_DRIVER": "stdin",
            "GPUI_KIT_DRIVER_SIZE": f"{width}x{height}",
            "UKEYRS_GALLERY_SECTION": section,
            "RUST_BACKTRACE": "1",
        }
    )
    if binary:
        cmd = [binary]
    else:
        cmd = [
            "cargo",
            "run",
            "-q",
            "-p",
            "ukeyrs-ui",
            "--example",
            "component_gallery",
            "--features",
            "driver",
            "--offline",
        ]
    commands = prepare_commands(baseline, screenshot)
    started = time.time()
    proc = subprocess.run(
        cmd,
        cwd=WORKSPACE_ROOT,
        env=env,
        input=commands,
        text=True,
        capture_output=True,
        timeout=180,
    )
    elapsed = round(time.time() - started, 3)
    replies = parse_replies(proc.stdout)
    if proc.returncode != 0:
        raise SystemExit(
            f"capture {name} failed (exit {proc.returncode})\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    screenshot_reply = next(
        (reply for reply in replies if reply.get("path") == str(screenshot)),
        None,
    )
    if not screenshot_reply or not screenshot_reply.get("ok"):
        raise SystemExit(
            f"capture {name}: driver did not return screenshot reply\n{proc.stdout}\n{proc.stderr}"
        )
    if not screenshot.exists():
        raise SystemExit(f"capture {name}: screenshot missing: {screenshot}")
    expected = (
        round(width * baseline.get("scale", 2)),
        round(height * baseline.get("scale", 2)),
    )
    actual = (screenshot_reply.get("width"), screenshot_reply.get("height"))
    if actual != expected:
        raise SystemExit(f"capture {name}: screenshot size {actual} != expected {expected}")

    probes = {}
    # Replies follow commands: wait (0), frame (1), screenshot (2), probes..., quit.
    probe_start = 3
    for probe_index, probe in enumerate(baseline.get("probes", [])):
        reply_index = probe_start + probe_index
        reply = replies[reply_index] if reply_index < len(replies) else None
        probes[probe] = reply
        if not reply or not reply.get("ok") or int(reply.get("count", 0)) < 1:
            raise SystemExit(
                f"capture {name}: structural probe {probe!r} did not find an element: {reply}"
            )
    record = {
        "name": name,
        "section": section,
        "logical_size": [width, height],
        "scale": baseline.get("scale", 2),
        "screenshot": str(screenshot),
        "driver_screenshot_reply": screenshot_reply,
        "driver_replies": replies,
        "probes": probes,
        "elapsed_seconds": elapsed,
        "command": cmd,
    }
    (out_dir / f"{name}.json").write_text(
        json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    return record



SAFE_SCREEN_NAME = re.compile(r"^[a-z0-9_-]+$")
SAFE_ELEMENT = re.compile(r"^[A-Za-z0-9_.:-]+$")


def load_screens(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    if data.get("schema") != 1:
        raise SystemExit(f"unsupported screens schema in {path}: {data.get('schema')!r}")
    return data


def prepare_screen_commands(screen: dict, screenshot: Path) -> str:
    commands = [c for c in screen.get("driver_commands", [])]
    lines = [
        "# GPUI Kit driver screen capture",
        f"wait {int(screen.get('settle_ms', 180))}",
        "frame 30",
    ]
    for command in commands:
        if not isinstance(command, str):
            raise SystemExit(f"invalid driver command: {command!r}")
        name, _, rest = command.partition(" ")
        if name == "click" and rest.startswith("id:"):
            element = require_safe(rest[3:], SAFE_ELEMENT, "click element")
            lines.append(f"click id:{element}")
        elif name == "key":
            require_safe(rest, SAFE_ELEMENT, "key sequence")
            lines.append(f"key {rest}")
        elif name == "wait":
            if not rest.isdigit():
                raise SystemExit(f"invalid wait command: {command!r}")
            lines.append(f"wait {rest}")
        elif name == "frame":
            if not rest.isdigit():
                raise SystemExit(f"invalid frame command: {command!r}")
            lines.append(f"frame {rest}")
        elif name == "move":
            parts = rest.split()
            if len(parts) != 2:
                raise SystemExit(f"invalid move command: {command!r}")
            for part in parts:
                try:
                    float(part)
                except ValueError as error:
                    raise SystemExit(f"invalid move coordinate {part!r}") from error
            lines.append(f"move {parts[0]} {parts[1]}")
        else:
            raise SystemExit(f"unsupported driver command: {command!r}")
    lines.extend(
        [
            "wait 100",
            "frame 10",
            f"screenshot {quote_token(require_single_line_path(screenshot))}",
        ]
    )
    for probe in screen.get("probes", []):
        selector = require_safe(probe, SAFE_ELEMENT, "probe selector")
        lines.append(f"find {selector}")
    lines.append("quit")
    return "\n".join(lines) + "\n"


def capture_screen(screen: dict, out_dir: Path, binary: str | None) -> dict:
    name = require_safe(screen["name"], SAFE_SCREEN_NAME, "screen name")
    width, height = screen["logical_size"]
    if not (isinstance(width, (int, float)) and isinstance(height, (int, float))):
        raise SystemExit(f"invalid logical_size for {name}: {screen['logical_size']!r}")
    if width <= 0 or height <= 0:
        raise SystemExit(f"non-positive logical_size for {name}: {screen['logical_size']!r}")
    scale = screen.get("scale", 2)
    screenshot = (out_dir / f"{name}.png").resolve()
    screenshot.parent.mkdir(parents=True, exist_ok=True)
    if screenshot.exists():
        screenshot.unlink()
    with tempfile.TemporaryDirectory(prefix="ukeyrs-capture-") as config_dir:
        env = os.environ.copy()
        env.update(
            {
                "GPUI_KIT_DRIVER": "stdin",
                "GPUI_KIT_DRIVER_SIZE": f"{width}x{height}",
                "UKEYRS_CONFIG_DIR": config_dir,
                "RUST_BACKTRACE": "1",
            }
        )
        for key, value in screen.get("env", {}).items():
            if not isinstance(key, str) or not isinstance(value, str):
                raise SystemExit(f"invalid env entry for {name}: {key!r}={value!r}")
            env[key] = value
        if binary:
            cmd = [binary]
        else:
            cmd = [
                "cargo",
                "run",
                "-q",
                "-p",
                "ukeyrs-ui",
                "--bin",
                "ukeyrs",
                "--features",
                "driver",
                "--offline",
            ]
        commands = prepare_screen_commands(screen, screenshot)
        started = time.time()
        proc = subprocess.run(
            cmd,
            cwd=WORKSPACE_ROOT,
            env=env,
            input=commands,
            text=True,
            capture_output=True,
            timeout=180,
        )
        elapsed = round(time.time() - started, 3)
    replies = parse_replies(proc.stdout)
    if proc.returncode != 0:
        raise SystemExit(
            f"capture screen {name} failed (exit {proc.returncode})\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    screenshot_reply = next(
        (reply for reply in replies if reply.get("path") == str(screenshot)),
        None,
    )
    if not screenshot_reply or not screenshot_reply.get("ok"):
        raise SystemExit(
            f"capture screen {name}: driver did not return screenshot reply\n{proc.stdout}\n{proc.stderr}"
        )
    if not screenshot.exists():
        raise SystemExit(f"capture screen {name}: screenshot missing: {screenshot}")
    expected = (round(width * scale), round(height * scale))
    actual = (screenshot_reply.get("width"), screenshot_reply.get("height"))
    if actual != expected:
        raise SystemExit(f"capture screen {name}: screenshot size {actual} != expected {expected}")
    probes = {}
    try:
        screenshot_index = replies.index(screenshot_reply)
    except ValueError:
        screenshot_index = -1
    for probe_index, probe in enumerate(screen.get("probes", [])):
        reply = (
            replies[screenshot_index + 1 + probe_index]
            if screenshot_index >= 0 and screenshot_index + 1 + probe_index < len(replies)
            else None
        )
        probes[probe] = reply
        if not reply or not reply.get("ok") or int(reply.get("count", 0)) < 1:
            raise SystemExit(
                f"capture screen {name}: probe {probe!r} did not find an element: {reply}"
            )
    record = {
        "name": name,
        "kind": "screen",
        "logical_size": [width, height],
        "scale": scale,
        "screenshot": str(screenshot),
        "driver_screenshot_reply": screenshot_reply,
        "driver_replies": replies,
        "probes": probes,
        "elapsed_seconds": elapsed,
        "env": screen.get("env", {}),
        "driver_commands": screen.get("driver_commands", []),
        "command": cmd,
    }
    (out_dir / f"{name}.json").write_text(
        json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    return record


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", default="target/visual/gallery", help="output directory")
    parser.add_argument("--baselines", default=str(HERE / "baselines.json"))
    parser.add_argument("--only", action="append", default=[], help="capture only this baseline name")
    parser.add_argument("--binary", help="prebuilt component_gallery binary (optional)")
    parser.add_argument("--list", action="store_true", help="list baselines and exit")
    parser.add_argument("--screens", default=str(HERE / "screens.json"), help="screen manifest")
    parser.add_argument("--screen", action="append", default=[], help="capture an app screen by name")
    args = parser.parse_args()

    if args.screen:
        screens_path = Path(args.screens).resolve()
        screens_data = load_screens(screens_path)
        selected_screens = [s for s in screens_data["screens"] if s["name"] in args.screen]
        missing = set(args.screen) - {s["name"] for s in selected_screens}
        if missing:
            raise SystemExit(f"unknown screen(s): {sorted(missing)}")
        out_dir = Path(args.out)
        if not out_dir.is_absolute():
            out_dir = (WORKSPACE_ROOT / out_dir).resolve()
        out_dir.mkdir(parents=True, exist_ok=True)
        binary = None
        if args.binary:
            binary_path = Path(args.binary).expanduser().resolve()
            if not binary_path.is_file():
                raise SystemExit(f"binary not found: {binary_path}")
            binary = str(binary_path)
        records = []
        for screen in selected_screens:
            record = capture_screen(screen, out_dir, binary)
            records.append(record)
            print(
                f"captured {screen['name']}: {record['driver_screenshot_reply'].get('width')}x"
                f"{record['driver_screenshot_reply'].get('height')} @{record['scale']}x "
                f"({record['elapsed_seconds']}s)"
            )
        manifest = {
            "schema": 1,
            "kind": "screens",
            "screens": str(screens_path),
            "captures": [
                {
                    "name": r["name"],
                    "image": str(Path(r["screenshot"]).name),
                    "logical_size": r["logical_size"],
                    "scale": r["scale"],
                    "env": r["env"],
                    "driver_commands": r["driver_commands"],
                    "probes": r["probes"],
                    "driver_screenshot_reply": r["driver_screenshot_reply"],
                }
                for r in records
            ],
        }
        (out_dir / "capture_manifest.json").write_text(
            json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        return 0

    baselines_path = Path(args.baselines).resolve()
    data = load_baselines(baselines_path)
    baselines = data["baselines"]
    if args.list:
        for baseline in baselines:
            print(baseline["name"])
        return 0
    selected = [b for b in baselines if not args.only or b["name"] in args.only]
    if not selected:
        raise SystemExit("no baselines selected")

    out_dir = Path(args.out)
    if not out_dir.is_absolute():
        out_dir = (WORKSPACE_ROOT / out_dir).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    binary = None
    if args.binary:
        binary_path = Path(args.binary).expanduser().resolve()
        if not binary_path.is_file():
            raise SystemExit(f"binary not found: {binary_path}")
        binary = str(binary_path)
    records = []
    for baseline in selected:
        record = capture_one(baseline, out_dir, binary)
        records.append(record)
        print(
            f"captured {baseline['name']}: {record['driver_screenshot_reply'].get('width')}x"
            f"{record['driver_screenshot_reply'].get('height')} @{record['scale']}x "
            f"({record['elapsed_seconds']}s)"
        )
    manifest = {
        "schema": 1,
        "baselines": str(baselines_path),
        "captures": [
            {
                "name": r["name"],
                "section": r["section"],
                "image": str(Path(r["screenshot"]).name),
                "logical_size": r["logical_size"],
                "scale": r["scale"],
                "driver_screenshot_reply": r["driver_screenshot_reply"],
            }
            for r in records
        ],
    }
    (out_dir / "capture_manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
