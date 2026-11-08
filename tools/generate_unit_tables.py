"""Bake all resolved CLDR unit forms. Runtime data is independent of the browser oracle."""
import argparse, base64, hashlib, io, json, re, tarfile, zipfile, unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path
from cldr_oracle import COMMIT, ARCHIVE_SHA256
ROOT=Path(__file__).resolve().parents[1]
INTEGRITY="sha512-mN0hQU8m8PGUxBfkEexMJDu1jOFPtu7yArCA8SSOKmmiYj05f1OwxzpkzXt7l9/yzfF2xKZM64m/JmMM8bhhxg=="
SIMPLE=sorted("""acre bit byte celsius centimeter day degree fahrenheit fluid-ounce foot gallon gigabit gigabyte gram hectare hour inch kilobit kilobyte kilogram kilometer liter megabit megabyte meter microsecond mile mile-scandinavian milliliter millimeter millisecond minute month nanosecond ounce percent petabyte pound second stone terabit terabyte week yard year""".split())
CATEGORIES=["zero","one","two","few","many","other"]
WIDTHS=["short","narrow","long"]
def rust_literal(value):
    return "".join("\\u{"+format(ord(char),"x")+"}" if unicodedata.category(char)=="Cf" else char
                   for char in json.dumps(value,ensure_ascii=False))
def load(archive,source):
    raw=Path(archive).read_bytes()
    assert "sha512-"+base64.b64encode(hashlib.sha512(raw).digest()).decode()==INTEGRITY
    locales={}
    with tarfile.open(fileobj=io.BytesIO(raw),mode="r:gz") as tar:
        for path in tar.getnames():
            if re.fullmatch(r"package/main/[^/]+/units\.json",path):
                loc=path.split("/")[2];locales[loc]=json.load(tar.extractfile(path))["main"][loc]["units"]
    raw=Path(source).read_bytes();assert hashlib.sha256(raw).hexdigest()==ARCHIVE_SHA256
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        xml=ET.fromstring(archive.read(f"cldr-{COMMIT}/common/supplemental/grammaticalFeatures.xml"))
        plural_xml=ET.fromstring(archive.read(f"cldr-{COMMIT}/common/supplemental/plurals.xml"))
        rules=[(row.text or "").split("@",1)[0] for row in plural_xml.findall(".//pluralRule")]
        # Native bounded operands preserve comparisons and modulo for this entire rule set.
        assert all(int(value)<10**18 for rule in rules for value in re.findall(r"\d+",rule))
        assert all(10**18 % int(modulus)==0 for rule in rules for modulus in re.findall(r"% (\d+)",rule))
    cases={}
    for rule in xml.findall(".//grammaticalDerivations"):
        for item in rule.findall("deriveComponent"):
            if item.get("feature")=="case" and item.get("structure")=="per":
                assert item.get("value0")=="compound"
                for locale in rule.get("locales").split():cases[locale.replace("_","-")]=item.get("value1")
    return locales,cases

def generate(archive,source):
    locales,cases=load(archive,source)
    def sanctioned(name):
        parts=name.split("-per-")
        return len(parts) in (1,2) and all(part in SIMPLE for part in parts)
    keys={key:key.split("-",1)[1] for key in locales["en"]["short"] if "-" in key and sanctioned(key.split("-",1)[1])}
    names=sorted(keys.values());assert len(names)==len(set(names));assert set(SIMPLE)<=set(names)
    records=[];record_ids={};sets=[];set_ids={};rows=[]
    for locale,units in sorted(locales.items()):
        case=next((cases[part] for part in [locale,locale.split("-")[0],"root"] if part in cases))
        widths=[]
        for width in WIDTHS:
            values=units[width];by_name={}
            for key,name in keys.items():
                item=values[key];other=item["unitPattern-count-other"]
                forms=tuple(item.get("unitPattern-count-"+category,other) for category in CATEGORIES)
                one=item.get(case+"-count-one",item.get("unitPattern-count-one",other))
                denominator=one.replace("{0}","").strip()
                per=item.get("perUnitPattern")
                record=(*forms,per,denominator)
                # Units patterns use SimpleFormatter: apostrophes are literal unless quoting braces.
                assert all(not re.search(r"'[{}]",value) for value in record if value is not None),record
                assert all(set(re.findall(r"\{[^}]*\}",value))<={"{0}"} for value in record if value is not None)
                if record not in record_ids:record_ids[record]=len(records);records.append(record)
                by_name[name]=record_ids[record]
            unit_set=tuple(by_name[name] for name in names)
            if unit_set not in set_ids:set_ids[unit_set]=len(sets);sets.append(unit_set)
            per=values["per"]["compoundUnitPattern"];assert sorted(re.findall(r"\{[^}]*\}",per))==["{0}","{1}"]
            widths.append((set_ids[unit_set],per))
        rows.append((locale,widths))
    q=rust_literal
    text="// Generated from hash-verified CLDR 49; regenerate with tools/generate_unit_tables.py.\nuse super::Record;\n"
    text+="#[rustfmt::skip]\npub(super) const SIMPLE: &[&str] = &["+ ",".join(map(q,SIMPLE))+"];\n"
    text+="#[rustfmt::skip]\npub(super) const NAMES: &[&str] = &["+ ",".join(map(q,names))+"];\n"
    text+="#[rustfmt::skip]\npub(super) const RECORDS: &[Record] = &[\n"
    for *forms,per,denom in records:
        text+="Record{forms:["+ ",".join(map(q,forms))+"],per:"+("None" if per is None else "Some("+q(per)+")")+",denominator:"+q(denom)+"},\n"
    text+="];\n"
    text+="#[rustfmt::skip]\npub(super) const SETS: &[[u32; "+str(len(names))+"]] = &[\n"
    text+="".join("["+",".join(map(str,row))+"],\n" for row in sets)+"];\n"
    text+="#[rustfmt::skip]\npub(super) const LOCALES: &[(&str, [(usize, &str); 3])] = &[\n"
    text+="".join("("+q(loc)+",["+",".join("("+str(index)+","+q(per)+")" for index,per in widths)+"]),\n" for loc,widths in rows)+"];\n"
    return text,{"locales":len(rows),"simple_units":len(SIMPLE),"precomposed_units":len(names)-len(SIMPLE),"patterns":len(records),"sets":len(sets)}

def main():
    parser=argparse.ArgumentParser();parser.add_argument("--units",type=Path,required=True);parser.add_argument("--source-archive",type=Path,required=True);parser.add_argument("--check",action="store_true");args=parser.parse_args()
    text,counts=generate(args.units,args.source_archive);path=ROOT/"src/number_format/unit/data.rs"
    receipt={"cldr":"49.0.0","units_package":"cldr-units-full","units_integrity":INTEGRITY,"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,
             "generator":"tools/generate_unit_tables.py","generator_sha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             "asset":"src/number_format/unit/data.rs","sha256":hashlib.sha256(text.encode()).hexdigest(),"counts":counts,
             "plural_operand_contract":"all literals < 10^18; every modulo divides 10^18"}
    provenance=ROOT/"upstream/cldr/unit-data.json";encoded=json.dumps(receipt,indent=2)+"\n"
    if args.check:
        assert path.read_text(encoding="utf-8")==text
        assert provenance.read_text(encoding="utf-8")==encoded
    else:
        # Do not touch an identical compiled input during evidence-only regeneration.
        if not path.exists() or path.read_text(encoding="utf-8")!=text:
            path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text,encoding="utf-8",newline="\n")
        provenance.write_text(encoded,encoding="utf-8",newline="\n")
    print(json.dumps(counts))
if __name__=="__main__":main()
