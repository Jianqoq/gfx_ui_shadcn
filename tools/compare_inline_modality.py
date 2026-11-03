"""Gate actual focus ownership, scroll and focus affordance separately; no raster-parity claim."""
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageChops
ROOT=Path(__file__).resolve().parents[1]
reference=ROOT/"tests/fixtures/inline-modality-browser.json"
ref_hash=hashlib.sha256(reference.read_bytes()).hexdigest()
oracle=json.loads(reference.read_text(encoding="utf-8"))
assert oracle["case_sha256"]==hashlib.sha256((ROOT/"tests/fixtures/inline-description-cases.json").read_bytes()).hexdigest()
rows=[]
def ink(image,box,mode):
    crop=tuple(round(v) for v in (box["x"],box["y"],box["x"]+box["width"],box["y"]+box["height"]))
    pixels=image.convert("RGB").crop(crop)
    background=Image.new("RGB",pixels.size,(255,255,255) if mode=="light" else (10,10,10))
    channels=ImageChops.difference(pixels,background).split()
    return ImageChops.lighter(ImageChops.lighter(channels[0],channels[1]),channels[2]).point(lambda v:255 if v>8 else 0).getbbox() is not None
for scene in oracle["reports"]:
    style,mode,name,action,index=(scene[k] for k in ("style","mode","name","action","index"))
    key=f"{style}-{mode}-{name}-{action}-{index}"
    prefix=ROOT/f"artifacts/native-inline-modality-{key}"
    actual=json.loads(Path(str(prefix)+".json").read_text(encoding="utf-8"))
    assert actual["reference_sha256"]==ref_hash and actual["case_sha256"]==oracle["case_sha256"],key
    assert actual["all_assertions_completed"] and actual["focused"],key
    initial,expected=(p["state"] for p in scene["phases"])
    assert all(abs(actual["box"][k]-v)<.03 for k,v in initial["box"].items()),key
    assert abs(actual["scroll"]-expected["scroll"])<.03,(key,actual["scroll"],expected["scroll"])
    assert sum(a["focused"] for a in actual["after"])==1 and actual["after"][index]["focused"],key
    assert len(actual["before"])==len(initial["links"]) and len(actual["after"])==len(expected["links"]),key
    for observed,wanted in zip(actual["after"],expected["links"]):
        assert observed["href"]==wanted["href"],key
        assert all(abs(observed["box"][k]-wanted["box"][k])<.03 for k in ("y","height")),(key,observed,wanted)
    native_images=[Image.open(Path(str(prefix)+f"-{op}.png")) for op in ("initial","focused")]
    browser_images=[Image.open(ROOT/p["frame"]) for p in scene["phases"]]
    assert all(im.size==(760,540) for im in native_images+browser_images),(key,"this capture gate is device scale 1")
    assert not ink(native_images[0],initial["box"],mode) and not ink(browser_images[0],initial["box"],mode),(key,"initial glyph isolation")
    native_ring=ink(native_images[1],expected["box"],mode)
    browser_ring=ink(browser_images[1],expected["box"],mode)
    assert native_ring==browser_ring==expected["focus_visible"],(key,native_ring,browser_ring,expected["focus_visible"])
    rows.append({"scene":key,"scroll":actual["scroll"],"focused":actual["focused"],"focus_visible":native_ring})
(ROOT/"artifacts/inline-modality-comparison.json").write_text(json.dumps({"reference_sha256":ref_hash,"cases":rows,"full_component_parity":False,"scope":"focus ownership, reveal and ring presence at device scale 1"},indent=2)+"\n",encoding="utf-8")
print(f"{len(rows)} actual native/browser modality scenes: focus ownership, reveal and ring presence matched")
