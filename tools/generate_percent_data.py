"""Freeze complete default-percent CLDR policies; production never reads an oracle."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import tarfile
import xml.etree.ElementTree as ET
import zipfile
from generate_number_symbols import COMMIT, ARCHIVE_SHA256, NUMBERS_INTEGRITY, rust_string

ROOT = Path(__file__).resolve().parents[1]
SUBSET = ROOT / "upstream/cldr/percent-policies.json"
GENERATED = ROOT / "src/number_format/percent_data.rs"
MANIFEST = ROOT / "upstream/cldr/percent-manifest.json"
FIELDS = {"percent": "percentSign", "nan": "nan", "infinity": "infinity"}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")

def freeze(numbers_archive, source_archive):
    import base64
    data = numbers_archive.read_bytes()
    assert "sha512-" + base64.b64encode(hashlib.sha512(data).digest()).decode() == NUMBERS_INTEGRITY
    source = source_archive.read_bytes()
    assert sha(source) == ARCHIVE_SHA256
    patterns, latin, overrides, roots, specials = {}, {}, {}, {}, {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        for path in sorted(archive.getnames()):
            if not re.fullmatch(r"package/main/[^/]+/numbers\.json", path):
                continue
            locale = path.split("/")[2]
            numbers = json.load(archive.extractfile(path))["main"][locale]["numbers"]
            latin[locale] = {field: numbers["symbols-numberSystem-latn"][tag] for field, tag in FIELDS.items()}
            for key, value in numbers.items():
                if key.startswith("symbols-numberSystem-"):
                    specials[locale + "/" + key.split("numberSystem-")[1]] = {field: value[tag] for field, tag in FIELDS.items()}
                if key.startswith("percentFormats-numberSystem-"):
                    patterns[locale + "/" + key.split("numberSystem-")[1]] = value["standard"]
    with zipfile.ZipFile(io.BytesIO(source)) as archive:
        prefix = f"cldr-{COMMIT}/common/main/"
        for path in sorted(archive.namelist()):
            if not path.startswith(prefix) or not path.endswith(".xml"):
                continue
            locale = Path(path).stem.replace("_", "-")
            for symbols in ET.fromstring(archive.read(path)).findall("numbers/symbols"):
                system = symbols.attrib["numberSystem"]
                alias = symbols.find("alias")
                if locale == "root":
                    if alias is not None:
                        match = re.fullmatch(r"\.\./symbols\[@numberSystem='([^']+)'\]", alias.attrib["path"])
                        assert match and alias.attrib["source"] == "locale"
                        roots[system] = {"alias": match[1]}
                    else:
                        roots[system] = {field: symbols.findtext(tag) for field, tag in FIELDS.items()}
                        assert all(roots[system].values())
                elif system != "latn":
                    assert alias is None, (locale, system)
                    values = {field: child.text for field, tag in FIELDS.items()
                              for child in symbols.findall(tag) if "alt" not in child.attrib and child.text != "↑↑↑"}
                    if values:
                        overrides[locale + "/" + system] = values
    save(SUBSET, {"patterns": patterns, "latin": latin, "specials": specials, "root": dict(sorted(roots.items())),
                  "overrides": dict(sorted(overrides.items()))})

def tokens(text):
    result, literal, quoted = [], "", False
    index = 0
    while index < len(text):
        char = text[index]
        if char == "'":
            if index + 1 < len(text) and text[index + 1] == "'":
                literal += "'"
                index += 2
                continue
            quoted = not quoted
        elif not quoted and char in "%-":
            if literal:
                result.append(("Literal", literal))
                literal = ""
            result.append(("Percent" if char == "%" else "Minus", None))
        else:
            literal += char
        index += 1
    assert not quoted
    if literal:
        result.append(("Literal", literal))
    return result

def split_pattern(pattern):
    # CLDR standard percent numeric sections use #,0 only; other sections are affixes.
    match = re.fullmatch(r"(.*?)([#0,]+)([^#0,]*)", pattern)
    assert match, pattern
    prefix, number, suffix = match.groups()
    groups = number.split(",")
    return tokens(prefix), tokens(suffix), len(groups[-1]) if len(groups) > 1 else 0, len(groups[-2]) if len(groups) > 2 else (len(groups[-1]) if len(groups) > 1 else 0)

def generate():
    data = json.loads(SUBSET.read_text(encoding="utf-8"))
    lines = ["// Generated from official Unicode CLDR 49. Do not edit.",
             '#![doc = include_str!("../../assets/Unicode-CLDR-LICENSE.txt")]',
             "use super::percent::{Affix, Pattern, RootSpecials, SpecialOverride, Specials};", ""]
    def rust_tokens(values):
        return "&[" + ", ".join("Affix::"+kind+(f"({rust_string(value)})" if value is not None else "") for kind, value in values) + "]"
    patterns = sorted(set(data["patterns"].values()))
    lines += ["#[rustfmt::skip]", "pub(super) const PATTERNS: &[Pattern] = &["]
    for text in patterns:
        parts = text.split(";")
        pos, suffix, primary, secondary = split_pattern(parts[0])
        if len(parts) == 2:
            neg, neg_suffix, p, s = split_pattern(parts[1])
            assert (primary, secondary) == (p, s)
        else:
            assert len(parts) == 1
            neg, neg_suffix = [("Minus", None)] + pos, suffix
        lines.append(f"    Pattern {{ positive: ({rust_tokens(pos)}, {rust_tokens(suffix)}), negative: ({rust_tokens(neg)}, {rust_tokens(neg_suffix)}), primary: {primary}, secondary: {secondary} }},")
    lines += ["];", "#[rustfmt::skip]", "pub(super) const LOCALE_PATTERNS: &[(&str, usize)] = &["]
    lines.extend(f"    ({rust_string(key)}, {patterns.index(text)})," for key, text in sorted(data["patterns"].items()))
    lines += ["];", "#[rustfmt::skip]", "pub(super) const LATIN_SPECIALS: &[(&str, Specials)] = &["]
    def fields(values):
        return ", ".join(f"{field}: {rust_string(values[field])}" for field in FIELDS)
    for locale, values in sorted(data["latin"].items()):
        lines.append(f"    ({rust_string(locale)}, Specials {{ {fields(values)} }}),")
    lines += ["];", "#[rustfmt::skip]", "pub(super) const LOCALE_SPECIALS: &[(&str, Specials)] = &["]
    for key, values in sorted(data["specials"].items()):
        lines.append(f"    ({rust_string(key)}, Specials {{ {fields(values)} }}),")
    lines += ["];", "#[rustfmt::skip]", "pub(super) const ROOT_SPECIALS: &[(&str, RootSpecials)] = &["]
    for system, values in data["root"].items():
        value = f'RootSpecials::Alias({rust_string(values["alias"])})' if "alias" in values else "RootSpecials::Explicit(Specials { "+fields(values)+" })"
        lines.append(f"    ({rust_string(system)}, {value}),")
    lines += ["];", "#[rustfmt::skip]", "pub(super) const SPECIAL_OVERRIDES: &[(&str, SpecialOverride)] = &["]
    for key, values in data["overrides"].items():
        value = ", ".join(field + ": " + (f"Some({rust_string(values[field])})" if field in values else "None") for field in FIELDS)
        lines.append(f"    ({rust_string(key)}, SpecialOverride {{ {value} }}),")
    lines += ["];", ""]
    return "\n".join(lines).encode("utf-8")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--numbers", type=Path)
    parser.add_argument("--source-archive", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.numbers or args.source_archive:
        assert args.numbers and args.source_archive
        freeze(args.numbers, args.source_archive)
    generated = generate()
    metadata = {"version": "49.0.0", "commit": COMMIT, "source_archive_sha256": ARCHIVE_SHA256,
                "numbers_integrity": NUMBERS_INTEGRITY, "subset_sha256": sha(SUBSET.read_bytes()),
                "generator_sha256": sha(Path(__file__).read_bytes()), "generated_sha256": sha(generated)}
    if args.check:
        assert GENERATED.read_bytes() == generated
        assert json.loads(MANIFEST.read_text(encoding="utf-8")) == metadata
    else:
        GENERATED.write_bytes(generated)
        save(MANIFEST, metadata)
    print(json.dumps({"percent_patterns": len(set(json.loads(SUBSET.read_text(encoding="utf-8"))["patterns"].values())),
                      "source_archive_sha256": ARCHIVE_SHA256}))
if __name__ == "__main__":
    main()
