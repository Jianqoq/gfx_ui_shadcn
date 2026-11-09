
"""Synthetic checker packets are never substituted for actual native evidence."""
import copy
import unittest
import subprocess
import sys
from run_slider_platform import capture_shell
from compare_slider_platform import ROOT, SOURCE, compare_initial, load


class PlatformCheckerTests(unittest.TestCase):
    def fixture(self):
        source = {"style": "nova", "mode": "light", "name": "source", "phases": [{
            "op": "initial", "state": {"labels": {"a": "Risk", "b": "Details"}},
            "browser_ax": [{"role": "group", "name": "Risk", "description": "Details", "ignored": False},
                           {"role": "slider", "name": "Risk", "description": "", "ignored": False}]}]}
        native = {"style": "nova", "mode": "light", "case": "source", "native_executable_sha256": "exe",
                  "nodes": [{"id": "slider", "role": "ControlType.Group", "name": "Risk", "help": "", "full_description": "Details"},
                            {"id": "", "role": "ControlType.Slider", "name": "Risk", "help": "", "full_description": ""}]}
        return source, native

    def test_exact_initial_platform_properties_pass(self):
        source, native = self.fixture()
        result = compare_initial(source, native, "exe", {"labels": ["a"], "descriptions": ["b"]})
        self.assertTrue(all(o["known_difference"] is None for o in result["observations"]))

    def test_rejects_weaker_root_label_missing_description_and_leaked_thumb_description(self):
        source, native = self.fixture()
        for index, field, value in [(0, "name", "Fallback"), (0, "full_description", ""), (1, "full_description", "Details"), (0, "help", "Wrong placeholder")]:
            changed = copy.deepcopy(native)
            changed["nodes"][index][field] = value
            with self.assertRaises(AssertionError):
                compare_initial(source, changed, "exe", {})

    def test_rejects_missing_duplicate_root_and_slider_count(self):
        source, native = self.fixture()
        for nodes in [native["nodes"][1:], native["nodes"] + [native["nodes"][0]], native["nodes"][:1]]:
            changed = {**native, "nodes": nodes}
            with self.assertRaises(AssertionError):
                compare_initial(source, changed, "exe", {})

    def test_rejects_mixed_binary_and_wrong_scene(self):
        source, native = self.fixture()
        for changed in [{**native, "case": "other"}, {**native, "native_executable_sha256": "old"}]:
            with self.assertRaises(AssertionError):
                compare_initial(source, changed, "exe", {})

    def test_duplicate_idref_difference_is_explicit_and_keeps_official_text(self):
        source, native = self.fixture()
        source["phases"][0]["browser_ax"][0]["name"] = "Risk Risk"
        source["phases"][0]["browser_ax"][1]["name"] = "Risk Risk"
        result = compare_initial(source, native, "exe", {"labels": ["a", "a"]})
        differences = [o for o in result["observations"] if o["known_difference"]]
        self.assertEqual(len(differences), 2)
        self.assertTrue(all(o["official_browser"] == "Risk Risk" for o in differences))
        native["nodes"][0]["name"] = "Wrong"
        with self.assertRaises(AssertionError):
            compare_initial(source, native, "exe", {"labels": ["a", "a"]})

    def test_rejects_archived_fallback_capture_without_full_description_coverage(self):
        source = next(s for s in load(SOURCE)["reports"] if
                      (s["style"], s["mode"], s["name"]) == ("nova", "light", "label-and-reference"))
        native = load(ROOT / "docs/screenshots/slider-accessibility/receipts/windows-uia.json")
        with self.assertRaises(AssertionError):
            compare_initial(source, native, native["native_executable_sha256"],
                            {"labels": ["label-b"], "descriptions": ["desc-b"]})


    @unittest.skipUnless(sys.platform == "win32", "Windows UIA capture is Windows-only")
    def test_capture_shell_can_load_the_hash_cmdlet_in_the_actual_desktop_environment(self):
        result = subprocess.run([capture_shell(), "-NoProfile", "-NonInteractive", "-Command",
                                 "Get-Command Get-FileHash -ErrorAction Stop | Out-Null"],
                                capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)


    def test_full_description_cannot_be_substituted_by_placeholder_help(self):
        source, native = self.fixture()
        native["nodes"][0]["full_description"] = "Wrong description"
        native["nodes"][1]["full_description"] = ""
        native["nodes"][0]["help"] = "Details"
        # HelpText happens to match the browser description; that is not its UIA mapping.
        with self.assertRaises(AssertionError):
            compare_initial(source, native, "exe", {})
