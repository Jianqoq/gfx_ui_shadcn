"""Compare direction-sensitive Native Select paint and input with Chromium."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess

from png_pixels import read_png


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
PROFILES = [(style, mode, direction) for style in ("nova", "vega")
            for mode in ("light", "dark") for direction in ("ltr", "rtl")]
VIEWPORT = (520, 320)
PHASES = ("closed", "popup", "accepted")


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def capture_windows(executable):
    for style, mode, direction in PROFILES:
        identity = f"{style}-{mode}-{direction}"
        env = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_NATIVE_SELECT="rtl",
                   SHADCN_STYLE=style, SHADCN_MODE=mode, SHADCN_NATIVE_DIRECTION=direction)
        for name in ("SHADCN_NATIVE_PLACEMENT", "SHADCN_NATIVE_POPUP", "SHADCN_NATIVE_LONG_FONT"):
            env.pop(name, None)
        log = ARTIFACTS / f"native-select-direction-{identity}.log"
        with log.open("w", encoding="utf-8") as out:
            subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=out,
                           stderr=subprocess.STDOUT, check=True, timeout=60)


def ink(pixel, left, right, top, bottom, background_at, threshold):
    xs = []
    for y in range(top, bottom):
        background = pixel(background_at, y)
        xs.extend(x for x in range(left, right) if
                  max(abs(a - b) for a, b in zip(pixel(x, y), background)) >= threshold)
    assert xs, (left, right, top, bottom)
    return [min(xs), max(xs)]


def measure(path, phase, owner, icon):
    size, pixels = read_png(path)
    assert size == VIEWPORT, path
    x, y, width, height = (round(owner[field]) for field in ("x", "y", "width", "height"))
    middle = x + width // 2
    label = ink(pixels, x + 6, x + width - 28, y + 7, y + height - 7, middle, 95)
    icon_x = round(icon["x"])
    icon_ink = ink(pixels, icon_x, icon_x + round(icon["width"]), y + 7,
                   y + height - 7, middle, 60)
    result = {"caption": label, "icon": icon_ink}
    if phase == "popup":
        popup_y = y + height
        border = (118, 118, 118)
        popup_bottom = next(row for row in range(popup_y, size[1]) if pixels(x, row) != border)
        assert popup_bottom == popup_y + 77, (popup_y, popup_bottom)
        assert all(pixels(x + width - 1, row) == border for row in range(popup_y, popup_bottom))
        result["rows"] = [
            ink(pixels, x + 2, x + width - 2, popup_y + 1 + 25 * row + 2,
                popup_y + 1 + 25 * row + 23, middle, 95)
            for row in range(3)
        ]
    return result


def compare(executable, freeze):
    browser = json.loads((ARTIFACTS / "browser-native-select-direction.json").read_bytes())
    assert tuple(browser["viewport"].values()) == VIEWPORT
    assert [(p["style"], p["mode"], p["direction"]) for p in browser["reports"]] == PROFILES
    for name, expected in browser["sources"].items():
        assert digest(ROOT / name) == expected, name
    executable_hash = digest(executable)
    maximum, states = 0, 0
    frames = []
    for report in browser["reports"]:
        identity = f"{report['style']}-{report['mode']}-{report['direction']}"
        native = json.loads((ARTIFACTS / f"native-select-direction-{identity}.json").read_bytes())
        assert native["executable"] == executable_hash, identity
        assert all(report[key] == native[key] for key in ("style", "mode", "direction"))
        assert tuple(item["phase"] for item in report["phases"]) == PHASES
        for web, local in zip(report["phases"], native["phases"], strict=True):
            phase = web["phase"]
            for key in ("phase", "owner", "value", "open", "events"):
                assert web[key] == local[key], (identity, phase, key, web[key], local[key])
            assert web["icon"]["x"] == 202 and web["icon"]["width"] == 16
            for capture in (web, local):
                assert digest(ROOT / capture["frame"]) == capture["sha256"], capture["frame"]
            expected = measure(ROOT / web["frame"], phase, web["owner"], web["icon"])
            actual = measure(ROOT / local["frame"], phase, web["owner"], web["icon"])
            expected_bands = [expected["caption"], expected["icon"], *expected.get("rows", [])]
            actual_bands = [actual["caption"], actual["icon"], *actual.get("rows", [])]
            for reference, observed in zip(expected_bands, actual_bands, strict=True):
                error = max(abs(a - b) for a, b in zip(observed, reference))
                assert error <= 2, (identity, phase, reference, observed)
                maximum = max(maximum, error)
            web.update(browser_ink=expected, native_ink=actual, native_frame=local["frame"],
                       native_sha256=local["sha256"])
            frames.append(web)
            states += 1
    if freeze:
        for capture in frames:
            for field in ("frame", "native_frame"):
                source = ROOT / capture[field]
                target = ROOT / "docs/screenshots" / source.name
                target.write_bytes(source.read_bytes())
                capture[field] = target.relative_to(ROOT).as_posix()
        native_inputs = ("Cargo.lock", "src/layout_direction.rs", "src/native_select.rs",
                         "src/native_select/root.rs", "src/native_select/root/skin.rs",
                         "src/native_select/root/layout.rs", "src/native_select/model.rs",
                         "src/native_select/parts.rs", "examples/native_selects.rs",
                         "examples/support/native_select_direction.rs", "tools/compare_native_select_direction.py")
        browser.update(executable=executable_hash, states=states, maximum_horizontal_ink_error_px=maximum,
                       native_sources={name: digest(ROOT / name) for name in native_inputs})
        (ROOT / "docs/native-select-direction.json").write_text(
            json.dumps(browser, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(PROFILES)} direction profiles, {states} states, maximum ink edge error {maximum}px")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    parser.add_argument("--capture", action="store_true")
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    executable = args.executable.resolve(strict=True)
    if args.capture:
        capture_windows(executable)
    compare(executable, args.freeze)
