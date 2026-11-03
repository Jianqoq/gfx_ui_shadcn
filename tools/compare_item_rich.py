"""Check actual mixed-font Item bounds and assemble unscaled native/source paint evidence.
This is not a whole-component or raster-conformance verdict.
"""
from pathlib import Path
import hashlib
import json
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat
ROOT=Path(__file__).resolve().parents[1]
reference=ROOT/"tests/fixtures/inline-descriptions-browser.json"
digest=hashlib.sha256(reference.read_bytes()).hexdigest()
cases=[case for case in json.loads(reference.read_text(encoding="utf-8")) if case["name"]=="mixed-metrics"]
assert len(cases)==4
sheet=Image.new("RGB",(620,450),"#f5f6f8")
draw=ImageDraw.Draw(sheet)
font=ImageFont.truetype(str(ROOT/"assets/Inter.ttf"),14)
draw.text((15,8),"Current native",fill="#17212b",font=font)
draw.text((325,8),"Pinned official browser",fill="#17212b",font=font)
report=[]
for index,case in enumerate(cases):
    style,mode=case["style"],case["mode"]
    prefix=ROOT/f"artifacts/native-item-rich-{style}-{mode}"
    native=json.loads(prefix.with_suffix(".json").read_text(encoding="utf-8"))
    assert native["all_assertions_completed"] is True
    assert native["reference_sha256"]==digest,"stale native/source evidence"
    expected=case["phases"][0]["state"]["box"]
    assert all(abs(native["box"][key]-value)<0.03 for key,value in expected.items())
    actual=Image.open(prefix.with_suffix(".png")).convert("RGB")
    browser=Image.open(ROOT/case["phases"][0]["frame"]).convert("RGB")
    box=(24,24,234,72)
    delta=ImageChops.difference(actual.crop(box),browser.crop(box))
    mean=sum(ImageStat.Stat(delta).mean)/3
    report.append({"style":style,"mode":mode,"box":native["box"],"mean_rgb_delta":mean})
    y=35+index*103
    draw.text((15,y),f"{style} / {mode}",fill="#526070",font=font)
    sheet.paste(actual.crop((0,16,280,88)),(15,y+22))
    sheet.paste(browser.crop((0,16,280,88)),(325,y+22))
path=ROOT/"docs/screenshots/item-rich-description-comparison.png"
sheet.save(path)
(ROOT/"artifacts/item-rich-layout-comparison.json").write_text(json.dumps({
    "reference_sha256":digest,"cases":report,
    "verification_scope":"initial part bounds; actual unscaled paint evidence",
    "full_raster_parity":False,
},indent=2)+"\n",encoding="utf-8")
print(f"{len(report)} native/browser mixed-font bounds matched; raster fidelity still requires review")
print(path)
