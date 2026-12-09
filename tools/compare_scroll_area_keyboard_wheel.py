"""Compare actual viewport positions throughout native and Chromium mixed input."""

from hashlib import sha256
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
FIXTURES = ROOT / "tests/fixtures"


def read(path):
    return json.loads(path.read_bytes())


def compare_phases(row, scenario):
    """Require each axis to stay on the measured path, including stationary axes."""
    samples = row["samples"]
    assert samples[0][1] == row["initial"], "incorrect initial sample"
    assert samples[-1][1] == row["settled"], "final sample did not settle"
    assert len(samples) >= 4, "missing intermediate keyboard frames"
    if scenario.get("delay", 55) < 150:
        assert 0 < row["wheel"]["time"] < 150, "wheel missed the running animation"
    else:
        assert row["wheel"]["time"] >= 150, "wheel preceded keyboard completion"

    for index, (initial, settled) in enumerate(zip(row["initial"], row["settled"], strict=True)):
        for axis, (start, end) in enumerate(zip(initial, settled, strict=True)):
            previous = start
            for _, positions in samples:
                value = positions[index][axis]
                assert min(start, end) <= value <= max(start, end), "position exceeded the path"
                assert (end - start) * (value - previous) >= 0, "position reversed direction"
                previous = value


def main():
    reference = read(FIXTURES / "scroll-area-keyboard-wheel-browser.json")
    scenarios = {row["id"]: row for row in read(FIXTURES / "scroll-area-keyboard-wheel-cases.json")}
    for file, digest in reference["sources"].items():
        assert sha256((ROOT / file).read_bytes()).hexdigest() == digest, file
    failures = []
    result = []
    for browser in reference["reports"]:
        key = "-".join(browser[field] for field in ("style", "mode", "operation"))
        scenario = scenarios[browser["operation"]]
        prefix = f"native-scroll-area-{browser['style']}-{browser['mode']}-keyboard-wheel-{browser['operation']}"
        try:
            native = read(ARTIFACTS / f"{prefix}.json")
            assert native["initial"] == browser["initial"], "initial offset"
            assert native["settled"] == browser["settled"], (
                f"settled offset: native {native['settled']}, Chromium {browser['settled']}"
            )
            assert native["focusHeld"] and browser["focusHeld"], "focus moved"
            assert native["activity"] == browser["activity"], "per-axis wheel activity"
            compare_phases(browser, scenario)
            compare_phases(native, scenario)
            result.append({"scenario": key, "initial": native["initial"], "settled": native["settled"]})
        except (AssertionError, OSError, ValueError) as error:
            failures.append(f"{key}: {error}")

    report = {"passed": result, "differences": failures}
    (ARTIFACTS / "scroll-area-keyboard-wheel-comparison.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8"
    )
    print(f"{len(reference['reports'])} mixed input paths / {len(failures)} differences")
    for difference in failures:
        print(difference)
    raise SystemExit(bool(failures))


if __name__ == "__main__":
    main()
