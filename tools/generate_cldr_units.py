"""Independent unit oracle: exact Python Decimal and raw resolved CLDR, never Rust tables."""
import argparse,base64,hashlib,io,json,re,tarfile,zipfile
import xml.etree.ElementTree as ET
from decimal import Decimal,localcontext
from pathlib import Path
from generate_cldr_currency import Currencies
from generate_cldr_number_options import FormatError,resolve,numeric,format_value
from cldr_oracle import COMMIT,ARCHIVE_SHA256
ROOT=Path(__file__).resolve().parents[1]
INTEGRITY="sha512-mN0hQU8m8PGUxBfkEexMJDu1jOFPtu7yArCA8SSOKmmiYj05f1OwxzpkzXt7l9/yzfF2xKZM64m/JmMM8bhhxg=="
SIMPLE=set("acre bit byte celsius centimeter day degree fahrenheit fluid-ounce foot gallon gigabit gigabyte gram hectare hour inch kilobit kilobyte kilogram kilometer liter megabit megabyte meter microsecond mile mile-scandinavian milliliter millimeter millisecond minute month nanosecond ounce percent petabyte pound second stone terabit terabyte week yard year".split())
class Units(Currencies):
    def __init__(self,numbers,source,units):
        super().__init__(numbers,source);self.units={};self.cases={}
        raw=Path(units).read_bytes()
        assert "sha512-"+base64.b64encode(hashlib.sha512(raw).digest()).decode()==INTEGRITY
        with tarfile.open(fileobj=io.BytesIO(raw),mode="r:gz") as archive:
            for path in archive.getnames():
                if re.fullmatch(r"package/main/[^/]+/units\.json",path):
                    locale=path.split("/")[2];self.units[locale]=json.load(archive.extractfile(path))["main"][locale]["units"]
        with zipfile.ZipFile(source) as archive:
            xml=ET.fromstring(archive.read(f"cldr-{COMMIT}/common/supplemental/grammaticalFeatures.xml"))
        for derivation in xml.findall(".//grammaticalDerivations"):
            for item in derivation:
                if item.get("feature")=="case" and item.get("structure")=="per":
                    for locale in derivation.get("locales").split():self.cases[locale.replace("_","-")]=item.get("value1")
    def evaluate(self,raw,options,tag):
        if raw is None:return ""
        try:
            unit=options.get("unit")
            if unit is not None and (not isinstance(unit,str) or len(unit.split("-per-")) not in (1,2) or not all(s in SIMPLE for s in unit.split("-per-"))):raise FormatError("RangeError")
            if options.get("style")=="unit" and unit is None:raise FormatError("TypeError")
            if "currency" in options and not re.fullmatch(r"[A-Za-z]{3}",options["currency"]):raise FormatError("RangeError")
            policy=resolve(options)
        except FormatError as e:return {"error":str(e)}
        cldr=self.lookup(tag,options.get("numberingSystem"),"decimal")
        number=format_value(raw,options,cldr)
        if options.get("style")!="unit":return number
        ancestry=self.ancestry(tag.split("-u-",1)[0])
        locale=next(name for name in ancestry if name in self.units)
        values=self.units[locale][options.get("unitDisplay","short")]
        by_name={name.split("-",1)[1]:entry for name,entry in values.items() if "-" in name}
        if raw in ("NaN","Infinity","-Infinity"):rounded=None
        else:
            with localcontext() as context:
                context.prec=1000;rounded=numeric(Decimal(raw),policy,options)[0]
        category=self.category(rounded,ancestry)
        def pattern(entry):return entry.get("unitPattern-count-"+category,entry["unitPattern-count-other"])
        if unit in by_name:return pattern(by_name[unit]).replace("{0}",number)
        numerator,denominator=unit.split("-per-");secondary=by_name[denominator]
        if "perUnitPattern" in secondary:trail=secondary["perUnitPattern"]
        else:
            case=next(self.cases[name] for name in ancestry+["root"] if name in self.cases)
            one=secondary.get(case+"-count-one",secondary.get("unitPattern-count-one",secondary["unitPattern-count-other"]))
            trail=values["per"]["compoundUnitPattern"].replace("{1}",one.replace("{0}","").strip())
        return trail.replace("{0}",pattern(by_name[numerator])).replace("{0}",number)
def main():
    p=argparse.ArgumentParser();p.add_argument("--numbers",type=Path,required=True);p.add_argument("--source-archive",type=Path,required=True);p.add_argument("--units",type=Path,required=True);p.add_argument("--check",action="store_true");args=p.parse_args()
    data=Units(args.numbers,args.source_archive,args.units)
    browser_path=ROOT/"tests/fixtures/number-unit-browser.json";browser=json.loads(browser_path.read_text(encoding="utf-8"))
    reports=[{"values":[data.evaluate(raw,row["options"],row["locale"]) for raw in browser["input_decimal"]]} for row in browser["reports"]]
    sha=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
    result={"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,"units_integrity":INTEGRITY,"browser_sha256":sha(browser_path),"generator_sha256":sha(Path(__file__)),"loader_sha256":sha(ROOT/"tools/cldr_oracle.py"),"numeric_sha256":sha(ROOT/"tools/generate_cldr_number_options.py"),"plural_sha256":sha(ROOT/"tools/generate_cldr_currency.py"),"plural_helper_sha256":sha(ROOT/"tools/cldr_plurals.py"),"reports":reports}
    text=json.dumps(result,ensure_ascii=False,indent=2)+"\n";path=ROOT/"tests/fixtures/number-unit-cldr.json"
    if args.check:assert path.read_text(encoding="utf-8")==text
    else:path.write_text(text,encoding="utf-8",newline="\n")
    differences=sum(a!=b for row,report in zip(browser["reports"],reports) for a,b in zip(row["values"],report["values"]))
    print(json.dumps({"configs":len(reports),"values":len(reports)*len(browser["input_bits"]),"browser_differences":differences}))
if __name__=="__main__":main()
