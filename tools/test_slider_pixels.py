"""Synthetic frames test evidence validation; they are never native component evidence."""
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from PIL import Image
import compare_slider_press_pixels as checker

ROOT = Path(__file__).resolve().parents[1]


class PixelEvidence(unittest.TestCase):
    def setUp(self):
        artifacts = ROOT / "artifacts"
        artifacts.mkdir(exist_ok=True)
        temp = tempfile.TemporaryDirectory(prefix="pixel-check-", dir=artifacts)
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.assertEqual(self.root.parent, artifacts.resolve())
        (self.root / "pinned.txt").write_bytes(b"checker test fixture")
        for frame in ["source.png", "native.png"]:
            Image.new("RGB", (600, 400), (255, 255, 255)).save(self.root / frame)
        self.reference = self.root / "source.json"
        self.source = {"sources": {"pinned.txt": hashlib.sha256((self.root / "pinned.txt").read_bytes()).hexdigest()},
            "reports": [{"style": "nova", "mode": "light", "name": "sample", "phases": [{"op": "initial", "frame": "source.png",
                "state": {"thumbs": [{"box": {"x": 100, "y": 44, "width": 12, "height": 12}}]}}]}]}
        self.reference.write_text(json.dumps(self.source), encoding="utf-8")
        self.native = {"style": "nova", "mode": "light", "name": "sample", "capture_completed": True,
            "reference_sha256": hashlib.sha256(self.reference.read_bytes()).hexdigest(),
            "phases": [{"op": "initial", "frame": "native.png"}]}
        self.packet = self.root / "native.json"
        self.save_native()
        for name, value in [("ROOT", self.root), ("SOURCE", self.reference)]:
            patcher = patch.object(checker, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)

    def save_native(self):
        self.packet.write_text(json.dumps(self.native), encoding="utf-8")

    def test_actual_pixels_allow_two_levels_but_reject_three(self):
        for channel, differences in [(253, 0), (252, 1)]:
            with self.subTest(channel=channel):
                with Image.open(self.root / "native.png") as image:
                    image.putpixel((106, 42), (channel, 255, 255))
                    image.save(self.root / "native.png")
                report = checker.compare([self.packet], complete=True)
                self.assertEqual(report["samples"], 3)
                self.assertEqual(report["difference_count"], differences)
                self.assertTrue(report["full_matrix_complete"])

    def test_duplicate_stale_and_reused_source_frames_are_rejected(self):
        with self.assertRaises(ValueError):
            checker.compare([self.packet, self.packet])
        self.native["reference_sha256"] = "stale"
        self.save_native()
        with self.assertRaises(ValueError):
            checker.compare([self.packet])
        self.native["reference_sha256"] = hashlib.sha256(self.reference.read_bytes()).hexdigest()
        self.native["phases"][0]["frame"] = "source.png"
        self.save_native()
        with self.assertRaisesRegex(ValueError, "independent"):
            checker.compare([self.packet])

    def test_incomplete_matrix_and_wrong_frame_extent_cannot_pass(self):
        with self.assertRaisesRegex(ValueError, "incomplete"):
            checker.compare([], complete=True)
        Image.new("RGB", (599, 400)).save(self.root / "native.png")
        with self.assertRaisesRegex(ValueError, "600x400"):
            checker.compare([self.packet])

    def test_changed_official_source_bytes_are_rejected(self):
        (self.root / "pinned.txt").write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "official source changed"):
            checker.compare([self.packet])


if __name__ == "__main__":
    unittest.main()
