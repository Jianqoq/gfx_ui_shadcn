"""Synthetic verifier packets test rejection paths, never stand in for real windows."""
import unittest
from compare_slider_visibility import compare_scene
class VisibilityCheckerTests(unittest.TestCase):
    def packets(self):
        ops=["initial","shown","changed","hidden-again","shown-again"];source={"phases":[]};native={"phases":[]}
        for i,op in enumerate(ops):
            value=0 if i<2 else 1
            box={"x":32,"y":60,"width":12,"height":12}
            source["phases"].append({"op":op,"state":{"thumbs":[{"now":str(value),"visibility":"hidden" if i<2 else "visible","box":box} for _ in range(2)]}})
            native["phases"].append({"op":op,"state":{"value":value,"changes":0,"owner":"owner-1","control_width":320,
             "entries":[["risk",str(value)]]*2,"thumbs":[{"id":str(n),"value":value,"disabled":False,**box} for n in range(2)]}})
        return source,native
    def test_valid_correction_keeps_source_defect_explicit(self):
        a,b=self.packets();result=compare_scene(a,b);self.assertTrue(result[1]["deliberate_upstream_bug_correction"])
    def test_fake_nonzero_value_fails(self):
        a,b=self.packets();b["phases"][1]["state"]["value"]=1
        with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_root_or_input_remount_fails(self):
        for kind in ("owner","input"):
            a,b=self.packets()
            if kind=="owner":b["phases"][2]["state"]["owner"]="replacement"
            else:b["phases"][2]["state"]["thumbs"][0]["id"]="replacement"
            with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_missing_handle_and_missing_phase_fail(self):
        for kind in ("handle","phase"):
            a,b=self.packets()
            if kind=="handle":b["phases"][1]["state"]["thumbs"].pop()
            else:b["phases"].pop()
            with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_nonfinite_geometry_and_emitted_value_event_fail(self):
        for kind in ("geometry","event"):
            a,b=self.packets()
            if kind=="geometry":b["phases"][1]["state"]["thumbs"][0]["x"]=float("nan")
            else:b["phases"][1]["state"]["changes"]=1
            with self.assertRaises(AssertionError):compare_scene(a,b)
    def test_source_without_independent_defect_cannot_claim_correction(self):
        a,b=self.packets();a["phases"][1]["state"]["thumbs"][0]["visibility"]="visible"
        with self.assertRaises(AssertionError):compare_scene(a,b)
if __name__=="__main__":unittest.main()
