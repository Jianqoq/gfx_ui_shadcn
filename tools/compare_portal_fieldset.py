"""Compare physical native scopes, logical direction and actual pointer/keyboard outcomes."""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"tests/fixtures/portal-fieldset-browser.json"


def wanted(state):
    controls=[{"name":c["name"],"disabled":c["disabled"],"nativeDisabled":c["disabled"] or c["ariaDisabled"],"focusable":c["focusable"]} for c in state["controls"]]
    return {**state,"controls":sorted(controls,key=lambda c:c["name"])}


def compare(paths,complete):
    source=json.loads(SOURCE.read_text(encoding="utf-8"))
    for path,expected in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest()!=expected:raise ValueError(f"Official source changed: {path}")
    reference=hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases={(r["style"],r["mode"],r["name"]):r for r in source["reports"]}
    seen,differences,states,actions=set(),[],0,0
    for path in paths:
        native=json.loads(Path(path).read_text(encoding="utf-8"));key=(native["style"],native["mode"],native["name"])
        if key in seen:raise ValueError(f"Duplicate native case: {key}")
        seen.add(key);expected=cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256")!=reference:raise ValueError(f"Incomplete/stale capture: {path}")
        for sequence,field in [("phases","op"),("actions","action")]:
            if [p[field] for p in native[sequence]]!=[p[field] for p in expected[sequence]]:raise ValueError(f"Wrong {sequence} in {key}")
            for actual,browser in zip(native[sequence],expected[sequence],strict=True):
                target=wanted(browser["state"])
                if actual["state"]!=target:differences.append({"case":key,field:actual[field],"native":actual["state"],"official":target})
                if sequence=="phases":states+=1
                else:actions+=1
        with Image.open(ROOT/native["frame"]) as image:
            if image.size!=(700,820) or image.convert("RGBA").getchannel("A").getextrema()!=(255,255):raise ValueError(f"Incomplete frame: {key}")
    if complete and seen!=set(cases):raise ValueError(f"Incomplete matrix: missing={set(cases)-seen} extra={seen-set(cases)}")
    return {"native_scenes":len(seen),"native_states":states,"native_actions":actions,"native_control_readings":(states+actions)*10,
            "source_scenes":len(cases),"full_matrix_complete":seen==set(cases),"differences":differences,"recorded_scope_differences":len(differences),
            "reference_sha256":reference,"full_component_parity":False,
            "scope":["actual Dialog/Popover/HoverCard/Tooltip portal scopes","nested native FieldSet and first legend","authored native disability",
                     "logical direction remains inherited","span/checkbox interaction inside a disabled FieldSet","actual portal button pointer input"],
            "not_compared":["full raster equality","wrapper geometry","custom portal containers","Field/Label pointer-inert groups"]}


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("captures",nargs="+");parser.add_argument("--complete",action="store_true");parser.add_argument("--output")
    args=parser.parse_args();report=compare(args.captures,args.complete);data=json.dumps(report,indent=2)
    if args.output:Path(args.output).write_text(data+"\n",encoding="utf-8")
    print(data);raise SystemExit(bool(report["differences"]))
