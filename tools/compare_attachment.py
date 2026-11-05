"""Compare actual Attachment geometry and activation, without certifying full raster parity."""
import argparse
import hashlib
import json
from pathlib import Path
from attachment_pixels import compare_idle

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/attachment-browser.json"
TOLERANCE = 0.07  # CSS subpixel quantization plus native floating-point geometry.


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for name, expected in source["sources"].items():
        if sha256(ROOT / name) != expected:
            raise ValueError(f"Changed Source input: {name}")
    reference = sha256(SOURCE)
    cases = {(r["style"], r["mode"]): r for r in source["reports"]}
    seen, differences, frames, pixels = set(), [], [], []
    maximum, count, states = 0., 0, 0
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["mode"])
        if key in seen or key not in cases:
            raise ValueError(f"Duplicate or unexpected native window {key}")
        seen.add(key)
        browser = cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256") != reference:
            raise ValueError(f"Stale or incomplete native report {key}")
        if [p["name"] for p in native["phases"]] != [p["name"] for p in browser["phases"]]:
            raise ValueError("Wrong phase sequence")
        for actual, expected in zip(native["phases"], browser["phases"], strict=True):
            states += 1
            a, b = actual["snapshot"], expected["snapshot"]
            if a["state"] != b["state"]:
                differences.append({"case": key, "phase": actual["name"],
                                    "native_state": a["state"], "source_state": b["state"]})
            boxes = {v["name"]: v for v in a["boxes"]}
            expected_boxes = {v["name"]: v for v in b["boxes"]}
            if len(boxes) != len(a["boxes"]) or boxes.keys() != expected_boxes.keys():
                raise ValueError("Missing or duplicate native Attachment boxes")
            for name, box in boxes.items():
                count += 1
                for field in ["x", "y", "width", "height"]:
                    delta = abs(box[field] - expected_boxes[name][field])
                    maximum = max(maximum, delta)
                    if delta > TOLERANCE:
                        differences.append({"case": key, "phase": actual["name"], "part": name,
                                            "field": field, "native": box[field],
                                            "source": expected_boxes[name][field]})
        if native.get("stateFrames", {}).keys() != browser.get("stateFrames", {}).keys():
            raise ValueError("Missing native state frame")
        for state, source in browser["stateFrames"].items():
            actual = native["stateFrames"][state]
            for frame in (source, actual):
                if sha256(ROOT / frame["frame"]) != frame["sha256"]:
                    raise ValueError("State frame changed after capture")
            snapshot = next(p["snapshot"] for p in browser["phases"] if p["name"] == state)
            measurements, failures = compare_idle(ROOT, actual["frame"], source["frame"], snapshot)
            pixels.append({"case": key, "state": state, "measurements": measurements})
            differences.extend({"case": key, "phase": state, **f} for f in failures)
            frames.append({"case": key, "state": state, "native": actual["frame"], "native_sha256": actual["sha256"],
                           "source": source["frame"], "source_sha256": source["sha256"]})
        native_frame, source_frame = ROOT / native["frame"], ROOT / browser["frame"]
        if sha256(source_frame) != browser["frameSha256"]:
            raise ValueError(f"Changed Source frame: {source_frame}")
        if native_frame.read_bytes()[:8] != b"\x89PNG\r\n\x1a\n":
            raise ValueError(f"Missing actual native PNG: {native_frame}")
        frames.append({"case": key, "native": native["frame"], "native_sha256": sha256(native_frame),
                       "source": browser["frame"], "source_sha256": sha256(source_frame)})
    if complete and seen != cases.keys():
        raise ValueError("Incomplete native matrix")
    return {"windows": len(seen), "states": states, "boxes": count,
            "maximum_geometry_error_px": maximum, "differences": differences,
            "frames": frames, "idle_pixels": pixels, "full_component_parity": False}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--output", type=Path)
    parser.add_argument("paths", nargs="+")
    args = parser.parse_args()
    result = compare(args.paths, args.complete)
    if args.output:
        args.output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    display = result if len(result["differences"]) < 8 else {**result, "differences": result["differences"][:8]}
    print(json.dumps(display, ensure_ascii=False, indent=2))
    if result["differences"]:
        raise SystemExit(1)
