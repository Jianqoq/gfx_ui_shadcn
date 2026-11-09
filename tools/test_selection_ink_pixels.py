import unittest
from PIL import Image
import json
from pathlib import Path
import tempfile
from unittest.mock import patch
from compare_selection_ink import BACKGROUND,extrema,outside_changes,compare

class SelectionInkPixelTests(unittest.TestCase):
    def test_changed_or_missing_source_inputs_are_rejected(self):
        import hashlib
        from compare_selection_ink import validate_sources
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder);source=root/"source.tsx"
            source.write_bytes(b"original")
            inputs={"source.tsx":hashlib.sha256(b"original").hexdigest()}
            validate_sources(root,inputs)
            source.write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError,"source.tsx"):validate_sources(root,inputs)
            source.unlink()
            with self.assertRaisesRegex(ValueError,"source.tsx"):validate_sources(root,inputs)
            with self.assertRaises(ValueError):validate_sources(root,{})

    def test_original_ink_cannot_masquerade_as_white_selected_ink(self):
        self.assertEqual(extrema([BACKGROUND,(23,23,23)],(255,255,255)),(23,105,202))
        self.assertEqual(extrema([BACKGROUND,(255,255,255)],(255,255,255)),(255,255,255))

    def test_selection_changes_must_remain_in_the_actual_range(self):
        before=Image.new("RGB",(20,16),BACKGROUND);after=before.copy()
        after.putpixel((7,7),(255,255,255))
        self.assertEqual(outside_changes(before,after,[(6,6,3,3)]),0)
        after.putpixel((16,7),(255,255,255))
        self.assertEqual(outside_changes(before,after,[(6,6,3,3)]),1)

    def test_empty_ranges_do_not_hide_global_recoloring(self):
        before=Image.new("RGB",(4,4),BACKGROUND);after=before.copy()
        after.putpixel((1,1),(255,255,255))
        self.assertEqual(outside_changes(before,after,[]),1)


    def test_unselected_white_background_cannot_prove_partial_white_ink(self):
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder);(root/"tests/fixtures").mkdir(parents=True)
            item={"id":"partial","box":{"x":0,"y":0,"width":20,"height":16},
                  "selection_rects":[[5,4,3,8]]}
            (root/"tests/fixtures/selection-ink-cases.json").write_text(json.dumps([
                {"id":"partial","ink":[23,23,23],"foreground":[255,255,255,255]}]))
            (root/"tests/fixtures/selection-ink-browser.json").write_text(json.dumps(
                {"profiles":[{"style":"nova","mode":"light","cases":[item]}]}))
            (root/"native-selection-ink-nova-light.json").write_text(json.dumps({"cases":[item]}))
            before=Image.new("RGB",(20,16),"white");before.putpixel((6,7),(23,23,23))
            for backend,ink in (("browser",(255,255,255)),("native",(23,23,23))):
                before.save(root/f"{backend}-selection-ink-nova-light-none.png")
                after=before.copy()
                for x in range(5,8):
                    for y in range(4,12):after.putpixel((x,y),BACKGROUND)
                after.putpixel((6,7),ink)
                if backend=="native":after.putpixel((7,5),(255,255,255))
                after.save(root/f"{backend}-selection-ink-nova-light-partial.png")
            with patch("compare_selection_ink.ROOT",root), patch("compare_selection_ink.validate_sources"):
                result=compare(root)
            self.assertTrue(any("native did not apply" in message for message in result["failures"]))


if __name__=="__main__":unittest.main()
