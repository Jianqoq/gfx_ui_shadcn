"""Compare native Select scopes and the overflow ring's real disabled opacity."""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]

def expected(state):
    return {"disabled":state["input"]["disabled"],"inputDisabled":state["input"]["inputDisabled"],
        "snapshot":{"entries":state["form"]["entries"],"willValidate":state["input"]["willValidate"],
                    "valueMissing":state["input"]["valueMissing"],"valid":state["input"]["valid"]},
        "triggerEnabled":not(state["trigger"]["nativeDisabled"] or state["trigger"]["ariaDisabled"]),
        "probe":state["probe"],"form":state["form"]}

def ring_ratio(before_path,after_path,before_box,after_box):
    def contrast(image,box):
        x=round(box["x"]+box["width"]/2);y=round(box["y"])
        background=image.getpixel((x,y-6))
        return sum(sum(abs(a-b) for a,b in zip(image.getpixel((x+dx,y-2)),background))/3 for dx in range(-10,11))/21
    with Image.open(before_path).convert("RGB") as before, Image.open(after_path).convert("RGB") as after:
        if before.size!=(600,540) or after.size!=(600,540):
            raise ValueError("Wrong real-window capture dimensions")
        old=contrast(before,before_box);new=contrast(after,after_box)
        if old<3:raise ValueError("No actual overflowing invalid ring found in control bounds")
        return new/old

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--complete",action="store_true");parser.add_argument("--output",required=True,type=Path);parser.add_argument("reports",nargs="+",type=Path);args=parser.parse_args()
    source_path=ROOT/"tests/fixtures/select-fieldset-browser.json";source=json.loads(source_path.read_text(encoding="utf-8"));digest=hashlib.sha256(source_path.read_bytes()).hexdigest()
    for path,sha in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest()!=sha:raise ValueError(f"Official source changed: {path}")
    key=lambda r:(r["style"],r["mode"],r["name"])
    official={key(r):r for r in source["reports"]};seen=set();differences=[];states=checks=0
    for path in args.reports:
        native=json.loads(path.read_text(encoding="utf-8"));identity=key(native)
        if identity in seen or identity not in official:raise ValueError(f"Duplicate/unknown native scene: {identity}")
        seen.add(identity)
        if not native.get("capture_completed") or native.get("reference_sha256")!=digest:raise ValueError(f"Stale/incomplete native scene: {identity}")
        target=official[identity]
        if [p["op"] for p in native["phases"]]!=[p["op"] for p in target["phases"]]:raise ValueError(f"Wrong native actions: {identity}")
        for actual,phase in zip(native["phases"],target["phases"],strict=True):
            states+=1
            if actual["state"]!=expected(phase["state"]):differences.append({"scene":identity,"op":phase["op"],"native":actual["state"],"official":expected(phase["state"])})
        if native["name"]=="invalid-trigger":
            phases={p["op"]:p for p in native["phases"]};browser={p["op"]:p for p in target["phases"]}
            def frame(kind,op):return ROOT/f"artifacts/{kind}-select-fieldset-{'-'.join(identity)}-{op}.png"
            ratio=ring_ratio(frame("native","initial"),frame("native","outer-disabled"),phases["initial"]["trigger"],phases["outer-disabled"]["trigger"])
            source_ratio=ring_ratio(frame("browser","initial"),frame("browser","outer-disabled"),browser["initial"]["state"]["trigger"]["bounds"],browser["outer-disabled"]["state"]["trigger"]["bounds"])
            if abs(source_ratio-.5)>.08:raise ValueError(f"Official disabled ring changed: {identity}: {source_ratio}")
            if abs(ratio-source_ratio)>.08:differences.append({"scene":identity,"field":"overflowing invalid ring opacity","native":ratio,"official":source_ratio})
            checks+=1
    if args.complete and seen!=official.keys():raise ValueError("Native Select/FieldSet matrix is incomplete")
    result={"scope":"Independent hidden input/Trigger/Portal disability, constraints and whole-trigger opacity","scenes":len(seen),"states":states,"disabled_ring_pixel_checks":checks,"differences":differences,"reference_sha256":digest,"full_component_parity":False,
        "remaining_gates":["whole-subtree Field/FieldSet/FieldLabel interaction gate removal","physical keyboard/pointer under FieldSets","full visual, popup and Motion fidelity"]}
    args.output.write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    print(f"{len(seen)} native Select/FieldSet scenes / {states} states / {checks} ring checks / {len(differences)} differences")
    if differences:raise SystemExit(1)
if __name__ == "__main__":main()
