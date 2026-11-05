"""Capture the eight currently implemented single/selected native Combobox scenes."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
from native_capture import binary_hash,ROOT,ARTIFACTS

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--exe",required=True,type=Path)
args=parser.parse_args();exe=args.exe.resolve(strict=True);digest=binary_hash(exe)
source=json.loads((ROOT/"tests/fixtures/combobox-browser.json").read_text(encoding="utf-8"))
scenes=[r for r in source["reports"] if r["name"] in {"single","selected"}]
if len(scenes)!=8:raise ValueError("Source single/selected matrix changed")
reports=[]
for scene in scenes:
    identity="-".join(scene[k] for k in ["style","mode","name"])
    report=ARTIFACTS/f"native-combobox-{identity}.json"
    report.unlink(missing_ok=True)
    env=os.environ.copy();env.update(SHADCN_CAPTURE="1",SHADCN_STYLE=scene["style"],SHADCN_MODE=scene["mode"],SHADCN_COMBOBOX_CASE=scene["name"])
    with (ARTIFACTS/f"native-combobox-{identity}.log").open("w",encoding="utf-8") as log:
        subprocess.run([str(exe)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=45)
    reports.append(str(report));print(f"{len(reports)}/8 native Combobox scenes captured",flush=True)
if binary_hash(exe)!=digest:raise ValueError("Native binary changed during capture")
output=ARTIFACTS/"native-combobox-comparison.json"
subprocess.run([sys.executable,str(ROOT/"tools/compare_combobox.py"),"--output",str(output),*reports],cwd=ROOT,check=True)
result=json.loads(output.read_text(encoding="utf-8"));result["native_binary_sha256"]=digest
output.write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
