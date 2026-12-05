"""Capture the stock, grayscale, LCD and raw-coverage Button text comparisons."""
import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path
from uuid import uuid4

from compare_button_font_raster import compare_matrix
from native_capture import ARTIFACTS, ROOT, binary_hash

PROFILES = ("native-gray", "native-rgb", "native-raw")


def run_capture(executable, output):
    digest = binary_hash(executable)
    output.mkdir(parents=True)
    subprocess.run(
        ["node", str(ROOT / "reference/capture-button-font-raster.mjs"), str(output)],
        cwd=ROOT, check=True, timeout=90,
    )
    options = {}
    if os.name == "nt":
        startup = subprocess.STARTUPINFO()
        startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        startup.wShowWindow = subprocess.SW_HIDE
        options["startupinfo"] = startup
    for profile in PROFILES:
        for style in ("nova", "vega"):
            for mode in ("light", "dark"):
                name = f"{profile}-{style}-{mode}"
                env = dict(os.environ, SHADCN_STYLE=style, SHADCN_MODE=mode,
                           SHADCN_FONT_RASTER=profile, SHADCN_FONT_ARTIFACTS=str(output))
                with (output / f"{name}.log").open("w", encoding="utf-8") as log:
                    subprocess.run([str(executable)], cwd=ROOT, env=env,
                                   stdout=log, stderr=subprocess.STDOUT,
                                   check=True, timeout=45, **options)
                print(f"{name} captured", flush=True)
    if binary_hash(executable) != digest:
        raise ValueError("Native binary changed during the raster capture")
    report = compare_matrix(output)
    report["nativeBinarySha256"] = digest
    report["nativeSources"] = {
        name: hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "examples/button_font_raster.rs", "src/button.rs",
                     "src/button/skin.rs", "src/theme.rs", "assets/Inter.ttf",
                     "assets/Shadcn-Optical.ttc")
    }
    (output / "comparison.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8",
    )
    print(f"{len(report['samples'])} authored Button labels compared in {output}")
    print(json.dumps(report["summary"], indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path, help="Release Button font example")
    args = parser.parse_args()
    run_capture(args.exe.resolve(strict=True), ARTIFACTS / "button-font-raster" / uuid4().hex)


if __name__ == "__main__":
    main()
