"""Compare pinned FieldLabel focus paint with physical native Switch composition."""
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
PHASES = ("initial", "peer", "wrapped", "checked", "invalid", "bare", "outside", "pointer")


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def samples(box):
    x, y, width, height = map(round, box)
    if width > 100:
        # The outside ring and border belong to the wrapper, independent of descendant paint.
        xs = (x + width // 4, x + width // 2, x + 3 * width // 4)
        ys = (y + height // 3, y + height * 2 // 3)
        return ([(i, j) for i in xs for j in (y - 2, y, y + height - 1, y + height + 1)]
                + [(i, j) for j in ys for i in (x - 2, x, x + width - 1, x + width + 1)])
    return [(i, j) for i in range(x - 4, x + width + 4)
            for j in range(y - 4, y + height + 5)]


def compare(directory):
    reference = read(directory / "browser.json")
    assert reference["commit"] == read(ROOT / "upstream/manifest.json")["commit"]
    for name, digest in reference["sources"].items():
        assert sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    matrix = {(item["style"], item["mode"]): item for item in reference["reports"]}
    assert len(reference["reports"]) == len(matrix) == 4
    assert matrix.keys() == {(style, mode) for style in STYLES for mode in MODES}
    peak_mean = peak = cases = pixels = 0
    geometry = 0.0
    for (style, mode), browser in matrix.items():
        native = read(directory / f"native-{style}-{mode}.json")
        assert (native["style"], native["mode"]) == (style, mode)
        assert tuple(state["phase"] for state in browser["states"]) == PHASES
        for expected, actual in zip(browser["states"], native["states"], strict=True):
            phase = expected["phase"]
            assert actual["phase"] == phase and actual["focus"] == expected["focus"], (
                style, mode, expected, actual)
            tail = f"{style}-{mode}-{phase}.png"
            size, source = read_png(directory / f"browser-{tail}")
            native_size, native_pixels = read_png(directory / f"native-{tail}")
            assert size == native_size == (320, 190)
            assert expected["paint"].keys() == actual["paint"].keys()
            for part, browser_part in expected["paint"].items():
                native_part = actual["paint"][part]
                expected_box, actual_box = browser_part["bounds"], native_part["bounds"]
                delta = max(abs(a - b) for a, b in zip(expected_box, actual_box, strict=True))
                assert delta < 0.016, (tail, part, expected_box, actual_box)
                assert native_part["checked"] == browser_part["checked"], (tail, part, native_part)
                geometry = max(delta, geometry)
                deltas = [max(abs(a - b) for a, b in zip(source(*point), native_pixels(*point), strict=True))
                          for point in samples(expected_box)]
                mean, maximum = sum(deltas) / len(deltas), max(deltas)
                assert mean <= 1.7 and maximum <= 32, (tail, part, mean, maximum)
                peak_mean, peak = max(peak_mean, mean), max(peak, maximum)
                pixels += len(deltas)
            cases += 1
    return {
        "upstream": reference["commit"], "browser": reference["browser"],
        "browserSources": reference["sources"], "scenes": len(matrix),
        "states": cases, "framePairs": cases, "maxGeometryDelta": geometry,
        "pixelSamples": pixels, "maxRegionMeanRgbDelta": peak_mean, "maxRgbDelta": peak,
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(["node", str(ROOT / "reference/capture-switch-field-label.mjs"), str(directory)],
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
                       SHADCN_SWITCH_FIELD_ARTIFACTS=str(directory))
            with (directory / f"native-{style}-{mode}.log").open("w", encoding="utf-8") as stream:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=stream,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    report = compare(directory)
    report["nativeBinarySha256"] = before
    report["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "src/field/label.rs", "src/field/label/tests.rs",
                     "src/switch.rs", "src/data/source.rs", "src/label/link.rs",
                     "examples/switch_field_label.rs", "tools/capture_switch_field_label.py")
    }
    (directory / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Switch FieldLabel comparison passed in {directory}")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--exe", type=Path, required=True, help="Release native Switch FieldLabel fixture")
    args = p.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "switch-field-label" / uuid4().hex)
