"""Compare the Windows menu client box and keyboard reveal against visible Chromium."""

import argparse
import json
import os
import subprocess
from pathlib import Path


def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def client_geometry(state):
    left, top, width, height = state["popup"]
    x, y, row_width, row_height = state["row"]
    return width, height, x - left, y - top, row_width, row_height


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser", type=Path, default=Path("artifacts/browser-menu-scrollbar.json"))
    parser.add_argument("--native-dir", type=Path, default=Path("artifacts"))
    parser.add_argument("--executable", type=Path, help="capture each native case before comparing")
    parser.add_argument("cases", nargs="*")
    args = parser.parse_args()
    browser = read(args.browser)
    cases = [case for case in browser["cases"] if not args.cases or case["name"] in args.cases]
    if not cases or set(args.cases) - {case["name"] for case in cases}:
        raise SystemExit("Missing requested Chromium scrollbar case")
    failures = []
    count = 0
    for case in cases:
        name = case["name"]
        if args.executable:
            style, mode, direction, length = name.split("-")
            env = os.environ | {
                "SHADCN_STYLE": style,
                "SHADCN_MODE": mode,
                "SHADCN_DIRECTION": direction,
                "SHADCN_MENU_LENGTH": length,
            }
            subprocess.run([str(args.executable.resolve())], env=env, check=True, timeout=35)
        native = read(args.native_dir / f"native-menu-scrollbar-{name}.json")
        for wanted, actual in zip(case["states"], native, strict=True):
            phase = wanted["phase"]
            expected = client_geometry(wanted)
            observed = client_geometry(actual)
            if phase == "drag" and wanted["scroll"] <= 0:
                failures.append(f"{name}/{phase}: Chromium thumb did not scroll")
            # Chromium rounds the native track geometry and final scrollTop to pixels.
            scroll_rounding = 2 if phase == "drag" else 0.1
            if abs(expected[3] - observed[3]) > scroll_rounding:
                failures.append(f"{name}/{phase}: Windows row y {observed[3]}, Chromium {expected[3]}")
            if max(abs(expected[i] - observed[i]) for i in (0, 1, 2, 4, 5)) > 0.1:
                failures.append(f"{name}/{phase}: Windows {observed}, Chromium {expected}")
            if (actual["phase"], actual["focus"]) != (phase, wanted["focus"]):
                failures.append(f"{name}/{phase}: Windows focus {actual['focus']}, Chromium {wanted['focus']}")
            count += 1
    if failures:
        raise SystemExit("\n".join(failures))
    print(f"Matched {count} menu viewport states in {len(cases)} Windows/Chromium cases")


if __name__ == "__main__":
    main()
