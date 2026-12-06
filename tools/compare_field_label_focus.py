"""Compare focus-ring and border pixels in real DX12 and Chromium Field captures."""

import argparse
import hashlib
import json
from pathlib import Path

from compare_checkbox_paint import delta
from png_pixels import read_png


def measure(directory):
    receipt = directory / "summary.json"
    report = json.loads(receipt.read_text(encoding="utf-8"))
    assert report["nativeExecutable"] and not report["mismatches"]
    crops, mismatches = [], []
    samples = 0
    max_sample = 0
    for profile in report["profiles"]:
        key = "-".join(profile[item] for item in ("style", "mode", "targetKind"))
        for state in profile["states"]:
            phase = state["phase"]
            frame = f"browser-{phase}.png"
            if frame not in profile["frames"]:
                continue
            browser_size, browser = read_png(directory / key / frame)
            native_size, native = read_png(directory / key / f"native-{phase}.png")
            assert browser_size == native_size == (276, 126)
            target = state["controls"][0]
            x, y, width, height = map(round, target["bounds"])
            assert (width, height) == (16, 16)
            # Sample the four ring midlines, including the adjacent checkbox border.
            for offset in range(4):
                for px, py in [
                    (x - offset, y + 8), (x + 15 + offset, y + 8),
                    (x + 8, y - offset), (x + 8, y + 15 + offset),
                ]:
                    difference = delta(browser(px, py), native(px, py))
                    max_sample = max(max_sample, difference)
                    samples += 1
                    if difference > 2:
                        mismatches.append({"profile": key, "phase": phase, "point": [px, py], "delta": difference})
            pixels = [
                delta(browser(px, py), native(px, py))
                for px in range(x - 4, x + 20)
                for py in range(y - 4, y + 20)
            ]
            crops.append({
                "profile": key, "phase": phase, "visibleFocus": target["visibleFocus"],
                "maxDelta": max(pixels), "pixelsAboveTwo": sum(difference > 2 for difference in pixels),
            })
    assert len(crops) == 32 and any(crop["visibleFocus"] for crop in crops)
    assert not all(crop["visibleFocus"] for crop in crops)
    report["focusPaint"] = {
        "toolSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "samples": samples, "maxSampleDelta": max_sample, "maxCropDelta": max(crop["maxDelta"] for crop in crops),
        "crops": crops, "mismatches": mismatches,
    }
    receipt.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{samples} focus ring/border samples, max delta {max_sample}; "
          f"{len(crops)} focus crops, max delta {report['focusPaint']['maxCropDelta']}")
    if mismatches:
        print(json.dumps(mismatches[:12], indent=2))
    return bool(mismatches)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    raise SystemExit(measure(parser.parse_args().directory))