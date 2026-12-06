"""Capture the native Card font matrix against actual platform and document languages."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts/card-font-fallback"
CASES = ROOT / "tests/fixtures/card-font-fallback-cases.json"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def capture(exe, style, mode, case, locale, prefix):
    output = ARTIFACTS / f"{prefix}-{style}-{mode}-{case}"
    env = {
        **os.environ,
        "SHADCN_STYLE": style,
        "SHADCN_MODE": mode,
        "SHADCN_CARD_FONT_CASE": case,
    }
    if locale is None:
        env.pop("SHADCN_CARD_FONT_NATIVE_LOCALE", None)
    else:
        env["SHADCN_CARD_FONT_NATIVE_LOCALE"] = locale
    for suffix in (".json", ".png"):
        output.with_suffix(suffix).unlink(missing_ok=True)
    with output.with_suffix(".log").open("w", encoding="utf-8") as log:
        subprocess.run(
            [str(exe)], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
            check=True, timeout=25,
        )
    for suffix in (".json", ".png"):
        if not output.with_suffix(suffix).is_file():
            raise FileNotFoundError(f"{output}{suffix}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--subtree-language", action="store_true")
    args = parser.parse_args()
    exe = args.exe.resolve(strict=True)
    before = digest(exe), digest(CASES)
    cases = json.loads(CASES.read_text(encoding="utf-8"))
    ARTIFACTS.mkdir(parents=True, exist_ok=True)
    locale_modes = (
        (("subtree", "native-subtree"),)
        if args.subtree_language else ((None, "native"), ("case", "native-document-locale"))
    )
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            for case in cases:
                for locale, prefix in locale_modes:
                    capture(exe, style, mode, case["id"], locale, prefix)
            print(f"{style}/{mode}: {len(cases) * len(locale_modes)} language cases", flush=True)
    captures = len(cases) * len(locale_modes) * 4
    if not args.subtree_language:
        capture(exe, "nova", "light", "han-ja", "ja", "native-ja-locale")
        captures += 1
    assert before == (digest(exe), digest(CASES)), "executable or cases changed during the capture"
    print(f"Verified {captures} native captures from {exe.name} ({before[0]})")


if __name__ == "__main__":
    main()
