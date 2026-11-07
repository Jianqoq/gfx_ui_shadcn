"""Capture actual native windows; semantic-only or reused foreign reports are not evidence."""
import argparse
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main(executable):
    cases = json.loads((ROOT / "tests/fixtures/slider-value-text-cases.json").read_text(encoding="utf-8"))
    eligible = [case["name"] for case in cases if "error" not in case and (
        "format" not in case or (isinstance(case["value"], list) and len(case["value"]) == 2 and case["format"] == {})
    )]
    artifacts = ROOT / "artifacts"
    artifacts.mkdir(exist_ok=True)
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            for name in eligible:
                prefix = "native-slider-value-text-" + "-".join((style, mode, name))
                packet = artifacts / (prefix + ".json")
                packet.unlink(missing_ok=True)
                environment = dict(os.environ, SHADCN_STYLE=style, SHADCN_MODE=mode, SHADCN_SLIDER_CASE=name, SHADCN_CAPTURE="1")
                result = subprocess.run([str(executable)], cwd=ROOT, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
                (artifacts / (prefix + ".log")).write_bytes(result.stdout)
                assert result.returncode == 0, (prefix, result.returncode, result.stdout[-2000:])
                assert packet.is_file(), (prefix, "window closed without completing capture")
            print(f"{style}/{mode}: {len(eligible)} actual native windows completed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    parser.add_argument("--exe", type=Path, default=target / ("release/examples/slider_value_text.exe" if os.name == "nt" else "release/examples/slider_value_text"))
    arguments = parser.parse_args()
    main(arguments.exe.resolve())
