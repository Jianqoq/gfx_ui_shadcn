"""Compare the authored rich Alert Dialog's focus, link geometry and hover paint."""

from collections import Counter
import json
from pathlib import Path
import sys

from png_pixels import read_png


def distance(first, second):
    return max(abs(a - b) for a, b in zip(first, second))


def stroke(bitmap, paper, columns, bottom):
    rows = []
    for y in range(bottom - 2, bottom + 5):
        color, count = Counter(bitmap(x, y) for x in columns).most_common(1)[0]
        if count >= 0.7 * len(columns) and distance(color, paper) > 8:
            rows.append((y, color))
    assert rows, "missing underline band"
    coverage = tuple(sum(abs(color[i] - paper[i]) for _, color in rows) for i in range(3))
    center = sum(y * distance(color, paper) for y, color in rows) / max(coverage)
    return rows, coverage, center


root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("artifacts")
scenes = json.loads((root / "browser-alert-dialogs-rich.json").read_text(encoding="utf-8"))
assert len(scenes) == 8
samples = 0
maximum = 0.0
max_center = 0.0
max_coverage = 0
for scene in scenes:
    name = f"alert-dialogs-{scene['key']}"
    expected = scene["link"]
    native = json.loads((root / f"native-{name}.json").read_text(encoding="utf-8"))
    delta = max(abs(native[key] - expected[key]) for key in ("x", "y", "width", "height"))
    assert delta < 0.03, (name, "link bounds", native, expected)
    maximum = max(maximum, delta)

    state = json.loads((root / f"native-{name}-state.json").read_text(encoding="utf-8"))
    events = "".join(
        f"{str(event['open']).lower()}:{event['reason']};"
        for event in scene["state"]["events"]
    )
    assert state == {
        "kind": "rich",
        "open": False,
        "events": events,
    }, (name, state)
    assert expected["decoration"] == "underline" and expected["offset"] == "3px"
    assert expected["color"] == expected["foreground"]

    source_size, source = read_png(root / f"browser-{name}.png")
    actual_size, actual = read_png(root / f"native-{name}.png")
    assert source_size == actual_size == (scene["width"], 720)
    left = round(expected["x"]) + 2
    right = round(expected["x"] + expected["width"]) - 2
    top = round(expected["y"])
    bottom = round(expected["y"] + expected["height"])
    paper = Counter(
        source(x, y) for y in range(top, bottom + 5) for x in range(left, right)
    ).most_common(1)[0][0]
    columns = range(left, right)
    source_rows, source_coverage, source_center = stroke(source, paper, columns, bottom)
    actual_rows, actual_coverage, actual_center = stroke(actual, paper, columns, bottom)
    # A half-pixel Chromium baseline can split the 1 px underline across two rows.
    # Check integrated stroke contrast, coverage and center against the fitted native row.
    center_delta = abs(actual_center - source_center)
    coverage_delta = distance(actual_coverage, source_coverage)
    assert center_delta <= 0.5 and coverage_delta <= 3, (
        name, source_rows, actual_rows, center_delta, coverage_delta
    )
    max_center = max(max_center, center_delta)
    max_coverage = max(max_coverage, coverage_delta)
    count = sum(
        all(source(x, y) == color for y, color in source_rows)
        and all(actual(x, y) == color for y, color in actual_rows)
        for x in columns
    )
    assert count >= 0.7 * len(columns), (name, "underline length", count, len(columns))
    samples += count

print(f"8 rich Alert Dialog links match (max {maximum:.6f}px), {samples} underline columns; "
      f"stroke center max {max_center:.3f}px, integrated contrast max {max_coverage}")
