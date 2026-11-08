"""Complete decimal grouping patterns for each resolved CLDR locale and numbering system."""
import argparse, base64, hashlib, io, json, re, tarfile
from pathlib import Path
from generate_number_symbols import NUMBERS_INTEGRITY
ROOT=Path(__file__).resolve().parents[1]
def generate(path):
    archive=Path(path).read_bytes()
    assert "sha512-"+base64.b64encode(hashlib.sha512(archive).digest()).decode()==NUMBERS_INTEGRITY
    rows=[]
    with tarfile.open(fileobj=io.BytesIO(archive),mode="r:gz") as source:
        for name in source.getnames():
            if not re.fullmatch(r"package/main/[^/]+/numbers\.json",name):continue
            locale=name.split("/")[2];data=json.load(source.extractfile(name))["main"][locale]["numbers"]
            patterns={key.removeprefix("decimalFormats-numberSystem-"):record["standard"] for key,record in data.items()
                      if key.startswith("decimalFormats-numberSystem-") and isinstance(record.get("standard"),str) and record["standard"]}
            patterns[""]=patterns.get(data["defaultNumberingSystem"],patterns["latn"])
            for system,pattern in patterns.items():
                number=re.search(r"[#0][#0,.]*",pattern.split(";")[0]).group().split(".")[0].split(",")
                primary,secondary=(len(number[-1]),len(number[-2]) if len(number)>2 else len(number[-1])) if len(number)>1 else (0,0)
                rows.append((locale,system,primary,secondary))
    text="// Generated from all resolved CLDR 49 decimal patterns; alternate systems can have different group sizes.\n"
    text+="#[rustfmt::skip]\npub(super) const GROUPS: &[(&str, &str, u8, u8)] = &[\n"
    for locale,system,primary,secondary in sorted(rows):text+="("+json.dumps(locale)+","+json.dumps(system)+","+str(primary)+","+str(secondary)+"),\n"
    text+="];\n"
    return text,len(rows)
def main():
    parser=argparse.ArgumentParser();parser.add_argument("--numbers",type=Path,required=True);parser.add_argument("--check",action="store_true");args=parser.parse_args()
    text,count=generate(args.numbers);path=ROOT/"src/number_format/grouping/data.rs"
    if args.check:assert path.read_text(encoding="utf-8")==text
    else:path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text,encoding="utf-8",newline="\n")
    print(json.dumps({"decimal_grouping_rows":count}))
if __name__=="__main__":main()
