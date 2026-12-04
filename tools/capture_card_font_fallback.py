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
    exe = parser.parse_args().exe.resolve(strict=True)
    before = digest(exe), digest(CASES)
    cases = json.loads(CASES.read_text(encoding="utf-8"))
    ARTIFACTS.mkdir(parents=True, exist_ok=True)
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            for case in cases:
                capture(exe, style, mode, case["id"], None, "native")
                capture(exe, style, mode, case["id"], "case", "native-document-locale")
            print(f"{style}/{mode}: {len(cases)} platform and {len(cases)} document-language cases", flush=True)
    capture(exe, "nova", "light", "han-ja", "ja", "native-ja-locale")
    assert before == (digest(exe), digest(CASES)), "executable or cases changed during the capture"
    print(f"Verified {len(cases) * 8 + 1} native captures from {exe.name} ({before[0]})")


if __name__ == "__main__":
    main()
