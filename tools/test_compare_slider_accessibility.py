"""Checker unit packets are synthetic; they are never native evidence."""
import copy
import unittest
from compare_slider_accessibility import compare_scene,compare_value

class RootAccessibilityCheckerTests(unittest.TestCase):
    def fixture(self):
        state={"value":[20,70],"events":[],"root":{"label":"Group","labels":["b","a"],"descriptions":["desc"],"box":{"x":32,"y":64,"width":320,"height":4}},
               "thumbs":[{"label":"","labels":["b","a"],"descriptions":[],"now":20,"focused":True,"box":{"x":94,"y":60,"width":12,"height":12}}]}
        source={"phases":[{"op":"initial","state":state,"browser_ax":[]},{"op":"label","state":copy.deepcopy(state),"browser_ax":[]}]}
        native=copy.deepcopy(source)
        for p in native["phases"]:p["state"]["thumbs"][0]["id"]="live-1"
        return source,native
    def test_coherent_retained_metadata_passes(self):
        a,b=self.fixture();self.assertEqual(len(compare_scene(a,b)),2)
    def test_missing_or_reordered_phase_fails(self):
        for action in ("missing","reverse"):
            a,b=self.fixture()
            if action=="missing":b["phases"].pop()
            else:b["phases"].reverse()
            with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_root_name_must_not_leak_to_thumb(self):
        a,b=self.fixture();b["phases"][1]["state"]["thumbs"][0]["label"]="Group"
        with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_order_and_root_only_descriptions_are_strict(self):
        for key,value in (("labels",["a","b"]),("descriptions",["desc"])):
            a,b=self.fixture();b["phases"][1]["state"]["thumbs"][0][key]=value
            with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_input_identity_must_survive_metadata_update(self):
        a,b=self.fixture();b["phases"][1]["state"]["thumbs"][0]["id"]="replacement"
        with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_numeric_or_focus_changes_fail(self):
        for key,value in (("now",21),("focused",False)):
            a,b=self.fixture();b["phases"][1]["state"]["thumbs"][0][key]=value
            with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_geometry_stays_finite_and_within_original_bound(self):
        for value in (float("nan"),float("inf"),True,32.026):
            with self.assertRaises(AssertionError):compare_value(value,32,"state.root.box.x")

if __name__=="__main__":unittest.main()
