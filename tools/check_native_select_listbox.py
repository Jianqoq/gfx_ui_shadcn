"""Compare real DX12 listbox events and the Chrome selection/keyboard-cursor paint."""
import argparse
import json
import os
from itertools import groupby
from pathlib import Path
import subprocess

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ORACLE = ROOT / "tests/fixtures/native-select-listbox-browser.json"


def bands(image, gray):
    # Long flat stretches distinguish focus strokes and disabled row fills from glyph edges.
    # The Nova host starts at (24,24), with a 1px border around the 30px inline viewport.
    result = []
    for y in range(25, 55):
        matches = ((x, max(abs(c - gray) for c in image.getpixel((x, y))) <= 3)
                   for x in range(25, image.width))
        for match, run in groupby(matches, key=lambda pair: pair[1]):
            if match:
                xs = [x for x, _ in run]
                if len(xs) >= 12:
                    result.append((y, xs[0], xs[-1]))
    return result


def compare(name):
    def load(prefix):
        path = ROOT / "artifacts" / f"{prefix}native-listbox-{name}.png"
        with Image.open(path) as image:
            return image.convert("RGB")

    chrome, native = load("browser-"), load("")
    # Selection and focus paint span the full row. A group may indent the label only.
    def selection_edges(picture):
        columns = [x for x in range(25, picture.width)
                   if any(picture.getpixel((x, y)) == (25, 103, 210) for y in range(25, 55))]
        return [columns[0], columns[-1]] if columns else []

    expected, actual = selection_edges(chrome), selection_edges(native)
    if len(expected) != len(actual) or any(abs(x - y) > 1 for x, y in zip(expected, actual)):
        yield f"{name} selection edges: Chrome {expected}, native {actual}"
    for color, feature in [(200, "disabled selection"), (208, "Ctrl cursor")]:
        expected, actual = bands(chrome, color), bands(native, color)
        # Allow edge coverage to differ by a pixel, without losing either edge of the cursor.
        if any(not any(abs(row[0] - other_row[0]) <= 1 for other_row in other)
               for rows, other in [(expected, actual), (actual, expected)] for row in rows):
            yield f"{name} {feature}: Chrome {expected}, native {actual}"
        if color == 208 and expected and actual:
            def longest(rows):
                return max(rows, key=lambda row: row[2] - row[1])[1:]
            if any(abs(x - y) > 1 for x, y in zip(longest(expected), longest(actual))):
                yield f"{name} cursor edges: Chrome {longest(expected)}, native {longest(actual)}"
    if name == "unavailable":
        for picture in (chrome, native):
            if not any(max(picture.getpixel((x, y))) < 24
                       for y in range(25, 55) for x in range(35, 84)):
                yield f"{name}: unselected inline options must use CanvasText"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, help="run the release native_selects binary first")
    args = parser.parse_args()
    reports = json.loads(ORACLE.read_text(encoding="utf-8"))["reports"]
    errors = []
    for scene in reports:
        name = scene["name"]
        if args.exe:
            env = {k: v for k, v in os.environ.items() if not k.startswith("SHADCN_NATIVE_")}
            env.update(SHADCN_NATIVE_LISTBOX=name, SHADCN_CAPTURE="1",
                       SHADCN_STYLE="nova", SHADCN_MODE="light")
            subprocess.run([args.exe.resolve()], cwd=ROOT, env=env, check=True, timeout=60)
        errors.extend(compare(name))
    if errors:
        raise SystemExit("\n".join(errors))
    print(f"{len(reports)} listbox frame pairs passed")
    if args.exe:
        print(sum(len(s["phases"]) for s in reports), "native keyboard states passed")


if __name__ == "__main__":
    main()
