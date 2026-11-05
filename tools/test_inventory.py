"""The published inventory must refer to real native modules and agree with its documentation."""
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]

class InventoryTests(unittest.TestCase):
    def test_started_components_reference_existing_native_rust_modules(self):
        entries = json.loads((ROOT / 'upstream/manifest.json').read_text(encoding='utf-8'))['components']
        missing = [e['native_module'] for e in entries if e['status'] != 'pending'
                   and (not e['native_module'] or not (ROOT / e['native_module']).is_file())]
        self.assertEqual(missing, [], 'Started components must declare their actual native module')

    def test_documented_inventory_matches_the_authoritative_manifest(self):
        entries = json.loads((ROOT / 'upstream/manifest.json').read_text(encoding='utf-8'))['components']
        document = (ROOT / 'docs/parity.md').read_text(encoding='utf-8')
        header = '| Component | Native status | Native module | Test references | Evidence files |'
        table = document.split(header, 1)[1].split('\n\n', 1)[0]
        actual = [line for line in table.splitlines() if line.startswith('| ') and not line.startswith('| ---')]
        expected = [f"| {e['name']} | {e['status']} | {e['native_module'] or ''} | {len(e['semantic_tests'])} | {len(e['visual_captures'])} |" for e in entries]
        self.assertEqual(actual, expected, 'Published component status and evidence counts must not be stale')

if __name__ == '__main__':
    unittest.main()
