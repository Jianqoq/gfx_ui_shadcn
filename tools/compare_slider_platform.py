
"""Compare real Windows UIA properties with the independent official browser AX tree."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/slider-accessibility-browser.json"
CASES = ROOT / "tests/fixtures/slider-accessibility-cases.json"


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def compare_initial(source, native, executable_hash, initial):
    key = (source["style"], source["mode"], source["name"])
    assert key == (native["style"], native["mode"], native["case"]), ("scene", key)
    assert native["native_executable_sha256"] == executable_hash, ("stale executable", key)
    roots = [n for n in native["nodes"] if n["id"] == "slider"]
    assert len(roots) == 1 and roots[0]["role"] == "ControlType.Group", ("root", key)
    sliders = [n for n in native["nodes"] if n["role"] == "ControlType.Slider"]
    source_phase = source["phases"][0]
    assert source_phase["op"] == "initial"
    expected = source_phase["browser_ax"]
    assert [n["role"] for n in expected] == ["group"] + ["slider"] * len(sliders), ("roles/count", key)
    observations = []
    for index, (actual, browser) in enumerate(zip([roots[0], *sliders], expected, strict=True)):
        assert {"name", "help", "full_description"} <= actual.keys(), ("missing UIA property coverage", key, index)
        for field, browser_field, relation in (("name", "name", "labels"), ("full_description", "description", "descriptions")):
            wanted = browser[browser_field]
            # The SDK intentionally publishes ordered unique target IDs. Keep the original
            # browser result and declare its repeated-IDREF text difference; never erase it.
            ids = initial.get(relation) if index == 0 or relation == "labels" else None
            duplicate_refs = ids is not None and len(ids) != len(set(ids))
            known = None
            if duplicate_refs:
                unique = list(dict.fromkeys(ids))
                texts = source_phase["state"]["labels"]
                deduplicated = " ".join(texts[i] for i in unique if i in texts)
                if deduplicated != wanted:
                    known = {"kind": "ordered-unique-native-IDREFs", "browser": wanted, "native_contract": deduplicated}
                    wanted = deduplicated
            assert actual[field] == wanted, (key, index, field, actual[field], wanted)
            observations.append({"node": index, "property": field, "actual": actual[field],
                                 "official_browser": browser[browser_field], "known_difference": known})
        # AccessKit maps HelpText to placeholder, not description. These source scenes
        # have no placeholder, so description text must not leak into that separate channel.
        assert actual["help"] == "", (key, index, "unexpected placeholder HelpText", actual["help"])
    return {"scene": "-".join(key), "empty_placeholder_help_verified": True, "observations": observations}


def main(folder, executable, output):
    source = load(SOURCE)
    for path, digest in source["sources"].items():
        assert sha(ROOT / path) == digest, ("changed official producer", path)
    cases = {c["name"]: c["initial"] for c in load(CASES)}
    executable_hash = sha(executable)
    reports = []
    for scene in source["reports"]:
        key = "-".join(scene[k] for k in ("style", "mode", "name"))
        path = folder / (key + ".json")
        reports.append(compare_initial(scene, load(path), executable_hash, cases[scene["name"]]))
    known = sum(o["known_difference"] is not None for r in reports for o in r["observations"])
    result = {"scope": "Actual initial Windows UIA name and FullDescription for every official Root metadata scene; speech and dynamic UIA phases are not measured",
              "full_component_parity": False, "full_platform_name_parity": known == 0,
              "native_executable_sha256": executable_hash, "reference_sha256": sha(SOURCE),
              "native_windows": len(reports), "known_property_differences": known, "reports": reports}
    output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(reports)} actual Windows UIA scenes; {known} explicit repeated-IDREF property differences; full component parity remains open")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    main(args.folder, args.exe, args.output)
