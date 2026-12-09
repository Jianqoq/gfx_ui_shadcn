"""Compare the Windows and Chromium touch flings at the same input timestamps."""

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative_path):
    return json.loads((ROOT / relative_path).read_text(encoding="utf-8"))


def by_case(reports):
    rows = {(row["style"], row["mode"], row["id"]): row for row in reports}
    if len(rows) != len(reports):
        raise SystemExit("Duplicate Scroll Area fling case")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--without-prediction", action="store_true")
    args = parser.parse_args()
    fixture = read("tests/fixtures/scroll-area-fling-cases.json")
    expected = {
        (style, mode, case["id"])
        for style in ("nova", "vega")
        for mode in ("light", "dark")
        for case in fixture
    }
    profile = "-raw" if args.without_prediction else ""
    browser = read(f"artifacts/scroll-area-fling-browser{profile}.json")
    native = by_case(read("artifacts/scroll-area-fling-native.json")["reports"])
    reference = by_case(browser["reports"])
    if native.keys() != expected or reference.keys() != expected:
        raise SystemExit("Incomplete Scroll Area fling matrix")

    rows = []
    for key in sorted(expected):
        actual, chromium = native[key], reference[key]
        if actual["dpi"] != 96:
            raise SystemExit(f"Expected the 96 DPI reference display for {key}")
        if actual["initial"] != chromium["initial"]:
            raise SystemExit(f"Initial offsets differ for {key}: {actual['initial']} / {chromium['initial']}")
        rows.append({
            "style": key[0],
            "mode": key[1],
            "id": key[2],
            "initial": actual["initial"],
            "windows": actual["settled"],
            "chromium": chromium["settled"],
        })
    different = sum(row["windows"] != row["chromium"] for row in rows)
    summary = {
        "browser": browser["browser"],
        "dpi": 96,
        "prediction": not args.without_prediction,
        "paths": len(rows),
        "settled_differences": different,
        "reports": rows,
    }
    output = ROOT / f"artifacts/scroll-area-fling-comparison{profile}.json"
    output.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(f"{len(rows)} input paths, {different} settled differences")
    if args.without_prediction and different:
        raise SystemExit("Controlled Chromium and Windows fling endpoints differ")


if __name__ == "__main__":
    main()
