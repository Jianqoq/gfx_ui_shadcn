"""Independent default-percent oracle from pinned CLDR archives and Python Decimal."""
import argparse, base64, hashlib, io, json, math, re, struct, tarfile, zipfile
import xml.etree.ElementTree as ET
from decimal import Decimal, ROUND_HALF_UP, localcontext
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMMIT = "96e54b273d2da4ec6fbad350ba19ff23fa24a588"
ARCHIVE_SHA = "b40d8a6dc156a1538cf217184d399756f70727cea02ca9a9a99761df353c9156"
INTEGRITY = "8Ww1u18Sbl7h8UA1tJ7pKFuzV4wKLYHk20wRJE8wewNKS0Ex83DoYawoIrLfzTGWjUt41rjrBRJv9TC3THiznA=="
def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--numbers",type=Path,required=True)
    parser.add_argument("--source-archive",type=Path,required=True)
    parser.add_argument("--check",action="store_true")
    args=parser.parse_args()
    numeric=args.numbers.read_bytes(); archive=args.source_archive.read_bytes()
    assert base64.b64encode(hashlib.sha512(numeric).digest()).decode()==INTEGRITY
    assert digest(archive)==ARCHIVE_SHA
    numbers={}
    with tarfile.open(fileobj=io.BytesIO(numeric),mode="r:gz") as source:
        for path in source.getnames():
            if re.fullmatch(r"package/main/[^/]+/numbers\.json",path):
                name=path.split("/")[2]
                numbers[name]=json.load(source.extractfile(path))["main"][name]["numbers"]
    with zipfile.ZipFile(io.BytesIO(archive)) as source:
        prefix=f"cldr-{COMMIT}/common/"
        roots={Path(p).stem.replace("_","-"):ET.fromstring(source.read(p))
               for p in source.namelist() if p.startswith(prefix+"main/") and p.endswith(".xml")}
        systems=ET.fromstring(source.read(prefix+"supplemental/numberingSystems.xml"))
        digits={row.attrib["id"]:row.attrib["digits"] for row in systems.findall("numberingSystems/numberingSystem") if row.attrib["type"]=="numeric"}
        likely={row.attrib["from"].replace("_","-"):row.attrib["to"].replace("_","-")
                for row in ET.fromstring(source.read(prefix+"supplemental/likelySubtags.xml")).findall("likelySubtags/likelySubtag")}
        parents={name.replace("_","-"):row.attrib["parent"].replace("_","-")
                 for section in ET.fromstring(source.read(prefix+"supplemental/supplementalData.xml")).findall("parentLocales")
                 if "component" not in section.attrib for row in section.findall("parentLocale") for name in row.attrib["locales"].split()}
    def chain(tag):
        parts=tag.split("-"); lang=parts[0]
        if lang not in likely: return None
        script=next((p for p in parts[1:] if len(p)==4 and p.isalpha()),None)
        region=next((p for p in parts[1:] if len(p)==2 or p.isdigit()),None)
        default=likely[lang].split("-")[1]
        selected=script or likely.get(lang+"-"+(region or ""),likely[lang]).split("-")[1]
        current="-".join([lang]+([selected] if selected!=default else [])+([region] if region else []))
        result=[]
        while current!="root":
            result.append(current)
            current=parents.get(current,current.rsplit("-",1)[0] if "-" in current else "root")
        return result
    def selected(tag):
        parts=tag.split("-")
        end=next((i for i,p in enumerate(parts) if len(p)==1),len(parts))
        base="-".join(parts[:end])
        ancestry=chain(base)
        if not ancestry:return None
        data=next((numbers[p] for p in ancestry if p in numbers),None)
        if not data:return None
        system=tag.split("-u-nu-",1)[1].split("-")[0] if "-u-nu-" in tag else data["defaultNumberingSystem"]
        if system not in digits:system=data["defaultNumberingSystem"]
        resolved_symbols = "symbols-numberSystem-"+system in data
        if resolved_symbols:
            symbols=dict(data["symbols-numberSystem-"+system])
        else:
            current=system
            while True:
                root=roots["root"].find(f"numbers/symbols[@numberSystem='{current}']")
                alias=root.find("alias")
                if alias is None:
                    symbols={child.tag:child.text for child in root};break
                other=re.fullmatch(r"\.\./symbols\[@numberSystem='([^']+)'\]",alias.attrib["path"])[1]
                if other=="latn":symbols=dict(data["symbols-numberSystem-latn"]);break
                current=other
        # Published JSON already applies inheritance and draft policy. Overlaying raw XML
        # here would replace approved values with unconfirmed drafts (kab, kl, oc-ES).
        for ancestor in ([] if resolved_symbols else reversed(ancestry)):
            if ancestor not in roots:continue
            for child in roots[ancestor].findall(f"numbers/symbols[@numberSystem='{system}']/*"):
                if child.tag!="alias" and "alt" not in child.attrib and child.text!="↑↑↑":
                    symbols[child.tag]=child.text
        pattern=data.get("percentFormats-numberSystem-"+system,data["percentFormats-numberSystem-latn"])["standard"]
        return data,symbols,system,pattern
    def affix(text,symbols):
        out="";quoted=False;index=0
        while index<len(text):
            c=text[index]
            if c=="'":
                if index+1<len(text) and text[index+1]=="'":out+="'";index+=2;continue
                quoted=not quoted
            elif not quoted and c=="%":out+=symbols["percentSign"]
            elif not quoted and c=="-":out+=symbols["minusSign"]
            else:out+=c
            index+=1
        assert not quoted
        return out
    def format_value(sample,policy):
        if sample["bits"] is None:return ""
        data,symbols,system,raw=policy
        value=struct.unpack(">d",bytes.fromhex(sample["bits"]))[0]
        negative=math.copysign(1.0,value)<0 and not math.isnan(value)
        parts=raw.split(";")
        positive=re.fullmatch(r"(.*?)([#0,]+)([^#0,]*)",parts[0])
        if negative:
            pattern=parts[1] if len(parts)>1 else "-"+parts[0]
        else:pattern=parts[0]
        before,_,after=re.fullmatch(r"(.*?)([#0,]+)([^#0,]*)",pattern).groups()
        if math.isnan(value):number=symbols["nan"]
        elif math.isinf(value):number=symbols["infinity"]
        else:
            with localcontext() as context:
                context.prec=1000
                number=format(Decimal(sample["scaled"]).copy_abs().scaleb(2).quantize(Decimal(1),rounding=ROUND_HALF_UP),"f")
            grouping=positive[2].split(",")
            primary=len(grouping[-1]) if len(grouping)>1 else 0
            secondary=len(grouping[-2]) if len(grouping)>2 else primary
            if primary and len(number)>=primary+int(data["minimumGroupingDigits"]):
                groups=[number[-primary:]]; number=number[:-primary]
                while number:groups.append(number[-secondary:]);number=number[:-secondary]
                number=symbols["group"].join(reversed(groups))
            number=number.translate(str.maketrans("0123456789",digits[system]))
        return affix(before,symbols)+number+affix(after,symbols)
    path=ROOT/"tests/fixtures/progress-locale-browser.json"
    browser=json.loads(path.read_text(encoding="utf-8"))
    reports=[]
    for record in browser["reports"]:
        tag=record["locale"]
        if not isinstance(tag,str) or record.get("resolution_error"):continue
        policy=selected(tag)
        if policy is None:continue
        reports.append({"locale":tag,"values":[{"bits":sample["bits"],"text":format_value(sample,policy)} for sample in record["values"]]})
    result={"source_archive_sha256":ARCHIVE_SHA,"numbers_integrity":"sha512-"+INTEGRITY,
            "generator_sha256":digest(Path(__file__).read_bytes()),"browser_inputs_sha256":digest(path.read_bytes()),"reports":reports}
    path=ROOT/"tests/fixtures/progress-locale-cldr.json"
    text=json.dumps(result,indent=2,ensure_ascii=False)+"\n"
    if args.check:assert path.read_text(encoding="utf-8")==text
    else:path.write_text(text,encoding="utf-8",newline="\n")
    print(json.dumps({"reports":len(reports),"values":sum(len(r["values"]) for r in reports)}))
if __name__=="__main__":main()
