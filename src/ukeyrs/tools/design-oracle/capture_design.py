#!/usr/bin/env python3
"""UKeyRs のデザイン書き出しを決定論的なブラウザ oracle として取得します。
Thu thập bản thiết kế UKeyRs thành oracle trình duyệt tất định bằng dữ liệu gốc đã ghim.
"""

from __future__ import annotations

import argparse
import functools
import hashlib
import http.server
import importlib.metadata
import json
import mimetypes
import platform
import posixpath
import re
import shutil
import socket
import sys
import threading
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path
from typing import Any

from playwright.sync_api import sync_playwright

PINNED_INTER_SHA256 = "29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031"
REQUIRED_ARTBOARDS = 13
DEFAULT_INTERNAME = "Inter-Variable.ttf"


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def png_size(data: bytes) -> tuple[int, int]:
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("captured screenshot is not a PNG")
    width = int.from_bytes(data[16:20], "big")
    height = int.from_bytes(data[20:24], "big")
    return width, height


def safe_extract_zip(zip_path: Path, target: Path) -> None:
    target.mkdir(parents=True, exist_ok=True)
    root = target.resolve()
    with zipfile.ZipFile(zip_path) as zf:
        for info in zf.infolist():
            dest = (target / info.filename).resolve()
            if not dest.is_relative_to(root):
                raise ValueError(f"zip entry escapes target: {info.filename}")
        zf.extractall(target)


def load_requirements(path: Path) -> tuple[str, str]:
    text = path.read_text(encoding="utf-8")
    playwright_version = ""
    chromium_revision = ""
    for line in text.splitlines():
        line = line.strip()
        if line.startswith("playwright=="):
            playwright_version = line.split("==", 1)[1]
        match = re.search(r"chromium-(\d+)", line)
        if match and not chromium_revision:
            chromium_revision = match.group(1)
    if not playwright_version or not chromium_revision:
        raise RuntimeError(f"requirements lock lacks playwright pin or chromium revision: {path}")
    return playwright_version, chromium_revision


def verify_fonts(fonts_dir: Path) -> dict[str, Any]:
    sums_path = fonts_dir / "SHA256SUMS"
    if not sums_path.exists():
        raise RuntimeError(f"missing font checksum file: {sums_path}")
    verified: dict[str, str] = {}
    for line in sums_path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        expected, name = line.split(None, 1)
        name = name.strip().lstrip("*")
        file_path = fonts_dir / name
        if not file_path.exists():
            raise RuntimeError(f"pinned font asset missing: {file_path}")
        actual = sha256_file(file_path)
        if actual != expected:
            raise RuntimeError(f"font checksum mismatch for {name}: {actual} != {expected}")
        verified[name] = actual
    inter_path = fonts_dir / DEFAULT_INTERNAME
    if verified.get(DEFAULT_INTERNAME) != PINNED_INTER_SHA256:
        raise RuntimeError("Inter font checksum does not match the hard-pinned SHA-256")
    return {"inter_file": inter_path.name, "inter_sha256": verified[DEFAULT_INTERNAME], "verified": verified}


class OracleHandler(http.server.BaseHTTPRequestHandler):
    server_version = "UKeyRsOracle/1"
    protocol_version = "HTTP/1.1"

    def __init__(
        self,
        *args: Any,
        design_dir: Path,
        variants_dir: Path,
        fonts_dir: Path,
        **kwargs: Any,
    ) -> None:
        self.design_dir = design_dir.resolve()
        self.variants_dir = variants_dir.resolve()
        self.fonts_dir = fonts_dir.resolve()
        super().__init__(*args, **kwargs)

    def log_message(self, format: str, *args: Any) -> None:
        return

    def _resolve_request(self, raw_path: str) -> Path | None:
        split = urllib.parse.urlsplit(raw_path)
        path = urllib.parse.unquote(split.path)
        if "\x00" in path:
            return None
        if path == "" or path == "/":
            return None
        if path.startswith("/__fonts/"):
            rel = path[len("/__fonts/") :]
            return self._safe_join(self.fonts_dir, rel)
        if path.startswith("/__variants/"):
            rel = path[len("/__variants/") :]
            if rel.startswith("_runtime/"):
                return self._safe_join(self.design_dir, rel)
            return self._safe_join(self.variants_dir, rel)
        return self._safe_join(self.design_dir, path.lstrip("/"))

    @staticmethod
    def _safe_join(base: Path, rel: str) -> Path | None:
        normalized = posixpath.normpath("/" + rel).lstrip("/")
        if normalized in ("", ".", "..") or normalized.startswith("../"):
            return None
        candidate = (base / normalized).resolve()
        if not candidate.is_relative_to(base):
            return None
        if not candidate.is_file():
            return None
        return candidate

    def do_HEAD(self) -> None:
        self._serve(send_body=False)

    def do_GET(self) -> None:
        self._serve(send_body=True)

    def _serve(self, send_body: bool) -> None:
        target = self._resolve_request(self.path)
        if target is None:
            self.send_error(404)
            return
        data = target.read_bytes()
        content_type, _ = mimetypes.guess_type(target.name)
        if target.suffix == ".html":
            content_type = "text/html; charset=utf-8"
        elif target.suffix == ".js":
            content_type = "text/javascript; charset=utf-8"
        elif target.suffix == ".ttf":
            content_type = "font/ttf"
        elif target.suffix == ".json":
            content_type = "application/json; charset=utf-8"
        self.send_response(200)
        self.send_header("Content-Type", content_type or "application/octet-stream")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        if send_body:
            self.wfile.write(data)


class OracleServer:
    def __init__(self, design_dir: Path, variants_dir: Path, fonts_dir: Path) -> None:
        handler = functools.partial(
            OracleHandler,
            design_dir=design_dir,
            variants_dir=variants_dir,
            fonts_dir=fonts_dir,
        )
        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        self.host = self.httpd.server_address[0]
        self.port = self.httpd.server_address[1]
        self.thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)

    def start(self) -> None:
        if self.host != "127.0.0.1":
            raise RuntimeError(f"server must bind 127.0.0.1, got {self.host}")
        self.thread.start()

    def stop(self) -> None:
        self.httpd.shutdown()
        self.httpd.server_close()
        self.thread.join(timeout=5)

    @property
    def base_url(self) -> str:
        return f"http://{self.host}:{self.port}"


def http_status(url: str) -> int:
    try:
        with urllib.request.urlopen(url, timeout=5) as response:
            return int(response.status)
    except urllib.error.HTTPError as err:
        return int(err.code)
    except Exception:
        return -1


def check_server_boundary(server: OracleServer) -> dict[str, Any]:
    bound_host = server.host
    bound_port = server.port
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.settimeout(2)
        sock.connect(("127.0.0.1", bound_port))
    root_status = http_status(f"{server.base_url}/")
    runtime_status = http_status(f"{server.base_url}/_runtime/react.js")
    outside_status = http_status(f"{server.base_url}/%2e%2e/%2e%2e/etc/passwd")
    if root_status not in (403, 404):
        raise RuntimeError(f"directory root must not be served, got HTTP {root_status}")
    if runtime_status != 200:
        raise RuntimeError(f"design runtime missing from local server, got HTTP {runtime_status}")
    if outside_status not in (403, 404):
        raise RuntimeError(f"server served outside its design root, got HTTP {outside_status}")
    return {
        "bind": bound_host,
        "port": "ephemeral",
        "directory_listing": False,
        "root_status": root_status,
        "outside_status": outside_status,
        "runtime_status": runtime_status,
    }


def create_variant(source_path: Path, variant_path: Path, overrides: dict[str, Any]) -> dict[str, Any]:
    original_bytes = source_path.read_bytes()
    original_sha = sha256_bytes(original_bytes)
    text = original_bytes.decode("utf-8")
    match = re.search(r"data-props=([\"'])(.*?)\1", text, re.S)
    if not match:
        raise RuntimeError(f"no data-props block found in {source_path.name}")
    quote = match.group(1)
    props = json.loads(match.group(2))
    for key, value in overrides.items():
        if key not in props or key.startswith("$"):
            raise RuntimeError(f"unknown override prop {key!r} in {source_path.name}")
        if not isinstance(props[key], dict) or "default" not in props[key]:
            raise RuntimeError(f"prop {key!r} in {source_path.name} has no default to override")
        props[key]["default"] = value
    encoded = json.dumps(props, ensure_ascii=False)
    if quote == '"':
        encoded = encoded.replace('"', "&quot;")
    updated = text[: match.start(2)] + encoded + text[match.end(2) :]
    variant_path.parent.mkdir(parents=True, exist_ok=True)
    variant_path.write_text(updated, encoding="utf-8")
    if source_path.read_bytes() != original_bytes:
        raise RuntimeError(f"original design file was modified: {source_path}")
    return {
        "original_file": source_path.name,
        "original_sha256": original_sha,
        "variant_file": f"__variants/{variant_path.name}",
        "overrides": overrides,
    }


def extract_i18n(design_dir: Path, artboards: list[dict[str, Any]]) -> dict[str, Any]:
    pages: dict[str, Any] = {}
    total_vi = total_en = 0
    for art in artboards:
        file_name = art["file"]
        text = (design_dir / file_name).read_text(encoding="utf-8")
        marker = "const L = "
        start = text.find(marker)
        if start < 0:
            raise RuntimeError(f"missing translation table in {file_name}")
        json_start = start + len(marker)
        decoder = json.JSONDecoder()
        raw, _ = decoder.raw_decode(text, json_start)
        locales: dict[str, Any] = {}
        for lang in ("vi", "en"):
            source = raw.get(lang, {})
            locales[lang] = {f"t.{key}": value for key, value in sorted(source.items())}
        used = sorted(set(re.findall(r"\{\{\s*t\.([A-Za-z0-9_]+)", text)))
        used_keys = [f"t.{key}" for key in used]
        missing = {
            lang: [key for key in used_keys if key not in locales[lang]]
            for lang in ("vi", "en")
        }
        if missing["vi"] or missing["en"]:
            raise RuntimeError(f"missing translations in {file_name}: {missing}")
        total_vi += len(locales["vi"])
        total_en += len(locales["en"])
        pages[file_name] = {
            "locales": locales,
            "used_keys": used_keys,
            "missing_keys": missing,
            "key_counts": {"vi": len(locales["vi"]), "en": len(locales["en"])},
        }
    return {
        "schema_version": 1,
        "pages": pages,
        "totals": {
            "pages": len(pages),
            "entries": {"vi": total_vi, "en": total_en},
        },
    }


def normalize_svg_shapes(svg: str) -> list[str]:
    shapes = []
    for match in re.finditer(r"<(path|circle|ellipse|line|polyline|polygon|rect)\b([^>]*)/?>", svg):
        tag = match.group(1)
        attrs = match.group(2)
        relevant = {}
        for key in ("d", "cx", "cy", "r", "x", "y", "width", "height", "x1", "y1", "x2", "y2", "points", "rx", "ry"):
            found = re.search(rf'\b{key}="([^"]*)"', attrs)
            if found:
                relevant[key] = found.group(1)
        shapes.append(f"{tag}:" + json.dumps(relevant, sort_keys=True, separators=(",", ":")))
    return shapes


def extract_inventory(design_dir: Path, artboards: list[dict[str, Any]]) -> dict[str, Any]:
    icons: dict[str, dict[str, Any]] = {}
    total_svg = 0
    declared_stacks: set[str] = set()
    for art in artboards:
        file_name = art["file"]
        text = (design_dir / file_name).read_text(encoding="utf-8")
        for match in re.finditer(r"<svg\b([^>]*)>(.*?)</svg>", text, re.S):
            attrs, inner = match.group(1), match.group(2)
            total_svg += 1
            shapes = normalize_svg_shapes(inner)
            signature = sha256_bytes("\n".join(shapes).encode("utf-8"))
            icon_id = f"icon-{signature[:12]}"
            entry = icons.setdefault(
                icon_id,
                {
                    "id": icon_id,
                    "signature": signature,
                    "shapes": shapes,
                    "pages": set(),
                    "occurrences": 0,
                    "sizes": set(),
                    "stroke_widths": set(),
                },
            )
            entry["pages"].add(file_name)
            entry["occurrences"] += 1
            width = re.search(r'\bwidth="([^"]*)"', attrs)
            height = re.search(r'\bheight="([^"]*)"', attrs)
            stroke = re.search(r'\bstroke-width="([^"]*)"', attrs)
            if width and height:
                entry["sizes"].add(f"{width.group(1)}x{height.group(1)}")
            if stroke:
                entry["stroke_widths"].add(stroke.group(1))
        for family in re.findall(r"font-family:\s*([^;\"}]+)", text):
            declared_stacks.add(family.strip())
    serialized_icons = []
    for icon_id in sorted(icons):
        entry = icons[icon_id]
        serialized_icons.append(
            {
                "id": icon_id,
                "signature": entry["signature"],
                "shapes": entry["shapes"],
                "pages": sorted(entry["pages"]),
                "occurrences": entry["occurrences"],
                "sizes": sorted(entry["sizes"]),
                "stroke_widths": sorted(entry["stroke_widths"]),
            }
        )
    return {
        "schema_version": 1,
        "icons": {
            "source_note": "Inline SVG icons exported from the design; Foundations declares Lucide (1.8px stroke, 13-16px controls, 20px lists).",
            "total_svg_elements": total_svg,
            "unique_signatures": len(serialized_icons),
            "icons": serialized_icons,
        },
        "declared_font_stacks": sorted(declared_stacks),
    }


def state_plans(artboards: list[dict[str, Any]]) -> dict[str, list[dict[str, Any]]]:
    plans: dict[str, list[dict[str, Any]]] = {}
    for art in artboards:
        file_name = art["file"]
        if file_name == "Main.dc.html":
            plans[file_name] = [
                {"name": "default", "activation": "initial", "actions": []},
                {
                    "name": "mode_e",
                    "activation": "interactive",
                    "actions": [{"type": "click_button", "text": "E"}],
                    "note": "Main V/E toggle: E direct typing mode",
                },
                {
                    "name": "lang_en",
                    "activation": "interactive",
                    "actions": [{"type": "click_button", "text": "EN"}],
                    "note": "Main VI/EN toggle",
                },
                {
                    "name": "mode_e_lang_en",
                    "activation": "interactive",
                    "actions": [{"type": "click_button", "text": "E"}, {"type": "click_button", "text": "EN"}],
                },
                {
                    "name": "source_inactive",
                    "activation": "prop_override",
                    "overrides": {"sourceActive": False},
                    "actions": [],
                    "note": "UI has no control for sourceActive=false; temporary copy changes data-props default only",
                },
                {
                    "name": "source_inactive_lang_en",
                    "activation": "prop_override",
                    "overrides": {"sourceActive": False, "lang": "en"},
                    "actions": [],
                    "note": "Combined inactive source and English prop defaults on a temporary copy",
                },
            ]
        elif file_name == "Onboarding.dc.html":
            states: list[dict[str, Any]] = []
            for step in range(1, 5):
                states.append(
                    {
                        "name": f"step_{step}",
                        "activation": "initial" if step == 1 else "interactive",
                        "actions": [{"type": "click_next", "count": step - 1}] if step > 1 else [],
                        "note": f"Onboarding step {step} of 4",
                    }
                )
            states.append(
                {
                    "name": "lang_en",
                    "activation": "prop_override",
                    "overrides": {"lang": "en"},
                    "actions": [],
                    "note": "Onboarding has no UI language toggle; temporary copy changes lang default only",
                }
            )
            plans[file_name] = states
        else:
            plans[file_name] = [
                {"name": "default", "activation": "initial", "actions": []},
                {
                    "name": "lang_en",
                    "activation": "prop_override",
                    "overrides": {"lang": "en"},
                    "actions": [],
                    "note": "UI does not expose a language toggle; temporary copy changes lang default only",
                },
            ]
    return plans


EXTRACT_STYLES_JS = r"""
() => {
  const props = [
    'backgroundColor','color','borderColor','borderWidth','borderStyle','borderRadius',
    'fontFamily','fontSize','fontWeight','lineHeight','letterSpacing',
    'paddingTop','paddingRight','paddingBottom','paddingLeft',
    'marginTop','marginRight','marginBottom','marginLeft','gap',
    'width','height','display','position','boxShadow','opacity','cursor',
    'textAlign','flexDirection','outlineColor','outlineWidth','outlineStyle'
  ];
  const pathOf = (el) => {
    const parts = [];
    let node = el;
    while (node && node.nodeType === 1 && node !== document.documentElement) {
      const tag = node.tagName.toLowerCase();
      let idx = 1;
      let sib = node;
      while ((sib = sib.previousElementSibling)) {
        if (sib.tagName.toLowerCase() === tag) idx += 1;
      }
      parts.unshift(`${tag}:nth-of-type(${idx})`);
      node = node.parentElement;
    }
    return parts.join(' > ');
  };
  const pick = (el) => {
    const cs = getComputedStyle(el);
    const rect = el.getBoundingClientRect();
    const out = {
      tag: el.tagName.toLowerCase(),
      selector: pathOf(el),
      text: (el.innerText || '').trim().slice(0, 120),
      rect: {x: +rect.x.toFixed(2), y: +rect.y.toFixed(2), width: +rect.width.toFixed(2), height: +rect.height.toFixed(2)},
    };
    for (const p of props) out[p] = cs[p];
    return out;
  };
  const interactive = new Set(['BUTTON','A','INPUT','TEXTAREA','SELECT']);
  const selected = [];
  const seen = new Set();
  for (const el of document.querySelectorAll('*')) {
    const tag = el.tagName;
    if (['SCRIPT','STYLE','PATH','SVG','CIRCLE','LINE','RECT','POLYLINE','POLYGON'].includes(tag)) continue;
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) continue;
    const cs = getComputedStyle(el);
    const hasOwnText = [...el.childNodes].some(n => n.nodeType === 3 && n.textContent.trim() !== '');
    const isControl = interactive.has(tag) || el.getAttribute('role') || cs.boxShadow !== 'none';
    if (!hasOwnText && !isControl) continue;
    const key = pathOf(el);
    if (seen.has(key)) continue;
    seen.add(key);
    selected.push(el);
    if (selected.length >= 450) break;
  }
  const elements = selected.map(pick);
  const focusables = [...document.querySelectorAll('button,a,input,textarea,select')].filter(el => {
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  });
  let focusProbe = null;
  if (focusables.length) {
    const el = focusables[0];
    const before = pick(el);
    el.focus();
    const after = pick(el);
    el.blur();
    focusProbe = {
      selector: before.selector,
      normal: {outlineColor: before.outlineColor, outlineWidth: before.outlineWidth, outlineStyle: before.outlineStyle, boxShadow: before.boxShadow},
      focus: {outlineColor: after.outlineColor, outlineWidth: after.outlineWidth, outlineStyle: after.outlineStyle, boxShadow: after.boxShadow},
    };
  }
  return {elements, focus_probe: focusProbe};
}
"""

WINDOW_PANELS_JS = r"""
() => {
  const out = [];
  for (const el of document.querySelectorAll('*')) {
    const cs = getComputedStyle(el);
    if (cs.boxShadow === 'none') continue;
    const rect = el.getBoundingClientRect();
    if (rect.width < 100 || rect.height < 50) continue;
    out.push({
      width: Math.round(rect.width),
      height: Math.round(rect.height),
      x: Math.round(rect.x),
      y: Math.round(rect.y),
      backgroundColor: cs.backgroundColor,
      borderRadius: cs.borderRadius,
      boxShadow: cs.boxShadow,
    });
  }
  return out;
}
"""

PLATFORM_FONTS_SELECTOR = "button, h1, h2, h3, p, label, a"


def collect_platform_fonts(cdp: Any, selector: str) -> dict[str, int]:
    doc = cdp.send("DOM.getDocument", {"depth": -1})
    res = cdp.send(
        "DOM.querySelectorAll",
        {"nodeId": doc["root"]["nodeId"], "selector": selector},
    )
    fonts: dict[str, int] = {}
    for node_id in res.get("nodeIds", [])[:60]:
        try:
            found = cdp.send("CSS.getPlatformFontsForNode", {"nodeId": node_id})
        except Exception:
            continue
        for font in found.get("fonts", []):
            family = font.get("familyName", "")
            if family:
                fonts[family] = fonts.get(family, 0) + int(font.get("glyphCount", 0))
    return fonts


def platform_fonts_for_page(cdp: Any) -> dict[str, int]:
    fonts = collect_platform_fonts(cdp, PLATFORM_FONTS_SELECTOR)
    if not fonts:
        fonts = collect_platform_fonts(cdp, "span, div")
    if not fonts:
        fonts = collect_platform_fonts(cdp, "body")
    return fonts


def validate_platform_fonts(fonts: dict[str, int], baseline: str, file_name: str) -> None:
    if not fonts:
        raise RuntimeError("no platform fonts observed by Chromium for text nodes")
    families = sorted(fonts)
    total_glyphs = sum(fonts.values())
    generic_fallbacks = ("Arial", "Helvetica", "Times", "DejaVu", "Liberation")
    bad_generic = [f for f in families if f.startswith(generic_fallbacks)]
    if bad_generic:
        raise RuntimeError(f"unexpected generic fallback font: {bad_generic}")
    if baseline == "macos-sf-pro":
        # 日本語の見本文字だけは macOS 標準の Hiragino を許可します。
        # Chỉ cho phép Hiragino cho ký tự mẫu tiếng Nhật trên macOS, không mở rộng cho văn bản chính.
        allowed_prefixes = (
            ".SF NS",
            "SF Pro",
            "SFNS",
            ".SF",
            ".Apple Symbols",
            ".Apple Color Emoji",
        )
        hiragino_names = {f for f in families if f.startswith((".Hiragino", "Hiragino"))}
        bad = [
            f
            for f in families
            if not f.startswith(allowed_prefixes) and f not in hiragino_names
        ]
        hiragino = {f: v for f, v in fonts.items() if f in hiragino_names}
        if hiragino and (file_name != "InputMenu.dc.html" or sum(hiragino.values()) > 2):
            bad.extend(sorted(hiragino))
        if "Inter" in families or any(f.startswith("Inter") for f in families):
            raise RuntimeError(f"macOS baseline must not use Inter: {families}")
        if bad:
            raise RuntimeError(f"macOS baseline requires SF Pro, but Chromium used: {families}")
        sf_glyphs = sum(v for k, v in fonts.items() if k.startswith((".SF NS", "SF Pro", "SFNS", ".SF")))
        if sf_glyphs <= 0 or sf_glyphs < total_glyphs * 0.9:
            raise RuntimeError(
                f"macOS baseline requires SF Pro to dominate text, got fonts={fonts}"
            )
    else:
        inter_glyphs = sum(v for k, v in fonts.items() if k == "Inter" or k.startswith("Inter"))
        if inter_glyphs <= 0 or inter_glyphs < total_glyphs * 0.9:
            raise RuntimeError(f"Inter baseline requires Inter to dominate text, got fonts={fonts}")


def click_button_by_text(page: Any, text: str) -> None:
    locator = page.locator("button")
    count = locator.count()
    for index in range(count):
        label = (locator.nth(index).inner_text() or "").strip()
        first_line = label.splitlines()[0].strip() if label else ""
        if first_line == text or label == text:
            locator.nth(index).click()
            page.wait_for_timeout(120)
            return
    labels = [(locator.nth(i).inner_text() or "").replace("\n", "\\n") for i in range(count)]
    raise RuntimeError(f"button with exact text {text!r} not found; buttons={labels}")


def click_next(page: Any) -> None:
    locator = page.locator("button").filter(has_text="Tiếp tục")
    if locator.count() == 0:
        raise RuntimeError("Onboarding next button not found")
    locator.first.click()
    page.wait_for_timeout(120)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--design", required=True, help="Extracted design directory or design zip")
    parser.add_argument("--out", default="docs/design/oracle", help="Output directory (ignored by git)")
    parser.add_argument(
        "--fonts",
        default=str(Path(__file__).resolve().parent / "fonts"),
        help="Pinned font directory",
    )
    parser.add_argument(
        "--requirements",
        default=str(Path(__file__).resolve().parent / "requirements.lock.txt"),
        help="Pinned Playwright requirements lock",
    )
    args = parser.parse_args()

    design_input = Path(args.design)
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    if design_input.suffix.lower() == ".zip":
        source_dir = out_dir / "src"
        safe_extract_zip(design_input, source_dir)
    else:
        source_dir = design_input.resolve()
    if not (source_dir / "canvas.json").exists():
        raise RuntimeError(f"canvas.json not found in design directory: {source_dir}")

    fonts_dir = Path(args.fonts).resolve()
    font_info = verify_fonts(fonts_dir)
    pw_expected, chromium_expected_rev = load_requirements(Path(args.requirements))
    pw_installed = importlib.metadata.version("playwright")
    if pw_installed != pw_expected:
        raise RuntimeError(f"Playwright version mismatch: installed {pw_installed}, pinned {pw_expected}")

    canvas = json.loads((source_dir / "canvas.json").read_text(encoding="utf-8"))
    artboards: list[dict[str, Any]] = canvas.get("artboards", [])
    if len(artboards) != REQUIRED_ARTBOARDS:
        raise RuntimeError(f"expected {REQUIRED_ARTBOARDS} artboards, found {len(artboards)}")
    design_files: dict[str, str] = {}
    for path in sorted(source_dir.rglob("*")):
        if path.is_file():
            design_files[path.relative_to(source_dir).as_posix()] = sha256_file(path)

    variants_dir = out_dir / "variants"
    golden_dir = out_dir / "golden"
    for stale in (variants_dir, golden_dir):
        if stale.exists():
            shutil.rmtree(stale)
    variants_dir.mkdir(parents=True)
    golden_dir.mkdir(parents=True)

    plans = state_plans(artboards)
    variant_records: dict[tuple[str, str], dict[str, Any]] = {}

    i18n_data = extract_i18n(source_dir, artboards)
    inventory = extract_inventory(source_dir, artboards)

    server = OracleServer(source_dir, variants_dir, fonts_dir)
    server.start()
    try:
        server_checks = check_server_boundary(server)
        baseline = "macos-sf-pro" if sys.platform == "darwin" else "inter"
        target_font = "SF Pro Text" if baseline == "macos-sf-pro" else "Inter"

        manifest: dict[str, Any] = {
            "schema_version": 1,
            "os": {
                "system": platform.system(),
                "release": platform.release(),
                "machine": platform.machine(),
                "platform": sys.platform,
            },
            "toolchain": {
                "python": platform.python_version(),
                "playwright": pw_installed,
                "chromium_revision": f"chromium-{chromium_expected_rev}",
                "chromium_version": None,
            },
            "font": {
                "baseline": baseline,
                "target_font": target_font,
                "inter_file": font_info["inter_file"],
                "inter_sha256": font_info["inter_sha256"],
                "verified_files": font_info["verified"],
                "baseline_policy": "macOS SF Pro system stack; Windows/Linux use bundled Inter; never cross-compare font baselines",
            },
            "server": server_checks,
            "network": {
                "allowed_origin": "http://127.0.0.1:<ephemeral>",
                "external_requests": "aborted",
                "blocked_hosts": [],
            },
            "source": {
                "design_input": args.design.replace("\\", "/"),
                "canvas_sha256": design_files["canvas.json"],
                "file_hashes": design_files,
            },
            "artboards": [],
        }

        computed_styles: dict[str, Any] = {"schema_version": 1, "pages": {}}
        blocked_hosts: set[str] = set()

        with sync_playwright() as pw:
            browser = pw.chromium.launch(headless=True)
            manifest["toolchain"]["chromium_version"] = browser.version
            executable_path = Path(pw.chromium.executable_path)
            if f"chromium-{chromium_expected_rev}" not in executable_path.as_posix():
                raise RuntimeError(
                    f"Chromium revision mismatch: expected chromium-{chromium_expected_rev}, got {executable_path}"
                )
            try:
                for art in artboards:
                    file_name = art["file"]
                    viewport = {"width": int(art["w"]), "height": int(art["h"])}
                    stem = file_name.removesuffix(".dc.html")
                    page_golden_dir = golden_dir / stem
                    page_golden_dir.mkdir(parents=True, exist_ok=True)
                    states_out: list[dict[str, Any]] = []
                    window_panels: list[dict[str, Any]] = []

                    for state in plans[file_name]:
                        state_name = state["name"]
                        overrides = state.get("overrides")
                        variant_info: dict[str, Any] | None = None
                        if overrides:
                            variant_name = f"{file_name}.{state_name}.dc.html"
                            variant_path = variants_dir / variant_name
                            variant_info = create_variant(source_dir / file_name, variant_path, overrides)
                            variant_records[(file_name, state_name)] = variant_info
                            start_url = f"{server.base_url}/__variants/{variant_name}"
                        else:
                            start_url = f"{server.base_url}/{file_name}"

                        context = browser.new_context(
                            viewport=viewport,
                            device_scale_factor=2,
                            color_scheme="dark",
                            locale="vi-VN",
                        )

                        base_origin = server.base_url

                        def route_handler(route: Any, _request: Any = None) -> None:
                            url = route.request.url
                            if url.startswith(base_origin + "/"):
                                route.continue_()
                            else:
                                parsed = urllib.parse.urlsplit(url)
                                blocked_hosts.add(parsed.netloc or url)
                                route.abort()

                        context.route("**/*", route_handler)
                        page = context.new_page()
                        page_errors: list[str] = []
                        console_errors: list[str] = []
                        page.on("pageerror", lambda err: page_errors.append(str(err)))
                        page.on(
                            "console",
                            lambda msg: console_errors.append(msg.text) if msg.type == "error" else None,
                        )
                        page.goto(start_url, wait_until="load", timeout=30000)
                        page.add_style_tag(
                            content=(
                                "@font-face { font-family: 'Inter'; "
                                f"src: url('{server.base_url}/__fonts/{DEFAULT_INTERNAME}') format('truetype'); "
                                "font-weight: 100 900; font-style: normal; font-display: block; }"
                            )
                        )
                        font_eval = page.evaluate(
                            """async (targetFont) => {
                                const loadedInter = await document.fonts.load('16px "Inter"');
                                await document.fonts.ready;
                                return {
                                    interLoadedFaces: loadedInter.length,
                                    checkInter: document.fonts.check('16px "Inter"'),
                                    checkTarget: document.fonts.check('16px "' + targetFont + '"'),
                                    status: document.fonts.status
                                };
                            }""",
                            target_font,
                        )
                        if font_eval["interLoadedFaces"] < 1:
                            raise RuntimeError(f"pinned Inter font failed to load on {file_name} {state_name}")
                        if not font_eval["checkInter"]:
                            raise RuntimeError(f"document.fonts.check failed for Inter on {file_name} {state_name}")
                        if not font_eval["checkTarget"]:
                            raise RuntimeError(
                                f"document.fonts.check failed for target font {target_font!r} on {file_name} {state_name}"
                            )
                        page.wait_for_timeout(150)

                        if state_name == "default" or (file_name == "Onboarding.dc.html" and state_name == "step_1"):
                            window_panels = page.evaluate(WINDOW_PANELS_JS)
                            if file_name in ("Main.dc.html",):
                                styles = page.evaluate(EXTRACT_STYLES_JS)
                                computed_styles["pages"][file_name] = styles
                        elif file_name == "Onboarding.dc.html" and state_name == "step_1":
                            pass

                        for action in state.get("actions", []):
                            if action["type"] == "click_button":
                                click_button_by_text(page, action["text"])
                            elif action["type"] == "click_next":
                                for _ in range(int(action.get("count", 1))):
                                    click_next(page)
                            else:
                                raise RuntimeError(f"unknown action: {action}")

                        # 静的ページは初期描画後に、操作ページは既定状態で計算スタイルを取得します。
                        # Trang tĩnh lấy style sau khi vẽ lần đầu, trang tương tác lấy ở trạng thái mặc định.
                        if file_name not in computed_styles["pages"] and state_name in ("default", "step_1"):
                            computed_styles["pages"][file_name] = page.evaluate(EXTRACT_STYLES_JS)
                        if not window_panels and state_name in ("default", "step_1"):
                            window_panels = page.evaluate(WINDOW_PANELS_JS)

                        cdp = context.new_cdp_session(page)
                        cdp.send("DOM.enable")
                        cdp.send("CSS.enable")
                        platform_fonts = platform_fonts_for_page(cdp)
                        validate_platform_fonts(platform_fonts, baseline, file_name)
                        cdp.detach()

                        if file_name == "Main.dc.html":
                            buttons = page.locator("button")
                            if buttons.count() < 2:
                                raise RuntimeError(f"Main V/E buttons missing in state {state_name}")
                            pressed = [
                                buttons.nth(0).get_attribute("aria-pressed"),
                                buttons.nth(1).get_attribute("aria-pressed"),
                            ]
                            expect_v = state_name in (
                                "default",
                                "lang_en",
                                "source_inactive",
                                "source_inactive_lang_en",
                            )
                            expected = ["true", "false"] if expect_v else ["false", "true"]
                            if pressed != expected:
                                raise RuntimeError(
                                    f"Main mode state mismatch for {state_name}: {pressed} != {expected}"
                                )
                            body_text = " ".join(page.inner_text("body").split())
                            if state_name == "source_inactive":
                                if "chưa được chọn làm nguồn nhập" not in body_text:
                                    raise RuntimeError("Main source_inactive banner did not render")
                            if state_name == "source_inactive_lang_en":
                                if "not the selected input source" not in body_text:
                                    raise RuntimeError("Main source_inactive_lang_en banner did not render")
                        if file_name == "Onboarding.dc.html" and state_name.startswith("step_"):
                            step = int(state_name.split("_", 1)[1])
                            body_text = " ".join(page.inner_text("body").split())
                            if f"Bước {step}/4" not in body_text:
                                raise RuntimeError(
                                    f"Onboarding state {state_name} did not render step {step}/4"
                                )

                        if page_errors:
                            raise RuntimeError(f"page errors on {file_name} {state_name}: {page_errors}")
                        unexpected_console = [msg for msg in console_errors if "ERR_FAILED" not in msg]
                        if unexpected_console:
                            raise RuntimeError(f"console errors on {file_name} {state_name}: {unexpected_console}")

                        screenshot_path = page_golden_dir / f"{state_name}.png"
                        png_bytes = page.screenshot(
                            path=str(screenshot_path),
                            type="png",
                            full_page=False,
                            animations="disabled",
                            caret="hide",
                        )
                        width, height = png_size(png_bytes)
                        if (width, height) != (viewport["width"] * 2, viewport["height"] * 2):
                            raise RuntimeError(
                                f"unexpected screenshot size for {file_name} {state_name}: {width}x{height}"
                            )
                        state_record: dict[str, Any] = {
                            "name": state_name,
                            "activation": state["activation"],
                            "note": state.get("note"),
                            "actions": state.get("actions", []),
                            "image": f"golden/{stem}/{state_name}.png",
                            "image_sha256": sha256_bytes(png_bytes),
                            "image_pixels": {"width": width, "height": height},
                            "viewport": {**viewport, "device_scale_factor": 2},
                            "props": state.get("overrides"),
                            "override": variant_info,
                            "fonts": {
                                "platform_families": platform_fonts,
                                "target_font": target_font,
                                "document_check": font_eval["checkTarget"],
                                "inter_loaded_faces": font_eval["interLoadedFaces"],
                            },
                        }
                        states_out.append(state_record)
                        context.close()

                    manifest["artboards"].append(
                        {
                            "file": file_name,
                            "title": art.get("title"),
                            "canvas_rect": {k: art[k] for k in ("x", "y", "w", "h")},
                            "window_panels": window_panels,
                            "states": states_out,
                        }
                    )
            finally:
                browser.close()

        manifest["network"]["blocked_hosts"] = sorted(blocked_hosts)
        if not blocked_hosts:
            raise RuntimeError("external font requests were not observed and blocked")
        if set(computed_styles["pages"]) != {art["file"] for art in artboards}:
            raise RuntimeError("computed styles do not cover every artboard")

        state_map: dict[str, Any] = {"schema_version": 1, "pages": {}}
        for art in artboards:
            file_name = art["file"]
            source_text = (source_dir / file_name).read_text(encoding="utf-8")
            onclicks = sorted(set(re.findall(r'onClick="\{\{ ([^}]*) \}\}"', source_text)))
            state_entries = []
            for state in plans[file_name]:
                entry = {
                    "name": state["name"],
                    "activation": state["activation"],
                    "note": state.get("note"),
                }
                if "overrides" in state:
                    entry["overrides"] = state["overrides"]
                state_entries.append(entry)
            state_map["pages"][file_name] = {
                "title": art.get("title"),
                "template_onclick_handlers": onclicks,
                "interactive": bool(onclicks),
                "states": state_entries,
            }
        if Path("docs/design/UKeyRs-project-design.zip").exists():
            manifest["source"]["design_zip_sha256"] = sha256_file(
                Path("docs/design/UKeyRs-project-design.zip")
            )

        (out_dir / "manifest.json").write_text(
            json.dumps(manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        (out_dir / "computed-styles.json").write_text(
            json.dumps(computed_styles, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        (out_dir / "i18n-source.json").write_text(
            json.dumps(i18n_data, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        (out_dir / "state-map.json").write_text(
            json.dumps(state_map, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )

        window_sizes = {
            item["file"]: item["window_panels"]
            for item in manifest["artboards"]
        }
        inventory["window_sizes"] = window_sizes
        inventory["fonts"] = {
            "baseline": baseline,
            "target_font": target_font,
            "platform_fonts_observed": sorted(
                {
                    family
                    for item in manifest["artboards"]
                    for st in item["states"]
                    for family in st["fonts"]["platform_families"]
                }
            ),
        }
        (out_dir / "inventory.json").write_text(
            json.dumps(inventory, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )

        summary = {
            "artboards": len(manifest["artboards"]),
            "golden_images": sum(len(a["states"]) for a in manifest["artboards"]),
            "platform_fonts": inventory["fonts"]["platform_fonts_observed"],
            "blocked_hosts": manifest["network"]["blocked_hosts"],
            "output": str(out_dir),
        }
        print(json.dumps(summary, ensure_ascii=False, indent=2))
        return 0
    finally:
        server.stop()


if __name__ == "__main__":
    raise SystemExit(main())
