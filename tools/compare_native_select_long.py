"""Compare long single-select viewport, thumb movement and retained selection on Windows."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from compare_native_select_placement import ARTIFACTS, ROOT, digest, popup_bounds
from png_pixels import read_png


VIEWPORT = (760, 900)
PROFILES = [(style, mode, 14, direction, "natural")
            for style in ("nova", "vega") for mode in ("light", "dark")
            for direction in ("ltr", "rtl")]
PROFILES += [("nova", "light", 20, direction, "natural") for direction in ("ltr", "rtl")]
PROFILES += [("vega", "dark", 14, "rtl", horizontal) for horizontal in ("left", "wide")]
FIELDS = ("style", "mode", "font", "direction", "horizontal")


def profile_id(style, mode, font, direction, horizontal):
    flow = "-rtl" if direction == "rtl" else ""
    position = "" if horizontal == "natural" else f"-{horizontal}"
    return f"{style}-{mode}-{font}{flow}{position}"


def capture_windows(executable):
    for style, mode, font, direction, horizontal in PROFILES:
        identity = profile_id(style, mode, font, direction, horizontal)
        report = ARTIFACTS / f"native-select-long-{identity}.json"
        report.unlink(missing_ok=True)
        case = "rtl" if direction == "rtl" else "single-default"
        env = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_NATIVE_SELECT=case,
                   SHADCN_NATIVE_LONG_FONT=str(font), SHADCN_STYLE=style, SHADCN_MODE=mode,
                   SHADCN_NATIVE_LONG_ANCHOR=horizontal)
        for name in ("SHADCN_NATIVE_POPUP", "SHADCN_NATIVE_PLACEMENT", "SHADCN_NATIVE_DIRECTION"):
            env.pop(name, None)
        with report.with_suffix(".log").open("w", encoding="utf-8") as log:
            subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=60)
        assert report.is_file(), report


def thumb_pixels(pixels, popup, direction):
    left, right = popup["x"], popup["x"] + popup["width"] - 1
    rail_edge, center = (left + 1, left + 8) if direction == "rtl" else (right - 1, right - 8)
    inside_top = popup["y"] + 1
    inside_bottom = popup["y"] + popup["height"] - 1
    # The outer edge identifies the classic 15px track. In the center column the thumb
    # is its longest solid segment, distinct from the two short endpoint glyphs.
    assert all(pixels(rail_edge, y) == (252, 252, 252)
               for y in range(inside_top, inside_bottom)), (popup, direction)
    runs = []
    for y in range(inside_top, inside_bottom):
        if pixels(center, y) != (139, 139, 139):
            continue
        if runs and runs[-1][1] == y:
            runs[-1][1] = y + 1
        else:
            runs.append([y, y + 1])
    assert runs, (popup, direction)
    first, last = max(runs, key=lambda run: run[1] - run[0])
    assert last - first > 40, (popup, direction)
    return (center, first, last)


def compare(executable, freeze):
    report = json.loads((ARTIFACTS / "browser-native-select-long.json").read_bytes())
    for name, expected in report["sources"].items():
        assert digest(ROOT / name) == expected, name
    assert tuple(report["viewport"].values()) == VIEWPORT
    assert [tuple(row[field] for field in FIELDS) for row in report["reports"]] == PROFILES
    executable_hash = digest(executable)
    frames = []
    max_thumb_error = 0
    for row in report["reports"]:
        identity = profile_id(*(row[field] for field in FIELDS))
        prefix = f"native-select-long-{identity}"
        native = json.loads((ARTIFACTS / f"{prefix}.json").read_bytes())
        assert native["executable"] == executable_hash, identity
        assert all(native[field] == row[field] for field in FIELDS), identity
        assert all(abs(native["anchor"][field] - row["anchor"][field]) <= 0.07
                   for field in ("x", "y", "width", "height")), identity
        assert native["phases"] == row["phases"], (identity, native["phases"], row["phases"])
        assert native["drag_displacement"] > 45., identity
        thumb = {}
        for phase in ("open", "end"):
            browser_frame = ARTIFACTS / f"browser-{prefix}-{phase}.png"
            native_frame = ARTIFACTS / f"{prefix}-{phase}.png"
            browser_size, browser_pixels = read_png(browser_frame)
            native_size, native_pixels = read_png(native_frame)
            assert browser_size == native_size == VIEWPORT, identity
            browser_popup = popup_bounds(browser_pixels, row["anchor"], "top", VIEWPORT)
            native_popup = popup_bounds(native_pixels, native["anchor"], "top", VIEWPORT)
            assert browser_popup == native_popup, (identity, phase, browser_popup, native_popup)
            assert browser_popup == native["popup"], (identity, browser_popup, native["popup"])
            browser_thumb = thumb_pixels(browser_pixels, browser_popup, row["direction"])
            native_thumb = thumb_pixels(native_pixels, native_popup, row["direction"])
            assert browser_thumb[0] == native_thumb[0], (identity, phase, browser_thumb, native_thumb)
            error = max(abs(a - b) for a, b in zip(browser_thumb[1:], native_thumb[1:], strict=True))
            assert error <= 3, (identity, phase, browser_thumb, native_thumb)
            max_thumb_error = max(max_thumb_error, error)
            thumb[phase] = {"browser": browser_thumb, "native": native_thumb}
            frames.extend((browser_frame, native_frame))
        assert thumb["end"]["native"][1] > thumb["open"]["native"][1], identity
        row.update(native=native, painted_thumb=thumb)
    if freeze:
        for frame in frames:
            (ROOT / "docs/screenshots" / frame.name).write_bytes(frame.read_bytes())
        report["frames"] = {frame.name: digest(frame) for frame in frames}
        report["max_thumb_error_px"] = max_thumb_error
        sources = ("Cargo.lock", "src/native_select/root/rail.rs", "src/native_select/root/layout.rs",
                   "src/native_select/root/skin.rs", "src/scrollbar_chrome.rs", "examples/native_selects.rs",
                   "examples/support/native_select_long.rs", "tools/compare_native_select_long.py",
                   "tools/compare_native_select_placement.py", "tools/png_pixels.py")
        report["native_sources"] = {
            name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for name in sources
        }
        (ROOT / "docs/native-select-long.json").write_text(json.dumps(report, indent=2) + "\n",
                                                           encoding="utf-8", newline="\n")
    print(f"{len(PROFILES)} long-picker profiles, {len(PROFILES) * 3} keyboard states, "
          f"{len(PROFILES)} thumb drags and at most {max_thumb_error}px thumb-boundary error")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", required=True, type=Path)
    parser.add_argument("--capture", action="store_true")
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    exe = args.executable.resolve(strict=True)
    if args.capture:
        capture_windows(exe)
    compare(exe, args.freeze)
