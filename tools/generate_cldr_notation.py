"""Independent notation oracle: exact Decimal and raw CLDR, never generated Rust tables."""
import argparse,hashlib,json,re
from decimal import Decimal,localcontext
from pathlib import Path
from cldr_oracle import COMMIT,ARCHIVE_SHA256,NUMBERS_INTEGRITY
from cldr_plurals import category
from generate_cldr_units import Units
from generate_cldr_currency import currency_policy,localized,sign_for,affix
from generate_cldr_number_options import resolve,numeric,FormatError
ROOT=Path(__file__).resolve().parents[1]
def variants(pattern):
    # Quotes are preserved until the independent affix interpreter expands them.
    return re.split(r";(?=(?:[^']*'[^']*')*[^']*$)",pattern)
def parts(pattern):
    masked=re.sub(r"'(?:''|[^'])*'",lambda m:" "*len(m[0]),pattern)
    match=re.search(r"[#0,.]+",masked)
    assert match,pattern
    return pattern[:match.start()],match[0],pattern[match.end():]
def zeros(pattern):
    plain=re.sub(r"'(?:''|[^'])*'","",variants(pattern)[0])
    match=re.search(r"0+",plain);return len(match[0]) if match else 0
def series_for(data,system,options):
    decimal=data.get("decimalFormats-numberSystem-"+system,data["decimalFormats-numberSystem-latn"])
    currency=data.get("currencyFormats-numberSystem-"+system,data["currencyFormats-numberSystem-latn"])
    symbol=options.get("style")=="currency" and options.get("currencyDisplay","symbol")!="name"
    if symbol and "short" in currency:return currency["short"]["standard"]
    return decimal["short" if symbol else options.get("compactDisplay","short")]["decimalFormat"]
def policy(options,cldr):
    notation=options.get("notation","standard");style=options.get("style","decimal")
    if style=="currency" and notation=="standard":
        return currency_policy(options,cldr.fractions.get(options["currency"].upper(),cldr.fractions["DEFAULT"])),dict(options,style="decimal")
    adapted=dict(options)
    if style=="currency":adapted["style"]="decimal"
    if notation=="compact" and options.get("roundingPriority","auto")=="auto" and not any(k in options for k in ["minimumFractionDigits","maximumFractionDigits","minimumSignificantDigits","maximumSignificantDigits"]):
        adapted.update(minimumFractionDigits=0,maximumFractionDigits=0,minimumSignificantDigits=1,maximumSignificantDigits=2,roundingPriority="morePrecision")
    resolved=resolve(adapted)
    return resolved,dict(adapted,style="decimal")
def bucket(series,magnitude):
    powers=sorted({len(k.split("-")[0])-1 for k in series if re.fullmatch(r"\d+-count-other",k)})
    return next((p for p in reversed(powers) if p<=magnitude),None)
def exponent_for(notation,magnitude,series):
    if notation=="standard":return 0
    if notation=="scientific":return magnitude
    if notation=="engineering":return magnitude//3*3
    power=bucket(series,magnitude)
    if power is None:return 0
    pattern=series["1"+"0"*power+"-count-other"]
    return 0 if pattern=="0" else power-zeros(pattern)+1
def render_pattern(pattern,number,symbol,sign,symbols):
    branches=variants(pattern);explicit=sign and len(branches)>1
    selected=branches[1] if explicit else branches[0]
    segments=parts(selected) if re.search(r"0",selected) else None
    if segments:
        before,_,after=segments;result=affix(before,symbols,symbol,sign=="+")+number+affix(after,symbols,symbol,sign=="+")
    else:result=affix(selected,symbols,symbol,sign=="+")
    return (symbols["minusSign"] if sign=="-" else symbols["plusSign"] if sign=="+" else "")+result if not explicit else result
def evaluate(raw,options,tag,cldr):
    if raw is None:return ""
    try:
        if "currency" in options and not re.fullmatch(r"[A-Za-z]{3}",options["currency"]):raise FormatError("RangeError")
        if options.get("style")=="currency" and "currency" not in options:raise FormatError("TypeError")
        resolved,adapted=policy(options,cldr)
    except FormatError as error:return {"error":str(error)}
    notation=options.get("notation","standard");style=options.get("style","decimal")
    locale,formats,currency_data,ancestry=cldr.data(tag,options)
    data=cldr.numbers[locale];system=currency_data["digits"]
    system_name=next(name for name,digits in cldr.digits.items() if digits==system)
    numeric_data=cldr.lookup(tag,options.get("numberingSystem"),"percent" if style=="percent" else "decimal")
    symbols=dict(numeric_data["symbols"]);code=options.get("currency","USD").upper();currency=cldr.currencies[locale].get(code,{})
    symbol=code if options.get("currencyDisplay")=="code" else currency.get("symbol-alt-narrow",currency.get("symbol",code)) if options.get("currencyDisplay")=="narrowSymbol" else currency.get("symbol",code)
    if symbol=="\u200b":symbol=""
    if style=="currency":
        for name in ["decimal","group"]:
            if name in currency:symbols[name]=currency[name]
    numeric_data=dict(numeric_data,symbols=symbols)
    series=series_for(data,system_name,options) if notation=="compact" else {}
    finite=raw not in ["NaN","Infinity","-Infinity"];text=None;exponent=0
    if finite:
        with localcontext() as context:
            context.prec=1000;original=Decimal(raw)
            if style=="percent":original*=100
            magnitude=abs(original).adjusted() if original else 0
            exponent=exponent_for(notation,magnitude,series) if original else 0
            text,zero=numeric(original.scaleb(-exponent),resolved,adapted)
            rounded=Decimal(text)
            if rounded and rounded.adjusted()!=magnitude-exponent:
                promoted=exponent_for(notation,magnitude+1,series)
                if promoted!=exponent:
                    exponent=promoted;text,zero=numeric(original.scaleb(-exponent),resolved,adapted);rounded=Decimal(text)
            full=format(Decimal(text).scaleb(exponent),"f")
    else:zero=raw=="NaN";full=None
    negative=raw.startswith("-") and raw!="NaN";sign=sign_for(options,negative,zero)
    locale_pattern=formats["standard"] if style=="currency" and options.get("currencyDisplay")!="name" else numeric_data["pattern"]
    grouped=dict(options)
    if notation=="compact" and "useGrouping" not in grouped:grouped["useGrouping"]="min2"
    number=localized(text,numeric_data,grouped,locale_pattern) if finite else symbols["nan" if zero else "infinity"]
    if finite and notation in ["scientific","engineering"]:
        digits=numeric_data["digits"];exp=str(abs(exponent)).translate(str.maketrans("0123456789",digits))
        number+=symbols["exponential"]+(symbols["minusSign"] if exponent<0 else "")+exp
    compact_currency=False
    if finite and notation=="compact":
        power=bucket(series,Decimal(text).adjusted()+exponent if Decimal(text) else exponent)
        if power is not None and series["1"+"0"*power+"-count-other"]!="0":
            base="1"+"0"*power+"-count-";plural=cldr.category(text,ancestry)
            exact=not negative and Decimal(text)==1 and base+"1" in series
            selected=base+"1" if exact else base+plural
            pattern=series.get(selected,series[base+"other"])
            before,_,after=parts(variants(pattern)[0]) if zeros(pattern) else ("","","")
            if (before.endswith("¤") and symbol[-1:].isalpha()) or (after.startswith("¤") and symbol[:1].isalpha()):
                pattern=series.get(selected+"-alt-alphaNextToNumber",series.get(base+"other-alt-alphaNextToNumber",pattern))
            compact_currency="¤" in pattern
            if sign and len(variants(pattern))>1:
                number=render_pattern(pattern,number,symbol,sign,symbols);sign=""
            else:
                # A default sign stays outside this notation until the outer style composes it.
                # Consuming it here incorrectly moves it behind a currency's bidi prefix.
                number=render_pattern(pattern,number,symbol,"",symbols)
    signed=lambda n:(symbols["minusSign"] if sign=="-" else symbols["plusSign"] if sign=="+" else "")+n
    rules=next(cldr.rules[name] for name in ancestry+["root"] if name in cldr.rules)
    plural=category(full,rules,exponent if notation=="compact" else 0)
    if style=="unit":
        values=cldr.units[locale][options.get("unitDisplay","short")]
        entry=next(v for k,v in values.items() if "-" in k and k.split("-",1)[1]==options["unit"])
        return entry.get("unitPattern-count-"+plural,entry["unitPattern-count-other"]).replace("{0}",signed(number))
    if style=="currency" and options.get("currencyDisplay")=="name":
        name=currency.get("displayName-count-"+plural,currency.get("displayName-count-other",code))
        pattern=formats.get("unitPattern-count-"+plural,formats["unitPattern-count-other"])
        return pattern.replace("{0}",signed(number)).replace("{1}",name)
    if compact_currency:return signed(number)
    if style=="currency":
        key="accounting" if options.get("currencySign")=="accounting" else "standard"
        pattern=formats.get(key,formats["standard"])
        if not symbol:pattern=formats.get(key+"-noCurrency",pattern)
        else:
            before,_,after=parts(variants(pattern)[0])
            if (before.endswith("¤") and symbol[-1:].isalpha()) or (after.startswith("¤") and symbol[:1].isalpha()):pattern=formats.get(key+"-alphaNextToNumber",pattern)
        return render_pattern(pattern,number,symbol,sign,symbols)
    if style=="percent":
        return render_pattern(numeric_data["pattern"],number,"",sign,symbols).replace("%",symbols["percentSign"])
    return signed(number)
def main():
    p=argparse.ArgumentParser();p.add_argument("--numbers",type=Path,required=True);p.add_argument("--source-archive",type=Path,required=True);p.add_argument("--units",type=Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
    cldr=Units(a.numbers,a.source_archive,a.units);path=ROOT/"tests/fixtures/number-notation-browser.json";browser=json.loads(path.read_text(encoding="utf-8"))
    reports=[{"values":[evaluate(raw,row["options"],row["locale"],cldr) for raw in browser["input_decimal"]]} for row in browser["reports"]]
    sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    files=["tools/generate_cldr_notation.py","tools/cldr_plurals.py","tools/cldr_oracle.py","tools/generate_cldr_currency.py","tools/generate_cldr_units.py","tools/generate_cldr_number_options.py"]
    output={"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,"numbers_integrity":NUMBERS_INTEGRITY,"browser_sha256":sha(path),"sources":{p:sha(ROOT/p) for p in files},"reports":reports}
    text=json.dumps(output,indent=2,ensure_ascii=False)+"\n";target=ROOT/"tests/fixtures/number-notation-cldr.json"
    if a.check:assert target.read_text(encoding="utf-8")==text
    else:target.write_text(text,encoding="utf-8",newline="\n")
    differences=sum(x!=y for row,expected in zip(browser["reports"],reports) for x,y in zip(row["values"],expected["values"]))
    print(json.dumps({"configs":len(reports),"values":len(reports)*len(browser["input_bits"]),"browser_differences":differences}))
if __name__=="__main__":main()
