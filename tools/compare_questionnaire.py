"""Compare Questionnaire bounds, focus, progress and form entries against pinned Chromium."""
import itertools
import json
from pathlib import Path

artifacts = Path(__file__).resolve().parents[1] / "artifacts"
axes = ("x", "y", "width", "height")
expected = ("initial", "invalid", "invalid-email", "selected", "second", "multiple",
            "valid-email", "skipped", "reset")
cases = {}
for style, mode, width in itertools.product(("nova", "vega"), ("light", "dark"), (520, 720)):
    case = f"{style}-{mode}-{width}"
    browser, native = [
        json.loads((artifacts / f"{kind}-questionnaire-{case}.json").read_text(encoding="utf-8"))
        for kind in ("browser", "native")
    ]
    for results in (browser, native):
        assert tuple(state["phase"] for state in results) == expected, case
    compared = 0
    structural_error = title_width_error = 0.0
    for original, translated in zip(browser, native):
        phase = original["phase"]
        for property in ("focus", "entries", "progress", "draft"):
            assert original[property] == translated[property], (case, phase, property)
        assert original["boxes"].keys() == translated["boxes"].keys(), (case, phase, "parts")
        for part, bounds in original["boxes"].items():
            compared += 1
            for axis in axes:
                error = abs(bounds[axis] - translated["boxes"][part][axis])
                if part.endswith("-title") and axis == "width":
                    # Native and Chromium shape Inter independently. Preserve the intrinsic size.
                    title_width_error = max(title_width_error, error)
                else:
                    structural_error = max(structural_error, error)
    assert structural_error <= 0.25, (case, "layout", structural_error)
    assert title_width_error <= 2.0, (case, "title widths", title_width_error)
    cases[case] = {
        "states": len(native), "bounds": compared,
        "max_layout_error": structural_error, "max_title_width_error": title_width_error,
    }
    print(f"{case}: {compared} bounds, max {structural_error:.4f}px layout and {title_width_error:.4f}px title width")
(artifacts / "questionnaire-comparison.json").write_text(json.dumps(cases, indent=2) + "\n", encoding="utf-8")
