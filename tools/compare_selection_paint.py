"""Compare actual highlight backgrounds; DOM Range font boxes are not paint bounds."""
import argparse
import json
from pathlib import Path
from PIL import Image
from compare_selection_ink import validate_sources
from evidence_json import write_json

ROOT = Path(__file__).resolve().parents[1]
BLUE = (0, 105, 202)

def paint_bands(image):
    image = image.convert("RGB")
    rows = []
    pixels = image.load()
    for y in range(image.height):
        spans = []
        for x in range(image.width):
            if pixels[x, y] != BLUE:
                continue
            if spans and spans[-1][1] == x:
                spans[-1][1] = x + 1
            else:
                spans.append([x, x + 1])
        if not spans:
            continue
        if rows and rows[-1]["y"] + rows[-1]["height"] == y and rows[-1]["spans"] == spans:
            rows[-1]["height"] += 1
        else:
            rows.append({"y": y, "height": 1, "spans": spans})
    return rows

def compare(artifacts):
    oracle = json.loads((ROOT / "tests/fixtures/selection-paint-browser.json").read_text(encoding="utf-8"))
    specs = json.loads((ROOT / "tests/fixtures/selection-paint-cases.json").read_text(encoding="utf-8"))
    validate_sources(ROOT, oracle["sources"])
    expected = {("nova", "light"), ("nova", "dark"), ("vega", "light"), ("vega", "dark")}
    actual = [(p["style"], p["mode"]) for p in oracle["profiles"]]
    if set(actual) != expected or len(actual) != len(expected):
        raise ValueError("missing or repeated browser profile")
    ids = [c["id"] for c in specs]
    cases = []
    for profile in oracle["profiles"]:
        if [c["id"] for c in profile["cases"]] != ids:
            raise ValueError("browser cases do not match the shared source inputs")
        for case in profile["cases"]:
            name = profile["style"] + "-" + profile["mode"] + "-" + case["id"]
            browser = Image.open(artifacts / case["screenshot"])
            native = Image.open(artifacts / ("native-" + name + ".png"))
            if browser.size != native.size:
                raise ValueError(name + ": capture size differs")
            a, b = paint_bands(browser), paint_bands(native)
            if not a or not b:
                raise ValueError(name + ": missing actual selection background")
            cases.append({"case": name, "browser": a, "native": b, "equal": a == b})
    return {"schema": 1, "scope": "exact solid highlight pixel bands; not whole glyph-raster parity",
            "cases": cases, "differences": [c["case"] for c in cases if not c["equal"]]}

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", type=Path, default=ROOT / "artifacts/selection-paint")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/selection-paint/comparison.json")
    args = parser.parse_args()
    result = compare(args.artifacts)
    write_json(args.output, result)
    print(str(len(result["cases"])) + " source/native paint cases; " +
          str(len(result["differences"])) + " differences")
    if result["differences"]:
        raise SystemExit("\n".join(result["differences"]))
