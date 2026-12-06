"""Compare the pinned Chromium Trace with real Windows native captures."""
import argparse
import json
import math
import shutil

from compare_dropdown_menu import ARTIFACTS, BOX_FIELDS, ROOT, load, sha
from png_pixels import read_png

STYLES = ("nova", "vega")
MODES = ("light", "dark")
SCENES = ("wide", "narrow", "rtl")
GEOMETRY_EPSILON = 0.06


def compare_scene(scene):
    key = "-".join(scene[field] for field in ("style", "mode", "scene"))
    native = load(ARTIFACTS / f"native-trace-{key}.json")
    reports, frames = [], []
    for web, own in zip(scene["stages"], native, strict=True):
        phase = web["phase"]
        assert phase == own["phase"], (key, phase, own["phase"])
        for field in ("expanded", "values", "focus"):
            assert web[field] == own[field], (key, phase, field, web[field], own[field])
        assert web["decorative"], (key, phase)
        assert own["mounted"] == [web["expanded"][0], True], (key, phase, own["mounted"])
        assert (web["boxes"]["status"]["status"] or "idle") == own["status"], (key, phase)
        assert set(web["boxes"]) == set(own["boxes"]), (
            key, phase, set(web["boxes"]) ^ set(own["boxes"]),
        )
        errors = {}
        for name, box in web["boxes"].items():
            # An inline browser span reports ink line boxes. Native Text occupies the block.
            # Their wrapping width and vertical rhythm are covered by the detail panel boxes.
            if name in ("detail", "controlled-detail"):
                continue
            target = own["boxes"][name]
            delta = max(abs(box[field] - target[field]) for field in BOX_FIELDS)
            assert delta <= GEOMETRY_EPSILON, (key, phase, name, delta, box, target)
            errors[name] = delta
        reports.append({
            "phase": phase,
            "compared_bounds": len(errors),
            "maximum_geometry_delta_px": round(max(errors.values()), 6),
            "expanded": own["expanded"],
            "focus": own["focus"],
            "values": own["values"],
        })
        if "frame" in web:
            browser = ARTIFACTS / f"browser-trace-{key}-{phase}.png"
            own_png = ARTIFACTS / f"native-trace-{key}-{phase}.png"
            assert web["frameSha256"] == sha(browser), browser
            frames.append((key, phase, web["boxes"], browser, own_png))
    return {"scene": key, "states": reports}, frames


def compare_pixels(frame):
    key, phase, boxes, browser, native = frame
    points = {"background": (700, 600)}
    # The first 16px icon stroke runs horizontally at 7/24 of its height. At these
    # interior points it samples the glyph fill, rather than its anti-aliased end cap.
    for part in ("idle", "status", "pending", "action-line", "controlled-line"):
        icon = boxes[f"{part}-icon"]
        points[part] = (math.floor(icon["x"] + 8), math.floor(icon["y"] + 4))
    for part in ("content-inner", "controlled-content-inner"):
        if part in boxes:
            inner = boxes[part]
            points[part] = (math.floor(inner["x"]), math.floor(inner["y"] + 4))
    if phase == "focus":
        trigger = boxes["trigger"]
        points["ring"] = (
            math.floor(trigger["x"] + trigger["width"] / 2),
            math.floor(trigger["y"] - 2),
        )
    colors = []
    for file in (browser, native):
        size, pixel = read_png(file)
        assert size == (720, 620), (file, size)
        colors.append({name: pixel(*point)[:3] for name, point in points.items()})
    deltas = {
        name: max(abs(a - b) for a, b in zip(colors[0][name], colors[1][name], strict=True))
        for name in points
    }
    assert max(deltas.values()) <= 4, (key, phase, points, colors, deltas)
    assert colors[0]["pending"] != colors[0]["idle"], (key, phase, colors)
    if phase == "focus":
        assert colors[0]["ring"] != colors[0]["background"], (key, phase, colors)
    return {
        "scene": key,
        "phase": phase,
        "points": points,
        "maximum_color_channel_delta": max(deltas.values()),
        "sha256": {file.name: sha(file) for file in (browser, native)},
    }


def compare_motion(motion):
    mode, direction = motion["mode"], motion["direction"]
    key = f"{mode}-motion-{direction}"
    native = load(ARTIFACTS / f"native-trace-{key}.json")
    browser_frame = ROOT / motion["frame"]
    native_frame = ARTIFACTS / f"native-trace-{key}-shimmer.png"
    assert motion["frameSha256"] == sha(browser_frame)
    assert native["shimmer_max_channel_change"] >= 28, (key, native)
    assert 0.0 < native["opening_height"] < native["full_height"], (key, native)
    for state in ("exit_retained", "reversed_open", "reduced_motion_restores_solid",
                  "hidden_shimmer_reaches_idle", "reversal_retains_identity"):
        assert native[state], (key, state, native)
    return {
        "scene": key,
        "source_shimmer": motion["shimmer"],
        "source_panel": motion["timing"],
        "native": native,
        "sha256": {file.name: sha(file) for file in (browser_frame, native_frame)},
    }, (browser_frame, native_frame)


def main(freeze):
    browser = load(ARTIFACTS / "trace-browser.json")
    expected = {(style, mode, scene) for style in STYLES for mode in MODES for scene in SCENES}
    reports, shots = [], []
    for scene in browser["reports"]:
        expected.remove((scene["style"], scene["mode"], scene["scene"]))
        report, images = compare_scene(scene)
        reports.append(report)
        shots.extend(images)
    assert not expected, expected
    samples = [compare_pixels(shot) for shot in shots]
    motions, motion_shots = [], []
    for scene in browser["motions"]:
        report, images = compare_motion(scene)
        motions.append(report)
        motion_shots.extend(images)
    states = [state for report in reports for state in report["states"]]
    maximum_geometry = max(state["maximum_geometry_delta_px"] for state in states)
    maximum_color = max(sample["maximum_color_channel_delta"] for sample in samples)
    print(f"{len(reports)} scenes, {len(states)} states, {sum(s['compared_bounds'] for s in states)} bounds, "
          f"{len(samples)} image pairs, {len(motions)} Motion scenes; "
          f"geometry {maximum_geometry} px, sampled RGB {maximum_color}")
    if freeze:
        # Keep an illustrative set in Git. All captured images retain their hashes in the report.
        examples = {
            "nova-light-wide-open",
            "vega-dark-narrow-focus",
            "nova-light-rtl-initial",
        }
        for key, phase, _, browser_frame, native_frame in shots:
            if f"{key}-{phase}" in examples:
                for file in (browser_frame, native_frame):
                    shutil.copyfile(file, ROOT / "docs/screenshots" / file.name)
        for file in motion_shots:
            if file.name in ("browser-trace-motion-dark-ltr.png", "native-trace-dark-motion-ltr-shimmer.png"):
                shutil.copyfile(file, ROOT / "docs/screenshots" / file.name)
        paths = [
            "src/trace.rs", "src/collapsible/model.rs", "src/collapsible/trigger.rs",
            "src/collapsible/content.rs", "src/collapsible/content/model.rs",
            "src/collapsible/content/model/factory.rs", "src/collapsible/content/model/measurement.rs",
            "src/collapsible/content/model/size.rs", "src/collapsible/content/scope.rs",
            "src/collapsible/transition.rs",
            "src/dialog.rs", "src/dialog/action.rs", "src/dialog_action.rs", "src/lib.rs",
            "Cargo.lock", "examples/trace.rs", "cli/tests/source_install.rs", "tools/compare_trace.py",
        ]
        paths += [file.relative_to(ROOT).as_posix() for prefix in ("src/trace", "examples/trace")
                  for file in (ROOT / prefix).rglob("*.rs")]
        output = {
            "browser": browser["browser"], "scenes": reports, "screenshots": samples, "motion": motions,
            "sources": {**browser["sources"], **{file: sha(ROOT / file) for file in sorted(paths)}},
        }
        (ROOT / "docs/trace-native.json").write_text(
            json.dumps(output, indent=2) + "\n", encoding="utf-8", newline="\n",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    main(parser.parse_args().freeze)
