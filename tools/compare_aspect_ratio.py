"""Compare the pinned AspectRatio rectangles with native stock-Taffy layout."""
from pathlib import Path
import json

ARTIFACTS = Path(__file__).resolve().parents[1] / "artifacts"
TOLERANCE = 1 / 32

# These browser differences also reproduce with the official Taffy tree. Keep them explicit
# so changes in an otherwise matching case cannot pass as an accepted layout difference.
STOCK_TAFFY_DIFFERENCES = {
    "available-width-tall",
    "clip-overflow",
    "content-box-tall",
    "content-minimum",
    "cyclic-percentage",
    "empty-height-driven",
    "empty-max-height",
    "empty-min-height",
    "flex-column-400-parent",
    "flex-column-80-parent",
    "flex-start-max-height",
    "flex-start-parent",
    "grid-height-driven",
    "grid-max-height",
    "grid-max-width-content",
    "grid-tracks-400-parent",
    "grid-tracks-80-parent",
    "height-driven-max-width",
    "height-driven-min-width",
    "height-driven-wide-content",
    "height-fit-content",
    "height-max-content",
    "height-max-content-min-width",
    "height-min-content",
    "height-min-content-max-width",
    "max-height",
    "max-height-and-content",
    "max-width-and-content",
    "min-height",
    "two-blocks",
    "width-max-content-definite-height-wide",
    "width-min-content-definite-height-wide",
}


def compare():
    browser, native = (
        json.loads((ARTIFACTS / f"{origin}-aspect-ratio.json").read_text(encoding="utf-8"))
        for origin in ("browser", "native")
    )
    ids = [row["id"] for row in browser]
    assert ids == [row["id"] for row in native] and len(ids) == len(set(ids)) == 70
    differing = set()
    max_match = 0
    for expected, actual in zip(browser, native):
        name = expected["id"]
        assert expected["role"] is None and expected["tabIndex"] is None, name
        assert len(expected["children"]) == len(actual["children"]), name
        expected_boxes = [expected["root"], *expected["children"]]
        actual_boxes = [actual["root"], *actual["children"]]
        delta = max(
            abs(browser_value - native_box[field])
            for browser_box, native_box in zip(expected_boxes, actual_boxes)
            for field, browser_value in browser_box.items()
        )
        if delta > TOLERANCE:
            differing.add(name)
        else:
            max_match = max(max_match, delta)
    assert differing == STOCK_TAFFY_DIFFERENCES, {
        "new": sorted(differing - STOCK_TAFFY_DIFFERENCES),
        "resolved": sorted(STOCK_TAFFY_DIFFERENCES - differing),
    }
    print(f"{len(ids) - len(differing)} AspectRatio cases match Chromium "
          f"(max {max_match:.6f}px), {len(differing)} documented stock-Taffy differences")


if __name__ == "__main__":
    compare()
