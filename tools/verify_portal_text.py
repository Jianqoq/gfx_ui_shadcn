"""Capture and compare Portal footer/text; driver controls are outside this scope."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

from evidence_json import write_json

ROOT = Path(__file__).resolve().parents[1]
PHASES = ["default", "logical", "body", "local", "hidden", "reset"]
PARTS = ["floating-footer", "floating-text"]
TOLERANCE = 0.02
COLOR = re.compile(r"Some\(Solid\(Color \{ r: (\d+), g: (\d+), b: (\d+), a: (\d+) \}\)\)")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def compare_profile(source, native):
    identity = source["style"] + "-" + source["mode"]
    assert native["capture_completed"]
    assert (native["style"], native["mode"]) == (source["style"], source["mode"])
    assert [state["phase"] for state in native["states"]] == PHASES
    assert [state["phase"] for state in source["states"]] == PHASES
    states = {state["phase"]: state for state in native["states"]}
    hidden = states["hidden"]
    owner = hidden["rows"].get("logical-owner")
    assert owner is None or owner["box"]["height"] == 0, (identity, "logical owner remained visible")
    assert all(hidden["rows"][part]["box"]["height"] > 0 for part in PARTS)
    deltas, differences = [], []
    for expected_state in source["states"]:
        phase = expected_state["phase"]
        actual_state = states[phase]
        metrics = actual_state["metrics"]
        text = expected_state["rows"]["floating-text"]
        for actual, expected in [("font_size", "fontSize"), ("line_height", "lineHeight"), ("weight", "weight")]:
            assert metrics[actual] == text[expected], (identity, phase, actual, metrics[actual], text[expected])
        expected_family = text["family"].strip('"')
        actual_family = metrics["family"].removeprefix('Name("').removesuffix('")')
        if actual_family.startswith("Shadcn Optical "):
            # The capture exposes the selected physical face. Require the
            # prepared face for this size before comparing its source family.
            optical_size = min(float(metrics["font_size"]), 32)
            assert actual_family == f"Shadcn Optical {optical_size:g}", (identity, phase, actual_family)
            actual_family = "Inter"
        assert expected_family == actual_family, (identity, phase, "family")
        color = COLOR.fullmatch(metrics["color"])
        assert color and [int(value) for value in color.groups()] == text["rgba"], (identity, phase, "color")
        assert metrics["align"] == "Some(" + text["align"].capitalize() + ")", (identity, phase, "align")
        for part in PARTS:
            expected = expected_state["rows"][part]["box"]
            actual = actual_state["rows"][part]["box"]
            for field in ["x", "y", "width", "height"]:
                delta = abs(expected[field] - actual[field])
                deltas.append(delta)
                if delta >= TOLERANCE:
                    differences.append({"phase": phase, "part": part, "field": field,
                                        "browser": expected[field], "native": actual[field], "delta": delta})
    return {"profile": identity, "states": len(states), "max_box_delta": max(deltas),
            "geometry_differences": differences}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    binary = parser.parse_args().exe.resolve(strict=True)
    oracle = ROOT / "tests/fixtures/portal-text-browser.json"
    before = digest(binary), digest(oracle)
    profiles = []
    for source in json.loads(oracle.read_text(encoding="utf-8")):
        identity = source["style"] + "-" + source["mode"]
        output = ROOT / f"artifacts/native-portal-text-roots-{identity}.json"
        output.parent.mkdir(parents=True, exist_ok=True)
        output.unlink(missing_ok=True)
        env = os.environ.copy()
        env.update(SHADCN_CAPTURE="1", SHADCN_STYLE=source["style"], SHADCN_MODE=source["mode"])
        with output.with_suffix(".log").open("w", encoding="utf-8") as log:
            subprocess.run([str(binary)], cwd=ROOT, env=env, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=60)
        result = compare_profile(source, json.loads(output.read_text(encoding="utf-8")))
        profiles.append(result)
        print(identity, "six states; geometry differences:", len(result["geometry_differences"]), flush=True)
    assert before == (digest(binary), digest(oracle)), "binary/oracle changed during capture"
    report = {
        "renderer_revision": tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["dependencies"]["gfx_ui"]["rev"],
        "native_binary_sha256": before[0], "browser_oracle_sha256": before[1],
        "scope": PARTS, "profiles": profiles, "native_states": sum(profile["states"] for profile in profiles),
        "text_cascade_matches": True,
        "geometry_matches": not any(profile["geometry_differences"] for profile in profiles),
        "hidden_logical_owner": "verified in every profile and included in the strict comparison",
    }
    target = ROOT / "artifacts/portal-text-roots-comparison.json"
    write_json(target, report)
    print("Report:", target)
    if not report["geometry_matches"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
