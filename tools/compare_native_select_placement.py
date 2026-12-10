"""Capture the native Windows select and compare its work-area geometry and keyboard states."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from png_pixels import read_png


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
PROFILES = [(style, mode, edge) for style in ("nova", "vega")
            for mode in ("light", "dark") for edge in ("top", "bottom")]
VIEWPORT = (520, 320)
BORDER = (118, 118, 118)


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def capture_windows(executable):
    for style, mode, edge in PROFILES:
        output = ARTIFACTS / f"native-select-placement-{style}-{mode}-{edge}.json"
        output.unlink(missing_ok=True)
        env = dict(os.environ, SHADCN_CAPTURE="1", SHADCN_NATIVE_SELECT="single-default",
                   SHADCN_NATIVE_PLACEMENT=edge, SHADCN_STYLE=style, SHADCN_MODE=mode)
        for name in ("SHADCN_NATIVE_POPUP", "SHADCN_NATIVE_LONG_FONT"):
            env.pop(name, None)
        with output.with_suffix(".log").open("w", encoding="utf-8") as log:
            subprocess.run([str(executable)], cwd=ROOT, env=env, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=60)
        assert output.is_file(), output


def popup_pixels(path, anchor, edge, viewport=VIEWPORT):
    size, pixels = read_png(path)
    assert size == viewport, path
    return popup_bounds(pixels, anchor, edge, viewport)


def popup_bounds(pixels, anchor, edge, viewport):
    width, height = viewport
    y = int(anchor["y"])
    owner_height = int(anchor["height"])
    boundary = y + owner_height if edge == "top" else y - 1
    center = int(anchor["x"] + anchor["width"] / 2)
    assert pixels(center, boundary) == BORDER, (anchor, edge)
    x = center
    while x > 0 and pixels(x - 1, boundary) == BORDER:
        x -= 1
    right = center + 1
    while right < width and pixels(right, boundary) == BORDER:
        right += 1
    search = range(y + owner_height, height) if edge == "top" else range(y)
    left_edge = [row for row in search if pixels(x, row) == BORDER]
    assert left_edge, (anchor, edge)
    top, last = left_edge[0], left_edge[-1]
    assert left_edge == list(range(top, last + 1)), (anchor, edge)
    assert (top == y + owner_height if edge == "top" else last + 1 == y), (anchor, edge)
    assert all(pixels(right - 1, row) == BORDER for row in left_edge), (anchor, edge)
    return dict(x=x, y=top, width=right - x, height=last + 1 - top)


def compare(executable, freeze):
    report = json.loads((ARTIFACTS / "browser-native-select-placement.json").read_bytes())
    for name, expected in report["sources"].items():
        assert digest(ROOT / name) == expected, name
    assert tuple(report["viewport"].values()) == VIEWPORT
    assert [(record["style"], record["mode"], record["edge"]) for record in report["reports"]] == PROFILES
    recorded_frames = {}
    executable_hash = digest(executable)
    for record in report["reports"]:
        identity = f"{record['style']}-{record['mode']}-{record['edge']}"
        native_prefix = f"native-select-placement-{identity}"
        browser_frame = ARTIFACTS / f"browser-{native_prefix}.png"
        native_frame = ARTIFACTS / f"{native_prefix}.png"
        native = json.loads((ARTIFACTS / f"{native_prefix}.json").read_bytes())
        assert native["executable"] == executable_hash, identity
        assert all(native[field] == record[field] for field in ("style", "mode", "edge")), identity
        assert native["phases"] == record["phases"], (identity, native["phases"], record["phases"])
        popup = popup_pixels(browser_frame, record["anchor"], record["edge"])
        for reference, observed in ((record["anchor"], native["anchor"]), (popup, native["popup"])):
            for field in ("x", "y", "width", "height"):
                assert abs(observed[field] - reference[field]) <= 0.07, (identity, reference, observed)
        painted = popup_pixels(native_frame, native["anchor"], record["edge"])
        assert painted == popup, (identity, popup, painted)
        native["painted_popup"] = painted
        record.update(browser_popup=popup, native=native)
        for frame in (browser_frame, native_frame):
            recorded_frames[frame.name] = frame.read_bytes()
    if freeze:
        for name, data in recorded_frames.items():
            (ROOT / "docs/screenshots" / name).write_bytes(data)
        report["frame_hashes"] = {name: sha256(data).hexdigest() for name, data in recorded_frames.items()}
        report["native_sources"] = {name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
                                    for name in ("Cargo.lock", "examples/native_selects.rs",
                                                 "examples/support/native_select_placement.rs",
                                                 "src/native_select/root/layout.rs", "tools/compare_native_select_placement.py")}
        (ROOT / "docs/native-select-placement.json").write_text(
            json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(PROFILES)} work-area profiles, {len(PROFILES) * 3} keyboard states and {len(PROFILES)} pointer commits")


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
