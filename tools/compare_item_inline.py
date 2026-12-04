"""Review actual inline captures without declaring whole-Item or browser raster parity.

Paragraph bounds, anchor font-content verticals, input and source identity are gates.
The strict gate also checks horizontal bounds before focus and after each Tab operation.
"""
from pathlib import Path
import hashlib
import argparse
import json
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--strict-anchors",action="store_true",help="also require native anchor boxes to match the browser")
args=parser.parse_args()
anchor_edges=("x","y","width","height") if args.strict_anchors else ("y","height")

def same_anchor_box(actual,expected):
    return all(abs(actual[edge]-expected[edge])<0.03 for edge in anchor_edges)

ROOT=Path(__file__).resolve().parents[1]
reference=ROOT/"tests/fixtures/inline-descriptions-browser.json"
digest=hashlib.sha256(reference.read_bytes()).hexdigest()
rows=[]
frames={}
focused_anchors=0
max_focused_delta=0.0
for case in json.loads(reference.read_text(encoding="utf-8")):
    style,mode,name=case["style"],case["mode"],case["name"]
    prefix=ROOT/f"artifacts/native-item-inline-{style}-{mode}-{name}"
    native=json.loads(prefix.with_suffix(".json").read_text(encoding="utf-8"))
    assert native["reference_sha256"]==digest and native["all_assertions_completed"]
    expected=case["phases"][0]["state"]
    box=expected["box"]
    assert all(abs(native["box"][key]-value)<0.03 for key,value in box.items()),(style,mode,name,native["box"],box)
    assert native["keyboard_activation"]==bool(expected["links"]),(style,mode,name)
    actual=Image.open(prefix.with_suffix(".png")).convert("RGB")
    browser=Image.open(ROOT/case["phases"][0]["frame"]).convert("RGB")
    crop=(24,24,24+max(1,round(box["width"])),24+max(1,round(box["height"])))
    mean=sum(ImageStat.Stat(ImageChops.difference(actual.crop(crop),browser.crop(crop))).mean)/3
    assert len(native["anchors"])==len(expected["links"]),(style,mode,name)
    anchors=[]
    for found,wanted in zip(native["anchors"],expected["links"]):
        assert found["name"]==" ".join(wanted["text"].split()),(style,mode,name,found,wanted)
        assert same_anchor_box(found["box"],wanted["box"]),(style,mode,name,found["box"],wanted["box"])
        anchors.append({"name":found["name"],"native":found["box"],"browser":wanted["box"],"delta":{k:found["box"][k]-wanted["box"][k] for k in wanted["box"]}})
    tabs=[phase for phase in case["phases"] if phase["op"].startswith("tab")]
    assert len(native["focus_phases"])==len(tabs),(style,mode,name)
    for found,wanted in zip(native["focus_phases"],tabs):
        assert found["op"]==wanted["op"] and abs(found["scroll"]-wanted["state"]["scroll"])<0.03,(style,mode,name,found,wanted)
        index=int(wanted["op"][3:])
        assert found["focused_href"]==native["anchors"][index]["href"]
        for actual_link,reference_link in zip(found["anchors"],wanted["state"]["links"],strict=True):
            actual_box,expected_box=actual_link["box"],reference_link["box"]
            assert same_anchor_box(actual_box,expected_box),(style,mode,name,found["op"],actual_link,reference_link)
            focused_anchors+=1
            max_focused_delta=max(max_focused_delta,max(abs(actual_box[edge]-expected_box[edge]) for edge in expected_box))
    rows.append({"style":style,"mode":mode,"case":name,"paragraph_box":native["box"],"mean_rgb_delta":mean,"anchors":anchors,"focus_states":len(tabs)})
    frames[(style,mode,name)]=(actual,browser)

font=ImageFont.truetype(str(ROOT/"assets/Inter.ttf"),13)
names=["links","wrapped-link","nested-link","styled","rtl","empty"]
image=Image.new("RGB",(710,36+116*len(names)),"#f5f6f8")
draw=ImageDraw.Draw(image)
draw.text((15,8),"Current native",fill="#17212b",font=font)
draw.text((365,8),"Pinned official browser",fill="#17212b",font=font)
for index,name in enumerate(names):
    actual,browser=frames[("nova","light",name)]
    y=36+index*116
    draw.text((15,y),f"{name} / Nova light",fill="#526070",font=font)
    image.paste(actual.crop((12,16,342,100)),(15,y+22))
    image.paste(browser.crop((12,16,342,100)),(365,y+22))
image.save(ROOT/"artifacts/item-inline-links-comparison.png")
focus_names=["links","wrapped-link","breaks","styled","rtl"]
focus_image=Image.new("RGB",(710,36+116*len(focus_names)),"#f5f6f8")
focus_draw=ImageDraw.Draw(focus_image)
focus_draw.text((15,8),"Native after keyboard Tab",fill="#17212b",font=font)
focus_draw.text((365,8),"Official browser after Tab",fill="#17212b",font=font)
for index,name in enumerate(focus_names):
    case=next(c for c in json.loads(reference.read_text(encoding="utf-8")) if c["style"]=="nova" and c["mode"]=="light" and c["name"]==name)
    phase=[p for p in case["phases"] if p["op"].startswith("tab")][-1]
    native_frame=Image.open(ROOT/f"artifacts/native-item-inline-nova-light-{name}-{phase['op']}.png").convert("RGB")
    browser_frame=Image.open(ROOT/phase["frame"]).convert("RGB")
    y=36+index*116
    focus_draw.text((15,y),f"{name} / scroll {phase['state']['scroll']}px",fill="#526070",font=font)
    focus_image.paste(native_frame.crop((12,16,342,100)),(15,y+22))
    focus_image.paste(browser_frame.crop((12,16,342,100)),(365,y+22))
focus_image.save(ROOT/"artifacts/item-inline-focus-comparison.png")
initial_anchors=[anchor for row in rows for anchor in row["anchors"]]
max_initial_delta=max(abs(delta) for anchor in initial_anchors for delta in anchor["delta"].values())
(ROOT/"artifacts/item-inline-comparison.json").write_text(json.dumps({
    "reference_sha256":digest,"cases":rows,
    "verification_scope":"paragraph bounds, initial and focused anchor bounds, real native Space/Enter and focus scrolling",
    "compared_anchor_edges":anchor_edges,
    "all_font_content_verticals_match":True,
    "native_tab_states":sum(row["focus_states"] for row in rows),
    "initial_anchors":len(initial_anchors),
    "focused_anchors":focused_anchors,
    "max_initial_anchor_delta":max_initial_delta,
    "max_focused_anchor_delta":max_focused_delta,
    "all_anchor_boxes_match":max(max_initial_delta,max_focused_delta)<0.03,
    "known_gaps":["outline raster, fractional clip edges and monitor-DPI transitions require further conformance review","whole component acceptance and full text raster parity remain unverified"],
    "full_component_parity":False,
},indent=2)+"\n",encoding="utf-8")
print(f"{len(rows)} actual native paragraph boxes matched; keyboard activation and all Tab scroll positions checked")
print(f"{len(initial_anchors)} initial and {focused_anchors} focused anchor boxes checked "
      f"on {', '.join(anchor_edges)}. Maximum full-box delta: {max(max_initial_delta,max_focused_delta):.6f}px")
print("Worst mean RGB delta:",max(row["mean_rgb_delta"] for row in rows))
