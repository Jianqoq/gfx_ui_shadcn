"""Compare the independent official browser oracle with actual native overlap captures."""
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"


def compare():
    oracle = json.loads((ROOT / "tests/fixtures/progress-overlap-browser.json").read_text(encoding="utf-8"))
    for relative, expected in oracle["sources"].items():
        assert hashlib.sha256((ROOT / relative).read_bytes()).hexdigest() == expected, relative
    pixels = targets = different_pixels = maximum = 0
    captures = {}
    for profile in oracle["profiles"]:
        name = profile["style"] + "-" + profile["mode"]
        native = json.loads((ART / f"native-progress-overlap-{name}.json").read_text(encoding="utf-8"))
        assert native["profile"] == name
        for actual, expected in zip(native["phases"], profile["frames"], strict=True):
            phase = actual["phase"]
            assert phase == expected["phase"]
            assert expected["children"][-1] == "progress-track"
            suffix = f"{name}-{phase}.png"
            paths = [ART / f"{prefix}-progress-overlap-{suffix}" for prefix in ("native", "browser")]
            paint, browser = [Image.open(path).convert("RGB") for path in paths]
            assert paint.size == browser.size == (360, 80)
            for observed, reference in zip(actual["hits"], expected["hits"], strict=True):
                assert observed["point"] == reference["point"]
                assert observed["slot"] == reference["slot"]
                point = tuple(int(reference["point"][axis]) for axis in ("x", "y"))
                a, b = paint.getpixel(point), browser.getpixel(point)
                assert a == b == tuple(observed["pixel"]), (name, phase, point, a, b)
                targets += 1
                pixels += 1
            for a, b in zip(paint.getdata(), browser.getdata(), strict=True):
                different_pixels += a != b
                maximum = max(maximum, *(abs(x-y) for x,y in zip(a,b,strict=True)))
            for path in paths:
                captures[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
    # Whole-frame equality catches stale pixels beyond the sampled pointer targets.
    assert different_pixels == 0, f"{different_pixels} differing frame pixels (maximum RGB delta {maximum})"
    report = {
        "profiles": len(oracle["profiles"]), "phases_per_profile": 4,
        "pointer_targets": targets, "exact_solid_samples": pixels,
        "full_frame_different_pixels": different_pixels, "full_frame_max_rgb_delta": maximum,
        "captures": captures, "status": "in_progress",
        "scope": "Actual pointer and paint order across transparent root aliases and repeated retained-target reorder. Full port and other Progress gates remain open.",
    }
    (ART / "progress-overlap-comparison.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps({key:value for key,value in report.items() if key != "captures"}))


if __name__ == "__main__":
    compare()
