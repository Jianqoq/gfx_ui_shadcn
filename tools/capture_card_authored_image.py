"""Capture and compare the pinned Card image selector in Chromium and native DX12."""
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
PHASES = ("image", "other", "small-image", "small-other", "restored")
MEDIAS = ("media", "tail")


def compare_paint(directory, style, mode, expected):
    name = f"{style}-{mode}-{expected['phase']}.png"
    size, source = read_png(directory / f"browser-{name}")
    native_size, native = read_png(directory / f"native-{name}")
    assert size == native_size == (368, 384)
    count = delta = 0
    for part in MEDIAS:
        x, y, width, height = map(round, expected["layout"][part])
        points = [(x + 1, y + 1), (x + width - 2, y + 1),
                  (x + 1, y + height - 2), (x + width - 2, y + height - 2),
                  (x + width // 2, y + height // 2)]
        assert source(*points[-1]) == (66, 135, 200), (name, part, "cover image missing")
        for point in points:
            want, got = source(*point), native(*point)
            difference = max(abs(a - b) for a, b in zip(want, got, strict=True))
            assert difference <= 2, (name, part, point, want, got)
            count += 1
            delta = max(delta, difference)
    return count, delta


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def compare(directory):
    browser = read(directory / "browser.json")
    assert browser["commit"] == read(ROOT / "upstream/manifest.json")["commit"]
    for name, digest in browser["sources"].items():
        assert sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    reports = {(report["style"], report["mode"]): report for report in browser["reports"]}
    assert len(browser["reports"]) == 4 and reports.keys() == {
        (style, mode) for style in STYLES for mode in MODES
    }

    count = pixels = max_delta = activations = 0
    max_geometry = 0.0
    for (style, mode), reference in reports.items():
        actual = read(directory / f"native-{style}-{mode}.json")
        assert (actual["style"], actual["mode"]) == (style, mode)
        assert reference["activations"] == actual["activations"] == 2
        activations += actual["activations"]
        for report in (reference, actual):
            assert tuple(item["phase"] for item in report["states"]) == PHASES
        for expected, state in zip(reference["states"], actual["states"], strict=True):
            assert expected["topPadding"] == state["topPadding"], (style, mode, state)
            assert expected["layout"].keys() == state["layout"].keys()
            for name, bounds in expected["layout"].items():
                measured = state["layout"][name]
                delta = max(abs(a - b) for a, b in zip(bounds, measured, strict=True))
                assert delta < 0.045, (style, mode, state["phase"], name, bounds, measured)
                max_geometry = max(max_geometry, delta)
                count += 1
            samples, delta = compare_paint(directory, style, mode, expected)
            pixels += samples
            max_delta = max(max_delta, delta)
    return {
        "upstream": browser["commit"], "browser": browser["browser"],
        "browserSources": browser["sources"], "scenes": len(reports), "states": len(reports) * len(PHASES),
        "boxes": count, "maxGeometryDelta": max_geometry, "pixelSamples": pixels,
        "maxRgbDelta": max_delta, "nativeActivations": activations,
    }


def run(executable, directory):
    before = binary_hash(executable)
    directory.mkdir(parents=True)
    subprocess.run(
        ["node", str(ROOT / "reference/capture-card-authored-image.mjs"), str(directory)],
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
                       SHADCN_CARD_IMAGE_ARTIFACTS=str(directory))
            with (directory / f"native-{style}-{mode}.log").open("w", encoding="utf-8") as log:
                subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                               stderr=subprocess.STDOUT, check=True, timeout=45, **options)
            print(f"{style}/{mode} native scene captured", flush=True)
    assert binary_hash(executable) == before
    result = compare(directory)
    result["nativeBinarySha256"] = before
    result["nativeSources"] = {
        name: sha256((ROOT / name).read_bytes()).hexdigest()
        for name in ("Cargo.lock", "examples/card_authored_image.rs", "src/card.rs",
                     "src/card/media.rs", "src/card/context.rs", "src/data/source.rs")
    }
    (directory / "comparison.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(f"Card image comparison passed in {directory}")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True, help="Release native Card fixture")
    args = parser.parse_args()
    run(args.exe.resolve(strict=True), ARTIFACTS / "card-authored-image" / uuid4().hex)
