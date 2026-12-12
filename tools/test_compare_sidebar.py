"""Regression checks for matching the native motion mode and visible Sidebar parts."""
import io
import json
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import compare_sidebar as checker


class SidebarComparison(unittest.TestCase):
    key = "nova-light-icon"

    def setUp(self):
        folder = self.enterContext(tempfile.TemporaryDirectory())
        self.enterContext(patch.object(checker, "ARTIFACTS", Path(folder)))

    def write(self, platform, parts, *, motion=False, recorded_key=None):
        key = self.key + ("-motion" if motion else "")
        state = {
            "phase": "mobile-capped" if "mobile" in parts else "expanded",
            "modal": "mobile" in parts,
            "values": {},
            "boxes": {part: dict.fromkeys(checker.COORDS, 1) for part in parts},
        }
        path = checker.ARTIFACTS / f"{platform}-sidebar-{key}.json"
        path.write_text(json.dumps({"key": recorded_key or key, "states": [state]}), encoding="utf-8")

    def compare(self, *flags):
        with patch("sys.argv", ["compare_sidebar.py", *flags, self.key]), redirect_stdout(io.StringIO()) as out:
            checker.main()
        return json.loads(out.getvalue())

    def test_motion_reads_the_animated_native_report_and_shared_browser_report(self):
        self.write("browser", ["toggle"])
        self.write("native", ["toggle"], motion=True)
        self.assertEqual(self.compare("--motion")["bounds"], 1)
        with self.assertRaises(FileNotFoundError):
            self.compare()
        self.write("native", ["toggle"], motion=True, recorded_key=self.key)
        with self.assertRaises(AssertionError):
            self.compare("--motion")

    def test_only_modal_background_parts_can_be_missing(self):
        self.write("browser", ["main", "toggle", "outside", "mobile", "header"])
        self.write("native", ["mobile", "header"])
        self.assertEqual(self.compare()["bounds"], 2)
        self.write("native", ["mobile"])
        with self.assertRaises(AssertionError):
            self.compare()
        self.write("browser", ["main", "toggle"])
        self.write("native", ["main"])
        with self.assertRaises(AssertionError):
            self.compare()


if __name__ == "__main__":
    unittest.main()
