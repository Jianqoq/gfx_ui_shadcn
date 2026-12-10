"""Compare held content and popup travel for identical real touch traces."""

import argparse
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def travel(case, surface):
    return tuple(
        held - before
        for before, held in zip(case["before"][surface], case["held"][surface], strict=True)
    )


def compare(browser, native):
    if set(browser) != set(native):
        raise ValueError(f"Different cases: {set(browser) ^ set(native)}")
    failures = []
    maximum = 0.0
    for name, expected in browser.items():
        actual = native[name]
        for surface in ("scroll", "popup"):
            wanted = travel(expected, surface)
            observed = travel(actual, surface)
            difference = max(abs(left - right) for left, right in zip(wanted, observed, strict=True))
            maximum = max(maximum, difference)
            if difference > 1.0:
                failures.append(f"{name} {surface}: Windows {observed}, Chromium {wanted}")
        if actual["open"] != expected["open"]:
            failures.append(f"{name} open: Windows {actual['open']}, Chromium {expected['open']}")
    return maximum, failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=ROOT / "artifacts/native-drawer-scroll-touch.json")
    parser.add_argument("--browser", type=Path, default=ROOT / "docs/drawer-scroll-touch-browser.json")
    args = parser.parse_args()
    browser = {case["id"]: case for case in read(args.browser)["cases"]}
    native = {case["id"]: case for case in read(args.native)}
    maximum, failures = compare(browser, native)
    if failures:
        raise SystemExit("\n".join(failures))
    print(f"Matched {len(browser)} Drawer touch cases with a maximum difference of {maximum:g} logical px")


if __name__ == "__main__":
    main()
