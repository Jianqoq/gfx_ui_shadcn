"""Compare Windows and Chromium touch gestures for the shared input fixtures."""

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative_path):
    return json.loads((ROOT / relative_path).read_text(encoding="utf-8"))


def by_case(reports):
    rows = {(row["style"], row["mode"], row["id"]): row for row in reports}
    if len(rows) != len(reports):
        raise SystemExit("Duplicate Scroll Area fling case")
    return rows


def check_interruption(row, case):
    interruption = row["interruption"]
    before, after, followup = (interruption[key] for key in ("before", "after", "followup"))
    settled = row["settled"]
    active = "inner" if "inner" in case else "outer"
    released_y = case[active][1] - case["path"][-1][1] - 15
    uninterrupted_y = 158 if active == "inner" else 274
    # Present clocks differ. Verify interruption during motion, then require the visible
    # offset to stay put and the interrupting tap to produce no activation in each runtime.
    if not released_y < before[active][1] <= after[active][1] < uninterrupted_y:
        raise SystemExit(f"Contact did not interrupt a running fling: {row}")
    if after != settled or settled["activations"] != 0:
        raise SystemExit(f"Scroll or click continued after the interrupting touch: {row}")
    if case.get("interruptButton") and followup != {**settled, "activations": 1}:
        raise SystemExit(f"The next tap did not activate the button exactly once: {row}")
    if active == "inner" and settled["outer"] != row["initial"]["outer"]:
        raise SystemExit(f"Nested interruption moved its outer viewport: {row}")


def check_wheel(row, case, *, native, compare_offsets):
    before = row["wheel"]["before"]
    settled = row["settled"]
    part = case["wheel"]["part"]
    # The native observers sit on content. A rail directly handles the wheel over its own
    # track. Chromium observes the raw event on the document regardless of its target.
    deliveries = 0 if native and part in ("horizontal", "vertical") else 1
    if before["wheelEvents"] != 0 or settled["wheelEvents"] != deliveries:
        raise SystemExit(f"Unexpected raw wheel delivery: {row}")
    offsets = {axis: settled[axis] for axis in ("outer", "peer")}
    if compare_offsets and offsets != case["settled"]:
        raise SystemExit(f"Incorrect wheel and touch offsets: {row}")
    if not case["wheel"].get("duringContact") and case["wheel"]["after"] == 80:
        if not 85 < before["outer"][1] < 274:
            raise SystemExit(f"Wheel was sent outside the active fling: {row}")
    return offsets


def check_contact_release(rows, compare_chromium):
    for style in ("nova", "vega"):
        for mode in ("light", "dark"):
            group = {row["id"]: row for row in rows if (row["style"], row["mode"]) == (style, mode)}
            for source in ("windows", "chromium") if compare_chromium else ("windows",):
                for row in group.values():
                    if row[source]["activations"] or row[source]["inner"] is not None:
                        raise SystemExit(f"Unexpected activation or nested scroll: {row}")
                outcomes = {case: row[source]["outer"][1] for case, row in group.items()}
                for case, direct_pan in (
                    ("opposing-release", 27),
                    ("stationary-final-contact", 42),
                    ("stale-paired-release", 57),
                ):
                    if outcomes[case] != direct_pan:
                        raise SystemExit(f"{source} moved after a quiet release: {group[case]}")
                if not (
                    outcomes["last-contact-faster"] > outcomes["paired-equal-speed"]
                    > outcomes["last-contact-slower"] > 57
                    and outcomes["early-second-lift"] > 57
                ):
                    raise SystemExit(f"{style} {mode} {source} release order differed: {outcomes}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--without-prediction", action="store_true")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--interruptions", action="store_true")
    mode.add_argument("--mixed-wheel", action="store_true")
    mode.add_argument("--sequence", action="store_true")
    mode.add_argument("--sequence-fling", action="store_true")
    args = parser.parse_args()
    fixture_path = (
        "sequence-fling" if args.sequence_fling else "sequence" if args.sequence
        else "wheel" if args.mixed_wheel else "fling"
    )
    fixture = {
        case["id"]: case for case in read(f"tests/fixtures/scroll-area-{fixture_path}-cases.json")
        if ("interrupt" in case) == args.interruptions
    }
    expected = {
        (style, mode, case)
        for style in ("nova", "vega")
        for mode in ("light", "dark")
        for case in fixture
    }
    profile = "-raw" if args.without_prediction else ""
    matrix = (
        "sequence-fling" if args.sequence_fling else "sequence" if args.sequence
        else "mixed-wheel" if args.mixed_wheel
        else "fling-interruptions" if args.interruptions else "fling"
    )
    browser = read(f"artifacts/scroll-area-{matrix}-browser{profile}.json")
    native = by_case(read(f"artifacts/scroll-area-{matrix}-native.json")["reports"])
    reference = by_case(browser["reports"])
    if native.keys() != expected or reference.keys() != expected:
        raise SystemExit("Incomplete Scroll Area fling matrix")

    rows = []
    for key in sorted(expected):
        actual, chromium = native[key], reference[key]
        if actual["dpi"] != 96:
            raise SystemExit(f"Expected the 96 DPI reference display for {key}")
        if actual["initial"] != chromium["initial"]:
            raise SystemExit(f"Initial offsets differ for {key}: {actual['initial']} / {chromium['initial']}")
        row = {
            "style": key[0],
            "mode": key[1],
            "id": key[2],
            "initial": actual["initial"],
            "windows": actual["settled"],
            "chromium": chromium["settled"],
        }
        if args.interruptions:
            for measurement in (actual, chromium):
                check_interruption(measurement, fixture[key[2]])
            row["windows_interruption"] = actual["interruption"]
            row["chromium_interruption"] = chromium["interruption"]
        if args.mixed_wheel:
            spec = fixture[key[2]]
            row["windows"] = check_wheel(actual, spec, native=True, compare_offsets=True)
            row["chromium"] = check_wheel(
                chromium, spec, native=False, compare_offsets=args.without_prediction,
            )
            row["windows_wheel"] = actual["wheel"]
            row["chromium_wheel"] = chromium["wheel"]
        if args.sequence:
            for measurement in (actual, chromium):
                frames = measurement["frames"]
                if len(frames) != len(fixture[key[2]]["frames"]):
                    raise SystemExit(f"Missing contact frames for {key}")
                if frames[-1] != measurement["settled"] or any(frame["activations"] for frame in frames):
                    raise SystemExit(f"Unexpected release motion or activation for {key}: {measurement}")
            row["windows_frames"] = actual["frames"]
            row["chromium_frames"] = chromium["frames"]
        rows.append(row)
    different = sum(row["windows"] != row["chromium"] for row in rows)
    summary = {
        "browser": browser["browser"],
        "dpi": 96,
        "prediction": not args.without_prediction,
        "paths": len(rows),
        "settled_differences": different,
        "reports": rows,
    }
    output = ROOT / f"artifacts/scroll-area-{matrix}-comparison{profile}.json"
    output.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    if args.sequence_fling:
        check_contact_release(rows, compare_chromium=args.without_prediction)
        print(f"{len(rows)} release paths passed the contact checks; {different} different endpoints")
    elif args.sequence:
        matched = sum(row["windows_frames"] == row["chromium_frames"] for row in rows)
        print(f"{matched}/{len(rows)} contact paths matched at every held sample; {different} settled differences")
        if args.without_prediction and (matched != len(rows) or different):
            raise SystemExit("Controlled Chromium and Windows contact paths differ")
    elif args.interruptions:
        print(f"{len(rows)} input paths stopped in both runtimes; {different} different stop positions")
    elif args.mixed_wheel:
        print(f"{len(rows)} mixed wheel paths; {different} settled offset differences")
    else:
        print(f"{len(rows)} input paths, {different} settled differences")
    if args.without_prediction and not (args.interruptions or args.sequence_fling) and different:
        raise SystemExit("Controlled Chromium and Windows fling endpoints differ")


if __name__ == "__main__":
    main()
