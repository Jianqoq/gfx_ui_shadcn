"""Generate complete CLDR currency identity, separator and grouping tables from pinned raw data."""
import argparse, base64, hashlib, io, json, re, tarfile
from pathlib import Path
from generate_number_symbols import NUMBERS_INTEGRITY
ROOT=Path(__file__).resolve().parents[1]
def groups(pattern):
    number=re.search(r"[#0][#0,.]*",pattern.split(";")[0]).group().split(".")[0].split(",")
    return (len(number[-1]),len(number[-2]) if len(number)>2 else len(number[-1])) if len(number)>1 else (0,0)
def generate(archive):
    data=Path(archive).read_bytes()
    assert "sha512-"+base64.b64encode(hashlib.sha512(data).digest()).decode()==NUMBERS_INTEGRITY
    locales={};numbers={}
    with tarfile.open(fileobj=io.BytesIO(data),mode="r:gz") as source:
        for name in source.getnames():
            if re.fullmatch(r"package/main/[^/]+/(currencies|numbers)\.json",name):
                locale=name.split("/")[2]
                value=json.load(source.extractfile(name))["main"][locale]["numbers"]
                if name.endswith("/currencies.json"):locales[locale]=value["currencies"]
                else:numbers[locale]=value
    assert set(locales)==set(numbers)
    codes=sorted({code for currencies in locales.values() for code in currencies if re.fullmatch(r"[A-Z]{3}",code)})
    words=(len(codes)+63)//64
    policies=[];indices={}
    for locale,currencies in sorted(locales.items()):
        flags=[[0]*words for _ in range(3)]
        for index,code in enumerate(codes):
            data=currencies.get(code,{})
            symbol=data.get("symbol",code)
            identities=[symbol==code,data.get("symbol-alt-narrow",symbol)==code,"displayName-count-other" not in data]
            for display,identity in enumerate(identities):
                if identity:flags[display][index//64]|=1<<(index%64)
        policy=tuple(tuple(row) for row in flags)
        if policy not in policies:policies.append(policy)
        indices[locale]=policies.index(policy)
    text="// Generated from all resolved CLDR 49 currency records; sparse identities stop locale fallback.\n"
    text+="#[rustfmt::skip]\npub(super) const CODES: &[&str] = &["+",".join(json.dumps(code) for code in codes)+"];\n"
    text+=f"#[rustfmt::skip]\npub(super) const POLICIES: &[[[u64; {words}]; 3]] = &[\n"
    for policy in policies:text+="["+",".join("["+",".join(hex(value) for value in row)+"]" for row in policy)+"],\n"
    text+="];\n#[rustfmt::skip]\npub(super) const LOCALES: &[(&str, usize)] = &[\n"
    for locale,index in indices.items():text+="("+json.dumps(locale)+","+str(index)+"),\n"
    text+="];\n#[rustfmt::skip]\npub(super) const OVERRIDES: &[(&str, &str, Option<&str>, Option<&str>)] = &[\n"
    literal=lambda value:"None" if value is None else "Some("+json.dumps(value,ensure_ascii=False)+")"
    for locale,currencies in sorted(locales.items()):
        for code,record in sorted(currencies.items()):
            if "decimal" in record or "group" in record:
                text+="("+json.dumps(locale)+","+json.dumps(code)+","+literal(record.get("decimal"))+","+literal(record.get("group"))+"),\n"
    text+="];\n#[rustfmt::skip]\npub(super) const GROUPS: &[(&str, &str, u8, u8)] = &[\n"
    count=0
    for locale,data in sorted(numbers.items()):
        patterns={key.removeprefix("currencyFormats-numberSystem-"):record["standard"] for key,record in data.items()
                  if key.startswith("currencyFormats-numberSystem-") and isinstance(record.get("standard"),str) and record["standard"]}
        default=data["defaultNumberingSystem"]
        patterns[""]=patterns.get(default,patterns["latn"])
        for system,pattern in sorted(patterns.items()):
            primary,secondary=groups(pattern)
            text+="("+json.dumps(locale)+","+json.dumps(system)+","+str(primary)+","+str(secondary)+"),\n";count+=1
    text+="];\n"
    return text,{"locales":len(locales),"currencies":len(codes),"policies":len(policies),"identity_bytes":len(policies)*3*words*8,"grouping_rows":count}
def main():
    parser=argparse.ArgumentParser();parser.add_argument("--numbers",required=True,type=Path);parser.add_argument("--check",action="store_true");args=parser.parse_args()
    text,counts=generate(args.numbers);output=ROOT/"src/number_format/currency/locale_data.rs"
    if args.check:assert output.read_text(encoding="utf-8")==text
    else:output.parent.mkdir(parents=True,exist_ok=True);output.write_text(text,encoding="utf-8",newline="\n")
    print(json.dumps(counts))
if __name__=="__main__":main()
