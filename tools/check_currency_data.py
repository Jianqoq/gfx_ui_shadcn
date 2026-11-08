"""Reproduce the checked-in ICU currency blob using the unmodified pinned official datagen."""
import argparse, hashlib, json, subprocess, tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
MARKERS=["CurrencyEssentialsV1","CurrencySymbolsV1","CurrencyExtendedDataV1","CurrencyPatternsDataV1",
         "CurrencyPatternsNoCurrencyV1","CurrencyFractionsV1","PluralsCardinalV1"]
def main():
    parser=argparse.ArgumentParser();parser.add_argument("--datagen",type=Path,required=True);args=parser.parse_args()
    receipt=json.loads((ROOT/"upstream/cldr/currency-data.json").read_text(encoding="utf-8"))
    version=subprocess.check_output([str(args.datagen),"--version"],text=True).strip()
    assert version=="icu4x-datagen 2.4.0",version
    assert receipt["markers"]==MARKERS
    arguments=["--markers",*MARKERS,"--locales","full","--cldr-tag","49.0.0","--icuexport-tag","release-79.1rc",
               "--unicode-tag","18.0.0","--format","blob","--out"]
    with tempfile.TemporaryDirectory() as temporary:
        output=Path(temporary)/"currency.postcard"
        subprocess.run([str(args.datagen),*arguments,str(output)],check=True)
        data=output.read_bytes()
        assert hashlib.sha256(data).hexdigest()==receipt["sha256"],"Official currency data differs"
        assert data==(ROOT/receipt["asset"]).read_bytes()
    print(json.dumps({"official_datagen":version,"markers":len(MARKERS),"bytes":len(data),"sha256":receipt["sha256"]}))
if __name__=="__main__":main()
