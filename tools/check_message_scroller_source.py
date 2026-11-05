"""Verify the real Source transcript before using it as the native behavior oracle."""
import hashlib,json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def check(report):
    semantics=report["semantics"]
    assert semantics["role"].lower()=="log"
    assert semantics["properties"]["live"]=="polite"
    assert semantics["properties"]["atomic"] is False
    assert semantics["properties"]["relevant"]=="additions"
    phases={p["name"]:p["snapshot"] for p in report["phases"]}
    def same(a,b): assert abs(a-b)<=.07,(a,b)
    def box(p,name):return next(b for b in phases[p]["boxes"] if b["name"]==name)
    end=phases["default"];same(end["scrollTop"],end["scrollHeight"]-end["clientHeight"])
    assert end["scrollable"]=={"start":True,"end":False}
    same(phases["start"]["scrollTop"],0)
    same(phases["middle"]["scrollTop"],phases["nearest"]["scrollTop"])
    same(box("nearest","row-m3")["y"],box("prepend","row-m3")["y"])
    same(phases["end"]["scrollTop"],phases["append-no-follow"]["scrollTop"])
    assert phases["append-no-follow"]["scrollable"]["end"]
    grown=phases["grow-follow"];same(grown["scrollTop"],grown["scrollHeight"]-grown["clientHeight"])
    assert not grown["scrollable"]["end"]
    anchored=phases["append-anchor"];assert not anchored["spacer"]["hidden"]
    same(box("append-anchor","row-m9")["y"],box("append-anchor","viewport")["y"]+12+64)
    assert phases["wheel-away"]["scrollTop"]<anchored["scrollTop"]
    same(phases["wheel-away"]["scrollTop"],phases["append-away"]["scrollTop"])
    same(phases["append-away"]["scrollTop"],phases["resize"]["scrollTop"])
    assert phases["resize"]["clientHeight"]>phases["append-away"]["clientHeight"]
    same(phases["to-start"]["scrollTop"],0)
    assert phases["unknown"]["result"] is False
    same(phases["unknown"]["scrollTop"],phases["to-start"]["scrollTop"])
    short=phases["last-anchor"];same(short["scrollTop"],short["scrollHeight"]-short["clientHeight"])
    assert phases["empty"]["visibility"]["visibleMessageIds"]==[]
    assert phases["append-first"]["visibility"]["visibleMessageIds"]==["m9"]
    for phase in phases.values():
        nodes={b["name"]:b for b in phase["boxes"]}
        assert nodes["viewport"]["role"]=="region"
        assert nodes["content"]["role"]=="log"
        for direction in ["start","end"]:
            button=nodes[f"button-{direction}"]
            assert button["inert"] != phase["scrollable"][direction]
            if button["inert"]:assert button["tabIndex"]==-1
if __name__=="__main__":
    source=json.loads((ROOT/"tests/fixtures/message-scroller-browser.json").read_text(encoding="utf-8"))
    for path,digest in source["sources"].items():
        assert hashlib.sha256((ROOT/path).read_bytes()).hexdigest()==digest,path
    for report in source["reports"]:
        check(report)
        for phase in report["phases"]:
            assert hashlib.sha256((ROOT/phase["frame"]).read_bytes()).hexdigest()==phase["sha256"]
    print(f"{len(source['reports'])} actual Source windows, {sum(len(r['phases']) for r in source['reports'])} verified behavior states")
