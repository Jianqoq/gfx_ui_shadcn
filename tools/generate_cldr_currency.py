"""Independent ECMA currency oracle: Python Decimal and hash-verified raw CLDR, no native data."""
import argparse, hashlib, io, json, re, tarfile, zipfile
import xml.etree.ElementTree as ET
from decimal import Decimal, localcontext
from pathlib import Path
from cldr_oracle import CldrNumbers, COMMIT, ARCHIVE_SHA256, NUMBERS_INTEGRITY
from generate_cldr_number_options import FormatError, resolve, numeric, format_value
ROOT=Path(__file__).resolve().parents[1]
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()

class Currencies(CldrNumbers):
    def __init__(self,numbers,source):
        super().__init__(numbers,source)
        self.currencies={}
        with tarfile.open(fileobj=io.BytesIO(Path(numbers).read_bytes()),mode="r:gz") as archive:
            for path in archive.getnames():
                if re.fullmatch(r"package/main/[^/]+/currencies\.json",path):
                    name=path.split("/")[2]
                    self.currencies[name]=json.load(archive.extractfile(path))["main"][name]["numbers"]["currencies"]
        with zipfile.ZipFile(source) as archive:
            prefix=f"cldr-{COMMIT}/common/supplemental/"
            supplemental=ET.fromstring(archive.read(prefix+"supplementalData.xml"))
            self.fractions={row.attrib["iso4217"]:int(row.attrib["digits"]) for row in supplemental.findall("currencyData/fractions/info")}
            self.rules={locale.replace("_","-"):[(row.attrib["count"],(row.text or "").split("@",1)[0].strip()) for row in rules]
                        for rules in ET.fromstring(archive.read(prefix+"plurals.xml")).findall("plurals/pluralRules")
                        for locale in rules.attrib["locales"].split()}
    def data(self,tag,option):
        base=tag.split("-u-",1)[0]
        ancestry=self.ancestry(base)
        locale=next(name for name in ancestry if name in self.numbers)
        data=self.numbers[locale]
        system=tag.split("-u-nu-",1)[1].split("-")[0] if "-u-nu-" in tag else data["defaultNumberingSystem"]
        if system not in self.digits:system=data["defaultNumberingSystem"]
        if option.get("numberingSystem") in self.digits:system=option["numberingSystem"]
        formats=data.get("currencyFormats-numberSystem-"+system,data["currencyFormats-numberSystem-latn"])
        return locale,formats,self.lookup(tag,option.get("numberingSystem"),"currency"),ancestry
    def category(self,text,ancestry):
        if text is None:return "other"
        integer,_,fraction=text.partition(".")
        values={"n":Decimal(text),"i":int(integer),"v":len(fraction),"w":len(fraction.rstrip("0")),
                "f":int(fraction or "0"),"t":int(fraction.rstrip("0") or "0"),"e":0,"c":0}
        rules=next(self.rules[name] for name in ancestry+["root"] if name in self.rules)
        def relation(condition):
            operand,mod,operator,ranges=re.fullmatch(r"([nivwftce])(?: % ([0-9]+))? (=|!=) (.*)",condition).groups()
            value=values[operand]
            if mod:
                with localcontext() as context:
                    context.prec=1000;value%=int(mod)
            matches=False
            for item in ranges.split(","):
                ends=item.strip().split("..");low=int(ends[0]);high=int(ends[-1])
                matches|=low<=value<=high and value==int(value)
            return not matches if operator=="!=" else matches
        return next((category for category,condition in rules if category!="other"
                     and any(all(relation(term.strip()) for term in alternative.split(" and ")) for alternative in condition.split(" or "))),"other")

def currency_policy(option,digits):
    if not isinstance(option.get("currency"),str):raise FormatError("TypeError")
    if not re.fullmatch(r"[A-Za-z]{3}",option["currency"]):raise FormatError("RangeError")
    adapted=dict(option)
    significant="minimumSignificantDigits" in option or "maximumSignificantDigits" in option
    if option.get("roundingPriority","auto")!="auto" or not significant:
        if "minimumFractionDigits" not in adapted:adapted["minimumFractionDigits"]=min(digits,adapted.get("maximumFractionDigits",100))
        if "maximumFractionDigits" not in adapted:adapted["maximumFractionDigits"]=max(digits,adapted["minimumFractionDigits"])
    return resolve(adapted)

def sign_for(option,negative,zero):
    mode=option.get("signDisplay","auto")
    if mode=="never" or zero and mode in ["negative","exceptZero"]:return ""
    if negative:return "-"
    return "+" if mode in ["always","exceptZero"] else ""

def parts(pattern):
    return re.fullmatch(r"(.*?)([#0,.]+)([^#0,.]*)",pattern).groups()

def affix(text,symbols,currency,plus=False):
    result="";quoted=False;index=0
    while index<len(text):
        char=text[index]
        if char=="'":
            if index+1<len(text) and text[index+1]=="'":result+="'";index+=2;continue
            quoted=not quoted
        elif not quoted and char=="¤":result+=currency
        elif not quoted and char=="-":result+=symbols["plusSign" if plus else "minusSign"]
        elif not quoted and char=="+":result+=symbols["plusSign"]
        else:result+=char
        index+=1
    assert not quoted
    return result

def localized(text,cldr,option,pattern):
    whole,point,fraction=text.partition(".")
    number=parts(pattern.split(";")[0])[1].split(".")[0]
    groups=number.split(",");primary=len(groups[-1]) if len(groups)>1 else 0;secondary=len(groups[-2]) if len(groups)>2 else primary
    mode=option.get("useGrouping","auto")
    minimum=1 if mode=="always" else max(2,cldr["minimum_group"]) if mode=="min2" else cldr["minimum_group"]
    if mode is not False and primary and len(whole)>=primary+minimum:
        chunks=[whole[-primary:]];whole=whole[:-primary]
        while whole:chunks.append(whole[-secondary:]);whole=whole[:-secondary]
        whole=cldr["symbols"]["group"].join(reversed(chunks))
    return (whole+(cldr["symbols"]["decimal"]+fraction if point else "")).translate(str.maketrans("0123456789",cldr["digits"]))

def evaluate(raw,option,tag,cldr):
    if raw is None:return ""
    code=option.get("currency")
    if code is not None and not re.fullmatch(r"[A-Za-z]{3}",code):return {"error":"RangeError"}
    if option.get("style")!="currency":
        return format_value(raw,option,cldr.lookup(tag,option.get("numberingSystem"),"decimal"))
    try:
        digits=cldr.fractions.get((code or "").upper(),cldr.fractions["DEFAULT"])
        policy=currency_policy(option,digits)
    except FormatError as error:return {"error":str(error)}
    code=code.upper();locale,formats,data,ancestry=cldr.data(tag,option)
    currency=cldr.currencies[locale].get(code,{})
    data["symbols"]=dict(data["symbols"])
    for key,target in [("decimal","decimal"),("group","group")]:
        if key in currency:data["symbols"][target]=currency[key]
    finite=raw not in ["NaN","Infinity","-Infinity"]
    text=None
    if finite:
        with localcontext() as context:
            context.prec=1000;text,zero=numeric(Decimal(raw),policy,option)
        pattern=cldr.lookup(tag,option.get("numberingSystem"),"decimal")["pattern"] if option.get("currencyDisplay")=="name" else formats["standard"]
        number=localized(text,data,option,pattern)
    else:
        zero=raw=="NaN";number=data["symbols"]["nan" if zero else "infinity"]
    sign=sign_for(option,raw.startswith("-") and raw!="NaN",zero)
    display=option.get("currencyDisplay","symbol")
    if display=="name":
        category=cldr.category(text,ancestry)
        name=currency.get("displayName-count-"+category,currency.get("displayName-count-other",code))
        unit=formats.get("unitPattern-count-"+category,formats["unitPattern-count-other"])
        result=unit.replace("{0}",number).replace("{1}",name)
        return (data["symbols"]["minusSign"] if sign=="-" else data["symbols"]["plusSign"] if sign=="+" else "")+result
    symbol=code if display=="code" else currency.get("symbol-alt-narrow",currency.get("symbol",code)) if display=="narrowSymbol" else currency.get("symbol",code)
    category="accounting" if option.get("currencySign")=="accounting" else "standard"
    pattern=formats.get(category,formats["standard"])
    before,_,after=parts(pattern.split(";")[0])
    if symbol=="\u200b":
        symbol="";pattern=formats.get(category+"-noCurrency",pattern)
    elif (before.endswith("¤") and symbol[-1:].isalpha()) or (after.startswith("¤") and symbol[:1].isalpha()):
        pattern=formats.get(category+"-alphaNextToNumber",pattern)
    variants=pattern.split(";")
    if sign=="-":pattern=variants[1] if len(variants)>1 else "-"+variants[0]
    elif sign=="+":pattern="+"+variants[0]
    else:pattern=variants[0]
    before,_,after=parts(pattern)
    return affix(before,data["symbols"],symbol)+number+affix(after,data["symbols"],symbol)

def main():
    parser=argparse.ArgumentParser();parser.add_argument("--numbers",type=Path,required=True);parser.add_argument("--source-archive",type=Path,required=True);parser.add_argument("--check",action="store_true");args=parser.parse_args()
    cldr=Currencies(args.numbers,args.source_archive)
    browser_path=ROOT/"tests/fixtures/number-currency-browser.json";browser=json.loads(browser_path.read_text(encoding="utf-8"))
    reports=[{"values":[evaluate(raw,row["options"],row["locale"],cldr) for raw in browser["input_decimal"]]} for row in browser["reports"]]
    result={"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,"numbers_integrity":NUMBERS_INTEGRITY,
            "browser_sha256":sha(browser_path),"generator_sha256":sha(Path(__file__)),"loader_sha256":sha(ROOT/"tools/cldr_oracle.py"),
            "numeric_sha256":sha(ROOT/"tools/generate_cldr_number_options.py"),"reports":reports}
    text=json.dumps(result,indent=2,ensure_ascii=False)+"\n";path=ROOT/"tests/fixtures/number-currency-cldr.json"
    if args.check:assert path.read_text(encoding="utf-8")==text
    else:path.write_text(text,encoding="utf-8",newline="\n")
    differences=sum(a!=b for actual,expected in zip(reports,browser["reports"],strict=True) for a,b in zip(actual["values"],expected["values"],strict=True))
    print(json.dumps({"reports":len(reports),"values":sum(len(row["values"]) for row in reports),"independent_vs_browser_differences":differences}))
if __name__=="__main__":main()
