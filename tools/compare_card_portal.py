"""Compare real source/native Card-Portal states, without claiming glyph-raster equivalence."""
import argparse
import hashlib
import json
from pathlib import Path
from evidence_json import write_json
from png_pixels import read_png
ROOT = Path(__file__).resolve().parents[1]
IDS = ("card", "header", "title", "content", "portal", "floating-title",
       "floating-description", "floating-action", "floating-footer",
       "inner-card", "inner-header", "inner-title", "inner-footer")
PHASES = ("default", "small", "spacing")
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def compare_state(actual, expected):
    assert actual["phase"] == expected["phase"]
    metrics = actual["metrics"]
    assert metrics["footer_spacing"] == expected["rows"]["floating-footer"]["padding"]["left"] == 0
    assert metrics["title_font_size"] == expected["rows"]["floating-title"]["fontSize"] == 16
    assert metrics["inner_title_font_size"] == expected["rows"]["inner-title"]["fontSize"] == 16
    assert set(actual["rows"]) == set(IDS)
    deltas = {name: max(abs(actual["rows"][name]["box"][d] - expected["rows"][name]["box"][d])
                       for d in ("x", "y", "width", "height")) for name in IDS}
    assert max(deltas.values()) < 0.04, (actual["phase"], deltas)
    return deltas
def compare(directory):
    source = json.loads((ROOT / "tests/fixtures/card-portal-browser.json").read_text(encoding="utf-8"))
    assert {(p["style"], p["mode"]) for p in source} == {(s, m) for s in ("nova", "vega") for m in ("light", "dark")}
    assert len(source) == 4
    profiles = []
    for case in source:
        identity = case["style"] + "-" + case["mode"]
        native_report = directory / ("native-card-portal-" + identity + ".json")
        actual = json.loads(native_report.read_text(encoding="utf-8"))
        assert (actual["style"], actual["mode"]) == (case["style"], case["mode"])
        assert actual["capture_completed"] and actual["retained_identity"]
        assert tuple(s["phase"] for s in case["states"]) == PHASES
        assert tuple(s["phase"] for s in actual["states"]) == PHASES
        states = []
        for a, e in zip(actual["states"], case["states"]):
            deltas = compare_state(a, e)
            phase = a["phase"]
            browser = directory / f"browser-card-portal-{identity}-{phase}.png"
            native = directory / f"native-card-portal-{identity}-{phase}.png"
            size, npixel = read_png(native)
            other, bpixel = read_png(browser)
            assert size == other == (900, 600)
            probes = [(880, 580)]
            for name in ("card", "inner-card"):
                b = e["rows"][name]["box"]
                x, y, w, h = (b[d] for d in ("x", "y", "width", "height"))
                probes.extend([(round(x+w-5), round(y+h/2)), (round(x+w-1), round(y+h/2))])
            error = max(abs(v-w) for x,y in probes for v,w in zip(npixel(x,y),bpixel(x,y)))
            assert error <= 2, (identity, phase, "surface/border paint", error)
            states.append({"phase":phase, "boxes":len(deltas), "box_deltas":deltas,
                           "solid_samples":len(probes), "solid_max_channel_delta":error,
                           "native_sha256":digest(native), "browser_sha256":digest(browser)})
        profiles.append({"style":case["style"], "mode":case["mode"], "states":states,
                         "native_report_sha256":digest(native_report)})
    return {"scope":"4 actual DX12 windows / 12 states; 156 part boxes, actual prepared spacing/font sizes, stable identity and solid surface/border samples; excludes glyph raster/optical sizing, custom portal targets and complete CSS inheritance",
            "profiles":profiles, "states":12, "boxes":156}
if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--directory", type=Path, default=ROOT / "artifacts")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/card-portal-comparison.json")
    args = parser.parse_args()
    result = compare(args.directory)
    write_json(args.output, result)
    print(json.dumps({"states":result["states"], "boxes":result["boxes"]}))
