"""Compare actual Checkbox fill in the pinned browser and native DX12 windows."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess

from native_capture import ROOT, binary_hash
from png_pixels import read_png


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def fill(directory, side, row):
    size, pixel = read_png(directory / f"{side}-{row['phase']}.png")
    assert size == (320, 192), size
    samples = []
    for x, y, width, height in row["bounds"]:
        assert (width, height) == (16, 16), (side, row)
        # A solid fill point away from the rounded corner and the indicator.
        samples.append(pixel(round(x) + 4, round(y) + 6))
    return samples


def run(executable, output):
    output.mkdir(parents=True, exist_ok=True)
    before = binary_hash(executable)
    subprocess.run(
        ["node", str(ROOT / "reference/capture-checkbox-field-opacity.mjs"), str(output)],
        cwd=ROOT, check=True, timeout=90,
    )
    browser = read(output / "browser.json")
    options = {}
    if os.name == "nt":
        startup = subprocess.STARTUPINFO()
        startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        startup.wShowWindow = subprocess.SW_HIDE
        options["startupinfo"] = startup
    cases = []
    failures = []
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            directory = output / f"{style}-{mode}"
            env = dict(os.environ, SHADCN_STYLE=style, SHADCN_MODE=mode,
                       SHADCN_CHECKBOX_FIELD_ARTIFACTS=str(directory))
            with (directory / "native.log").open("w", encoding="utf-8") as log:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                               stderr=subprocess.STDOUT, check=True, timeout=50, **options)
            for web, native in zip(read(directory / "browser.json"), read(directory / "native.json"), strict=True):
                assert web["phase"] == native["phase"]
                expected = fill(directory, "browser", web)
                actual = fill(directory, "native", native)
                deltas = [max(abs(a - b) for a, b in zip(e, n, strict=True))
                          for e, n in zip(expected, actual, strict=True)]
                row = dict(style=style, mode=mode, phase=web["phase"], opacity=web["opacity"],
                           browser=expected, native=actual, maxChannelDelta=max(deltas))
                cases.append(row)
                if row["maxChannelDelta"] > 1:
                    failures.append(row)
    assert binary_hash(executable) == before
    native_inputs = ["Cargo.lock", "src/checkbox.rs", "src/checkable/model.rs", "src/fieldset.rs",
                     "src/field/container.rs", "src/data.rs", "src/data/source.rs",
                     "src/data/native_disabled.rs", "src/interaction.rs", "src/text_field/view.rs",
                     "src/button/skin.rs", "examples/checkbox_field_opacity.rs",
                     "tools/capture_checkbox_field_opacity.py"]
    native_sources = {file: sha256((ROOT / file).read_bytes()).hexdigest() for file in native_inputs}
    summary = dict(upstream=browser["upstream"], chromium=browser["chromium"], browserSources=browser["sources"],
                   nativeSources=native_sources, nativeExecutable=before, cases=cases,
                   mismatches=len(failures), samplePairs=sum(len(r["browser"]) for r in cases))
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    if failures:
        print(json.dumps(failures[:3], indent=2))
        raise SystemExit(1)
    print(f"Checkbox Field opacity matched {len(cases)} states, {summary['samplePairs']} fill samples")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), args.output.resolve())