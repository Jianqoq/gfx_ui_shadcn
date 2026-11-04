"""Compare native per-input scope/form behavior; pointer, reset and full raster parity are separate gates."""
import argparse
import hashlib
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]

def expected(state):
    return {"controls": [{"value": c["value"], "checked": c["checked"], "disabled": c["input"]["disabled"],
        "inputDisabled": c["input"]["inputDisabled"], "nativeDisabled": c["nativeDisabled"],
        "rootEnabled": not c["nativeDisabled"], "required": c["input"]["required"],
        "readOnly": c["input"]["readOnly"]} for c in state["controls"]], "events": state["events"], "form": state["form"]}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--complete", action="store_true")
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("reports", nargs="+", type=Path)
    args = parser.parse_args()
    source_path = ROOT / "tests/fixtures/radio-fieldset-browser.json"
    source = json.loads(source_path.read_text(encoding="utf-8"))
    digest = hashlib.sha256(source_path.read_bytes()).hexdigest()
    key = lambda r: (r["style"], r["mode"], r["name"])
    official = {key(r): r for r in source["reports"]}
    seen, differences, states = set(), [], 0
    for path in args.reports:
        native = json.loads(path.read_text(encoding="utf-8"))
        identity = key(native)
        if identity in seen or identity not in official:
            raise ValueError(f"Duplicate or unknown native scene: {identity}")
        seen.add(identity)
        if native.get("reference_sha256") != digest or not native.get("capture_completed"):
            raise ValueError(f"Stale or incomplete native scene: {identity}")
        phases = official[identity]["phases"]
        if [p["op"] for p in native["phases"]] != [p["op"] for p in phases]:
            raise ValueError(f"Incorrect native actions: {identity}")
        for actual, phase in zip(native["phases"], phases, strict=True):
            states += 1
            if actual["state"] != expected(phase["state"]):
                differences.append({"scene": identity, "op": phase["op"], "native": actual["state"], "official": expected(phase["state"])})
            if len(actual["roots"]) != 3:
                raise ValueError(f"Missing actual native semantic roots: {identity}")
            for control in actual["state"]["controls"]:
                if actual["roots"][control["value"]]["checked"] != control["checked"]:
                    raise ValueError(f"Stale actual native selection: {identity}")
    if args.complete and seen != official.keys():
        raise ValueError("Native matrix is incomplete")
    result = {"scope": "Per-item HTML FieldSet inheritance, root enablement, live selection, FormData and native constraints",
        "scenes": len(seen), "states": states, "differences": differences,
        "reference_sha256": digest, "full_component_parity": False,
        "remaining_gates": ["whole-subtree Field/FieldSet interaction gate removal", "physical pointer/keyboard under FieldSets", "native radio input reset", "full visual and motion fidelity"]}
    args.output.write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8")
    print(f"{len(seen)} native Radio/FieldSet scenes / {states} states / {len(differences)} differences")
    if differences:
        raise SystemExit(1)

if __name__ == "__main__":
    main()
