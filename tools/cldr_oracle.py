"""Independent raw CLDR loader for numeric oracles; never reads generated Rust data."""
import base64, hashlib, io, json, re, tarfile, zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from generate_number_symbols import COMMIT, ARCHIVE_SHA256, NUMBERS_INTEGRITY

class CldrNumbers:
    def __init__(self, numbers_path, source_path):
        numeric=Path(numbers_path).read_bytes(); source=Path(source_path).read_bytes()
        assert "sha512-"+base64.b64encode(hashlib.sha512(numeric).digest()).decode()==NUMBERS_INTEGRITY
        assert hashlib.sha256(source).hexdigest()==ARCHIVE_SHA256
        self.numbers={}
        with tarfile.open(fileobj=io.BytesIO(numeric),mode="r:gz") as archive:
            for path in archive.getnames():
                if re.fullmatch(r"package/main/[^/]+/numbers\.json",path):
                    name=path.split("/")[2]
                    self.numbers[name]=json.load(archive.extractfile(path))["main"][name]["numbers"]
        with zipfile.ZipFile(io.BytesIO(source)) as archive:
            prefix=f"cldr-{COMMIT}/common/"
            self.roots={Path(path).stem.replace("_","-"):ET.fromstring(archive.read(path))
                        for path in archive.namelist() if path.startswith(prefix+"main/") and path.endswith(".xml")}
            systems=ET.fromstring(archive.read(prefix+"supplemental/numberingSystems.xml"))
            self.digits={row.attrib["id"]:row.attrib["digits"] for row in systems.findall("numberingSystems/numberingSystem") if row.attrib["type"]=="numeric"}
            self.likely={row.attrib["from"].replace("_","-"):row.attrib["to"].replace("_","-")
                         for row in ET.fromstring(archive.read(prefix+"supplemental/likelySubtags.xml")).findall("likelySubtags/likelySubtag")}
            self.parents={name.replace("_","-"):row.attrib["parent"].replace("_","-")
                          for section in ET.fromstring(archive.read(prefix+"supplemental/supplementalData.xml")).findall("parentLocales") if "component" not in section.attrib
                          for row in section.findall("parentLocale") for name in row.attrib["locales"].split()}
    def ancestry(self, tag):
        parts=tag.split("-"); lang=parts[0]
        script=next((p for p in parts[1:] if len(p)==4 and p.isalpha()),None)
        region=next((p for p in parts[1:] if len(p)==2 or p.isdigit()),None)
        default=self.likely[lang].split("-")[1]
        selected=script or self.likely.get(lang+"-"+(region or ""),self.likely[lang]).split("-")[1]
        current="-".join([lang]+([selected] if selected!=default else [])+([region] if region else []))
        result=[]
        while current!="root":
            result.append(current)
            current=self.parents.get(current,current.rsplit("-",1)[0] if "-" in current else "root")
        return result
    def lookup(self, tag, override, style):
        parts=tag.split("-"); end=next((i for i,p in enumerate(parts) if len(p)==1),len(parts))
        ancestry=self.ancestry("-".join(parts[:end]))
        data=next(self.numbers[p] for p in ancestry if p in self.numbers)
        system=tag.split("-u-nu-",1)[1].split("-")[0] if "-u-nu-" in tag else data["defaultNumberingSystem"]
        if system not in self.digits:system=data["defaultNumberingSystem"]
        if override in self.digits:system=override
        resolved="symbols-numberSystem-"+system in data
        if resolved:symbols=dict(data["symbols-numberSystem-"+system])
        else:
            current=system
            while True:
                root=self.roots["root"].find(f"numbers/symbols[@numberSystem='{current}']")
                alias=root.find("alias")
                if alias is None:symbols={child.tag:child.text for child in root};break
                target=re.fullmatch(r"\.\./symbols\[@numberSystem='([^']+)'\]",alias.attrib["path"])[1]
                if target=="latn":symbols=dict(data["symbols-numberSystem-latn"]);break
                current=target
            # Resolved JSON's inheritance/draft policy takes precedence over sparse raw XML.
            for ancestor in reversed(ancestry):
                if ancestor not in self.roots:continue
                for child in self.roots[ancestor].findall(f"numbers/symbols[@numberSystem='{system}']/*"):
                    if child.tag!="alias" and "alt" not in child.attrib and child.text!="↑↑↑":symbols[child.tag]=child.text
        key=style+"Formats-numberSystem-"
        pattern=data.get(key+system,data[key+"latn"])["standard"]
        return {"symbols":symbols,"digits":self.digits[system],"pattern":pattern,"minimum_group":int(data["minimumGroupingDigits"])}
