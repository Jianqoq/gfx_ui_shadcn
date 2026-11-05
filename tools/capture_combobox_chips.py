"""Run the real native selected-chip interaction matrix from one exact executable."""
import argparse,json,os,subprocess,sys
from pathlib import Path
from native_capture import binary_hash,ROOT,ARTIFACTS
parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--exe',required=True,type=Path);parser.add_argument('--one',action='store_true');args=parser.parse_args();exe=args.exe.resolve(strict=True);digest=binary_hash(exe);reports=[]
cases=[(s,m,d)for s in ['nova','vega']for m in ['light','dark']for d in ['ltr','rtl']]
for style,mode,direction in cases[:1]if args.one else cases:
    report=ARTIFACTS/f'native-combobox-chips-{style}-{mode}-{direction}.json';report.unlink(missing_ok=True)
    env=os.environ.copy();env.update(SHADCN_CAPTURE='1',SHADCN_STYLE=style,SHADCN_MODE=mode,SHADCN_DIRECTION=direction)
    with (ARTIFACTS/f'native-combobox-chips-{style}-{mode}-{direction}.log').open('w',encoding='utf-8')as log:
        subprocess.run([str(exe)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
    reports.append(str(report));print(f'{len(reports)} native chip scene(s) captured',flush=True)
if binary_hash(exe)!=digest:raise ValueError('Native binary changed during capture')
output=ARTIFACTS/'native-combobox-chips-comparison.json'
result=subprocess.run([sys.executable,str(ROOT/'tools/compare_combobox_chips.py'),'--output',str(output),*reports],cwd=ROOT)
r=json.loads(output.read_text(encoding='utf-8'));r['native_binary_sha256']=digest;output.write_text(json.dumps(r,indent=2)+'\n',encoding='utf-8');raise SystemExit(result.returncode)
