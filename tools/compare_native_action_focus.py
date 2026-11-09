"""Compare actual default-action ownership, geometry and outline paint with the official capture."""
import argparse
import hashlib
import json
from pathlib import Path
from png_pixels import read_png

ROOT=Path(__file__).resolve().parents[1]
ARTIFACTS=ROOT/"artifacts"

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def compare():
    source=json.loads((ROOT/"tests/fixtures/native-action-focus.json").read_text(encoding="utf-8"))
    profiles=[]
    for case in source:
        identity=f"{case['style']}-{case['mode']}"
        report=ARTIFACTS/f"native-action-focus-{identity}.json"
        actual=json.loads(report.read_text(encoding="utf-8"))
        assert (actual["style"],actual["mode"])==(case["style"],case["mode"])
        assert len(actual["states"])==len(case["states"])==9
        states=[]
        for a,e in zip(actual["states"],case["states"]):
            assert a["phase"]==e["phase"]
            assert a["focused"]==e["focused"]
            delta=max(abs(a["box"][d]-e["box"][d]) for d in ("x","y","width","height"))
            assert delta<0.04,(identity,a["phase"],"bounds",delta)
            phase=a["phase"]
            browser=ARTIFACTS/f"browser-action-focus-{identity}-{phase}.png"
            native=ARTIFACTS/f"native-action-focus-{identity}-{phase}.png"
            size,p=read_png(native)
            other,q=read_png(browser)
            assert size==other==(760,580)
            probes=[(x,215) for x in (138,139,140,141,358,359,360,361)]
            probes += [(185,y) for y in (178,179,180,181,248,249,250,251)]
            errors=[max(abs(v-w) for v,w in zip(p(x,y),q(x,y))) for x,y in probes]
            assert max(errors)<=2,(identity,phase,"solid outline samples",max(errors))
            corners=[]
            for left in (136,330):
                for top in (176,220):
                    values=[abs(v-w) for x in range(left,left+34) for y in range(top,top+34)
                            for v,w in zip(p(x,y),q(x,y))]
                    mean=sum(values)/len(values)
                    assert mean<2,(identity,phase,"corner raster mean",left,top,mean)
                    corners.append(mean)
            states.append({"phase":phase,"focus_visible_source":e["focusVisible"],
                "box_max_delta":delta,"solid_samples":len(probes),"solid_max_channel_delta":max(errors),
                "corner_mean_channel_delta":corners,
                "browser_sha256":digest(browser),"native_sha256":digest(native)})
        profiles.append({"style":case["style"],"mode":case["mode"],"states":states,
                         "native_report_sha256":digest(report)})
    return {"scope":"4 actual native windows / 36 states; focus ownership, boxes, solid outline and corner paint; no whole-page glyph-raster equality claim",
            "profiles":profiles,"states":sum(len(c["states"]) for c in profiles)}
if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--output",type=Path,default=ARTIFACTS/"native-action-focus-comparison.json")
    args=parser.parse_args()
    result=compare()
    args.output.write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    print(json.dumps({"states":result["states"],"solid_samples":result["states"]*16}))
