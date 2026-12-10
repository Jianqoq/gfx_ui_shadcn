"""Compare real Message frames and geometry; keep unresolved intrinsic widths visible."""
import argparse
import hashlib
import json
import struct
from pathlib import Path
from message_text_pixels import compare_text
ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/message-browser.json"
TOLERANCE = 0.07

def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def png_size(path):
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"Missing PNG frame: {path}")
    return struct.unpack(">II", data[16:24])

def known_intrinsic_case(phase, name, field):
    return ((phase == "long" and name == "bubble-content" and field == "width") or
            (phase == "narrow" and name in {"bubble", "bubble-content"} and field in {"x", "width"}))

def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for name, expected in source["sources"].items():
        if sha256(ROOT / name) != expected:
            raise ValueError(f"Changed Source input: {name}")
    cases = {(r["style"], r["mode"]): r for r in source["reports"]}
    seen, differences, intrinsic, frames = set(), [], [], []
    text_edges = []
    count, states, maximum = 0, 0, 0.
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["mode"])
        if key in seen or key not in cases:
            raise ValueError(f"Duplicate or unexpected native Message window {key}")
        seen.add(key)
        if not native.get("capture_completed") or native.get("reference_sha256") != sha256(SOURCE):
            raise ValueError("Stale or incomplete native Message report")
        browser = cases[key]
        if [p["name"] for p in native["phases"]] != [p["name"] for p in browser["phases"]]:
            raise ValueError("Missing native Message phase")
        for actual, expected in zip(native["phases"], browser["phases"], strict=True):
            states += 1
            if actual["snapshot"]["state"] != expected["snapshot"]["state"]:
                raise ValueError("Message state changed during capture")
            boxes = {v["name"]: v for v in actual["snapshot"]["boxes"]}
            wanted = {v["name"]: v for v in expected["snapshot"]["boxes"]}
            if len(boxes) != len(actual["snapshot"]["boxes"]) or boxes.keys() != wanted.keys():
                raise ValueError("Missing or duplicate native Message box")
            for name, box in boxes.items():
                count += 1
                for field in ("x", "y", "width", "height"):
                    delta = abs(box[field] - wanted[name][field])
                    maximum = max(maximum, delta)
                    if delta > TOLERANCE:
                        record = {"case": key, "phase": actual["name"], "part": name,
                                  "field": field, "native": box[field], "source": wanted[name][field]}
                        # Bound the documented upstream residual rather than silently accepting
                        # arbitrary geometry failures in these two edge cases.
                        limit = 0.3 if actual["name"] == "long" else 22.16
                        (intrinsic if known_intrinsic_case(actual["name"], name, field) and delta <= limit else differences).append(record)
            for frame in (actual, expected):
                if sha256(ROOT / frame["frame"]) != frame["sha256"]:
                    raise ValueError("Message frame changed after capture")
            if png_size(ROOT / actual["frame"]) != png_size(ROOT / expected["frame"]):
                raise ValueError("Native and browser Message frames have different physical dimensions")
            if actual["name"] == "end-ghost":
                measurements, failures = compare_text(ROOT, actual["frame"], expected["frame"], expected["snapshot"]["boxes"])
                text_edges.append({"case": key, **measurements})
                differences.extend({"case": key, "phase": actual["name"], **failure} for failure in failures)
            frames.append({"case": key, "phase": actual["name"], "native": actual["frame"],
                           "native_sha256": actual["sha256"], "source": expected["frame"],
                           "source_sha256": expected["sha256"]})
    if complete and seen != cases.keys():
        raise ValueError("Incomplete native Message matrix")
    native_sources = ["Cargo.toml", "Cargo.lock", "src/message.rs", "src/message/context.rs",
                      "src/message/skin.rs", "src/bubble.rs", "src/bubble/context.rs", "src/bubble/skin.rs",
                      "src/data.rs", "src/part_index.rs", "src/layout_direction.rs", "src/scoped.rs",
                      "examples/message.rs", "examples/message/capture.rs",
                      "examples/support/message_fixture.rs"]
    return {"windows": len(seen), "states": states, "boxes": count, "maximum_geometry_error_px": maximum,
            "differences": differences, "known_intrinsic_width_differences": intrinsic, "frames": frames,
            "native_sources": {p: sha256(ROOT / p) for p in native_sources},
            "verifier_sources": {p: sha256(ROOT / p) for p in ["tools/compare_messages.py", "tools/message_text_pixels.py", "tools/png_pixels.py", "tools/native_capture.py"]},
            "text_edges": text_edges, "full_component_parity": False}

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--output", type=Path)
    parser.add_argument("paths", nargs="+")
    args = parser.parse_args()
    result = compare(args.paths, args.complete)
    if args.output:
        args.output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k not in {"frames", "native_sources"}}, ensure_ascii=False))
    if result["differences"]:
        raise SystemExit(1)
