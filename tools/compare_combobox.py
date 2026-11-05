"""Compare actual native Combobox scenes with the pinned official browser records."""
import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT=Path(__file__).resolve().parents[1]

def compare(paths):
    raw=(ROOT/"tests/fixtures/combobox-browser.json").read_bytes()
    source=json.loads(raw)
    for path,digest in source["sources"].items():
        if hashlib.sha256((ROOT/path).read_bytes()).hexdigest()!=digest:
            raise ValueError(f"Stale browser source: {path}")
    reference={(r["style"],r["mode"],r["name"]):r for r in source["reports"]}
    failures=[];maximum=0.;states=0;boxes=0;seen=set()
    def check(a,b,where):
        if a!=b:failures.append(f"{where}: expected {a!r}, got {b!r}")
    def box(a,b,where):
        nonlocal maximum,boxes
        if a is None or b is None:
            check(a,b,where);return
        boxes+=1
        error=max(abs(a[k]-b[k]) for k in ["x","y","width","height"])
        maximum=max(maximum,error)
        if error>0.03:failures.append(f"{where}: geometry difference {error:.6f}; expected {a}, got {b}")
    for path in paths:
        native=json.loads(Path(path).read_text(encoding="utf-8"));key=tuple(native[k] for k in ["style","mode","name"])
        if key in seen:raise ValueError(f"Repeated native scene: {key}")
        seen.add(key);ref=reference[key]
        check(hashlib.sha256(raw).hexdigest(),native["reference_sha256"],f"{key}/source hash")
        check(len(ref["phases"]),len(native["phases"]),f"{key}/phase count")
        for expected,actual in zip(ref["phases"],native["phases"]):
            states+=1;label=f"{key}/{states}/{expected['op']}";check(expected["op"],actual["op"],label)
            a,b=expected["state"],actual["state"]
            for field in ["value","input","disabled","readOnly"]:check(a[field],b[field],label+"/"+field)
            check(a["expanded"]=="true",b["open"],label+"/open")
            check(a["active"],b["semanticActive"],label+"/native active descendant")
            check(a["focused"],b["focused"],label+"/actual focus owner")
            events=[[e[0],e[1],re.sub(r"(?<!^)(?=[A-Z])","-",e[2]).lower()] for e in b["events"]]
            check(a["events"],events,label+"/event order")
            nodes={n["id"]:n for n in b["nodes"] if n["id"] is not None and n["visible"]}
            popup=nodes.get("content");box(a["popup"],None if popup is None else popup["box"],label+"/popup")
            options={n["id"]:n for n in b["nodes"] if n["role"]=="ListBoxOption" and n["visible"]}
            check([v["name"] for v in a["options"]],list(options),label+"/visible options")
            for option in a["options"]:
                n=options.get(option["name"])
                if n is None:continue
                box(option["box"],n["box"],label+"/"+option["name"])
                check(option["selected"]=="true",n["selected"],label+"/selected")
                check(option["disabled"]=="true",n["disabled"],label+"/disabled")
            check(a["empty"],nodes.get("empty",{}).get("box",{}).get("height",0),label+"/empty height")
        check("input",native["pointer"]["focused"],f"{key}/pointer retained input focus")
        check("Blueberry",native["pointer"]["value"],f"{key}/pointer choice")
    missing=sorted(set(reference)-seen)
    return {"scenes":len(seen),"states":states,"boxes":boxes,"max_geometry_error":maximum,"failures":failures,"uncovered_scenes":missing,"full_component_parity":False,"scope":"single/selected final states, real virtual focus and value/query/open events; no multi-chip or timing claim"}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output",type=Path)
    parser.add_argument("paths",nargs="+")
    args=parser.parse_args();result=compare(args.paths)
    if args.output:args.output.write_text(json.dumps(result,indent=2,ensure_ascii=False)+"\n",encoding="utf-8")
    print(json.dumps(result,ensure_ascii=False,indent=2))
    if result["failures"]:raise SystemExit(1)

if __name__=="__main__":main()
