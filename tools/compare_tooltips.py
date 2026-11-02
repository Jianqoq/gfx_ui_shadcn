"""Compare actual native Tooltip inputs and boxes with independent pinned browser captures."""
from pathlib import Path
import json
import sys

repo = Path(__file__).resolve().parents[1]
root = Path(sys.argv[1]) if len(sys.argv) > 1 else repo / "artifacts"
fixtures = repo / "tests/fixtures"
cases = json.loads((fixtures / "tooltips-browser-transactions.json").read_text(encoding="utf-8"))
readings = boxes = 0
maximum = 0.0
for case in cases:
    style, mode, kind = (case[key] for key in ("style", "mode", "kind"))
    prefix = root / f"native-tooltip-input-{style}-{mode}-{kind}"
    actual = json.loads(Path(str(prefix) + "-state.json").read_text(encoding="utf-8"))
    assert actual == case["steps"], (style, mode, kind, actual, case["steps"])
    readings += len(actual)
    if kind != "default":
        continue
    native = {row["id"]: row for row in json.loads(Path(str(prefix) + ".json").read_text(encoding="utf-8"))}
    for expected in case["layout"]:
        for dimension, value in expected["box"].items():
            delta = abs(native[expected["id"]]["box"][dimension] - value)
            assert delta < 0.04, (style, mode, expected["id"], dimension, delta)
            maximum = max(maximum, delta)
        boxes += 1
edges = json.loads((fixtures / "tooltip-input-edges.json").read_text(encoding="utf-8"))
for case in edges:
    actual = json.loads((root / f"native-tooltip-edge-{case['name']}.json").read_text(encoding="utf-8"))
    assert actual == case["steps"], (case["name"], actual, case["steps"])
    readings += len(actual)
print(f"Tooltip: {len(cases)} input sequences + {len(edges)} edge sequences, {readings} exact readings; {boxes} boxes, maximum delta {maximum:.6f}px")
