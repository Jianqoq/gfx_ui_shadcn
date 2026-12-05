"""Compare pinned browser Switch interactions and native DX12 paint."""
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
PHASES = ("initial", "miss", "expanded", "reset", "focus", "space", "enter", "inert", "small")
FRAMES = ("initial", "expanded", "focus", "enter", "small")
BOXES = ((112, 40, 32, 18), (112, 88, 32, 18), (190, 88, 24, 14),
         (112, 145, 32, 18), (190, 145, 24, 14))


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def compare_paint(directory, stem, focused_phases):
    reports = []
    for phase in FRAMES:
        name = f"{stem}-{phase}.png"
        browser_size, browser = read_png(directory / f"browser-{name}")
        native_size, native = read_png(directory / f"native-{name}")
        assert browser_size == native_size == (288, 190)
        for x, y, width, height in BOXES:
            deltas = [
                max(abs(a - b) for a, b in zip(browser(i, j), native(i, j), strict=True))
                for j in range(y - 4, y + height + 5)
                for i in range(x - 4, x + width + 4)
            ]
            mean, peak = sum(deltas) / len(deltas), max(deltas)
            require_matching_switch_paint(
                mean, peak, browser, native, (x, y, width, height),
                (name, x, y), focused=phase in focused_phases and (x, y) == BOXES[0][:2],
            )
            reports.append((len(deltas), mean, peak))
    return reports


def compare(directory):
    reference = read(directory / "browser.json")
    assert reference["commit"] == read(ROOT / "upstream/manifest.json")["commit"]
    for name, digest in reference["sources"].items():
        assert sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    expected_scenes = {(style, mode) for style in STYLES for mode in MODES}
    scenes = {(report["style"], report["mode"]): report for report in reference["reports"]}
    assert len(reference["reports"]) == len(scenes) == len(expected_scenes)
    assert scenes.keys() == expected_scenes
    pixels = []
    max_geometry = 0.0
    checked_states = 0
    for (style, mode), browser in scenes.items():
        native = read(directory / f"native-{style}-{mode}.json")
        assert (native["style"], native["mode"]) == (style, mode)
        assert browser["surface"].keys() == native["bounds"].keys()
        for control, surface in browser["surface"].items():
            bounds = native["bounds"][control]
            delta = max(abs(a - b) for a, b in zip(bounds, surface["bounds"], strict=True))
            assert delta < 0.016, (style, mode, control, bounds, surface["bounds"])
            max_geometry = max(max_geometry, delta)
            assert surface["xHits"] == [[i <= 11, i < 11] for i in range(15)]
            assert surface["yHits"] == [[i <= 7, i < 7] for i in range(11)]
            assert surface["track"] == ["all", "0.15s", "cubic-bezier(0.4, 0, 0.2, 1)"]
            assert surface["thumb"][1:] == surface["track"][1:]
            assert (surface["shadow"] == "none") == (style == "nova")
        assert tuple(item["phase"] for item in browser["states"]) == PHASES
        for expected, actual in zip(browser["states"], native["states"], strict=True):
            # Native reports semantic focus. The focus-visible styling is compared in paint.
            expected = {key: value for key, value in expected.items() if key != "focusVisible"}
            assert actual == expected, (style, mode, expected, actual)
            checked_states += 1
        focused = {state["phase"] for state in browser["states"] if state["focusVisible"]}
        pixels.extend(compare_paint(directory, f"{style}-{mode}", focused))
    return {
        "upstream": reference["commit"], "browser": reference["browser"],
        "browserSources": reference["sources"], "scenes": len(scenes), "states": checked_states,
        "framePairs": len(scenes) * len(FRAMES), "controlRegions": len(pixels),
        "pixelSamples": sum(count for count, _, _ in pixels), "maxRegionMeanRgbDelta": max(
            mean for _, mean, _ in pixels), "maxRgbDelta": max(peak for _, _, peak in pixels),
        "maxGeometryDelta": max_geometry,
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(
        ["node", str(ROOT / "reference/capture-switch-surface.mjs"), str(directory)],
        cwd=ROOT, check=True, timeout=90,
    )
    options = {}
    if os.name == "nt":
        startup = subprocess.STARTUPINFO()
        startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        startup.wShowWindow = subprocess.SW_HIDE
        options["startupinfo"] = startup
    for style in STYLES:
        for mode in MODES:
            env = dict(os.environ, SHADCN_STYLE=style, SHADCN_MODE=mode,
                       SHADCN_SWITCH_ARTIFACTS=str(directory))
            log = directory / f"native-{style}-{mode}.log"
            with log.open("w", encoding="utf-8") as stream:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=stream,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    report = compare(directory)
    report["nativeBinarySha256"] = before
    report["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "src/switch.rs", "src/checkable.rs", "src/checkable/model.rs",
                     "src/motion.rs", "examples/switch_surface.rs", "tests/switch_surface.rs",
                     "tools/capture_switch_surface.py", "tools/switch_paint.py")
    }
    (directory / "comparison.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Switch comparison passed in {directory}")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True, help="Release native Switch fixture")
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "switch-surface" / uuid4().hex)
