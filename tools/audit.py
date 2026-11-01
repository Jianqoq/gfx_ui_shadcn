"""Validate source integrity and report the full port's completion evidence."""
from pathlib import Path
import argparse, hashlib, json, subprocess

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--complete', action='store_true')
args = parser.parse_args()
manifest = json.loads((root/'upstream/manifest.json').read_text(encoding='utf-8'))
failures = []
if args.complete:
    result = subprocess.run(['node', str(root/'reference/check-exports.mjs')], cwd=root)
    if result.returncode:
        failures.append('the pinned public export surface has not been verified')
complete = []
for relative, expected in manifest.get('supporting_sources', {}).items():
    if hashlib.sha256((root/relative).read_bytes()).hexdigest() != expected:
        failures.append(relative + ': supporting source hash differs')
for entry in manifest['components']:
    path = root/entry['source']
    if hashlib.sha256(path.read_bytes()).hexdigest() != entry['sha256']:
        failures.append(entry['name'] + ': upstream source hash differs')
    if not entry['exports'] or len(set(entry['exports'])) != len(entry['exports']):
        failures.append(entry['name'] + ': missing or repeated public runtime exports')
    proven = (entry['status'] == 'verified' and entry['native_module']
              and (root/entry['native_module']).is_file()
              and entry['semantic_tests'] and entry['visual_captures']
              and all((root/capture).is_file() for capture in entry['visual_captures']))
    if proven:
        complete.append(entry['name'])
    elif args.complete:
        failures.append(entry['name'] + ': native parity has not been verified')
print(f"Upstream {manifest['commit']}: {len(manifest['components'])} components; {len(complete)} verified")
if failures:
    raise SystemExit('\n'.join(failures))
