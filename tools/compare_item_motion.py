"""Compare the actual source and native Item fill, border and focus-ring samples."""

import argparse
from hashlib import sha256
import json
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts/item-motion"
POINTS = {"fill": (180, 18), "border": (180, 4), "ring": (180, 2)}
PHASES = ("hover", "leave", "focus", "blur")
TIMES = (0, 50, 100)
NATIVE_SOURCES = ("Cargo.lock", "src/item.rs", "src/item/skin.rs", "src/item/paint.rs",
                  "src/interaction.rs", "src/motion.rs",
                  "examples/item_motion.rs", "tools/compare_item_motion.py",
                  "tools/capture_item_accessible_name.ps1")


def hash_file(path):
    return sha256(path.read_bytes()).hexdigest()


def read_points(png):
    with Image.open(png) as image:
        if image.size != (232, 64):
            raise ValueError(f"Unexpected Item fixture crop: {png}")
        rgb = image.convert("RGB")
        return {name: rgb.getpixel(point) for name, point in POINTS.items()}


def compare(executable, freeze):
    browser = json.loads((ARTIFACTS / "browser.json").read_bytes())
    if browser["executable"] != hash_file(executable):
        raise ValueError("The native Item motion executable changed")
    for name, expected in browser["sources"].items():
        if hash_file(ROOT / name) != expected:
            raise ValueError(f"The captured browser reference changed: {name}")
    expected_profiles = [("nova", "light"), ("nova", "dark"), ("vega", "light"), ("vega", "dark")]
    if [(row["style"], row["mode"]) for row in browser["reports"]] != expected_profiles:
        raise ValueError("Missing or duplicate Item theme result")

    differences = []
    examples = {}
    comparisons = 0
    for report in browser["reports"]:
        name = f"{report['style']}-{report['mode']}"
        directory = ARTIFACTS / name
        if tuple(phase["phase"] for phase in report["phases"]) != PHASES:
            raise ValueError(f"Missing or duplicate Item interaction phase: {name}")
        for phase in report["phases"]:
            if tuple(frame["ms"] for frame in phase["frames"]) != TIMES:
                raise ValueError(f"Missing or duplicate Item transition sample: {name}/{phase['phase']}")
            for values in phase["frames"]:
                sample = f"{phase['phase']}-{values['ms']}"
                pair = {side: directory / f"{side}-{sample}.png" for side in ("browser", "native")}
                points = {side: read_points(image) for side, image in pair.items()}
                values["pixels"] = points
                for layer in POINTS:
                    left, right = points["native"][layer], points["browser"][layer]
                    delta = max(abs(a - b) for a, b in zip(left, right, strict=True))
                    if delta > 3:
                        differences.append(f"{name}/{sample}/{layer}: native {left} vs Chromium {right}")
                    comparisons += 1
                if sample in ("focus-0", "blur-0"):
                    for side, image in pair.items():
                        examples[f"{side}-item-motion-{name}-{sample}.png"] = image
    if differences:
        raise ValueError("\n".join(differences))

    if freeze:
        windows = json.loads((ARTIFACTS / "windows-names.json").read_bytes())
        if windows["executable"] != browser["executable"]:
            raise ValueError("The accessibility evidence used a different executable")
        expected_names = [{"style": style, "mode": mode, "name": "Release notes",
                           "role": "ControlType.Hyperlink"} for style, mode in expected_profiles]
        if windows["profiles"] != expected_names:
            raise ValueError("Windows names did not match the official Item's rendered title")
        shots = ROOT / "docs/screenshots"
        paint = {}
        for name, source in examples.items():
            (shots / name).write_bytes(source.read_bytes())
            paint[name] = hash_file(source)
        browser["paint"] = paint
        browser["windows_accessibility"] = windows
        browser["native_sources"] = {
            name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for name in NATIVE_SOURCES
        }
        (ROOT / "docs/item-motion-native.json").write_text(
            json.dumps(browser, indent=2) + "\n", encoding="utf-8")
    print(f"{comparisons} native and Chromium Item paint samples matched")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    compare(args.executable, args.freeze)
