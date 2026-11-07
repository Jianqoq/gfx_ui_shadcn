"""Check the settled stack and keyboard focus against the pinned Base Toast wrapper."""
from itertools import product
from pathlib import Path
import json

artifacts = Path(__file__).resolve().parents[1] / "artifacts"
axes = ("x", "y", "width", "height")
expected = ("single", "collapsed", "expanded", "updated", "promoted", "keyboard", "swiped", "empty")
matrix = {}
for style, mode, width in product(("nova", "vega"), ("light", "dark"), (360, 820)):
    case = f"{style}-{mode}-{width}"
    browser, native = [
        json.loads((artifacts / f"{kind}-toast-{case}.json").read_text(encoding="utf-8"))
        for kind in ("browser", "native")
    ]
    assert tuple(state["phase"] for state in browser) == expected, case
    assert tuple(state["phase"] for state in native) == expected, case
    error = 0.0
    bounds = 0
    for original, translated in zip(browser, native):
        phase = original["phase"]
        if phase in ("promoted", "keyboard", "empty"):
            assert original["focus"] == translated["focus"], (case, phase, "focus", original["focus"], translated["focus"])
        assert original["boxes"].keys() == translated["boxes"].keys(), (case, phase, "notifications")
        for name, source, result in [
            ("viewport", original["viewport"], translated["viewport"]),
            *((key, value, translated["boxes"][key]) for key, value in original["boxes"].items()),
        ]:
            bounds += 1
            difference = max(abs(source[axis] - result[axis]) for axis in axes)
            assert difference <= 0.25, (case, phase, name, source, result)
            error = max(error, difference)
    matrix[case] = {"states": len(expected), "bounds": bounds, "maximum_bounds_error": error}
    print(f"{case}: {len(expected)} states, {bounds} bounds, max {error:.4f}px")
(artifacts / "toast-comparison.json").write_text(json.dumps(matrix, indent=2) + "\n", encoding="utf-8")
