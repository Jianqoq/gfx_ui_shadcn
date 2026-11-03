"""Review actual inline captures without declaring whole-Item or browser raster parity.

Paragraph bounds, anchor font-content verticals, input and source identity are gates.
The optional strict gate also requires horizontal anchor bounds; remaining deltas stay explicit.
"""
from pathlib import Path
import hashlib
import argparse
import json
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--strict-anchors",action="store_true",help="also require native anchor boxes to match the browser")
args=parser.parse_args()
ROOT=Path(__file__).resolve().parents[1]
reference=ROOT/"tests/fixtures/inline-descriptions-browser.json"
digest=hashlib.sha256(reference.read_bytes()).hexdigest()
rows=[]
frames={}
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
        assert all(abs(found["box"][k]-wanted["box"][k])<0.03 for k in ["y","height"]),(style,mode,name,found["box"],wanted["box"])
        if args.strict_anchors:
            assert all(abs(found["box"][k]-wanted["box"][k])<0.03 for k in wanted["box"]),(style,mode,name,found["box"],wanted["box"])
        anchors.append({"name":found["name"],"native":found["box"],"browser":wanted["box"],"delta":{k:found["box"][k]-wanted["box"][k] for k in wanted["box"]}})
    rows.append({"style":style,"mode":mode,"case":name,"paragraph_box":native["box"],"mean_rgb_delta":mean,"anchors":anchors})
    frames[(style,mode,name)]=(actual,browser)

font=ImageFont.truetype(str(ROOT/"assets/Inter.ttf"),13)
names=["links","wrapped-link","nested-link","styled","empty"]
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
image.save(ROOT/"docs/screenshots/item-inline-links-comparison.png")
(ROOT/"artifacts/item-inline-comparison.json").write_text(json.dumps({
    "reference_sha256":digest,"cases":rows,
    "verification_scope":"initial paragraph bounds, anchor font-content verticals and real native Space/Enter activation",
    "all_font_content_verticals_match":True,
    "all_anchor_boxes_match":all(abs(v)<0.03 for row in rows for anchor in row["anchors"] for v in anchor["delta"].values()),
    "known_gaps":["the RTL link width still differs; browser Hebrew fallback uses Arial, shared native cascade remains to be verified","hidden-link focus scrolling and complete inline focus-outline geometry remain unverified","whole component acceptance and full text raster parity remain unverified"],
    "full_component_parity":False,
},indent=2)+"\n",encoding="utf-8")
print(f"{len(rows)} actual native paragraph boxes matched; keyboard activation checked in every case")
print("All anchor font-content verticals matched; horizontal deltas remain explicit review evidence")
print("Worst mean RGB delta:",max(row["mean_rgb_delta"] for row in rows))
