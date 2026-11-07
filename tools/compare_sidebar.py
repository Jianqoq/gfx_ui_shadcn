"""Compare real native Sidebar captures to the pinned Chromium fixture."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
from shutil import copyfile

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"
PARTS = ("main", "toggle", "outside", "header", "filter", "separator", "scroll",
         "group-label", "add", "overview", "actions", "projects", "badge",
         "submenu", "recent", "settings", "footer", "mobile")
COORDS = ("x", "y", "width", "height")
FRAMES = (
    ("nova-light-icon", "expanded"),
    ("nova-light-icon", "mobile"),
    ("vega-dark-floating", "collapsed"),
)


def report(platform, key):
    return json.loads((ARTIFACTS / f"{platform}-sidebar-{key}.json").read_text(encoding="utf-8"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--document", action="store_true", help="Refresh representative screenshots and measurements")
    parser.add_argument("keys", nargs="*", help="Limit comparison to particular fixtures")
    args = parser.parse_args()
    keys = args.keys or [f"{style}-{mode}-{scene}"
                        for style in ("nova", "vega") for mode in ("light", "dark")
                        for scene in ("icon", "floating", "inset", "offcanvas", "inline")]
    results = []
    for key in keys:
        native, browser = (report(platform, key) for platform in ("native", "browser"))
        a, b = native["states"], browser["states"]
        assert [s["phase"] for s in a] == [s["phase"] for s in b], key
        boxes = 0
        worst = (0.0, "", "", "")
        for n, w in zip(a, b, strict=True):
            phase = n["phase"]
            assert n["values"] == w["values"], (key, phase, n["values"], w["values"])
            if phase in ("mobile", "mobile-closed"):
                assert n["focus"] == w["focus"], (key, phase, n["focus"], w["focus"])
            if phase == "mobile":
                assert w["modal"] and "mobile" in n["boxes"]
            for name in PARTS:
                if name not in n["boxes"] or name not in w["boxes"]:
                    continue
                boxes += 1
                for axis in COORDS:
                    error = abs(n["boxes"][name][axis] - w["boxes"][name][axis])
                    worst = max(worst, (error, phase, name, axis))
        assert worst[0] <= 0.05, (key, "bounds delta", worst)
        results.append({"key": key, "states": len(a), "bounds": boxes,
                        "maxDelta": worst[0], "at": worst[1:]})
    summary = {
        "scenes": len(results),
        "states": sum(r["states"] for r in results),
        "bounds": sum(r["bounds"] for r in results),
        "largestDelta": max(results, key=lambda r: r["maxDelta"]),
        "cases": results,
    }
    print(json.dumps({k: v for k, v in summary.items() if k != "cases"}, indent=2))
    if args.document:
        if args.keys:
            parser.error("--document requires the full set of fixtures")
        for key, phase in FRAMES:
            for platform in ("native", "browser"):
                name = f"{platform}-sidebar-{key}-{phase}.png"
                source = ARTIFACTS / name
                target = ROOT / "docs/screenshots" / name
                copyfile(source, target)
                summary.setdefault("screenshots", {})[target.relative_to(ROOT).as_posix()] = sha256(target.read_bytes()).hexdigest()
        (ROOT / "tests/fixtures/sidebar-comparison.json").write_text(
            json.dumps(summary, indent=2) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
