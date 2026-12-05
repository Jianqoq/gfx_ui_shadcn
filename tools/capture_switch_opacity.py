"""Compare Switch root opacity with authored overflow in Chromium and native DX12."""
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
    "initial", "focused", "disabled", "enabled", "disabled-unfocused",
    "sibling-label", "wrapped-label", "wrapped-switch", "disabled-labels",
)
CAPTURES = set(PHASES[:5])
AUTHORED_SAMPLES = ((68, 37), (68, 41), (82, 39), (97, 44), (125, 42))


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def difference(source, native, point):
    return max(abs(a - b) for a, b in zip(source(*point), native(*point), strict=True))


def compare(directory):
    oracle = read(directory / "browser.json")
    assert oracle["commit"] == read(ROOT / "upstream/manifest.json")["commit"]
    for name, digest in oracle["sources"].items():
        assert sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    reports = {(report["style"], report["mode"]): report for report in oracle["reports"]}
    assert len(oracle["reports"]) == len(reports) == 4
    assert reports.keys() == {(style, mode) for style in STYLES for mode in MODES}
    states = frames = pixels = max_rgb = max_authored = 0
    max_box = max_mean = 0.0
    for (style, mode), reference in reports.items():
        native_report = read(directory / f"native-{style}-{mode}.json")
        assert (native_report["style"], native_report["mode"]) == (style, mode)
        assert tuple(state["phase"] for state in reference["states"]) == PHASES
        for expected, actual in zip(reference["states"], native_report["states"], strict=True):
            identity = (style, mode, expected["phase"])
            for key in ("phase", "focused", "disabled", "labelled"):
                assert expected[key] == actual[key], (identity, key, expected[key], actual[key])
            assert expected["boxes"].keys() == actual["boxes"].keys()
            for id, target in expected["boxes"].items():
                measured = actual["boxes"][id]
                delta = max(abs(a - b) for a, b in zip(target, measured, strict=True))
                assert delta < 0.016, (identity, id, target, measured)
                max_box = max(max_box, delta)
            states += 1
            if expected["phase"] not in CAPTURES:
                continue
            suffix = "-".join(identity) + ".png"
            source_size, source = read_png(directory / f"browser-{suffix}")
            native_size, native = read_png(directory / f"native-{suffix}")
            assert source_size == native_size == (150, 124)
            for p in AUTHORED_SAMPLES:
                delta = difference(source, native, p)
                assert delta <= 1, (identity, p, source(*p), native(*p))
                max_authored = max(max_authored, delta)
            samples = [difference(source, native, (x, y))
                       for x in range(44, 107) for y in range(31, 61)]
            mean = sum(samples) / len(samples)
            peak = max(samples)
            assert mean <= 1.35 and peak <= 32, (identity, mean, peak)
            max_rgb = max(max_rgb, peak)
            max_mean = max(max_mean, mean)
            pixels += len(samples)
            frames += 1
    return {
        "upstream": oracle["commit"], "browser": oracle["browser"], "browserSources": oracle["sources"],
        "scenes": len(reports), "states": states, "framePairs": frames, "maxGeometryDelta": max_box,
        "pixelSamples": pixels, "maxRegionMeanRgbDelta": max_mean, "maxRgbDelta": max_rgb,
        "maxAuthoredSampleRgbDelta": max_authored,
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(["node", str(ROOT / "reference/capture-switch-opacity.mjs"), str(directory)],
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
                       SHADCN_SWITCH_OPACITY_ARTIFACTS=str(directory))
            with (directory / f"native-{style}-{mode}.log").open("w", encoding="utf-8") as log:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    report = compare(directory)
    report["nativeBinarySha256"] = before
    report["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "src/switch.rs", "src/motion.rs", "examples/switch_opacity.rs",
                     "tools/capture_switch_opacity.py")
    }
    (directory / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Switch root opacity comparison passed in {directory}")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "switch-opacity" / uuid4().hex)
