"""Compare committed native Marker boxes, generated lines, decoration semantics and activation.

Generated lines, custom-root border and inherited SVG ink are sampled away from contour edges.
"""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image
ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "tests/fixtures/marker-browser.json"
TOLERANCE = 0.06  # CSS 1/64px quantization plus native floating-point layout.

def css_pixels(style, field="width"):
    return float(style[field].removesuffix("px"))


def anchor_ink(image, label_width):
    # The fixture captions have no descenders. A near-continuous row in the final
    # quarter of the label box is decoration, independently of glyph antialiasing.
    image = image.convert("RGB")
    background = image.getpixel((image.width - 1, image.height - 1))
    width = round(label_width)
    rows = []
    for y in range(image.height):
        pixels = [image.getpixel((x, y)) for x in range(width)]
        rows.append([
            pixel for pixel in pixels
            if max(abs(a - b) for a, b in zip(pixel, background, strict=True)) > 40
        ])
    ink = max((pixel for row in rows for pixel in row),
              key=lambda pixel: sum(abs(a - b) for a, b in zip(pixel, background, strict=True)))
    underline = any(len(row) >= width * .7 for row in rows[image.height * 3 // 4:])
    return ink, underline


def crop_anchor(image, box):
    return image.crop((round(box["x"]), round(box["y"]),
                       round(box["x"] + box["width"]), round(box["y"] + box["height"])))


def compare(paths, complete):
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    for name, expected in source["sources"].items():
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest() != expected:
            raise ValueError(f"Changed official source/input: {name}")
    reference = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    cases = {(r["style"], r["mode"], r["name"]): r for r in source["reports"]}
    seen, differences, paint = set(), [], []
    boxes_count = lines_count = states = samples = anchor_samples = 0
    max_error = 0.
    for path in paths:
        native = json.loads(Path(path).read_text(encoding="utf-8"))
        key = (native["style"], native["mode"], native["name"])
        if key in seen or key not in cases:
            raise ValueError(f"Duplicate/unexpected native case {key}")
        seen.add(key)
        browser = cases[key]
        if not native.get("capture_completed") or native.get("reference_sha256") != reference:
            raise ValueError(f"Stale/incomplete native capture {key}")
        def phase_keys(report):
            return [(phase["variant"], phase["direction"]) for phase in report["phases"]]

        if phase_keys(native) != phase_keys(browser):
            raise ValueError(f"Wrong live variant or direction sequence {key}")
        for actual, expected in zip(native["phases"], browser["phases"], strict=True):
            a, b = actual["snapshot"], expected["snapshot"]
            if a["state"] != b["state"]:
                differences.append({"case":key,"state":a["state"],"official_state":b["state"]})
            native_boxes = {v["name"]: v for v in a["boxes"]}
            browser_boxes = {v["name"]: v for v in b["boxes"]}
            if len(native_boxes) != len(a["boxes"]) or native_boxes.keys() != browser_boxes.keys():
                raise ValueError(f"Missing/duplicate actual Marker boxes {key}")
            for name, box in native_boxes.items():
                for field in ["x", "y", "width", "height"]:
                    delta = abs(box[field] - browser_boxes[name][field])
                    max_error = max(max_error, delta)
                    if delta > TOLERANCE:
                        differences.append({"case":key,"variant":actual["variant"],"part":name,
                                            "field":field,"native":box[field],"official":browser_boxes[name][field]})
                boxes_count += 1
            native_lines = {v["name"]:v for v in a["lines"]}
            if len(native_lines) != len(a["lines"]) or len(native_lines) != len(b["lines"])*2:
                raise ValueError(f"Missing/duplicate generated Marker boxes {key}")
            for pair in b["lines"]:
                for side in ["before", "after"]:
                    name = f'{pair["name"]}-{side}'
                    line = native_lines[name]
                    expected_line = pair[side]
                    visible = expected_line["content"] not in ["none", "normal"]
                    if not visible:
                        if line.get("box", "present") is not None:
                            differences.append({"case":key,"part":name,"unexpected_native_line":line})
                        continue
                    if "box" in line:
                        differences.append({"case":key,"part":name,"missing_native_line":True})
                        continue
                    for field in ["width", "height"]:
                        target = css_pixels(expected_line, field)
                        delta = abs(line[field]-target)
                        max_error = max(max_error, delta)
                        if delta > TOLERANCE:
                            differences.append({"case":key,"variant":actual["variant"],"part":name,
                                                "field":field,"native":line[field],"official":target})
                    if pair["name"] == "live":
                        # The margins are physical CSS properties. The generated first
                        # and last flex items reverse under RTL, so those margins end
                        # up on the outside instead of beside the content.
                        root = browser_boxes["live"]
                        if expected["direction"] == "ltr":
                            x = root["x"] if side == "before" else root["x"] + root["width"] - css_pixels(expected_line)
                        elif side == "before":
                            x = (root["x"] + root["width"] - css_pixels(expected_line)
                                 - css_pixels(expected_line, "marginRight"))
                        else:
                            x = root["x"] + css_pixels(expected_line, "marginLeft")
                        delta = abs(x - line["x"])
                        max_error = max(max_error, delta)
                        if delta > TOLERANCE:
                            differences.append({"case":key,"part":name,"direction":expected["direction"],
                                                "field":"x","native":line["x"],"official":x})
                    lines_count += 1
            states += 1
        for field in ["activation", "exposedImages", "tabLinks"]:
            if native[field] != browser[field]:
                differences.append({"case":key,"field":field,"native":native[field],"official":browser[field]})
        source_frame = ROOT/browser["frame"]
        if hashlib.sha256(source_frame.read_bytes()).hexdigest() != browser["frameSha256"]:
            raise ValueError(f"Changed browser raster {key}")
        with Image.open(ROOT/native["frame"]) as image, Image.open(source_frame) as browser_image:
            if image.size != (900,1140) or image.convert("RGBA").getchannel("A").getextrema() != (255,255):
                raise ValueError(f"Incomplete native frame {key}")
            # Sample the two generated lines of a plain, wide separator away from glyphs.
            phase = native["phases"][-1]["snapshot"]
            expected = browser["phases"][-1]["snapshot"]
            root = next(b for b in expected["boxes"] if b["name"]=="separator-320-plain")
            pair = next(b for b in expected["lines"] if b["name"]=="separator-320-plain")
            for side in ["before","after"]:
                line = next(b for b in phase["lines"] if b["name"]==f"separator-320-plain-{side}")
                width = float(pair[side]["width"].removesuffix("px"))
                x = root["x"]+width/2 if side=="before" else root["x"]+root["width"]-width/2
                y = root["y"]+root["height"]/2
                target = browser_image.getpixel((int(x),int(y)))[:3]
                value = image.getpixel((int(line["x"]+line["width"]/2),int(line["y"]+line["height"]/2)))[:3]
                if max(abs(a-b) for a,b in zip(value,target,strict=True))>2:
                    paint.append({"case":key,"part":side,"native":value,"official":target})
                samples += 1
            expected_boxes = {box["name"]: box for box in expected["boxes"]}
            actual_boxes = {box["name"]: box for box in phase["boxes"]}
            # The new SVGs use a filled center, away from fractional stroke contours.
            # The authored button is sampled on its actual bottom border.
            for part in ("automatic-icon", "sized-icon", "standalone-icon-glyph", "button"):
                def pixel_point(box):
                    if part == "button":
                        return int(box["x"] + box["width"] - 10), int(box["y"] + box["height"] - 1)
                    return int(box["x"] + box["width"] / 2), int(box["y"] + box["height"] / 2)

                target = browser_image.getpixel(pixel_point(expected_boxes[part]))[:3]
                value = image.getpixel(pixel_point(actual_boxes[part]))[:3]
                if max(abs(a-b) for a,b in zip(value, target, strict=True)) > 2:
                    paint.append({"case":key,"part":part,"native":value,"official":target})
                samples += 1
            if native["anchors"].keys() != browser["anchors"].keys():
                raise ValueError(f"Missing anchor root images {key}")
            for part, authored in browser["anchors"].items():
                source_hover = ROOT / authored["frame"]
                if hashlib.sha256(source_hover.read_bytes()).hexdigest() != authored["sha256"]:
                    raise ValueError(f"Changed browser anchor raster {key}: {part}")
                native_hover = ROOT / native["anchors"][part]
                with Image.open(source_hover) as hovered_browser, Image.open(native_hover) as hovered_native:
                    for name, a, b in [
                        ("rest", crop_anchor(image, actual_boxes[part]), crop_anchor(browser_image, expected_boxes[part])),
                        ("hover", hovered_native, hovered_browser),
                    ]:
                        if a.size != b.size:
                            raise ValueError(f"Mismatched anchor crops {key}: {part}/{name}")
                        width = expected_boxes[part + "-label"]["width"]
                        value, line = anchor_ink(a, width)
                        target, browser_line = anchor_ink(b, width)
                        selector = authored["hovered" if name == "hover" else "resting"]["underline"] == "underline"
                        if (browser_line != selector or line != browser_line
                                or max(abs(x - y) for x, y in zip(value, target, strict=True)) > 5):
                            paint.append({"case":key, "part":part, "phase":name,
                                          "native_ink":value, "official_ink":target,
                                          "native_line":line, "official_line":browser_line,
                                          "source_selector":selector})
                        anchor_samples += 1
    if complete and seen != set(cases):
        raise ValueError(f"Incomplete native matrix {set(cases)-seen}")
    return {"native_scenes":len(seen),"source_scenes":len(cases),"native_states":states,
            "box_comparisons":boxes_count,"generated_line_comparisons":lines_count,
            "paint_samples":samples,"anchor_raster_comparisons":anchor_samples,"maximum_geometry_error":max_error,
            "full_matrix_complete":seen==set(cases),"reference_sha256":reference,
            "differences":differences,"paint_differences":paint,"full_component_parity":False,
            "not_compared":["alternate root layouts","browser UA focus paint","full raster parity"]}

if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("captures",nargs="+")
    p.add_argument("--complete",action="store_true")
    p.add_argument("--output")
    a=p.parse_args()
    result=compare(a.captures,a.complete)
    if a.output:
        Path(a.output).write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    summary={k:v for k,v in result.items() if k not in ["differences","paint_differences"]}
    summary.update(geometry_differences=len(result["differences"]),paint_differences=len(result["paint_differences"]),
                   examples=result["differences"][:8]+result["paint_differences"][:8])
    print(json.dumps(summary,indent=2))
    raise SystemExit(bool(result["differences"] or result["paint_differences"]))
