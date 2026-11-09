import copy
import unittest
from compare_card_portal import IDS, compare_state

class CardPortalEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.expected={"phase":"default","rows":{name:{"box":{"x":24,"y":24,"width":320,"height":40}} for name in IDS}}
        self.expected["rows"]["floating-footer"]["padding"]={"left":0}
        self.expected["rows"]["floating-title"]["fontSize"]=16
        self.expected["rows"]["inner-title"]["fontSize"]=16
        self.actual={"phase":"default", "rows":copy.deepcopy(self.expected["rows"]),
                     "metrics":{"footer_spacing":0,"title_font_size":16,"inner_title_font_size":16}}
    def test_exact_scope_comparison(self):
        self.assertEqual(max(compare_state(self.actual,self.expected).values()),0)
    def test_old_inherited_footer_spacing_is_rejected(self):
        self.actual["metrics"]["footer_spacing"]=16
        with self.assertRaises(AssertionError):
            compare_state(self.actual,self.expected)
    def test_cross_portal_small_title_selector_is_rejected(self):
        self.actual["metrics"]["inner_title_font_size"]=14
        with self.assertRaises(AssertionError):
            compare_state(self.actual,self.expected)
    def test_missing_part_and_wrong_geometry_are_rejected(self):
        moved=copy.deepcopy(self.actual)
        moved["rows"]["header"]["box"]["height"]+=1
        with self.assertRaises(AssertionError):
            compare_state(moved,self.expected)
        del self.actual["rows"]["floating-action"]
        with self.assertRaises(AssertionError):
            compare_state(self.actual,self.expected)
if __name__=="__main__":
    unittest.main()
