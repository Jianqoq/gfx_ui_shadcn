"""Compare long single-select viewport, thumb movement and retained selection on Windows."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from PIL import Image
from compare_native_select_placement import ARTIFACTS, ROOT, digest, popup_pixels


VIEWPORT = (760, 900)
PROFILES = [(style, mode, 14) for style in ("nova", "vega") for mode in ("light", "dark")]
PROFILES.append(("nova", "light", 20))


def capture_windows(executable):
    for style, mode, font in PROFILES:
        report = ARTIFACTS / f"native-select-long-{style}-{mode}-{font}.json"
        report.unlink(missing_ok=True)
        env = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_NATIVE_SELECT="single-default",
                   SHADCN_NATIVE_LONG_FONT=str(font), SHADCN_STYLE=style, SHADCN_MODE=mode)
        for name in ("SHADCN_NATIVE_POPUP", "SHADCN_NATIVE_PLACEMENT"):
            env.pop(name, None)
        with report.with_suffix(".log").open("w", encoding="utf-8") as log:
            subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=60)
        assert report.is_file(), report


def thumb_pixels(path, popup):
    with Image.open(path) as raw:
        image = raw.convert("RGB")
    right = popup["x"] + popup["width"] - 1
    inside_top = popup["y"] + 1
    inside_bottom = popup["y"] + popup["height"] - 1
    # The outer edge identifies the classic 15px track. In the center column the thumb
    # is its longest solid segment, distinct from the two short endpoint glyphs.
    assert all(image.getpixel((right - 1, y)) == (252, 252, 252)
               for y in range(inside_top, inside_bottom)), path
    runs = []
    for y in range(inside_top, inside_bottom):
        if image.getpixel((right - 8, y)) != (139, 139, 139):
            continue
        if runs and runs[-1][1] == y:
            runs[-1][1] = y + 1
        else:
            runs.append([y, y + 1])
    assert runs, path
    first, last = max(runs, key=lambda run: run[1] - run[0])
    assert last - first > 40, path
    return (first, last)


def compare(executable, freeze):
    report = json.loads((ARTIFACTS / "browser-native-select-long.json").read_bytes())
    for name, expected in report["sources"].items():
        assert digest(ROOT / name) == expected, name
    assert tuple(report["viewport"].values()) == VIEWPORT
    assert [(row["style"], row["mode"], row["font"]) for row in report["reports"]] == PROFILES
    executable_hash = digest(executable)
    frames = []
    max_thumb_error = 0
    for row in report["reports"]:
        identity = f"{row['style']}-{row['mode']}-{row['font']}"
        prefix = f"native-select-long-{identity}"
        native = json.loads((ARTIFACTS / f"{prefix}.json").read_bytes())
        assert native["executable"] == executable_hash, identity
        assert all(native[field] == row[field] for field in ("style", "mode", "font")), identity
        assert all(abs(native["anchor"][field] - row["anchor"][field]) <= 0.07
                   for field in ("x", "y", "width", "height")), identity
        assert native["phases"] == row["phases"], (identity, native["phases"], row["phases"])
        assert native["drag_displacement"] > 45., identity
        thumb = {}
        for phase in ("open", "end"):
            browser_frame = ARTIFACTS / f"browser-{prefix}-{phase}.png"
            native_frame = ARTIFACTS / f"{prefix}-{phase}.png"
            browser_popup = popup_pixels(browser_frame, row["anchor"], "top", VIEWPORT)
            native_popup = popup_pixels(native_frame, native["anchor"], "top", VIEWPORT)
            assert browser_popup == native_popup, (identity, phase, browser_popup, native_popup)
            assert browser_popup == native["popup"], (identity, browser_popup, native["popup"])
            browser_thumb = thumb_pixels(browser_frame, browser_popup)
            native_thumb = thumb_pixels(native_frame, native_popup)
            error = max(abs(a - b) for a, b in zip(browser_thumb, native_thumb, strict=True))
            assert error <= 3, (identity, phase, browser_thumb, native_thumb)
            max_thumb_error = max(max_thumb_error, error)
            thumb[phase] = {"browser": browser_thumb, "native": native_thumb}
            frames.extend((browser_frame, native_frame))
        assert thumb["end"]["native"][0] > thumb["open"]["native"][0], identity
        row.update(native=native, painted_thumb=thumb)
    if freeze:
        for frame in frames:
            (ROOT / "docs/screenshots" / frame.name).write_bytes(frame.read_bytes())
        report["frames"] = {frame.name: digest(frame) for frame in frames}
        report["max_thumb_error_px"] = max_thumb_error
        sources = ("Cargo.lock", "src/native_select/root/rail.rs", "src/native_select/root/layout.rs",
                   "src/native_select/root/skin.rs", "src/scrollbar_chrome.rs", "examples/native_selects.rs",
                   "examples/support/native_select_long.rs", "tools/compare_native_select_long.py")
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
