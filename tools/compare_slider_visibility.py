"""Verify the explicitly documented initial-hidden measurement fix, not bug parity."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import shutil
ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"tests/fixtures/slider-visibility-browser.json"
def load(path):return json.loads(Path(path).read_text(encoding="utf-8"))
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def compare_scene(source,native):
    assert [p["op"] for p in native["phases"]]==["initial","shown","changed","hidden-again","shown-again"],"missing/reordered visibility phases"
    assert [p["op"] for p in source["phases"]]==[p["op"] for p in native["phases"]],"source phase mismatch"
    owner=None;identities=None;result=[]
    for actual,wanted in zip(native["phases"],source["phases"],strict=True):
        state=actual["state"];op=actual["op"]
        assert state["changes"]==0,(op,"geometry emitted a value event")
        if owner is None:owner=state["owner"]
        assert state["owner"]==owner,(op,"remounted Slider")
        expected=float(wanted["state"]["thumbs"][0]["now"])
        assert type(state["value"]) in (int,float) and state["value"]==expected,(op,"fake/non-source value")
        assert state["entries"]==[["risk",str(int(expected))]]*2,(op,"form entries changed")
        if op in ("shown","changed","shown-again"):
            assert type(state["control_width"]) in (int,float) and abs(state["control_width"]-320)<0.001
            thumbs=state["thumbs"];assert len(thumbs)==2,(op,"missing visible thumbs")
            ids=[t["id"] for t in thumbs];assert len(set(ids))==2,"duplicate input identity"
            if identities is None:identities=ids
            assert ids==identities,(op,"remounted numeric inputs")
            for thumb in thumbs:
                assert thumb["value"]==expected and not thumb["disabled"],(op,"numeric availability/value changed")
                for k in ("x","y","width","height"):
                    assert type(thumb[k]) in (int,float) and math.isfinite(thumb[k]),(op,k,"invalid box")
                assert thumb["width"]>0 and thumb["height"]>0,(op,"invisible box")
            if op=="shown":
                assert all(t["visibility"]=="hidden" for t in wanted["state"]["thumbs"]),"source defect was not independently observed"
                assert all(abs(t["x"]-32)<0.001 for t in thumbs),"zero-valued thumb is not at the start"
            else:
                for thumb,reference in zip(thumbs,wanted["state"]["thumbs"],strict=True):
                    assert reference["visibility"]=="visible"
                    assert max(abs(thumb[k]-reference["box"][k]) for k in ("x","y","width","height"))<=0.025
        result.append({"op":op,"native":state,"official":wanted["state"],
                       "deliberate_upstream_bug_correction":op=="shown"})
    return result

def main(paths,exe,complete,freeze,output):
    source=load(SOURCE)
    for p,digest in source["sources"].items():assert sha(ROOT/p)==digest,("official source changed",p)
    index={tuple(s[k] for k in ("style","mode","name")):s for s in source["reports"]}
    if not paths:paths=[ROOT/("artifacts/native-slider-visibility-"+"-".join(k)+".json") for k in index]
    seen=set();reports=[];pictures={};binary=sha(exe) if exe else None
    folder=ROOT/"docs/screenshots/slider-visibility"
    if freeze:folder.mkdir(parents=True,exist_ok=True)
    for path in paths:
        native=load(path);key=tuple(native[k] for k in ("style","mode","name"))
        assert key in index and key not in seen,("unknown/duplicate scene",key)
        seen.add(key);assert native["capture_completed"] and native["reference_sha256"]==sha(SOURCE),"stale source capture"
        if binary is None:binary=native["native_executable_sha256"]
        assert native["native_executable_sha256"]==binary,"mixed/stale executable"
        reports.append({"scene":"-".join(key),"phases":compare_scene(index[key],native)})
        for phase in native["phases"]:
            image=ROOT/phase["frame"];dest=folder/image.name
            if freeze:shutil.copyfile(image,dest)
            pictures[dest.relative_to(ROOT).as_posix()]=sha(image)
    if complete:assert seen==set(index),"incomplete native matrix"
    recovered={}
    for kind in ("lifecycle","projection"):
        reference=load(ROOT/("tests/fixtures/slider-recovery-"+kind+"-browser.json"))
        recovered[kind]={"scenes":len(reference["reports"]),
            "states":sum(len(r["phases"]) for r in reference["reports"]),
            "reference_only_recoveries":reference["interventions"]}
        for report in reference["reports"]:
            for phase in report["phases"]:
                if phase["frame"] is None:continue
                image=ROOT/phase["frame"];dest=folder/image.name
                if freeze:shutil.copyfile(image,dest)
                pictures[dest.relative_to(ROOT).as_posix()]=sha(image)
    files=[p.relative_to(ROOT).as_posix() for base in ("src","assets") for p in (ROOT/base).rglob("*") if p.is_file()]
    files+=["Cargo.toml","Cargo.lock","examples/slider_visibility.rs","tests/slider_visibility.rs",
     "tests/fixtures/slider-visibility-browser.json","reference/slider-visibility.html","reference/slider-visibility.tsx",
     "reference/capture-slider-visibility.mjs","tools/run_slider_visibility.py","tools/compare_slider_visibility.py",
     "tools/test_compare_slider_visibility.py","tools/native_capture.py",
     "reference/slider-recovery.html","reference/slider-recovery.tsx","reference/capture-slider-recovery.mjs",
     "tests/fixtures/slider-recovery-lifecycle-browser.json","tests/fixtures/slider-recovery-projection-browser.json",
     "tests/fixtures/slider-lifecycle-browser.json","tests/fixtures/slider-projection-browser.json",
     "tests/fixtures/slider-lifecycle-cases.json","tests/fixtures/slider-projection-cases.json"]
    result={"full_component_parity":False,"scope":"Intentional correction of confirmed pinned upstream initial-nonmeasurable edge-thumb lifecycle defect. Not a claim of bug-for-bug screenshot equivalence. Existing finite cached geometry remains source-compatible.",
     "native_scenes":len(seen),"native_states":sum(len(r["phases"]) for r in reports),"browser":source["browser"],
     "native_executable_sha256":binary,"reference_sha256":sha(SOURCE),"full_matrix_complete":seen==set(index),
     "measured_recovery_reference":recovered,
     "scenes":reports,"sources":{p:sha(ROOT/p) for p in sorted(set(files))},"screenshots":pictures}
    if freeze:(folder/"evidence.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8",newline="\n")
    if output:Path(output).write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8",newline="\n")
    print(f'{len(seen)} actual windows / {result["native_states"]} states: zero-value handles recovered; deliberate upstream bug correction recorded')
if __name__=="__main__":
    parser=argparse.ArgumentParser();parser.add_argument("captures",nargs="*");parser.add_argument("--exe",type=Path)
    parser.add_argument("--complete",action="store_true");parser.add_argument("--freeze",action="store_true");parser.add_argument("--output")
    args=parser.parse_args();main(args.captures,args.exe,args.complete,args.freeze,args.output)
