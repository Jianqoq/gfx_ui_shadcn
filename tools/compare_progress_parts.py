"""Compare real native Progress-part geometry with the independent pinned browser scene."""
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "artifacts"

def compare():
    oracle = json.loads((ROOT / "tests/fixtures/progress-parts-browser.json").read_text(encoding="utf-8"))
    maximum = rgb_max = boxes = samples = 0
    profiles = []
    for profile in oracle["profiles"]:
        name = profile["style"] + "-" + profile["mode"]
        owners = None
        for state in profile["phases"]:
            phase = state["phase"]
            suffix = name + "-" + phase
            native = json.loads((ART / ("native-progress-parts-" + suffix + ".json")).read_text(encoding="utf-8-sig"))
            assert (native["style"], native["mode"], native["phase"]) == (profile["style"], profile["mode"], phase)
            actual = {item["id"]: item for item in native["nodes"]}
            expected = {item["id"]: item for item in state["nodes"]}
            assert actual.keys() == expected.keys(), (suffix, actual.keys() ^ expected.keys())
            current = {key:item["owner"] for key,item in actual.items()}
            assert len(set(current.values())) == len(current), "fixture unexpectedly aliases distinct parts"
            if owners is None:
                owners = current
            assert current == owners, (suffix, "controlled updates replaced native owners")
            observed_image = Image.open(ART / ("native-progress-parts-" + suffix + ".png")).convert("RGB")
            source_image = Image.open(ART / ("browser-progress-parts-" + suffix + ".png")).convert("RGB")
            assert observed_image.size == source_image.size == (840, 600)
            for key, item in actual.items():
                target = expected[key]["box"]
                for axis in ("x", "y", "width", "height"):
                    delta = abs(item["box"][axis] - target[axis])
                    maximum = max(maximum, delta)
                    assert delta <= .02, (suffix, key, axis, item["box"], target, delta)
                boxes += 1
                if key.endswith("-track") or key == "extra-empty":
                    for fraction in (.05, .25, .5, .75, .95):
                        x = round(target["x"] + target["width"] * fraction)
                        y = int(target["y"] + target["height"] / 2)
                        observed, source = observed_image.getpixel((x,y)), source_image.getpixel((x,y))
                        delta = max(abs(a-b) for a,b in zip(observed, source))
                        rgb_max = max(rgb_max, delta)
                        assert delta <= 2, (suffix, key, (x,y), observed, source)
                        samples += 1
        profiles.append({"style":profile["style"], "mode":profile["mode"], "states":len(profile["phases"]), "parts":len(owners)})
    result = {"profiles":profiles, "boxes":boxes, "track_samples":samples,
              "max_box_delta":maximum, "max_rgb_delta":rgb_max, "status":"in_progress",
              "scope":"Independent part composition and settled state updates. No full transition, overlap painter order, Intl or DPR parity claim."}
    (ART / "progress-parts-comparison.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8", newline="\n")
    print(json.dumps(result))

if __name__ == "__main__":
    compare()
