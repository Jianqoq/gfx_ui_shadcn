"""Rejection tests for the evidence checker; these synthetic packets are not native evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location("slider_alignment",ROOT/"tools/compare_slider_alignment.py")
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
class AlignmentEvidence(unittest.TestCase):
    def setUp(self):
        source=json.loads((ROOT/"tests/fixtures/slider-alignment-browser.json").read_text(encoding="utf-8"))
        self.source=next(s for s in source["reports"] if s["name"]=="pointer-center")
        self.native={k:self.source[k] for k in ["style","mode","name"]}
        self.native["phases"]=[]
        for phase in self.source["phases"]:
            s=copy.deepcopy(phase["state"]);s["thumbs"]=[n for n in s["thumbs"] if n["visibility"]!="hidden"]
            for i,n in enumerate(s["thumbs"]):n["id"]=str(i)
            self.native["phases"].append({"op":phase["op"],"state":s})
    def reject(self,change):
        data=copy.deepcopy(self.native);change(data)
        with self.assertRaises(AssertionError):module.compare_scene(self.source,data)
    def test_coherent_packet_is_accepted(self):
        self.assertEqual(len(module.compare_scene(self.source,self.native)),12)
    def test_missing_duplicate_and_reordered_states_are_rejected(self):
        self.reject(lambda n:n["phases"].pop())
        self.reject(lambda n:n["phases"].append(n["phases"][0]))
        self.reject(lambda n:n["phases"].reverse())
    def test_callbacks_values_focus_and_forms_cannot_be_faked(self):
        self.reject(lambda n:n["phases"][1]["state"].update(events=[]))
        self.reject(lambda n:n["phases"][0]["state"].update(value=[90,10]))
        self.reject(lambda n:n["phases"][0]["state"]["thumbs"][0].update(focused=False))
        self.reject(lambda n:n["phases"][0]["state"].update(entries=[]))
    def test_nonfinite_or_wrong_geometry_is_rejected(self):
        for v in [float("nan"),float("inf"),False,0]:
            self.reject(lambda n:n["phases"][0]["state"]["root"].update(width=v))
    def test_wrong_visible_thumb_count_and_identity_are_rejected(self):
        self.reject(lambda n:n["phases"][0]["state"]["thumbs"].pop())
        self.reject(lambda n:n["phases"][0]["state"]["thumbs"][0].update(id="1"))

    def test_remounting_a_retained_input_is_rejected(self):
        self.reject(lambda n:n["phases"][1]["state"]["thumbs"][0].update(id="replacement"))

    def vertical(self):
        source=json.loads((ROOT/"tests/fixtures/slider-alignment-browser.json").read_text(encoding="utf-8"))
        s=next(r for r in source["reports"] if r["name"]=="pointer-vertical" and r["style"]=="nova" and r["mode"]=="light")
        n={k:s[k] for k in ["style","mode","name"]};n["phases"]=[]
        for phase in s["phases"]:
            state=copy.deepcopy(phase["state"])
            state["thumbs"]=[n for n in state["thumbs"] if n["visibility"]!="hidden"]
            for i,thumb in enumerate(state["thumbs"]):thumb["id"]=str(i)
            if phase["op"] in ["edge-drag","edge-release"]:
                css=state["range_css"];track=state["track"]
                state["range"]["y"]=track["y"]+track["height"]*(1-float(css["start"][:-1])/100-float(css["size"][:-1])/100)
            n["phases"].append({"op":phase["op"],"state":state})
        return s,n

    def test_actual_css_quantization_is_recorded_without_a_general_tolerance_relaxation(self):
        s,n=self.vertical();result=module.compare_scene(s,n)
        self.assertEqual(sum(len(p["browser_fixed_point_differences"]) for p in result),2)

    def test_arbitrary_extra_delta_is_not_accepted_as_quantization(self):
        s,n=self.vertical()
        next(p for p in n["phases"] if p["op"]=="edge-drag")["state"]["range"]["y"]+=0.001
        with self.assertRaises(AssertionError):module.compare_scene(s,n)

    def test_wrong_source_height_cannot_prove_quantization(self):
        s,n=self.vertical()
        next(p for p in s["phases"] if p["op"]=="edge-drag")["state"]["range"]["height"]+=0.001
        with self.assertRaises(AssertionError):module.compare_scene(s,n)

if __name__=="__main__":unittest.main()
