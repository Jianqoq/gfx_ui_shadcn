"""Independent Decimal/official-CLDR oracle; never imports the native implementation."""
import argparse
import base64
from decimal import Decimal, ROUND_HALF_UP, localcontext
import hashlib
import io
import json
from pathlib import Path
import re
import struct
import tarfile
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
URL = "https://registry.npmjs.org/cldr-numbers-full/-/cldr-numbers-full-49.0.0.tgz"
INTEGRITY = "sha512-8Ww1u18Sbl7h8UA1tJ7pKFuzV4wKLYHk20wRJE8wewNKS0Ex83DoYawoIrLfzTGWjUt41rjrBRJv9TC3THiznA=="
VALUES = [-1234567.8915, -0.0, 0.0, 0.0005, 1.2345, 1234.5, 1234567.8915, 1e21]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def format_decimal(value, numbers, digits):
    system = numbers["defaultNumberingSystem"]
    pattern = numbers[f"decimalFormats-numberSystem-{system}"]["standard"]
    assert re.fullmatch(r"[#0,]+(?:\.[#0]+)?", pattern), pattern
    symbols = numbers[f"symbols-numberSystem-{system}"]
    integer_pattern = pattern.split(".")[0].split(",")
    primary = len(integer_pattern[-1]) if len(integer_pattern) > 1 else 0
    secondary = len(integer_pattern[-2]) if len(integer_pattern) > 2 else primary
    minimum_group = int(numbers["minimumGroupingDigits"])
    with localcontext() as context:
        context.prec = 1000
        number = Decimal(str(value)).quantize(Decimal("0.001"), rounding=ROUND_HALF_UP)
        negative = number.is_signed()
        integer, fraction = format(number.copy_abs(), "f").split(".")
    fraction = fraction.rstrip("0")
    if primary and len(integer) >= primary + minimum_group:
        groups = [integer[-primary:]]
        integer = integer[:-primary]
        while integer:
            groups.append(integer[-secondary:])
            integer = integer[:-secondary]
        integer = symbols["group"].join(reversed(groups))
    text = integer + (symbols["decimal"] + fraction if fraction else "")
    if negative:
        text = symbols["minusSign"] + text
    return text.translate(str.maketrans("0123456789", digits[system]))


def main(archive, check, source_archive):
    data = archive.read_bytes() if archive else urllib.request.urlopen(URL).read()
    assert "sha512-" + base64.b64encode(hashlib.sha512(data).digest()).decode() == INTEGRITY
    digits = json.loads((ROOT / "upstream/cldr/digits.json").read_text(encoding="utf-8"))
    reports = []
    locale_numbers = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as source:
        for path in sorted(source.getnames()):
            if not re.fullmatch(r"package/main/[^/]+/numbers\.json", path):
                continue
            locale = path.split("/")[2]
            raw = source.extractfile(path).read()
            numbers = json.loads(raw)["main"][locale]["numbers"]
            locale_numbers[locale] = numbers
            reports.append({"locale": locale, "source_sha256": hashlib.sha256(raw).hexdigest(),
                "values": [{"bits": struct.pack(">d", value).hex(), "text": format_decimal(value, numbers, digits)} for value in VALUES]})
    cldr_source = source_archive.read_bytes()
    source_sha = hashlib.sha256(cldr_source).hexdigest()
    assert source_sha == "b40d8a6dc156a1538cf217184d399756f70727cea02ca9a9a99761df353c9156"
    with zipfile.ZipFile(io.BytesIO(cldr_source)) as source:
        prefix = "cldr-96e54b273d2da4ec6fbad350ba19ff23fa24a588/common/supplemental/"
        likely = {item.attrib["from"].replace("_", "-"): item.attrib["to"].replace("_", "-")
                  for item in ET.fromstring(source.read(prefix + "likelySubtags.xml")).findall("likelySubtags/likelySubtag")}
        parents = {locale.replace("_", "-"): item.attrib["parent"].replace("_", "-")
                   for section in ET.fromstring(source.read(prefix + "supplementalData.xml")).findall("parentLocales")
                   if "component" not in section.attrib
                   for item in section.findall("parentLocale") for locale in item.attrib["locales"].split()}
    def ancestry(locale):
        parts = locale.split("-")
        language = parts[0]
        script = next((part for part in parts[1:] if len(part) == 4 and part.isalpha()), None)
        region = next((part for part in parts[1:] if len(part) == 2 or part.isdigit()), None)
        default = likely[language].split("-")[1]
        selected = script or likely.get(language + "-" + (region or ""), likely[language]).split("-")[1]
        current = "-".join([language] + ([selected] if selected != default else []) + ([region] if region else []))
        result = []
        while current != "root":
            result.append(current)
            current = parents.get(current, current.rsplit("-", 1)[0] if "-" in current else "root")
        return result

    # The browser oracle supplies only input tags, never expected formatted strings.
    browser = json.loads((ROOT / "tests/fixtures/number-defaults-browser.json").read_text(encoding="utf-8"))
    root_symbols = {item.attrib["numberSystem"]: item
                    for item in ET.fromstring((ROOT / "upstream/cldr/root-number-symbols.xml").read_bytes())}
    overrides = json.loads((ROOT / "upstream/cldr/symbol-overrides.json").read_text(encoding="utf-8"))
    for case in browser["reports"]:
        tag = case["locale"]
        if not isinstance(tag, str) or "-u-nu-" not in tag:
            continue
        locale, system = tag.split("-u-nu-")
        if system not in digits:
            continue
        chain = ancestry(locale)
        numbers = next(locale_numbers[parent] for parent in chain if parent in locale_numbers)
        symbol_rule = root_symbols[system]
        if f"symbols-numberSystem-{system}" in numbers:
            symbols = dict(numbers[f"symbols-numberSystem-{system}"])
        elif symbol_rule.find("alias") is not None:
            symbols = dict(numbers["symbols-numberSystem-latn"])
        else:
            symbols = {item.tag: item.text for item in symbol_rule}
        for ancestor in reversed(chain):
            key = ancestor + "/" + system
            for field, value in overrides.get(key, {}).items():
                symbols[{"decimal": "decimal", "group": "group", "minus": "minusSign", "plus": "plusSign"}[field]] = value
        selected = dict(numbers)
        selected["defaultNumberingSystem"] = system
        selected[f"symbols-numberSystem-{system}"] = symbols
        selected.setdefault(f"decimalFormats-numberSystem-{system}", numbers["decimalFormats-numberSystem-latn"])
        reports.append({"locale": tag, "values": [
            {"bits": struct.pack(">d", value).hex(), "text": format_decimal(value, selected, digits)}
            for value in VALUES]})
    result = {"source": URL, "integrity": INTEGRITY, "generator_sha256": sha(Path(__file__)),
              "digits_sha256": sha(ROOT / "upstream/cldr/digits.json"),
              "symbols_sha256": sha(ROOT / "upstream/cldr/root-number-symbols.xml"),
              "overrides_sha256": sha(ROOT / "upstream/cldr/symbol-overrides.json"),
              "browser_inputs_sha256": sha(ROOT / "tests/fixtures/number-defaults-browser.json"),
              "source_archive_sha256": source_sha,
              "reports": reports}
    output = ROOT / "tests/fixtures/number-defaults-cldr.json"
    text = json.dumps(result, indent=2, ensure_ascii=False) + "\n"
    if check:
        assert output.read_text(encoding="utf-8") == text, "Independent CLDR number oracle is stale"
    else:
        output.write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(reports)} official CLDR locales / {len(reports) * len(VALUES)} independent Decimal expectations")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--source-archive", type=Path, default=ROOT / "artifacts/cldr-49-source.zip")
    arguments = parser.parse_args()
    main(arguments.archive, arguments.check, arguments.source_archive)
