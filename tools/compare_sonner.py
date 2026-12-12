"""Compare settled notification geometry against the exact locked Sonner package."""
from itertools import product
import json
from pathlib import Path

artifacts = Path(__file__).resolve().parents[1] / "artifacts"
axes = ("x", "y", "width", "height")
phases = ("single", "collapsed", "expanded", "updated", "promoted", "keyboard", "escape", "empty", "placement")


def load(name):
    return json.loads((artifacts / f"{name}.json").read_text(encoding="utf-8"))


def compare(case):
    browser = load(f"browser-sonner-{case}")
    native = load(f"native-sonner-{case}") + load(f"native-sonner-{case}-placement")
    assert tuple(row["phase"] for row in browser) == phases, case
    assert tuple(row["phase"] for row in native) == phases, case
    errors = []
    for expected, actual in zip(browser, native):
        phase = expected["phase"]
        if phase in ("promoted", "keyboard", "escape", "empty"):
            assert expected["focus"] == actual["focus"], (case, phase, "focus", expected["focus"], actual["focus"])
        visible = [name for name, row in expected["rows"].items() if row["visible"]]
        assert set(visible) == {name for name, row in actual["rows"].items() if row["visible"]}, (case, phase, "visible")
        for index, name in enumerate(visible):
            reference = expected["rows"][name]
            translated = actual["rows"][name]
            pairs = [("row", reference["bounds"], translated["bounds"])]
            if reference["expanded"] or index == 0 or phase == "placement":
                parts = {key: value for key, value in reference["parts"].items() if key != "icon"}
                assert parts.keys() == translated["parts"].keys(), (case, phase, name, "parts", parts.keys(), translated["parts"].keys())
                pairs.extend((key, value, translated["parts"][key]) for key, value in parts.items())
            for part, source, result in pairs:
                error = max(abs(source[axis] - result[axis]) for axis in axes)
                # A browser line box can quantize Segoe UI's advance to 1/64 px.
                assert error <= 0.08, (case, phase, name, part, source, result)
                errors.append(error)
    return {"states": len(phases), "bounds": len(errors), "maximum_bounds_error": max(errors)}


def main():
    matrix = {}
    for style, mode, width in product(("nova", "vega"), ("light", "dark"), (360, 820)):
        case = f"{style}-{mode}-{width}"
        result = compare(case)
        matrix[case] = result
        print(f"{case}: {result['states']} states, {result['bounds']} bounds, max {result['maximum_bounds_error']:.5f}px")
    (artifacts / "sonner-comparison.json").write_text(json.dumps(matrix, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
