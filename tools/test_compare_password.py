"""Synthetic checker guards; these are never native port evidence."""
import copy
import unittest
from unittest.mock import patch
from pathlib import Path
from PIL import Image, ImageDraw
from compare_password import compare_scene, paint_report
def scene():
    box = {"x":32,"y":48,"width":320,"height":32}
    state = {"value":"A😀B","dom_value":"A😀B","hidden":True,"selection":[0,0,"forward"],
             "events":[],"entries":[["credential","A😀B"]],"focused":True,"disabled":False,
             "read_only":False,"copy_enabled":False,"cut_enabled":False,"box":box,"ax":[{"value":"••••"}]}
    source = {"name":"synthetic","style":"nova","mode":"light","arrows":[[1,1,"forward"]],
              "hits":[{"x":49,"y":64,"selection":[1,1,"forward"]}],
              "phases":[{"op":op,"state":copy.deepcopy(state)} for op in ("initial","concealed")]}
    native = copy.deepcopy(source)
    for row in native["phases"]:
        row["state"].update(id="stable",protected=True,value_settable=True,accessible_value="••••")
    native["extensions"]=[{"op":op,"state":{"id":"stable","protected":True}} for op in
                          ("preedit-after-reset","same-value-reset","undo-after-reset")]
    return source,native
class PasswordComparisonGuards(unittest.TestCase):
    def test_clipped_mask_paint_metrics_report_rather_than_hide_default_font_differences(self):
        native = Image.new("RGB",(600,240),"white")
        browser = native.copy()
        ImageDraw.Draw(native).rectangle((40,58,44,62),fill="black")
        pen = ImageDraw.Draw(browser)
        for x in (40,50):
            pen.rectangle((x,58,x+4,62),fill="black")
        source = {"name":"synthetic","style":"nova","mode":"light","picture":"browser.png",
                  "picture_sha256":"browser","phases":[{"state":{"box":{"x":32,"y":48,"width":320,"height":32}}}]}
        own = {"picture":"native.png"}
        def picture(path):
            return native if Path(path).name == "native.png" else browser
        with patch("compare_password.Image.open",side_effect=picture), patch("compare_password.sha",return_value="browser"):
            report = paint_report(source,own)
        self.assertFalse(report["same_visible_mask_count"])
        self.assertEqual(len(report["native_ink_columns"]),1)
        self.assertEqual(len(report["browser_ink_columns"]),2)

    def test_rejects_unmasked_accessibility_and_masked_form_values(self):
        for field,value in (("accessible_value","A😀B"),("entries",[["credential","••••"]])):
            source,native=scene()
            native["phases"][0]["state"][field]=value
            with self.assertRaises(AssertionError):compare_scene(source,native)
    def test_default_pointer_gap_is_reported_and_never_passes_the_strict_condition(self):
        source,native=scene()
        native["hits"][0]["selection"]=[0,0,"forward"]
        with self.assertRaises(AssertionError):compare_scene(source,native)
        report=compare_scene(source,native,strict_pointer=False)
        self.assertFalse(report["exact_pointer_parity"])
        self.assertEqual(len(report["pointer_mismatches"]),1)
    def test_rejects_remount_enabled_copy_and_nonfinite_geometry(self):
        for field,value in (("id","replaced"),("copy_enabled",True),("box",{"x":float("nan"),"y":48,"width":320,"height":32})):
            source,native=scene()
            native["phases"][1]["state"][field]=value
            with self.assertRaises(AssertionError):compare_scene(source,native)
    def test_requires_the_complete_state_and_native_extension_sequence(self):
        source,native=scene()
        self.assertTrue(compare_scene(source,native)["exact_pointer_parity"])
        native["extensions"].pop()
        with self.assertRaises(AssertionError):compare_scene(source,native)
if __name__=="__main__":unittest.main()
