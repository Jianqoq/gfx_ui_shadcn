"""Check the pinned browser and native DX12 Menubar scenes after each interaction settles."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import shutil

from compare_dropdown_menu import BOX_FIELDS, ROLES, aria_bool, ink_extent, load, sha
from png_pixels import read_png

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
MENUS = {"file", "edit", "help", "view", "export"}
ROLES = {**ROLES, "menubar": "MenuBar", "group": "Group"}
CASES = {
    ("ltr", "horizontal", "true", False, False),
    ("rtl", "horizontal", "true", False, False),
    ("ltr", "horizontal", "false", False, False),
    ("ltr", "vertical", "true", False, False),
    ("ltr", "horizontal", "true", False, True),
    ("ltr", "horizontal", "true", True, False),
    ("ltr", "horizontal", "true", True, True),
}


def effective_events(events):
    open_menus, result = set(), []
    for event in events:
        owner, sep, rest = event.partition(":")
        if sep and owner in MENUS:
            opened, _, _ = rest.partition(":")
            if opened == "true":
                open_menus.add(owner)
            else:
                # Base can broadcast a sibling-close during the previous popup's ending
                # animation, after that menu has already reported its effective close.
                if owner not in open_menus:
                    continue
                open_menus.remove(owner)
        result.append(event)
    return result


def compare_scene(web, native, name):
    matches, box_count, geometry_delta = [], 0, 0.0
    previous = 0
    for expected, actual in zip(web, native, strict=True):
        phase = expected["phase"]
        assert actual["phase"] == phase, (name, phase, actual["phase"])
        assert actual["focus"] == expected["focus"], (name, phase, expected["focus"], actual["focus"])
        events = effective_events(expected["events"])
        assert events == actual["events"], (name, phase, events, actual["events"])
        reference = {
            n["id"]: n for n in expected["nodes"] if not n["hidden"] and n["id"] != "shortcut"
        }
        snapshot = {n["id"]: n for n in actual["nodes"] if n["visible"]}
        assert snapshot.keys() == reference.keys(), (name, phase, snapshot.keys() ^ reference.keys())
        for part, node in reference.items():
            got = snapshot[part]
            if node["role"] in ROLES:
                assert got["role"] == ROLES[node["role"]], (name, phase, part, got["role"])
            for field in ("checked", "expanded"):
                value = aria_bool(node[field])
                if value is not None:
                    assert got[field] == value, (name, phase, part, field, value, got[field])
            for field in ("disabled", "orientation", "labelledBy"):
                assert got[field] == node[field], (name, phase, part, field, node[field], got[field])
            if got["disabled"]:
                assert not got["invokable"], (name, phase, part)
            for field in BOX_FIELDS:
                delta = abs(got["box"][field] - node["box"][field])
                assert delta < 0.06, (name, phase, part, field, node["box"][field], got["box"][field])
                geometry_delta = max(geometry_delta, delta)
            box_count += 1
        matches.append({"phase": phase, "focus": actual["focus"], "events": events[previous:]})
        previous = len(events)
    return {
        "scene": name, "matched_states": len(matches), "matched_bounds": box_count,
        "maximum_geometry_error_px": round(geometry_delta, 5), "states": matches,
    }


def evidence_images(label, phases, inverted, translucent):
    phases_to_capture = ("keyboard-open",) if translucent else ("submenu", "hover-edit")
    result = []
    for phase in phases_to_capture:
        paths = [ARTIFACTS / f"{engine}-menubar-{label}-{phase}.png" for engine in ("browser", "native")]
        parts = {
            node["id"]: node for state in phases if state["phase"] == phase for node in state["nodes"]
        }
        entry = {"theme": label, "phase": phase, "files": {p.name: sha(p) for p in paths}}
        if phase in ("submenu", "keyboard-open"):
            ink = [ink_extent(p, parts["open"]["box"], parts["shortcut"]["box"]) for p in paths]
            assert max(abs(a - b) for a, b in zip(*ink)) <= 2, (label, phase, ink)
            entry["shortcut_ink_x"] = ink
        if inverted and not translucent and phase == "submenu":
            pixels = [read_png(p)[1] for p in paths]
            colors = {}
            for id in ("file-menu", "export-menu"):
                part = parts[id]
                assert part["paint"]["bg"] == "oklch(0.205 0 0)", (label, id, part["paint"])
                assert part["paint"]["fg"] == "oklch(0.985 0 0)", (label, id, part["paint"])
                box = part["box"]
                x, y = round(box["x"] + box["width"] / 2), round(box["y"] + 2)
                sampled = [pixel(x, y) for pixel in pixels]
                assert all(max(abs(v - 23) for v in color) <= 2 for color in sampled), (label, id, sampled)
                colors[id] = sampled
            expected_page = 255 if "-light" in label else 10
            page_colors = [pixel(10, 10) for pixel in pixels]
            assert all(max(abs(v - expected_page) for v in color) <= 2 for color in page_colors), (label, page_colors)
            entry["inverted_colors"] = {**colors, "page": page_colors}
        if translucent:
            assert parts["file-menu"]["paint"]["filter"] == "blur(40px) saturate(1.5)"
            assert parts["file-menu"]["paint"]["animation"] == "none"
            points = ((49, 190), (130, 190), (156, 219))
            background_edges = {
                "near_window_edge": ((35, 190), (36, 190)),
                "interior": ((154, 229), (154, 230)),
            }
            colors, edge_steps = [], []
            for p in paths:
                _, pixel = read_png(p)
                colors.append([pixel(x, y) for x, y in points])
                edge_steps.append({
                    edge: max(abs(a - b) for a, b in zip(pixel(*left), pixel(*right)))
                    for edge, (left, right) in background_edges.items()
                })
            error = max(abs(a - b) for web, native in zip(*colors) for a, b in zip(web, native))
            assert error <= 15, (label, points, colors)
            assert max(steps["interior"] for steps in edge_steps) <= 4, (label, edge_steps)
            # The native kernel uses transparent taps beyond the physical canvas.
            # Track the known residual separately from the repaired interior seam.
            assert edge_steps[0]["near_window_edge"] <= 4, (label, edge_steps)
            assert edge_steps[1]["near_window_edge"] <= 12, (label, edge_steps)
            entry["glass_rgb_samples"] = {
                "points": points, "browser": colors[0], "native": colors[1],
                "background_edges": background_edges, "maximum_channel_steps": edge_steps,
                "maximum_channel_error": error,
            }
        result.append(entry)
    return result


def compare(freeze):
    reference = load(ARTIFACTS / "browser-menubar.json")
    summary = {"chromium": reference["browser"], "scenes": [], "screenshots": []}
    assert {(r["variant"], r["mode"]) for r in reference["reports"]} == {
        (style, mode) for style in ("nova", "vega") for mode in ("light", "dark")
    }
    for report in reference["reports"]:
        theme = f"{report['variant']}-{report['mode']}"
        assert {(s["direction"], s["orientation"], s["modal"], bool(s.get("inverted")),
                 bool(s.get("glass"))) for s in report["scenes"]} == CASES
        for scene in report["scenes"]:
            direction, axis, modal = scene["direction"], scene["orientation"], scene["modal"]
            inverted = bool(scene.get("inverted"))
            translucent = bool(scene.get("glass"))
            palette = ("-inverted" if inverted else "") + ("-glass" if translucent else "")
            name = f"{theme}-{direction}-{axis}-{'modal' if modal == 'true' else 'nonmodal'}{palette}"
            native = load(ARTIFACTS / f"native-menubar-{name}.json")
            match = compare_scene(scene["phases"], native, name)
            summary["scenes"].append(match)
            print(f"{name}: {match['matched_states']} states, {match['matched_bounds']} bounds")
            if (direction, axis, modal) == ("ltr", "horizontal", "true"):
                summary["screenshots"].extend(evidence_images(theme + palette, scene["phases"], inverted, translucent))
    if freeze:
        sources = [
            p.relative_to(ROOT).as_posix()
            for directory in ("src/dropdown_menu", "src/menubar", "examples/menubar")
            for p in (ROOT / directory).rglob("*.rs")
        ]
        sources += [
            "Cargo.lock", "src/menubar.rs", "src/anchored_view.rs", "src/dialog/dismiss.rs", "src/dialog/lifecycle.rs",
            "src/dialog/model.rs", "src/dialog/root.rs", "src/dialog/surface.rs", "examples/menubar.rs",
            "reference/menubar.html", "reference/menubar.tsx", "reference/capture-menubar.mjs",
            "reference/package-lock.json", "tools/compare_menubar.py", "tools/compare_dropdown_menu.py",
            "upstream/base/menubar.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
        ]
        summary["sources"] = {name: sha(ROOT / name) for name in sorted(sources)}
        for evidence in summary["screenshots"]:
            for name in evidence["files"]:
                shutil.copyfile(ARTIFACTS / name, ROOT / "docs/screenshots" / name)
        (ROOT / "docs/menubar-native.json").write_text(
            json.dumps(summary, indent=2) + "\n", encoding="utf-8", newline="\n",
        )


def compare_motion(executable, freeze):
    reference = load(ARTIFACTS / "browser-menubar-motion.json")
    expected = [(style, mode) for style in ("nova", "vega") for mode in ("light", "dark")]
    assert [(r["style"], r["mode"]) for r in reference["reports"]] == expected
    exe_hash = sha(executable)
    maximum_delta, count = 0.0, 0
    for profile in reference["reports"]:
        style, mode = profile["style"], profile["mode"]
        native = load(ARTIFACTS / f"native-menubar-motion-{style}-{mode}.json")
        assert native["executable"] == exe_hash, (style, mode, "stale native executable")
        assert [(p["phase"], p["id"]) for p in profile["phases"]] == [
            ("enter", "file-menu"), ("enter", "export-menu"),
            ("exit", "export-menu"), ("exit", "file-menu"),
        ]
        for web, window in zip(profile["phases"], native["phases"], strict=True):
            phase, node = web["phase"], web["id"]
            assert (window["phase"], window["id"]) == (phase, node)
            assert [f["ms"] for f in web["frames"]] == ([0, 50, 100] if phase == "enter" else [0, 50])
            for intended, actual in zip(web["frames"], window["frames"], strict=True):
                assert intended["ms"] == actual["ms"]
                difference = max(abs(actual[key] - intended[key]) for key in BOX_FIELDS)
                assert difference < 0.08, (style, mode, phase, node, intended, actual)
                maximum_delta = max(maximum_delta, difference)
                intended["native_box"] = {field: actual[field] for field in BOX_FIELDS}
                count += 1
    if freeze:
        sources = (
            "Cargo.lock", "src/anchored_view.rs", "src/dropdown_menu/surface.rs", "src/dialog/lifecycle.rs",
            "src/dialog/root.rs",
            "examples/menubar.rs", "examples/menubar/scene.rs", "examples/menubar/motion.rs",
            "tools/compare_menubar.py", "reference/capture-menubar.mjs", "reference/menubar-motion.mjs",
            "reference/menubar.tsx", "upstream/base/menubar.tsx", "upstream/base/dropdown-menu.tsx",
            "upstream/styles/nova.css", "upstream/styles/vega.css",
        )
        reference["sources"] = {
            name: sha256((ROOT / name).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
            for name in sources
        }
        reference.update(executable=exe_hash, matched_frames=count, maximum_geometry_error_px=maximum_delta)
        (ROOT / "docs/menubar-motion-native.json").write_text(
            json.dumps(reference, indent=2) + "\n", encoding="utf-8", newline="\n",
        )
    print(f"{count} Menubar popup motion frames matched, maximum geometry error {maximum_delta:.5f}px")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--freeze", action="store_true")
    parser.add_argument("--motion", type=Path, metavar="EXECUTABLE")
    args = parser.parse_args()
    if args.motion:
        compare_motion(args.motion, args.freeze)
    else:
        compare(args.freeze)
