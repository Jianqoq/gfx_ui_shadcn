"""Independent ECMA-402 standard digit/rounding options using Python Decimal + raw CLDR."""
import argparse, hashlib, json, re
from decimal import Decimal, localcontext, ROUND_CEILING, ROUND_FLOOR, ROUND_UP, ROUND_DOWN, ROUND_HALF_UP, ROUND_HALF_DOWN, ROUND_HALF_EVEN
from pathlib import Path
from cldr_oracle import CldrNumbers, COMMIT, ARCHIVE_SHA256, NUMBERS_INTEGRITY
ROOT=Path(__file__).resolve().parents[1]
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
class FormatError(Exception):
    pass
def bound(value, low, high):
    if not low<=value<=high:raise FormatError("RangeError")
    return value
def resolve(options):
    integer=bound(options.get("minimumIntegerDigits",1),1,21)
    increment=options.get("roundingIncrement",1)
    if increment not in [1,2,5,10,20,25,50,100,200,250,500,1000,2000,2500,5000]:raise FormatError("RangeError")
    system=options.get("numberingSystem")
    if system is not None and not re.fullmatch(r"[A-Za-z0-9]{3,8}(?:-[A-Za-z0-9]{3,8})*",system):raise FormatError("RangeError")
    has_sig="minimumSignificantDigits" in options or "maximumSignificantDigits" in options
    priority=options.get("roundingPriority","auto")
    need_fixed=priority!="auto" or not has_sig
    need_sig=priority!="auto" or has_sig
    frac=(0,0)
    if need_fixed:
        minimum=bound(options.get("minimumFractionDigits",0),0,100)
        default=0 if options.get("style")=="percent" or increment!=1 else 3
        maximum=bound(options.get("maximumFractionDigits",max(default,minimum)),minimum,100)
        frac=(minimum,maximum)
    sig=(1,21)
    if need_sig:
        minimum=bound(options.get("minimumSignificantDigits",1),1,21)
        sig=(minimum,bound(options.get("maximumSignificantDigits",21),minimum,21))
    if increment!=1:
        if need_sig:raise FormatError("TypeError")
        if frac[0]!=frac[1]:raise FormatError("RangeError")
    return integer,increment,priority,frac,sig,need_sig,need_fixed

def rounding(mode, negative):
    return {"ceil":ROUND_FLOOR if negative else ROUND_CEILING,
            "floor":ROUND_CEILING if negative else ROUND_FLOOR,
            "expand":ROUND_UP,"trunc":ROUND_DOWN,
            "halfCeil":ROUND_HALF_DOWN if negative else ROUND_HALF_UP,
            "halfFloor":ROUND_HALF_UP if negative else ROUND_HALF_DOWN,
            "halfExpand":ROUND_HALF_UP,"halfTrunc":ROUND_HALF_DOWN,"halfEven":ROUND_HALF_EVEN}[mode]
def numeric(value, policy, options):
    integer,increment,priority,frac,sig,need_sig,need_fixed=policy
    mode=rounding(options.get("roundingMode","halfExpand"),value.is_signed())
    number=value.copy_abs()
    if options.get("style")=="percent":number=number.scaleb(2)
    fixed=significant=None
    if need_fixed:
        magnitude=-frac[1];quantum=Decimal(increment).scaleb(magnitude)
        result=(number/quantum).quantize(Decimal(1),rounding=mode)*quantum
        fixed=(result,magnitude,frac[0])
    if need_sig:
        magnitude=(number.adjusted() if number else 0)-sig[1]+1
        result=number.quantize(Decimal(1).scaleb(magnitude),rounding=mode)
        exponent=result.adjusted() if result else 0
        significant=(result,exponent-sig[1]+1,max(0,sig[0]-1-exponent))
    if priority=="morePrecision":selected=fixed if fixed[1]<significant[1] else significant
    elif priority=="lessPrecision":selected=fixed if fixed[1]>=significant[1] else significant
    else:selected=significant if need_sig else fixed
    result,_,minimum_fraction=selected
    text=format(result,"f")
    whole,_,fraction=text.partition(".")
    fraction=fraction.rstrip("0")
    if options.get("trailingZeroDisplay")=="stripIfInteger" and result==result.to_integral():minimum_fraction=0
    fraction=fraction.ljust(minimum_fraction,"0")
    return whole.zfill(integer)+("."+fraction if fraction else ""),not result

def affix(text, symbols, plus=False):
    result=""; quoted=False; index=0
    while index<len(text):
        char=text[index]
        if char=="'":
            if index+1<len(text) and text[index+1]=="'":result+="'";index+=2;continue
            quoted=not quoted
        elif not quoted and char=="%":result+=symbols["percentSign"]
        elif not quoted and char=="-":result+=symbols["plusSign" if plus else "minusSign"]
        else:result+=char
        index+=1
    assert not quoted
    return result

def format_value(raw, options, cldr):
    if raw is None:return ""
    try:policy=resolve(options)
    except FormatError as error:return {"error":str(error)}
    symbols=cldr["symbols"]
    nan=raw=="NaN";infinite=raw in ["Infinity","-Infinity"]
    value=Decimal(raw) if not nan else Decimal("NaN")
    negative=not nan and value.is_signed()
    if nan:text=symbols["nan"];zero=True
    elif infinite:text=symbols["infinity"];zero=False
    else:
        with localcontext() as context:
            context.prec=1000
            text,zero=numeric(value,policy,options)
        whole,point,fraction=text.partition(".")
        positive=cldr["pattern"].split(";")[0]
        number=re.fullmatch(r"(.*?)([#0,.]+)([^#0,.]*)",positive)[2].split(".")[0]
        groups=number.split(",");primary=len(groups[-1]) if len(groups)>1 else 0;secondary=len(groups[-2]) if len(groups)>2 else primary
        mode=options.get("useGrouping","auto")
        minimum=1 if mode=="always" else max(2,cldr["minimum_group"]) if mode=="min2" else cldr["minimum_group"]
        if mode is not False and primary and len(whole)>=primary+minimum:
            chunks=[whole[-primary:]];whole=whole[:-primary]
            while whole:chunks.append(whole[-secondary:]);whole=whole[:-secondary]
            whole=symbols["group"].join(reversed(chunks))
        text=(whole+(symbols["decimal"]+fraction if point else "")).translate(str.maketrans("0123456789",cldr["digits"]))
    mode=options.get("signDisplay","auto")
    signed=mode!="never" and (mode=="always" or (not zero or mode=="auto") and (negative or mode=="exceptZero"))
    patterns=cldr["pattern"].split(";")
    pattern=(patterns[1] if len(patterns)>1 else "-"+patterns[0]) if signed else patterns[0]
    before,_,after=re.fullmatch(r"(.*?)([#0,.]+)([^#0,.]*)",pattern).groups()
    return affix(before,symbols,signed and not negative)+text+affix(after,symbols,signed and not negative)

def main():
    parser=argparse.ArgumentParser();parser.add_argument("--numbers",type=Path,required=True);parser.add_argument("--source-archive",type=Path,required=True);parser.add_argument("--check",action="store_true");args=parser.parse_args()
    cldr=CldrNumbers(args.numbers,args.source_archive)
    browser_path=ROOT/"tests/fixtures/number-options-browser.json"
    browser=json.loads(browser_path.read_text(encoding="utf-8"))
    reports=[]
    for row in browser["reports"]:
        options=row["options"]
        try:
            resolve(options)
            data=cldr.lookup(row["locale"],options.get("numberingSystem"),options.get("style","decimal"))
        except FormatError:data=None
        reports.append({"values":[format_value(value,options,data) for value in browser["input_decimal"]]})
    result={"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,"numbers_integrity":NUMBERS_INTEGRITY,
            "browser_sha256":sha(browser_path),"generator_sha256":sha(Path(__file__)),"loader_sha256":sha(ROOT/"tools/cldr_oracle.py"),"reports":reports}
    text=json.dumps(result,indent=2,ensure_ascii=False)+"\n";path=ROOT/"tests/fixtures/number-options-cldr.json"
    if args.check:assert path.read_text(encoding="utf-8")==text
    else:path.write_text(text,encoding="utf-8",newline="\n")
    differences=sum(a!=b for actual,expected in zip(reports,browser["reports"],strict=True) for a,b in zip(actual["values"],expected["values"],strict=True))
    print(json.dumps({"reports":len(reports),"values":sum(len(r["values"]) for r in reports),"independent_vs_browser_differences":differences}))
if __name__=="__main__":main()
