"""Capture the real window for every official Navigation Menu indicator profile."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

from evidence_json import write_json

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "artifacts"


def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def profiles(cases):
    grouped = {}
    for case in cases:
        key = (case["style"], case["mode"], case["radius"], case["height"])
        phases = grouped.setdefault(key, {})
        phase = case["phase"]
        if phase not in {"closed", "open"} or phase in phases:
            raise ValueError(f"invalid or repeated phase: {key} / {phase}")
        phases[phase] = case
    if not grouped or any(set(pair) != {"closed", "open"} for pair in grouped.values()):
        raise ValueError("each indicator profile requires both closed and open captures")
    return grouped


def run(exe):
    exe = exe.resolve(strict=True)
    binary = digest(exe)
    source = ROOT / "tests/fixtures/navigation-indicator-browser.json"
    source_hash = digest(source)
    oracle = json.loads(source.read_text(encoding="utf-8"))
    for name, expected in oracle["sources"].items():
        if digest(ROOT / name) != expected:
            raise ValueError(f"official capture input changed: {name}")
    directory = ARTIFACTS / "navigation-indicator"
    directory.mkdir(parents=True, exist_ok=True)
    records = []
    for key, pair in profiles(oracle["cases"]).items():
        style, mode, radius, height = key
        name = f"{style}-{mode}-{radius}-h{height}"
        stem = f"native-navigation-menu-{style}-{mode}"
        raw = ARTIFACTS / f"{stem}-ltr-horizontal.json"
        pngs = {phase: ARTIFACTS / f"{stem}-{scene}.png"
                for phase, scene in [("closed", "closed"), ("open", "keyboard-open")]}
        for path in [raw, *pngs.values()]:
            path.unlink(missing_ok=True)
        env = os.environ.copy()
        env.pop("SHADCN_ANIMATE", None)
        env.update(SHADCN_CAPTURE="1", SHADCN_STYLE=style, SHADCN_MODE=mode,
                   SHADCN_RADIUS=str(radius), SHADCN_INDICATOR_HEIGHT=str(height),
                   SHADCN_DIRECTION="ltr", SHADCN_ORIENTATION="horizontal", SHADCN_EDGE="false")
        log = directory / f"{name}.log"
        with log.open("wb") as output:
            subprocess.run([str(exe)], cwd=ROOT, env=env, stdout=output,
                           stderr=subprocess.STDOUT, timeout=60, check=True)
        states = json.loads(raw.read_text(encoding="utf-8"))
        if not {"closed", "keyboard-open"} <= {state["phase"] for state in states}:
            raise ValueError(f"native scenario did not finish: {name}")
        saved = directory / f"{name}.json"
        shutil.copyfile(raw, saved)
        images = {}
        for phase, png in pngs.items():
            web = ARTIFACTS / pair[phase]["screenshot"]
            own = directory / f"{name}-{phase}.png"
            shutil.copyfile(png, own)
            images[phase] = {
                "browser": {"path": web.name, "sha256": digest(web)},
                "native": {"path": str(own.relative_to(ARTIFACTS)), "sha256": digest(own)},
            }
        records.append({"profile": dict(zip(("style", "mode", "radius", "height"), key)),
                        "states": len(states), "report": saved.name,
                        "report_sha256": digest(saved), "log_sha256": digest(log), "images": images})
        print(f"{len(records)} native indicator profiles captured", flush=True)
    if digest(exe) != binary or digest(source) != source_hash:
        raise ValueError("capture executable or official fixture changed during capture")
    write_json(directory / "evidence.json", {
        "schema": 1, "native_binary_sha256": binary, "oracle_sha256": source_hash,
        "profiles": records,
        "scope": "real native windows and screenshots; geometry and styling have separate Release regressions",
        "raster_parity_complete": False,
    })


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    run(parser.parse_args().exe)
