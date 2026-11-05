"""Real failed renders keep the native Ghost Message text-edge regression red-capable."""
import json
from pathlib import Path
import unittest
from message_text_pixels import compare_text
ROOT = Path(__file__).resolve().parents[1]
class MessageTextTests(unittest.TestCase):
    def test_real_unfitted_frames_are_rejected_for_soft_edges(self):
        source = json.loads((ROOT / "tests/fixtures/message-browser.json").read_text(encoding="utf-8"))
        for mode in ["light", "dark"]:
            report = next(r for r in source["reports"] if r["style"] == "nova" and r["mode"] == mode)
            phase = next(p for p in report["phases"] if p["name"] == "end-ghost")
            measurement, failures = compare_text(ROOT, f"tests/fixtures/message-unfitted-{mode}.png",
                f"docs/screenshots/browser-message-nova-{mode}-end-ghost.png", phase["snapshot"]["boxes"])
            self.assertLess(measurement["relative_purity"], .95)
            self.assertTrue(any(f["kind"] == "text_edge_purity" for f in failures))
            self.assertFalse(any(f["kind"] == "text_coverage_mass" for f in failures))
if __name__ == "__main__": unittest.main()
