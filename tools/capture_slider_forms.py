"""Run the complete actual-window Slider/Form sequence and compare it to the official source."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path, help="Release slider_forms example binary")
    args = parser.parse_args()
    exe = args.exe.resolve(strict=True)
    ARTIFACTS.mkdir(exist_ok=True)
    source = json.loads((ROOT / "tests/fixtures/slider-form-browser.json").read_text(encoding="utf-8"))
    paths = []
    for case in source["reports"]:
        style, name = case["style"], case["name"]
        report = ARTIFACTS / f"native-slider-form-{style}-{name}.json"
        if not report.resolve().is_relative_to(ARTIFACTS.resolve()):
            raise ValueError("native report path escapes artifacts")
        report.unlink(missing_ok=True)
        env = os.environ.copy()
        env.update(SHADCN_CAPTURE="1", SHADCN_STYLE=style, SHADCN_SLIDER_CASE=name)
        with (ARTIFACTS / f"native-slider-form-{style}-{name}.log").open("w", encoding="utf-8") as log:
            subprocess.run([str(exe)], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                           check=True, timeout=60)
        paths.append(str(report))
        if len(paths) % 5 == 0:
            print(f"{len(paths)}/{len(source['reports'])} native form scenes captured", flush=True)
    output = ARTIFACTS / "native-slider-form-comparison.json"
    subprocess.run([sys.executable, str(ROOT / "tools/compare_slider_forms.py"), "--complete",
                    "--output", str(output), *paths], cwd=ROOT, check=True)
    result = json.loads(output.read_text(encoding="utf-8"))
    result["native_binary_sha256"] = hashlib.sha256(exe.read_bytes()).hexdigest()
    output.write_text(json.dumps(result, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
