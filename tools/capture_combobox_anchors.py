"""Capture real native explicit-anchor scenes from one exact executable."""
import argparse,json,os,subprocess,sys
from pathlib import Path
from native_capture import binary_hash,ROOT,ARTIFACTS
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--exe',required=True,type=Path);a=p.parse_args();exe=a.exe.resolve(strict=True);digest=binary_hash(exe);reports=[]
for style in ['nova','vega']:
    for mode in ['light','dark']:
        report=ARTIFACTS/f'native-combobox-anchor-{style}-{mode}.json';report.unlink(missing_ok=True)
        env=os.environ.copy();env.update(SHADCN_CAPTURE='1',SHADCN_STYLE=style,SHADCN_MODE=mode)
        with (ARTIFACTS/f'native-combobox-anchor-{style}-{mode}.log').open('w',encoding='utf-8') as log:
            subprocess.run([str(exe)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=45)
        reports.append(str(report));print(f'{len(reports)}/4 native anchor scenes captured',flush=True)
if binary_hash(exe)!=digest:raise ValueError('Native binary changed during capture')
output=ARTIFACTS/'native-combobox-anchor-comparison.json'
subprocess.run([sys.executable,str(ROOT/'tools/compare_combobox_anchors.py'),'--output',str(output),*reports],cwd=ROOT,check=True)
r=json.loads(output.read_text(encoding='utf-8'));r['native_binary_sha256']=digest;output.write_text(json.dumps(r,indent=2)+'\n',encoding='utf-8')
