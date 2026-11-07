"""Freeze official CLDR number data; never patch or fork ICU's formatter."""
import argparse
import base64
import hashlib
import io
import json
import re
import tarfile
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMMIT = "96e54b273d2da4ec6fbad350ba19ff23fa24a588"
SOURCE = f"https://raw.githubusercontent.com/unicode-org/cldr/{COMMIT}/common/main/root.xml"
SOURCE_SHA256 = "7447cc014ec93a1425a2ab51e3d2b5cc48e6865c95350caa0fca36cbebcc93e6"
ARCHIVE_URL = f"https://codeload.github.com/unicode-org/cldr/zip/{COMMIT}"
ARCHIVE_SHA256 = "b40d8a6dc156a1538cf217184d399756f70727cea02ca9a9a99761df353c9156"
NUMBERS_URL = "https://registry.npmjs.org/cldr-numbers-full/-/cldr-numbers-full-49.0.0.tgz"
NUMBERS_INTEGRITY = "sha512-8Ww1u18Sbl7h8UA1tJ7pKFuzV4wKLYHk20wRJE8wewNKS0Ex83DoYawoIrLfzTGWjUt41rjrBRJv9TC3THiznA=="
SUBSET = ROOT / "upstream/cldr/root-number-symbols.xml"
LOCALES = ROOT / "upstream/cldr/number-locales.json"
DIGITS = ROOT / "upstream/cldr/digits.json"
OVERRIDES = ROOT / "upstream/cldr/symbol-overrides.json"
POLICIES = ROOT / "upstream/cldr/locale-policies.json"
GENERATED = ROOT / "src/number_format/data.rs"
MANIFEST = ROOT / "upstream/cldr/manifest.json"
FIELDS = [("decimal", "decimal"), ("group", "group"), ("plus", "plusSign"), ("minus", "minusSign")]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def freeze(archive, numbers):
    assert sha(archive) == ARCHIVE_SHA256, "Pinned official CLDR archive differs"
    assert "sha512-" + base64.b64encode(hashlib.sha512(numbers).digest()).decode() == NUMBERS_INTEGRITY
    with zipfile.ZipFile(io.BytesIO(archive)) as source:
        prefix = f"cldr-{COMMIT}/common/"
        root_data = source.read(prefix + "main/root.xml")
        assert sha(root_data) == SOURCE_SHA256
        root = ET.Element("number-symbols")
        for symbols in ET.fromstring(root_data).findall("numbers/symbols"):
            root.append(symbols)
        ET.indent(root)
        SUBSET.parent.mkdir(parents=True, exist_ok=True)
        SUBSET.write_bytes(ET.tostring(root, encoding="utf-8", xml_declaration=True) + b"\n")
        systems = ET.fromstring(source.read(prefix + "supplemental/numberingSystems.xml"))
        digits = {system.attrib["id"]: system.attrib["digits"]
                  for system in systems.findall("numberingSystems/numberingSystem")
                  if system.attrib["type"] == "numeric"}
        assert all(len(value) == len(set(value)) == 10 for value in digits.values())
        save(DIGITS, dict(sorted(digits.items())))
        overrides = {}
        for path in sorted(source.namelist()):
            if not (path.startswith(prefix + "main/") and path.endswith(".xml")) or path.endswith("/root.xml"):
                continue
            locale = Path(path).stem.replace("_", "-")
            for symbols in ET.fromstring(source.read(path)).findall("numbers/symbols"):
                system = symbols.attrib["numberSystem"]
                if system == "latn":
                    continue  # ICU already contains locale Latin symbols.
                assert symbols.find("alias") is None, (locale, system, "New local alias needs semantic review")
                values = {field: child.text for field, tag in FIELDS
                          for child in symbols.findall(tag) if "alt" not in child.attrib and child.text != "↑↑↑"}
                if values:
                    overrides[f"{locale}/{system}"] = values
        save(OVERRIDES, dict(sorted(overrides.items())))
    # Read archive members directly. No archive path is extracted to the filesystem.
    with tarfile.open(fileobj=io.BytesIO(numbers), mode="r:gz") as package:
        locales = sorted({name.split("/")[2] for name in package.getnames()
                          if re.fullmatch(r"package/main/[^/]+/numbers\.json", name)})
        assert locales, "Official locale index is empty"
        save(LOCALES, locales)
        policies = {}
        for locale in locales:
            numbers = json.load(package.extractfile(f"package/main/{locale}/numbers.json"))["main"][locale]["numbers"]
            def policy(system):
                pattern = numbers[f"decimalFormats-numberSystem-{system}"]["standard"]
                assert re.fullmatch(r"[#0,]+(?:\.[#0]+)?", pattern), pattern
                groups = pattern.split(".")[0].split(",")
                return {
                    "system": system,
                    "symbols": {field: numbers[f"symbols-numberSystem-{system}"][tag] for field, tag in FIELDS},
                    "primary": len(groups[-1]) if len(groups) > 1 else 0,
                    "secondary": len(groups[-2]) if len(groups) > 2 else (len(groups[-1]) if len(groups) > 1 else 0),
                    "min_grouping": int(numbers["minimumGroupingDigits"]),
                }
            policies[locale] = {"default": policy(numbers["defaultNumberingSystem"]), "latin": policy("latn")}
        save(POLICIES, policies)
        (ROOT / "assets/Unicode-CLDR-LICENSE.txt").write_bytes(package.extractfile("package/LICENSE").read())


def rust_string(value):
    return '"' + "".join(f"\\u{{{ord(char):x}}}" if ord(char) >= 128 else json.dumps(char)[1:-1] for char in value) + '"'


def generate():
    symbols = {element.attrib["numberSystem"]: element for element in ET.fromstring(SUBSET.read_bytes())}
    aliases = {}
    for name, element in symbols.items():
        alias = element.find("alias")
        if alias is not None:
            assert alias.attrib["source"] == "locale"
            match = re.fullmatch(r"\.\./symbols\[@numberSystem='([^']+)'\]", alias.attrib["path"])
            assert match, alias.attrib
            aliases[name] = match[1]
    for name in aliases:
        visited = set()
        while name in aliases:
            assert name not in visited, ("cyclic CLDR symbol alias", name)
            visited.add(name)
            name = aliases[name]
        assert name in symbols, ("missing alias target", name)
    digits = json.loads(DIGITS.read_text(encoding="utf-8"))
    assert set(digits).issubset(symbols), "Every numeric system needs a root symbol policy"
    lines = [
        "// Generated by tools/generate_number_symbols.py from Unicode CLDR release-49.",
        f"// Official source revision: {COMMIT}.",
        '#![doc = include_str!("../../assets/Unicode-CLDR-LICENSE.txt")]',
        "use super::symbols::{Policy, RootSymbols, SymbolOverrides, Symbols};",
        "use icu_decimal::provider::GroupingSizes;", "",
        "#[rustfmt::skip]", "pub(super) const ROOT_SYMBOLS: &[(&str, RootSymbols)] = &[",
    ]
    for name, element in sorted(symbols.items()):
        if name in aliases:
            value = f"RootSymbols::Alias({rust_string(aliases[name])})"
        else:
            fields = {child.tag: child.text for child in element}
            value = "RootSymbols::Explicit(Symbols { " + ", ".join(
                f"{field}: {rust_string(fields[source])}" for field, source in FIELDS) + " })"
        lines.append(f"    ({rust_string(name)}, {value}),")
    lines += ["];", "", "#[rustfmt::skip]", "pub(super) const AVAILABLE_LOCALES: &[&str] = &["]
    locales = json.loads(LOCALES.read_text(encoding="utf-8"))
    assert locales == sorted(set(locales)), "Locale index must be sorted and unique"
    lines.extend(f"    {rust_string(locale)}," for locale in locales)
    lines += ["];", "", "#[rustfmt::skip]", "pub(super) const DIGITS: &[(&str, [char; 10])] = &["]
    for system, digits in digits.items():
        assert len(digits) == len(set(digits)) == 10
        chars = ", ".join(f"'\\u{{{ord(char):x}}}'" for char in digits)
        lines.append(f"    ({rust_string(system)}, [{chars}]),")
    lines += ["];", "", "#[rustfmt::skip]", "pub(super) const SYMBOL_OVERRIDES: &[(&str, SymbolOverrides)] = &["]
    for key, values in json.loads(OVERRIDES.read_text(encoding="utf-8")).items():
        fields = ", ".join(f"{field}: " + (f"Some({rust_string(values[field])})" if field in values else "None") for field, _ in FIELDS)
        lines.append(f"    ({rust_string(key)}, SymbolOverrides {{ {fields} }}),")
    lines += ["];", ""]
    policies = json.loads(POLICIES.read_text(encoding="utf-8"))
    distinct = []
    mapping = []
    for locale, entries in policies.items():
        indices = []
        for name in ["default", "latin"]:
            policy = entries[name]
            if policy not in distinct:
                distinct.append(policy)
            indices.append(distinct.index(policy))
        mapping.append((locale, *indices))
    lines += ["#[rustfmt::skip]", "pub(super) const POLICIES: &[Policy] = &["]
    for policy in distinct:
        symbols = ", ".join(f"{field}: {rust_string(policy['symbols'][field])}" for field, _ in FIELDS)
        groups = ", ".join(f"{field}: {policy[field]}" for field in ["primary", "secondary", "min_grouping"])
        lines.append(f"    Policy {{ system: {rust_string(policy['system'])}, symbols: Symbols {{ {symbols} }}, grouping: GroupingSizes {{ {groups} }} }},")
    lines += ["];", "", "#[rustfmt::skip]", "pub(super) const LOCALE_POLICIES: &[(&str, usize, usize)] = &["]
    lines.extend(f"    ({rust_string(locale)}, {default}, {latin})," for locale, default, latin in mapping)
    lines += ["];", ""]
    return "\n".join(lines).encode("utf-8")


def main(check, download, archive):
    if download:
        source = archive.read_bytes() if archive else urllib.request.urlopen(ARCHIVE_URL).read()
        freeze(source, urllib.request.urlopen(NUMBERS_URL).read())
    generated = generate()
    metadata = {
        "version": "49.0.0", "release": "release-49", "commit": COMMIT,
        "source": SOURCE, "source_sha256": SOURCE_SHA256,
        "archive": ARCHIVE_URL, "archive_sha256": ARCHIVE_SHA256,
        "subsets": {path.name: sha(path.read_bytes()) for path in [SUBSET, DIGITS, OVERRIDES, LOCALES, POLICIES]},
        "generated_sha256": sha(generated),
        "license_sha256": sha((ROOT / "assets/Unicode-CLDR-LICENSE.txt").read_bytes()),
        "available_locales": {"source": NUMBERS_URL, "integrity": NUMBERS_INTEGRITY, "path": "package/main/*/numbers.json"},
    }
    if check:
        assert GENERATED.read_bytes() == generated, "Generated CLDR rules are stale"
        assert json.loads(MANIFEST.read_text()) == metadata, "CLDR provenance is stale"
    else:
        GENERATED.parent.mkdir(parents=True, exist_ok=True)
        GENERATED.write_bytes(generated)
        save(MANIFEST, metadata)
    print("CLDR fixed official sources, locale index, digits and symbol overrides verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--download", action="store_true")
    parser.add_argument("--archive", type=Path)
    arguments = parser.parse_args()
    main(arguments.check, arguments.download, arguments.archive)
