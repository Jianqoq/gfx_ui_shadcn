"""Measure paint at native and Chromium Field child widths."""

import argparse
import hashlib
import json
from pathlib import Path

from compare_checkbox_paint import delta
from png_pixels import read_png


def measure(directory):
    receipt = directory / "summary.json"
    capture = json.loads(receipt.read_text(encoding="utf-8"))
    assert capture["nativeExecutable"] and not capture["mismatches"]
    crops, mismatches = [], []
    samples = 0
    maximum = 0
    for profile in capture["profiles"]:
        key = "-".join(profile[item] for item in ("style", "mode"))
        for state in profile["states"]:
            phase = state["phase"]
            frame = f"browser-{phase}.png"
            if frame not in profile["frames"]:
                continue
            browser_size, browser = read_png(directory / key / frame)
            native_size, native = read_png(directory / key / f"native-{phase}.png")
            assert browser_size == native_size == (520, 234)
            for entry in state["entries"]:
                if entry["checked"] is None:
                    continue
                x, y, width, height = map(round, entry["bounds"])
                middle = x + width // 2
                points = [
                    (middle, y), (middle, y + 1), (middle, y + 3), (middle, y + 12),
                    (middle, y + height - 1), (x, y + height // 2), (x + width - 1, y + height // 2),
                ]
                for point in points:
                    difference = delta(browser(*point), native(*point))
                    maximum = max(maximum, difference)
                    samples += 1
                    if difference > 2:
                        mismatches.append({"profile": key, "phase": phase, "id": entry["id"], "point": point, "delta": difference})
                pixels = [
                    delta(browser(px, py), native(px, py))
                    for px in range(x - 3, x + width + 3)
                    for py in range(y - 3, y + height + 3)
                ]
                crops.append({
                    "profile": key, "phase": phase, "id": entry["id"], "maxDelta": max(pixels),
                    "pixelsAboveTwo": sum(difference > 2 for difference in pixels),
                })
    assert len(crops) == 80 and samples == 560
    capture["paint"] = {
        "toolSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "samples": samples, "maxSampleDelta": maximum, "maxCropDelta": max(crop["maxDelta"] for crop in crops),
        "crops": crops, "mismatches": mismatches,
    }
    receipt.write_text(json.dumps(capture, indent=2) + "\n", encoding="utf-8")
    print(f"{samples} paint samples, max delta {maximum}; "
          f"{len(crops)} checkbox crops, max delta {capture['paint']['maxCropDelta']}")
    if mismatches:
        print(json.dumps(mismatches[:12], indent=2))
    return bool(mismatches)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    raise SystemExit(measure(parser.parse_args().directory))