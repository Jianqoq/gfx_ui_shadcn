"""Evidence-tool regressions; synthetic packets are never native component proof."""
import contextlib
import copy
import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from PIL import Image
import compare_progress_overlap as checker


class OverlapEvidence(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory(prefix="progress-overlap-check-")
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.art = self.root / "artifacts"
        self.art.mkdir()
        (self.root / "tests/fixtures").mkdir(parents=True)
        source = checker.ROOT / "tests/fixtures/progress-overlap-browser.json"
        self.oracle = json.loads(source.read_text(encoding="utf-8"))
        (self.root / "source.txt").write_text("pinned source", encoding="utf-8")
        self.oracle["sources"] = {"source.txt": hashlib.sha256((self.root / "source.txt").read_bytes()).hexdigest()}
        (self.root / "tests/fixtures/progress-overlap-browser.json").write_text(json.dumps(self.oracle), encoding="utf-8")
        self.profiles = []
        for profile in self.oracle["profiles"]:
            name = profile["style"] + "-" + profile["mode"]
            native = {"profile": name, "phases": []}
            for frame in profile["frames"]:
                phase = frame["phase"]
                hits = copy.deepcopy(frame["hits"])
                for hit in hits:
                    hit["pixel"] = [37, 99, 235]
                native["phases"].append({"phase": phase, "hits": hits})
                for prefix in ("native", "browser"):
                    Image.new("RGB", (360, 80), (37, 99, 235)).save(self.art / f"{prefix}-progress-overlap-{name}-{phase}.png")
            path = self.art / f"native-progress-overlap-{name}.json"
            path.write_text(json.dumps(native), encoding="utf-8")
            self.profiles.append(path)

    def compare(self):
        with patch.object(checker, "ROOT", self.root), patch.object(checker, "ART", self.art), contextlib.redirect_stdout(io.StringIO()):
            checker.compare()

    def test_complete_matching_packets_are_accepted(self):
        self.compare()
        report = json.loads((self.art / "progress-overlap-comparison.json").read_text(encoding="utf-8"))
        self.assertEqual(report["pointer_targets"], 32)
        self.assertEqual(report["full_frame_different_pixels"], 0)

    def test_paint_difference_outside_pointer_samples_is_rejected(self):
        path = next(self.art.glob("native-progress-overlap-*.png"))
        with Image.open(path) as original:
            changed = original.convert("RGB")
        changed.putpixel((359, 79), (255, 0, 0))
        changed.save(path)
        with self.assertRaises(AssertionError):
            self.compare()

    def test_missing_phase_and_wrong_pointer_target_are_rejected(self):
        path = self.profiles[0]
        original = json.loads(path.read_text(encoding="utf-8"))
        for missing in (True, False):
            packet = copy.deepcopy(original)
            if missing:
                packet["phases"].pop()
            else:
                packet["phases"][0]["hits"][0]["slot"] = "wrong-target"
            path.write_text(json.dumps(packet), encoding="utf-8")
            with self.assertRaises((AssertionError, ValueError)):
                self.compare()

    def test_changed_reference_source_is_rejected(self):
        (self.root / "source.txt").write_text("changed source", encoding="utf-8")
        with self.assertRaises(AssertionError):
            self.compare()


if __name__ == "__main__":
    unittest.main()
