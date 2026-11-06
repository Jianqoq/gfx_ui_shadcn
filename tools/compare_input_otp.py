"""Compare pinned browser and actual native Input OTP interactions and geometry."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
EVIDENCE = ROOT / "docs/input-otp-native.json"
STATES = (
    "value", "selection", "slots", "active", "caret", "changes", "completions",
    "submitted", "submissions", "valid", "disabled", "readOnly",
)
BOX_FIELDS = ("x", "y", "width", "height")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def compare_paint(native, browser, bounds):
    dims, expected = read_png(browser)
    actual_dims, actual = read_png(native)
    assert dims == actual_dims, (dims, actual_dims)
    x, y, width, height = (int(bounds[key]) for key in BOX_FIELDS)
    errors = [
        max(abs(a - b) for a, b in zip(expected(col, row), actual(col, row)))
        for row in range(y - 4, y + height + 5)
        for col in range(x - 4, x + width + 5)
    ]
    return {
        "area_pixels": len(errors),
        "mean_max_rgb_error": round(sum(errors) / len(errors), 4),
        "pixels_over_12": sum(error > 12 for error in errors),
    }


def compare(freeze):
    browser = load(ARTIFACTS / "browser-input-otp.json")
    summary = {"chromium": browser["browser"], "reports": []}
    expected_themes = {(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")}
    assert {(report["style"], report["mode"]) for report in browser["reports"]} == expected_themes
    for report in browser["reports"]:
        style, mode = report["style"], report["mode"]
        theme = f"{style}-{mode}"
        native = load(ARTIFACTS / f"native-input-otp-{theme}.json")
        pairs = list(zip(report["phases"], native["phases"], strict=True))
        assert [web["phase"] for web, _ in pairs] == [rust["phase"] for _, rust in pairs]
        measurements = []
        states = []
        for web, rust in pairs:
            phase = web["phase"]
            for key in STATES:
                assert web[key] == rust[key], (theme, phase, key, web[key], rust[key])
            assert rust["semanticFocused"] == (web["selection"] is not None), (theme, phase)
            assert rust["semanticEditable"] == (not web["disabled"] and not web["readOnly"]), (theme, phase)
            states.append({key: web[key] for key in ("phase", *STATES)})
            if "paint" not in web:
                continue
            paint = web["paint"]
            expected_boxes = {
                "container": paint["container"],
                "separator": paint["separator"],
                **{f"group-{i}": box for i, box in enumerate(paint["groups"])},
                **{f"slot-{i}": box for i, box in enumerate(paint["slots"])},
            }
            for part, box in expected_boxes.items():
                for key in BOX_FIELDS:
                    error = abs(box[key] - rust["boxes"][part][key])
                    assert error < 0.01, (theme, phase, part, key, error)
            paths = [ARTIFACTS / f"{backend}-input-otp-{theme}-{phase}.png" for backend in ("native", "browser")]
            metrics = compare_paint(*paths, paint["container"])
            paths_with_hashes = {path.name: sha(path) for path in paths}
            if freeze and phase == "partial":
                for path in paths:
                    shutil.copyfile(path, ROOT / "docs/screenshots" / path.name)
            measurements.append({"phase": phase, "geometry_matches": len(expected_boxes), "files": paths_with_hashes, **metrics})
        summary["reports"].append({
            "style": style, "mode": mode, "transparent_input_fonts": report["fonts"],
            "pointer_metrics": report["pointerMetrics"], "states": states, "paint": measurements,
        })
        print(f"{theme}: {len(states)} matching interaction states, {len(measurements)} matching geometry states")
    if freeze:
        sources = [
            "src/input_otp.rs", "src/input_otp/edit.rs", "src/input_otp/parts.rs",
            "src/text_field/model.rs", "src/text_field/events.rs", "src/text_field/view.rs",
            "examples/input_otp.rs", "examples/input_otp/capture.rs", "examples/input_otp/scene.rs",
            "reference/input-otp.tsx", "reference/input-otp.html", "reference/capture-input-otp.mjs",
            "reference/package-lock.json", "reference/input-otp-deps/package-lock.json",
            "upstream/base/input-otp.tsx",
        ]
        summary["sources"] = {path: sha(ROOT / path) for path in sources}
        EVIDENCE.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--freeze", action="store_true", help="Save the measured comparison and four pairs of screenshots")
    compare(parser.parse_args().freeze)
