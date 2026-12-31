#!/usr/bin/env python3
"""M0 の UniKey 互換コーパスと期待値を決定論的に生成します。
Sinh bộ chuẩn tương thích UniKey M0 và kết quả mong đợi một cách tất định.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path
from typing import Any

XUNIKEY_COMMIT = "880406e6f9ff5751d5e5c47ecc9cfd535ab0aad7"
XUNIKEY_TARBALL_SHA256 = "e86ea8ab42bee458b100d6d00043ffcaf382222caf143128a6c4a5ad6adb14f6"

DEFAULT_OPTIONS = {
    "modern_style": True,
    "free_marking": True,
    "spell_check": True,
    "auto_restore": False,
    "viet_key": True,
    "charset": "utf8",
}

ONSETS = [
    "",
    "b",
    "c",
    "ch",
    "d",
    "g",
    "gh",
    "gi",
    "h",
    "k",
    "kh",
    "l",
    "m",
    "n",
    "ng",
    "ngh",
    "nh",
    "p",
    "ph",
    "qu",
    "r",
    "s",
    "t",
    "th",
    "tr",
    "v",
    "x",
]

ONSET_STROKE_D = ("d_stroke", "dd", "d9")

NUCLEI = [
    ("a", "a", "a"),
    ("e", "e", "e"),
    ("i", "i", "i"),
    ("o", "o", "o"),
    ("u", "u", "u"),
    ("y", "y", "y"),
    ("a_circ", "aa", "a6"),
    ("a_breve", "aw", "a8"),
    ("e_circ", "ee", "e6"),
    ("o_circ", "oo", "o6"),
    ("o_horn", "ow", "o7"),
    ("u_horn", "uw", "u7"),
    ("ai", "ai", "ai"),
    ("ao", "ao", "ao"),
    ("au", "au", "au"),
    ("ay", "ay", "ay"),
    ("eo", "eo", "eo"),
    ("eu", "eu", "eu"),
    ("ia", "ia", "ia"),
    ("ie_circ", "iee", "ie6"),
    ("iu", "iu", "iu"),
    ("oa", "oa", "oa"),
    ("oe", "oe", "oe"),
    ("oi", "oi", "oi"),
    ("oo", "oo", "oo"),
    ("ua", "ua", "ua"),
    ("ue", "ue", "ue"),
    ("ui", "ui", "ui"),
    ("uo_circ", "uoo", "uo6"),
    ("uo_horn", "uow", "uo7"),
    ("uy", "uy", "uy"),
    ("ieu_circ", "ieeu", "ie6u"),
    ("oai", "oai", "oai"),
    ("oay", "oay", "oay"),
    ("uay", "uay", "uay"),
    ("uoi", "uoi", "uoi"),
    ("uya", "uya", "uya"),
    ("uye", "uye", "uye"),
    ("yeu", "yeu", "yeu"),
]

NUCLEI_BY_NAME = {item[0]: item for item in NUCLEI}

CODAS = ["", "c", "ch", "m", "n", "ng", "nh", "p", "t"]

TONES = [
    ("level", "", ""),
    ("acute", "s", "1"),
    ("grave", "f", "2"),
    ("hook", "r", "3"),
    ("tilde", "x", "4"),
    ("dot", "j", "5"),
]


def onset_forms(name: str, method: str) -> str:
    if name == ONSET_STROKE_D[0]:
        return ONSET_STROKE_D[1] if method == "telex" else ONSET_STROKE_D[2]
    return name


def nucleus_forms(name: str, method: str) -> str:
    _, telex, vni = NUCLEI_BY_NAME[name]
    return telex if method == "telex" else vni


def tone_key(name: str, method: str) -> str:
    for tone_name, telex, vni in TONES:
        if tone_name == name:
            return telex if method == "telex" else vni
    raise KeyError(name)


def make_syllable(method: str, onset: str, nucleus: str, coda: str, tone: str) -> str:
    return onset_forms(onset, method) + nucleus_forms(nucleus, method) + coda + tone_key(tone, method)


def apply_case(text: str, style: str) -> str:
    if style == "lower":
        return text
    if style == "title":
        return text[:1].upper() + text[1:]
    if style == "upper":
        return text.upper()
    raise KeyError(style)


def add_case(
    cases: list[dict[str, Any]],
    seen: set[tuple[Any, ...]],
    *,
    group: str,
    subgroup: str,
    method: str,
    keys_text: str,
    options: dict[str, Any] | None = None,
    classification: str = "compat",
    note: str | None = None,
) -> None:
    opts = dict(DEFAULT_OPTIONS)
    if options:
        opts.update(options)
    keys = ["BS" if ch == "\b" else ch for ch in keys_text]
    signature = (
        method,
        tuple(sorted(opts.items())),
        tuple(keys),
        classification,
    )
    if signature in seen:
        return
    seen.add(signature)
    cases.append(
        {
            "group": group,
            "subgroup": subgroup,
            "method": method,
            "options": opts,
            "keys": keys,
            "classification": classification,
            "note": note,
        }
    )


def build_cases() -> list[dict[str, Any]]:
    cases: list[dict[str, Any]] = []
    seen: set[tuple[Any, ...]] = set()

    matrix_telex = [
        "dduocwj",
        "dduocjw",
        "dduowcj",
        "dduowjc",
        "dduojcw",
        "dduojwc",
        "vieetj",
        "vieejt",
        "vietej",
        "vietje",
        "viejet",
        "viejte",
        "tienges",
        "tiengse",
        "tienegs",
        "tienesg",
        "tiensge",
        "tienseg",
        "tieengs",
        "tieensg",
        "tieesng",
        "tiesnge",
        "tiesneg",
        "tieseng",
        "tienges Vieejt",
        "tienges Vieejt!",
        "tienges Vieejt.",
        "tienges, Vieejt?",
        "tienges Vieejt\n",
        "dduocwj dduocwj",
        "tieengs vieejt",
        "tieengsf",
        "tieengsj",
        "tieengsz",
        "toaf",
        "toas",
        "uyf",
        "uys",
        "nghiengs",
        "truongf",
        "khuyus",
        "quas",
        "quys",
        "gias",
        "gias giays",
        "dda",
        "DDa",
        "dD",
        "DD",
        "dd",
    ]
    for index, sequence in enumerate(matrix_telex, start=1):
        add_case(
            cases,
            seen,
            group="matrix_core_telex",
            subgroup=f"m{index:02d}",
            method="telex",
            keys_text=sequence,
        )

    matrix_vni = [
        "d9uoc75",
        "vie6t5",
        "vie65t",
        "tie6ng1",
        "tie61ng",
        "tie6ng1 Vie6t5",
        "tie6ng12",
        "tie6ng13",
        "tie6ng10",
        "toa2",
        "toa1",
        "uy2",
        "uy1",
        "nghie6ng1",
        "truo7ng2",
        "khu7u3",
        "qua1",
        "quy1",
        "gia1",
        "gia1 gia6y1",
        "d9a",
        "D9a",
        "9",
        "123",
        "tie6ng1 123",
    ]
    for index, sequence in enumerate(matrix_vni, start=1):
        add_case(
            cases,
            seen,
            group="matrix_core_vni",
            subgroup=f"m{index:02d}",
            method="vni",
            keys_text=sequence,
        )

    for method in ("telex", "vni"):
        for onset in [item for item in ONSETS if item]:
            for nucleus in ("a", "ie_circ"):
                for tone in ("acute", "grave", "hook", "tilde", "dot"):
                    text = make_syllable(method, onset, nucleus, "", tone)
                    add_case(
                        cases,
                        seen,
                        group="onset_sweep",
                        subgroup=f"{onset}-{nucleus}-{tone}",
                        method=method,
                        keys_text=text,
                    )
        for onset_name, telex_form, vni_form in [ONSET_STROKE_D]:
            for nucleus in ("a", "ie_circ"):
                for tone in ("acute", "grave", "hook", "tilde", "dot"):
                    form = telex_form if method == "telex" else vni_form
                    text = form + nucleus_forms(nucleus, method) + tone_key(tone, method)
                    add_case(
                        cases,
                        seen,
                        group="onset_sweep",
                        subgroup=f"{onset_name}-{nucleus}-{tone}",
                        method=method,
                        keys_text=text,
                    )

    for method in ("telex", "vni"):
        for nucleus_name, _, _ in NUCLEI:
            for tone in ("acute", "grave", "hook", "tilde", "dot"):
                text = make_syllable(method, "t", nucleus_name, "", tone)
                add_case(
                    cases,
                    seen,
                    group="vowel_cluster_sweep",
                    subgroup=f"{nucleus_name}-{tone}",
                    method=method,
                    keys_text=text,
                )

    for method in ("telex", "vni"):
        for coda in CODAS:
            for nucleus in ("a", "ie_circ", "oa", "u_horn"):
                for tone in ("acute", "grave", "hook", "tilde", "dot"):
                    text = make_syllable(method, "l", nucleus, coda, tone)
                    coda_label = coda or "open"
                    add_case(
                        cases,
                        seen,
                        group="coda_sweep",
                        subgroup=f"{coda_label}-{nucleus}-{tone}",
                        method=method,
                        keys_text=text,
                    )

    for method in ("telex", "vni"):
        for onset in ("qu", "gi"):
            for nucleus in ("a", "e", "i", "o", "u", "oa", "uy", "ie_circ"):
                for tone in ("acute", "grave", "hook", "tilde", "dot"):
                    text = make_syllable(method, onset, nucleus, "", tone)
                    add_case(
                        cases,
                        seen,
                        group="qu_gi_sweep",
                        subgroup=f"{onset}-{nucleus}-{tone}",
                        method=method,
                        keys_text=text,
                    )

    style_bases = [
        ("h", "oa", "", "acute"),
        ("h", "oa", "", "grave"),
        ("t", "uy", "", "acute"),
        ("t", "uy", "", "grave"),
        ("q", "uy", "", "hook"),
        ("h", "oe", "", "dot"),
        ("t", "oa", "n", "tilde"),
        ("h", "oa", "t", "dot"),
    ]
    for method in ("telex", "vni"):
        for index, (onset, nucleus, coda, tone) in enumerate(style_bases, start=1):
            for modern in (True, False):
                text = make_syllable(method, onset, nucleus, coda, tone)
                add_case(
                    cases,
                    seen,
                    group="tone_placement_style",
                    subgroup=f"base{index}-{'modern' if modern else 'old'}",
                    method=method,
                    keys_text=text,
                    options={"modern_style": modern},
                )

    case_bases = [
        ("t", "ie_circ", "ng", "acute"),
        ("v", "ie_circ", "t", "dot"),
        ("d_stroke", "a", "", "level"),
        ("d_stroke", "uo_horn", "c", "hook"),
        ("qu", "a", "", "acute"),
        ("gi", "a", "", "grave"),
        ("ngh", "ie_circ", "ng", "acute"),
        ("tr", "u_horn", "ng", "grave"),
        ("kh", "uy", "", "hook"),
        ("h", "oa", "", "tilde"),
        ("m", "a_breve", "t", "dot"),
        ("b", "a_circ", "n", "grave"),
    ]
    for method in ("telex", "vni"):
        for index, (onset, nucleus, coda, tone) in enumerate(case_bases, start=1):
            for style in ("lower", "title", "upper"):
                base = make_syllable(method, onset, nucleus, coda, tone)
                if style != "lower":
                    base = apply_case(base, style)
                add_case(
                    cases,
                    seen,
                    group="case_variants",
                    subgroup=f"base{index}-{style}",
                    method=method,
                    keys_text=base,
                )

    repeat_bases = [
        ("t", "ie_circ", "ng", "acute"),
        ("v", "ie_circ", "t", "dot"),
        ("d", "uo_horn", "c", "hook"),
        ("h", "oa", "", "grave"),
        ("t", "oa", "n", "acute"),
        ("n", "a_breve", "", "grave"),
        ("q", "u_horn", "a", "acute"),
        ("g", "i", "a", "grave"),
        ("kh", "uy", "", "hook"),
        ("l", "u_horn", "a", "tilde"),
    ]
    for method in ("telex", "vni"):
        remove_key = "z" if method == "telex" else "0"
        change_tone = "r" if method == "telex" else "3"
        for index, (onset, nucleus, coda, tone) in enumerate(repeat_bases, start=1):
            first_key = tone_key(tone, method)
            base = make_syllable(method, onset, nucleus, coda, tone)
            plain = make_syllable(method, onset, nucleus, coda, "level")
            variants = {
                "repeat": base + first_key,
                "change": base + change_tone,
                "remove": base + remove_key,
                "remove_after_repeat": base + first_key + remove_key,
                "double_tone_only": plain + first_key + first_key,
                "escape_two_tones": base + first_key + change_tone,
            }
            for variant, text in variants.items():
                add_case(
                    cases,
                    seen,
                    group="repeat_change_remove_tone",
                    subgroup=f"base{index}-{variant}",
                    method=method,
                    keys_text=text,
                )

    boundary_tails = [
        " ", "  ", ",", ".", "!", "?", ";", ":", ". ", "! ", ", ", "tieengs", " dduocwj",
        " Vieejt", "\t", "\n", "123", "(tieengs)", "\"tieengs\"",
    ]
    for method in ("telex", "vni"):
        base = "tie6ng1" if method == "vni" else "tieengs"
        second = "Vie6t5" if method == "vni" else "Vieejt"
        for index, tail in enumerate(boundary_tails, start=1):
            text = base + tail
            if "tieengs" in tail and method == "vni":
                text = text.replace("tieengs", second)
            add_case(
                cases,
                seen,
                group="word_boundary_punctuation",
                subgroup=f"tail{index:02d}",
                method=method,
                keys_text=text,
            )
        add_case(
            cases,
            seen,
            group="word_boundary_punctuation",
            subgroup="two_words",
            method=method,
            keys_text=f"{base} {second}",
        )
        add_case(
            cases,
            seen,
            group="word_boundary_punctuation",
            subgroup="three_words",
            method=method,
            keys_text=f"{base} {second} {base}",
        )

    for method in ("telex", "vni"):
        base = "tie6ng1" if method == "vni" else "tieengs"
        for prefix_len in range(1, len(base) + 1):
            text = base[:prefix_len] + "\b" + base[prefix_len:]
            add_case(
                cases,
                seen,
                group="backspace",
                subgroup=f"mid_{prefix_len}",
                method=method,
                keys_text=text,
            )
        for extra in (1, 2, 3):
            text = base + "\b" * extra
            add_case(
                cases,
                seen,
                group="backspace",
                subgroup=f"trailing_{extra}",
                method=method,
                keys_text=text,
            )
        add_case(
            cases,
            seen,
            group="backspace",
            subgroup="delete_composition_then_retype",
            method=method,
            keys_text=base + "\b\b" + base[-2:],
        )

    limit_texts = []
    for length in (64, 100, 126, 127, 128, 129, 200):
        limit_texts.append("a" * length)
        limit_texts.append("tieengs" + ("a" * max(0, length - 7)))
    for method in ("telex", "vni"):
        for index, text in enumerate(limit_texts, start=1):
            add_case(
                cases,
                seen,
                group="limits",
                subgroup=f"long{index:02d}-{len(text)}",
                method=method,
                keys_text=text,
            )

    english_texts = [
        "software window terminal git rust",
        "software window terminal git rust 123",
        "hello world",
        "telex vni viqr abc xyz",
        "Gmail GitHub Google",
        "1 2 3 4 5 6 7 8 9 0",
        "a! b? c. d, e; f:",
        "tieengs vieejt dduocwj",
        "the quick brown fox jumps over the lazy dog",
        "foo_bar baz-qux",
        "email@example.com",
        "C++ Rust 2026",
        "1234567890",
        "UKeyRs GPUI Kit",
        "abc def ghi jkl",
    ]
    for index, text in enumerate(english_texts, start=1):
        for method in ("telex", "vni"):
            add_case(
                cases,
                seen,
                group="english_mode",
                subgroup=f"e{index:02d}",
                method=method,
                keys_text=text,
                options={"viet_key": False},
            )

    spell_bases = [
        ("t", "ie_circ", "ng", "acute"),
        ("v", "ie_circ", "t", "dot"),
        ("d", "uo_horn", "c", "hook"),
        ("q", "u_horn", "a", "acute"),
        ("g", "i", "a", "grave"),
        ("h", "oa", "", "grave"),
        ("t", "oa", "n", "acute"),
        ("kh", "uy", "", "hook"),
    ]
    for method in ("telex", "vni"):
        for index, (onset, nucleus, coda, tone) in enumerate(spell_bases, start=1):
            text = make_syllable(method, onset, nucleus, coda, tone)
            for variant, opts in (
                ("spell_off", {"spell_check": False}),
                ("auto_restore", {"auto_restore": True}),
                ("spell_off_auto_restore", {"spell_check": False, "auto_restore": True}),
            ):
                add_case(
                    cases,
                    seen,
                    group="config_variants",
                    subgroup=f"base{index}-{variant}",
                    method=method,
                    keys_text=text,
                    options=opts,
                )

    for index, case in enumerate(cases, start=1):
        case["id"] = f"{case['group']}/{case['subgroup']}/{case['method']}/{index:04d}"
    return cases


def encode_hex(text: str) -> str:
    return text.encode("utf-8").hex()


def decode_hex(text: str) -> str:
    return bytes.fromhex(text).decode("utf-8")


def run_oracle(oracle_path: Path, cases: list[dict[str, Any]]) -> dict[str, Any]:
    lines = []
    for case in cases:
        opts = case["options"]
        keys = []
        for key in case["keys"]:
            if key == "BS":
                keys.append("8")
            else:
                keys.extend(str(ord(ch)) for ch in key)
        lines.append(
            "\t".join(
                [
                    case["method"],
                    "1" if opts["modern_style"] else "0",
                    "1" if opts["free_marking"] else "0",
                    "1" if opts["spell_check"] else "0",
                    "1" if opts["auto_restore"] else "0",
                    "1" if opts["viet_key"] else "0",
                    ",".join(keys),
                ]
            )
        )
    proc = subprocess.run(
        [str(oracle_path)],
        input="\n".join(lines) + "\n",
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"oracle failed with exit {proc.returncode}: {proc.stderr[:500]}")
    outputs = proc.stdout.splitlines()
    if len(outputs) != len(cases):
        raise RuntimeError(f"oracle returned {len(outputs)} lines for {len(cases)} cases")
    for case, line in zip(cases, outputs):
        parts = line.split("\t")
        if len(parts) != 2:
            raise RuntimeError(f"bad oracle output for {case['id']}: {line[:120]!r}")
        final_hex, steps_hex = parts
        steps = [decode_hex(item) for item in steps_hex.split(",") if item]
        case["expected"] = decode_hex(final_hex)
        case["steps"] = steps
        case["expected_source"] = "x-unikey-1.0.4-reference-oracle"
    return {
        "binary_sha256": sha256_file(oracle_path),
        "source_commit": XUNIKEY_COMMIT,
        "source_tarball_sha256": XUNIKEY_TARBALL_SHA256,
    }


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def canonical_hash(payload: Any) -> str:
    blob = json.dumps(payload, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    return hashlib.sha256(blob).hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--out-dir",
        default="docs/project/business/evidence/m0/corpus",
        help="Internal evidence output directory (ignored by git)",
    )
    parser.add_argument(
        "--fixture",
        default="src/ukeyrs/tools/golden/fixtures/m0-corpus.json",
        help="Public synthetic fixture path",
    )
    parser.add_argument(
        "--oracle",
        default="",
        help="Path to compiled X-UniKey reference oracle CLI",
    )
    parser.add_argument(
        "--summary",
        default="docs/project/business/evidence/m0/corpus-summary.json",
        help="Summary JSON path",
    )
    args = parser.parse_args()

    cases = build_cases()
    by_group = Counter(case["group"] for case in cases)
    by_method = Counter(case["method"] for case in cases)
    if len(cases) < 1000:
        raise RuntimeError(f"corpus has only {len(cases)} distinct cases, need >= 1000")
    if any(case["classification"] != "compat" for case in cases):
        raise RuntimeError("M0 corpus classifier must mark all initial cases as compat")

    oracle_meta = None
    if args.oracle:
        oracle_path = Path(args.oracle).resolve()
        if not oracle_path.exists():
            raise RuntimeError(f"oracle binary not found: {oracle_path}")
        oracle_meta = run_oracle(oracle_path, cases)
    else:
        for case in cases:
            case["expected"] = None
            case["steps"] = []
            case["expected_source"] = "pending_reference_oracle"

    input_hash = canonical_hash(
        [
            {
                "id": case["id"],
                "group": case["group"],
                "method": case["method"],
                "options": case["options"],
                "keys": case["keys"],
                "classification": case["classification"],
            }
            for case in cases
        ]
    )
    expected_hash = canonical_hash(
        [{"id": case["id"], "expected": case["expected"], "steps": case["steps"]} for case in cases]
    )

    summary = {
        "schema_version": 1,
        "total_cases": len(cases),
        "distinct_cases": len(cases),
        "compat_count": len(cases),
        "intentional_count": 0,
        "classification_before_run": True,
        "by_group": dict(sorted(by_group.items())),
        "by_method": dict(sorted(by_method.items())),
        "corpus_input_sha256": input_hash,
        "corpus_expected_sha256": expected_hash,
        "oracle": oracle_meta,
        "outputs": {
            "cases": str(Path(args.out_dir) / "corpus-cases.json"),
            "fixture": args.fixture,
            "summary": args.summary,
        },
    }

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "corpus-cases.json").write_text(
        json.dumps({"schema_version": 1, "cases": cases}, ensure_ascii=False, indent=2, sort_keys=True)
        + "\n",
        encoding="utf-8",
    )
    fixture_path = Path(args.fixture)
    fixture_path.parent.mkdir(parents=True, exist_ok=True)
    public_cases = []
    for case in cases:
        entry = {
            "id": case["id"],
            "group": case["group"],
            "method": case["method"],
            "options": case["options"],
            "keys": case["keys"],
            "classification": case["classification"],
            "expected": case["expected"],
            "steps": case["steps"],
        }
        public_cases.append(entry)
    fixture = {
        "schema_version": 1,
        "generator": "src/ukeyrs/tools/golden/generate_corpus.py",
        "oracle": oracle_meta,
        "corpus_input_sha256": input_hash,
        "corpus_expected_sha256": expected_hash,
        "compat_count": len(cases),
        "intentional_count": 0,
        "cases": public_cases,
    }
    fixture_path.write_text(
        json.dumps(fixture, ensure_ascii=False, separators=(",", ":"), sort_keys=True) + "\n",
        encoding="utf-8",
    )
    summary_path = Path(args.summary)
    summary_path.parent.mkdir(parents=True, exist_ok=True)
    summary_path.write_text(
        json.dumps(summary, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
