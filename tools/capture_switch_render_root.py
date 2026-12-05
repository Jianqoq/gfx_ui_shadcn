"""Compare authored Switch roots in pinned Chromium and real native DX12 windows."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from uuid import uuid4

from native_capture import ARTIFACTS, ROOT, binary_hash
from png_pixels import read_png

STYLES = ("nova", "vega")
MODES = ("light", "dark")
PHASES = (
    "initial", "native-enter", "custom-enter", "custom-space", "child-click", "padding-click",
    "cancel-native", "cancel-custom", "read-only", "disabled-native", "disabled-custom",
    "disabled-fieldset", "fieldset-custom", "fieldset-cleared",
)
CAPTURES = {"initial", "native-enter", "child-click", "disabled-custom"}


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def compare(directory):
    oracle = read(directory / "browser.json")
    assert oracle["commit"] == read(ROOT / "upstream/manifest.json")["commit"]
    for name, digest in oracle["sources"].items():
        assert sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    reports = {(report["style"], report["mode"]): report for report in oracle["reports"]}
    assert len(oracle["reports"]) == len(reports) == 4
    assert reports.keys() == {(style, mode) for style in STYLES for mode in MODES}

    states = frames = pixels = maximum = 0
    peak_mean = max_geometry = 0.0
    for (style, mode), reference in reports.items():
        native = read(directory / f"native-{style}-{mode}.json")
        assert (native["style"], native["mode"]) == (style, mode)
        assert tuple(state["phase"] for state in reference["states"]) == PHASES
        for expected, actual in zip(reference["states"], native["states"], strict=True):
            phase = expected["phase"]
            identity = (style, mode, phase)
            for key in ("phase", "focus", "focusVisible", "events", "entries"):
                assert actual[key] == expected[key], (identity, key, expected[key], actual[key])
            assert actual["controls"].keys() == expected["controls"].keys()
            if phase in CAPTURES:
                suffix = f"{style}-{mode}-{phase}.png"
                source_size, source_pixels = read_png(directory / f"browser-{suffix}")
                native_size, native_pixels = read_png(directory / f"native-{suffix}")
                assert source_size == native_size == (230, 110)
                frames += 1
            for id, expected_control in expected["controls"].items():
                actual_control = actual["controls"][id]
                for key in ("checked", "disabled", "readOnly", "required"):
                    assert actual_control[key] == expected_control[key], (identity, id, key)
                for key in ("box", "thumb"):
                    target, measured = expected_control[key], actual_control[key]
                    delta = max(abs(a - b) for a, b in zip(target, measured, strict=True))
                    assert delta < 0.016, (identity, id, key, target, measured)
                    max_geometry = max(max_geometry, delta)
                if phase in CAPTURES:
                    x, y, width, height = expected_control["box"]
                    deltas = [
                        max(abs(a - b) for a, b in zip(source_pixels(i, j), native_pixels(i, j), strict=True))
                        for i in range(round(x - 4), round(x + width + 4))
                        for j in range(round(y - 4), round(y + height + 4))
                    ]
                    mean, peak = sum(deltas) / len(deltas), max(deltas)
                    # A programmatically focused disabled Switch blends its exterior
                    # ring separately from its faded track on native. Its antialiased
                    # join differs slightly from the browser's single opacity group.
                    mean_limit = 1.35 if phase == "disabled-custom" and id == "custom" else 1.25
                    assert mean <= mean_limit and peak <= 32, (identity, id, mean, peak)
                    peak_mean, maximum = max(peak_mean, mean), max(maximum, peak)
                    pixels += len(deltas)
            states += 1
    return {
        "upstream": oracle["commit"], "browser": oracle["browser"], "browserSources": oracle["sources"],
        "scenes": len(reports), "states": states, "framePairs": frames, "maxGeometryDelta": max_geometry,
        "pixelSamples": pixels, "maxRegionMeanRgbDelta": peak_mean, "maxRgbDelta": maximum,
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(["node", str(ROOT / "reference/capture-switch-render-root.mjs"), str(directory)],
                   cwd=ROOT, check=True, timeout=90)
    options = {}
    if os.name == "nt":
        startup = subprocess.STARTUPINFO()
        startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        startup.wShowWindow = subprocess.SW_HIDE
        options["startupinfo"] = startup
    for style in STYLES:
        for mode in MODES:
            env = dict(os.environ, SHADCN_STYLE=style, SHADCN_MODE=mode,
                       SHADCN_SWITCH_RENDER_ROOT_ARTIFACTS=str(directory))
            with (directory / f"native-{style}-{mode}.log").open("w", encoding="utf-8") as log:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    report = compare(directory)
    report["nativeBinarySha256"] = before
    report["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "src/checkable.rs", "src/checkable/model.rs", "src/switch.rs",
                     "src/switch/tests.rs", "src/switch/attributes.rs", "examples/switch_render_root.rs", "tools/capture_switch_render_root.py")
    }
    (directory / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Switch authored root comparison passed in {directory}")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True, help="Release native Switch fixture")
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "switch-render-root" / uuid4().hex)
