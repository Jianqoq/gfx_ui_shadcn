"""Build notices for the native library from its own lockfile and its pinned SDK."""
import argparse
import json
import re
import subprocess
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "licenses/rust-dependencies.txt"
TARGETS = (
    ("x86_64-pc-windows-msvc", "dx12"),
    ("x86_64-pc-windows-msvc", "vulkan"),
    ("aarch64-apple-darwin", "metal"),
    ("x86_64-apple-darwin", "metal"),
)


def cargo(command, *args):
    return subprocess.check_output(
        ["cargo", command, "--locked", "--offline", *args], cwd=ROOT, encoding="utf-8"
    )


def read(path):
    return "\n".join(line.rstrip() for line in path.read_text(encoding="utf-8").splitlines()).strip()


def active_packages():
    metadata = json.loads(cargo("metadata", "--format-version", "1", "--all-features"))
    packages = {}
    for pkg in metadata["packages"]:
        key = f"{pkg['name']} {pkg['version']}"
        if key in packages:
            raise ValueError(f"Review ambiguous package {key}")
        packages[key] = pkg
    selected = set()
    for target, feature in TARGETS:
        graph = cargo(
            "tree", "-p", "gfx_ui_shadcn", "--target", target, "--features", feature,
            "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}",
        )
        for label in graph.splitlines():
            name, version = label.split()[:2]
            if name != "gfx_ui_shadcn":
                selected.add(f"{name} {version.removeprefix('v')}")
    return {key: packages[key] for key in sorted(selected)}


def additional_terms(key, pkg, sdk, packages):
    folder = Path(pkg["manifest_path"]).parent
    expression = pkg["license"]
    if key == "unicode-properties 0.1.5" and expression == "(MIT OR Apache-2.0) AND Unicode-3.0":
        yield folder / "LICENSE-UNICODE"
        yield folder / "COPYRIGHT"
        expression = "Apache-2.0"
    if key == "glam 0.33.12":
        yield folder / "ATTRIBUTION.md"
    elif pkg["name"] == "glam":
        raise ValueError(f"Review attribution in {key}")
    if not expression or not re.fullmatch(r"[\w.+-]+(?:(?: OR |/)[\w.+-]+)*", expression):
        raise ValueError(f"Review {key} terms: {expression}")
    choices = re.split(" OR |/", expression)
    if "Apache-2.0" in choices:
        yield ROOT / "LICENSE-APACHE"
    elif key in {"objc2 0.5.3", "objc2 0.6.5"}:
        yield sdk / "third_party_licenses/objc2.txt"
    elif key == "clipboard-win 5.4.3":
        yield sdk / "third_party_licenses/boost.txt"
    elif key == "pulp-wasm-simd-flag 0.1.1":
        # The two packages share one repository, revision and license. Only
        # the main crate ships the license file in its archive.
        pulp = Path(packages["pulp 0.22.3"]["manifest_path"]).parent
        if read_revision(folder) != read_revision(pulp):
            raise ValueError("Review the pulp feature crate license")
        yield pulp / "LICENSE"
    elif "MIT" in choices and (folder / "LICENSE-MIT").is_file():
        yield folder / "LICENSE-MIT"
    elif expression in {"MIT", "Unicode-3.0", "BSD-3-Clause", "BSL-1.0"}:
        yield next((p for p in (folder / "LICENSE", folder / "LICENSE.md") if p.is_file()))
    else:
        raise ValueError(f"Review the license file for {key}")
    for path in sorted(folder.glob("NOTICE*")):
        if path.is_file():
            yield path


def read_revision(folder):
    return json.loads(read(folder / ".cargo_vcs_info.json"))["git"]["sha1"]


def generate():
    packages = active_packages()
    ui, = [p for p in packages.values() if p["name"] == "gfx_ui"]
    sdk = Path(ui["manifest_path"]).parent
    # Cargo resolves the application's graph independently. The SDK's own
    # notices cover its locked versions, not necessarily those in this build.
    base = read(sdk / "THIRD_PARTY_NOTICES.txt")
    covered = set(base.splitlines())
    groups = defaultdict(set)
    for key, pkg in packages.items():
        label = key
        if pkg["source"].startswith("git+"):
            label += " @ " + pkg["source"].split("#")[-1]
        if label in covered:
            continue
        for path in additional_terms(key, pkg, sdk, packages):
            groups[read(path)].add(label)
    sections = [
        "gfx_ui_shadcn native library dependencies\n\n"
        "The component lockfile adds the following packages or versions to the\n"
        "SDK notices reproduced below. This covers the union of Windows x64\n"
        "(DX12, Vulkan) and macOS (Apple silicon, Intel, Metal) builds.\n"
        "Keep LICENSE, LICENSE-MIT, LICENSE-APACHE, licenses/ and assets/*.txt\n"
        "with the distributed components. Applications may resolve other versions."
    ]
    for body, names in sorted(groups.items(), key=lambda pair: (sorted(pair[1]), pair[0])):
        sections.append("\n".join(sorted(names)) + "\n\n" + body)
    sections.append(base)
    return ("\n\n" + "=" * 72 + "\n\n").join(sections) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    result = generate()
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_text(encoding="utf-8") != result:
            raise SystemExit("Run python tools/dependency_notices.py to refresh the notices")
    else:
        OUTPUT.write_text(result, encoding="utf-8", newline="\n")
