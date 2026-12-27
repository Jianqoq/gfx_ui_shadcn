"""Build separate distribution notices for the component library and the source installer."""
import argparse
import json
import re
import subprocess
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIBRARY_OUTPUT = ROOT / "licenses/rust-dependencies.txt"
CLI_OUTPUT = ROOT / "cli/THIRD_PARTY_NOTICES.txt"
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


def locked_packages():
    metadata = json.loads(cargo("metadata", "--format-version", "1", "--all-features"))
    packages = {}
    for pkg in metadata["packages"]:
        key = f"{pkg['name']} {pkg['version']}"
        if key in packages:
            raise ValueError(f"Review ambiguous package {key}")
        packages[key] = pkg
    return packages


def active_packages(packages, root, targets):
    selected = set()
    for target, feature in targets:
        graph = cargo(
            "tree", "-p", root, "--target", target,
            *(["--features", feature] if feature else []),
            "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}",
        )
        for label in graph.splitlines():
            name, version = label.split()[:2]
            if name != root:
                selected.add(f"{name} {version.removeprefix('v')}")
    return {key: packages[key] for key in sorted(selected)}


def additional_terms(key, pkg, sdk, packages):
    folder = Path(pkg["manifest_path"]).parent
    expression = pkg["license"]
    if expression == "(MIT OR Apache-2.0) AND Unicode-3.0":
        # The data license remains mandatory whichever code license is chosen.
        yield folder / "LICENSE-UNICODE"
        if (folder / "COPYRIGHT").is_file():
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


def render(packages, sdk, heading, base=""):
    # The SDK notices cover its own locked versions. A consuming workspace
    # can resolve different versions, so compare complete package labels.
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
    sections = [heading]
    for body, names in sorted(groups.items(), key=lambda pair: (sorted(pair[1]), pair[0])):
        sections.append("\n".join(sorted(names)) + "\n\n" + body)
    if base:
        sections.append(base)
    return ("\n\n" + "=" * 72 + "\n\n").join(sections) + "\n"


def generate():
    packages = locked_packages()
    library = active_packages(packages, "gfx_ui_shadcn", TARGETS)
    ui, = [p for p in library.values() if p["name"] == "gfx_ui"]
    sdk = Path(ui["manifest_path"]).parent
    heading = (
        "gfx_ui_shadcn native library dependencies\n\n"
        "The component lockfile adds the following packages or versions to the\n"
        "SDK notices reproduced below. This covers the union of Windows x64\n"
        "(DX12, Vulkan) and macOS (Apple silicon, Intel, Metal) builds.\n"
        "Keep LICENSE, LICENSE-MIT, LICENSE-APACHE, licenses/ and assets/*.txt\n"
        "with the distributed components. Applications may resolve other versions."
    )
    yield LIBRARY_OUTPUT, render(library, sdk, heading, read(sdk / "THIRD_PARTY_NOTICES.txt"))

    # The installer is a separate binary. Its CLI-only crates never enter a
    # consumer's generated source tree. Include platform-specific runtime edges.
    cli = active_packages(packages, "cargo-gfx-ui-shadcn", [("all", None)])
    yield CLI_OUTPUT, render(cli, sdk, "cargo-gfx-ui-shadcn executable dependencies")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for output, result in generate():
        if args.check:
            if not output.exists() or output.read_text(encoding="utf-8") != result:
                raise SystemExit(f"Stale {output.name}. Run python tools/dependency_notices.py")
        else:
            output.write_text(result, encoding="utf-8", newline="\n")
