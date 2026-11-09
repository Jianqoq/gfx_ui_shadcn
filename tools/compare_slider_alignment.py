"""Actual Slider alignment evidence: source integrity, real actions, geometry, focus and form values."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import shutil

ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"tests/fixtures/slider-alignment-browser.json"
def load(path):return json.loads(path.read_text(encoding="utf-8"))
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def number(value,label):
    assert type(value) in (int,float) and math.isfinite(value),(label,value)
def fixed_point_y(actual,wanted,source):
    """Classify only an independently proven positive vertical percentage composition.
    Blink LayoutUnit uses 1/64px, and truncates the bottom and height separately.
    https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/platform/geometry/layout_unit.h
    """
    css=source.get("range_css",{})
    if not css.get("vertical") or not css.get("start") or not css.get("size"):return None
    try:
        start=float(css["start"].removesuffix("%"))
        size=float(css["size"].removesuffix("%"))
    except ValueError:return None
    if not all(math.isfinite(n) and n>=0 for n in [start,size]):return None
    track=source["track"];bottom=track["height"]*start/100;extent=track["height"]*size/100
    truncated_bottom=math.floor(bottom*64)/64;truncated_extent=math.floor(extent*64)/64
    ideal_y=track["y"]+track["height"]-bottom-extent
    source_y=track["y"]+track["height"]-truncated_bottom-truncated_extent
    if abs(actual["y"]-ideal_y)>0.0001 or abs(wanted["y"]-source_y)>0.0001:return None
    if abs(wanted["height"]-truncated_extent)>0.0001:return None
    return {"kind":"separate_positive_bottom_and_height_truncation_to_1_64px",
        "source_css_start":css["start"],"source_css_size":css["size"],
        "ideal_bottom_px":bottom,"ideal_height_px":extent,"browser_bottom_px":truncated_bottom,
        "browser_height_px":truncated_extent,"ideal_y_px":ideal_y,"browser_y_px":wanted["y"],"native_y_px":actual["y"]}
def box(actual,wanted,label,source=None,classified=None):
    errors=[]
    for key in ["x","y","width","height"]:
        number(actual[key],label+"/"+key);number(wanted[key],label+"/"+key)
        delta=abs(actual[key]-wanted[key]);errors.append(delta)
        if delta>0.025:
            proof=fixed_point_y(actual,wanted,source) if key=="y" and source is not None else None
            assert proof is not None,(label,key,actual,wanted,delta)
            assert delta<=2/64+0.0001,(label,"outside the proven fixed-point bound",delta)
            classified.append(proof)
    return max(errors)
def compare_scene(source,native):
    assert [p["op"] for p in native["phases"]]==[p["op"] for p in source["phases"]],"missing/reordered states"
    result=[];known={};previous_count=0
    for a,b in zip(native["phases"],source["phases"],strict=True):
        label="/".join(str(source[k]) for k in ["style","mode","name"])+"/"+a["op"]
        own,wanted=a["state"],b["state"]
        for key in ["value","alignment","entries","events"]:
            assert own[key]==wanted[key],(label,key,own[key],wanted[key])
        classified=[]
        largest=max(box(own[p],wanted[p],label+"/"+p,source=wanted if p=="range" else None,classified=classified) for p in ["root","control","track","range"])
        expected=[n for n in wanted["thumbs"] if n["visibility"]!="hidden"]
        assert len(own["thumbs"])==len(expected),(label,"visible thumb count",len(own["thumbs"]),len(expected))
        assert len({t["id"] for t in own["thumbs"]})==len(own["thumbs"]),(label,"duplicate physical input identity")
        count=len(wanted["thumbs"])
        known={index:identity for index,identity in known.items() if index<min(previous_count,count)}
        ordinals=[i for i,n in enumerate(wanted["thumbs"]) if n["visibility"]!="hidden"]
        for index,n in zip(ordinals,own["thumbs"],strict=True):
            if index in known:assert n["id"]==known[index],(label,"alignment remounted an input",index)
            known[index]=n["id"]
        previous_count=count
        for n,s in zip(own["thumbs"],expected,strict=True):
            number(n["now"],label+"/value")
            for key in ["now","text","focused","disabled"]:
                assert n[key]==s[key],(label,key,n[key],s[key])
            largest=max(largest,box(n["box"],s["box"],label+"/thumb"))
        result.append({"op":a["op"],"state":own,"maximum_geometry_delta_px":largest,"browser_fixed_point_differences":classified})
    return result
def pixel_visibility(source,native):
    """At an empty centered track the official indicator is a solid fill, not hidden."""
    from PIL import Image
    if source["name"]!="center-empty":return []
    probes=[]
    for a,b in zip(native["phases"],source["phases"],strict=True):
        if b["state"]["thumbs"]:continue
        s=b["state"]["track"];point=(int(s["x"]+s["width"]*0.5),int(s["y"]+s["height"]*0.5))
        with Image.open(ROOT/a["frame"]) as n,Image.open(ROOT/b["frame"]) as r:
            own=n.convert("RGB").getpixel(point);expected=r.convert("RGB").getpixel(point)
        assert own==expected,(source["style"],source["mode"],a["op"],point,own,expected)
        probes.append({"op":a["op"],"point":point,"rgb":own})
    return probes
def main(paths,exe,complete,freeze,output):
    source=load(SOURCE)
    for p,digest in source["sources"].items():assert sha(ROOT/p)==digest,("official source changed",p)
    index={(s["style"],s["mode"],s["name"]):s for s in source["reports"]}
    if not paths:paths=[ROOT/("artifacts/native-slider-alignment-"+"-".join(k)+".json") for k in index]
    seen=set();reports=[];pictures={}
    folder=ROOT/"docs/screenshots/slider-alignment"
    if freeze:folder.mkdir(parents=True,exist_ok=True)
    executable=sha(exe) if exe else None
    for p in paths:
        native=load(Path(p));key=tuple(native[k] for k in ["style","mode","name"])
        assert key in index and key not in seen,("unknown/duplicate scene",key)
        seen.add(key);assert native["capture_completed"],key
        assert native["reference_sha256"]==sha(SOURCE),(key,"stale source")
        if executable is None:executable=native["native_executable_sha256"]
        assert native["native_executable_sha256"]==executable,(key,"mixed/stale native binary")
        actual=index[key];phases=compare_scene(actual,native);probes=pixel_visibility(actual,native)
        reports.append({"scene":"-".join(key),"phases":phases,"solid_visibility_probes":probes})
        for own,reference in zip(native["phases"],actual["phases"],strict=True):
            for phase in [own,reference]:
                image=ROOT/phase["frame"];dest=folder/image.name
                if freeze:shutil.copyfile(image,dest)
                pictures[dest.relative_to(ROOT).as_posix()]=sha(image)
    if complete:assert seen==set(index),("matrix incomplete",set(index)-seen)
    paths=[p.relative_to(ROOT).as_posix() for base in ["src","assets"] for p in (ROOT/base).rglob("*") if p.is_file()]
    paths+=["Cargo.toml","Cargo.lock","upstream/manifest.json","examples/slider_alignment.rs","examples/slider_alignment/capture.rs",
        "tests/slider_alignment.rs","tests/support/slider_alignment.rs","tests/fixtures/slider-alignment-cases.json",
        "tests/fixtures/slider-alignment-browser.json","tools/run_slider_alignment.py","tools/compare_slider_alignment.py",
        "tools/test_compare_slider_alignment.py","tools/native_capture.py"]
    result={"browser":source["browser"],"full_component_parity":False,
        "scope":"All authored Center/Edge/EdgeClientOnly geometry, live observer lifetimes, physical mouse/keyboard actions, exact value callbacks, native focus, successful entries and selected actual solid indicator paint. Native client-only rendering has no server hydration phase. Four independently proven positive vertical bottom/height 1/64px truncation differences remain explicitly recorded; no general tolerance relaxation. Full Slider raster/Motion/Field/ARIA fidelity remains open.",
        "native_scenes":len(seen),"native_states":sum(len(r["phases"]) for r in reports),
        "classified_fixed_point_differences":sum(len(p["browser_fixed_point_differences"]) for r in reports for p in r["phases"]),

        "source_scenes":len(index),"full_matrix_complete":seen==set(index),
        "native_executable_sha256":executable,"reference_sha256":sha(SOURCE),"scenes":reports,"screenshots":pictures,
        "sources":{p:sha(ROOT/p) for p in sorted(set(paths))}}
    if freeze:(folder/"evidence.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8",newline="\n")
    if output:Path(output).write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8",newline="\n")
    print(f'{result["native_scenes"]} actual native scenes / {result["native_states"]} states; max geometry '
          f'{max(p["maximum_geometry_delta_px"] for r in reports for p in r["phases"]):.6f}px')
if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("captures",nargs="*");parser.add_argument("--exe",type=Path)
    parser.add_argument("--complete",action="store_true");parser.add_argument("--freeze",action="store_true");parser.add_argument("--output")
    args=parser.parse_args();main(args.captures,args.exe,args.complete,args.freeze,args.output)
