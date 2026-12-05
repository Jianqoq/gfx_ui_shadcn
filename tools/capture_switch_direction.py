"""Compare the official installed RTL Switch and real DX12 interaction and paint."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from uuid import uuid4

from native_capture import ARTIFACTS, ROOT, binary_hash
from png_pixels import read_png
from switch_paint import require_matching_switch_paint

STYLES = ("nova", "vega")
MODES = ("light", "dark")
PHASES = ("initial", "checked", "context-only", "layout-rtl", "rtl-space", "rtl-padded", "reset")


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def control_region(track, thumb):
    # Include the checked thumb even when a nested LTR override protrudes past its track.
    left = min(track[0] - 4, thumb[0] - 2)
    top = min(track[1] - 4, thumb[1] - 2)
    right = max(track[0] + track[2] + 4, thumb[0] + thumb[2] + 2)
    bottom = max(track[1] + track[3] + 4, thumb[1] + thumb[3] + 2)
    return tuple(map(round, (left, top, right, bottom)))


def compare(directory):
    oracle = read(directory / "browser.json")
    upstream = read(ROOT / "upstream/manifest.json")
    assert oracle["commit"] == upstream["commit"] == oracle["rtlTransformerCommit"]
    for name, digest in oracle["sources"].items():
        assert sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    matrix = {(item["style"], item["mode"]): item for item in oracle["reports"]}
    assert len(oracle["reports"]) == len(matrix) == 4
    assert matrix.keys() == {(style, mode) for style in STYLES for mode in MODES}
    cases = pixels = peak = 0
    peak_mean = geometry = 0.0
    for (style, mode), browser in matrix.items():
        native = read(directory / f"native-{style}-{mode}.json")
        assert (native["style"], native["mode"]) == (style, mode)
        assert tuple(state["phase"] for state in browser["states"]) == PHASES
        for expected, actual in zip(browser["states"], native["states"], strict=True):
            phase = expected["phase"]
            identity = (style, mode, phase)
            for key in ("phase", "focus", "focusVisible", "changes"):
                assert actual[key] == expected[key], (identity, key, expected[key], actual[key])
            tail = f"{style}-{mode}-{phase}.png"
            size, source = read_png(directory / f"browser-{tail}")
            native_size, native_pixels = read_png(directory / f"native-{tail}")
            assert size == native_size == (260, 140)
            assert expected["controls"].keys() == actual["controls"].keys()
            for part, reference in expected["controls"].items():
                actual_part = actual["controls"][part]
                for key in ("trackBox", "thumbBox"):
                    target, measured = reference[key], actual_part[key]
                    delta = max(abs(a - b) for a, b in zip(target, measured, strict=True))
                    assert delta < 0.016, (identity, part, key, target, measured)
                    geometry = max(delta, geometry)
                assert actual_part["checked"] == reference["checked"], (identity, part, actual_part)
                left, top, right, bottom = control_region(reference["trackBox"], reference["thumbBox"])
                deltas = [
                    max(abs(a - b) for a, b in zip(source(x, y), native_pixels(x, y), strict=True))
                    for x in range(left, right) for y in range(top, bottom)
                ]
                mean, maximum = sum(deltas) / len(deltas), max(deltas)
                require_matching_switch_paint(
                    mean, maximum, source, native_pixels, reference["trackBox"],
                    (identity, part), focused=expected["focus"] == part and expected["focusVisible"],
                )
                peak_mean, peak = max(peak_mean, mean), max(peak, maximum)
                pixels += len(deltas)
            cases += 1
    return {
        "upstream": oracle["commit"], "browser": oracle["browser"],
        "rtlTransformerBlob": oracle["rtlTransformerBlob"], "browserSources": oracle["sources"],
        "scenes": len(matrix), "states": cases, "framePairs": cases, "maxGeometryDelta": geometry,
        "pixelSamples": pixels, "maxRegionMeanRgbDelta": peak_mean, "maxRgbDelta": peak,
        "browserMotionSamples": next(iter(matrix.values()))["midpoint"],
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(["node", str(ROOT / "reference/capture-switch-direction.mjs"), str(directory)],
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
                       SHADCN_SWITCH_DIRECTION_ARTIFACTS=str(directory))
            with (directory / f"native-{style}-{mode}.log").open("w", encoding="utf-8") as stream:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=stream,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    report = compare(directory)
    report["nativeBinarySha256"] = before
    report["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "src/switch.rs", "src/layout_direction.rs", "src/scoped.rs",
                     "examples/switch_direction.rs", "tests/switch_direction.rs",
                     "tools/capture_switch_direction.py", "tools/switch_paint.py")
    }
    (directory / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Switch direction comparison passed in {directory}")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True, help="Release native direction fixture")
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "switch-direction" / uuid4().hex)
