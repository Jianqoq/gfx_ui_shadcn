"""Verify complete source/native accessibility sequences and preserve their capture evidence."""
import json
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[1]
source = json.loads((root / "tests/fixtures/select-accessibility-browser.json").read_text(encoding="utf-8"))
cases = json.loads((root / "tests/fixtures/select-accessibility-cases.json").read_text(encoding="utf-8"))
expected = {(style, case["name"]) for style in ["nova", "vega"] for case in cases}
assert {(report["style"], report["name"]) for report in source} == expected
reports, states, options, images = [], 0, 0, 0
for browser in source:
    suffix = f'select-accessibility-{browser["style"]}-{browser["name"]}'
    native = json.loads((root / f"artifacts/native-{suffix}.json").read_text(encoding="utf-8"))
    assert native["all_assertions_completed"] is True
    assert native["phases"] == browser["phases"], suffix
    assert any(phase["state"]["open"] for phase in native["phases"]), suffix
    for phase in native["phases"]:
        state = phase["state"]
        assert state["trigger"]["controls"] == (["listbox"] if state["open"] else []), (suffix, phase["op"])
        states += 1
        options += len(state["list"]["options"]) if state["list"] else 0
    for kind in ["browser", "native"]:
        for stage in ["", "-open"]:
            image = Image.open(root / f"artifacts/{kind}-{suffix}{stage}.png")
            assert image.size == (1040, 480), (suffix, kind, stage, image.size)
            images += 1
    reports.append(native)
(root / "artifacts/native-select-accessibility.json").write_text(json.dumps(reports, indent=2) + "\n", encoding="utf-8")
print(f"{len(reports)} complete source/native sequences: {states} states, {options} option states; {images} open/final captures present")
