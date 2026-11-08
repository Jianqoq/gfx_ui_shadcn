"""Freeze native availability and independent RFC 4647 / raw CLDR decimal expectations."""
import argparse, base64, hashlib, io, json, re, tarfile, zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from cldr_oracle import CldrNumbers, COMMIT, ARCHIVE_SHA256, NUMBERS_INTEGRITY
from generate_cldr_number_options import format_value
ROOT=Path(__file__).resolve().parents[1]


def locales(numbers):
    data=Path(numbers).read_bytes()
    assert "sha512-"+base64.b64encode(hashlib.sha512(data).digest()).decode()==NUMBERS_INTEGRITY
    with tarfile.open(fileobj=io.BytesIO(data),mode="r:gz") as archive:
        return sorted(path.split("/")[2] for path in archive.getnames()
                      if re.fullmatch(r"package/main/[^/]+/numbers\.json",path))


def available_locales(cldr,source):
    # Resolved JSON omits inherited default content. It is not an availability index.
    with zipfile.ZipFile(source) as archive:
        metadata=ET.fromstring(archive.read(f"cldr-{COMMIT}/common/supplemental/supplementalMetadata.xml"))
    available=set(cldr.numbers)
    for name in metadata.find("metadata/defaultContent").attrib["locales"].split():
        tag=name.replace("_","-")
        try: supported=any(parent in cldr.numbers for parent in cldr.ancestry(tag))
        except KeyError: supported=False
        if supported:available.add(tag)
    # A language-script-region locale also supplies its scriptless language-region form.
    # This is the same catalog closure used by V8's Intl::BuildLocaleSet, not data fallback.
    for tag in list(available):
        parts=tag.split("-")
        if len(parts)>=3 and len(parts[1])==4 and (len(parts[2])==2 or parts[2].isdigit()):
            available.add("-".join([parts[0]]+parts[2:]))
    return sorted(available)


def split_request(tag):
    parts=tag.split("-"); base=[]; unicode=""
    for index,part in enumerate(parts):
        if len(part)==1:
            break
        base.append(part)
    else:index=len(parts)
    while index<len(parts):
        singleton=parts[index].lower();end=index+1
        while end<len(parts) and len(parts[end])!=1:end+=1
        if singleton=="u":unicode="-"+ "-".join(p.lower() for p in parts[index:end])
        if singleton=="x":break
        index=end
    canonical=[base[0].lower()]
    for part in base[1:]:
        canonical.append(part.title() if len(part)==4 and part.isalpha() else
                         part.upper() if len(part)==2 or part.isdigit() else part.lower())
    return canonical,unicode


def match_request(request,available):
    desired=[request] if isinstance(request,str) else request
    for tag in desired:
        parts,extension=split_request(tag)
        if parts[0]=="und" or len(parts[0])>3:continue
        while parts:
            prefix="-".join(parts)
            if prefix in available:return prefix+extension
            parts.pop()
    return None


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--numbers",type=Path,required=True)
    parser.add_argument("--source-archive",type=Path)
    parser.add_argument("--list-locales",action="store_true")
    parser.add_argument("--generate-catalog",action="store_true")
    parser.add_argument("--check",action="store_true")
    args=parser.parse_args()
    raw_catalog=locales(args.numbers)
    if args.list_locales:
        print(json.dumps({"integrity":NUMBERS_INTEGRITY,"locales":raw_catalog}));return
    if args.source_archive is None:parser.error("--source-archive is required for expectations")
    cldr=CldrNumbers(args.numbers,args.source_archive)
    available=available_locales(cldr,args.source_archive)
    if args.generate_catalog:
        text="// Generated from pinned CLDR numeric locales and supported default content.\n"
        text+='pub(super) const INHERITED_LOCALES: &[&str] = &[\n'
        text+="".join(f'    "{tag}",\n' for tag in sorted(set(available)-set(raw_catalog)))+"];\n"
        path=ROOT/"src/number_format/locale_data.rs"
        if args.check:assert path.read_text(encoding="utf-8")==text
        else:path.write_text(text,encoding="utf-8",newline="\n")
        print(json.dumps({"available_locales":len(available)}));return
    source=ROOT/"tests/fixtures/number-matching-browser.json"
    browser=json.loads(source.read_text(encoding="utf-8"))
    assert browser["catalog"]==raw_catalog
    reports=[];values=0;differences=0;fallback=0
    for row in browser["reports"]:
        if "error" in row:
            reports.append({"error":row["error"]});continue
        matched=match_request(row["locale"],set(available))
        # Runtime default is separate; it is not hard-coded to this browser profile.
        if matched is None:
            reports.append({"matched_locale":None});fallback+=1;continue
        data=cldr.lookup(matched,None,"decimal")
        expected=[format_value(raw,row["options"],data) for raw in browser["input_decimal"]]
        reports.append({"matched_locale":matched,"values":expected})
        values+=len(expected)
        differences+=sum(a!=b for a,b in zip(expected,row["values"],strict=True))
    files=["tools/generate_cldr_matching.py","tools/cldr_oracle.py","tools/generate_number_symbols.py","tools/generate_cldr_number_options.py"]
    sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
    output={"cldr_commit":COMMIT,"source_archive_sha256":ARCHIVE_SHA256,"numbers_integrity":NUMBERS_INTEGRITY,
        "browser_sha256":sha(source),"sources":{p:sha(ROOT/p) for p in files},
        "available_locales":available,"reports":reports,"values":values,
        "runtime_default_rows":fallback,"browser_differences":differences}
    encoded=json.dumps(output,indent=2,ensure_ascii=False)+"\n"
    path=ROOT/"tests/fixtures/number-matching-cldr.json"
    if args.check:assert path.read_text(encoding="utf-8")==encoded
    else:path.write_text(encoded,encoding="utf-8",newline="\n")
    print(json.dumps({"cases":len(reports),"values":values,"runtime_default_rows":fallback,"browser_differences":differences}))
if __name__=="__main__":main()
