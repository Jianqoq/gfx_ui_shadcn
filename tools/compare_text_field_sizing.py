"""Compare committed native layout and actual installed Chromium editor behavior."""

import hashlib
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def profile(row):
    return row["style"], row["mode"], row["width"]


def comparable(browser, native):
    pairs = [
        (browser["empty"]["height"], native["empty"]),
        (browser["short"]["height"], native["short"]),
        (browser["cleared"]["height"], native["cleared"]),
        (browser["start"]["height"], native["fixed"]),
        # The browser client height includes vertical padding. The native view sizes the
        # content box inside that padding and border.
        (browser["end"]["clientHeight"] - 16, native["viewport"]),
        (browser["bottom"]["top"], native["bottom"]),
        (browser["inputStart"]["contentWidth"], native["inputWidth"]),
    ]
    largest_delta = max(abs(reference - actual) for reference, actual in pairs)
    assert largest_delta <= 1, (profile(native), pairs)
    for phase in ["wheel", "clamped"]:
        assert abs(browser[phase]["top"] - native[phase]) <= 1, (profile(native), phase)
    for phase in ["inputStart", "inputEnd"]:
        assert abs(browser[phase]["left"] - native[phase]) <= 2, (profile(native), phase)
    return {
        "style": native["style"], "mode": native["mode"], "width": native["width"],
        "boxAndScrollRangeMaxDelta": largest_delta,
        "placeholderHeight": native["empty"], "constrainedHeight": native["fixed"],
        "scrollRange": native["bottom"],
        "browserCaretScroll": [browser["start"]["top"], browser["end"]["top"]],
        "nativeCaretScroll": [native["start"], native["end"]],
        "browserInputScroll": [browser["inputStart"]["left"], browser["inputEnd"]["left"]],
        "nativeInputScroll": [native["inputStart"], native["inputEnd"]],
    }


def main():
    source_path = ARTIFACTS / "browser-text-field-sizing.json"
    source = json.loads(source_path.read_text(encoding="utf-8"))
    for name, digest in source["sha256"].items():
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
    browser = {profile(row): row for row in source["profiles"]}
    native_paths = [ARTIFACTS / f"native-text-field-sizing-{style}-{width}.json"
                    for style in ("nova", "vega") for width in (640, 920)]
    native = {profile(row): row for path in native_paths
              for row in json.loads(path.read_text(encoding="utf-8"))}
    assert browser.keys() == native.keys() and len(native) == 8
    profiles = [comparable(row, native[key]) for key, row in browser.items()]
    proof = {
        "browser": source["browser"],
        "sourceSha256": source["sha256"],
        "captureSha256": {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                          for path in [source_path, *native_paths]},
        "profiles": profiles,
    }
    (ARTIFACTS / "text-field-sizing-comparison.json").write_text(
        json.dumps(proof, indent=2) + "\n", encoding="utf-8")
    print(f"{len(profiles)} independent Chromium/native profiles")


if __name__ == "__main__":
    main()
