"""Bake complete CLDR compact patterns and exponent symbols; never use native output."""
import argparse,hashlib,json,re
from pathlib import Path
from cldr_oracle import CldrNumbers,COMMIT,ARCHIVE_SHA256,NUMBERS_INTEGRITY
from generate_unit_tables import rust_literal
ROOT=Path(__file__).resolve().parents[1]
CATEGORIES=["zero","one","two","few","many","other"]

def variants(pattern):
    parts=[""];quoted=False;i=0
    while i<len(pattern):
        char=pattern[i]
        if char=="'":
            parts[-1]+=char
            if i+1<len(pattern) and pattern[i+1]=="'":parts[-1]+="'";i+=2;continue
            quoted=not quoted
        elif char==";" and not quoted:parts.append("");i+=1;continue
        else:parts[-1]+=char
        i+=1
    assert not quoted and len(parts)<=2,pattern
    return parts

def tokens(pattern):
    result=[];literal="";quoted=False;zeros=0;i=0
    def flush():
        nonlocal literal
        if literal:result.append(("Literal",literal));literal=""
    while i<len(pattern):
        char=pattern[i]
        if char=="'":
            if i+1<len(pattern) and pattern[i+1]=="'":literal+="'";i+=2;continue
            quoted=not quoted;i+=1;continue
        if not quoted and char=="0":
            flush();end=i+1
            while end<len(pattern) and pattern[end]=="0":end+=1
            assert zeros==0,pattern
            zeros=end-i;result.append(("Number",None));i=end;continue
        assert quoted or char!="+", "Pinned compact patterns have no authored plus token"
        if not quoted and char in "¤-":
            flush();result.append(({"¤":"Currency","-":"Minus"}[char],None))
        else:
            assert quoted or char not in "#@",pattern
            literal+=char
        i+=1
    assert not quoted,pattern
    flush();return tuple(result),zeros

def compile_pattern(normal,alpha):
    normal=variants(normal);alpha=variants(alpha) if alpha is not None else []
    pieces=[tokens(normal[0])[0],tokens(normal[1])[0] if len(normal)>1 else None,
            tokens(alpha[0])[0] if alpha else None,tokens(alpha[1])[0] if len(alpha)>1 else None]
    # Every explicit compact negative pattern in this pinned release authors a minus.
    assert pieces[1] is None or any(t[0]=="Minus" for t in pieces[1]),normal
    return tuple(pieces)

def generate(numbers,source):
    cldr=CldrNumbers(numbers,source);patterns=[];pattern_ids={};forms=[];form_ids={};series=[()];series_ids={():0};policies=[]
    def intern(values,indices,value):
        if value not in indices:indices[value]=len(values);values.append(value)
        return indices[value]
    def get_series(formats,width,kind):
        values=formats.get(width,{}).get(kind,{})
        powers=sorted({len(key.split("-")[0])-1 for key in values if re.fullmatch(r"\d+-count-(?:zero|one|two|few|many|other|1)",key)})
        buckets=[]
        for magnitude in powers:
            base="1"+"0"*magnitude+"-count-"
            other=values[base+"other"]
            zero_count=tokens(variants(other)[0])[1]
            exponent=0 if other=="0" else magnitude-zero_count+1
            assert zero_count and 0<=exponent<=magnitude,(magnitude,other)
            def get(category):
                normal=values.get(base+category,other)
                alpha=values.get(base+category+"-alt-alphaNextToNumber",values.get(base+"other-alt-alphaNextToNumber"))
                return intern(patterns,pattern_ids,compile_pattern(normal,alpha))
            cases=tuple(get(category) for category in CATEGORIES)
            exact=get("1") if base+"1" in values else None
            form=intern(forms,form_ids,(cases,exact));buckets.append((magnitude,exponent,form))
        return intern(series,series_ids,tuple(buckets))
    for locale,data in sorted(cldr.numbers.items()):
        systems={key.removeprefix("decimalFormats-numberSystem-") for key in data if key.startswith("decimalFormats-numberSystem-")}
        systems.add("")
        for system in sorted(systems):
            selected=system or data["defaultNumberingSystem"]
            decimal=data.get("decimalFormats-numberSystem-"+selected,data["decimalFormats-numberSystem-latn"])
            currency=data.get("currencyFormats-numberSystem-"+selected,data["currencyFormats-numberSystem-latn"])
            short=get_series(decimal,"short","decimalFormat");long=get_series(decimal,"long","decimalFormat")
            compact_currency=get_series(currency,"short","standard") if "short" in currency else short
            policies.append((locale,system,(short,long,compact_currency)))
    systems=sorted(cldr.digits);symbols=[];symbol_ids={};exponent_sets=[];exponent_ids={};locales=[]
    for locale in sorted(cldr.numbers):
        row=tuple(intern(symbols,symbol_ids,cldr.lookup(locale,system,"decimal")["symbols"]["exponential"]) for system in systems)
        locales.append((locale,intern(exponent_sets,exponent_ids,row)))
    q=rust_literal
    text="// Generated from hash-verified CLDR 49. tools/generate_notation_tables.py reproduces this file.\nuse super::{Bucket, Forms, Part, Pattern};\n"
    text+="#[rustfmt::skip]\npub(super) const PATTERNS: &[Pattern] = &[\n"
    def parts(value):
        if value is None:return "None"
        return "&["+",".join("Part::"+key+("("+q(value)+")" if key=="Literal" else "") for key,value in value)+"]"
    for positive,negative,alpha_positive,alpha_negative in patterns:
        opt=lambda v:"None" if v is None else "Some("+parts(v)+")"
        text+="Pattern{positive:"+parts(positive)+",negative:"+opt(negative)+",alpha_positive:"+opt(alpha_positive)+",alpha_negative:"+opt(alpha_negative)+"},\n"
    text+="];\n#[rustfmt::skip]\npub(super) const FORMS: &[Forms] = &[\n"
    for cases,exact in forms:
        text+="Forms{patterns:["+ ",".join(map(str,cases))+"],exact_one:"+("None" if exact is None else "Some("+str(exact)+")")+"},\n"
    text+="];\n#[rustfmt::skip]\npub(super) const SERIES: &[&[Bucket]] = &[\n"
    for row in series:text+="&["+ ",".join("Bucket{magnitude:"+str(m)+",exponent:"+str(e)+",forms:"+str(f)+"}" for m,e,f in row)+"],\n"
    text+="];\n#[rustfmt::skip]\npub(super) const COMPACT: &[(&str,&str,[usize;3])] = &[\n"
    text+="".join("("+q(locale)+","+q(system)+",["+ ",".join(map(str,policy))+"]),\n" for locale,system,policy in policies)+"];\n"
    text+="#[rustfmt::skip]\npub(super) const SYSTEMS: &[&str] = &["+ ",".join(map(q,systems))+"];\n"
    text+="#[rustfmt::skip]\npub(super) const EXPONENT_SYMBOLS: &[&str] = &["+ ",".join(map(q,symbols))+"];\n"
    text+="#[rustfmt::skip]\npub(super) const EXPONENT_SETS: &[[usize;"+str(len(systems))+"]] = &[\n"+"".join("["+",".join(map(str,row))+"],\n" for row in exponent_sets)+"];\n"
    text+="#[rustfmt::skip]\npub(super) const EXPONENT_LOCALES: &[(&str,usize)] = &[\n"+"".join("("+q(loc)+","+str(i)+"),\n" for loc,i in locales)+"];\n"
    return text,{"locales":len(locales),"numbering_systems":len(systems),"patterns":len(patterns),"plural_forms":len(forms),"series":len(series),"compact_locale_systems":len(policies),"exponent_symbol_policies":len(exponent_sets)}

def main():
    p=argparse.ArgumentParser();p.add_argument("--numbers",type=Path,required=True);p.add_argument("--source-archive",type=Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
    text,counts=generate(a.numbers,a.source_archive);path=ROOT/"src/number_format/notation/data.rs"
    receipt={"cldr":"49.0.0","numbers_integrity":NUMBERS_INTEGRITY,"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,"generator":"tools/generate_notation_tables.py","generator_sha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),"literal_generator_sha256":hashlib.sha256((ROOT/"tools/generate_unit_tables.py").read_bytes()).hexdigest(),"asset":"src/number_format/notation/data.rs","sha256":hashlib.sha256(text.encode()).hexdigest(),"counts":counts}
    provenance=ROOT/"upstream/cldr/notation-data.json";encoded=json.dumps(receipt,indent=2)+"\n"
    if a.check:assert path.read_text(encoding="utf-8")==text and provenance.read_text(encoding="utf-8")==encoded
    else:
        path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text,encoding="utf-8",newline="\n");provenance.write_text(encoded,encoding="utf-8",newline="\n")
    print(json.dumps(counts))
if __name__=="__main__":main()
