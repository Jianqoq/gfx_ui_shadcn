"""Capture actual native Trigger cases from one exact executable."""
import argparse,json,os,subprocess,sys
from pathlib import Path
from native_capture import binary_hash,ROOT,ARTIFACTS
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--exe',required=True,type=Path);p.add_argument('--one',choices=['embedded','popup']);a=p.parse_args();exe=a.exe.resolve(strict=True);digest=binary_hash(exe);reports=[]
cases=[(s,m,k)for s in ['nova','vega']for m in ['light','dark']for k in ['embedded','popup']]
if a.one:cases=[('nova','light',a.one)]
for style,mode,kind in cases:
    report=ARTIFACTS/f'native-combobox-trigger-{style}-{mode}-{kind}.json';report.unlink(missing_ok=True)
    env=os.environ.copy();env.update(SHADCN_CAPTURE='1',SHADCN_STYLE=style,SHADCN_MODE=mode,SHADCN_TRIGGER_KIND=kind)
    with(ARTIFACTS/f'native-combobox-trigger-{style}-{mode}-{kind}.log').open('w',encoding='utf-8')as log:
        subprocess.run([str(exe)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
    reports.append(str(report));print(f'{len(reports)} native trigger scene(s) captured',flush=True)
if binary_hash(exe)!=digest:raise ValueError('Native executable changed during capture')
output=ARTIFACTS/'native-combobox-trigger-comparison.json'
result=subprocess.run([sys.executable,str(ROOT/'tools/compare_combobox_triggers.py'),'--output',str(output),*reports],cwd=ROOT)
r=json.loads(output.read_text(encoding='utf-8'));r['native_binary_sha256']=digest;output.write_text(json.dumps(r,indent=2)+'\n',encoding='utf-8');raise SystemExit(result.returncode)
