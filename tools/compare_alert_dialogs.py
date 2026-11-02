"""Compare real AlertDialog structure and paint; report the outstanding text-box gaps explicitly."""
import json
import math
import sys
from pathlib import Path
from png_pixels import read_png

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "artifacts"
scenes = json.loads((root / "browser-alert-dialogs.json").read_text(encoding="utf-8"))
count = surfaces = ink_checks = 0
maximum = 0.0
text_gaps = []
for scene in scenes:
    if "style" not in scene:
        continue
    style, mode, size = (scene[key] for key in ("style", "mode", "size"))
    for narrow in (False, True):
        name = f"alert-dialogs-{style}-{mode}-{size}-{'media' if scene['media'] else 'plain'}" + ("-narrow" if narrow else "")
        native = {row["id"]: row for row in json.loads((root / f"native-{name}.json").read_text(encoding="utf-8"))}
        expected = {row["id"]: row for row in scene["narrow" if narrow else "nodes"]}
        parts = {"content", "header", "footer", "cancel", "action"} | ({"media", "icon"} if scene["media"] else set())
        assert parts <= native.keys(), (name, "missing native parts", parts - native.keys())
        for part in parts:
            delta = max(abs(native[part]["box"][key] - value) for key, value in expected[part]["box"].items())
            maximum = max(maximum, delta)
            assert delta < 0.03, (name, part, native[part]["box"], expected[part]["box"])
            count += 1
        for part in ("title", "description"):
            actual, target = native[part]["box"], expected[part]["box"]
            for key in ("y", "height"):
                assert abs(actual[key] - target[key]) < 0.03, (name, part, key, actual, target)
            delta = max(abs(actual[key] - value) for key, value in target.items())
            if delta >= 0.03:
                text_gaps.append({"case": name, "part": part, "native": actual, "browser": target, "max_delta": delta})
        size_px, reference = read_png(root / f"browser-{name}.png")
        native_size, paint = read_png(root / f"native-{name}.png")
        assert size_px == native_size == (480 if narrow else 960, 720)
        popup, footer = (expected[part]["box"] for part in ("content", "footer"))
        points = [(10, 700), (math.ceil(popup["x"] + 8), math.ceil(popup["y"] + 8)),
                  (math.ceil(footer["x"] + 8), math.ceil(footer["y"] + 8))]
        for x, y in points:
            assert max(abs(a-b) for a, b in zip(reference(x, y), paint(x, y))) <= 2, (name, "surface", x, y, reference(x, y), paint(x, y))
            surfaces += 1
        background = paint(*points[1])
        for part in {"title", "description"} | ({"icon"} if scene["media"] else set()):
            box = native[part]["box"]
            pixels = [paint(x, y)
                      for y in range(math.floor(box["y"]), math.ceil(box["y"] + box["height"]))
                      for x in range(math.floor(box["x"]), math.ceil(box["x"] + box["width"]))]
            assert sum(max(abs(a-b) for a, b in zip(color, background)) > 20 for color in pixels) > 3, (name, part, "missing ink")
            assert all(max(color) - min(color) <= 1 for color in pixels), (name, part, "neutral UI acquired RGB fringes")
            ink_checks += 1
        state = json.loads((root / f"native-{name}-state.json").read_text(encoding="utf-8"))
        expected_events = "".join(f"{str(event['open']).lower()}:{event['reason']};" for event in scene["state"]["events"])
        assert state["open"] is False and state["events"] == expected_events, (name, state, expected_events)
print(f"{count} AlertDialog structure boxes match (max {maximum:.6f}px); {surfaces} surfaces and {ink_checks} neutral ink checks; 32 real interaction sequences passed")
print(f"{len(text_gaps)} text boxes retain explicit optical-sizing / wrapped-intrinsic-width gaps; largest {max((row['max_delta'] for row in text_gaps), default=0.0):.6f}px. Full parity remains in_progress.")
(root / "alert-dialog-text-gaps.json").write_text(json.dumps(text_gaps, indent=2) + "\n", encoding="utf-8")
