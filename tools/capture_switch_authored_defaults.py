"""Compare Switch change/default actions, form ownership and paint in native DX12 and Chromium."""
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
    "initial", "anchor-click", "anchor-enter", "anchor-space", "anchor-cancel-default",
    "anchor-cancel-component", "anchor-cancel-both", "anchor-cancel-change", "custom-enter",
    "custom-space", "submit-click", "submit-implicit", "submit-cancel-component", "reset-click",
    "readonly-anchor-space", "readonly-anchor-enter", "readonly-submit", "readonly-implicit",
    "readonly-cancel-default", "readonly-reset", "fieldset-anchor", "fieldset-implicit",
    "disabled-anchor", "disabled-implicit",
)
CAPTURES = {"anchor-enter", "custom-space", "readonly-submit", "disabled-anchor"}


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
    max_mean = max_box = 0.0
    for (style, mode), reference in reports.items():
        native = read(directory / f"native-{style}-{mode}.json")
        assert (native["style"], native["mode"]) == (style, mode)
        assert tuple(state["phase"] for state in reference["states"]) == PHASES
        for expected, actual in zip(reference["states"], native["states"], strict=True):
            phase = expected["phase"]
            identity = (style, mode, phase)
            for key in ("phase", "events", "entries", "destination"):
                assert actual[key] == expected[key], (identity, key, expected[key], actual[key])
            assert actual["controls"].keys() == expected["controls"].keys()
            if phase in CAPTURES:
                suffix = f"{style}-{mode}-{phase}.png"
                source_size, source_pixels = read_png(directory / f"browser-{suffix}")
                native_size, native_pixels = read_png(directory / f"native-{suffix}")
                assert source_size == native_size == (230, 110)
                frames += 1
            for id, e in expected["controls"].items():
                a = actual["controls"][id]
                assert a["checked"] == e["checked"], (identity, id, e["checked"], a["checked"])
                for key in ("box", "thumb"):
                    measured, target = a[key], e[key]
                    delta = max(abs(i - j) for i, j in zip(measured, target, strict=True))
                    assert delta < 0.016, (identity, id, key, target, measured)
                    max_box = max(max_box, delta)
                if phase in CAPTURES:
                    x, y, width, height = e["box"]
                    deltas = [
                        max(abs(a - b) for a, b in zip(source_pixels(i, j), native_pixels(i, j), strict=True))
                        for i in range(round(x - 4), round(x + width + 4))
                        for j in range(round(y - 4), round(y + height + 4))
                    ]
                    mean, peak = sum(deltas) / len(deltas), max(deltas)
                    # Same known separately composited disabled/focused ring as the root matrix.
                    limit = 1.35 if phase == "disabled-anchor" and id == "anchor" else 1.25
                    assert mean <= limit and peak <= 32, (identity, id, mean, peak)
                    max_mean, maximum = max(max_mean, mean), max(maximum, peak)
                    pixels += len(deltas)
            states += 1
    return {
        "upstream": oracle["commit"], "browser": oracle["browser"], "browserSources": oracle["sources"],
        "scenes": len(reports), "states": states, "framePairs": frames, "maxGeometryDelta": max_box,
        "pixelSamples": pixels, "maxRegionMeanRgbDelta": max_mean, "maxRgbDelta": maximum,
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(["node", str(ROOT / "reference/capture-switch-authored-defaults.mjs"), str(directory)],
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
                       SHADCN_SWITCH_DEFAULTS_ARTIFACTS=str(directory))
            with (directory / f"native-{style}-{mode}.log").open("w", encoding="utf-8") as log:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    report = compare(directory)
    report["nativeBinarySha256"] = before
    report["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "src/authored_link.rs", "src/form/model/button.rs", "src/interaction.rs",
                     "src/switch.rs", "src/switch/activation.rs", "src/switch/attributes.rs", "src/switch/tests.rs",
                     "examples/switch_authored_defaults.rs", "tools/capture_switch_authored_defaults.py")
    }
    (directory / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Switch authored default-action comparison passed in {directory}")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "switch-authored-defaults" / uuid4().hex)
