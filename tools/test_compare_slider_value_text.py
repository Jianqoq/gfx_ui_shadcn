"""Validate acceptance rejection paths; synthetic packets are never component evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("compare_slider_value_text", ROOT / "tools/compare_slider_value_text.py")
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)


class ReadableValueEvidence(unittest.TestCase):
    def setUp(self):
        oracle = json.loads((ROOT / "tests/fixtures/slider-value-text-browser.json").read_text(encoding="utf-8"))
        self.source = next(scene for scene in oracle["reports"] if scene["name"] == "range")
        self.native = {field: self.source[field] for field in ("style", "mode", "name")}
        self.native["phases"] = []
        for phase in self.source["phases"]:
            state = phase["state"]
            self.native["phases"].append({"op": phase["op"], "state": {
                "events": 0, "raw_bits": state["value_bits"], "entries": state["entries"],
                "root": state["root"], "thumbs": [
                    {"id": str(index), "value": thumb["now"], "text": thumb["text"],
                     "focused": thumb["focused"], "value_settable": not thumb["disabled"],
                     "box": thumb["box"]}
                    for index, thumb in enumerate(state["thumbs"])
                ],
            }})

    def reject(self, mutate):
        packet = copy.deepcopy(self.native)
        mutate(packet)
        with self.assertRaises(AssertionError):
            COMPARE.compare_scene(self.source, packet)

    def test_matching_semantic_packet_is_accepted(self):
        self.assertEqual(len(COMPARE.compare_scene(self.source, self.native)), 5)

    def test_numeric_nan_and_infinite_geometry_are_rejected(self):
        for value in [float("nan"), float("inf"), -float("inf")]:
            with self.subTest(value=value):
                self.reject(lambda packet: packet["phases"][0]["state"]["thumbs"][0].update(value=value))
                self.reject(lambda packet: packet["phases"][0]["state"]["root"].update(width=value))

    def test_wrong_spoken_values_actions_and_form_entries_are_rejected(self):
        self.reject(lambda packet: packet["phases"][0]["state"]["thumbs"][0].update(text="wrong"))
        self.reject(lambda packet: packet["phases"][1]["state"]["thumbs"][0].update(value_settable=False))
        self.reject(lambda packet: packet["phases"][1]["state"].update(entries=[]))
        self.reject(lambda packet: packet["phases"][1]["state"].update(events=1))

    def test_locale_cannot_remount_blur_or_move_a_thumb(self):
        self.reject(lambda packet: packet["phases"][1]["state"]["thumbs"][0].update(id="replacement"))
        self.reject(lambda packet: packet["phases"][1]["state"]["thumbs"][0].update(focused=False))
        self.reject(lambda packet: packet["phases"][1]["state"]["thumbs"][0]["box"].update(x=0))

    def test_stale_format_text_and_missing_clear_are_rejected(self):
        self.reject(lambda packet: packet["phases"][3]["state"]["thumbs"][0].update(text="20.125 start range"))
        self.reject(lambda packet: packet["phases"].pop(3))

    def test_missing_reordered_or_extra_states_are_rejected(self):
        self.reject(lambda packet: packet["phases"].pop())
        self.reject(lambda packet: packet["phases"].reverse())
        self.reject(lambda packet: packet["phases"].append(copy.deepcopy(packet["phases"][0])))


if __name__ == "__main__":
    unittest.main()
