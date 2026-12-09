"""Compare native and Chromium keyboard paths without equating their presentation clocks."""

from hashlib import sha256
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
FIXTURE = ROOT / "tests/fixtures/scroll-area-keyboard-browser.json"


def read(path):
    return json.loads(path.read_bytes())


def reach_time(report, axis, portion):
    origin = report["initial"][axis]
    distance = report["settled"][axis] - origin
    return next(
        elapsed
        for elapsed, position in report["samples"]
        if (position[axis] - origin) / distance >= portion
    )


def compare(browser, native):
    assert native["initial"] == browser["initial"], "initial offset"
    assert native["settled"] == browser["settled"], "settled offset"
    start, end = browser["initial"], browser["settled"]
    assert native["focus_held"] and browser["focus_held"], "focus moved"
    assert native["activations"] == browser["activations"], "button activation count"
    operation = browser["operation"]
    if start == end and browser["retarget"] is None:
        assert len(native["samples"]) == len(browser["samples"]) == 1, "unexpected motion"
        return 0
    assert len(native["samples"]) >= 4, "missing intermediate states"
    assert native["samples"][-1][1] == end, "final frame did not reach the settled offset"

    if browser["retarget"] is not None:
        assert native["retarget"] is not None, "missing interrupted position"
        for report in (native, browser):
            time, point = report["retarget"]
            assert 100 < point[1] < 140, "replacement missed the running first step"
            after = [(t, p) for t, p in report["samples"] if t > time]
            if operation == "reverse":
                assert max(position[1] for _, position in after) > point[1] + 1, "reverse lost its tangent"
            elif operation == "axis":
                assert any(50 < x < 90 and 100 < y < 140 for _, (x, y) in after), "axes moved serially"
        # Schedulers deliver the replacement on different frames; compare time after the
        # replacement event in each runtime instead of subtracting unrelated first frames.
        native_tail = native["samples"][-1][0] - native["retarget"][0]
        browser_tail = browser["samples"][-1][0] - browser["retarget"][0]
        delta = abs(native_tail - browser_tail)
        assert delta <= 40, f"retarget finish differed by {delta} ms"
        return delta

    axis = int(start[0] == end[0])
    cross = 1 - axis
    direction = 1 if end[axis] > start[axis] else -1
    previous = start[axis]
    for _, position in native["samples"]:
        assert position[cross] == start[cross], "perpendicular axis changed"
        assert direction * (position[axis] - previous) >= 0, "single key reversed direction"
        previous = position[axis]
    delta = max(abs(reach_time(native, axis, p) - reach_time(browser, axis, p)) for p in (0.25, 0.5, 0.75, 1))
    assert delta <= 35, f"single-key milestones differed by {delta} ms"
    return delta


def main():
    reference = read(FIXTURE)
    for file, digest in reference["sources"].items():
        assert sha256((ROOT / file).read_bytes()).hexdigest() == digest, file
    results = {}
    for row in reference["reports"]:
        case = "-".join(row[key] for key in ("style", "mode", "operation"))
        path = ARTIFACTS / f"native-scroll-area-{row['style']}-{row['mode']}-keyboard-{row['operation']}.json"
        try:
            results[case] = compare(row, read(path))
        except (AssertionError, OSError, StopIteration, ValueError) as error:
            raise SystemExit(f"{case}: {error}") from error
    print(f"{len(results)} keyboard paths / maximum time milestone difference {max(results.values())} ms")
    (ARTIFACTS / "scroll-area-keyboard-comparison.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
