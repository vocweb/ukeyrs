#!/usr/bin/env python3
"""Compare captured GPUI gallery images with pinned Claude Design oracle crops.

The comparison keeps the raw pixel metrics and adds a documented antialias-edge
mask: a pixel may be masked only when both the golden and actual images have a
local edge there (gradient >= edge_threshold). Flat colors, layout shifts and
control fills remain in the unmasked metrics. Each baseline also samples flat
token colors at logical coordinates to guard surfaces independently of text
rasterization.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
WORKSPACE_ROOT = HERE.parents[1]  # src/ukeyrs
REPO_ROOT = HERE.parents[3]  # repo root


def load_baselines(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    if data.get("schema") != 1:
        raise SystemExit(f"unsupported baselines schema: {data.get('schema')!r}")
    return data


def resolve_oracle(data: dict, baseline: dict) -> Path:
    oracle = baseline["oracle"]
    path = Path(oracle)
    if path.is_absolute():
        return path
    root = (HERE / data.get("oracle_root", "../../../../docs/design/oracle/golden")).resolve()
    return root / oracle


def load_oracle_crop(data: dict, baseline: dict) -> Image.Image:
    oracle_path = resolve_oracle(data, baseline)
    if not oracle_path.exists():
        raise FileNotFoundError(
            f"oracle golden không tồn tại: {oracle_path} (design oracle nội bộ bị ignore; xem README)"
        )
    x, y, w, h = baseline["crop"]
    image = Image.open(oracle_path).convert("RGB")
    if x < 0 or y < 0 or x + w > image.width or y + h > image.height:
        raise ValueError(f"crop {baseline['crop']} nằm ngoài oracle {oracle_path} {image.size}")
    return image.crop((x, y, x + w, y + h))


def crop_with_probe(actual_dir: Path, baseline: dict, actual_image: Image.Image) -> tuple[Image.Image, dict]:
    probe = baseline["capture_probe"]
    meta_path = actual_dir / f"{baseline['name']}.json"
    if not meta_path.exists():
        raise FileNotFoundError(f"missing capture metadata {meta_path}")
    meta = json.loads(meta_path.read_text(encoding="utf-8"))
    reply = meta.get("probes", {}).get(probe)
    if not reply or not reply.get("ok") or not reply.get("elements"):
        raise ValueError(f"capture {baseline['name']}: probe {probe!r} not found: {reply}")
    bounds = reply["elements"][0]["bounds"]
    scale = float(baseline.get("scale", 2))
    margin = float(baseline.get("capture_margin", 0))
    margin_px = int(round(margin * scale))
    x0 = int(round(bounds["x"] * scale)) - margin_px
    y0 = int(round(bounds["y"] * scale)) - margin_px
    w = int(round(bounds["width"] * scale)) + margin_px * 2
    h = int(round(bounds["height"] * scale)) + margin_px * 2
    if x0 < 0 or y0 < 0 or x0 + w > actual_image.width or y0 + h > actual_image.height:
        raise ValueError(
            f"capture crop out of bounds for {baseline['name']}: {(x0, y0, w, h)} in {actual_image.size}"
        )
    return actual_image.crop((x0, y0, x0 + w, y0 + h)), {
        "probe": probe,
        "bounds": bounds,
        "margin": margin,
        "pixel_rect": [x0, y0, w, h],
    }


def build_exclusion_mask(baseline: dict, shape: tuple[int, int]) -> tuple[np.ndarray | None, list[dict]]:
    masks = baseline.get("masks", [])
    if not masks:
        return None, []
    scale = float(baseline.get("scale", 2))
    h, w = shape
    excluded = np.zeros((h, w), dtype=bool)
    resolved = []
    for item in masks:
        x, y, rw, rh = [float(v) for v in item["rect"]]
        x0, y0 = max(0, int(round(x * scale))), max(0, int(round(y * scale)))
        x1, y1 = min(w, int(round((x + rw) * scale))), min(h, int(round((y + rh) * scale)))
        if x1 > x0 and y1 > y0:
            excluded[y0:y1, x0:x1] = True
        resolved.append(
            {
                "rect": [x, y, rw, rh],
                "reason": item.get("reason", ""),
                "pixel_rect": [x0, y0, x1 - x0, y1 - y0],
            }
        )
    return excluded, resolved


def gradient(image: np.ndarray) -> np.ndarray:
    """Max channel difference to the 4-neighborhood."""
    arr = image.astype(np.int16)
    grad = np.zeros(arr.shape[:2], dtype=np.int16)
    for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        neighbor = np.roll(np.roll(arr, dy, 0), dx, 1)
        grad = np.maximum(grad, np.abs(arr - neighbor).max(axis=2))
    return grad


def connected_clusters(mask: np.ndarray, block: int = 8) -> tuple[int, float, list[int]]:
    """Coarse connected components on block grid to flag large diff clusters."""
    h, w = mask.shape
    gh, gw = (h + block - 1) // block, (w + block - 1) // block
    padded = np.zeros((gh * block, gw * block), dtype=bool)
    padded[:h, :w] = mask
    blocks = padded.reshape(gh, block, gw, block).mean(axis=(1, 3)) > 0.02
    seen = np.zeros_like(blocks, dtype=bool)
    largest = 0
    bbox = [0, 0, 0, 0]
    for by in range(gh):
        for bx in range(gw):
            if not blocks[by, bx] or seen[by, bx]:
                continue
            stack = [(by, bx)]
            seen[by, bx] = True
            cells = []
            while stack:
                cy, cx = stack.pop()
                cells.append((cy, cx))
                for ny, nx in ((cy - 1, cx), (cy + 1, cx), (cy, cx - 1), (cy, cx + 1)):
                    if 0 <= ny < gh and 0 <= nx < gw and blocks[ny, nx] and not seen[ny, nx]:
                        seen[ny, nx] = True
                        stack.append((ny, nx))
            if len(cells) > largest:
                largest = len(cells)
                ys = [c[0] for c in cells]
                xs = [c[1] for c in cells]
                bbox = [
                    min(xs) * block,
                    min(ys) * block,
                    (max(xs) + 1) * block,
                    (max(ys) + 1) * block,
                ]
    total_blocks = int(blocks.sum())
    ratio = largest / total_blocks if total_blocks else 0.0
    return total_blocks, ratio, bbox


def compare_pair(
    golden: np.ndarray, actual: np.ndarray, threshold: dict, exclude: np.ndarray | None = None
) -> dict:
    if golden.shape != actual.shape:
        raise ValueError(f"size mismatch: golden {golden.shape} vs actual {actual.shape}")
    diff = np.abs(golden.astype(np.int16) - actual.astype(np.int16))
    max_channel = diff.max(axis=2)
    tolerance = int(threshold.get("channel_tolerance", 48))
    changed = max_channel > tolerance
    total_pixels = int(changed.size)
    raw_changed_count = int(changed.sum())
    raw_changed_ratio = raw_changed_count / total_pixels if total_pixels else 0.0
    if exclude is not None and exclude.shape == changed.shape:
        valid = ~exclude
    else:
        valid = np.ones_like(changed, dtype=bool)
    excluded_count = int((~valid).sum())
    changed_count = int((changed & valid).sum())
    pixel_count = int(valid.sum())
    changed_ratio = changed_count / pixel_count if pixel_count else 0.0
    if pixel_count:
        valid_diff = diff[valid].astype(np.float64) / 255.0
        rmse = float(np.sqrt(np.mean(valid_diff**2)))
        mae = float(np.mean(valid_diff))
    else:
        rmse = 0.0
        mae = 0.0
    max_delta = int(max_channel[valid].max()) if max_channel[valid].size else 0
    if changed_count:
        ys, xs = np.where(changed & valid)
        bbox = [int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1]
    else:
        bbox = None

    edge_threshold = int(threshold.get("edge_threshold", 12))
    edge = (gradient(golden) >= edge_threshold) | (gradient(actual) >= edge_threshold)
    masked = changed & edge & valid
    unmasked = changed & ~edge & valid
    masked_count = int(masked.sum())
    unmasked_count = int(unmasked.sum())
    masked_ratio = masked_count / pixel_count if pixel_count else 0.0
    unmasked_ratio = unmasked_count / pixel_count if pixel_count else 0.0
    diff_norm = diff.astype(np.float64) / 255.0
    masked_rmse = float(np.sqrt(np.sum(diff_norm**2 * masked[..., None]) / (pixel_count * 3))) if pixel_count else 0.0
    unmasked_rmse = float(np.sqrt(np.sum(diff_norm**2 * unmasked[..., None]) / (pixel_count * 3))) if pixel_count else 0.0
    unmasked_bbox = None
    if unmasked_count:
        ys, xs = np.where(unmasked)
        unmasked_bbox = [int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1]
    cluster_blocks, largest_cluster_ratio, cluster_bbox = connected_clusters(unmasked)
    masked_blocks, largest_masked_cluster_ratio, masked_cluster_bbox = connected_clusters(masked)

    return {
        "raw_changed_pixels": raw_changed_count,
        "raw_changed_ratio": round(raw_changed_ratio, 6),
        "excluded_pixels": excluded_count,
        "excluded_ratio": round(excluded_count / total_pixels, 6) if total_pixels else 0.0,
        "changed_pixels": changed_count,
        "pixel_count": pixel_count,
        "changed_ratio": round(changed_ratio, 6),
        "rmse": round(rmse, 6),
        "mae": round(mae, 6),
        "max_channel_delta": max_delta,
        "changed_bbox": bbox,
        "channel_tolerance": tolerance,
        "edge_threshold": edge_threshold,
        "masked_pixels": masked_count,
        "masked_ratio": round(masked_ratio, 6),
        "unmasked_pixels": unmasked_count,
        "unmasked_ratio": round(unmasked_ratio, 6),
        "masked_rmse": round(masked_rmse, 6),
        "unmasked_rmse": round(unmasked_rmse, 6),
        "unmasked_bbox": unmasked_bbox,
        "changed_blocks": cluster_blocks,
        "largest_cluster_block_ratio": round(largest_cluster_ratio, 6),
        "largest_cluster_bbox": cluster_bbox,
        "masked_blocks": masked_blocks,
        "largest_masked_cluster_block_ratio": round(largest_masked_cluster_ratio, 6),
        "largest_masked_cluster_bbox": masked_cluster_bbox,
    }


def make_diff_image(
    golden: np.ndarray, actual: np.ndarray, tolerance: int, edge_threshold: int
) -> Image.Image:
    diff = np.abs(golden.astype(np.int16) - actual.astype(np.int16))
    magnitude = np.clip(diff.max(axis=2).astype(np.int32) * 5, 0, 255).astype(np.uint8)
    edge = (gradient(golden) >= edge_threshold) | (gradient(actual) >= edge_threshold)
    changed = diff.max(axis=2) > tolerance
    # Dim grayscale context, then mark masked antialias differences blue and
    # unmasked differences red/yellow.
    gray = (np.mean(actual, axis=2) * 0.14).astype(np.uint8)
    out = np.stack((gray, gray, gray), axis=2)
    masked = changed & edge
    out[masked] = (32, 96, 200)
    unmasked_vals = magnitude[changed & ~edge]
    if unmasked_vals.size:
        out_m = out[changed & ~edge]
        out_m[:, 0] = np.minimum(255, unmasked_vals.astype(np.int32) * 2 + 40)
        out_m[:, 1] = np.maximum(0, unmasked_vals.astype(np.int32) - tolerance).clip(0, 255)
        out_m[:, 2] = 24
        out[changed & ~edge] = out_m
    return Image.fromarray(out, "RGB")


def check_color_samples(
    golden: np.ndarray,
    actual: np.ndarray,
    baseline: dict,
    default_tolerance: int,
) -> tuple[bool, list[dict]]:
    scale = float(baseline.get("scale", 2))
    tolerance = int(baseline.get("threshold", {}).get("color_sample_tolerance", default_tolerance))
    results = []
    ok = True
    for sample in baseline.get("color_samples", []):
        name, x, y = sample["name"], float(sample["x"]), float(sample["y"])
        px, py = int(round(x * scale)), int(round(y * scale))
        if not (0 <= px < golden.shape[1] and 0 <= py < golden.shape[0]):
            raise ValueError(f"color sample {name} ({x},{y}) outside crop")
        g = golden[py, px].astype(np.int16)
        a = actual[py, px].astype(np.int16)
        delta = int(np.abs(g - a).max())
        passed = delta <= tolerance
        ok = ok and passed
        results.append(
            {
                "name": name,
                "logical": [x, y],
                "pixel": [px, py],
                "golden": [int(v) for v in g],
                "actual": [int(v) for v in a],
                "max_channel_delta": delta,
                "tolerance": tolerance,
                "passed": passed,
            }
        )
    return ok, results


def capture_structural_ok(actual_dir: Path, name: str) -> tuple[bool, str | None]:
    meta = actual_dir / f"{name}.json"
    if not meta.exists():
        return False, f"missing capture metadata {meta}"
    data = json.loads(meta.read_text(encoding="utf-8"))
    probes = data.get("probes", {})
    if not probes:
        return True, None
    for probe, reply in probes.items():
        if not reply or not reply.get("ok") or int(reply.get("count", 0)) < 1:
            return False, f"structural probe {probe!r} did not find an element: {reply}"
    return True, None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--actual", required=True, help="capture output directory")
    parser.add_argument("--golden", help="optional directory with <name>.png pre-cropped golden images")
    parser.add_argument("--baselines", default=str(HERE / "baselines.json"))
    parser.add_argument("--report", default=None)
    parser.add_argument("--diff-dir", default=None)
    parser.add_argument("--only", action="append", default=[])
    parser.add_argument("--fail-fast", action="store_true")
    args = parser.parse_args()

    baselines_path = Path(args.baselines).resolve()
    data = load_baselines(baselines_path)
    actual_dir = Path(args.actual)
    if not actual_dir.is_absolute():
        actual_dir = (WORKSPACE_ROOT / actual_dir).resolve()
    if not actual_dir.is_dir():
        raise SystemExit(f"actual capture dir not found: {actual_dir}")

    golden_dir = Path(args.golden).resolve() if args.golden else None
    diff_dir = Path(args.diff_dir) if args.diff_dir else actual_dir.parent / "diff"
    if not diff_dir.is_absolute():
        diff_dir = (WORKSPACE_ROOT / diff_dir).resolve()
    diff_dir.mkdir(parents=True, exist_ok=True)
    report_path = Path(args.report)
    if not report_path.is_absolute():
        report_path = (WORKSPACE_ROOT / report_path).resolve()
    report_path.parent.mkdir(parents=True, exist_ok=True)

    selected = [b for b in data["baselines"] if not args.only or b["name"] in args.only]
    default_thresholds = data.get("thresholds", {})
    default_sample_tolerance = int(data.get("color_sample_tolerance", 6))
    results = []
    failed = False
    for baseline in selected:
        name = baseline["name"]
        actual_path = actual_dir / f"{name}.png"
        if not actual_path.exists():
            raise SystemExit(f"missing actual capture: {actual_path}")
        actual_image = Image.open(actual_path).convert("RGB")
        actual_crop = None
        if baseline.get("capture_probe"):
            actual_image, actual_crop = crop_with_probe(actual_dir, baseline, actual_image)
        if golden_dir:
            golden_path = golden_dir / f"{name}.png"
            if not golden_path.exists():
                raise SystemExit(f"missing golden image: {golden_path}")
            golden_image = Image.open(golden_path).convert("RGB")
        else:
            golden_image = load_oracle_crop(data, baseline)
        if actual_image.size != golden_image.size:
            raise SystemExit(
                f"{name}: size mismatch golden {golden_image.size} actual {actual_image.size}"
            )
        golden_np = np.asarray(golden_image)
        actual_np = np.asarray(actual_image)
        # Baseline thresholds override the shared defaults.
        threshold = dict(default_thresholds)
        threshold.update(baseline.get("threshold", {}))
        exclude, resolved_masks = build_exclusion_mask(baseline, golden_np.shape[:2])
        metrics = compare_pair(golden_np, actual_np, threshold, exclude)
        color_ok, color_results = check_color_samples(
            golden_np, actual_np, baseline, default_sample_tolerance
        )
        structural_ok, structural_error = capture_structural_ok(actual_dir, name)
        checks = {
            "changed_ratio_ok": metrics["changed_ratio"]
            <= float(threshold.get("max_changed_ratio", 0.045)),
            "rmse_ok": metrics["rmse"] <= float(threshold.get("max_rmse", 0.11)),
            "masked_ratio_ok": metrics["masked_ratio"]
            <= float(threshold.get("max_masked_changed_ratio", 0.045)),
            "unmasked_ratio_ok": metrics["unmasked_ratio"]
            <= float(threshold.get("max_unmasked_changed_ratio", 0.004)),
            "color_samples_ok": color_ok,
            "structural_ok": structural_ok,
        }
        passed = all(checks.values())
        if not passed:
            failed = True

        diff_image = make_diff_image(
            golden_np,
            actual_np,
            int(threshold.get("channel_tolerance", 48)),
            int(threshold.get("edge_threshold", 12)),
        )
        diff_image.save(diff_dir / f"{name}.diff.png")
        golden_image.save(diff_dir / f"{name}.golden.png")
        actual_image.save(diff_dir / f"{name}.actual.png")
        result = {
            "name": name,
            "section": baseline["section"],
            "passed": passed,
            "checks": checks,
            "threshold": threshold,
            "metrics": metrics,
            "color_samples": color_results,
            "structural_error": structural_error,
            "oracle": baseline["oracle"],
            "crop": baseline["crop"],
            "masks": resolved_masks,
            "actual_crop": actual_crop,
            "actual": str(actual_path),
            "diff": str(diff_dir / f"{name}.diff.png"),
        }
        results.append(result)
        status = "PASS" if passed else "FAIL"
        print(
            f"{status} {name:24} raw={metrics['raw_changed_ratio']:.2%} "
            f"changed={metrics['changed_ratio']:.2%} excluded={metrics['excluded_ratio']:.2%} "
            f"unmasked={metrics['unmasked_ratio']:.3%} "
            f"masked={metrics['masked_ratio']:.2%} rmse={metrics['rmse']:.4f} "
            f"unmasked_rmse={metrics['unmasked_rmse']:.4f}"
            f"{'' if color_ok else ' COLOR_SAMPLE_FAIL'}"
            f"{'' if structural_ok else ' STRUCTURAL_FAIL'}"
        )
        if args.fail_fast and not passed:
            break

    report = {
        "schema": 1,
        "passed": not failed and len(results) == len(selected),
        "actual_dir": str(actual_dir),
        "diff_dir": str(diff_dir),
        "mask": {
            "policy": "antialias-edge: gradient>=edge_threshold in golden OR actual; flat colors/layout stay unmasked; baseline masks exclude documented OS/M4/dynamic regions",
            "edge_threshold": default_thresholds.get("edge_threshold", 12),
        },
        "results": results,
    }
    report_path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"report: {report_path}")
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
