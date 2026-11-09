"""Actual native Slider Root metadata acceptance; platform AccName is a separate gate."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import shutil

ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"tests/fixtures/slider-accessibility-browser.json"

def load(path):return json.loads(Path(path).read_text(encoding="utf-8"))
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def compare_value(actual,expected,path="state"):
    if type(expected) in (int,float):
        assert type(actual) in (int,float) and math.isfinite(actual),(path,actual)
        delta=abs(actual-expected)
        assert delta <= (0.025 if ".box." in path else 0),(path,actual,expected,delta)
        return delta if ".box." in path else 0
    if isinstance(expected,dict):
        assert isinstance(actual,dict) and set(actual)==set(expected),(path,"metadata keys")
        return max((compare_value(actual[k],v,path+"."+k) for k,v in expected.items()),default=0)
    if isinstance(expected,list):
        assert isinstance(actual,list) and len(actual)==len(expected),(path,"list length")
        return max((compare_value(a,b,path+f"[{i}]") for i,(a,b) in enumerate(zip(actual,expected,strict=True))),default=0)
    assert type(actual) is type(expected) and actual==expected,(path,actual,expected)
    return 0

def compare_scene(source,native):
    assert [p["op"] for p in native["phases"]]==[p["op"] for p in source["phases"]],"missing/reordered phases"
    previous=[];phases=[]
    for native_phase,source_phase in zip(native["phases"],source["phases"],strict=True):
        state=native_phase["state"]
        identities=[n["id"] for n in state["thumbs"]]
        assert len(set(identities))==len(identities),"duplicate input identity"
        assert identities[:min(len(identities),len(previous))]==previous[:min(len(identities),len(previous))],"metadata remounted retained inputs"
        previous=identities
        plain={**state,"thumbs":[{k:v for k,v in n.items() if k!="id"} for n in state["thumbs"]]}
        delta=compare_value(plain,source_phase["state"])
        phases.append({"op":native_phase["op"],"state":state,"maximum_geometry_delta_px":delta,
                       "official_browser_ax":source_phase["browser_ax"]})
    return phases

def main(paths,exe,complete,freeze,output):
    source=load(SOURCE)
    for path,digest in source["sources"].items():assert sha(ROOT/path)==digest,("official source changed",path)
    index={tuple(s[k] for k in ("style","mode","name")):s for s in source["reports"]}
    if not paths:paths=[ROOT/("artifacts/native-slider-accessibility-"+"-".join(key)+".json") for key in index]
    reports=[];seen=set();pictures={};binary=sha(exe) if exe else None
    folder=ROOT/"docs/screenshots/slider-accessibility"
    if freeze:folder.mkdir(parents=True,exist_ok=True)
    for path in paths:
        native=load(path);key=tuple(native[k] for k in ("style","mode","name"))
        assert key in index and key not in seen,("unknown/duplicate scene",key)
        seen.add(key);assert native["capture_completed"] and native["reference_sha256"]==sha(SOURCE),(key,"stale capture")
        if binary is None:binary=native["native_executable_sha256"]
        assert native["native_executable_sha256"]==binary,(key,"mixed/stale native binary")
        wanted=index[key];reports.append({"scene":"-".join(key),"phases":compare_scene(wanted,native)})
        for a,b in zip(native["phases"],wanted["phases"],strict=True):
            for phase in (a,b):
                image=ROOT/phase["frame"];dest=folder/image.name
                if freeze:shutil.copyfile(image,dest)
                pictures[dest.relative_to(ROOT).as_posix()]=sha(image)
    if complete:assert seen==set(index),("incomplete matrix",set(index)-seen)
    paths=[p.relative_to(ROOT).as_posix() for base in ("src","assets") for p in (ROOT/base).rglob("*") if p.is_file()]
    paths+=["Cargo.toml","Cargo.lock","upstream/manifest.json",
     "examples/slider_accessibility.rs","examples/slider_accessibility/capture.rs",
     "tests/slider_accessibility.rs","tests/support/slider_accessibility.rs","tests/fixtures/slider-accessibility-cases.json",
     "tests/fixtures/slider-accessibility-browser.json","tools/run_slider_accessibility.py","tools/compare_slider_accessibility.py",
     "tools/test_compare_slider_accessibility.py","tools/capture_slider_uia.ps1","tools/native_capture.py"]
    result={"full_component_parity":False,"native_platform_accname_verified":False,
     "scope":"Public Root explicit name and ordered unique native label/description relationships; Root-only describedby and label, shared labelledby, live target text, count changes, raw values, forms, callbacks, focus and stable input identities. Official computed browser AccName retained for diagnosis only. SDK relation targets are ordered unique; repeated source IDREFs can repeat browser spoken names, whose native platform equivalence is not claimed.",
     "browser":source["browser"],"native_scenes":len(seen),"native_states":sum(len(r["phases"]) for r in reports),
     "source_scenes":len(index),"full_matrix_complete":seen==set(index),"native_executable_sha256":binary,"reference_sha256":sha(SOURCE),
     "scenes":reports,"sources":{p:sha(ROOT/p) for p in sorted(set(paths))},"screenshots":pictures}
    if freeze:(folder/"evidence.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8",newline="\n")
    if output:Path(output).write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8",newline="\n")
    print(f'{result["native_scenes"]} actual native windows / {result["native_states"]} states; max geometry '
          f'{max(p["maximum_geometry_delta_px"] for r in reports for p in r["phases"]):.6f}px; platform AccName gate remains open')
if __name__=="__main__":
    parser=argparse.ArgumentParser();parser.add_argument("captures",nargs="*");parser.add_argument("--exe",type=Path)
    parser.add_argument("--complete",action="store_true");parser.add_argument("--freeze",action="store_true");parser.add_argument("--output")
    args=parser.parse_args();main(args.captures,args.exe,args.complete,args.freeze,args.output)
